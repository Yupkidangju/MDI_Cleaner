# D3D 통합 재감사 리포트 — 12차

- 감사일: 2026-08-31
- 프로젝트: MDI_Cleaner `2.1.0-alpha.7`
- 기준 리포트: `docs/audit/audit_report_11.md`
- 감사 기준: `spec.md`, `AI_AUDIT_DOC_STANDARD.md`, 11차 수정 요청·실행 로그 15절·R11 artifacts
- 감사 유형: 수정 반영 재감사, 3-pass 통합
- 최종 판정: **HOLD / Request changes**

## 0. 감사 요약

11차의 두 비결정성 finding은 해소됐다.

- concurrent close E2E는 각 입력의 requested/accepted/reserved/committed/error와 keyboard focus를 run artifact에 기록한다.
- 사용자 batch와 독립 batch 모두 동일 debug SHA에서 3 sessions × 3 passes, 총 9/9를 통과했다.
- Rust grant high-risk suite는 test-local isolation guard, poison recovery, invalid grant tombstone 계약을 적용했다.
- 사용자와 독립 실행 모두 100 iterations × 8 tests, 총 800/800을 첫 시도부터 실패 0으로 통과했다.
- formal HOLD 목록, accepted-risk 날짜, worktree hash와 runtime cleanup도 현재 상태에 맞게 정리됐다.
- Node 52/52, Rust debug/release 각각 50/50과 전체 정적·보안 게이트가 통과했다.

하지만 R11 E2E artifact는 최종 접근성 tree 불일치를 명시적으로 남긴다. App coordinator ledger의 최종 active tab은 `tab-1788...`인데 Windows UIA는 삭제된 `tab-1`을 유일하고 active인 tab으로 보고하며 `uia.synchronized=false`다. 사용자는 UIA snapshot이 DOM보다 늦게 갱신될 수 있다고 기록했지만, bounded eventual convergence를 기다리거나 검증하지 않는다.

App `commitClose`는 activeTabId를 바꾸지만 새 active tab DOM에 focus를 복원하지 않는다. tab Delete/keyboard close 뒤 focus가 제거된 tab에 남으면 screen reader와 UI Automation이 stale selection을 계속 볼 수 있다. 내부 ledger는 제품 상태 증거지만 실제 접근성 소비자에게 보이는 UIA surface를 대체하지 못한다.

따라서 새 Critical은 없고 R11 안정성 finding은 Verified지만, 접근성/UIA 동기화 Major가 남아 있다. verified-delete path rebinding은 인간 미승인이고 두 물리 환경 gate도 남으므로 판정은 **HOLD / Request changes**다.

### 11차 finding 재감사 매핑

| 원 finding | 변경 대조 | 12차 상태 |
| --- | --- | --- |
| R11-DBG-F001 concurrent E2E flake | per-input ledger, exact focus, 사용자·독립 3×3 PASS | **Verified** |
| R11-DBG-F002 Rust grant global race | isolation guard/tombstone/poison recovery, 사용자·독립 800/800 | **Verified** |
| R11-DBG-F003 runtime residue | `tests/.runtime` recursive files 0, bytes 0 | **Verified** |
| R10-IMP-F001 formal HOLD metadata | formal 목록 최신 3항목, accepted-risk 날짜, worktree hash 일치 | **Verified** |
| R7-SEC-F003 verified-delete 원자성 | 인간 승인 없음 | **Hold** |

## 1. Audit Scope

### 프로젝트·변경 범위

- 경로: `C:/LocalDev/rust/MDI_Cleaner`
- 유형: Windows Tauri 2 + Rust + Svelte 5 파일 관리자
- 재감사 초점: R11 input ledger, UIA/DOM convergence, grant isolation, repeat stability, runtime cleanup, security HOLD

### 확인한 문서·artifact

- `spec.md`, `designs.md`, `IMPLEMENTATION_SUMMARY.md`, `README.md`
- `docs/audit/audit_report_11.md`
- `docs/multi_audit/1/re_audit_report_1.md`
- `docs/multi_audit/1/re_audit_execution_log_1.md`
- `docs/security/accepted_risks.md`
- 사용자 E2E batch `artifacts/tauri-e2e-r11/batch-20260831-172041-965`
- 독립 E2E batch `artifacts/tauri-e2e-r11-independent/batch-20260831-173509-932`
- 사용자 Rust stability `artifacts/rust-grant-r11/latest.json`
- 독립 Rust stability `artifacts/rust-grant-r11-independent/latest.json`

### 확인한 구현·테스트·CI

- App/TabGroup/tab-close coordinator/transaction/job store
- `scripts/test-r8-lifecycle-e2e.ps1`
- `scripts/test-r9-lifecycle-e2e.ps1`
- `scripts/test-r11-concurrent-e2e.ps1`
- `scripts/test-r11-grant-stability.ps1`
- Rust session grant snapshot/scope와 `GrantTestIsolation`
- Node lifecycle/contract tests와 GitHub Actions gate

### 독립 재실행 결과

| 검증 | 결과 |
| --- | --- |
| worktree evidence | PASS, `C592B389...9050BF`, 189 entries — 로그와 일치 |
| R11 E2E batch | PASS, 3 sessions × 3 passes = 9/9, 동일 app SHA |
| R11 Rust grant stability | PASS, first attempt, 100 iterations, 800/800, failures 0 |
| Node | PASS, 52/52 |
| Vite build | PASS, 163 modules, JS gzip 73.86 kB, CSS gzip 7.39 kB |
| performance | PASS, keyboard 9.6153 ms, bundle budget 통과 |
| Rust debug | PASS, 50/50, ignored 0 |
| Rust release | PASS, 50/50, ignored 0 |
| cargo check/fmt/debug+release Clippy | PASS |
| npm audit/install scripts | vulnerability 0 / 미검토 0 |
| cargo audit | vulnerability 0, warning 20 기존 triage |
| strict UTF-8 | PASS, 현재 감사 전 inventory 131개 중 오류 0 |
| PowerShell AST | PASS, 8개 중 오류 0 |
| `git diff --check` | 내용 오류 0, 기존 LF→CRLF 경고만 존재 |
| runtime/install/process | runtime files 0, install entry 0, app process 0 |

### artifact 무결성

- current debug app SHA `6906489C...919843`은 사용자·독립 E2E batch와 일치한다.
- 사용자 batch 9개 pass는 input ledger 27/27 accepted/reserved/committed, error 0, Delete focus 9/9를 기록한다.
- 독립 batch도 9/9를 통과하고 실행 중 binary hash가 바뀌지 않았다.
- 사용자·독립 Rust stability는 동일 test executable SHA `6A8B27A2...A6185`에서 800/800을 통과했다.
- 사용자 worktree evidence를 현재 재계산해 동일 값과 entry count를 확인했다.

## 2. Excluded Scope

- package install/uninstall 독립 재실행
- 실제 외장 드라이브 unplug/replug identity race
- 실제 동시 conflict와 physical cross-volume source-delete failure injection
- verified-delete final path swap handle/PIDL 재현
- Windows 휴지통 안으로 이동한 과거 대형 fixture 내용 검증 또는 영구 삭제

## 3. Pass 1: Implementation Compliance Findings

### [R10-IMP-F001 Re-audit #2] formal HOLD·evidence·cleanup metadata

- Pass: Implementation
- Pattern: Documentation Alignment
- Area: re-audit report/log/accepted risk
- Severity: Minor (원 finding)
- Status: Verified
- Summary: formal HOLD 목록, accepted-risk 갱신일, worktree evidence와 runtime cleanup이 실제 상태에 맞게 정리됐다.
- Evidence: report 5절 최신 세 항목, execution log 15절, accepted-risk 2026-08-31, 독립 file count/hash.
- Expected: 정본과 formal status 일치.
- Actual: 충족.
- Impact: 원 문서 drift 해소.
- Suggested Fix: 없음.
- Re-audit Method: formal/latest status와 hash 비교.
- Owner: Auditor
- Notes: 원 finding 해소.

### [R12-IMP-F001] App tab state와 Windows UIA tab state가 최종적으로 수렴하지 않은 채 PASS된다

- Pass: Implementation
- Pattern: Accessibility Consumer Drift
- Area: tabs, focus restoration, Windows UIA
- Severity: Major
- Status: Needs Fix
- Summary: 내부 coordinator ledger는 올바르지만 실제 접근성 tree가 제거된 tab을 active/유일 tab으로 계속 보고하는 artifact가 PASS로 승인된다.
- Evidence:
  - 사용자 pass artifact의 App state: `count=1; active=tab-1788164445094; valid=true`.
  - 같은 artifact의 UIA: `tabCount=1`, `activeTabId=tab-1`, `tabIds=[mdi-tab-tab-1]`, `synchronized=false`.
  - 삭제 입력 ledger에는 `tab-1`이 committed=true로 기록돼 UIA가 제거된 tab을 보고함이 명확하다.
  - App coordinator `commitClose`는 state를 갱신하지만 새 active tab element에 focus를 이동하지 않는다.
- Expected: tab close 후 bounded 시간 안에 DOM/App active state, focus, `aria-selected`, UIA tab IDs/selected item이 같은 남은 tab으로 수렴해야 한다.
- Actual: E2E는 UIA 불일치를 단순 관측값으로 남기고 PASS한다.
- Impact: screen reader와 Windows UI Automation 사용자는 제거된 tab에 focus/selection이 남거나 잘못된 tab 구조를 인식할 수 있다. keyboard/mouse 동등성·접근성 완료 주장을 충족하지 못한다.
- Suggested Fix: close commit 후 입력 source에 맞춰 인접 active tab 또는 pane으로 focus를 복원한다. UIA를 bounded poll해 tab ID 집합과 selected tab이 App ledger와 수렴하는지 확인하고 timeout 시 실패시킨다. WebView2 지연이 확인되면 수렴 시간 budget을 문서화한다.
- Re-audit Method: tab Delete, Ctrl+W, mouse×, UIA Invoke 각각에서 App/DOM focus/aria-selected/UIA tab set/SelectionItem이 5~10초 이내 동일해지는지 검증한다.
- Owner: Coder / Accessibility Owner
- Notes: 내부 ledger를 source of truth로 쓰는 것은 가능하지만 user-facing accessibility tree를 면제하지 않는다.

### [R12-IMP-F002] 테스트용 lifecycle ledger가 production live accessibility status로 노출된다

- Pass: Implementation
- Pattern: Test Instrumentation Leaks Into User Accessibility Surface
- Area: App diagnostic element, i18n/accessibility
- Severity: Minor
- Status: Needs Fix
- Summary: automation용 `mdi-tab-lifecycle-state`가 `role=status`와 기술적인 영어/internal tab IDs를 가진 sr-only 요소로 release UI에 렌더링된다.
- Evidence: `App.svelte:515-519`의 `role="status"`, `aria-label="count=...active=...reservedIds=...committedIds=..."`.
- Expected: 테스트 telemetry는 screen reader live region이 아니어야 하며 사용자 접근성 문자열은 번역·제품 의미를 가져야 한다.
- Actual: tab state 변경마다 내부 ledger가 보조기기에 노출될 수 있다.
- Impact: screen reader 사용자에게 내부 ID와 기술 상태가 불필요하게 발표되거나 탐색된다.
- Suggested Fix: ledger를 debug/E2E 전용 surface로 제한하거나 live status 역할을 제거한다. production 접근성 tree에는 번역된 실제 tab semantics만 남긴다.
- Re-audit Method: release UIA tree에서 internal ledger 미노출 또는 non-live 여부와 5개 locale 접근성 이름 확인.
- Owner: Coder / Accessibility Owner
- Notes: R12-IMP-F001의 수렴 검증을 위해 test-only instrumentation은 유지할 수 있다.

## 4. Pass 2: Debug / Engineering Quality Findings

### [R11-DBG-F001 Re-audit #1] concurrent close E2E input determinism

- Pass: Debug
- Pattern: Input-Level Run Evidence
- Area: mouse×/tab Delete/UIA Invoke
- Severity: Major (원 finding)
- Status: Verified
- Summary: 입력별 focus·request·acceptance·reservation·commit이 artifact에 기록되고 사용자·독립 3×3 batch가 모두 통과했다.
- Evidence: 사용자/독립 batch summaries, pass result input ledger 27/27, Delete focus 9/9.
- Expected: 어떤 입력이 누락됐는지 식별 가능하고 반복 session이 동일 결과.
- Actual: 충족.
- Impact: 원 flake 진단 불능 해소.
- Suggested Fix: UIA final convergence는 R12-IMP-F001에서 처리한다.
- Re-audit Method: 3 sessions×3 passes.
- Owner: Auditor
- Notes: 원 finding 해소.

### [R11-DBG-F002 Re-audit #1] Rust session-grant test isolation과 error contract

- Pass: Debug
- Pattern: Isolated Global State / Tombstone Contract
- Area: Rust security tests, session grant
- Severity: Major (원 finding)
- Status: Verified
- Summary: 모든 high-risk grant test가 isolation guard를 사용하고 invalid grant는 유효 snapshot에서 숨기되 diagnostic tombstone으로 유지한다.
- Evidence:
  - `GrantTestIsolation`의 state take/restore와 poison recovery.
  - unrelated scope 후에도 `SESSION_GRANT_IDENTITY_CHANGED`를 유지하는 regression test.
  - 사용자·독립 100 iterations/800 executions, first attempt PASS.
- Expected: 병렬·순서에 무관한 error contract와 cleanup.
- Actual: 충족.
- Impact: 원 debug flake/연쇄 poison 해소.
- Suggested Fix: 없음.
- Re-audit Method: parallel repeated high-risk suite.
- Owner: Auditor
- Notes: 원 finding 해소.

### [R11-DBG-F003 Re-audit #1] runtime profile cleanup

- Pass: Debug
- Pattern: Fixture Cleanup
- Area: `tests/.runtime`, WebView user data
- Severity: Minor (원 finding)
- Status: Verified
- Summary: r10 diagnostic WebView profile이 정리되고 current recursive file/byte count가 0이다.
- Evidence: execution log 15절과 독립 filesystem count.
- Expected: report와 실제 runtime contents 일치.
- Actual: 충족.
- Impact: 원 cleanup drift 해소.
- Suggested Fix: unique user-data dir와 finally cleanup을 유지한다.
- Re-audit Method: recursive file/byte/process count.
- Owner: Auditor
- Notes: 원 finding 해소.

## 5. Pass 3: Security Findings

### [R7-SEC-F003 Re-audit #5] verified-delete final path rebinding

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
- Notes: 사용자가 명시한 release HOLD와 일치한다.

## 6. Cross-Pass Conflicts

### [R12-XPF-F001] 내부 coordinator PASS와 외부 접근성 surface가 다른 active tab을 보고한다

- Pass: Cross-Pass
- Pattern: Internal State / Accessibility Projection Divergence
- Area: tab lifecycle, UIA, release evidence
- Severity: Major
- Status: Needs Fix
- Summary: engineering ledger는 최소 1탭과 valid active ID를 증명하지만 implementation/accessibility consumer는 제거된 tab을 보고한다.
- Evidence: R12-IMP-F001과 R11 pass artifact.
- Expected: 내부 state와 모든 user-facing projections가 eventual consistency를 충족.
- Actual: UIA `synchronized=false`를 허용한 채 gate PASS.
- Impact: 자동화 안정성은 좋아졌지만 접근성 완성도는 닫히지 않았다.
- Suggested Fix: focus restoration과 bounded UIA convergence를 release gate에 추가한다.
- Re-audit Method: App/DOM/UIA triple-state convergence trace.
- Owner: Coder / Accessibility Owner
- Notes: Gate Impact — Request changes.

## 7. Required Fixes Before PASS

1. R12-IMP-F001: close 후 focus와 Windows UIA tab set/selected item의 bounded convergence를 구현·검증한다.
2. R12-IMP-F002: internal lifecycle ledger를 production live accessibility status에서 분리한다.
3. R7-SEC-F003: verified-delete 인간 승인 또는 object pinning을 완료한다.
4. 실제 외장 드라이브 identity race를 통과한다.
5. 실제 동시 conflict와 physical cross-volume source-delete failure injection을 통과한다.

## 8. Accepted Risks

- AR-001 session grant 위험은 기존 승인 조건으로 유지한다.
- verified-delete path rebinding은 Not Approved이며 Accepted Risk가 아니다.
- UIA stale selection도 이번 감사에서 승인하지 않았다.

## 9. Needs Spec Clarification

- verified-delete 위험은 인간 보안 책임자 결정이 필요하다.
- WebView2 UIA가 DOM보다 늦게 갱신되는 경우 허용할 최대 수렴 시간과 timeout 시 release gate 결과를 정해야 한다. 무기한 `synchronized=false` 허용은 적절하지 않다.

## 10. Re-audit Checklist

- [ ] tab close 후 DOM focus가 유효한 남은 tab 또는 의도된 pane으로 이동한다.
- [ ] UIA tab IDs가 App tabs와 bounded 시간 안에 일치한다.
- [ ] UIA SelectionItem selected tab과 App activeTabId가 일치한다.
- [ ] keyboard Delete/Ctrl+W/mouse×/UIA Invoke 모두 eventual convergence를 통과한다.
- [ ] internal ledger가 release screen-reader live region으로 노출되지 않는다.
- [ ] R11 3×3와 Rust 100회 안정성 gate가 유지된다.
- [ ] verified-delete 인간 결정 또는 object pinning이 완료된다.
- [ ] 외장 드라이브·동시 conflict·physical cross-volume evidence가 있다.
- [ ] 전체 unit/E2E/build/fmt/clippy/audit/UTF-8/AST/diff gate가 통과한다.

## 11. Final Decision

**HOLD / Request changes**

R11 input ledger, 3×3 E2E, grant isolation 800/800과 runtime cleanup은 독립 재현으로 해소됐다. 그러나 실제 Windows 접근성 tree가 제거된 tab을 보고하는 상태를 PASS로 허용하고 있어 mouse/keyboard/accessibility 동등성은 아직 닫히지 않았다. verified-delete 인간 미승인과 두 물리 환경 gate도 남아 있으므로 PASS 또는 PASS WITH KNOWN RISKS를 부여하지 않는다.

## 12. Coder Handoff

`C:/LocalDev/rust/MDI_Cleaner/docs/audit/audit_report_12.md`를 기준으로 R12-IMP-F001과 R12-IMP-F002를 우선 수정한다. tab close commit 후 source별 focus restoration을 구현하고 App/DOM/UIA tab IDs와 selected item이 bounded 시간 안에 수렴하도록 E2E gate를 추가한다. internal ledger는 production live accessibility surface에서 분리한 뒤 verified-delete 인간 결정 및 물리 환경 gate와 함께 재감사를 요청한다.
