use crate::engine::model::{FileEntry, ScanResult, Stats};
use crate::engine::similarity::assign_groups_with_progress;
use chrono::{DateTime, Utc};
use jwalk::WalkDir;
use rayon::prelude::*;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;
use xxhash_rust::xxh3::xxh3_128;

// ============================================================
// [v1.0.0] 고성능 스캐너 엔진
//
// 2단계 파이프라인:
//   Stage 1: 파일 수집 + 해싱 (rayon 병렬, 배치 단위 프로그레스)
//   Stage 2: 유사도 분석 + 그룹핑 (별도 프로그레스 콜백)
//
// Stage 2의 콜백은 scan_path_with_grouping_progress()로 전달
// ============================================================

// [v0.2.0] 스캔 취소를 위한 전역 플래그
static SCAN_CANCELLED: AtomicBool = AtomicBool::new(false);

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

fn compute_hashes(path: &Path, size: u64) -> std::io::Result<(String, String, String)> {
    let segment = 4096usize;
    let head = read_segment(path, 0, segment)?;
    let tail_start = if size > segment as u64 {
        size - segment as u64
    } else {
        0
    };
    let tail = read_segment(path, tail_start, segment)?;
    let head_hash = to_hex(xxh3_128(&head));
    let tail_hash = to_hex(xxh3_128(&tail));
    let mut merged = Vec::with_capacity(head.len() + tail.len());
    merged.extend_from_slice(&head);
    merged.extend_from_slice(&tail);
    let hash = to_hex(xxh3_128(&merged));
    Ok((hash, head_hash, tail_hash))
}

fn format_time(time: std::time::SystemTime) -> String {
    let datetime: DateTime<Utc> = time.into();
    datetime.format("%Y-%m-%d %H:%M").to_string()
}

fn build_entry(path: &Path) -> Result<FileEntry, String> {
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
    let (hash, head_hash, tail_hash) = compute_hashes(path, size).map_err(|err| err.to_string())?;
    let id = to_hex(xxh3_128(path.to_string_lossy().as_bytes()));
    Ok(FileEntry {
        id,
        name: file_name,
        path: path.to_string_lossy().to_string(),
        size_bytes: size,
        date: modified,
        hash,
        head_hash,
        tail_hash,
        score: 0.0,
        group_id: "g0".to_string(),
    })
}

fn collect_paths(root: &Path) -> Vec<PathBuf> {
    WalkDir::new(root)
        .into_iter()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| entry.path().to_path_buf())
        .collect()
}

/// [v1.1.0] 스캔 + 그룹핑 통합 함수 (zstd 캐시 지원, 2단계 프로그레스)
///
/// - on_scan_progress(processed, total): 파일 해싱 진행률
/// - on_group_progress(processed, total, phase): 그룹핑 진행률
///   phase: "hash" | "index" | "compare" | "merge" | "finalize" | "done"
///
/// 캐시 동작:
///   1. 이전 스캔 캐시가 있으면 로드 (zstd 해제 → bincode 역직렬화)
///   2. 각 파일의 (modified_time, size) 비교 → 캐시 히트면 해싱 건너뜀
///   3. 변경/신규 파일만 해싱 수행
///   4. 그룹핑은 항상 재실행 (파일 구성이 바뀔 수 있으므로)
///   5. 결과를 캐시에 저장 (bincode 직렬화 → zstd 압축)
pub fn scan_path_with_grouping_progress<F1, F2>(
    root: &Path,
    on_scan_progress: F1,
    on_group_progress: F2,
) -> Result<ScanResult, String>
where
    F1: FnMut(usize, usize) + Send + Sync,
    F2: Fn(usize, usize, &str) + Send + Sync,
{
    use crate::engine::cache::{
        get_modified_secs, is_cache_hit, load_cache, save_cache, CachedFileEntry,
    };
    use std::collections::HashMap;

    let paths = collect_paths(root);
    let total = paths.len();

    // 취소 플래그 초기화
    reset_scan_cancel();

    // === 캐시 로드 (실패해도 계속 진행 — Full Scan 폴백) ===
    let cached = load_cache(root);
    let cache_map: HashMap<String, CachedFileEntry> = cached.map(|c| c.entries).unwrap_or_default();
    let cache_loaded = !cache_map.is_empty();

    // === Stage 1: 파일 수집 + 해싱 (캐시 히트 시 건너뜀) ===
    let processed = AtomicUsize::new(0);
    let last_reported = AtomicUsize::new(0);
    let progress_callback = Mutex::new(on_scan_progress);
    let cache_hits = AtomicUsize::new(0);
    const BATCH_SIZE: usize = 100;

    // 캐시 맵을 Arc로 래핑하여 병렬 스레드에서 공유
    let cache_ref = &cache_map;

    let files: Vec<FileEntry> = paths
        .par_iter()
        .filter_map(|path| {
            if is_scan_cancelled() {
                return None;
            }

            let path_str = path.to_string_lossy().to_string();

            // 캐시 히트 확인: modified_time + size가 일치하면 해싱 건너뜀
            let entry = if cache_loaded {
                if let Some(cached_entry) = cache_ref.get(&path_str) {
                    let current_modified = get_modified_secs(path);
                    let current_size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);

                    if is_cache_hit(cached_entry, current_modified, current_size) {
                        // 캐시 히트! 해싱 건너뜀 (I/O 제거)
                        cache_hits.fetch_add(1, Ordering::Relaxed);
                        Some(cached_entry.entry.clone())
                    } else {
                        // 캐시 미스 — 파일이 변경됨, 재해싱
                        build_entry(path).ok()
                    }
                } else {
                    // 캐시에 없는 신규 파일, 해싱 수행
                    build_entry(path).ok()
                }
            } else {
                // 캐시 없음 — Full Scan
                build_entry(path).ok()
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
    if is_scan_cancelled() {
        return Err("Scan cancelled".to_string());
    }

    // 최종 스캔 프로그레스
    if let Ok(mut callback) = progress_callback.lock() {
        callback(total, total);
    }

    // === Stage 2: 유사도 분석 + 그룹핑 (항상 재실행) ===
    let mut files = files;
    let groups = assign_groups_with_progress(&mut files, on_group_progress);

    // === 캐시 저장 (스캔 결과를 zstd 압축하여 보존) ===
    let mut new_cache: HashMap<String, CachedFileEntry> = HashMap::with_capacity(files.len());
    for file in &files {
        let path = Path::new(&file.path);
        let modified = get_modified_secs(path);
        new_cache.insert(
            file.path.clone(),
            CachedFileEntry {
                modified_secs: modified,
                size_bytes: file.size_bytes,
                entry: file.clone(),
            },
        );
    }
    // 캐시 저장 실패해도 스캔 결과에 영향 없음
    save_cache(root, &new_cache);

    let hits = cache_hits.load(Ordering::Relaxed);
    let stats = Stats {
        scanned: files.len(),
        groups,
        // [v1.1.0] 캐시 히트 수를 memory_mb 필드에 임시 저장 (UI에서 참고용)
        memory_mb: hits as u32,
    };
    Ok(ScanResult { files, stats })
}

/// [v0.2.0] 기존 호환: 스캔 전용 (그룹핑 프로그레스 없음)
pub fn scan_path_with_progress<F>(root: &Path, on_progress: F) -> Result<ScanResult, String>
where
    F: FnMut(usize, usize) + Send + Sync,
{
    scan_path_with_grouping_progress(root, on_progress, |_, _, _| {})
}

/// 기본 스캔 (프로그레스 없음)
pub fn scan_path(root: &Path) -> Result<ScanResult, String> {
    scan_path_with_grouping_progress(root, |_, _| {}, |_, _, _| {})
}
