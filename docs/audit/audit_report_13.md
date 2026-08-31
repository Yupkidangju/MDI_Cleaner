# D3D 통합 재감사 리포트 — 13차

- 감사일: 2026-08-31
- 프로젝트: MDI_Cleaner `2.1.0-alpha.7`
- 기준 리포트: `docs/audit/audit_report_12.md`
- 감사 기준: `spec.md`, `AI_AUDIT_DOC_STANDARD.md`, 12차 수정 요청·실행 로그 16절·R12 artifacts
- 감사 유형: 수정 반영 재감사, 3-pass 통합
- 최종 판정: **HOLD — Remaining Security/Physical Gates Only**

## 0. 감사 요약

12차의 접근성 finding은 해소됐다.

- close commit 후 Svelte render를 기다리고 결과 active tab button으로 focus를 복원한다.
- 연속 close는 generation으로 늦은 중간 focus 복원을 폐기한다.
- mouse close, tab Delete, Ctrl+W, UIA Invoke 각각에서 App tab IDs, UIA TabItem IDs, SelectionItem, keyboard focus가 같은 active tab으로 수렴한다.
- 사용자 R12 batch와 독립 batch 모두 동일 debug binary에서 3 sessions × 3 passes, 총 9/9를 통과했다.
- 사용자 artifact 기준 source convergence 36/36, 최소 102ms·최대 155ms로 10초 budget 안이다.
- internal lifecycle ledger는 `role=status`가 제거되고 non-live Group으로 분리됐다.
- R11 Rust grant stability도 독립 100 iterations/800 executions에서 first attempt PASS를 유지했다.

현재 implementation/debug pass에서 새 Critical/Major/Minor finding은 발견되지 않았다. Node 52/52, Rust debug/release 50/50, build·performance·Clippy·rustfmt·dependency audit·UTF-8·PowerShell AST·diff와 runtime cleanup이 모두 통과했다.

다만 전체 release는 PASS가 아니다. verified-delete final path rebinding은 인간 보안 책임자가 명시적으로 승인하지 않았고, 실제 외장 드라이브 identity race 및 실제 동시 conflict/physical cross-volume failure injection이 남아 있다. 따라서 최종 판정은 **HOLD**를 유지한다.

### 12차 finding 재감사 매핑

| 원 finding | 변경 대조 | 13차 상태 |
| --- | --- | --- |
| R12-IMP-F001 App/UIA tab convergence | source별 focus restoration, App/UIA/Selection/focus 36/36 | **Verified** |
| R12-IMP-F002 production live ledger | role status 제거, non-live Group 확인 | **Verified** |
| R11-DBG-F001 input determinism | 사용자·독립 3×3 batch 유지 | **Verified** |
| R11-DBG-F002 Rust grant isolation | 사용자·독립 800/800 유지 | **Verified** |
| R11-DBG-F003 runtime cleanup | recursive file/byte 0 유지 | **Verified** |
| R7-SEC-F003 verified-delete 원자성 | 인간 승인 없음 | **Hold** |

## 1. Audit Scope

### 프로젝트·변경 범위

- 경로: `C:/LocalDev/rust/MDI_Cleaner`
- 유형: Windows Tauri 2 + Rust + Svelte 5 파일 관리자
- 재감사 초점: close focus restoration, App/DOM/UIA convergence, production ledger exposure, R11 regression stability, security/physical HOLD

### 확인한 문서·artifact

- `spec.md`, `designs.md`, `IMPLEMENTATION_SUMMARY.md`, `README.md`
- `docs/audit/audit_report_12.md`
- `docs/multi_audit/1/re_audit_report_1.md`
- `docs/multi_audit/1/re_audit_execution_log_1.md`
- `docs/security/accepted_risks.md`
- 사용자 R12 batch `artifacts/tauri-e2e-r12/batch-20260831-182720-458`
- 독립 R12 batch `artifacts/tauri-e2e-r12-independent/batch-20260831-201631-575`
- 사용자·독립 Rust grant stability artifacts

### 확인한 구현·테스트·CI

- `src/App.svelte`, `src/components/TabGroup.svelte`
- tab close coordinator/transaction/job store
- lifecycle E2E scripts와 source별 focus/UIA ledger
- R11 multi-session wrapper와 Rust stability script
- session grant tombstone/isolation tests
- 전체 Node/Rust/CI/package configuration

### 독립 재실행 결과

| 검증 | 결과 |
| --- | --- |
| worktree evidence | PASS, `8C949779...9B88D`, 190 entries — 로그와 일치 |
| R12 E2E batch | PASS, 3 sessions × 3 passes = 9/9, 동일 app SHA |
| source convergence | PASS, 4 sources/pass, App/UIA selected/focus 일치 |
| R12 Rust stability | PASS, first attempt, 100 iterations, 800/800 |
| Node | PASS, 52/52 |
| Vite build | PASS, 163 modules, JS gzip 73.86 kB, CSS gzip 7.39 kB |
| performance | PASS, keyboard 9.6153 ms, bundle budget 통과 |
| Rust debug | PASS, 50/50, ignored 0 |
| Rust release | PASS, 50/50, ignored 0 |
| cargo check/fmt/debug+release Clippy | PASS |
| npm audit/install scripts | vulnerability 0 / 미검토 0 |
| cargo audit | vulnerability 0, warning 20 기존 target-aware triage |
| strict UTF-8 | PASS, 현재 감사 전 inventory 131개 중 오류 0 |
| PowerShell AST | PASS, 8개 중 오류 0 |
| `git diff --check` | 내용 오류 0, 기존 LF→CRLF 경고만 존재 |
| runtime/install/process | runtime files 0, install entry 0, app process 0 |

### artifact 무결성

- current debug app SHA `818561F4...F6B07`은 사용자·독립 R12 batch와 일치한다.
- worktree evidence와 entry count를 현재 재계산해 로그와 일치함을 확인했다.
- 사용자 R12 pass artifact는 source별 focus source/target/restored generation, App/UIA tab sets, SelectionItem, focused automation ID, convergence duration을 보존한다.
- independent R12 batch는 동일 source-built binary에서 9/9를 재현했다.
- Rust stability 사용자·독립 artifacts는 동일 test executable SHA에서 800/800을 기록한다.

## 2. Excluded Scope

- package install/uninstall 독립 재실행
- 실제 외장 드라이브 unplug/replug identity race
- 실제 동시 conflict와 physical cross-volume source-delete failure injection
- verified-delete final path swap handle/PIDL 재현
- Windows 휴지통으로 이동된 과거 fixture의 휴지통 내부 검증·영구 삭제

## 3. Pass 1: Implementation Compliance Findings

### [R12-IMP-F001 Re-audit #1] App/DOM/UIA tab convergence

- Pass: Implementation
- Pattern: Accessibility Projection Convergence
- Area: tabs, focus, Windows UIA
- Severity: Major (원 finding)
- Status: Verified
- Summary: close 후 App state, UIA tab set/selected item과 keyboard focus가 bounded 시간 안에 같은 tab으로 수렴한다.
- Evidence: 사용자·독립 R12 3×3, source별 convergence artifacts, focus generation source.
- Expected: mouse/keyboard/UIA close 이후 모든 projection의 동일 active tab.
- Actual: 36/36 source convergence와 독립 9/9에서 충족한다.
- Impact: 원 stale removed-tab 접근성 문제 해소.
- Suggested Fix: 현재 focus/UIA convergence gate를 유지한다.
- Re-audit Method: source별 App/DOM/UIA triple-state polling.
- Owner: Auditor
- Notes: 원 finding 해소.

### [R12-IMP-F002 Re-audit #1] internal lifecycle ledger accessibility exposure

- Pass: Implementation
- Pattern: Non-Live Test Instrumentation
- Area: accessibility tree, E2E telemetry
- Severity: Minor (원 finding)
- Status: Verified
- Summary: ledger가 live status 역할에서 제거되고 non-live group으로 유지된다.
- Evidence: App source의 `role=group`, `aria-live=off`; artifacts의 LiveSetting Off/NotSupported 36/36.
- Expected: internal state가 screen-reader live announcement가 아님.
- Actual: 충족.
- Impact: 원 internal telemetry live announcement 위험 해소.
- Suggested Fix: ledger를 bounded/non-live 상태로 유지하고 가능하면 향후 debug-only surface로 이동한다.
- Re-audit Method: release UIA LiveSetting 검사.
- Owner: Auditor
- Notes: 원 finding 해소.

## 4. Pass 2: Debug / Engineering Quality Findings

### [R11-DBG-F001 Re-audit #2] concurrent input stability

- Pass: Debug
- Pattern: Multi-Session Deterministic E2E
- Area: mouse/delete/UIA close ledger
- Severity: Major (원 finding)
- Status: Verified
- Summary: input acceptance와 focus를 명시적으로 기다리고 사용자·독립 multi-session batch가 모두 통과한다.
- Evidence: R11/R12 user and independent batches.
- Expected: source별 accepted/reserved/committed/error와 반복 가능성.
- Actual: 충족.
- Impact: 원 E2E flake 해소.
- Suggested Fix: gate 유지.
- Re-audit Method: 3×3 batch.
- Owner: Auditor
- Notes: 원 finding 해소.

### [R11-DBG-F002 Re-audit #2] Rust grant isolation stability

- Pass: Debug
- Pattern: Repeatable High-Risk State Tests
- Area: session grant, verified delete, preview scope
- Severity: Major (원 finding)
- Status: Verified
- Summary: isolation guard와 invalid tombstone error 계약이 반복 병렬 실행에서 안정적이다.
- Evidence: 사용자·독립 100 iterations, 800/800, first attempt PASS.
- Expected: 순서·병렬도에 무관한 결과와 poison recovery.
- Actual: 충족.
- Impact: 원 debug security test flake 해소.
- Suggested Fix: stability gate 유지.
- Re-audit Method: 100×8 repeated suite.
- Owner: Auditor
- Notes: 원 finding 해소.

### [R11-DBG-F003 Re-audit #2] runtime cleanup

- Pass: Debug
- Pattern: Fixture Cleanup
- Area: tests/.runtime
- Severity: Minor (원 finding)
- Status: Verified
- Summary: current runtime recursive file와 bytes가 0이다.
- Evidence: 실행 로그와 독립 filesystem count.
- Expected: session user-data/fixtures cleanup.
- Actual: 충족.
- Impact: 원 잔여 profile 해소.
- Suggested Fix: unique user-data dir와 finally cleanup 유지.
- Re-audit Method: recursive count/process check.
- Owner: Auditor
- Notes: 원 finding 해소.

## 5. Pass 3: Security Findings

### [R7-SEC-F003 Re-audit #6] verified-delete final path rebinding

- Pass: Security
- Pattern: Residual TOCTOU / Path Rebinding
- Area: destructive verified delete
- Severity: Major
- Status: Hold
- Summary: 보장 한계와 보상 통제는 명확하지만 인간 보안 책임자의 승인이 없다.
- Evidence: `spec.md:1056`, accepted-risk Not Approved, 검증 후 path recycle 구조.
- Expected: object pinning 구현 또는 명시적 인간 승인.
- Actual: Not Approved/HOLD.
- Impact: 검증 object와 recycle object 동일성 미보장.
- Suggested Fix: 인간 승인 또는 handle/PIDL/object pinning과 NTFS 검증.
- Re-audit Method: 승인 provenance 또는 final-swap harness.
- Owner: Human Security Owner / Architect
- Notes: release HOLD의 첫 번째 조건이다.

## 6. Cross-Pass Conflicts

새로운 cross-pass conflict는 발견되지 않았다. implementation/debug 문서·코드·artifact는 같은 결론을 지지한다. 전체 HOLD는 미해소 security/physical gate에서만 발생한다.

## 7. Required Fixes Before PASS

1. R7-SEC-F003: verified-delete 인간 승인 또는 object pinning을 완료한다.
2. 실제 외장 드라이브 unplug/replug identity race를 통과한다.
3. 실제 동시 conflict와 physical cross-volume source-delete failure injection을 통과한다.

## 8. Accepted Risks

- AR-001 session grant 위험은 기존 승인 조건으로 유지한다.
- verified-delete path rebinding은 Not Approved이며 Accepted Risk가 아니다.
- 이번 재감사에서 새 위험 승인은 없다.

## 9. Needs Spec Clarification

- verified-delete 위험은 인간 보안 책임자 결정이 필요하다.
- 나머지 lifecycle·accessibility·test 계약은 현재 판정에 필요한 수준으로 명확하다.

## 10. Re-audit Checklist

- [ ] verified-delete 인간 결정 또는 object pinning이 완료된다.
- [ ] 실제 외장 드라이브 identity race evidence가 있다.
- [ ] 실제 동시 conflict·physical cross-volume failure evidence가 있다.
- [ ] R12 UIA convergence 3×3 gate가 유지된다.
- [ ] Rust grant 800/800 stability가 유지된다.
- [ ] 전체 unit/E2E/build/fmt/clippy/audit/UTF-8/AST/diff gate가 통과한다.

## 11. Final Decision

**HOLD — Remaining Security/Physical Gates Only**

12차 accessibility finding과 11차 engineering flake는 모두 독립 재현으로 해소됐다. implementation/debug pass에는 open Critical/Major/Minor가 없다. 그러나 verified-delete 위험은 인간 미승인이고 두 물리 환경 gate도 실행되지 않았으므로 release PASS 또는 PASS WITH KNOWN RISKS를 부여하지 않는다.

## 12. Coder Handoff

`C:/LocalDev/rust/MDI_Cleaner/docs/audit/audit_report_13.md`를 기준으로 남은 세 HOLD 조건만 처리한다. verified-delete에 대해 인간 보안 책임자의 명시적 승인 또는 filesystem object pinning 구현을 확보하고, 실제 외장 드라이브 identity race 및 실제 동시 conflict/physical cross-volume failure injection의 artifact를 보존한 뒤 재감사를 요청한다. 기존 R12 UIA 3×3과 Rust grant 800/800 회귀 gate는 유지한다.
