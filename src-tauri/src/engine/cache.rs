// ============================================================
// [v1.1.0] zstd + bincode 캐시 엔진
//
// 스캔 결과를 zstd 압축 + bincode 직렬화로 캐싱하여
// 동일 폴더 재스캔 시 변경된 파일만 해싱합니다.
//
// 캐시 무효화 전략:
//   (path, modified_time, size_bytes) 3tuple이 모두 일치하면 캐시 히트
//   하나라도 다르면 재해싱 수행
//
// 캐시 파일 위치: %APPDATA%/mdi-cleaner/cache/{경로해시}.mdc.zst
// ============================================================

use crate::engine::model::FileEntry;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::{BufReader, BufWriter};
use std::path::{Path, PathBuf};
use xxhash_rust::xxh3::xxh3_128;

/// 캐시에 저장되는 개별 파일 엔트리
/// modified_time + size_bytes로 변경 여부를 판단합니다.
#[derive(Serialize, Deserialize, Clone)]
pub struct CachedFileEntry {
    /// 파일 수정 시각 (UNIX timestamp, 초 단위)
    pub modified_secs: i64,
    /// 파일 크기 (바이트)
    pub size_bytes: u64,
    /// 스캔 결과 (해시, 메타데이터 포함)
    pub entry: FileEntry,
}

/// 폴더 단위 캐시 구조
/// path → CachedFileEntry 매핑
#[derive(Serialize, Deserialize)]
pub struct ScanCache {
    /// 캐시 버전 (포맷 변경 시 무효화용)
    pub version: u32,
    /// 스캔 루트 경로
    pub root_path: String,
    /// 파일 경로 → 캐시 엔트리
    pub entries: HashMap<String, CachedFileEntry>,
}

/// 현재 캐시 포맷 버전
/// 구조가 바뀌면 이 숫자를 올려서 기존 캐시를 자동 무효화합니다.
const CACHE_VERSION: u32 = 1;

/// 캐시 디렉토리 경로를 반환합니다.
/// %APPDATA%/mdi-cleaner/cache/ (없으면 생성)
fn cache_dir() -> Option<PathBuf> {
    let base = dirs::data_dir()?; // Windows: %APPDATA%
    let dir = base.join("mdi-cleaner").join("cache");
    fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

/// 루트 경로를 해싱하여 캐시 파일명을 생성합니다.
/// 예: "D:\Downloads" → "a1b2c3d4.mdc.zst"
fn cache_file_for(root: &Path) -> Option<PathBuf> {
    let dir = cache_dir()?;
    let hash = xxh3_128(root.to_string_lossy().as_bytes());
    let filename = format!("{:016x}.mdc.zst", hash);
    Some(dir.join(filename))
}

/// 캐시를 로드합니다.
/// 파일이 없거나 손상되었으면 None을 반환합니다 (Full Scan 폴백).
pub fn load_cache(root: &Path) -> Option<ScanCache> {
    let path = cache_file_for(root)?;
    if !path.exists() {
        return None;
    }

    // zstd 디코더 → bincode 역직렬화
    let file = fs::File::open(&path).ok()?;
    let reader = BufReader::new(file);
    let decoder = zstd::stream::Decoder::new(reader).ok()?;
    let cache: ScanCache = bincode::deserialize_from(decoder).ok()?;

    // 버전 검증 — 포맷이 다르면 무효화
    if cache.version != CACHE_VERSION {
        // 구버전 캐시 삭제
        let _ = fs::remove_file(&path);
        return None;
    }

    // 루트 경로 검증
    if cache.root_path != root.to_string_lossy() {
        return None;
    }

    Some(cache)
}

/// 캐시를 저장합니다.
/// 실패해도 스캔 결과에 영향 없음 (캐시는 선택적 최적화).
pub fn save_cache(root: &Path, entries: &HashMap<String, CachedFileEntry>) {
    let cache = ScanCache {
        version: CACHE_VERSION,
        root_path: root.to_string_lossy().to_string(),
        entries: entries.clone(),
    };

    if let Some(path) = cache_file_for(root) {
        // bincode 직렬화 → zstd 인코더 (압축 레벨 3: 속도와 압축률 균형)
        if let Ok(file) = fs::File::create(&path) {
            let writer = BufWriter::new(file);
            if let Ok(encoder) = zstd::stream::Encoder::new(writer, 3) {
                // encoder.auto_finish()로 drop 시 자동 완료
                let mut encoder = encoder.auto_finish();
                let _ = bincode::serialize_into(&mut encoder, &cache);
            }
        }
    }
}

/// 파일의 수정 시각을 UNIX timestamp(초)로 반환합니다.
pub fn get_modified_secs(path: &Path) -> i64 {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .map(|t| {
            t.duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0)
        })
        .unwrap_or(0)
}

/// 캐시 히트 여부를 판단합니다.
/// modified_time + size_bytes가 모두 일치하면 히트 (해싱 건너뜀)
pub fn is_cache_hit(cached: &CachedFileEntry, current_modified: i64, current_size: u64) -> bool {
    cached.modified_secs == current_modified && cached.size_bytes == current_size
}
