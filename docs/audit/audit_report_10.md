# D3D 통합 재감사 리포트 — 10차

- 감사일: 2026-08-31
- 프로젝트: MDI_Cleaner `2.1.0-alpha.7`
- 기준 리포트: `docs/audit/audit_report_9.md`
- 감사 기준: `spec.md`, `AI_AUDIT_DOC_STANDARD.md`, 9차 수정 요청·정본 실행 로그·session artifact
- 감사 유형: 수정 반영 재감사, 3-pass 통합
- 최종 판정: **HOLD / Request changes**

## 0. 감사 요약

9차의 핵심 finding은 해소됐다.

- tab close는 cancel IPC ack와 backend `cancelled` terminal을 모두 확인한 뒤에만 owner를 detach하고 탭을 제거한다.
- cancel reject/timeout/terminal 불일치에서는 탭과 job snapshot을 유지하고 오류를 사용자에게 표시한다.
- lifecycle E2E는 고유 session/run artifact를 시작 즉시 생성하고 success/failure stage·error·app SHA를 보존한다.
- 동일 debug binary SHA `13736B9C...ABC8`에서 사용자 보존 session과 이번 독립 session 모두 정상 3회 연속 PASS 및 cancel-reject negative injection non-zero를 확인했다.
- terminal TTL은 read/subscribe/stats 시점에도 prune한다.
- package smoke는 정상과 설치 후 중간 실패 양쪽에서 outer `finally` cleanup을 수행하며 보존 artifact가 registry/directory 제거를 증명한다.

다만 async close 도입으로 새 race가 생겼다. `closeTab(id)`은 동일 탭 중복만 `closingTabs.has(id)`로 막고, 서로 다른 두 탭의 close transaction은 병렬로 허용한다. 두 탭만 남은 상태에서 두 close가 모두 `tabs.length > 1`을 확인한 뒤 await를 통과하면 양쪽 모두 제거돼 0개 탭이 되며 `tabs[0].id` 접근이 실패할 수 있다. 파일 작업 cancel이 15초까지 기다릴 수 있어 실제 mouse ×/tab Delete 조합으로 경쟁 창이 충분히 길다.

따라서 새 open Critical은 없지만 이 Major가 남아 있고, verified-delete path rebinding은 인간이 승인하지 않았으며 외장 드라이브·물리 cross-volume 증거도 미완료다. 최종 판정은 **HOLD / Request changes**다.

### 9차 finding 재감사 매핑

| 원 finding | 변경 대조 | 10차 상태 |
| --- | --- | --- |
| R9-DBG-F001 fail-closed tab close | cancel ack→cancelled terminal→detach 순서, reject/timeout 시 tab 유지 | **Verified** |
| R8-DBG-F003 stale/flaky lifecycle E2E | current binary에서 독립 3회 PASS+negative non-zero, run별 artifact | **Verified** |
| R8-DBG-F002 lazy terminal TTL | snapshot/read/subscribe/stats가 prune 수행, read-only clock test | **Verified** |
| R9-DBG-F002 package failure cleanup | outer finally, 정상/주입 실패 artifact 모두 cleanup true | **Verified** |
| R9-IMP-F001 lifecycle API drift | named transition API와 spec 상태 전이 일치 | **Verified** |
| R9-SEC-F001 fail-open cancellation | reject 시 tab/job 유지 및 background completion 관측 | **Verified** |
| R7-SEC-F003 verified-delete 원자성 | 인간 승인 없음 | **Hold** |

## 1. Audit Scope

### 프로젝트·변경 범위

- 경로: `C:/LocalDev/rust/MDI_Cleaner`
- 유형: Windows Tauri 2 + Rust + Svelte 5 파일 관리자
- 재감사 초점: fail-closed close transaction, concurrent close invariant, lifecycle evidence, terminal retention, package failure cleanup, verified-delete decision

### 확인한 문서·artifact

- `AGENTS.md`, `AI_AUDIT_DOC_STANDARD.md`, `spec.md`, `designs.md`, `IMPLEMENTATION_SUMMARY.md`, `README.md`
- `docs/audit/audit_report_9.md`
- `docs/multi_audit/1/re_audit_report_1.md`
- `docs/multi_audit/1/re_audit_execution_log_1.md`
- `docs/security/accepted_risks.md`
- 사용자 session `artifacts/tauri-e2e-r9/session-20260831-145625-708`
- 독립 session `artifacts/tauri-e2e-r9/session-20260831-153649-861`
- `artifacts/package-smoke-r9-final/result.json`
- `artifacts/package-smoke-r9-final-failure/result.json`

### 확인한 구현·테스트·CI

- `src/App.svelte`, `src/components/TabGroup.svelte`, `src/components/FileOpProgress.svelte`
- `src/lib/tab-close-transaction.js`
- `src/lib/pane-job-registry.js`, `src/lib/pane-job-events.js`, `src/lib/tauri.js`
- `tests/interaction-policy.test.mjs`, `tests/project-contracts.test.mjs`
- `scripts/test-r8-lifecycle-e2e.ps1`, `scripts/test-r9-lifecycle-e2e.ps1`
- `scripts/test-package-smoke.ps1`, `scripts/get-worktree-evidence-hash.ps1`
- `.github/workflows/quality.yml`
- Rust debug-only cancel failure injection과 file/archive cancellation backend

### 독립 재실행 결과

| 검증 | 결과 |
| --- | --- |
| lifecycle wrapper | PASS, session `session-20260831-153649-861`, 동일 SHA 정상 3회 + cancel failure non-zero |
| `npm.cmd test` | PASS, 50/50 |
| `npm.cmd run build` | PASS, 162 modules, JS gzip 73.16 kB, CSS gzip 7.37 kB |
| `npm.cmd run test:performance` | PASS, keyboard 6.919 ms, JS/CSS 73,163/7,371 bytes |
| Rust debug test | PASS, 48/48, ignored 0 |
| Rust release test | PASS, 48/48, ignored 0 |
| cargo check | PASS |
| debug/release Clippy `-D warnings` | PASS / PASS |
| rustfmt | PASS |
| npm audit | vulnerability 0 |
| install-script allowlist | 미검토 0 |
| cargo audit | vulnerability 0, unmaintained 17, unsound 3 — 기존 triage와 일치 |
| strict UTF-8 | PASS, 현재 감사 전 inventory 129개 중 오류 0 |
| PowerShell AST | PASS, 6개 중 오류 0 |
| `git diff --check` | 내용 오류 0, 기존 LF→CRLF 경고만 존재 |
| cleanup | runtime fixture 0, uninstall entry 0, app process 0 |

### artifact 무결성

| 항목 | 값 | 대조 결과 |
| --- | --- | --- |
| current debug app | `13736B9CF2A057D5EB0BE79ADEDB527C6165CB7BD476C59A0DFB1FEC8221ABC8` | 사용자·독립 lifecycle session과 동일 |
| Portable | 12,583,936 bytes / `D7B6E3F7...B430D9` | package artifact·현재 output 일치 |
| NSIS | 2,904,689 bytes / `A737BF71...A413510` | package artifact·현재 output 일치 |
| installed exe | `B895C4E4...3D780` | 정상/주입 실패 package artifact 동일 |
| user worktree evidence | `DDDB147E...`, 184 entries | 실행 시점 기록 |
| 현재 감사 전 worktree evidence | `7162DDF2...`, 184 entries | 이후 재감사 보고서 수정으로 달라짐 |

worktree evidence mismatch는 source binary mismatch가 아니라 hash 입력에 포함된 재감사 문서가 실행 후 수정됐기 때문이다. source-built debug binary와 lifecycle artifact SHA는 일치한다. 다만 “최종 worktree hash”를 주장하려면 hash 대상 문서를 확정한 뒤 재계산해야 한다.

## 2. Excluded Scope

- 시스템 설치를 다시 변경하는 package smoke 독립 재실행
- 실제 외장 드라이브 unplug/replug identity race
- 실제 동시 conflict와 physical cross-volume source-delete failure injection
- verified-delete final path swap의 handle/PIDL 수준 재현
- 실제 100k 디스크 fixture 재생성

package smoke는 source와 정상/실패 artifact·현재 output hash를 대조했으며 설치 자체는 다시 수행하지 않았다.

## 3. Pass 1: Implementation Compliance Findings

### [R9-IMP-F001 Re-audit #1] lifecycle transition API 계약

- Pass: Implementation
- Pattern: Interface Contract Alignment
- Area: job lifecycle store
- Severity: Minor (원 finding)
- Status: Verified
- Summary: generic status patch 대신 named progress/cancel/failure/terminal/detach API가 구현되고 spec 상태 전이와 정렬됐다.
- Evidence: `spec.md:1058-1061`, `pane-job-registry.js`, `tab-close-transaction.js`.
- Expected: 문서와 실제 public lifecycle transition의 1:1 대응.
- Actual: 현재 주요 전이가 named API를 사용한다.
- Impact: lifecycle 우회 가능성이 감소했다.
- Suggested Fix: 없음.
- Re-audit Method: public method/call-site/spec 전이 검색.
- Owner: Auditor
- Notes: 원 finding 해소.

### [R10-IMP-F001] formal HOLD 조건과 worktree evidence 최종성이 완전히 정리되지 않았다

- Pass: Implementation
- Pattern: Residual Documentation/Evidence Drift
- Area: re-audit report, accepted risk metadata, worktree hash
- Severity: Minor
- Status: Needs Documentation Recovery
- Summary: 최신 정본 절은 정확하지만 formal HOLD 절에 중복이 있고 worktree hash 이후 포함 문서가 수정됐다.
- Evidence:
  - `re_audit_report_1.md` 5절의 조건 1과 3이 외장/physical 조건을 중복하며 verified-delete Not Approved를 formal 목록에 직접 포함하지 않는다.
  - `accepted_risks.md` 최상단 갱신일은 2026-08-18인데 2026-08-31 결정이 추가돼 있다.
  - 실행 로그의 worktree hash `DDDB...`와 현재 pre-audit hash `7162...`는 entries 184로 같지만 문서 내용 수정 때문에 다르다.
- Expected: 최신 formal HOLD 목록 3개, 최신 갱신일, 최종 포함 문서 확정 후 evidence hash.
- Actual: 마지막 정본 절을 읽으면 판단 가능하지만 요약 메타데이터가 완전히 닫히지 않았다.
- Impact: source 안전성에는 영향이 없으나 인계·감사 추적성이 낮아진다.
- Suggested Fix: formal HOLD 목록을 verified-delete/외장 identity/동시 conflict+physical cross-volume 세 항목으로 재작성하고 문서 갱신일을 고친 뒤 worktree hash를 마지막으로 계산한다.
- Re-audit Method: latest status와 formal section 비교, hash 재계산.
- Owner: Coder / Auditor
- Notes: release를 단독 차단하는 finding은 아니다.

## 4. Pass 2: Debug / Engineering Quality Findings

### [R9-DBG-F001 Re-audit #1] fail-closed tab close transaction

- Pass: Debug
- Pattern: Acknowledged Cancellation Transaction
- Area: file/archive job tab close
- Severity: Major (원 finding)
- Status: Verified
- Summary: cancel ack와 cancelled terminal 이전에는 tab detach를 수행하지 않고 reject/timeout/terminal mismatch에서 상태를 유지한다.
- Evidence:
  - `tab-close-transaction.js`의 cancel `Promise.all` → terminal wait → status 검증 → detach 순서.
  - `App.svelte:232-246`은 transaction 성공 뒤에만 tab을 제거한다.
  - unit cancel-success/reject/TTL tests와 독립 lifecycle positive/negative session.
- Expected: 취소 실패가 hidden background mutation으로 전환되지 않음.
- Actual: reject injection에서 tab remains, 실패 artifact, background completion을 명시적으로 관측한다.
- Impact: 원 fail-open 경로 해소.
- Suggested Fix: 서로 다른 tab 동시 close는 R10-DBG-F001에서 별도 처리한다.
- Re-audit Method: cancel reject/timeout/not-cancelled terminal actual E2E.
- Owner: Auditor
- Notes: 원 finding 해소.

### [R8-DBG-F003 Re-audit #2] lifecycle E2E deterministic evidence

- Pass: Debug
- Pattern: Run-Scoped E2E Evidence
- Area: WinApp lifecycle gate
- Severity: Major (원 finding)
- Status: Verified
- Summary: 조기 PASS와 stale artifact가 제거되고 current binary에서 반복 가능한 session artifact가 생성된다.
- Evidence:
  - 사용자 session `session-20260831-145625-708`: 정상 3회와 negative non-zero.
  - 독립 session `session-20260831-153649-861`: 동일 SHA 정상 3회와 negative non-zero.
  - script는 running/result/failure를 run별 디렉터리에 기록하고 exact automation ID, staging-start, tab presence, stable filesystem postcondition을 사용한다.
- Expected: current app SHA에서 반복 가능한 positive와 negative gate.
- Actual: 독립 재실행이 같은 결론을 재현했다.
- Impact: 원 stale PASS 문제 해소.
- Suggested Fix: concurrent multi-tab close 시나리오를 추가한다.
- Re-audit Method: 동일 binary 3회 PASS+failure injection.
- Owner: Auditor
- Notes: 원 finding 해소.

### [R8-DBG-F002 Re-audit #2] terminal retention TTL

- Pass: Debug
- Pattern: Bounded Retention
- Area: job store
- Severity: Minor (원 finding)
- Status: Verified
- Summary: read/subscribe/stats가 prune을 수행해 새 mutation 없이도 TTL이 적용된다.
- Evidence: registry read methods와 `terminal TTL은 새 mutation 없이 read 시점에 만료된다` Node test.
- Expected: 10분 이후 read/replay에서 terminal 제거.
- Actual: 충족.
- Impact: 원 lazy TTL drift 해소.
- Suggested Fix: 없음.
- Re-audit Method: injected clock read test.
- Owner: Auditor
- Notes: 원 finding 해소.

### [R9-DBG-F002 Re-audit #1] package failure cleanup

- Pass: Debug
- Pattern: Failure-Safe Installer Test
- Area: package smoke
- Severity: Minor (원 finding)
- Status: Verified
- Summary: 설치 이후 어떤 후속 결과에서도 outer finally가 uninstaller와 cleanup assertion을 수행한다.
- Evidence: `test-package-smoke.ps1:49-103`, 정상/주입 실패 result JSON의 registryRemoved/installDirectoryRemoved true.
- Expected: 중간 실패도 설치 상태를 남기지 않음.
- Actual: 보존 artifact에서 충족.
- Impact: 원 로컬/CI 환경 오염 경로 해소.
- Suggested Fix: 없음.
- Re-audit Method: injected failure after install.
- Owner: Auditor
- Notes: 이번 감사에서 설치 자체는 다시 실행하지 않았다.

### [R10-DBG-F001] 서로 다른 두 탭의 async close가 최소 1탭 불변조건을 경쟁시킨다

- Pass: Debug
- Pattern: Check-Then-Await Race / Global Invariant Violation
- Area: tab lifecycle, mouse/keyboard concurrency
- Severity: Major
- Status: Needs Fix
- Summary: `closingTabs`는 같은 ID의 중복만 막는다. 서로 다른 두 tab close는 각자 `tabs.length > 1`을 확인하고 동시에 transaction을 기다릴 수 있다.
- Evidence:
  - `App.svelte:232-246`은 await 전 `tabs.length <= 1`과 `closingTabs.has(id)`만 확인한다.
  - `closingTabs`는 TabGroup에 전달되지 않아 다른 tab close 버튼/키 입력이 비활성화되지 않는다.
  - 두 탭 `a/b`에서 동일 알고리즘을 병렬 실행한 재현 모델은 `tabs=[]`, 첫 close fulfilled, 두 번째 close의 `tabs[0].id` 접근 reject를 만들었다.
  - 현재 unit/E2E에는 서로 다른 두 탭의 delayed concurrent close가 없다.
- Expected: 어떤 입력 interleaving에서도 최소 한 탭이 남고 activeTabId가 유효해야 한다.
- Actual: 두 close가 await 경계 전에 승인되면 양쪽 제거가 가능하다.
- Impact: 빠른 mouse ×/tab Delete 조합이나 장기 cancel 대기 중 다른 tab close로 빈 workspace·예외·session 상태 손상이 발생할 수 있다.
- Suggested Fix: tab close를 앱 전역 queue/mutex로 직렬화하거나 `tabs.length - closingTabs.size <= 1`을 reservation 조건으로 사용하고 detach 직전에 불변조건을 재검증한다. UI에서 closing tab과 남은 close action을 명시적으로 비활성화한다.
- Re-audit Method: 두 탭 각각에 delayed cancel job을 두고 mouse×+tab Delete, 두 mouse×, programmatic concurrent close를 barrier로 동시에 실행해 정확히 한 탭만 남고 예외가 없는지 검증한다.
- Owner: Architect / Coder
- Notes: 단일 tab close와 cancel failure 경로는 Verified다.

## 5. Pass 3: Security Findings

### [R9-SEC-F001 Re-audit #1] tab-close cancellation fail-open

- Pass: Security
- Pattern: Fail-Closed Destructive Control
- Area: copy/move/archive cancellation
- Severity: Major (원 finding)
- Status: Verified
- Summary: cancel 실패에서 tab/job을 유지하고 오류를 숨기지 않는다.
- Evidence: negative injection artifact의 `cancelRejected=true`, `tabRemained=true`, expected non-zero; transaction source.
- Expected: 취소 control 실패 시 mutation 추적 유지.
- Actual: 충족.
- Impact: 원 hidden background job 위험 해소.
- Suggested Fix: 없음. concurrent close는 correctness finding으로 별도 추적한다.
- Re-audit Method: reject/timeout/not-cancelled terminal.
- Owner: Auditor
- Notes: 원 security finding 해소.

### [R7-SEC-F003 Re-audit #3] verified-delete final path rebinding

- Pass: Security
- Pattern: Residual TOCTOU / Path Rebinding
- Area: destructive verified delete
- Severity: Major
- Status: Hold
- Summary: 보장 한계와 보상 통제는 명확하지만 인간 보안 책임자의 승인이 없다.
- Evidence: `spec.md:1056`, `docs/security/accepted_risks.md`의 Not Approved 결정, 검증 후 path 기반 recycle 구조.
- Expected: object pinning 구현 또는 owner·사유·만료·재검토 조건을 가진 인간 승인.
- Actual: Not Approved/HOLD.
- Impact: final path swap에서 검증 object와 recycle object 동일성을 보장하지 못한다.
- Suggested Fix: 인간 승인 또는 handle/PIDL/object pinning과 NTFS 검증.
- Re-audit Method: 승인 provenance 또는 final-swap harness.
- Owner: Human Security Owner / Architect
- Notes: 사용자 요청과 동일한 잔여 HOLD다.

## 6. Cross-Pass Conflicts

### [R10-XPF-F001] 단일 close의 fail-closed 계약은 충족하지만 앱 전역 최소 탭 불변조건은 직렬화되지 않았다

- Pass: Cross-Pass
- Pattern: Local Transaction / Global State Race
- Area: async tab lifecycle
- Severity: Major
- Status: Needs Fix
- Summary: 각 tab close transaction은 안전하지만 여러 transaction이 공유 `tabs` 배열을 병렬 변경할 수 있다.
- Evidence: R10-DBG-F001, `spec.md:1058-1060`.
- Expected: local job transaction과 global tab invariant를 함께 보장.
- Actual: spec는 마지막 탭 close 거부를 약속하지만 동시 reservation을 정의하지 않는다.
- Impact: 문서상 불변조건을 runtime interleaving이 깨뜨린다.
- Suggested Fix: App-level close coordinator와 concurrent close contract를 spec/designs에 추가한다.
- Re-audit Method: barrier 기반 multi-tab E2E.
- Owner: Architect / Coder
- Notes: Gate Impact — Request changes.

## 7. Required Fixes Before PASS

1. R10-DBG-F001: 서로 다른 tab close transaction을 직렬화하고 최소 1탭 불변조건을 atomic reservation/revalidation한다.
2. R10-IMP-F001: formal HOLD 목록·accepted-risk 갱신일·최종 worktree evidence hash를 정리한다.
3. R7-SEC-F003: verified-delete 인간 승인 또는 object pinning을 완료한다.
4. 실제 외장 드라이브 unplug/replug identity race를 통과한다.
5. 실제 동시 conflict와 physical cross-volume source-delete failure injection을 통과한다.

## 8. Accepted Risks

- AR-001 session grant 위험은 기존 승인 조건으로 유지한다.
- verified-delete path rebinding은 Not Approved이며 Accepted Risk가 아니다.
- concurrent tab close race도 승인하지 않았다.

## 9. Needs Spec Clarification

- verified-delete 위험은 인간 보안 책임자 결정이 필요하다.
- async tab close의 global 정책은 명시가 필요하다. 권장 계약은 close transaction 전역 직렬화와 최소 한 탭 reservation이다.

## 10. Re-audit Checklist

- [ ] 두 탭에서 서로 다른 close transaction이 동시에 시작돼도 정확히 한 탭이 남는다.
- [ ] `activeTabId`는 항상 남은 tab ID다.
- [ ] mouse×/tab Delete/programmatic close 조합에 예외가 없다.
- [ ] closing 중인 tab과 불가능한 추가 close가 UI에서 비활성화된다.
- [ ] delayed cancel·cancel reject와 concurrent close를 함께 검증한다.
- [ ] formal HOLD 목록이 verified-delete/외장 identity/physical conflict-cross-volume 세 항목이다.
- [ ] 최종 문서 확정 뒤 worktree evidence hash를 다시 기록한다.
- [ ] verified-delete 인간 결정 또는 object pinning이 완료된다.
- [ ] 외장 드라이브·동시 conflict·physical cross-volume evidence가 있다.
- [ ] 전체 unit/E2E/build/fmt/clippy/audit/UTF-8/AST/diff gate가 재통과한다.

## 11. Final Decision

**HOLD / Request changes**

9차 lifecycle·negative injection·package cleanup은 독립 재실행과 artifact 대조에서 해소됐다. Node 50/50, Rust debug/release 48/48와 모든 정적 게이트도 통과했다. 그러나 async close의 global invariant race가 남아 있고 verified-delete 위험은 인간 미승인이다. 외장 드라이브 및 물리 conflict/cross-volume 증거도 없으므로 PASS 또는 PASS WITH KNOWN RISKS를 부여하지 않는다.

## 12. Coder Handoff

`C:/LocalDev/rust/MDI_Cleaner/docs/audit/audit_report_10.md`를 기준으로 R10-DBG-F001을 먼저 수정한다. App-level close queue 또는 atomic reservation으로 서로 다른 tab의 concurrent close를 직렬화하고 최소 한 탭·유효 activeTabId 불변조건을 unit 및 barrier 기반 실제 E2E로 검증한다. 문서 formal HOLD 목록과 evidence hash를 정리한 뒤 verified-delete 인간 결정 및 물리 장치 gate와 함께 재감사를 요청한다.
