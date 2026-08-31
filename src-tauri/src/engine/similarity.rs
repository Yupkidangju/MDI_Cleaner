use crate::engine::model::FileEntry;
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

const MAX_TOKEN_FREQUENCY: usize = 512;
const MAX_CANDIDATE_PAIRS: usize = 1_000_000;

pub struct GroupingOutcome {
    pub groups: usize,
    pub complete: bool,
    pub warnings: Vec<String>,
    pub candidate_pairs: usize,
}

// ============================================================
// [v1.0.0] 고성능 유사도 분석 엔진 — 전면 재작성
//
// 3단계 그룹핑 파이프라인:
//   Phase 1: 해시 기반 완전 일치 그룹핑 (즉시, O(n))
//   Phase 2: 크기 + 확장자 기반 프리필터링 (빠름, O(n))
//   Phase 3: 토큰 기반 유사도 비교 (Jaccard + 편집 거리, rayon 병렬)
//
// 핵심 최적화:
//   - 인버티드 인덱스로 후보 쌍 축소 (전체 n² → 후보 쌍만)
//   - 크기 차이 ±50% 초과하면 비교 skip (동일 파일이면 크기가 비슷)
//   - 편집 거리는 임계값 초과 즉시 중단 (early exit)
//   - rayon 병렬 비교로 CPU 코어 100% 활용
//   - 프로그레스 콜백 지원 (UI에 진행률 표시)
// ============================================================

/// 파일 이름 정규화: 확장자 제거 → 소문자 → 특수문자를 공백으로
fn normalize_name(name: &str) -> String {
    let base = name.rsplit_once('.').map(|(stem, _)| stem).unwrap_or(name);
    let cleaned: String = base
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch > '\x7f' {
                // [v1.0.0] 유니코드 문자(한국어/일본어/중국어) 보존
                ch.to_lowercase().next().unwrap_or(ch)
            } else {
                ' '
            }
        })
        .collect();
    cleaned
        .split_whitespace()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// 토큰화: 정규화된 이름을 공백으로 분리
fn tokenize_name(name: &str) -> Vec<String> {
    normalize_name(name)
        .split_whitespace()
        .map(|token| token.to_string())
        .collect()
}

/// 파일 확장자 추출 (소문자)
fn get_extension(name: &str) -> String {
    name.rsplit_once('.')
        .map(|(_, ext)| ext.to_lowercase())
        .unwrap_or_default()
}

/// Jaccard 유사도 계산
fn jaccard_score(a: &HashSet<String>, b: &HashSet<String>) -> f32 {
    if a.is_empty() && b.is_empty() {
        return 0.0;
    }
    let intersection = a.intersection(b).count() as f32;
    let union = a.union(b).count() as f32;
    if union == 0.0 {
        0.0
    } else {
        intersection / union
    }
}

/// [v1.0.0] 최적화된 편집 거리 — early exit 지원
/// max_distance를 초과하면 즉시 반환하여 불필요한 연산 방지
fn levenshtein_bounded(a: &str, b: &str, max_distance: usize) -> usize {
    if a == b {
        return 0;
    }
    let a_len = a.len();
    let b_len = b.len();

    // 길이 차이만으로 임계값 초과하면 즉시 반환
    let len_diff = a_len.abs_diff(b_len);
    if len_diff > max_distance {
        return max_distance + 1;
    }

    // 짧은 문자열 기준으로 1행만 사용 (메모리 최적화)
    let (short, long, s_len, l_len) = if a_len <= b_len {
        (a.as_bytes(), b.as_bytes(), a_len, b_len)
    } else {
        (b.as_bytes(), a.as_bytes(), b_len, a_len)
    };

    let mut prev = vec![0usize; s_len + 1];
    let mut curr = vec![0usize; s_len + 1];

    for (i, value) in prev.iter_mut().enumerate().take(s_len + 1) {
        *value = i;
    }

    for j in 1..=l_len {
        curr[0] = j;
        let mut min_in_row = curr[0];

        for i in 1..=s_len {
            let cost = if short[i - 1] == long[j - 1] { 0 } else { 1 };
            curr[i] = std::cmp::min(
                std::cmp::min(prev[i] + 1, curr[i - 1] + 1),
                prev[i - 1] + cost,
            );
            min_in_row = std::cmp::min(min_in_row, curr[i]);
        }

        // [v1.0.0] Early exit: 이 행의 최솟값이 이미 임계값 초과 시 중단
        if min_in_row > max_distance {
            return max_distance + 1;
        }

        std::mem::swap(&mut prev, &mut curr);
    }

    prev[s_len]
}

// [v2.1.0-alpha.7] 미사용 비취소 그룹핑 API를 삭제했다.
// 삭제 사유: 취소를 지원하는 assign_groups_with_progress_cancelable로 통합됐다.

/// [Phase 3A] scanId 세션 취소를 Stage 2 그룹핑 내부에서도 즉시 반영하는 버전입니다.
pub fn assign_groups_with_progress_cancelable<F, C>(
    files: &mut [FileEntry],
    on_progress: F,
    should_cancel: C,
) -> Result<GroupingOutcome, String>
where
    F: Fn(usize, usize, &str) + Send + Sync,
    C: Fn() -> bool + Send + Sync,
{
    let n = files.len();
    if n == 0 {
        return Ok(GroupingOutcome {
            groups: 0,
            complete: true,
            warnings: Vec::new(),
            candidate_pairs: 0,
        });
    }
    if should_cancel() {
        return Err("Scan cancelled".to_string());
    }

    // === Phase 1: 해시 기반 완전 일치 그룹핑 (O(n)) ===
    on_progress(0, n, "hash");

    let mut parent: Vec<usize> = (0..n).collect();
    let mut scores = vec![0.0f32; n];

    // 전체 content hash와 크기가 같은 현재 검증 항목만 exact 그룹으로 묶는다.
    let mut hash_groups: HashMap<(u64, &str), Vec<usize>> = HashMap::new();
    for (i, file) in files.iter().enumerate() {
        if file.exact_verified && !file.hash.is_empty() {
            hash_groups
                .entry((file.size_bytes, file.hash.as_str()))
                .or_default()
                .push(i);
        }
    }

    for group in hash_groups.values() {
        if group.len() >= 2 {
            let root = group[0];
            for &other in &group[1..] {
                union(&mut parent, root, other);
                scores[root] = 1.0;
                scores[other] = 1.0;
            }
        }
    }

    on_progress(n / 4, n, "hash");
    if should_cancel() {
        return Err("Scan cancelled".to_string());
    }

    // === Phase 2: 사전 데이터 준비 + 인버티드 인덱스 ===
    on_progress(n / 4, n, "index");

    let normalized_names: Vec<String> = files.iter().map(|f| normalize_name(&f.name)).collect();
    let tokens_list: Vec<Vec<String>> = files.iter().map(|f| tokenize_name(&f.name)).collect();
    let token_sets: Vec<HashSet<String>> = tokens_list
        .iter()
        .map(|tokens| tokens.iter().cloned().collect())
        .collect();
    let extensions: Vec<String> = files.iter().map(|f| get_extension(&f.name)).collect();

    // 인버티드 인덱스: 토큰 → 해당 토큰을 가진 파일 인덱스 목록
    let mut token_index: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, tokens) in tokens_list.iter().enumerate() {
        for token in tokens {
            token_index.entry(token.as_str()).or_default().push(i);
        }
    }

    on_progress(n / 3, n, "index");
    if should_cancel() {
        return Err("Scan cancelled".to_string());
    }

    // === Phase 3: rayon 병렬 유사도 비교 ===
    on_progress(n / 3, n, "compare");

    // [v1.0.0] 후보 쌍 수집 (중복 제거, index < other 보장)
    let mut candidate_pairs: Vec<(usize, usize)> = Vec::new();
    let mut seen_pairs: HashSet<(usize, usize)> = HashSet::new();
    let mut complete = true;
    let mut warnings = Vec::new();
    let mut skipped_tokens = HashSet::new();

    'candidates: for i in 0..n {
        if should_cancel() {
            return Err("Scan cancelled".to_string());
        }
        for token in &tokens_list[i] {
            if let Some(list) = token_index.get(token.as_str()) {
                if list.len() > MAX_TOKEN_FREQUENCY {
                    complete = false;
                    if skipped_tokens.insert(token.as_str()) {
                        warnings.push(format!(
                            "TOKEN_FREQUENCY_LIMIT: token={}, files={}",
                            token,
                            list.len()
                        ));
                    }
                    continue;
                }
                for &other in list {
                    if other <= i {
                        continue;
                    }
                    let pair = (i, other);
                    if seen_pairs.contains(&pair) {
                        continue;
                    }

                    // [v1.0.0] 프리필터: 크기 차이 ±50% 초과 시 skip
                    let (sa, sb) = (files[i].size_bytes, files[other].size_bytes);
                    if sa > 0 && sb > 0 {
                        let ratio = if sa > sb {
                            sa as f64 / sb as f64
                        } else {
                            sb as f64 / sa as f64
                        };
                        if ratio > 1.5 {
                            continue;
                        }
                    }

                    seen_pairs.insert(pair);
                    candidate_pairs.push(pair);
                    if candidate_pairs.len() >= MAX_CANDIDATE_PAIRS {
                        complete = false;
                        warnings.push(format!("CANDIDATE_PAIR_LIMIT: {}", MAX_CANDIDATE_PAIRS));
                        break 'candidates;
                    }
                }
            }
        }
    }

    let total_pairs = candidate_pairs.len();
    let processed_pairs = AtomicUsize::new(0);
    let last_progress_emit = Mutex::new(std::time::Instant::now());

    // [v1.0.0] rayon 병렬 비교 → 결과 수집
    let results: Vec<(usize, usize, f32)> = candidate_pairs
        .par_iter()
        .filter_map(|&(i, j)| {
            if should_cancel() {
                return None;
            }
            // 진행 이벤트는 latest-only 150ms budget을 적용한다.
            let done = processed_pairs.fetch_add(1, Ordering::Relaxed) + 1;
            if done.is_multiple_of(1024) || done == total_pairs {
                if let Ok(mut last_emit) = last_progress_emit.lock() {
                    if done == total_pairs
                        || last_emit.elapsed() >= std::time::Duration::from_millis(150)
                    {
                        let overall = (n / 3) + (done * 2 * n / (3 * total_pairs.max(1)));
                        on_progress(overall.min(n), n, "compare");
                        *last_emit = std::time::Instant::now();
                    }
                }
            }

            // Jaccard 유사도 계산
            let jac = jaccard_score(&token_sets[i], &token_sets[j]);

            // [v1.0.0] 다차원 유사도 점수 계산
            // 기준 1: Jaccard 유사도 (이름 토큰 기반)
            // 기준 2: 정규화된 편집 거리 (오타·숫자 변형 감지)
            // 기준 3: 해시 일치 (Head+Tail 내용 기반)
            // 기준 4: 확장자 일치 보너스
            let norm_a = &normalized_names[i];
            let norm_b = &normalized_names[j];
            let max_len = norm_a.len().max(norm_b.len());

            // [v1.0.0] 편집 거리 임계값: 이름 길이의 30% 이내만 허용
            let max_dist = (max_len * 3 / 10).max(2);
            let dist = levenshtein_bounded(norm_a, norm_b, max_dist);
            let edit_ratio = if max_len == 0 {
                0.0
            } else {
                dist as f32 / max_len as f32
            };

            // 해시 일치 확인
            let hash_match = files[i].head_hash == files[j].head_hash
                && files[i].tail_hash == files[j].tail_hash;

            // 확장자 일치 보너스
            let same_ext = !extensions[i].is_empty() && extensions[i] == extensions[j];

            // [v1.0.0] 통합 유사도 점수 계산
            let mut final_score: f32 = 0.0;

            // edge hash는 exact가 아니라 heuristic 신호로만 사용한다.
            if hash_match && jac >= 0.3 {
                final_score = 0.95;
            }
            // 높은 Jaccard 유사도
            else if jac >= 0.85 {
                final_score = jac;
            }
            // Case 4: 중간 Jaccard + 낮은 편집 거리
            else if jac >= 0.6 && edit_ratio <= 0.25 {
                final_score = (jac * 0.7 + (1.0 - edit_ratio) * 0.3).min(0.95);
            }
            // Case 5: 중간 Jaccard + 같은 확장자
            else if jac >= 0.5 && same_ext && edit_ratio <= 0.3 {
                final_score = (jac * 0.6 + (1.0 - edit_ratio) * 0.3 + 0.1).min(0.9);
            }

            // 임계값: 0.5 이상만 그룹핑 대상
            if final_score >= 0.5 {
                Some((i, j, final_score))
            } else {
                None
            }
        })
        .collect();

    if should_cancel() {
        return Err("Scan cancelled".to_string());
    }

    // === Union-Find 병합 ===
    on_progress(n * 9 / 10, n, "merge");
    if should_cancel() {
        return Err("Scan cancelled".to_string());
    }

    for (i, j, score) in results {
        union(&mut parent, i, j);
        scores[i] = scores[i].max(score);
        scores[j] = scores[j].max(score);
    }

    // === 최종 그룹 ID 할당 ===
    on_progress(n * 95 / 100, n, "finalize");
    if should_cancel() {
        return Err("Scan cancelled".to_string());
    }

    let mut group_ids: HashMap<usize, String> = HashMap::new();
    let mut group_sizes: HashMap<String, usize> = HashMap::new();
    let mut counter = 1;
    for (index, file) in files.iter_mut().enumerate() {
        let root = find(index, &mut parent);
        let group_id = group_ids.entry(root).or_insert_with(|| {
            let value = format!("g{counter}");
            counter += 1;
            value
        });
        file.group_id = group_id.clone();
        file.score = scores[index];
        *group_sizes.entry(group_id.clone()).or_insert(0) += 1;
    }

    on_progress(n, n, "done");

    Ok(GroupingOutcome {
        groups: group_sizes.values().filter(|&&size| size > 1).count(),
        complete,
        warnings,
        candidate_pairs: total_pairs,
    })
}

// [v2.1.0-alpha.7] 미사용 프로그레스 없는 그룹핑 API를 삭제했다.
// 삭제 사유: 호출자가 없는 호환 래퍼로 경고와 유지보수 비용만 남겼다.

// === Union-Find 유틸리티 ===
fn find(mut index: usize, parent: &mut [usize]) -> usize {
    let mut root = index;
    while parent[root] != root {
        root = parent[root];
    }
    // 경로 압축
    while parent[index] != index {
        let next = parent[index];
        parent[index] = root;
        index = next;
    }
    root
}

fn union(parent: &mut [usize], a: usize, b: usize) {
    let root_a = find(a, parent);
    let root_b = find(b, parent);
    if root_a != root_b {
        parent[root_b] = root_a;
    }
}

#[cfg(test)]
mod tests {
    use super::assign_groups_with_progress_cancelable;
    use crate::engine::model::FileEntry;
    use std::time::Instant;

    fn fixture(index: usize) -> FileEntry {
        FileEntry {
            id: format!("id-{index}"),
            name: format!("common token {index}.txt"),
            path: format!("C:/fixture/{index}.txt"),
            size_bytes: 10,
            date: String::new(),
            hash: format!("full-{index}"),
            candidate_hash: "edge".to_string(),
            head_hash: "head".to_string(),
            tail_hash: "tail".to_string(),
            modified_ticks: index.to_string(),
            creation_ticks: index.to_string(),
            volume_id: "volume".to_string(),
            file_id: format!("file-{index}"),
            exact_verified: true,
            score: 0.0,
            group_id: "g0".to_string(),
        }
    }

    #[test]
    fn 고빈도_token은_candidate_pair를_무제한_생성하지_않고_incomplete를_표시한다() {
        let mut files: Vec<_> = (0..513).map(fixture).collect();
        let outcome = assign_groups_with_progress_cancelable(&mut files, |_, _, _| {}, || false)
            .expect("bounded grouping 실패");
        assert!(!outcome.complete);
        assert!(outcome
            .warnings
            .iter()
            .any(|warning| warning.contains("TOKEN_FREQUENCY_LIMIT")));
        assert!(outcome.candidate_pairs <= 1_000_000);
    }

    #[test]
    fn 공통_token_100k는_candidate_budget_안에서_종료한다() {
        let mut files: Vec<_> = (0..100_000).map(fixture).collect();
        let started = Instant::now();
        let outcome = assign_groups_with_progress_cancelable(&mut files, |_, _, _| {}, || false)
            .expect("100k bounded grouping 실패");
        let elapsed = started.elapsed();

        assert!(!outcome.complete);
        assert!(outcome.candidate_pairs <= 1_000_000);
        assert!(outcome
            .warnings
            .iter()
            .any(|warning| warning.contains("TOKEN_FREQUENCY_LIMIT")));
        eprintln!(
            "100k adversarial grouping: {:?}, candidate_pairs={}",
            elapsed, outcome.candidate_pairs
        );
    }
}
