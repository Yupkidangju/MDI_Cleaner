# 1차 멀티 감사 수정 작업 목록

## Task 1: 계약과 finding 추적표 확정

**Acceptance criteria:**
- [x] Explorer 범위, exact/delete, job/conflict, path/archive, 성능/cache 계약이 `spec.md`에 존재한다.
- [x] FIN-F001~FIN-F014가 문서·코드·테스트 대상으로 매핑된다.

**Verification:**
- [x] `rg -n "FIN-F0|Explorer Baseline Matrix|exactVerified" spec.md docs/multi_audit/1`

**Dependencies:** 없음

## Task 2: exact 판정과 삭제 경계 수정

**Acceptance criteria:**
- [x] 전체 파일 해시만 exact 그룹을 만든다.
- [x] 고해상도 metadata와 identity가 다른 cache는 재사용하지 않는다.
- [x] 보호 루트와 stale verified-delete가 backend에서 거부된다.

**Verification:**
- [x] same-edge/different-middle, same-second mutation, path replacement, protected root Rust 테스트

**Dependencies:** Task 1

## Task 3: 명령 소유권과 파괴적 UI 통합

**Acceptance criteria:**
- [x] focusin/view/tab 전환 후 현재 owner 하나만 shortcut/Ribbon 명령을 소비한다.
- [x] tree child 삭제는 공통 확인과 item별 결과를 사용하고 root에는 삭제 CTA가 없다.
- [x] 가짜 Undo/Restore UI가 없다.

**Verification:**
- [x] command router·editable/modal guard Node 테스트와 WebView keyboard scenario

**Dependencies:** Task 2

## Task 4: copy/move conflict와 rollback 수정

**Acceptance criteria:**
- [x] 응답이 `jobId + conflictId`에만 적용된다.
- [x] 지원하지 않는 overwrite는 UI/API에서 거부된다.
- [x] cross-volume fallback은 전용 오류에서만 수행되고 source/destination digest 확인 후 원본을 지운다.

**Verification:**
- [ ] concurrent conflict, cancel wait, mutation, delete failure, DnD modifier fixture — deterministic 검증 통과, 실제 동시 UI·물리 cross-volume 실패 주입은 환경 증거 대기

**Dependencies:** Task 2, Task 3

## Task 5: 경로와 archive hard boundary 수정

**Acceptance criteria:**
- [x] nested reparse와 metadata 오류가 모든 recursive reader에서 fail-closed다.
- [x] session root identity 변화가 grant를 무효화한다.
- [x] archive는 free-space reserve·per-job budget·staging owner recovery를 적용한다.

**Verification:**
- [x] junction/symlink/UNC, low-space, forced recovery Rust/Windows integration tests

**Dependencies:** Task 2

## Task 6: 키보드·접근성 기본 체급 구현

**Acceptance criteria:**
- [x] 파일 activation과 승인 shortcut matrix가 active pane에서 한 번만 동작한다.
- [x] tab/tree/list/gallery/modal/resizer/sort/progress가 APG semantics와 focus 수명을 가진다.
- [x] ScanView도 offscreen logical navigation과 가상 렌더링을 사용한다.

**Verification:**
- [x] keyboard-only Tauri E2E, 접근성 tree, 100k virtual fixture

**Dependencies:** Task 3

## Task 7: 비동기 수명·성능·cache 보정

**Acceptance criteria:**
- [x] list/search/scan/properties/job의 늦은 결과가 최신 owner만 갱신한다.
- [x] similarity pair/event/DOM/decode/cache가 문서 수치로 제한된다.
- [x] bincode가 제거되고 scan/thumbnail cache가 atomic·bounded·evictable이다.

**Verification:**
- [x] reverse response, cancel/restart, 100k adversarial benchmark, corrupted cache/eviction tests

**Dependencies:** Task 2, Task 5, Task 6

## Task 8: CI·패키징·재감사 증거

**Acceptance criteria:**
- [x] build script가 `$PSScriptRoot`, `npm ci`, `--locked`, exact artifact assertion과 safe cleanup을 사용한다.
- [x] Windows CI가 행동 E2E·고위험 integration·package smoke를 non-zero gate로 실행한다.
- [x] FIN-F001~FIN-F014 재감사 결과와 미실행 범위가 기록된다.

**Verification:**
- [ ] 전체 test/build/clippy/audit, Tauri E2E, package smoke, UTF-8, `git diff --check` — local portable까지 통과, NSIS install/uninstall CI 실행 증거 대기

**Dependencies:** Task 1~7
