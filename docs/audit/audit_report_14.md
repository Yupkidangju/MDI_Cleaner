# D3D 통합 재감사 리포트 — 14차

- 감사일: 2026-08-31
- 프로젝트: MDI_Cleaner `2.1.0-alpha.7`
- 기준 리포트: `docs/audit/audit_report_13.md`
- 감사 기준: `spec.md`, `AI_AUDIT_DOC_STANDARD.md`, 13차 요청·실행 로그 17절·security/physical/R13 artifacts
- 감사 유형: 최종 release 재감사, 3-pass 통합
- 최종 판정: **HOLD / Request changes**

## 0. 감사 요약

13차에서 기존 세 HOLD를 처리할 실질적 증거가 확보됐다.

- verified-delete final path rebinding은 인간 보안 책임자 방은호가 범위·사유·만료·재검토 조건을 포함해 명시적으로 승인했다.
- 승인은 기술적 object pinning 완료 주장이 아니라 **Accepted Risk**이며 2026-08-31까지만 유효하다.
- 실제 SanDisk Ultra USB/FAT32에서 external same-path identity replacement, C:→D: cross-volume source-delete failure, 동시 commit conflict를 실행했다.
- physical RED run에서 FAT32 동시 commit 두 개가 모두 성공하는 overwrite race를 발견했고 `MoveFileExW` no-replace commit으로 수정한 뒤 단일 winner·staging 0으로 GREEN을 확보했다.
- USB/local fixtures는 제거됐고 free-space delta 0이다.
- R13 UIA 3×3와 Rust grant 800/800 사용자 artifacts는 현재 debug source 결과를 지지한다.

그러나 최종 release PASS는 부여할 수 없다.

1. 현재 `output/MDI_Cleaner_Portable.exe`와 NSIS는 15:01 생성본이고, physical overwrite-race 수정이 포함된 `main.rs`는 21:59 수정본이다. 수정 후 package rebuild/install/start/uninstall artifact가 없다.
2. 현재 R13 binary에서 독립 UIA batch의 첫 run은 tab-add 3회 직후 UIA count를 기다리지 않아 `expected 4 tabs, got 1`로 실패했다. 재시도 batch는 9/9를 통과했으므로 제품 regression보다는 E2E setup timing flake지만 release gate는 retry-dependent다.
3. 승인 대장 상단 metadata는 여전히 “verified-delete 미승인”이라고 쓰지만 하단 specific 결정은 Approved다.

따라서 기존 security/physical HOLD는 현재 날짜 기준으로 해소 또는 Accepted Risk 처리됐으나, 새 release artifact/evidence Major와 E2E determinism Major가 남아 전체 판정은 **HOLD / Request changes**다.

### 13차 잔여 HOLD 재감사 매핑

| 조건 | 대조 결과 | 14차 상태 |
| --- | --- | --- |
| verified-delete final path rebinding | human owner·scope·reason·expiry·review 조건 명시 | **Accepted Risk — 2026-08-31까지만 유효** |
| external drive identity race | 실제 USB/FAT32 same-path object replacement, identity changed | **Verified** |
| simultaneous conflict | 실제 USB target barrier, winner 1, loser conflict, hash valid, staging 0 | **Verified** |
| physical cross-volume failure | C:→D: copy/digest 후 source delete error 32, 양쪽 보존 | **Verified** |
| R12 UIA regression | 사용자 R13 9/9, 독립 retry 9/9 | **Partially Verified — first independent batch failed setup** |
| Rust grant regression | 사용자·독립 800/800 | **Verified** |

## 1. Audit Scope

### 프로젝트·변경 범위

- 경로: `C:/LocalDev/rust/MDI_Cleaner`
- 유형: Windows Tauri 2 + Rust + Svelte 5 파일 관리자
- 재감사 초점: time-bounded security approval, physical USB gates, FAT32 atomic commit fix, release artifact freshness, R13 regression determinism

### 확인한 문서·artifact

- `docs/security/accepted_risks.md`
- `docs/multi_audit/1/re_audit_report_1.md`
- `docs/multi_audit/1/re_audit_execution_log_1.md`
- `artifacts/physical-gates-r13/latest.json` 및 final run output
- 사용자 R13 UIA batch `artifacts/tauri-e2e-r13/batch-20260831-214622-433`
- 독립 실패 batch `artifacts/tauri-e2e-r13-independent/batch-20260831-221915-584`
- 독립 성공 batch `artifacts/tauri-e2e-r13-independent-retry/batch-20260831-221959-003`
- 사용자·독립 Rust grant R13 artifacts

### 확인한 구현·테스트·CI

- verified-delete identity/hash/recycle 경로
- `rename_no_replace`, atomic copy commit, cross-volume finalize
- `physical-tests` feature와 R13 physical tests
- physical gate PowerShell hardware/cleanup guard
- R12/R13 UIA multi-session scripts
- 전체 Node/Rust/CI/package 설정

### 독립 재실행 결과

| 검증 | 결과 |
| --- | --- |
| worktree evidence | PASS, `CED01D4C...EDCE61`, 192 entries — 로그와 일치 |
| physical artifact hash | PASS, result `F0898914...BC01E37`, output `8DF81641...FB4E5808` — 로그와 일치 |
| R13 UIA batch 최초 | **FAIL**, pass-1 setup `expected 4 tabs, got 1` |
| R13 UIA batch 재시도 | PASS, 3 sessions × 3 passes = 9/9, current SHA |
| R13 Rust grant stability | PASS, first attempt, 100 iterations, 800/800 |
| Node | PASS, 53/53 |
| Vite build | PASS, 163 modules, JS gzip 74.10 kB, CSS gzip 7.39 kB |
| performance | PASS, keyboard 8.4626 ms, bundle budget 통과 |
| Rust debug | PASS, 50/50, ignored 0 |
| Rust release | PASS, 50/50, ignored 0 |
| cargo check/fmt/debug+release+physical Clippy | PASS |
| npm audit/install scripts | vulnerability 0 / 미검토 0 |
| cargo audit | vulnerability 0, warning 20 기존 triage |
| strict UTF-8 | PASS, 현재 감사 전 inventory 137개 중 오류 0 |
| PowerShell AST | PASS, 9개 중 오류 0 |
| `git diff --check` | 내용 오류 0, 기존 LF→CRLF 경고만 존재 |
| runtime/install/process | runtime files 0, install entry 0, app process 0 |

### artifact freshness

| 항목 | 시각/해시 | 판정 |
| --- | --- | --- |
| current source `main.rs` | 2026-08-31 21:59 | physical no-replace fix 포함 |
| current debug app | `2A4A9E89...A290CCF`, 21:46 artifact 계열 | R13 regression evidence 존재 |
| Portable output | `D7B6E3F7...B430D9`, 15:01 | **source fix 이전, release evidence 불충분** |
| NSIS output | `A737BF71...A413510`, 15:01 | **source fix 이전, release evidence 불충분** |

## 2. Excluded Scope

- 현재 연결이 해제된 USB에서 physical gate 독립 재실행
- 수정 후 package build/install/start/uninstall 재실행
- verified-delete object pinning 구현

physical gate는 실제 USB hardware metadata, test output, result hashes와 source harness를 대조했다. 이번 감사에서는 외부 USB 또는 설치 상태를 다시 변경하지 않았다.

## 3. Pass 1: Implementation Compliance Findings

### [R14-IMP-F001] accepted-risk 문서 상단 상태가 specific 승인 기록과 충돌한다

- Pass: Implementation
- Pattern: Security Metadata Drift
- Area: accepted risk register
- Severity: Minor
- Status: Needs Documentation Recovery
- Summary: 문서 하단은 verified-delete를 Approved로 기록하지만 상단 `문서 상태`는 계속 “verified-delete 미승인”이다.
- Evidence: `accepted_risks.md:3` 대 `승인된 위험 — verified delete` 및 2026-08-31 결정 기록.
- Expected: 문서 summary와 specific 최신 결정이 같은 승인 상태·만료를 표시해야 한다.
- Actual: specific 결정은 충분히 명확하지만 summary가 stale하다.
- Impact: release 자동화·검토자가 위험을 미승인으로 오인할 수 있다.
- Suggested Fix: 상단 상태를 `verified-delete Accepted Risk, 2026-08-31 만료`로 갱신한다.
- Re-audit Method: risk register header/detail/expiry comparison.
- Owner: Security Owner / Coder
- Notes: specific 승인 기록이 더 구체적이므로 이번 감사에서는 Accepted Risk 자체를 무효화하지 않는다.

## 4. Pass 2: Debug / Engineering Quality Findings

### [R14-DBG-F001] R13 concurrent E2E setup이 UIA tab-add 반영을 기다리지 않는다

- Pass: Debug
- Pattern: Check-Immediately UIA Race
- Area: release UIA regression gate
- Severity: Major
- Status: Needs Fix
- Summary: tab-add를 세 번 클릭한 직후 UIA tab count를 한 번 읽어 4가 아니면 실패한다. 현재 binary의 첫 독립 batch에서 count 1로 실패했고 재시도는 9/9였다.
- Evidence:
  - `test-r8-lifecycle-e2e.ps1:412-414`는 클릭 후 bounded wait 없이 `Get-TabAutomationIds`를 즉시 검사한다.
  - fresh failure artifact는 current app SHA, stage concurrent-close-barrier, `expected 4 tabs, got 1`을 기록한다.
  - 다음 fresh batch는 동일 SHA에서 9/9 PASS.
- Expected: 각 add 요청 또는 최종 4-tab App/UIA convergence를 bounded wait하고, timeout 시 source별 state를 기록해야 한다.
- Actual: transient provider lag가 release gate failure가 된다.
- Impact: CI가 retry 전제의 flaky gate가 되고 실제 tab-add regression과 UIA 지연을 구분하지 못한다.
- Suggested Fix: 각 tab-add 후 새 automation ID 또는 App ledger count 증가를 기다리거나, 세 요청 후 App count=4와 UIA count=4의 bounded convergence를 기다린다. add request/commit ledger도 artifact에 기록한다.
- Re-audit Method: current binary에서 3 independent batches × 3 sessions × 3 passes를 retry 없이 통과한다.
- Owner: Coder / CI Owner
- Notes: close/focus convergence 자체는 성공 batch에서 유지됐다.

### [R14-DBG-F002] physical fix가 최종 Portable/NSIS 산출물에 반영되지 않았다

- Pass: Debug
- Pattern: Source-to-Artifact Drift
- Area: release packaging
- Severity: Major
- Status: Hold
- Summary: FAT32 concurrent overwrite fix 이후 release output을 다시 빌드·설치 검증하지 않았다.
- Evidence:
  - `main.rs` physical fix 시각은 21:59, output Portable/NSIS는 15:01 생성본이다.
  - 실행 로그 17절은 새 package 크기/hash나 install/start/uninstall 결과를 기록하지 않는다.
  - current output hashes는 15시 package smoke의 기존 값과 동일하다.
- Expected: 최종 source/worktree에서 `build.ps1 -Type all`을 실행하고 새 Portable/NSIS hashes, installed exe hash, install/start/uninstall cleanup을 같은 run으로 보존해야 한다.
- Actual: debug/physical evidence는 최신이나 배포 binary는 수정 전이다.
- Impact: release 사용자는 physical gate에서 발견·수정한 overwrite race가 남은 binary를 받을 수 있다.
- Suggested Fix: current source로 package를 재빌드하고 강화된 package smoke 정상/주입 실패를 재실행한다. 새 artifact가 no-replace code를 포함하는지 source/binary/run hash로 연결한다.
- Re-audit Method: source timestamp/worktree hash → package build → install/start/uninstall → artifact hash의 단일 실행 체인을 검증한다.
- Owner: Release Owner / Coder
- Notes: 최종 release PASS 차단 finding이다.

## 5. Pass 3: Security Findings

### [R7-SEC-F003 Re-audit #7] verified-delete final path rebinding

- Pass: Security
- Pattern: Residual TOCTOU / Time-Bounded Accepted Risk
- Area: destructive verified delete
- Severity: Major
- Status: Accepted Risk
- Summary: 기술적 object pinning은 없지만 인간 보안 책임자가 명시적으로 위험을 승인했다.
- Evidence: owner 방은호, 적용 범위, 사유, 2026-08-31 만료, 재검토 조건, 공식 API 한계 기록.
- Expected: 승인된 위험에 owner·reason·scope·expiry·review condition.
- Actual: 충족.
- Impact: 잔여 path rebinding 가능성은 존재하나 현재 날짜 내 승인 범위에서 release gate 해제가 가능하다.
- Suggested Fix: 2026-09-01 이후 release 전 반드시 재승인하거나 object pinning을 구현한다.
- Re-audit Method: release 시각과 승인 만료, 코드/scope 변경 여부 대조.
- Owner: Human Security Owner
- Notes: 이 승인은 2026-08-31이 지나면 자동으로 유효하지 않다.

### [R13-SEC-F001] 실제 USB identity/conflict/cross-volume gates

- Pass: Security
- Pattern: Physical Boundary Verification
- Area: session identity, atomic commit, partial move safety
- Severity: Major (기존 HOLD 조건)
- Status: Verified
- Summary: non-system USB removable FAT32 volume에서 세 물리 gate가 모두 통과했다.
- Evidence:
  - hardware metadata: SanDisk Ultra, USB, Removable, FAT32, serial hash.
  - external identity: same-path replacement file ID change와 `SESSION_GRANT_IDENTITY_CHANGED`.
  - cross-volume: distinct volume IDs, source delete error 32, source/target digest 일치·양쪽 보존.
  - simultaneous conflict: barrier, winner 1, loser conflict, target hash valid, staging 0.
  - cleanup true, USB free-space delta 0.
- Expected: 실제 장치/파일시스템에서 fail-closed postcondition.
- Actual: 충족.
- Impact: 기존 두 물리 HOLD 조건 해소.
- Suggested Fix: physical-tests feature를 opt-in CI/manual release gate로 유지한다.
- Re-audit Method: hardware metadata와 run-scoped artifact/hash 검증.
- Owner: Auditor
- Notes: RED run에서 발견된 FAT32 overwrite race의 release artifact 반영은 R14-DBG-F002에서 별도 차단한다.

## 6. Cross-Pass Conflicts

### [R14-XPF-F001] physical security fix는 Verified지만 shipping artifact는 이전 binary다

- Pass: Cross-Pass
- Pattern: Verified Source / Stale Release Artifact
- Area: physical safety, packaging
- Severity: Major
- Status: Hold
- Summary: security pass는 source/debug에서 no-replace commit을 검증하지만 release package는 수정 전 산출물이다.
- Evidence: R13-SEC-F001, R14-DBG-F002.
- Expected: 검증한 코드와 배포할 artifact가 동일 실행 단위여야 한다.
- Actual: 서로 다른 시점의 binary다.
- Impact: physical PASS를 실제 release 안전성으로 전이할 수 없다.
- Suggested Fix: current source package rebuild와 smoke evidence.
- Re-audit Method: worktree/package/installed exe hashes chain.
- Owner: Release Owner / Auditor
- Notes: Gate Impact — HOLD.

## 7. Required Fixes Before PASS

1. R14-DBG-F001: tab-add setup에 bounded App/UIA convergence를 추가하고 retry 없는 multi-batch 안정성을 증명한다.
2. R14-DBG-F002: physical fix가 포함된 current source로 Portable/NSIS를 재빌드하고 package smoke를 재실행한다.
3. R14-IMP-F001: accepted-risk header를 approved/expiry 상태로 동기화한다.
4. release가 2026-09-01 이후라면 verified-delete 위험을 재승인하거나 object pinning을 구현한다.

## 8. Accepted Risks

- AR-001 session grant 위험은 기존 조건으로 유지한다.
- verified-delete path rebinding은 2026-08-31까지만 Accepted Risk다.
- E2E flake와 stale package는 승인하지 않았다.

## 9. Needs Spec Clarification

- 날짜만 있는 위험 만료를 당일 자정까지로 해석했다. release pipeline은 실제 release 시각이 2026-08-31 범위인지 확인해야 한다.
- 그 외 physical gate와 no-replace commit 계약은 판정에 필요한 수준으로 명확하다.

## 10. Re-audit Checklist

- [ ] tab-add App/UIA count가 bounded wait 후 4로 수렴한다.
- [ ] R13 UIA batch가 3 independent batches 연속 retry 없이 통과한다.
- [ ] current worktree에서 Portable/NSIS를 새로 빌드한다.
- [ ] 새 package/installed exe hash와 install/start/uninstall cleanup artifact가 있다.
- [ ] 새 release artifact가 physical no-replace fix 이후 생성됐다.
- [ ] accepted-risk header/detail/expiry가 일치한다.
- [ ] release 시점이 승인 유효기간 안이거나 재승인됐다.
- [ ] physical gate와 R13 UIA/Rust regression이 유지된다.
- [ ] 전체 unit/build/fmt/clippy/audit/UTF-8/AST/diff gate가 통과한다.

## 11. Final Decision

**HOLD / Request changes**

verified-delete는 현재 날짜에 한해 Accepted Risk로 전환됐고 실제 USB physical gate도 통과했다. 그러나 R13 UIA release gate는 첫 독립 실행 실패 후 retry에서 통과했으며, 더 중요하게 physical RED에서 고친 no-replace commit이 최종 Portable/NSIS에 반영되지 않았다. 따라서 현재 artifact에 release PASS 또는 PASS WITH KNOWN RISKS를 부여할 수 없다.

## 12. Coder Handoff

`C:/LocalDev/rust/MDI_Cleaner/docs/audit/audit_report_14.md`를 기준으로 R14-DBG-F001과 R14-DBG-F002를 우선 수정한다. tab-add setup을 bounded App/UIA convergence로 만들고 current binary에서 독립 multi-batch를 retry 없이 통과시킨다. 이후 physical fix가 포함된 current source로 Portable/NSIS를 재빌드하고 강화된 package smoke 정상/실패 cleanup과 새 hashes를 보존한다. 승인 header와 release 시각을 확인한 뒤 재감사를 요청한다.
