use crate::engine::identity::{
    metadata_is_link_or_reparse, read_path_metadata_identity, to_io_path,
};
use crate::engine::model::{FileEntry, ScanResult, Stats};
use crate::engine::similarity::assign_groups_with_progress_cancelable;
use chrono::{DateTime, Utc};
use rayon::prelude::*;
use std::collections::HashSet;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{LazyLock, Mutex};
use xxhash_rust::xxh3::{xxh3_128, Xxh3};

// ============================================================
// [v1.0.0] 고성능 스캐너 엔진
//
// 2단계 파이프라인:
//   Stage 1: 파일 수집 + 해싱 (rayon 병렬, 배치 단위 프로그레스)
//   Stage 2: 유사도 분석 + 그룹핑 (별도 프로그레스 콜백)
//
// Stage 2의 콜백은 scan_path_with_grouping_progress()로 전달
// ============================================================

// [v0.2.0] 기존 호환용 전역 취소 플래그
static SCAN_CANCELLED: AtomicBool = AtomicBool::new(false);

// [Phase 3A] 탭별 유사도 분석 세션 취소 집합
static CANCELLED_SCAN_IDS: LazyLock<Mutex<HashSet<String>>> =
    LazyLock::new(|| Mutex::new(HashSet::new()));

/// 스캔 취소 플래그를 초기화합니다.
pub fn reset_scan_cancel() {
    SCAN_CANCELLED.store(false, Ordering::SeqCst);
}

/// 스캔이 취소되었는지 확인합니다.
pub fn is_scan_cancelled() -> bool {
    SCAN_CANCELLED.load(Ordering::SeqCst)
}

/// 스캔 취소 플래그를 설정합니다.
pub fn set_scan_cancelled() {
    SCAN_CANCELLED.store(true, Ordering::SeqCst);
}

/// 지정 스캔 세션의 취소 상태를 초기화합니다.
pub fn reset_scan_cancel_for(scan_id: &str) {
    if let Ok(mut cancelled) = CANCELLED_SCAN_IDS.lock() {
        cancelled.remove(scan_id);
    }
}

/// 지정 스캔 세션이 취소되었는지 확인합니다.
pub fn is_scan_cancelled_for(scan_id: &str) -> bool {
    CANCELLED_SCAN_IDS
        .lock()
        .map(|cancelled| cancelled.contains(scan_id))
        .unwrap_or(false)
}

/// 지정 스캔 세션을 취소 상태로 설정합니다.
pub fn set_scan_cancelled_for(scan_id: &str) {
    if let Ok(mut cancelled) = CANCELLED_SCAN_IDS.lock() {
        cancelled.insert(scan_id.to_string());
    }
}

fn to_hex(value: u128) -> String {
    format!("{value:032x}")
}

fn read_segment(path: &Path, start: u64, length: usize) -> std::io::Result<Vec<u8>> {
    let mut file = File::open(path)?;
    if length == 0 {
        return Ok(Vec::new());
    }
    file.seek(SeekFrom::Start(start))?;
    let mut buffer = vec![0u8; length];
    let mut read_bytes = 0usize;
    while read_bytes < length {
        let count = file.read(&mut buffer[read_bytes..])?;
        if count == 0 {
            break;
        }
        read_bytes += count;
    }
    buffer.truncate(read_bytes);
    Ok(buffer)
}

fn compute_hashes(
    path: &Path,
    size: u64,
    mut cancelled: impl FnMut() -> bool,
) -> std::io::Result<(String, String, String, String)> {
    let segment = 4096usize;
    let head = read_segment(path, 0, segment)?;
    let tail_start = size.saturating_sub(segment as u64);
    let tail = read_segment(path, tail_start, segment)?;
    let head_hash = to_hex(xxh3_128(&head));
    let tail_hash = to_hex(xxh3_128(&tail));
    let mut merged = Vec::with_capacity(head.len() + tail.len());
    merged.extend_from_slice(&head);
    merged.extend_from_slice(&tail);
    let candidate_hash = to_hex(xxh3_128(&merged));

    // exact 판정은 edge signature가 아니라 파일 전체를 순차 스트리밍한 해시만 사용한다.
    let mut file = File::open(path)?;
    let mut hasher = Xxh3::new();
    let mut buffer = vec![0u8; 1024 * 1024];
    loop {
        if cancelled() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::Interrupted,
                "Scan cancelled",
            ));
        }
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    let content_hash = to_hex(hasher.digest128());
    Ok((content_hash, candidate_hash, head_hash, tail_hash))
}

fn format_time(time: std::time::SystemTime) -> String {
    let datetime: DateTime<Utc> = time.into();
    datetime.format("%Y-%m-%d %H:%M").to_string()
}

fn build_entry(path: &Path, cancelled: impl FnMut() -> bool) -> Result<FileEntry, String> {
    let identity_before = read_path_metadata_identity(path)?;
    let metadata = std::fs::metadata(path).map_err(|err| err.to_string())?;
    let size = metadata.len();
    let modified = metadata
        .modified()
        .map(format_time)
        .unwrap_or_else(|_| "-".to_string());
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .to_string();
    let (hash, candidate_hash, head_hash, tail_hash) =
        compute_hashes(path, size, cancelled).map_err(|err| err.to_string())?;
    let identity = read_path_metadata_identity(path)?;
    if identity != identity_before {
        return Err("SCAN_IDENTITY_CHANGED".to_string());
    }
    let id = to_hex(xxh3_128(path.to_string_lossy().as_bytes()));
    Ok(FileEntry {
        id,
        name: file_name,
        path: path.to_string_lossy().to_string(),
        size_bytes: size,
        date: modified,
        hash,
        candidate_hash,
        head_hash,
        tail_hash,
        modified_ticks: identity.modified_ticks,
        creation_ticks: identity.creation_ticks,
        volume_id: identity.volume_id,
        file_id: identity.file_id,
        exact_verified: true,
        score: 0.0,
        group_id: "g0".to_string(),
    })
}

fn collect_paths_cancelable<F, G>(
    root: &Path,
    mut is_cancelled: F,
    mut on_progress: G,
) -> Result<Vec<PathBuf>, String>
where
    F: FnMut() -> bool,
    G: FnMut(usize, usize),
{
    let root_metadata = std::fs::symlink_metadata(to_io_path(root))
        .map_err(|error| format!("SCAN_METADATA_FAILED: {}", error))?;
    if metadata_is_link_or_reparse(&root_metadata) {
        return Err(format!("SCAN_LINK_FORBIDDEN: {}", root.to_string_lossy()));
    }
    if !root_metadata.is_dir() {
        return Err("SCAN_ROOT_NOT_DIRECTORY".to_string());
    }

    let mut paths = Vec::new();
    let mut directories = vec![root.to_path_buf()];
    while let Some(directory) = directories.pop() {
        if is_cancelled() {
            return Err("Scan cancelled".to_string());
        }
        let entries = std::fs::read_dir(to_io_path(&directory))
            .map_err(|error| format!("SCAN_DIRECTORY_READ_FAILED: {}", error))?;
        for entry in entries {
            if is_cancelled() {
                return Err("Scan cancelled".to_string());
            }
            let entry = entry.map_err(|error| format!("SCAN_ENTRY_READ_FAILED: {}", error))?;
            let path = directory.join(entry.file_name());
            let metadata = std::fs::symlink_metadata(to_io_path(&path))
                .map_err(|error| format!("SCAN_METADATA_FAILED: {}", error))?;
            if metadata_is_link_or_reparse(&metadata) {
                return Err(format!("SCAN_LINK_FORBIDDEN: {}", path.to_string_lossy()));
            }
            if metadata.is_dir() {
                directories.push(path);
            } else if metadata.is_file() {
                paths.push(path);
                if paths.len().is_multiple_of(100) {
                    on_progress(paths.len(), 0);
                }
            }
        }
    }
    on_progress(paths.len(), paths.len());
    Ok(paths)
}

/// [v1.1.0] 스캔 + 그룹핑 통합 함수 (zstd 캐시 지원, 2단계 프로그레스)
///
/// - on_scan_progress(processed, total): 파일 해싱 진행률
/// - on_group_progress(processed, total, phase): 그룹핑 진행률
///   phase: "hash" | "index" | "compare" | "merge" | "finalize" | "done"
///
/// 캐시 동작:
///   1. 이전 스캔 캐시가 있으면 크기 제한으로 로드 (zstd 해제 → JSON 역직렬화)
///   2. 각 파일의 (modified_time, size) 비교 → 캐시 히트면 해싱 건너뜀
///   3. 변경/신규 파일만 해싱 수행
///   4. 그룹핑은 항상 재실행 (파일 구성이 바뀔 수 있으므로)
///   5. 결과를 원자 cache에 저장 (JSON 직렬화 → zstd 압축)
pub fn scan_path_with_grouping_progress<F1, F2>(
    root: &Path,
    on_scan_progress: F1,
    on_group_progress: F2,
) -> Result<ScanResult, String>
where
    F1: FnMut(usize, usize) + Send + Sync,
    F2: Fn(usize, usize, &str) + Send + Sync,
{
    scan_path_with_grouping_progress_for(root, "", on_scan_progress, on_group_progress)
}

/// [Phase 3A] scanId 단위 취소 상태를 사용하는 스캔 + 그룹핑 통합 함수
pub fn scan_path_with_grouping_progress_for<F1, F2>(
    root: &Path,
    scan_id: &str,
    mut on_scan_progress: F1,
    on_group_progress: F2,
) -> Result<ScanResult, String>
where
    F1: FnMut(usize, usize) + Send + Sync,
    F2: Fn(usize, usize, &str) + Send + Sync,
{
    use crate::engine::cache::{is_cache_hit, load_cache, save_cache, CachedFileEntry};
    use std::collections::HashMap;

    // 취소 플래그 초기화
    // Phase 3A: scanId가 있는 세션은 prepare_scan에서만 초기화하여 즉시 취소 요청을 보존합니다.
    if scan_id.is_empty() {
        reset_scan_cancel();
    }

    let paths = collect_paths_cancelable(
        root,
        || {
            (!scan_id.is_empty() && is_scan_cancelled_for(scan_id))
                || (scan_id.is_empty() && is_scan_cancelled())
        },
        &mut on_scan_progress,
    )?;
    let total = paths.len();

    // === 캐시 로드 (실패해도 계속 진행 — Full Scan 폴백) ===
    let cached = load_cache(root);
    let cache_map: HashMap<String, CachedFileEntry> = cached.map(|c| c.entries).unwrap_or_default();
    let cache_loaded = !cache_map.is_empty();

    // === Stage 1: 파일 수집 + 해싱 (캐시 히트 시 건너뜀) ===
    let processed = AtomicUsize::new(0);
    let last_reported = AtomicUsize::new(0);
    let progress_callback = Mutex::new(on_scan_progress);
    let cache_hits = AtomicUsize::new(0);
    let file_failures = AtomicUsize::new(0);
    let file_warnings = Mutex::new(Vec::new());
    const BATCH_SIZE: usize = 100;

    // 캐시 맵을 Arc로 래핑하여 병렬 스레드에서 공유
    let cache_ref = &cache_map;

    let files: Vec<FileEntry> = paths
        .par_iter()
        .filter_map(|path| {
            if (!scan_id.is_empty() && is_scan_cancelled_for(scan_id))
                || (scan_id.is_empty() && is_scan_cancelled())
            {
                return None;
            }

            let path_str = path.to_string_lossy().to_string();
            let build_checked = || match build_entry(path, || {
                if scan_id.is_empty() {
                    is_scan_cancelled()
                } else {
                    is_scan_cancelled_for(scan_id)
                }
            }) {
                Ok(entry) => Some(entry),
                Err(error) => {
                    file_failures.fetch_add(1, Ordering::Relaxed);
                    if let Ok(mut warnings) = file_warnings.lock() {
                        if warnings.len() < 32 {
                            warnings.push(format!(
                                "SCAN_FILE_FAILED: {}: {}",
                                path.display(),
                                error
                            ));
                        }
                    }
                    None
                }
            };

            // 캐시 히트 확인: modified_time + size가 일치하면 해싱 건너뜀
            let entry = if cache_loaded {
                if let Some(cached_entry) = cache_ref.get(&path_str) {
                    let current_size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
                    let identity = read_path_metadata_identity(path).ok();
                    if identity.as_ref().is_some_and(|identity| {
                        is_cache_hit(
                            cached_entry,
                            &identity.modified_ticks,
                            &identity.creation_ticks,
                            current_size,
                            &identity.volume_id,
                            &identity.file_id,
                        )
                    }) {
                        // 캐시 히트! 해싱 건너뜀 (I/O 제거)
                        cache_hits.fetch_add(1, Ordering::Relaxed);
                        Some(cached_entry.entry.clone())
                    } else {
                        // 캐시 미스 — 파일이 변경됨, 재해싱
                        build_checked()
                    }
                } else {
                    // 캐시에 없는 신규 파일, 해싱 수행
                    build_checked()
                }
            } else {
                // 캐시 없음 — Full Scan
                build_checked()
            };

            // 프로그레스 보고
            let current = processed.fetch_add(1, Ordering::Relaxed) + 1;
            let last = last_reported.load(Ordering::Relaxed);
            if current - last >= BATCH_SIZE || current == total {
                last_reported.store(current, Ordering::Relaxed);
                if let Ok(mut callback) = progress_callback.lock() {
                    callback(current, total);
                }
            }

            entry
        })
        .collect();

    // 취소 확인
    if (!scan_id.is_empty() && is_scan_cancelled_for(scan_id))
        || (scan_id.is_empty() && is_scan_cancelled())
    {
        return Err("Scan cancelled".to_string());
    }

    // 최종 스캔 프로그레스
    if let Ok(mut callback) = progress_callback.lock() {
        callback(total, total);
    }

    // === Stage 2: 유사도 분석 + 그룹핑 (항상 재실행) ===
    let mut files = files;
    let grouping = if scan_id.is_empty() {
        assign_groups_with_progress_cancelable(&mut files, on_group_progress, is_scan_cancelled)?
    } else {
        assign_groups_with_progress_cancelable(&mut files, on_group_progress, || {
            is_scan_cancelled_for(scan_id)
        })?
    };

    // === 캐시 저장 (스캔 결과를 zstd 압축하여 보존) ===
    let mut new_cache: HashMap<String, CachedFileEntry> = HashMap::with_capacity(files.len());
    for file in &files {
        new_cache.insert(
            file.path.clone(),
            CachedFileEntry {
                modified_ticks: file.modified_ticks.clone(),
                creation_ticks: file.creation_ticks.clone(),
                size_bytes: file.size_bytes,
                volume_id: file.volume_id.clone(),
                file_id: file.file_id.clone(),
                entry: file.clone(),
            },
        );
    }
    // 캐시 저장 실패해도 스캔 결과에 영향 없음
    save_cache(root, &new_cache);

    let hits = cache_hits.load(Ordering::Relaxed);
    let stats = Stats {
        scanned: files.len(),
        groups: grouping.groups,
        // [v1.1.0] 캐시 히트 수를 memory_mb 필드에 임시 저장 (UI에서 참고용)
        memory_mb: hits as u32,
        candidate_pairs: grouping.candidate_pairs,
    };
    let failed_count = file_failures.load(Ordering::Relaxed);
    let mut warnings = grouping.warnings;
    if failed_count > 0 {
        warnings.push(format!("SCAN_FILES_FAILED: {failed_count}"));
        if let Ok(details) = file_warnings.into_inner() {
            warnings.extend(details);
        }
    }
    Ok(ScanResult {
        files,
        stats,
        complete: grouping.complete && failed_count == 0,
        warnings,
        scan_id: if scan_id.is_empty() {
            None
        } else {
            Some(scan_id.to_string())
        },
        tab_id: None,
        side: None,
    })
}

// [v2.1.0-alpha.7] 미사용 단일 진행률 스캔 API를 삭제했다.
// 삭제 사유: 그룹핑 진행률을 포함하는 scan_path_with_grouping_progress로 통합됐다.

/// 기본 스캔 (프로그레스 없음)
pub fn scan_path(root: &Path) -> Result<ScanResult, String> {
    scan_path_with_grouping_progress(root, |_, _| {}, |_, _, _| {})
}

#[cfg(test)]
mod tests {
    use super::{collect_paths_cancelable, compute_hashes};

    #[test]
    fn audit2_hash_cancellation_stops_between_chunks() {
        let root = std::env::temp_dir().join(format!("mdi-audit2-hash-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let path = root.join("large.bin");
        std::fs::write(&path, vec![1u8; 4 * 1024 * 1024]).unwrap();
        let mut checks = 0;
        let result = compute_hashes(&path, 4 * 1024 * 1024, || {
            checks += 1;
            checks == 2
        });
        assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::Interrupted);
        assert_eq!(checks, 2);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn audit2_disappeared_file_marks_scan_incomplete() {
        let root = std::env::temp_dir().join(format!("mdi-audit2-missing-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let file = root.join("vanishing.txt");
        std::fs::write(&file, b"fixture").unwrap();
        let mut removed = false;
        let result = super::scan_path_with_grouping_progress_for(
            &root,
            "audit2-missing",
            |processed, total| {
                if !removed && processed == 1 && total == 1 {
                    std::fs::remove_file(&file).unwrap();
                    removed = true;
                }
            },
            |_, _, _| {},
        )
        .unwrap();
        assert!(!result.complete);
        assert!(result.files.is_empty());
        assert!(result
            .warnings
            .iter()
            .any(|warning| warning == "SCAN_FILES_FAILED: 1"));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn 스캔_수집은_취소되면_전체_파일을_열거하지_않는다() {
        let root =
            std::env::temp_dir().join(format!("mdi-cleaner-scan-collect-{}", std::process::id()));
        std::fs::create_dir_all(&root).expect("스캔 수집 테스트 폴더 생성 실패");
        for index in 0..250 {
            std::fs::write(root.join(format!("{index}.txt")), b"x")
                .expect("스캔 수집 테스트 파일 생성 실패");
        }
        let mut checks = 0usize;
        let mut progress = Vec::new();
        let started = std::time::Instant::now();
        let result = collect_paths_cancelable(
            &root,
            || {
                checks += 1;
                checks > 150
            },
            |processed, total| progress.push((processed, total)),
        );
        assert!(result.is_err());
        assert!(checks < 250);
        assert!(progress
            .iter()
            .any(|(processed, total)| *processed >= 100 && *total == 0));
        assert!(started.elapsed() < std::time::Duration::from_millis(500));
        std::fs::remove_dir_all(root).expect("스캔 수집 테스트 폴더 정리 실패");
    }

    #[test]
    fn 같은_edge와_크기라도_중간_내용이_다르면_exact_hash가_달라야_한다() {
        let root =
            std::env::temp_dir().join(format!("mdi-cleaner-exact-middle-{}", std::process::id()));
        std::fs::create_dir_all(&root).expect("exact hash fixture 폴더 생성 실패");
        let left = root.join("left.bin");
        let right = root.join("right.bin");
        let mut left_bytes = vec![b'H'; 4_096];
        left_bytes.extend(std::iter::repeat_n(b'A', 8_192));
        left_bytes.extend(std::iter::repeat_n(b'T', 4_096));
        let mut right_bytes = vec![b'H'; 4_096];
        right_bytes.extend(std::iter::repeat_n(b'B', 8_192));
        right_bytes.extend(std::iter::repeat_n(b'T', 4_096));
        std::fs::write(&left, &left_bytes).expect("left fixture 생성 실패");
        std::fs::write(&right, &right_bytes).expect("right fixture 생성 실패");

        let (left_hash, _, left_head, left_tail) =
            compute_hashes(&left, left_bytes.len() as u64, || false).expect("left hash 실패");
        let (right_hash, _, right_head, right_tail) =
            compute_hashes(&right, right_bytes.len() as u64, || false).expect("right hash 실패");

        assert_eq!(left_head, right_head, "fixture의 head hash가 같아야 합니다");
        assert_eq!(left_tail, right_tail, "fixture의 tail hash가 같아야 합니다");
        assert_ne!(
            left_hash, right_hash,
            "exact hash는 전체 파일의 서로 다른 중간 내용을 구분해야 합니다"
        );
        std::fs::remove_dir_all(root).expect("exact hash fixture 정리 실패");
    }

    #[cfg(windows)]
    #[test]
    fn 스캔_수집은_nested_junction을_따라가지_않고_명시적으로_거부한다() {
        let fixture =
            std::env::temp_dir().join(format!("mdi-cleaner-scan-junction-{}", std::process::id()));
        let root = fixture.join("root");
        let outside = fixture.join("outside");
        let junction = root.join("nested-link");
        std::fs::create_dir_all(&root).expect("junction root 생성 실패");
        std::fs::create_dir_all(&outside).expect("junction outside 생성 실패");
        std::fs::write(outside.join("outside.txt"), b"outside")
            .expect("junction outside 파일 생성 실패");
        let status = std::process::Command::new("cmd.exe")
            .arg("/d")
            .arg("/c")
            .arg("mklink")
            .arg("/J")
            .arg(&junction)
            .arg(&outside)
            .status()
            .expect("junction 생성 command 실행 실패");
        assert!(status.success(), "junction fixture 생성 실패");

        let result = collect_paths_cancelable(&root, || false, |_, _| {});
        std::fs::remove_dir(&junction).expect("junction 항목 정리 실패");
        std::fs::remove_dir_all(&fixture).expect("junction fixture 정리 실패");
        assert!(matches!(result, Err(message) if message.contains("SCAN_LINK_FORBIDDEN")));
    }
}
