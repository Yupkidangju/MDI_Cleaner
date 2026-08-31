# D3D 통합 재감사 리포트 — 11차

- 감사일: 2026-08-31
- 프로젝트: MDI_Cleaner `2.1.0-alpha.7`
- 기준 리포트: `docs/audit/audit_report_10.md`
- 감사 기준: `spec.md`, `AI_AUDIT_DOC_STANDARD.md`, 10차 수정 요청·실행 로그 14절·R10 session artifact
- 감사 유형: 수정 반영 재감사, 3-pass 통합
- 최종 판정: **HOLD / Request changes**

## 0. 감사 요약

R10의 concurrent close 코드 finding은 구조적으로 해소됐다. App-level coordinator는 첫 await 전에 close reservation을 만들고 FIFO로 transaction을 직렬화하며 commit 직전에 최소 1탭과 active tab을 다시 계산한다. TabGroup은 예약 중인 탭과 남은 예약 용량이 없는 close 입력을 비활성화한다. unit barrier는 peak transaction 1, 최종 tab 1개와 유효 active ID를 검증한다.

사용자 보존 R10 session은 동일 debug SHA에서 정상 3회와 cancel failure negative를 통과했다. 그러나 독립 재실행은 비결정적이었다.

- 독립 session 1: pass-1 concurrent barrier에서 `tabs=2, disabled=False`로 실패했다.
- 독립 session 2: 동일 binary SHA에서 정상 3회와 negative injection이 모두 통과했다.
- 실패는 최소 1탭 invariant 파괴가 아니라 mouse×/tab Delete/UIA Invoke 중 한 close 입력이 reservation에 들어오지 않은 형태다. 현재 artifact에는 어느 입력이 누락됐는지 기록되지 않는다.

Rust debug gate도 첫 실행에서 `session_grant_root...identity`가 실패하고 shared test lock poison으로 3건이 연쇄 실패했다. 해당 테스트 단독과 debug 전체 재실행은 통과했다. unrelated path validation이 invalid grant를 먼저 prune할 수 있어 기대 오류가 `SESSION_GRANT_IDENTITY_CHANGED`가 아닌 `PATH_OUTSIDE_SESSION_SCOPE`로 바뀌는 global-state race가 원인 후보다. release는 처음부터 48/48을 통과했다.

또한 `tests/.runtime/r10-readiness-diagnose`에 WebView2 cache/profile 파일 141개, 9,994,891 bytes가 남아 있어 실행 로그의 “runtime fixture 0”과 다르다. 사용자가 정리한 562.7MB fixture와는 별개의 잔여물이다.

따라서 새 Critical은 없고 close coordinator 구현은 Verified지만 release 증거와 debug 테스트가 deterministic하지 않다. verified-delete path rebinding은 인간 미승인이고 물리 환경 gate도 남아 있으므로 판정은 **HOLD / Request changes**다.

### 10차 finding 재감사 매핑

| 원 finding | 변경 대조 | 11차 상태 |
| --- | --- | --- |
| R10-DBG-F001 concurrent async close | coordinator reservation/FIFO/revalidation, unit barrier, R10 E2E | **Verified in code — E2E flake는 R11-DBG-F001** |
| R10-IMP-F001 formal HOLD/evidence metadata | accepted-risk 갱신일, worktree hash, 최신 HOLD 3항목 개선 | **Partially Verified — formal 5절 중복 잔존** |
| R7-SEC-F003 verified-delete 원자성 | 인간 승인 없음 | **Hold** |

## 1. Audit Scope

### 프로젝트·변경 범위

- 경로: `C:/LocalDev/rust/MDI_Cleaner`
- 유형: Windows Tauri 2 + Rust + Svelte 5 파일 관리자
- 재감사 초점: App-level close coordinator, concurrent input barrier, cancel negative, global Rust grant tests, fixture cleanup, security HOLD

### 확인한 문서·artifact

- `spec.md`, `designs.md`, `IMPLEMENTATION_SUMMARY.md`, `README.md`
- `docs/audit/audit_report_10.md`
- `docs/multi_audit/1/re_audit_report_1.md`
- `docs/multi_audit/1/re_audit_execution_log_1.md`
- `docs/security/accepted_risks.md`
- 사용자 R10 session `artifacts/tauri-e2e-r10/session-20260831-162506-883`
- 독립 실패 session `artifacts/tauri-e2e-r10-independent/session-20260831-164614-768`
- 독립 성공 session `artifacts/tauri-e2e-r10-independent-retry/session-20260831-164836-166`

### 확인한 구현·테스트·CI

- `src/lib/tab-close-coordinator.js`
- `src/lib/tab-close-transaction.js`, pane job registry/events
- `src/App.svelte`, `src/components/TabGroup.svelte`
- `tests/interaction-policy.test.mjs`, `tests/project-contracts.test.mjs`
- `scripts/test-r8-lifecycle-e2e.ps1`, `scripts/test-r9-lifecycle-e2e.ps1`
- Rust session-grant scope/identity tests와 shared test lock
- package smoke와 worktree evidence script

### 독립 재실행 결과

| 검증 | 결과 |
| --- | --- |
| worktree evidence | PASS, `FDC5706F...B13FC`, 186 entries — 실행 로그와 일치 |
| R10 wrapper session 1 | **FAIL**, pass-1 concurrent barrier `tabs=2, disabled=False` |
| R10 wrapper session 2 | PASS, 동일 SHA 정상 3회 + negative non-zero |
| Node | PASS, 52/52 |
| Vite build | PASS, 163 modules, JS gzip 73.79 kB, CSS gzip 7.39 kB |
| performance | PASS, keyboard 7.4313 ms, bundle budget 통과 |
| Rust debug 최초 | **FAIL, 44/48**, identity test 1건 + lock poison 연쇄 3건 |
| Rust debug targeted | PASS, 1/1 |
| Rust debug 재실행 | PASS, 48/48, ignored 0 |
| Rust release | PASS, 48/48, ignored 0 |
| cargo check/fmt/debug+release Clippy | PASS |
| npm audit/install scripts | vulnerability 0 / 미검토 0 |
| cargo audit | vulnerability 0, warning 20 기존 triage |
| strict UTF-8 | PASS, 현재 감사 전 inventory 131개 중 오류 0 |
| PowerShell AST | PASS, 6개 중 오류 0 |
| `git diff --check` | 내용 오류 0, 기존 LF→CRLF 경고만 존재 |
| install/process | uninstall entry 0, app process 0 |
| runtime residue | **141 files / 9,994,891 bytes 남음** |

### artifact 무결성

- current debug app SHA `28AD7D0B...F6B9096`은 사용자 R10 session 및 두 독립 session과 일치한다.
- user R10 summary와 negative artifact hash는 실행 로그와 일치한다.
- 첫 독립 failure는 fresh failed result JSON을 남겼으며 stale artifact 문제는 재발하지 않았다.
- 두 번째 독립 session은 fresh summary에서 3 passes/negative non-zero를 기록했다.

## 2. Excluded Scope

- package install/uninstall 독립 재실행
- 실제 외장 드라이브 unplug/replug identity race
- 실제 동시 conflict와 physical cross-volume source-delete failure injection
- verified-delete final path swap handle/PIDL 재현
- 휴지통으로 이동된 562.7MB fixture의 휴지통 내부 내용 검증 또는 영구 삭제

## 3. Pass 1: Implementation Compliance Findings

### [R10-IMP-F001 Re-audit #1] formal HOLD와 evidence metadata

- Pass: Implementation
- Pattern: Residual Documentation Drift
- Area: re-audit report, execution log, accepted risk
- Severity: Minor
- Status: Needs Documentation Recovery
- Summary: latest 절과 accepted-risk 날짜·worktree hash는 개선됐지만 formal HOLD 5절은 여전히 조건을 중복하고 verified-delete를 직접 열거하지 않는다.
- Evidence: `re_audit_report_1.md` 5절의 1·3번 중복, 마지막 10절과 실행 로그 14절의 정확한 최신 HOLD 3항목.
- Expected: formal HOLD 목록도 verified-delete/외장 identity/동시 conflict+physical cross-volume 세 항목으로 일치.
- Actual: 최신 절을 읽어야 정확한 상태를 얻는다.
- Impact: source 안전성 영향은 없으나 정본 추적성이 낮아진다.
- Suggested Fix: 5절을 최신 세 항목으로 직접 교체하고 과거 항목은 history 절로 이동한다.
- Re-audit Method: formal/latest HOLD 목록 diff.
- Owner: Coder / Auditor
- Notes: accepted-risk 갱신일과 worktree evidence는 Verified다.

## 4. Pass 2: Debug / Engineering Quality Findings

### [R10-DBG-F001 Re-audit #1] App-level concurrent close coordinator

- Pass: Debug
- Pattern: Global Reservation and FIFO Transaction
- Area: async tab lifecycle
- Severity: Major (원 finding)
- Status: Verified
- Summary: 서로 다른 close를 첫 await 전에 예약하고 전역 FIFO로 직렬화하며 최소 1탭과 active ID를 commit 시 검증한다.
- Evidence:
  - `tab-close-coordinator.js`의 reservation, queue, pre/post invariant 검증.
  - TabGroup의 `closingTabIds`와 reservation capacity 기반 disabled.
  - Node barrier/최소 탭 tests.
  - 사용자와 독립 성공 R10 session의 count=1, valid=true, reserved=0.
- Expected: 어떤 accepted transaction interleaving에서도 최소 한 탭 유지.
- Actual: source/unit/성공 E2E에서 충족한다.
- Impact: 원 0-tab race 해소.
- Suggested Fix: E2E input determinism은 R11-DBG-F001에서 별도 처리한다.
- Re-audit Method: barrier unit과 actual multi-input E2E.
- Owner: Auditor
- Notes: coordinator 알고리즘 자체의 반례는 확인되지 않았다.

### [R11-DBG-F001] concurrent close E2E가 동일 binary에서 session별로 flake한다

- Pass: Debug
- Pattern: Non-Deterministic UI Input Gate
- Area: mouse×, tab Delete, UIA Invoke barrier
- Severity: Major
- Status: Needs Fix
- Summary: 사용자 session과 독립 재시도는 통과했지만 첫 독립 session은 첫 pass에서 close 입력 하나가 reservation되지 않아 2개 탭이 남았다.
- Evidence:
  - failure artifact: stage `concurrent-close-barrier`, `tabs=2 active=... disabled=False target=False staging=0`.
  - 같은 debug SHA의 다음 session은 정상 3회 PASS.
  - E2E는 `SetFocus(); SendKeys('{DELETE}')` 후 100ms, UIA Invoke 후 100ms로 입력하고 각 입력의 reservation/commit acceptance를 개별 기록하지 않는다.
  - result는 최종 tab count만 기록해 어느 source가 누락됐는지 알 수 없다.
- Expected: 동일 binary/session 환경에서 각 input source가 accepted/reserved/committed 상태를 결정적으로 남기며 반복 실행이 같은 결과를 내야 한다.
- Actual: 1개 session 실패, 다음 session 성공.
- Impact: CI가 제품 회귀 없이 red가 되거나 실제 keyboard 경로 누락을 flake로 오인할 수 있다.
- Suggested Fix: 각 mouse/delete/UIA 입력 후 exact reservation state에서 해당 tab ID와 source가 수락됐는지 기다린다. keyboard focus 확인과 bounded retry를 추가하고 artifact에 per-input requested/accepted/reserved/committed/error를 기록한다. barrier algorithm test와 실제 keyboard UX test를 분리해 원인을 격리한다.
- Re-audit Method: 같은 binary로 전체 wrapper 3 session 연속 PASS, 각 session 내부 3 pass, 총 9 positive barrier를 요구한다.
- Owner: Coder / CI Owner
- Notes: coordinator correctness와 별개의 E2E determinism finding이다.

### [R11-DBG-F002] session-grant security tests가 global prune 경쟁과 lock poison으로 flake한다

- Pass: Debug
- Pattern: Shared Global State Race / Cascading Poison
- Area: Rust debug tests, session grant identity
- Severity: Major
- Status: Needs Fix
- Summary: invalid grant replacement 후 unrelated path validation이 먼저 grant snapshot을 prune하면 identity test가 기대하는 `SESSION_GRANT_IDENTITY_CHANGED` 대신 `PATH_OUTSIDE_SESSION_SCOPE`를 받을 수 있다.
- Evidence:
  - 최초 debug run에서 `session_grant_root...` assertion 실패 후 `GRANT_TEST_LOCK` poison으로 verified delete/text preview 3건 연쇄 실패.
  - targeted identity test와 전체 재실행은 통과.
  - `validate_ipc_path(C:\Windows)` 같은 unrelated scope 검사도 `ensure_webview_session_scope`에서 전역 invalid grants를 `retain`으로 제거한다.
  - `webview_기본_scope...` 테스트는 `GRANT_TEST_LOCK`을 잡지 않지만 global grant pruning path를 실행한다.
- Expected: security test 순서와 스레드 interleaving에 관계없이 결정적 오류·cleanup, 한 assertion failure가 다른 테스트 lock을 poison하지 않음.
- Actual: 동일 source의 첫 run 실패, 재실행 성공.
- Impact: CI 신뢰도 저하와 session identity regression 진단 왜곡. runtime은 fail-closed지만 사용자에게 반환되는 오류 의미가 경쟁에 따라 달라진다.
- Suggested Fix: grant-mutating/validating tests 전체를 동일 isolation guard로 묶거나 grant state를 test-local dependency로 주입한다. invalid grant tombstone 또는 requested-path 기준 pruning으로 `IDENTITY_CHANGED` 신호를 경쟁 없이 보존한다. test lock poison은 복구 guard/teardown으로 연쇄 실패를 막는다.
- Re-audit Method: `--test-threads` 다중 설정과 반복 50~100회에서 identity/verified-delete/scope tests가 모두 안정적으로 통과하는지 확인한다.
- Owner: Coder
- Notes: release safety는 fail-closed이며 이번 finding은 determinism/error-contract 문제다.

### [R11-DBG-F003] runtime cleanup 보고와 실제 WebView profile 잔여가 다르다

- Pass: Debug
- Pattern: Incomplete Fixture Inventory
- Area: test cleanup, execution log
- Severity: Minor
- Status: Needs Fix
- Summary: 대형 fixture는 정리됐지만 project runtime 아래 진단 WebView profile이 남았다.
- Evidence: `tests/.runtime/r10-readiness-diagnose/.webview2` 아래 141 files, 9,994,891 bytes, 63 directories. 실행 로그 14절은 runtime fixture 0으로 기록한다.
- Expected: runtime 0은 모든 file을 포함하거나 WebView cache/profile을 별도 잔여 범주로 정확히 기록.
- Actual: 데이터 fixture만 0으로 계산한 것으로 보이며 실제 file count는 0이 아니다.
- Impact: 후속 E2E state 오염과 cleanup 증거 불일치.
- Suggested Fix: 정확한 소유 경로를 확인해 recoverable cleanup하거나, 의도 보존 시 이름·크기·제외 사유를 실행 로그에 기록한다. E2E는 session별 unique user-data dir를 finally에서 정리한다.
- Re-audit Method: `tests/.runtime` recursive file/byte count와 process/handle 0 확인.
- Owner: Coder / Auditor
- Notes: 562.7MB 휴지통 이동과 별개의 9.99MB 잔여다.

## 5. Pass 3: Security Findings

### [R7-SEC-F003 Re-audit #4] verified-delete final path rebinding

- Pass: Security
- Pattern: Residual TOCTOU / Path Rebinding
- Area: destructive verified delete
- Severity: Major
- Status: Hold
- Summary: 보장 한계와 보상 통제는 명확하지만 인간 보안 책임자의 승인이 없다.
- Evidence: `spec.md:1056`, `accepted_risks.md` Not Approved, 검증 후 path recycle 구조.
- Expected: object pinning 구현 또는 명시적 인간 승인.
- Actual: Not Approved/HOLD.
- Impact: 검증 object와 recycle object 동일성 미보장.
- Suggested Fix: 인간 승인 또는 handle/PIDL/object pinning과 NTFS 검증.
- Re-audit Method: 승인 provenance 또는 final-swap harness.
- Owner: Human Security Owner / Architect
- Notes: 사용자가 명시한 release HOLD와 일치한다.

## 6. Cross-Pass Conflicts

### [R11-XPF-F001] 정본 로그는 lifecycle/Rust gate PASS지만 독립 첫 실행은 각각 실패했다

- Pass: Cross-Pass
- Pattern: Green Summary / Flaky Reproduction
- Area: FIN-F011/FIN-F013, Rust security tests
- Severity: Major
- Status: Needs Fix
- Summary: 보존 success artifact는 유효하지만 independent clean-like execution에서 UI와 Rust debug가 각각 한 번 실패했다.
- Evidence: R11-DBG-F001, R11-DBG-F002.
- Expected: release gate는 재실행 여부에 의존하지 않는 결정적 결과.
- Actual: retry 후 green.
- Impact: 품질 gate가 제품 상태보다 실행 순서/입력 timing을 반영한다.
- Suggested Fix: retry로 green을 만드는 대신 원인 격리와 반복 stability gate를 추가한다.
- Re-audit Method: UI 3 sessions×3 passes, Rust high-risk subset 100 iterations.
- Owner: Coder / CI Owner
- Notes: Gate Impact — Request changes.

## 7. Required Fixes Before PASS

1. R11-DBG-F001: concurrent close E2E의 per-input acceptance/focus/barrier artifact를 추가하고 multi-session 안정성을 증명한다.
2. R11-DBG-F002: Rust global grant state와 lock poison을 격리해 debug security tests를 반복 안정화한다.
3. R11-DBG-F003: 남은 WebView runtime profile을 정리하거나 정확히 문서화한다.
4. R10-IMP-F001: formal HOLD 목록을 최신 세 항목으로 정리한다.
5. R7-SEC-F003: verified-delete 인간 승인 또는 object pinning을 완료한다.
6. 실제 외장 드라이브 identity race와 실제 동시 conflict/physical cross-volume failure injection을 통과한다.

## 8. Accepted Risks

- AR-001 session grant 위험은 기존 승인 조건으로 유지한다.
- verified-delete path rebinding은 Not Approved이며 Accepted Risk가 아니다.
- E2E/Rust test flake도 승인하지 않았다.

## 9. Needs Spec Clarification

- verified-delete 위험은 인간 보안 책임자 결정이 필요하다.
- invalid grant를 unrelated IPC가 먼저 발견한 경우 해당 grant의 후속 요청에 `IDENTITY_CHANGED`를 유지할지 `OUTSIDE_SCOPE`로 강등할지 오류 계약을 명시해야 한다. 안전성은 모두 거부지만 진단/UX 의미가 다르다.

## 10. Re-audit Checklist

- [ ] R10 concurrent wrapper가 동일 binary에서 3 session×3 pass 연속 통과한다.
- [ ] 각 close input의 tab ID/source/requested/accepted/reserved/committed가 artifact에 있다.
- [ ] keyboard focus와 Delete 전달을 exact assertion한다.
- [ ] Rust grant/scope/destructive subset이 병렬 반복 100회 통과한다.
- [ ] assertion failure 후 shared lock poison이 다른 tests를 연쇄 실패시키지 않는다.
- [ ] invalid grant error contract가 spec/test/source에서 일치한다.
- [ ] `tests/.runtime` recursive file/byte count가 문서 상태와 일치한다.
- [ ] formal HOLD 목록이 최신 세 항목이다.
- [ ] verified-delete 인간 결정 또는 object pinning이 완료된다.
- [ ] 외장 드라이브·동시 conflict·physical cross-volume evidence가 있다.
- [ ] 전체 unit/E2E/build/fmt/clippy/audit/UTF-8/AST/diff gate가 retry 없이 통과한다.

## 11. Final Decision

**HOLD / Request changes**

R10 coordinator 알고리즘과 fail-closed cancellation은 해소됐고 성공 session artifact도 유효하다. 그러나 실제 R10 E2E와 Rust debug security suite가 독립 첫 실행에서 실패하고 retry에서 통과했다. release gate의 결정성이 아직 부족하다. verified-delete 인간 미승인과 물리 환경 gate도 남아 있으므로 PASS 또는 PASS WITH KNOWN RISKS를 부여하지 않는다.

## 12. Coder Handoff

`C:/LocalDev/rust/MDI_Cleaner/docs/audit/audit_report_11.md`를 기준으로 R11-DBG-F001과 R11-DBG-F002를 우선 수정한다. concurrent E2E에서 각 input acceptance와 focus를 run artifact에 기록하고 3 session×3 pass 안정성을 증명한다. Rust session-grant global state를 격리해 high-risk subset을 반복 병렬 실행해도 첫 run부터 통과시키고, runtime profile·formal HOLD 문서를 정리한 뒤 재감사를 요청한다.
