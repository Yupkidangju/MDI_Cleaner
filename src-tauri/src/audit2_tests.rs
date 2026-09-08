use super::*;

#[test]
fn r16_namespace_flat_work_is_linear_and_cancel_is_non_mutating() {
    for count in [1_000, 10_000, 65_000] {
        let mut names = ArchiveNamespace::default();
        let started = std::time::Instant::now();
        for index in 0..count {
            validate_archive_payload_name(&mut names, &format!("f{index}.bin"), false, || false)
                .unwrap();
        }
        assert_eq!(names.lookups, count * 2);
        assert_eq!(names.entries.len(), count);
        assert!(names.parents.is_empty());
        let cancel_start = std::time::Instant::now();
        assert_eq!(
            validate_archive_payload_name(&mut names, "cancel.bin", false, || true).unwrap_err(),
            "ARCHIVE_CANCELLED"
        );
        assert_eq!(names.entries.len(), count);
        println!(
            "R16_NAMESPACE: count={count} lookups={} elapsed_us={} cancel_us={}",
            names.lookups,
            started.elapsed().as_micros(),
            cancel_start.elapsed().as_micros()
        );
    }
}

#[test]
fn r16_namespace_rejects_file_directory_conflicts_in_both_orders() {
    for sequence in [
        [("a", false), ("a/b", false)],
        [("a/b", false), ("a", false)],
        [("a", true), ("A", false)],
    ] {
        let mut names = ArchiveNamespace::default();
        validate_archive_payload_name(&mut names, sequence[0].0, sequence[0].1, || false).unwrap();
        assert!(
            validate_archive_payload_name(&mut names, sequence[1].0, sequence[1].1, || false)
                .is_err()
        );
    }
    let mut names = ArchiveNamespace::default();
    validate_archive_payload_name(&mut names, "a/b", false, || false).unwrap();
    validate_archive_payload_name(&mut names, "a/", true, || false).unwrap();
    let mut polls = 0;
    assert!(
        validate_archive_payload_name(&mut names, "new/deep/file", false, || {
            polls += 1;
            polls == 2
        })
        .is_err()
    );
    assert!(!names.parents.contains("new"));
}

#[test]
fn audit2_zip_namespace_rejects_collisions_and_keeps_marker_payload() {
    let mut names = ArchiveNamespace::default();
    let validate_archive_payload_name = |names: &mut ArchiveNamespace, name: &str, directory| {
        super::validate_archive_payload_name(names, name, directory, || false)
    };
    assert!(validate_archive_payload_name(&mut names, ".mdi-archive-owner.json", false).is_ok());
    assert!(validate_archive_payload_name(&mut names, ".MDI-ARCHIVE-OWNER.JSON", false).is_err());
    assert!(validate_archive_payload_name(&mut names, "a/b", false).is_ok());
    assert!(validate_archive_payload_name(&mut names, "a", false).is_err());
    assert!(validate_archive_payload_name(&mut names, "a/b/child", false).is_err());
    assert!(validate_archive_payload_name(&mut names, "../outside", false).is_err());
    assert!(validate_archive_payload_name(&mut names, "trailing.", false).is_err());
}

#[test]
fn audit2_no_replace_preserves_concurrent_target_and_source() {
    let root = std::env::temp_dir().join(format!("mdi-audit2-commit-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    for kind in ["file", "directory"] {
        let source = root.join(format!("{kind}-source"));
        let target = root.join(format!("{kind}-target"));
        if kind == "file" {
            std::fs::write(&source, b"source").unwrap();
        } else {
            std::fs::create_dir(&source).unwrap();
            std::fs::write(source.join("payload"), b"source").unwrap();
        }
        assert!(!target.exists());
        // 존재 검사 뒤 다른 주체가 만든 대상을 확정 시점에 보존한다.
        std::fs::write(&target, b"other-owner").unwrap();
        assert!(rename_no_replace(&source, &target).is_err());
        assert_eq!(std::fs::read(&target).unwrap(), b"other-owner");
        assert!(source.exists());
    }
    std::fs::remove_dir_all(root).unwrap();
}
