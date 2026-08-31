// ============================================================
// [v2.1.0-alpha.7] 크기 제한 JSON + zstd 스캔 캐시
//
// exact 판정 자료를 재사용하려면 고해상도 수정시각, 크기와 파일시스템
// identity가 모두 같아야 한다. 캐시는 선택적 최적화이며 손상·초과·쓰기
// 실패는 전체 스캔으로 안전하게 폴백한다.
// ============================================================

use crate::engine::identity::to_io_path;
use crate::engine::model::FileEntry;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use xxhash_rust::xxh3::xxh3_128;

#[derive(Serialize, Deserialize, Clone)]
pub struct CachedFileEntry {
    pub modified_ticks: String,
    pub creation_ticks: String,
    pub size_bytes: u64,
    pub volume_id: String,
    pub file_id: String,
    pub entry: FileEntry,
}

#[derive(Serialize, Deserialize)]
pub struct ScanCache {
    pub version: u32,
    pub root_path: String,
    pub entries: HashMap<String, CachedFileEntry>,
}

const CACHE_VERSION: u32 = 2;
const MAX_COMPRESSED_CACHE_BYTES: u64 = 32 * 1024 * 1024;
const MAX_DECODED_CACHE_BYTES: u64 = 64 * 1024 * 1024;
const MAX_CACHE_FILES: usize = 64;
const MAX_CACHE_DIRECTORY_BYTES: u64 = 256 * 1024 * 1024;
static CACHE_TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(1);

#[cfg(windows)]
fn atomic_replace_file(source: &Path, target: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{
        MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
    };
    let mut source_wide: Vec<u16> = to_io_path(source).as_os_str().encode_wide().collect();
    source_wide.push(0);
    let mut target_wide: Vec<u16> = to_io_path(target).as_os_str().encode_wide().collect();
    target_wide.push(0);
    let success = unsafe {
        MoveFileExW(
            source_wide.as_ptr(),
            target_wide.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    };
    if success == 0 {
        Err(std::io::Error::last_os_error())
    } else {
        Ok(())
    }
}

#[cfg(not(windows))]
fn atomic_replace_file(source: &Path, target: &Path) -> std::io::Result<()> {
    fs::rename(source, target)
}

fn cache_dir() -> Option<PathBuf> {
    let base = dirs::data_dir()?;
    let dir = base.join("mdi-cleaner").join("cache");
    fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

fn cache_file_for(root: &Path) -> Option<PathBuf> {
    let dir = cache_dir()?;
    let hash = xxh3_128(root.to_string_lossy().as_bytes());
    Some(dir.join(format!("{:016x}.mdc.zst", hash)))
}

pub fn load_cache(root: &Path) -> Option<ScanCache> {
    let path = cache_file_for(root)?;
    if fs::metadata(&path).ok()?.len() > MAX_COMPRESSED_CACHE_BYTES {
        let _ = fs::remove_file(path);
        return None;
    }

    let compressed = fs::read(&path).ok()?;
    let decoded = match decode_cache_payload(&compressed, MAX_DECODED_CACHE_BYTES) {
        Some(decoded) => decoded,
        None => {
            let _ = fs::remove_file(path);
            return None;
        }
    };

    let cache: ScanCache = match serde_json::from_slice(&decoded) {
        Ok(cache) => cache,
        Err(_) => {
            let _ = fs::remove_file(path);
            return None;
        }
    };
    if cache.version != CACHE_VERSION || cache.root_path != root.to_string_lossy() {
        let _ = fs::remove_file(path);
        return None;
    }
    Some(cache)
}

pub fn save_cache(root: &Path, entries: &HashMap<String, CachedFileEntry>) {
    let cache = ScanCache {
        version: CACHE_VERSION,
        root_path: root.to_string_lossy().to_string(),
        entries: entries.clone(),
    };
    let Ok(serialized) = serde_json::to_vec(&cache) else {
        return;
    };
    if serialized.len() as u64 > MAX_DECODED_CACHE_BYTES {
        return;
    }
    let Some(path) = cache_file_for(root) else {
        return;
    };
    let sequence = CACHE_TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let temp = path.with_extension(format!("tmp-{}-{}", std::process::id(), sequence));
    let result = (|| -> std::io::Result<()> {
        let file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)?;
        let mut encoder = zstd::stream::Encoder::new(file, 3)?;
        encoder.write_all(&serialized)?;
        let mut file = encoder.finish()?;
        file.flush()?;
        if file.metadata()?.len() > MAX_COMPRESSED_CACHE_BYTES {
            return Err(std::io::Error::other("compressed cache limit exceeded"));
        }
        drop(file);
        atomic_replace_file(&temp, &path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    prune_cache_directory();
}

fn prune_cache_directory() {
    let Some(dir) = cache_dir() else { return };
    let _ = prune_cache_directory_at(&dir, MAX_CACHE_FILES, MAX_CACHE_DIRECTORY_BYTES);
}

fn decode_cache_payload(compressed: &[u8], max_decoded_bytes: u64) -> Option<Vec<u8>> {
    let decoder = zstd::stream::Decoder::new(std::io::Cursor::new(compressed)).ok()?;
    let mut decoded = Vec::new();
    decoder
        .take(max_decoded_bytes + 1)
        .read_to_end(&mut decoded)
        .ok()?;
    (decoded.len() as u64 <= max_decoded_bytes).then_some(decoded)
}

fn prune_cache_directory_at(dir: &Path, max_files: usize, max_bytes: u64) -> usize {
    let Ok(read_dir) = fs::read_dir(dir) else {
        return 0;
    };
    let mut files: Vec<_> =
        read_dir
            .filter_map(Result::ok)
            .filter_map(|entry| {
                let path = entry.path();
                let metadata = entry.metadata().ok()?;
                (metadata.is_file() && path.extension().is_some_and(|ext| ext == "zst"))
                    .then_some((path, metadata.len(), metadata.modified().ok()))
            })
            .collect();
    files.sort_by_key(|(_, _, modified)| *modified);
    let mut total: u64 = files.iter().map(|(_, size, _)| *size).sum();
    let mut removed = 0usize;
    while files.len() > max_files || total > max_bytes {
        let (path, size, _) = files.remove(0);
        if fs::remove_file(path).is_ok() {
            total = total.saturating_sub(size);
            removed += 1;
        }
    }
    removed
}

pub fn is_cache_hit(
    cached: &CachedFileEntry,
    current_modified: &str,
    current_creation: &str,
    current_size: u64,
    current_volume_id: &str,
    current_file_id: &str,
) -> bool {
    cached.modified_ticks == current_modified
        && cached.creation_ticks == current_creation
        && cached.size_bytes == current_size
        && cached.volume_id == current_volume_id
        && cached.file_id == current_file_id
}

#[cfg(test)]
mod tests {
    use super::{atomic_replace_file, decode_cache_payload, prune_cache_directory_at};

    #[test]
    fn 압축_cache의_decoded_크기가_상한을_넘으면_거부한다() {
        let compressed = zstd::stream::encode_all(&vec![b'x'; 2_048][..], 3)
            .expect("cache 압축 fixture 생성 실패");
        assert!(decode_cache_payload(&compressed, 1_024).is_none());
    }

    #[test]
    fn cache_directory는_개수와_총량_상한으로_eviction한다() {
        let root =
            std::env::temp_dir().join(format!("mdi-cleaner-cache-eviction-{}", std::process::id()));
        std::fs::create_dir_all(&root).expect("cache eviction 폴더 생성 실패");
        for index in 0..4 {
            std::fs::write(root.join(format!("{index}.mdc.zst")), vec![0u8; 16])
                .expect("cache eviction 파일 생성 실패");
        }
        let removed = prune_cache_directory_at(&root, 2, 32);
        let remaining: Vec<_> = std::fs::read_dir(&root)
            .expect("cache eviction 결과 읽기 실패")
            .collect();
        assert_eq!(removed, 2);
        assert_eq!(remaining.len(), 2);
        std::fs::remove_dir_all(root).expect("cache eviction fixture 정리 실패");
    }

    #[test]
    fn atomic_cache_write는_windows에서도_기존_target을_교체한다() {
        let root =
            std::env::temp_dir().join(format!("mdi-cleaner-cache-replace-{}", std::process::id()));
        let target = root.join("cache.mdc.zst");
        let replacement = root.join("cache.tmp");
        std::fs::create_dir_all(&root).expect("cache replace 폴더 생성 실패");
        std::fs::write(&target, b"old").expect("cache old 생성 실패");
        std::fs::write(&replacement, b"new").expect("cache new 생성 실패");
        atomic_replace_file(&replacement, &target).expect("cache atomic replace 실패");
        assert_eq!(
            std::fs::read(&target).expect("cache target 읽기 실패"),
            b"new"
        );
        assert!(!replacement.exists());
        std::fs::remove_dir_all(root).expect("cache replace fixture 정리 실패");
    }
}
