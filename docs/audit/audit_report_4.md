# D3D 통합 재감사 리포트 — 4차

- 감사일: 2026-08-18
- 프로젝트: MDI Cleaner `2.1.0-alpha.7`
- 기준 리포트: `docs/audit/audit_report_3.md`
- 실행 로그 대조: `docs/audit/re-audit-3-execution-log.md`
- 최종 판정: **HOLD**

## 0. 재감사 요약

3차 감사 이후 코드·문서로 해결 가능한 finding 대부분은 실제로 개선됐다. archive/scan 사전 열거 취소, 150ms 진행 이벤트 제한, 입력 예산, nested link 판정, UNC extended path, 텍스트 10MiB 제한, `anyhow` 패치, rustfmt, 5개 로케일 UI 경계가 현재 코드와 테스트에 존재한다. Node 테스트 14건, Rust 기본 테스트 20건, build/check/fmt/clippy, npm audit, cargo-audit가 통과했다. 260자 초과 UNC ignored 행동 테스트도 이번 재감사에서 직접 재실행해 통과했다.

그러나 전체 PASS는 불가능하다. 전체 디스크 WebView 위험 `AR-001`이 여전히 인간 승인 대기이며, exact nested symlink 행동 테스트는 Windows 권한 1314로 실패했다. archive Tauri 취소 E2E와 55fps·heap 측정도 없다. 새로 확인한 주요 문제로 복사·이동이 전역 취소 플래그와 식별자 없는 진행 이벤트를 계속 공유하고 사용자 취소 UI는 비활성화되어 `spec.md`와 충돌한다. 또한 핵심 파일·폴더·갤러리·트리 항목이 클릭 가능한 `div`로 구현되어 키보드 및 접근성 트리에서 조작 가능한 컨트롤로 노출되지 않는다.

### 열린 Finding 집계

| 구분 | Major | Minor |
|---|---:|---:|
| 이전 finding 부분 검증/승인 대기 | 6 | 0 |
| 이번 재감사 신규 finding | 2 | 2 |
| 합계 | 8 | 2 |

Critical finding은 확인되지 않았다.

## 1. 감사 범위

### 1.1 확인한 산출물

- `docs/audit/audit_report_3.md`
- `docs/audit/re-audit-3-execution-log.md`
- `docs/security/accepted_risks.md`
- `spec.md`, `designs.md`, `DESIGN_DECISIONS.md`, `IMPLEMENTATION_SUMMARY.md`
- `README.md`, `CHANGELOG.md`, `BUILD_GUIDE.md`, `audit_roadmap.md`
- Rust/Tauri 소스와 설정 전체
- Svelte/JavaScript 소스와 i18n 사전
- `tests/project-contracts.test.mjs`, `tests/browser/*`
- `.github/workflows/quality.yml`

### 1.2 재감사한 영역

- R3 finding 12건의 코드·문서·테스트 매핑
- archive/scan 사전 열거 취소와 진행률
- archive 입력·해제 자원 예산과 이벤트 throttle
- symlink/reparse·UNC 경로 경계
- 다섯 로케일 UI·접근성 이름
- preview generation과 검색 탭/패널 store
- 10만 항목 가상 갤러리 DOM 상한
- 복사·이동 취소와 동시 작업 상태
- Rust/Node/CI/의존성 품질 게이트

## 2. 실행 결과

| 명령/검증 | 결과 |
|---|---|
| `npm.cmd test` | PASS, 14 passed; 샌드박스 spawn 제한으로 첫 실행 실패 후 동일 명령 재실행 |
| `npm.cmd run build` | PASS, JS gzip 62.11 kB, CSS gzip 7.10 kB |
| `cargo test --manifest-path src-tauri/Cargo.toml` | PASS, 20 passed / 2 ignored |
| UNC ignored test 단독 실행 | PASS, 1 passed |
| nested symlink ignored test 단독 실행 | FAIL, symlink 생성 권한 1314 |
| `cargo check --manifest-path src-tauri/Cargo.toml` | PASS |
| `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` | PASS |
| `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` | PASS |
| `npm.cmd audit --json` | PASS, 취약점 0건 |
| `cargo audit --file src-tauri/Cargo.lock` | PASS, 취약점 0건 / warning 21건 |
| UTF-8 strict decode | PASS |
| `git diff --check` | PASS |
| 일반 브라우저 5개 로케일 | PASS, 리본·버튼·empty state·상태바가 각 언어로 변경 |
| 일반 브라우저 앱 콘솔 | error/warning 0건 |
| 10만 × 2 갤러리 harness | 실제 `.gallery-item` 48개, button/link 0개 |

## 3. 3차 Finding 재감사 매핑

| 원 Finding | 상태 | 재감사 근거와 남은 위험 |
|---|---|---|
| R3-IMP-F001 i18n | Partially Verified | 한국어 hardcode gate와 5개 로케일 주 화면 통과. 모든 오류·대화상자 실제 snapshot은 미실행. |
| R3-IMP-F002 Phase 4E authority | Verified | Phase 4E.2 이관이 spec/design/README/summary에 동기화됨. |
| R3-IMP-F003 archive 입력 예산 | Verified | 취소 가능한 사전 열거와 항목/단일/총량 경계 테스트 통과. |
| R3-IMP-F004 텍스트 제한 | Verified | backend `FILE_TOO_LARGE`와 10MiB±1 fixture 통과. |
| R3-DBG-F001 수집 단계 취소 | Partially Verified | local fixture 500ms 이내 중단. 대규모 네트워크 p95 반복 측정 없음. |
| R3-DBG-F002 archive event 폭주 | Partially Verified | 150ms throttle 구현·시뮬레이션 통과. 실제 WebView long-task trace 없음. |
| R3-DBG-F003 행동 테스트 | Partially Verified | preview/search helper 행동 테스트와 gallery DOM 확인. archive Tauri 취소 E2E·55fps·heap 없음. |
| R3-DBG-F004 rustfmt | Verified | 로컬 및 CI fmt gate 통과. |
| R3-SEC-F001 nested link | Partially Verified | 코드·flag·실제 reparse 검사 통과. exact symlink 테스트는 권한 1314로 실행 실패. |
| R3-SEC-F002 UNC | Verified | 공식 prefix 구현, 260자 초과 loopback UNC 행동 테스트 재실행 통과. |
| R3-SEC-F003 WebView 위험 | Hold | `AR-001` owner·승인 주체·재검토 날짜가 비어 있음. |
| R3-SEC-F004 anyhow | Verified | `anyhow 1.0.103`, test/clippy/audit 통과. |

## 4. Pass 1 — Implementation Compliance Findings

### [R4-IMP-F001] 복사·이동 취소 및 동시 작업 계약이 구현·UI와 불일치함

- Pass: Implementation
- Pattern: `IMP-001`, `DBG-002`
- Area: copy/move job state
- Severity: Major
- Status: Needs Fix
- Summary: `spec.md`는 복사·이동의 즉시 취소를 요구하지만 실제 UI는 archive 작업이 아니면 취소 버튼을 비활성화하고, backend는 모든 복사·이동이 하나의 전역 취소 상태와 식별자 없는 진행 이벤트를 공유한다.
- Evidence:
  - `spec.md:130-132`, `spec.md:166`
  - `src-tauri/src/main.rs:954-966`의 전역 `FILE_OP_CANCELLED`
  - `src-tauri/src/main.rs:990-1024`의 취소 불가능한 사전 용량 계산
  - `src-tauri/src/main.rs:1433`, `1674`에서 작업별 ID 없이 용량 계산과 진행 시작
  - `src/components/FileOpProgress.svelte:51-58`의 식별자 없는 `file-op-progress` 소비
  - `src/components/FileOpProgress.svelte:165-169`의 non-archive 취소 버튼 비활성화
- Expected: copy/move도 `fileOpJobId`로 진행률과 취소를 격리하고 수집·복사 전체 단계에서 취소 가능해야 한다.
- Actual: 두 패널에서 동시 작업하면 진행률 overlay가 서로의 이벤트를 수신할 수 있고, 한 작업의 reset/cancel이 다른 작업에 영향을 줄 수 있다. 일반 사용자는 복사·이동 취소를 실행할 수 없다.
- Impact: MDI 다중 패널 구조에서 작업 상태 오염과 명세 위반이 발생한다.
- Suggested Fix: archive와 동일한 job registry/payload 필터를 copy/move에 적용하고 사전 열거에도 취소 callback을 전달한다. 이관 전에는 `spec.md`의 즉시 취소 완료 주장을 낮춘다.
- Re-audit Method: 좌우 패널 동시 복사·이동, 한쪽만 취소, 진행 이벤트 jobId 격리, staging 잔여물 0건을 Tauri E2E로 검증한다.
- Owner: Architect / Coder

### [R4-IMP-F002] archive 사전 열거 이벤트가 생성되지만 UI에서 소비되지 않음

- Pass: Implementation
- Pattern: orphan causal path
- Area: archive progress
- Severity: Minor
- Status: Needs Fix or Documentation Recovery
- Summary: backend는 `archive-enumeration-progress`를 발행하지만 프런트에는 해당 이벤트 listener가 없다.
- Evidence:
  - `src-tauri/src/main.rs:2550-2575`, `2740-2756`, `2871-2898`
  - `src/components/FileOpProgress.svelte:51-59`는 `file-op-progress`와 `archive-progress`만 구독
- Expected: 열거 진행 이벤트가 사용자 상태 변화에 연결되거나 불필요한 이벤트가 제거돼야 한다.
- Actual: 이벤트가 생성·직렬화되지만 소비 경로가 없다. UI는 열거 동안 total 0의 indeterminate 상태만 표시한다.
- Impact: 불필요한 IPC 비용과 완료 주장 대비 단절된 진행률 계약이 남는다.
- Suggested Fix: 열거 상태를 overlay에 표시하거나 event를 제거하고 archive-progress 하나로 통합한다.
- Re-audit Method: 이벤트 생성→수신→DOM 상태 변경의 인과 경로를 자동화한다.
- Owner: Coder

## 5. Pass 2 — Debug / Engineering Quality Findings

### [R4-DBG-F001] 핵심 파일·폴더 항목이 키보드 접근 가능한 컨트롤이 아님

- Pass: Debug
- Pattern: UI 접근성
- Area: FilePane / Gallery / FolderTree / ScanView / ContextMenu
- Severity: Major
- Status: Needs Fix
- Summary: 핵심 선택·열기 동작이 `onclick`/`ondblclick`을 가진 `div`에 구현되고 Svelte a11y 경고를 주석으로 억제한다.
- Evidence:
  - `src/components/FilePane.svelte:1564-1573`
  - `src/components/GalleryView.svelte:137-143`
  - `src/components/FolderTree.svelte:419-486`
  - `src/components/ScanView.svelte:997-1034`
  - `src/components/ContextMenu.svelte:40-42`
  - 실제 10만 × 2 gallery accessibility DOM: `.gallery-item` 48개가 모두 `generic`, button/link 0개
- Expected: 파일·폴더 항목이 role, accessible name, tabindex, Enter/Space/Arrow 키 조작, focus 상태를 제공한다.
- Actual: 마우스 클릭 경로만 명시적이며 keyboard-only 사용자는 갤러리와 트리 항목을 탐색·선택·열기 어렵다.
- Impact: 핵심 파일 관리 기능의 접근성과 키보드 사용성이 차단된다.
- Suggested Fix: 적절한 listbox/tree/grid semantic과 roving tabindex, 선택/열기 키 이벤트를 구현하고 억제 주석을 제거한다.
- Re-audit Method: 접근성 트리 role/name, Tab/Arrow/Enter/Space 순서, 선택 상태 announcement를 실제 브라우저에서 자동화한다.
- Owner: Architect / Coder

### [R4-DBG-F002] FileOpProgress의 비동기 listener 등록이 빠른 열기/닫기에서 누수될 수 있음

- Pass: Debug
- Pattern: async lifecycle race
- Area: event listener cleanup
- Severity: Minor
- Status: Needs Fix
- Summary: `$effect` cleanup은 현재 저장된 unlisten 함수만 호출하지만 `startListening()`은 두 번의 async `listen()`을 순차 await한다.
- Evidence: `src/components/FileOpProgress.svelte:21-60`
- Expected: overlay가 닫히거나 재생성된 뒤 늦게 완료된 listener 등록도 즉시 해제돼야 한다.
- Actual: 짧은 작업에서 visible이 false로 바뀔 때 unlisten이 아직 null이면 cleanup이 끝난 후 listener가 등록될 수 있다. 초기 진행 이벤트도 listener 준비 전에 유실될 수 있다.
- Impact: 반복 작업에서 orphan listener와 중복 상태 갱신 가능성이 있다.
- Suggested Fix: generation/disposed guard를 사용하거나 컴포넌트 mount 동안 listener를 한 번만 등록하고 payload jobId로 필터링한다.
- Re-audit Method: 즉시 완료 작업을 반복하며 active listener 수와 callback 횟수가 일정한지 검증한다.
- Owner: Coder

## 6. Pass 3 — Security Findings

### [R3-SEC-F001 Re-audit #2] nested symlink 경계는 코드상 보강됐으나 행동 증거가 완전하지 않음

- Pass: Security
- Pattern: `SEC-004`
- Area: recursive path boundary
- Severity: Major
- Status: Partially Verified
- Evidence:
  - `enumerate_archive_inputs`, `append_path_to_zip`, `copy_dir_recursive_with_progress`가 child마다 `symlink_metadata`와 reparse 판정을 수행한다.
  - 실제 사용자 홈 reparse fixture와 flag 테스트 통과.
  - exact nested file symlink ignored 테스트는 이번 재감사에서도 권한 1314로 실패.
- Expected: 실제 file symlink·directory symlink·junction 모두 복사·검색·archive에서 거부됨을 행동 테스트로 증명한다.
- Actual: 구현 논리는 정렬됐지만 exact file symlink fixture 증거가 없다.
- Impact: 보안 경계 PASS를 단정할 수 없다.
- Suggested Fix: symlink 권한이 있는 CI job 또는 사전 생성 fixture 환경에서 ignored 테스트를 필수 gate로 실행한다.
- Re-audit Method: 세 종류 link fixture의 copy/search/archive 결과와 외부 파일 미포함을 확인한다.
- Owner: Coder / Auditor

### [R3-SEC-F003 Re-audit #2] 전체 디스크 WebView 위험은 인간 승인 대기 상태임

- Pass: Security
- Pattern: `SEC-004`, `SEC-005`
- Area: Tauri trust boundary
- Severity: Major
- Status: Hold / Needs Human Risk Acceptance
- Evidence: `docs/security/accepted_risks.md`의 `AR-001`은 owner, 승인 주체, 다음 재검토 날짜가 미지정이고 상태가 Pending이다.
- Expected: 인간 제품·릴리스 책임자가 잔여 위험과 보상 통제를 승인하거나 scope를 강화한다.
- Actual: 기술적 템플릿만 존재하며 유효한 Accepted Risk가 아니다.
- Impact: 감사 표준상 보안 hard boundary를 PASS 처리할 수 없다.
- Suggested Fix: 승인 필드를 실제 책임자와 날짜로 닫거나 전체 디스크 permission을 축소한다.
- Re-audit Method: 서명된 승인 기록과 재검토 조건 또는 scope 구현을 확인한다.
- Owner: Human

### 공급망 참고

- cargo-audit 취약점은 0건이다.
- warning 21건에는 direct `bincode 1.3.3` unmaintained와 플랫폼/transitive unmaintained·unsound 항목이 포함된다.
- 즉시 차단 finding으로 분류하지 않았지만 의존성 갱신 정책에서 추적해야 한다.

## 7. Cross-Pass Conflicts

### [R4-XPF-F001] 테스트/빌드 성공과 제품 PASS가 충돌함

- Related Findings: `R4-IMP-F001`, `R4-DBG-F001`, `R3-SEC-F001`, `R3-SEC-F003`
- Conflict: 모든 기본 자동 gate는 통과하지만 copy/move job 격리, keyboard 접근성, exact symlink, 인간 위험 승인은 닫히지 않았다.
- Resolution: 빌드 가능성과 정적 계약 개선은 인정하되 제품/보안 PASS로 확장하지 않는다.
- Gate Impact: HOLD

### [R4-XPF-F002] 문서상 즉시 취소와 안전 축소 UI가 충돌함

- Related Findings: `R4-IMP-F001`
- Conflict: spec은 copy/move 즉시 취소를 완료 계약으로 유지하지만 UI는 교차 취소 방지를 위해 기능을 비활성화한다.
- Resolution: 작업 ID 구현 또는 문서상 명시적 후속 이관이 필요하다.
- Gate Impact: Step 1 정합성 FAIL

## 8. 제외 범위와 미검증

- 실제 archive command 전체 Tauri IPC 취소·잔여물·오류 주입 E2E
- 실제 symlink 생성 권한이 필요한 fixture
- 10만 항목 55fps와 JS heap/long-task trace
- NSIS·raw Portable 전체 패키징과 설치/독립 실행
- 모든 오류·대화상자의 5개 로케일 snapshot
- AR-001 인간 승인

## 9. 4단계 로드맵 판정

| 단계 | 판정 | 근거 |
|---|---|---|
| Step 1 정합성 | FAIL | copy/move 취소 spec과 UI/backend 불일치, orphan archive enumeration event |
| Step 2 위험요소 | HOLD | archive/scan 개선, exact symlink 및 archive Tauri 취소 E2E 미완료 |
| Step 3 아키텍처 | HOLD | 가상화·throttle 개선, 55fps/heap 미측정, global file-op state 잔존 |
| Step 4 로드맵 | HOLD | AR-001 승인과 Gate 4E/4F 최종 행동 증거 미완료 |

## 10. PASS 전 필수 조치

1. copy/move를 작업 ID별 진행·취소 상태로 전환하거나 spec에서 명시적으로 이관한다.
2. 파일 목록·갤러리·트리·ScanView·컨텍스트 메뉴에 keyboard/ARIA semantic을 구현한다.
3. `AR-001`의 인간 owner·승인·재검토일을 확정하거나 permission scope를 축소한다.
4. exact symlink fixture를 실행 가능한 CI 환경에서 필수 gate로 만든다.
5. archive Tauri 취소·rollback E2E와 55fps/heap 측정을 완료한다.
6. archive enumeration 이벤트의 소비 경로를 연결하거나 제거한다.
7. FileOpProgress listener lifecycle race를 수정하고 반복 작업 테스트를 추가한다.
8. 남은 5개 로케일 오류·대화상자 snapshot과 전체 패키징 검증을 완료한다.

## 11. 재감사 체크리스트

- [ ] 좌우 동시 copy/move 진행률 격리
- [ ] 한쪽 copy/move만 취소하고 다른 작업 유지
- [ ] 사전 용량 계산 중 취소 가능
- [ ] file/tree/gallery 항목 keyboard·ARIA 조작 가능
- [ ] archive enumeration event가 UI 상태로 소비되거나 제거됨
- [ ] FileOpProgress orphan listener 0건
- [ ] exact symlink·junction 행동 테스트 통과
- [ ] archive Tauri 취소 후 staging 잔여물 0건
- [ ] 10만 항목 55fps·heap·long-task 측정
- [ ] AR-001 인간 승인 또는 scope 구현
- [ ] NSIS/Portable 및 5개 로케일 오류 상태 검증

## 12. 최종 결정

**HOLD**

3차 finding의 기술적 수정은 상당 부분 검증됐지만, Major 8건이 완전히 닫히지 않았다. 특히 전역 copy/move 작업 상태, keyboard 접근성, exact symlink 경계, 전체 디스크 WebView 위험 승인, 실제 성능·archive E2E가 남아 있어 PASS 또는 PASS WITH KNOWN RISKS로 승격할 수 없다.

## 13. Coder Handoff

`C:/LocalDev/rust/MDI_Cleaner/docs/audit/audit_report_4.md`의 4차 재감사 결과를 `spec.md`와 실제 코드에 대조한다. copy/move job ID 격리와 keyboard 접근성을 우선 구현하고, archive event/lifecycle을 정리한다. 보안 담당 인간 owner는 `AR-001`을 승인하거나 scope를 축소한다. 수정 후 각 Re-audit Method를 실제 Tauri E2E와 성능·접근성 증거로 기록한다.

---

## 13. 수정 후 재검증 결과 — 2026-08-18

상세 실행 로그는 `docs/audit/re_audit_4_execution_log.md`에 기록했다.

| Finding | 수정 후 상태 | 핵심 증거 |
|---|---|---|
| R4-IMP-F001 | **Verified** | job별 registry/event/cancel, 패널별 overlay, 실제 Tauri 100,000개 양방향 동시 실행·한쪽 취소·다른 쪽 완료, 잔여물 0건 |
| R4-IMP-F002 | **Partially Verified** | archive enumeration listener와 DOM 상태 변환 구현, 실제 archive Tauri 이벤트 DOM 재실행은 미완료 |
| R4-DBG-F001 | **Verified** | Tauri 접근성 트리와 Space/Arrow/Enter 행동, browser gallery `aria-selected`/focus/open 행동 |
| R4-DBG-F002 | **Verified (자동 행동)** | 늦은 listener resolve 후 disposer 1회·active 0, mount 단일 등록/cleanup group |
| R3-SEC-F001 | **Partially Verified** | 구현 유지, exact nested symlink ignored 테스트는 권한 환경 필요 |
| R3-SEC-F003 / AR-001 | **Verified by Scope Reduction** | release Home scope, drive root 제거, 실제 Tauri Home 상위 이동 차단 |

### 수정 후 판정

핵심 copy/move 격리, 키보드 접근성, listener 누수 방지, AR-001 scope 축소는 닫혔다. 실제 archive 이벤트 DOM E2E와 권한 있는 nested symlink 행동 증거가 남아 있으므로 전체 판정은 **CONDITIONAL HOLD**로 유지한다. 코드·문서 정합성과 일반 품질 게이트는 최종 실행 로그의 결과를 따른다.
