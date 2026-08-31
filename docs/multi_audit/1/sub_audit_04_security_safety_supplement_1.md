# Sub Audit Report

## 1. Audit Metadata

- Audit Turn: 1
- Perspective: hash/headHash/tailHash·cache invalidation 정합성과 ScanView auto-select/delete 안전 연결
- User Goal: 서로 다른 파일이 exact duplicate 또는 score 1.0/group으로 오분류되지 않고, 그 결과가 자동 선택·삭제까지 안전하게 이어지는지 검증
- Audit Basis: Standard-backed / Goal-driven
- Standard Path: `C:\LocalDev\rust\MDI_Cleaner\AI_AUDIT_DOC_STANDARD.md`
- Report Contract: `C:\Users\temp\.codex\skills\multi-audit\references\report-contract.md`
- Supplement Of: `C:\LocalDev\rust\MDI_Cleaner\docs\multi_audit\1\sub_audit_04_security_safety.md`
- Audit Date: 2026-08-31 (Asia/Seoul)
- Safety Boundary: 실제 사용자 파일·cache·휴지통 데이터는 변경하지 않음. 기존 안전 테스트만 실행함.

## 2. Assigned Scope

- `scanner.rs`의 `hash`, `head_hash`, `tail_hash` 계산 범위와 exact duplicate 의미
- `similarity.rs`의 hash grouping, score 1.0 부여, group ID 전파
- `cache.rs`의 cache key와 invalidation 조건
- `ScanView.svelte`의 `autoSelectDuplicates()`와 `delete_files` 연결
- `spec.md`, `README.md`, `DESIGN_DECISIONS.md`의 hash/duplicate/auto-select/delete 계약 정합성
- 관련 Rust/JS 테스트가 false-positive·stale-cache·pre-delete revalidation을 잠그는지

## 3. Excluded and Uninspected Scope

- 다른 감사 보고서와 `docs/audit` 실행 로그는 읽지 않음
- 이번 질문과 무관한 Tauri capability/path/archive/network/UI 영역
- `node_modules/`, `src-tauri/target/`, `dist/`, `output/`, `.git/`
- false-positive fixture를 새로 만들거나 source/test를 수정하는 행동 검증
- 실제 사용자의 파일을 변경하는 delete/restore 및 cache 조작

## 4. Evidence Examined

### 문서

- `spec.md`
  - 목표·성공 기준: `:19-32`
  - cache/scan pipeline: `:45-77`
  - `FileEntry` 계약: `:196-224`
  - 유사도 score case: `:363-391`
  - Phase 4E cache·안전 기준: `:547-560`
- `README.md`
  - hash·auto-select·safe delete 기능: `:38-57`, `:98-106`
  - 알고리즘 흐름: `:126-143`
  - 영어 동일 계약: `:166-185`, `:216-224`
- `DESIGN_DECISIONS.md`
  - cache 결정: `:24-38`
  - Head/Tail 4KB 결정과 “확실성” 표현: `:42-54`

### 소스·테스트

- `src-tauri/src/engine/scanner.rs:72-135`, `:138-165`, `:167-323`
- `src-tauri/src/engine/cache.rs:22-135`
- `src-tauri/src/engine/similarity.rs:128-167`, `:198-332`
- `src-tauri/src/main.rs:705-724` (`delete_files`)
- `src/components/ScanView.svelte:482-506`, `:535-602`, `:604-668`, `:927-946`
- `tests/project-contracts.test.mjs`, `tests/virtual-keyboard.test.mjs`
- `src-tauri/src/main.rs` 및 `src-tauri/src/engine/scanner.rs`의 인라인 Rust tests

### 실행 명령 및 결과

- `cargo test --manifest-path src-tauri/Cargo.toml`: 25 passed, 0 failed, 2 ignored
- `npm.cmd test`: 24 passed, 0 failed
- 새 fixture·source/test/config 수정: 없음

## 5. Findings

### [A04-SUP1-F001] Head/Tail 부분 해시가 서로 다른 대용량 파일을 exact duplicate·score 1.0으로 확정함

- Pass: Security
- Pattern: SEC-004 / data integrity
- Area: partial hash semantics / exact grouping
- Severity: Major
- Status: Confirmed
- Summary: `compute_hashes()`의 `hash`는 파일 전체 hash가 아니라 앞 4KiB와 뒤 4KiB를 이어 붙인 값이다. 길이가 8KiB보다 큰 두 파일이 같은 head·tail만 갖고 중간 바이트가 다르면 세 hash가 결정적으로 같아진다. similarity Phase 1은 `file.hash`만으로 size·full content 검증 없이 union하고 모든 구성원에 score 1.0을 부여한다.
- Evidence:
  - `src-tauri/src/engine/scanner.rs:91-102`에서 `segment=4096`, `read_segment(path, 0, segment)`, `read_segment(path, size-4096, segment)`만 수행하고 `xxh3_128(head || tail)`을 `hash`로 저장한다.
  - `src-tauri/src/engine/scanner.rs:110-135`는 이 partial `hash`, `head_hash`, `tail_hash`를 `FileEntry`에 동일한 exact-looking 필드명으로 기록한다.
  - `src-tauri/src/engine/similarity.rs:146-167`은 `HashMap<&str, Vec<usize>>`를 `file.hash`만으로 만들고, 같은 값이면 size 비교 없이 `union()`하며 `scores[root]`와 `scores[other]`를 `1.0`으로 설정한다.
  - 이후 `src-tauri/src/engine/similarity.rs:278-311`도 head/tail 일치와 size를 이용해 score를 계산하지만, 이 검사는 Phase 1에서 이미 union된 partial-hash 그룹을 되돌리지 않는다.
  - `README.md:42`, `:170`은 이를 “XXH3 Partial Hash”라고 설명하지만, `spec.md:31`, `:382-385`는 hash match를 exact duplicate/score 1.0 계약으로 사용한다.
- Expected Basis: `spec.md:31`의 “완전 중복(해시 일치)은 100% 그룹핑”은 서로 다른 파일의 중간 바이트 차이를 exact duplicate로 확정하지 않아야 한다. partial hash를 성능 heuristic으로 유지하려면 exact 상태와 heuristic 상태를 분리해야 한다.
- Actual: 다음 논리적 fixture는 hash collision이 아니라 알고리즘상 동일 입력을 만든다.

  | 파일 | 구성 | 결과 |
  | --- | --- | --- |
  | A | `P(4096) + M1 + S(4096)`, 전체 길이 `>8192` | `head=P`, `tail=S` |
  | B | `P(4096) + M2 + S(4096)`, `M1 != M2`, 전체 길이 `>8192` | `head=P`, `tail=S` |

  `hash(A)=hash(B)`, `headHash(A)=headHash(B)`, `tailHash(A)=tailHash(B)`가 되며, Phase 1은 size가 같든 다르든 같은 `groupId`로 union하고 score 1.0을 부여한다.
- Impact: 내용이 다른 파일이 “완전 동일”로 표시되고 duplicate group에 들어간다. 파일명·날짜·크기 기준으로 보존 1개를 고르는 auto-select가 오판된 그룹 구성원을 삭제 후보로 만들 수 있다.
- Suggested Action: `partialHash`/`edgeHash`를 exact hash로 부르지 말고 필드·상태를 분리한다. 후보 압축에는 Head/Tail을 사용하되 Phase 1 exact grouping 전에 파일 전체 streaming hash 또는 size+중간 샘플/강한 검증을 수행한다. full verification 전에는 `score=1.0`과 auto-delete eligibility를 부여하지 않는다.
- Re-audit Method: 동일 4KiB prefix/suffix와 서로 다른 middle을 가진 >8KiB fixture(동일·상이한 size 각각)를 사용해 `ScanResult.files[].hash/headHash/tailHash`, `groupId`, `score`를 확인한다. 서로 다른 파일이 exact group에 들어가지 않고 partial 후보로만 표시되는지 검증한다.
- Confidence: High (hash 입력과 Phase 1 union/score 대입이 직접 확인됨)
- Notes: xxh3의 확률적 충돌을 주장하는 finding이 아니다. 동일한 head/tail을 가진 파일은 hash 함수에 동일한 바이트열을 입력하므로 결정적으로 같은 출력이 된다.

### [A04-SUP1-F002] cache invalidation이 초 단위 mtime+size만 비교해 변경 파일의 stale partial hash를 재사용함

- Pass: Security
- Pattern: SEC-001 / data integrity
- Area: cache invalidation / stale scan result
- Severity: Major
- Status: Confirmed
- Summary: cache hit 조건은 path key, `modified_secs`, size뿐이며 `modified_secs`는 매번 UNIX timestamp 초 단위로 잘린다. 같은 경로의 파일이 같은 크기로 같은 초 안에 변경되거나 mtime이 보존되면 해시를 다시 계산하지 않고 과거 `FileEntry`를 재사용한다.
- Evidence:
  - `src-tauri/src/engine/cache.rs:22-31`의 `CachedFileEntry`는 `modified_secs: i64`, `size_bytes: u64`, cached `entry`만 저장한다.
  - `src-tauri/src/engine/cache.rs:119-135`의 `get_modified_secs()`는 `duration.as_secs() as i64`를 반환하고 `is_cache_hit()`는 두 값의 equality만 검사한다.
  - `src-tauri/src/engine/scanner.rs:247-270`은 cache hit이면 `build_entry()`/`compute_hashes()`를 건너뛰고 `Some(cached_entry.entry.clone())`을 사용한다.
  - `src-tauri/src/engine/scanner.rs:308-323`은 새 cache에도 초 단위 `modified_secs`와 partial hash 기반 `FileEntry`를 저장한다.
  - `DESIGN_DECISIONS.md:27`, `:35-38`은 metadata cache로 hash I/O를 건너뛰는 결정을 기록하지만, content identity/file ID 또는 sub-second timestamp 검증은 정의하지 않는다.
- Expected Basis: 파일 내용이 바뀐 경우 cached duplicate/group 판정이 재사용되어서는 안 된다. 고성능 cache를 사용하더라도 content identity가 보장되지 않으면 exact duplicate 및 destructive candidate의 근거로 사용할 수 없다.
- Actual: `P || M1 || S` 파일을 scan한 뒤 같은 path·size를 유지하며 middle을 `M2`로 바꾸고 mtime이 같은 초에 남으면 cache hit가 발생한다. 결과에는 실제 `M2`가 아니라 cached `M1`의 hash/head/tail/group 입력이 남는다. mtime을 의도적으로 보존한 교체도 동일 조건을 만족한다.
- Impact: 파일 내용 변경이 scan 결과에 반영되지 않고 이전 파일과의 false exact group이 유지된다. 사용자는 새 scan을 수행했다고 믿지만 auto-select/delete가 stale content 근거를 사용한다.
- Suggested Action: cache fingerprint에 Windows file ID/volume serial, exact last-write FILETIME(nanoseconds/100ns), size를 포함하고 metadata 불일치·identity 불확실 시 rehash한다. exact duplicate 후보는 cache hit라도 full hash 또는 보수적 content verification을 수행한다. cache schema/version을 올리고 old entries를 fail-closed로 무효화한다.
- Re-audit Method: 안전한 임시 fixture에서 첫 scan 후 같은 size의 middle bytes를 바꾸고 같은-second timestamp 및 preserved-mtime 경우를 각각 재scan한다. `cache hit`가 stale hash를 반환하지 않고 재해시되며 group/score가 갱신되는지 확인한다.
- Confidence: High (초 단위 truncation, equality 조건, cached entry clone 직접 확인)
- Notes: size 또는 초 단위 mtime이 바뀌는 일반 변경은 cache miss가 되지만, 이것만으로 content identity를 보장하지 못한다.

### [A04-SUP1-F003] ScanView auto-select/delete가 partial·stale group을 재검증 없이 destructive path로 전달함

- Pass: Security
- Pattern: IMP-001 / SEC-004
- Area: auto-selection / destructive follow-through / freshness guard
- Severity: Major
- Status: Confirmed
- Summary: ScanView는 `groupId`만으로 그룹을 다시 만들고 각 그룹에서 최신/최대 크기 1개 외의 모든 파일을 선택한다. 선택 파일에 대한 full-content, expected size/mtime, file ID 검증 없이 path만 `delete_files`에 전달하므로 F001/F002의 오판이 실제 삭제 후보로 연결된다.
- Evidence:
  - `src/components/ScanView.svelte:550-596`의 `autoSelectDuplicates()`는 `files`를 `f.groupId`로 묶고 `grp.length >= 2`이면 score/hash 상태를 다시 확인하지 않은 채 best 이외의 모든 `id`를 `selectedIds`에 넣는다.
  - 자동 선택 버튼은 `src/components/ScanView.svelte:927-931`에서 group 존재만으로 활성화된다.
  - `src/components/ScanView.svelte:625-641`은 selected ID를 `fileById`에서 찾아 `f.path` 배열만 만들고 `cmd("delete_files", { paths })`를 호출한다. expected hash/size/mtime/file ID를 전송하지 않는다.
  - `src-tauri/src/main.rs:705-723`의 `delete_files`는 각 path를 `validate_ipc_path`로 검사한 뒤 `trash::delete_all`을 호출하며, scan 시점의 `FileEntry`와 현재 파일의 content/identity를 비교하지 않는다.
  - `src/components/ScanView.svelte:665-668`의 `doUndo()`는 실제 restore command를 호출하지 않으므로 삭제 전 재검증 실패 후 복구할 수 있는 별도 safety net도 없다.
  - `spec.md:23`, `:31-32`, `:142`와 `README.md:50-57`, `:98-106`은 자동 선택·완전 중복·안전 삭제/Undo를 사용자-facing 흐름으로 연결한다.
- Expected Basis: duplicate cleaner의 자동 삭제 후보는 최신 scan의 검증된 file identity와 일치해야 한다. scan 이후 파일이 교체·변경되었거나 partial hash만 확인된 경우 삭제를 중단하고 사용자에게 재검증을 요구해야 한다.
- Actual: F001의 deterministic partial group 또는 F002의 stale cache group이 있으면 auto-select는 오판 파일을 선택한다. scan 후 동일 path가 다른 파일로 교체되어도 `delete_files`는 현재 path 대상을 휴지통으로 보낸다.
- Impact: unrelated/new content가 삭제 후보가 되고, 특히 auto-select 후 사용자가 한 번 확인하면 여러 파일이 함께 휴지통으로 이동한다. 휴지통은 일반적으로 복구 가능하지만, 제품이 약속한 “정확한 중복 기반 안전 삭제”와 실제 대상 identity가 불일치한다.
- Suggested Action: backend delete API에 expected file token(파일 ID/volume serial, size, exact mtime, verified full hash)을 포함하고 현재 handle metadata와 원자적으로 비교한다. mismatch면 해당 항목만 거부하고 UI를 새로고침한다. auto-select는 `exactVerified=true` 그룹만 대상으로 하고 heuristic group은 수동 검토만 허용한다.
- Re-audit Method: scan result를 만든 뒤 임시 fixture 파일을 같은 path·다른 내용으로 교체하거나 middle을 변경하고 delete를 요청해 backend가 `STALE_SCAN_ENTRY`로 거부하는지 확인한다. partial hash-only group과 full-verified group의 auto-select/delete eligibility를 각각 검증한다.
- Confidence: High (selection과 delete 호출에 freshness/hash guard가 없음을 직접 확인)
- Notes: `trash::delete_all`이 제공하는 OS 휴지통 복구성은 현재 대상 파일이 scan 당시 파일이라는 보장이 아니다.

### [A04-SUP1-F004] hash 의미에 대한 spec/README/design 결정이 서로 달라 안전 계약을 판정할 수 없음

- Pass: Security
- Pattern: SEC-005 / IMP-001
- Area: specification authority / exact-vs-heuristic contract
- Severity: Major
- Status: Needs Clarification
- Summary: README는 partial hash라고 명시하지만 `spec.md`의 성공 기준과 score formula는 `hash_match`를 완전 중복·score 1.0 근거로 취급하고, DESIGN_DECISIONS는 8KiB만으로 “실제 내용 일치 여부를 O(1) 수준의 확실성”으로 표현한다. 현재 구현은 README의 partial 동작과 spec의 exact 결과 의미 사이에 있다.
- Evidence:
  - `README.md:42`, `:170`은 Head/Tail 4KB만 해싱한다고 명시한다.
  - `spec.md:31`은 “완전 중복(해시 일치)은 100% 그룹핑”을 성공 기준으로 둔다. `spec.md:382-391`은 `hash_match && size`를 Case 1 score 1.0, head/tail+name을 Case 2 score 0.95로 규정한다.
  - `DESIGN_DECISIONS.md:52-54`는 Head/Tail 4KB 합성 hash를 선택하면서 실제 내용 일치를 “확실성”으로 서술한다.
  - `src-tauri/src/engine/scanner.rs:91-102`는 full-content hash 또는 algorithm/version marker 없이 partial triple만 생성한다.
- Expected Basis: exact duplicate, high-confidence heuristic duplicate, and candidate similarity must have distinct user-visible meanings and destructive eligibility. 어느 문서가 authority인지와 full verification 시점을 먼저 확정해야 한다.
- Actual: 문서만 읽으면 사용자는 score 1.0을 exact로 믿지만, source는 edge-only signature다. `FileEntry`에 `hashKind`/`exactVerified`가 없어 frontend가 위험한 상태를 구별할 수 없다.
- Impact: 구현자가 성능 결정을 보존할지 정확성 계약을 보존할지 일관되게 판단할 수 없고, false group이 기능 버그인지 허용된 heuristic인지 감사·운영 중 결정되지 않는다. 자동 삭제 safety gate도 정의되지 않는다.
- Suggested Action: `spec.md`를 먼저 갱신해 (a) exact duplicate의 full verification 기준, (b) partial candidate의 score/표시 문구, (c) auto-select/delete 허용 조건을 명시한다. README와 DESIGN_DECISIONS는 같은 용어로 동기화하고 `FileEntry`에 검증 상태/알고리즘 버전을 추가한다.
- Re-audit Method: 갱신된 계약에서 partial collision fixture와 exact duplicate fixture의 expected group/score/CTA eligibility를 표로 고정하고 source·UI·tests가 같은 결과를 내는지 대조한다.
- Confidence: High (문서·source의 문구와 동작이 직접 충돌)
- Notes: 새 요구사항을 임의로 결정하지 않고, 현재 문서 충돌을 clarification으로 유지한다.

### [A04-SUP1-F005] hash/cache false-positive와 delete safety를 직접 잠그는 회귀 테스트가 없음

- Pass: Security
- Pattern: TEST-001 / SEC-006
- Area: regression evidence / destructive boundary coverage
- Severity: Major
- Status: Confirmed
- Summary: 현재 테스트는 hash 계산, same-edge/different-middle, cache same-second mutation, group score 1.0, auto-select propagation, pre-delete freshness를 검증하지 않는다. 기존 성공 결과만으로 이 보완 범위의 안전성을 입증할 수 없다.
- Evidence:
  - `src-tauri/src/engine/scanner.rs:357-383`의 scanner test는 cancellation/열거 중단만 확인한다.
  - `src-tauri/src/engine/cache.rs`에는 test module이 없고, `src-tauri/src/main.rs:3324-3332`의 cache 관련 test는 thumbnail cache key만 검사한다. `is_cache_hit()`의 same-second content mutation test가 없다.
  - `src-tauri/src/engine/similarity.rs`에는 false-positive hash group 또는 score 1.0 test가 없다.
  - `src/components/ScanView.svelte:550-641`의 auto-select→delete wiring을 실행하는 browser/integration test가 없다. `tests/project-contracts.test.mjs`는 static source/regex 계약과 virtual keyboard helper를 확인할 뿐 실제 file identity/delete를 실행하지 않는다.
  - 이번 실행 결과는 `cargo test` 25 passed/2 ignored, `npm test` 24 passed다. 실패가 없지만 해당 failure mode를 다루는 test가 존재하지 않아 coverage는 닫히지 않는다.
- Expected Basis: exact duplicate와 destructive auto-select는 과거/예상 실패 모드를 이름 붙인 결정적 회귀 테스트로 보호되어야 한다. 테스트가 없으면 security hard boundary를 PASS로 판정하지 않는다.
- Actual: partial hash collision, stale cache, source replacement 후 delete가 모두 테스트 공백이다. ignored/정적 테스트는 해당 경로의 runtime 증거를 제공하지 않는다.
- Impact: 작은 refactor나 cache optimization 변경으로 false group이 재발해도 CI가 통과한다. 사용자 데이터가 휴지통으로 이동한 뒤에야 발견될 수 있다.
- Suggested Action: source/test 변경 시 다음 회귀를 추가한다: (1) same-edge/different-middle same/different size hash test, (2) same-second/same-size cache mutation 및 preserved-mtime test, (3) similarity Phase 1 exact gate test, (4) auto-select가 heuristic group을 제외하는 test, (5) delete API의 expected identity mismatch 거부 test, (6) stale scan path 교체 integration test. 테스트 fixture는 임시 디렉터리에서만 실행한다.
- Re-audit Method: 위 테스트가 실제 hash bytes, cache hit/miss, groupId/score, selectedIds, delete invocation payload와 backend rejection을 assertion하는지 확인하고, 기존 broad smoke와 별개로 CI에서 실행한다.
- Confidence: High (관련 테스트 부재와 현재 실행 통계 직접 확인)
- Notes: 감사 중 테스트 파일은 수정하지 않았다.

## 6. Uncertainties and Clarifications Needed

- `hash` 필드가 partial edge signature인지 full exact hash인지 spec authority를 확정해야 한다(A04-SUP1-F004).
- partial signature가 허용된다면 사용자에게 어떤 score/라벨로 표시하고 auto-select/delete를 허용할지 확정해야 한다.
- 성능 목표 때문에 full hash를 지연할 경우, exact verification을 auto-select 시점·delete 직전·background 단계 중 어디서 수행할지 결정해야 한다.
- cache invalidation의 identity 기준으로 Windows FILETIME, file ID/volume serial, full hash 중 무엇을 필수로 할지 확정해야 한다.
- scan 결과가 오래된 파일을 가리킬 때 delete가 skip/re-scan/사용자 확인 중 어떤 정책을 가져야 하는지 확정해야 한다.

## 7. Perspective Decision

- Decision: **HOLD**
- Rationale:
  - 서로 다른 대용량 파일이 동일 Head/Tail을 가지는 경우 `hash_groups`가 size 검증 없이 score 1.0/group으로 확정하는 것이 코드상 확정적이다.
  - cache가 초 단위 mtime+size만으로 stale `FileEntry`를 재사용하고, ScanView가 group/hash freshness를 재검증하지 않은 채 auto-select 후 `delete_files`로 연결한다.
  - exact-vs-partial 의미가 spec/README/DESIGN_DECISIONS에서 충돌하며, 해당 destructive failure mode를 잠그는 테스트가 없다.
  - 따라서 현재 결과는 “partial hash heuristic은 동작한다”는 성능 관찰을 넘어, exact duplicate 기반 자동 삭제가 안전하다고 PASS할 수 없다.

## 8. Required Follow-up Before This Coverage Gap Can Close

1. `spec.md`에서 exact/partial/hash verification 및 auto-select/delete eligibility를 확정하고 README·DESIGN_DECISIONS를 동기화한다.
2. partial hash를 exact 근거로 사용하는 Phase 1 union을 제거하거나 full verification gate를 추가한다.
3. cache hit에 sub-second mtime와 file identity를 포함하고 stale/불확실 entry는 재해시한다.
4. ScanView auto-select를 verified group에만 허용하고 delete API에 expected identity를 전달·검증한다.
5. same-edge/different-middle, same-second mutation, stale cache, auto-select/delete freshness 회귀 테스트를 추가한다.

## 9. Re-audit Checklist

- [ ] >8KiB same-head/tail different-middle 파일이 exact group/score 1.0이 되지 않음
- [ ] same/different size partial collision이 각각 명시된 heuristic 정책으로 처리됨
- [ ] same-second same-size 및 preserved-mtime content mutation이 cache miss/re-hash됨
- [ ] cache hit `FileEntry`가 현재 path·file ID·size·mtime과 일치함
- [ ] `hashKind`/`exactVerified` 또는 동등한 상태가 backend→ScanView에 전달됨
- [ ] auto-select가 exact verified group만 선택하거나 heuristic에는 별도 확인을 요구함
- [ ] delete 직전 expected identity mismatch가 새 파일 삭제를 막음
- [ ] 관련 regression/integration tests가 CI에서 실행되고 ignored 상태가 아님
