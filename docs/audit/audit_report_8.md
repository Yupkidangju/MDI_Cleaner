# D3D 통합 재감사 리포트 — 8차

- 감사일: 2026-08-31
- 프로젝트: MDI_Cleaner `2.1.0-alpha.7`
- 기준 리포트: `docs/audit/audit_report_7.md`
- 감사 기준: `spec.md`, `AI_AUDIT_DOC_STANDARD.md`, 7차 수정 요청 및 동일 실행 단위 로그
- 감사 유형: 수정 반영 재감사, 3-pass 통합
- 최종 판정: **HOLD / Request changes**

## 0. 감사 요약

7차 finding 중 archive marker 자동 삭제 금지, Icons 공통 DnD 피드백, RustSec warning reachability는 실제 구현과 문서에서 해소됐다. observable pane job store도 owner/type/progress/status snapshot과 subscriber를 도입해 이전 ID-only registry보다 개선됐다. 사용자 실행 로그에는 실제 Icons DnD, view 재마운트, 실제 디스크 100k scan, NSIS install/start/uninstall 결과가 추가됐다.

하지만 job lifecycle 완료 조건은 아직 충족되지 않았다.

1. `Ctrl+W`와 탭 키보드 `Delete`는 `mdi-tab-closing`을 발행하지 않아 마우스 ×와 달리 관련 file/archive job을 취소하지 않는다.
2. FileOpProgress는 snapshot을 replay한 직후 별도 effect에서 progress와 cancelling을 기본값으로 초기화한다. 작업이 멈춰 추가 event가 오지 않는 경우 replay가 UI에 유지되지 않는다.
3. 실제 작업의 `finish()` 호출은 cancelled/error terminal 값을 store에 전달하지 않는다. API와 단위 테스트에는 terminal/errors가 있으나 production consumer가 사용하지 않는다.
4. 새 UI E2E 시나리오는 체크인된 `test-tauri-e2e.ps1`에 없고 증거 artifact도 남아 있지 않다. package smoke는 새 설치 entry와 post-uninstall cleanup을 assertion하지 않아 false positive 가능성이 있다.
5. `spec.md`, README 5개 언어, 수정 재감사 보고서의 앞부분이 100k/NSIS를 계속 미실행 또는 환경 증거 대기로 기록해 같은 문서의 최신 결과와 충돌한다.
6. verified-delete 최종 preflight→path recycle 원자성은 의도대로 미승인 HOLD다.

따라서 새 open Critical은 없지만 Major finding과 미승인 보안 경계가 남아 전체 판정은 **HOLD / Request changes**다.

### 7차 finding 재감사 매핑

| 원 finding | 변경 대조 | 8차 상태 |
| --- | --- | --- |
| R7-IMP-F001 archive 계약 충돌 | marker는 진단 정보이며 사용자 root staging을 자동 삭제하지 않는다고 spec/summary에 통일 | **Verified** |
| R7-IMP-F002 Icons DnD 피드백 | 공통 `list-section`에 highlight와 operation badge 적용 | **Verified — 실행 자동화는 R8-DBG-F003** |
| R7-DBG-F001 job store/replay | observable snapshot store 도입, 그러나 UI reset·terminal wiring·keyboard close 누락 | **Needs Fix** |
| R7-DBG-F002 실행 로그 drift | 최신 run section append, 그러나 과거 상태와 정본 표시·재현 명령·artifact가 부족 | **Needs Documentation Recovery** |
| R7-SEC-F003 final path rebinding | best-effort 계약과 미승인 위험으로 기록 | **Hold — Human Security Decision Required** |
| R7-SEC-F004 RustSec triage | rand/fxhash/unic/GTK·GLib를 Windows reverse tree별 분류 | **Verified** |

## 1. Audit Scope

### 프로젝트·기술 범위

- 경로: `C:/LocalDev/rust/MDI_Cleaner`
- 유형: Windows 11용 Tauri 2 + Rust backend + Svelte 5 단일 WebView 파일 관리자
- 변경 초점: archive policy, app-level job lifecycle, keyboard tab close, Icons DnD, actual E2E, 100k scan, NSIS smoke, dependency triage, verified delete risk

### 확인한 문서

- `AGENTS.md`
- `AI_AUDIT_DOC_STANDARD.md`
- `spec.md`
- `designs.md`
- `IMPLEMENTATION_SUMMARY.md`
- `README.md`
- `BUILD_GUIDE.md`
- `docs/audit/audit_report_7.md`
- `docs/multi_audit/1/re_audit_report_1.md`
- `docs/multi_audit/1/re_audit_execution_log_1.md`
- `docs/security/accepted_risks.md`
- `docs/security/dependency_advisories.md`

### 확인한 구현·테스트·자동화

- `src/App.svelte`
- `src/components/TabGroup.svelte`
- `src/components/FilePane.svelte`
- `src/components/ScanView.svelte`
- `src/components/FolderTree.svelte`
- `src/components/FileOpProgress.svelte`
- `src/lib/pane-job-registry.js`
- `src/lib/pane-job-events.js`
- `tests/interaction-policy.test.mjs`
- `scripts/test-tauri-e2e.ps1`
- `scripts/test-package-smoke.ps1`
- `.github/workflows/quality.yml`
- `src-tauri/src/main.rs`
- `src-tauri/src/engine/identity.rs`
- package/Cargo manifest와 lockfile, `build.ps1`

### 독립 재실행 결과

| 검증 | 결과 |
| --- | --- |
| `npm.cmd test` | PASS, 44/44 |
| `npm.cmd run build` | PASS, 161 modules, JS gzip 71.41 kB, CSS gzip 7.33 kB |
| `npm.cmd run test:performance` | PASS, logical keyboard 8.1042 ms, JS/CSS gzip 71,414/7,329 bytes |
| `cargo test --locked --all-targets` | PASS, 48/48, ignored 0 |
| `cargo test --locked --release --all-targets` | PASS, 48/48, ignored 0 |
| `cargo check --locked --all-targets` | PASS |
| debug/release Clippy `-D warnings` | PASS / PASS |
| `cargo fmt --all -- --check` | PASS |
| `npm audit --audit-level=high` | PASS, 취약점 0 |
| `npm install-scripts ls` | PASS, 미검토 script 0 |
| `cargo audit --json` | vulnerability 0, unmaintained 17, unsound 3 |
| Windows reverse tree | GTK/GLib 0, rand 0.7/0.8·fxhash·unic 존재 — 문서와 일치 |
| strict UTF-8 | PASS, 현재 감사 전 123개 중 오류 0 |
| PowerShell AST | PASS, 3개 중 오류 0 |
| `git diff --check` | 내용 오류 0, 기존 LF→CRLF 경고만 존재 |
| `build.ps1 -Type all` | PASS, 현재 workspace에서 portable/NSIS 재생성 |
| runtime fixture/build staging | 파일 0, build staging 0 |

`cargo fmt`의 첫 독립 호출은 저장소 루트에 `Cargo.toml`이 없어 invocation 실패했다. `src-tauri`에서 동일 명령을 재실행해 통과했으므로 제품 실패로 계산하지 않았다.

### 독립 빌드 산출물

| 산출물 | 크기 | SHA-256 | 비고 |
| --- | ---: | --- | --- |
| `output/MDI_Cleaner_Portable.exe` | 12,582,400 bytes | `B43F3A26642C8A379399BF233A28D5F2E3B951AEF11A6BA8FC0DCDB4C6235E3E` | build PASS, startup smoke 미실행 |
| `output/MDI_Cleaner_x64-setup.exe` | 2,903,257 bytes | `40264CCA3FC2F5B3A5734245C93480D5CD02532A1857A9BD6C327148C9750EE8` | build PASS, install/uninstall 미실행 |

이 감사의 build는 `output`의 사용자 제시 artifact를 새 생성물로 교체했다. 따라서 사용자 로그의 `28E80...`/`F174...` package-smoke 결과는 이전 artifact에 대한 증거이며, 위 새 artifact를 install-smoke PASS로 해석하면 안 된다.

## 2. Excluded Scope

- 시스템 설치 상태를 다시 변경하는 NSIS install/uninstall 재실행
- 실제 외장 드라이브 unplug/replug
- 실제 동시 두-job conflict와 physical cross-volume source-delete failure injection
- verified-delete 마지막 path swap의 handle/PIDL 수준 재현
- 사용자 실행의 100k fixture 재생성 및 17.266초/445.9 MiB 독립 반복 측정
- 사용자 로그에 기록된 수동 Icons DnD·view remount 동작의 독립 WinApp 반복

제외 이유는 각각 외부 시스템 변경 권한, 물리 장치 부재, 또는 재현 가능한 체크인 harness/증거 artifact 부재다. 자동 게이트 결과는 해당 행동 증거를 대체하지 않는다.

## 3. Pass 1: Implementation Compliance Findings

### [R7-IMP-F001 Re-audit #1] archive no-auto-delete 계약

- Pass: Implementation
- Pattern: Documentation Recovery
- Area: archive crash residue
- Severity: Major (원 finding)
- Status: Verified
- Summary: 사용자 쓰기 marker는 삭제 권한이 아니며 crash staging은 보존한다는 정책으로 구현과 주요 계약이 정렬됐다.
- Evidence: `spec.md:605`, `:1055`, `IMPLEMENTATION_SUMMARY.md:95`, `:139`, `main.rs`의 no-op recovery와 marker 보존 테스트.
- Expected: startup/grant에서 사용자 root staging 자동 삭제 금지.
- Actual: 현재 코드와 최신 계약이 일치한다.
- Impact: 원 취약한 복구 삭제 경로의 재도입 위험이 감소했다.
- Suggested Fix: 없음. 과거 문서의 generic `archive recovery` 표현은 residue-preservation 의미로 유지되는지 계속 점검한다.
- Re-audit Method: marker 위조/PID/유사 이름 보존 테스트와 source/spec 검색.
- Owner: Auditor
- Notes: 원 finding 해소.

### [R7-IMP-F002 Re-audit #1] Icons 공통 DnD 피드백

- Pass: Implementation
- Pattern: UI Consumer Completion
- Area: Icons/Gallery DnD
- Severity: Minor (원 finding)
- Status: Verified
- Summary: highlight와 operation badge가 list-only 분기에서 공통 surface로 이동했다.
- Evidence: `FilePane.svelte:1720-1729`의 공통 `list-section`, `drop-zone-active`, badge; Gallery mouse callback과 `sourceFiles` drag source 연결.
- Expected: Icons와 Details/List의 동일한 drop 상태 표시.
- Actual: 코드상 동일한 공통 surface에서 표시한다.
- Impact: 원 시각 피드백 누락 해소.
- Suggested Fix: 동작 회귀 자동화는 R8-DBG-F003에서 처리한다.
- Re-audit Method: Icons/Details, 배경/폴더, Ctrl/Shift/Alt modifier E2E.
- Owner: Auditor
- Notes: 구현 finding은 해소됐다.

### [R8-IMP-F001] 성능·패키지 완료 상태가 권위 문서 안에서 충돌한다

- Pass: Implementation
- Pattern: Contradictory Authority / Stale Completion State
- Area: `spec.md`, README, 수정 재감사 보고서·실행 로그
- Severity: Major
- Status: Needs Documentation Recovery
- Summary: 최신 section은 실제 100k와 NSIS smoke를 PASS로 기록하지만 이전 표·HOLD 조건·README·spec 보정문은 계속 미실행 또는 환경 증거 대기라고 기록한다.
- Evidence:
  - `re_audit_report_1.md:24`, `:27`, `:44-49`는 FIN-F010/FIN-F013과 100k/NSIS를 미완료로 유지하지만 `:68`은 PASS라고 기록한다.
  - `re_audit_execution_log_1.md:103-104`, `:118`은 미실행이라고 하고 `:136-153`은 실행·PASS라고 한다. 이전 section이 superseded임을 표시하지 않는다.
  - `spec.md:949`는 FIN-F010이 측정 전까지 대기라고 쓰지만 측정 후 정본 상태를 추가하지 않았다.
  - README 한국어 `:74`, `:542` 및 영어/일본어/중국어 대응 절은 실제 100k 미실행과 NSIS 증거 대기를 계속 표시한다.
  - `designs.md:421`은 ID 복구만 설명해 최신 progress/terminal snapshot 계약을 반영하지 않는다.
- Expected: `spec.md`와 현재 상태 문서가 최신 실행 결과, 남은 HOLD 세 항목, job snapshot 구조를 단일 결론으로 제시해야 한다.
- Actual: 과거와 최신 결과가 모두 현재형으로 남아 있다.
- Impact: FIN-F010/FIN-F013의 gate 상태와 실제 release 차단 조건을 독자가 잘못 판단할 수 있다.
- Suggested Fix: append-only 이력을 유지하되 이전 section에 `Superseded by run 11` 표시를 하고, 현재 verdict/status 표를 문서 맨 앞에 둔다. spec/README 5개 언어/designs/summary를 같은 상태로 동기화한다.
- Re-audit Method: `미실행`, `환경 증거 대기`, `100k`, `NSIS`, `job ID 복구` 전역 검색 후 최신 상태가 한 결론인지 확인한다.
- Owner: Architect / Coder
- Notes: R7-DBG-F002 Re-audit #1과 연결.

## 4. Pass 2: Debug / Engineering Quality Findings

### [R7-DBG-F001 Re-audit #1] job snapshot replay가 UI에서 다시 초기화되고 terminal 결과가 연결되지 않는다

- Pass: Debug
- Pattern: Lifecycle State Loss / Incomplete Consumer Wiring
- Area: `pane-job-registry`, `FileOpProgress`, FilePane/ScanView/FolderTree
- Severity: Major
- Status: Needs Fix
- Summary: store는 snapshot replay를 지원하지만 UI effect와 production finish 경로가 snapshot의 핵심 필드를 보존하지 않는다.
- Evidence:
  - `FileOpProgress.svelte:25-43`은 subscribe 즉시 snapshot의 progress/cancelling을 적용한다.
  - 바로 다음 `FileOpProgress.svelte:45-49` effect는 `visible`이 true이면 progress와 cancelling을 기본값으로 되돌린다.
  - FilePane `:151-152`, ScanView `:81-82`, FolderTree `:133`의 `finish()`는 cancelled/error/terminal payload 없이 호출된다.
  - production source에서 `paneJobRegistry.update(... errors ...)` 또는 `finish(... {cancelled/errors})` 호출은 없다.
  - 단위 테스트는 직접 `finish(... {errors: []})`를 호출할 뿐 실제 consumer 경로를 검증하지 않는다.
- Expected: remount 순간의 progress와 cancelling snapshot이 후속 event 없이도 그대로 보이고, 실제 결과의 completed/cancelled/failed/errors가 store에 기록·replay돼야 한다.
- Actual: replay 직후 기본값으로 초기화되며 cancellation/error 결과는 production store에 보존되지 않는다.
- Impact: conflict 대기나 I/O 정지처럼 다음 progress event가 없는 시점에 재마운트하면 진행·취소 상태가 틀리며, 실패/취소가 completed로 기록될 수 있다.
- Suggested Fix: reset effect를 제거하고 job ID 전환 시 snapshot이 없을 때만 초기화한다. 모든 operation wrapper가 실제 `FileOpResult` 또는 exception을 terminal snapshot으로 정규화해 `finish()`에 전달하도록 공통 helper를 만든다.
- Re-audit Method: 후속 progress event가 없는 상태에서 progress/cancelling remount, cancelled result, partial errors, thrown error를 component harness로 검증한다.
- Owner: Architect / Coder
- Notes: ID-only stale overlay 문제는 개선됐지만 원 finding은 부분 해소다.

### [R8-DBG-F001] Ctrl+W와 탭 Delete가 job cancellation 경로를 우회한다

- Pass: Debug
- Pattern: Multiple Close Paths / Keyboard Behavior Divergence
- Area: keyboard shortcut, tab lifecycle, destructive background job
- Severity: Major
- Status: Needs Fix
- Summary: `mdi-tab-closing`은 마우스 × handler에서만 발행된다. App shortcut과 tab keydown은 공통 close callback만 호출한다.
- Evidence:
  - `App.svelte:230-235`의 `closeTab()`은 event를 발행하지 않는다.
  - `App.svelte:251`의 Ctrl+W는 `closeTab(activeTabId)`를 직접 호출한다.
  - `TabGroup.svelte:49-52`의 tab `Delete`도 `onTabClose()`만 호출한다.
  - `TabGroup.svelte:97-100`의 마우스 ×만 `mdi-tab-closing`을 먼저 발행한다.
  - job cancellation listener는 `pane-job-events.js:16-25`에서 이 event만 소비한다.
- Expected: mouse, Ctrl+W, tab Delete 등 모든 close command가 동일한 pre-close cancellation 정책을 통과해야 한다.
- Actual: keyboard로 닫은 job-owning tab의 file/archive 작업은 background에서 계속될 수 있다.
- Impact: 사용자가 탭을 닫아 중단됐다고 인식한 뒤에도 copy/move/archive가 파일을 계속 변경할 수 있다.
- Suggested Fix: pre-close event/취소 orchestration을 `App.closeTab()` 또는 단일 command router에 넣고 TabGroup의 개별 dispatch를 제거한다. 최소 한 탭 유지로 close가 거부될 때는 취소 event도 발행하지 않는다.
- Re-audit Method: job-owning tab을 마우스 ×, Ctrl+W, tab Delete 각각으로 닫고 해당 job ID의 backend cancel 호출·terminal state·파일 결과가 동일한지 검사한다.
- Owner: Coder
- Notes: 사용자 요청의 keyboard/mouse 동등성과 직접 연결된다.

### [R8-DBG-F002] terminal snapshot과 subscriber가 app lifetime 동안 무제한 보존된다

- Pass: Debug
- Pattern: Unbounded In-Memory Retention
- Area: app-level job store
- Severity: Minor
- Status: Needs Fix
- Summary: completed job, 닫힌 tab owner, 비어 있는 subscriber set을 제거하는 API나 TTL/LRU 상한이 없다.
- Evidence:
  - `pane-job-registry.js`의 `jobsByOwner`, `jobsById`, `subscribers`는 finish/unsubscribe 후 entry를 삭제하지 않는다.
  - 독립 probe에서 10,000개 job을 start/finish한 뒤 active size는 0이지만 첫 번째와 마지막 `snapshotJob()`이 모두 남았다.
- Expected: remount replay에 필요한 짧은 terminal retention 뒤 bounded cleanup을 수행하고 tab close 시 owner state를 제거해야 한다.
- Actual: process lifetime 동안 job ID와 progress/currentName snapshot이 누적된다.
- Impact: 장시간 사용 시 메모리와 파일명/경로 관련 상태가 불필요하게 누적된다.
- Suggested Fix: terminal TTL/LRU, 최대 completed job 수, empty subscriber set 정리, `closeOwner/closeTab` API를 추가한다.
- Re-audit Method: 10k~100k completed job churn 후 map/subscriber 수와 heap 상한을 assertion한다.
- Owner: Coder
- Notes: 보안 hard boundary는 아니지만 app-lifetime store에 필요한 자원 예산이다.

### [R8-DBG-F003] 새 UI·package smoke 완료 증거가 체크인된 gate로 재현되지 않는다

- Pass: Debug
- Pattern: Non-Reproducible E2E / False-Positive Smoke
- Area: WinApp UI E2E, package CI, evidence artifact
- Severity: Major
- Status: Needs Fix
- Summary: 실행 로그에는 실제 DnD/remount/NSIS cleanup PASS가 있으나 현재 script와 artifact가 같은 결론을 자동 assertion하지 않는다.
- Evidence:
  - `scripts/test-tauri-e2e.ps1`은 기본 shortcut/modal/delete-cancel만 실행하고 Icons DnD와 job remount scenario를 포함하지 않는다.
  - `artifacts/tauri-e2e`, `artifacts/package-smoke`, workspace `result.json`이 존재하지 않는다.
  - 동일-run worktree SHA의 생성 대상·정렬·명령이 기록되지 않아 재계산할 수 없다.
  - `test-package-smoke.ps1:34-41`은 `*MDI Cleaner*` 첫 registry entry를 사용해 이번 installer가 만든 entry인지, version이 맞는지 확인하지 않는다.
  - `:46-49`는 uninstall exit code만 확인하고 registry entry와 install directory 제거를 assertion하지 않는다. 로그의 “registry와 설치 디렉터리가 제거됐다”는 script gate가 아니다.
  - installed executable hash와 입력 artifact의 관계도 기록하지 않는다.
- Expected: 완료를 닫는 UI/NSIS 시나리오는 체크인된 deterministic script가 assertion하고 CI가 result/screenshot/tree/hash를 artifact로 보존해야 한다.
- Actual: 수동 관측 서술은 있으나 같은 failure mode를 CI에서 다시 실패시킬 경로가 없다. stale install entry가 있으면 package smoke가 잘못된 executable을 검증할 수 있다.
- Impact: DnD/remount/package regression 또는 설치 제거 잔여물이 있어도 품질 gate가 green일 수 있다.
- Suggested Fix:
  - DnD와 remount scenario를 `test-tauri-e2e.ps1` 또는 별도 checked-in script로 이동하고 source/target 결과, exact progress value, cancelling replay를 assertion한다.
  - package smoke는 install 전 registry snapshot을 기록하고 새/변경된 exact entry, expected version, installed exe hash를 검증한다.
  - uninstall 후 retry-bound registry key·install directory 부재를 assertion하고 모든 결과를 JSON artifact에 기록한다.
  - worktree evidence hash 생성 script와 입력 집합을 저장한다.
- Re-audit Method: 깨진 installer, stale entry, cleanup 잔여, DnD no-op, replay reset을 의도적으로 주입해 각 CI job이 non-zero인지 확인한다.
- Owner: Coder / CI Owner
- Notes: 사용자 실행이 실제로 실패했다는 판정이 아니라, release gate로 재현·보존되지 않았다는 finding이다.

## 5. Pass 3: Security Findings

### [R7-SEC-F003 Re-audit #1] verified-delete final object atomicity

- Pass: Security
- Pattern: Residual TOCTOU / Path Rebinding
- Area: destructive file operation
- Severity: Major
- Status: Hold
- Summary: 마지막 identity+전체 hash preflight와 path 기반 recycle 사이의 동일 object 보장은 구현되지 않았고 위험 승인도 받지 않았다.
- Evidence: `spec.md:1056`, `docs/security/accepted_risks.md:47-54`, `main.rs`의 검증 후 `trash::delete(path)` 호출.
- Expected: handle/PIDL 결합 또는 명시적으로 승인된 best-effort 위험.
- Actual: best-effort 계약과 보상 통제는 문서화됐으나 상태가 미승인/HOLD다.
- Impact: path rebinding 시 확인하지 않은 object를 휴지통 대상으로 삼을 가능성을 배제하지 못한다.
- Suggested Fix: 인간 보안 책임자가 위험을 승인해 owner/사유/만료/재검토 조건을 닫거나 object pinning 설계를 구현한다.
- Re-audit Method: 승인 기록 검토 또는 deterministic final-swap harness와 실제 NTFS 결과 identity 확인.
- Owner: Human Security Owner / Architect
- Notes: 사용자가 명시한 잔여 HOLD와 일치한다.

### [R7-SEC-F004 Re-audit #1] RustSec target reachability

- Pass: Security
- Pattern: Advisory Reachability Record
- Area: supply chain
- Severity: Minor (원 finding)
- Status: Verified
- Summary: 20개 warning의 핵심 Windows target 경로와 build/runtime 성격, owner, 재검토 시점이 기록됐다.
- Evidence: `dependency_advisories.md:22-34`; 독립 reverse tree와 cargo audit 수가 일치한다.
- Expected: generic allow가 아닌 package/path별 reachability와 expiry.
- Actual: rand 0.7/0.8, fxhash, unic, GTK/GLib가 분리됐다.
- Impact: 새 advisory를 generic exception에 숨길 가능성이 감소했다.
- Suggested Fix: CI artifact 보존은 R8-DBG-F003과 함께 완료한다.
- Re-audit Method: 최신 advisory DB와 Windows reverse tree 매핑.
- Owner: Auditor
- Notes: 원 finding 해소.

## 6. Cross-Pass Conflicts

### [R8-XPF-F001] app-level job 계약은 완료됐지만 keyboard close와 terminal consumer가 빠졌다

- Pass: Cross-Pass
- Pattern: Contract Complete / Consumer Partial
- Area: job lifecycle, keyboard equivalence
- Severity: Major
- Status: Needs Fix
- Summary: spec는 owner/type/progress/cancelling/terminal/error snapshot과 tab close cancellation을 완료 계약으로 기록하지만 production consumer가 일부 상태와 close route를 잃는다.
- Evidence: R7-DBG-F001 Re-audit #1, R8-DBG-F001, `spec.md:1057`.
- Expected: 모든 명시 상태와 모든 close route 소비.
- Actual: API shape만 존재하거나 mouse route에만 연결된 상태가 있다.
- Impact: 정적/단위 테스트는 통과하지만 실제 keyboard lifecycle이 달라진다.
- Suggested Fix: 두 Debug finding을 하나의 중앙 lifecycle orchestrator로 해결한다.
- Re-audit Method: component+actual WebView matrix.
- Owner: Architect / Coder
- Notes: Gate Impact — HOLD.

### [R8-XPF-F002] 실행 로그의 PASS와 CI gate의 assertion 범위가 다르다

- Pass: Cross-Pass
- Pattern: Evidence-to-Automation Drift
- Area: actual UI, package smoke, docs
- Severity: Major
- Status: Needs Fix
- Summary: 문서는 실제 행동 완료를 기록하지만 checked-in CI는 같은 failure mode를 재현하거나 결과 artifact를 보존하지 못한다.
- Evidence: R8-IMP-F001, R8-DBG-F003.
- Expected: 완료 문서의 각 행동이 non-zero gate와 artifact에 대응.
- Actual: 수동 로그와 automation 사이 coverage gap.
- Impact: 다음 변경에서 regress해도 완료 상태가 유지될 수 있다.
- Suggested Fix: behavior-to-script-to-artifact 추적표를 실행 로그에 추가한다.
- Re-audit Method: CI negative injection.
- Owner: Coder / CI Owner
- Notes: Gate Impact — HOLD.

## 7. Required Fixes Before PASS

1. R7-DBG-F001: replay reset effect를 제거하고 actual cancelled/failed/errors terminal 결과를 store에 연결한다.
2. R8-DBG-F001: mouse/Ctrl+W/tab Delete의 close orchestration을 하나로 통합한다.
3. R8-DBG-F003: Icons DnD·remount E2E와 강한 package install/uninstall assertion을 체크인하고 artifact를 보존한다.
4. R8-IMP-F001: spec/README 5개 언어/report/log/designs의 과거 상태를 superseded로 표시하고 최신 gate 상태를 동기화한다.
5. R8-DBG-F002: completed snapshot, closed owner, empty subscriber를 bounded cleanup한다.
6. R7-SEC-F003: 인간 보안 책임자 결정을 기록하거나 final object pinning을 구현한다.
7. 실제 외장 드라이브 unplug/replug와 동시 conflict/physical cross-volume source-delete failure injection을 통과한다.

## 8. Accepted Risks

- AR-001 session grant 위험은 기존 owner·2026-11-18 재검토 조건으로 유지한다.
- verified-delete final path rebinding은 **미승인**이므로 Accepted Risk가 아니다.
- RustSec warning은 target-aware triage 상태이며 신규 vulnerability가 아니다.

## 9. Needs Spec Clarification

- verified-delete best-effort 계약을 release에 허용할지는 인간 보안 책임자가 결정해야 한다. 현재 문서는 보장 한계를 정확히 썼지만 승인 상태가 닫히지 않았다.
- 그 외 archive no-auto-delete, 100k 목표, Explorer non-goal 범위는 이번 판정에 필요한 수준으로 명확하다.

## 10. Re-audit Checklist

- [ ] FileOpProgress remount 직후 후속 event 없이 정확한 bytes/progress/cancelling이 유지된다.
- [ ] copy/move/archive의 success/cancel/partial/error/throw가 terminal snapshot으로 보존된다.
- [ ] mouse ×, Ctrl+W, tab Delete 모두 job-owning tab에 같은 cancel command를 보낸다.
- [ ] close가 거부되는 마지막 탭은 job cancel event를 보내지 않는다.
- [ ] completed job과 닫힌 owner state가 bounded cleanup된다.
- [ ] Icons DnD와 remount regression이 checked-in WinApp script에서 non-zero gate다.
- [ ] package smoke가 exact 새 registry entry/version/hash와 post-uninstall cleanup을 assertion한다.
- [ ] CI evidence artifact에 command, worktree hash method, result JSON, screenshot/tree, artifact hash가 남는다.
- [ ] spec/README/report/log/designs가 100k·NSIS·job 상태에 한 결론을 낸다.
- [ ] verified-delete 위험 승인 또는 object pinning 구현이 완료된다.
- [ ] external unplug/replug, simultaneous conflict, physical cross-volume failure evidence가 있다.
- [ ] Node/Rust/build/fmt/Clippy/audit/UTF-8/AST/diff gate가 재통과한다.

## 11. Final Decision

**HOLD / Request changes**

archive, DnD surface, dependency triage, 100k 측정과 package 실행 증거는 의미 있는 진전이다. 그러나 job lifecycle은 keyboard close와 terminal/replay consumer에서 여전히 문서 계약을 위반한다. 또한 신규 실제 E2E와 package cleanup PASS가 체크인된 gate로 재현되지 않고, verified-delete 위험은 명시적으로 미승인이다. 자동 테스트 44/44와 Rust 48/48, 패키지 build 성공만으로 release PASS를 부여할 수 없다.

## 12. Coder Handoff

`C:/LocalDev/rust/MDI_Cleaner/docs/audit/audit_report_8.md`를 기준으로 R7-DBG-F001, R8-DBG-F001, R8-DBG-F003을 우선 수정한다. job lifecycle을 단일 orchestrator로 통합해 replay/terminal/keyboard close를 실제 consumer에서 검증하고, UI·package smoke를 checked-in WinApp/PowerShell gate와 artifact로 보존한다. 이후 문서 정본을 최신 run으로 동기화하고 verified-delete 위험에 대한 인간 보안 책임자 결정을 기록한 뒤 재감사를 요청한다.
