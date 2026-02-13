use crate::engine::model::FileEntry;
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering};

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
    let len_diff = if a_len > b_len {
        a_len - b_len
    } else {
        b_len - a_len
    };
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

    for i in 0..=s_len {
        prev[i] = i;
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

/// [v1.0.0] 고성능 3단계 그룹핑 (프로그레스 콜백 포함)
pub fn assign_groups_with_progress<F>(files: &mut [FileEntry], on_progress: F) -> usize
where
    F: Fn(usize, usize, &str) + Send + Sync,
{
    let n = files.len();
    if n == 0 {
        return 0;
    }

    // === Phase 1: 해시 기반 완전 일치 그룹핑 (O(n)) ===
    on_progress(0, n, "hash");

    let mut parent: Vec<usize> = (0..n).collect();
    let mut scores = vec![0.0f32; n];

    // 같은 hash를 가진 파일들은 즉시 그룹핑 (완전 동일 파일)
    let mut hash_groups: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, file) in files.iter().enumerate() {
        hash_groups.entry(&file.hash).or_default().push(i);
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

    // === Phase 3: rayon 병렬 유사도 비교 ===
    on_progress(n / 3, n, "compare");

    // [v1.0.0] 후보 쌍 수집 (중복 제거, index < other 보장)
    let mut candidate_pairs: Vec<(usize, usize)> = Vec::new();
    let mut seen_pairs: HashSet<(usize, usize)> = HashSet::new();

    for i in 0..n {
        for token in &tokens_list[i] {
            if let Some(list) = token_index.get(token.as_str()) {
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
                }
            }
        }
    }

    let total_pairs = candidate_pairs.len();
    let processed_pairs = AtomicUsize::new(0);

    // [v1.0.0] rayon 병렬 비교 → 결과 수집
    let results: Vec<(usize, usize, f32)> = candidate_pairs
        .par_iter()
        .filter_map(|&(i, j)| {
            // 프로그레스 업데이트 (1000쌍마다)
            let done = processed_pairs.fetch_add(1, Ordering::Relaxed) + 1;
            if done % 1000 == 0 || done == total_pairs {
                let overall = (n / 3) + (done * 2 * n / (3 * total_pairs.max(1)));
                on_progress(overall.min(n), n, "compare");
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

            // Case 1: 해시 완전 일치 (내용이 동일한 파일)
            if hash_match && files[i].size_bytes == files[j].size_bytes {
                final_score = 1.0;
            }
            // Case 2: 해시 일치 + 유사한 이름
            else if hash_match && jac >= 0.3 {
                final_score = 0.95;
            }
            // Case 3: 높은 Jaccard 유사도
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

    // === Union-Find 병합 ===
    on_progress(n * 9 / 10, n, "merge");

    for (i, j, score) in results {
        union(&mut parent, i, j);
        scores[i] = scores[i].max(score);
        scores[j] = scores[j].max(score);
    }

    // === 최종 그룹 ID 할당 ===
    on_progress(n * 95 / 100, n, "finalize");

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

    group_sizes.values().filter(|&&size| size > 1).count()
}

/// [v1.0.0] 기존 호환: 프로그레스 없는 버전
pub fn assign_groups(files: &mut [FileEntry]) -> usize {
    assign_groups_with_progress(files, |_, _, _| {})
}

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
