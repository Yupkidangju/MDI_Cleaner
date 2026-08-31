# D3D 통합 재감사 리포트 — 9차

- 감사일: 2026-08-31
- 프로젝트: MDI_Cleaner `2.1.0-alpha.7`
- 기준 리포트: `docs/audit/audit_report_8.md`
- 감사 기준: `spec.md`, `AI_AUDIT_DOC_STANDARD.md`, 8차 수정 요청·정본 실행 로그·보존 artifact
- 감사 유형: 수정 반영 재감사, 3-pass 통합
- 최종 판정: **HOLD / Request changes**

## 0. 감사 요약

8차 finding의 구현은 의미 있게 개선됐다. FileOpProgress의 replay 직후 초기화는 제거됐고, `cmd()`가 copy/move/archive의 success/cancel/partial/error/throw 결과를 terminal snapshot으로 정규화한다. mouse ×, `Ctrl+W`, tab `Delete`도 `App.closeTab()` 하나를 통과한다. terminal count 64, subscriber cleanup, content-based worktree evidence hash와 package-smoke의 registry/version/hash/uninstall cleanup assertion도 코드와 artifact에서 확인됐다.

정적·컴파일 게이트는 모두 통과했다. 그러나 release 행동 gate는 재현되지 않았다.

- 보존된 debug binary에서 체크인 lifecycle E2E를 두 번 실행했으며 두 번 모두 job-owning tab `Ctrl+W` 후 `target=True, staging=0`으로 실패했다.
- 해당 debug binary는 현재 Vite bundle이 아니라 이전 bundle을 포함하고 있었다. 현재 source로 debug Tauri를 다시 빌드한 뒤 실행했지만 이번에는 `*source* / ControlType.ListItem` 탐색 단계에서 실패했다.
- 세 실패 뒤에도 `artifacts/tauri-e2e-r8/result.json`은 과거 PASS와 과거 app hash를 그대로 유지한다. script가 성공 끝에서만 result를 쓰기 때문이다.
- 탭 종료 handler는 cancel IPC의 성공을 기다리지 않고 오류를 버린 뒤 active snapshot을 즉시 삭제한다. 취소 실패 시 추적되지 않는 background file operation이 계속될 수 있다.

따라서 보존 PASS artifact는 현재 재현 가능한 release 증거로 인정할 수 없다. verified-delete path rebinding도 인간이 명시적으로 승인하지 않았으므로 전체 판정은 계속 **HOLD / Request changes**다. 새 open Critical은 확인되지 않았으나 Major lifecycle/evidence finding이 남아 있다.

### 8차 finding 재감사 매핑

| 원 finding | 변경 대조 | 9차 상태 |
| --- | --- | --- |
| R8-IMP-F001 문서 정본 충돌 | spec/README/designs/report/log에 8차 정본·superseded 표시와 최신 100k/NSIS 상태 반영 | **Verified — 소규모 중복 정리 필요** |
| R7-DBG-F001 replay/terminal wiring | reset effect 제거, `cmd()` terminal normalization, unit 47건 | **Verified** |
| R8-DBG-F001 keyboard close 통합 | 모든 UI 입력이 `App.closeTab()`을 통과 | **Partially Verified — 실제 취소 transaction은 R9-DBG-F001** |
| R8-DBG-F002 bounded retention | 전역 terminal 64개와 subscriber cleanup 통과 | **Partially Verified — 10분 TTL은 lazy prune** |
| R8-DBG-F003 E2E/package gate | package smoke는 강화됨. lifecycle E2E는 독립 재실행 실패 | **Needs Fix** |
| R7-SEC-F003 verified-delete 원자성 | 명시적 인간 승인 없음/Not Approved | **Hold** |

## 1. Audit Scope

### 프로젝트·변경 범위

- 경로: `C:/LocalDev/rust/MDI_Cleaner`
- 유형: Windows Tauri 2 + Rust + Svelte 5 파일 관리자
- 재감사 초점: job lifecycle state, tab close cancellation, bounded retention, checked-in WinApp E2E, package smoke, content evidence hash, 미승인 destructive boundary

### 확인한 문서·artifact

- `AGENTS.md`, `AI_AUDIT_DOC_STANDARD.md`, `spec.md`, `designs.md`, `IMPLEMENTATION_SUMMARY.md`, `README.md`
- `docs/audit/audit_report_8.md`
- `docs/multi_audit/1/re_audit_report_1.md`
- `docs/multi_audit/1/re_audit_execution_log_1.md`
- `docs/security/accepted_risks.md`
- `artifacts/tauri-e2e-r8/result.json`
- `artifacts/package-smoke/result.json`

### 확인한 구현·테스트·CI

- `src/App.svelte`, `src/components/TabGroup.svelte`
- `src/components/FileOpProgress.svelte`, FilePane/ScanView/FolderTree job 소비자
- `src/lib/tauri.js`, `src/lib/pane-job-registry.js`, `src/lib/pane-job-events.js`
- `tests/interaction-policy.test.mjs`, `tests/project-contracts.test.mjs`
- `scripts/test-r8-lifecycle-e2e.ps1`
- `scripts/test-package-smoke.ps1`
- `scripts/get-worktree-evidence-hash.ps1`
- `.github/workflows/quality.yml`
- Rust file operation/cancellation/staging 경로

### 독립 재실행 결과

| 검증 | 결과 |
| --- | --- |
| worktree evidence hash | PASS, `5D470ABC557038B7BF58DA1F6C3ED597349168C1ECBAF42A468418405A7BF19D`, 181 entries — 로그와 일치 |
| `npm.cmd test` | PASS, 47/47 |
| `npm.cmd run build` | PASS, 161 modules, JS gzip 71.91 kB, CSS gzip 7.33 kB |
| `npm.cmd run test:performance` | PASS, logical keyboard 7.7886 ms, JS/CSS 71,913/7,329 bytes |
| Rust debug test | PASS, 48/48, ignored 0 |
| Rust release test | PASS, 48/48, ignored 0 |
| cargo check | PASS |
| debug/release Clippy `-D warnings` | PASS / PASS |
| rustfmt | PASS |
| npm audit | PASS, vulnerability 0 |
| install-script allowlist | PASS, 미검토 0 |
| cargo audit | vulnerability 0, unmaintained 17, unsound 3 — 기존 triage와 일치 |
| strict UTF-8 | PASS, 현재 감사 전 inventory 126개 중 오류 0 |
| PowerShell AST | PASS, 5개 중 오류 0 |
| `git diff --check` | 내용 오류 0, 기존 LF→CRLF 경고만 존재 |
| lifecycle E2E / 보존 debug binary | **FAIL 2회**, keyboard close 뒤 `target=True, staging=0` |
| lifecycle E2E / 현재 source 재빌드 binary | **FAIL 1회**, `*source* / ControlType.ListItem` 미탐색 |
| runtime/installation cleanup | fixture 파일 0, uninstall entry 0, app process 0 |

### artifact 대조

| 항목 | 보존 증거 | 현재 확인 |
| --- | --- | --- |
| lifecycle result app SHA | `8CBE454F...` | 보존 binary와 일치했으나 이전 JS bundle 포함 |
| 현재 debug app | 해당 result 없음 | `CF2205EA276526994EBF66C9042FDDD6DF7EBBE7D4BD1BCFCE458DF76C37EF3F`, 현재 `index-Bf8IElcZ.js` 포함 |
| Portable | 12,582,912 bytes / `F3ABF24B...` | 현재 output과 일치 |
| NSIS | 2,905,417 bytes / `361A12E8...` | 현재 output과 일치 |
| package result | exact version, hashes, exit 0, registry/directory removed | JSON 구조·현재 registry 0 확인; install/uninstall 자체는 재실행하지 않음 |

## 2. Excluded Scope

- 외부 시스템 상태를 다시 변경하는 NSIS install/uninstall 독립 재실행
- 실제 외장 드라이브 unplug/replug identity race
- 실제 동시 conflict와 physical cross-volume source-delete failure injection
- verified-delete final path swap의 handle/PIDL 수준 재현
- 실제 100k 디스크 fixture 재생성

package smoke는 강화된 source와 보존 JSON을 검토했으며 현재 artifact hash가 일치한다. 다만 이번 감사에서는 시스템 설치를 다시 수행하지 않았으므로 실행 증거 자체는 사용자 run을 따른다.

## 3. Pass 1: Implementation Compliance Findings

### [R8-IMP-F001 Re-audit #1] 최신 문서 정본 동기화

- Pass: Implementation
- Pattern: Documentation Recovery
- Area: spec/README/designs/report/log
- Severity: Major (원 finding)
- Status: Verified
- Summary: 100k/NSIS/job lifecycle의 최신 상태와 과거 실행의 superseded 의미가 주요 권위 문서에 반영됐다.
- Evidence: `spec.md:949`, `:1057-1059`, README 5개 언어 상태 절, `designs.md:421`, 실행 로그 상단 정본 선언.
- Expected: 최신 상태와 역사 기록의 명확한 구분.
- Actual: 현재 문서가 8차 정본을 명시한다.
- Impact: 과거 미실행 상태를 현재 gate로 오해할 가능성이 감소했다.
- Suggested Fix: `re_audit_report_1.md` HOLD 해제 조건 1과 3의 중복, `accepted_risks.md` 최상단 갱신일과 두 번째 H1을 다음 문서 수정에서 정리한다.
- Re-audit Method: 정본 표시와 최신 HOLD 세 항목 전역 검색.
- Owner: Auditor
- Notes: 원 Major 해소. 남은 항목은 문서 위계/중복 Minor다.

### [R9-IMP-F001] spec의 lifecycle 전이 API 명칭과 실제 store API가 일치하지 않는다

- Pass: Implementation
- Pattern: Interface Contract Drift
- Area: job lifecycle store
- Severity: Minor
- Status: Needs Documentation Recovery
- Summary: spec는 `updateProgress`, `finishSuccess`, `finishCancelled`, `finishFailed`, `closeOwner`를 유일한 전이 API로 명시하지만 실제 구현은 public generic `update`, `finish/finishByJob`, `closeTab`을 사용한다.
- Evidence: `spec.md:1058` 대 `pane-job-registry.js:41-91` 및 `pane-job-events.js:11`.
- Expected: 문서의 유일 전이 API와 실제 export가 동일하거나 문서가 개념적 상태 전이임을 명시해야 한다.
- Actual: generic patch API가 status를 포함한 모든 필드를 변경할 수 있다.
- Impact: 후속 코드가 lifecycle 불변조건을 우회해도 문서상 금지와 코드상 허용이 갈린다.
- Suggested Fix: 실제로 named transition API를 구현하고 generic `update`를 progress 전용으로 축소하거나, spec를 실제 API와 불변조건에 맞춘다.
- Re-audit Method: registry public method와 모든 call site를 spec 상태 전이 표에 1:1 매핑한다.
- Owner: Architect / Coder
- Notes: 현재 E2E 실패의 직접 원인은 아니지만 single-store 계약의 정확성 문제다.

## 4. Pass 2: Debug / Engineering Quality Findings

### [R7-DBG-F001 Re-audit #2] progress/cancelling/terminal replay

- Pass: Debug
- Pattern: Lifecycle State Replay
- Area: FileOpProgress, Tauri command wrapper
- Severity: Major (원 finding)
- Status: Verified
- Summary: replay 직후 초기화 effect가 제거됐고 production command result와 exception이 terminal snapshot으로 정규화된다.
- Evidence: `FileOpProgress.svelte:23-47`, `tauri.js`의 `TERMINAL_JOB_COMMANDS`/`finishByJob`, Node failed/cancel/replay tests.
- Expected: 후속 event 없이 snapshot 유지, 실제 success/cancel/failure 기록.
- Actual: source와 unit test에서 충족한다.
- Impact: 원 stale/reset 문제 해소.
- Suggested Fix: actual close transaction 문제는 R9-DBG-F001에서 별도 처리한다.
- Re-audit Method: component replay test와 E2E.
- Owner: Auditor
- Notes: 원 finding 해소.

### [R9-DBG-F001] 탭 종료가 cancel 성공 확인 전에 job 추적 상태를 삭제한다

- Pass: Debug
- Pattern: Fire-and-Forget Cancellation / Lost Background Job
- Area: keyboard/mouse tab close, file/archive mutation
- Severity: Major
- Status: Hold
- Summary: 모든 close 입력은 중앙화됐지만 취소 transaction은 fail-closed가 아니다. cancel IPC 오류를 버리고 active snapshot을 즉시 제거한다.
- Evidence:
  - `pane-job-events.js:19-23`은 `cmd(cancel...).catch(() => {})` 후 즉시 `paneJobRegistry.closeTab(tabId)`을 호출한다.
  - `pane-job-registry.js:78-87`은 active job도 `jobsByOwner`, `jobsById`, subscriber에서 즉시 삭제한다.
  - 보존 debug binary E2E 두 번 모두 Ctrl+W 후 target 파일이 완성돼 실패했다.
  - current source debug E2E도 PASS에 도달하지 못했다.
- Expected: backend가 cancel을 수락하고 terminal cleanup을 확인하기 전까지 job을 추적해야 한다. 실패하면 탭 닫기를 중단하거나 global background job UI에서 계속 추적해야 한다.
- Actual: cancel 전송 실패·지연 여부와 무관하게 UI/store에서 job이 사라진다.
- Impact: 사용자가 탭 종료로 중단했다고 믿은 copy/move/archive가 보이지 않게 계속 파일을 변경할 수 있다.
- Suggested Fix: close를 async lifecycle transaction으로 만든다. `requestCancel → backend ack → terminal/cancelled 확인 → owner detach/prune` 순서를 강제하고, timeout/IPC failure 시 close를 막거나 detached background job으로 승격해 재시도·상태 표시한다. 오류를 삼키지 않는다.
- Re-audit Method: cancel IPC reject/delay/job-not-found를 주입하고 tab 유지 또는 background tracking, target/staging 결과를 확인한다. copy뿐 아니라 move/archive에도 동일 matrix를 적용한다.
- Owner: Architect / Coder
- Notes: 중앙 close routing 자체는 수정됐으나 안전한 취소 완료 계약은 미충족이다.

### [R8-DBG-F003 Re-audit #1] lifecycle E2E가 deterministic 증거를 만들지 못한다

- Pass: Debug
- Pattern: Flaky/False-Positive E2E and Stale Evidence
- Area: `test-r8-lifecycle-e2e.ps1`, CI artifact
- Severity: Major
- Status: Needs Fix
- Summary: 체크인 script가 독립 재실행에서 세 번 모두 실패했고 실패 run이 기존 PASS result를 대체하지 않는다.
- Evidence:
  - 보존 binary 실행 1·2: line 173, `target=True staging=0`.
  - 현재 source debug 재빌드 실행: line 40, `UI element missing: *source* / ControlType.ListItem`.
  - 세 실패 후에도 `result.json`은 12:48 PASS와 옛 app SHA를 유지한다.
  - script는 성공 끝에서만 `result.json`을 쓴다. catch/failure result와 run ID가 없다.
  - keyboard-close loop는 첫 poll에서 target=false/staging=0이면 즉시 빠져나와 background job이 나중에 진행돼도 PASS할 수 있다.
  - badge 확인은 화면 전체에서 `Move|Copy|이동|복사` 이름 개수만 보므로 고유 badge가 아닌 ribbon/button도 셀 수 있다.
  - close 단계는 실제 tab count 감소, cancel IPC ack, backend terminal ID를 assertion하지 않는다.
- Expected: 같은 binary/source에서 반복 가능한 동작과 run별 success/failure artifact, failure stage/error, 정확한 UI 대상 식별이 필요하다.
- Actual: 과거 PASS artifact와 현재 실패 결과가 공존하고 script가 이를 구분하지 못한다.
- Impact: release gate가 실제 회귀를 놓치거나 감사자가 stale PASS를 최신 결과로 오인할 수 있다.
- Suggested Fix:
  - 실행 시작 시 고유 run ID 디렉터리를 만들고 성공/실패 모두 result JSON을 `finally`에서 기록한다.
  - exact automation ID로 folder, badge, progress, cancelling, tab count를 식별한다.
  - copy가 backend에서 시작됐음을 확인한 뒤 Ctrl+W를 보내고 cancel ack/terminal을 기다린다.
  - staging이 아직 없다는 이유로 즉시 PASS하지 말고 operation 최대 시간보다 긴 stable-absence window와 backend job 종료를 확인한다.
  - CI는 현재 binary SHA와 result status가 일치하는 artifact만 승인한다.
- Re-audit Method: 동일 binary 3회 연속 PASS와 cancel reject/delayed-start negative fixture의 non-zero 실패를 요구한다.
- Owner: Coder / CI Owner
- Notes: package-smoke artifact는 별도이며 lifecycle PASS에는 사용할 수 없다.

### [R8-DBG-F002 Re-audit #1] terminal 10분 TTL이 새 mutation이 있을 때만 적용된다

- Pass: Debug
- Pattern: Lazy Expiration
- Area: job store retention
- Severity: Minor
- Status: Needs Fix
- Summary: count 64와 subscriber cleanup은 동작하지만 TTL prune은 start/finish에서만 호출된다.
- Evidence: `pane-job-registry.js:12-29`, `:31`, `:64`; snapshot/read/subscribe/stats에는 prune이 없고 timer도 없다. 단위 테스트도 새 job start로 TTL을 촉발한다.
- Expected: “10분 TTL”이면 10분 이후 read/replay에서 terminal snapshot이 노출되지 않아야 한다.
- Actual: 추가 job mutation이 없으면 snapshot이 process lifetime 동안 남을 수 있다.
- Impact: 오래된 파일명/progress/error 상태가 문서보다 길게 메모리에 유지된다.
- Suggested Fix: snapshot/subscribe/stats 전 prune하거나 단일 timer 기반 expiry를 사용하고 테스트를 실제 read 시점에 맞춘다. 또는 문서를 lazy TTL로 정확히 제한한다.
- Re-audit Method: clock advance 후 새 start 없이 `snapshotJob()`이 null인지 확인한다.
- Owner: Coder
- Notes: max-count hard bound는 Verified다.

### [R9-DBG-F002] package smoke가 실패 후 설치 상태를 정리하지 않는다

- Pass: Debug
- Pattern: Unsafe Test Failure Cleanup
- Area: installer validation script
- Severity: Minor
- Status: Needs Fix
- Summary: pass 경로는 registry/version/hash/cleanup을 강하게 assertion하지만 설치 후 중간 assertion이나 startup이 실패하면 uninstall을 실행하는 outer `finally`가 없다.
- Evidence: `test-package-smoke.ps1`은 install 후 순차 검증·uninstall을 수행하며 전체 설치 수명을 감싸는 `try/finally`가 없다.
- Expected: 설치 성공 이후 어떤 후속 failure에서도 exact uninstaller를 시도하고 잔여 상태를 failure artifact에 기록해야 한다.
- Actual: installed exe/version/UI smoke 단계 실패 시 registry와 설치 디렉터리가 남을 수 있다.
- Impact: 로컬 재감사 환경 오염과 다음 smoke의 pre-existing entry 실패를 유발한다.
- Suggested Fix: install 여부와 exact entry를 추적하는 outer try/finally를 추가하고 cleanup 실패도 원 오류와 함께 result JSON에 기록한다.
- Re-audit Method: 설치 직후 의도적 hash/version/UI failure를 주입해 registry/directory 0과 failure artifact를 확인한다.
- Owner: Coder / CI Owner
- Notes: 제공 PASS artifact와 current output hash는 일치한다. 이 finding은 failure path다.

## 5. Pass 3: Security Findings

### [R7-SEC-F003 Re-audit #2] verified-delete final path rebinding

- Pass: Security
- Pattern: Residual TOCTOU / Path Rebinding
- Area: destructive verified delete
- Severity: Major
- Status: Hold
- Summary: best-effort 보장 한계는 명확히 문서화됐으나 인간 보안 책임자의 명시적 승인이 없다.
- Evidence: `spec.md:1056`, `accepted_risks.md:47-61`, 검증 후 `trash::delete(path)` 구조.
- Expected: object pinning 구현 또는 owner·사유·만료·재검토 조건을 가진 인간 승인.
- Actual: 결정은 `Not Approved`, release 효과는 HOLD다.
- Impact: final path swap 시 확인한 object와 recycle 대상 동일성을 보장하지 못한다.
- Suggested Fix: 인간 승인 또는 handle/PIDL/object pinning 설계와 NTFS 검증.
- Re-audit Method: 승인 provenance 확인 또는 final-swap harness.
- Owner: Human Security Owner / Architect
- Notes: 사용자의 명시적 HOLD와 일치한다.

### [R9-SEC-F001] 탭 종료 취소 실패가 보이지 않는 파일 mutation으로 전환될 수 있다

- Pass: Security
- Pattern: Fail-Open Destructive Control
- Area: copy/move/archive cancellation boundary
- Severity: Major
- Status: Hold
- Summary: cancel 오류를 무시하고 추적 상태를 제거하는 구조는 사용자 통제 경계를 fail-open으로 만든다.
- Evidence: R9-DBG-F001, `pane-job-events.js:19-23`.
- Expected: cancellation control failure는 명시적으로 표시되고 mutation을 계속 추적해야 한다.
- Actual: cancel command rejection은 관찰되지 않고 store snapshot이 사라진다.
- Impact: 특히 move fallback이나 archive commit이 tab close 뒤 계속될 수 있어 사용자 의도와 파일 상태가 어긋난다.
- Suggested Fix: cancellation ack/terminal을 security-relevant state로 취급하고 fail-closed close transaction 또는 global job ownership을 구현한다.
- Re-audit Method: cancel IPC failure injection과 filesystem postcondition.
- Owner: Architect / Security / Coder
- Notes: verified-delete와 별개의 file-operation control finding이다.

## 6. Cross-Pass Conflicts

### [R9-XPF-F001] 문서는 lifecycle/package gate PASS지만 현재 lifecycle gate는 재현 실패다

- Pass: Cross-Pass
- Pattern: Evidence-to-Completion Conflict
- Area: FIN-F011/FIN-F013, release status
- Severity: Major
- Status: Needs Documentation Recovery
- Summary: 정본 문서는 lifecycle E2E를 검증 완료로 기록하지만 독립 재실행은 세 번 모두 실패했다.
- Evidence: 실행 로그 12절·재감사 보고서 FIN-F013 대 이번 E2E 결과.
- Expected: 최신 재현 결과가 완료 상태를 결정해야 한다.
- Actual: stale PASS artifact가 남고 실패 결과는 artifact에 기록되지 않는다.
- Impact: 완료 gate가 실제 행동보다 강하게 표현된다.
- Suggested Fix: lifecycle E2E 수정·3회 연속 PASS 전까지 FIN-F011/FIN-F013의 lifecycle 부분을 HOLD로 복구하고 이번 실패 run을 append한다.
- Re-audit Method: current binary SHA가 포함된 run별 result JSON과 CI run URL/artifact.
- Owner: Coder / Auditor
- Notes: package install/uninstall 부분은 별도 evidence로 유지 가능하다.

## 7. Required Fixes Before PASS

1. R9-DBG-F001/R9-SEC-F001: cancel ack와 terminal을 기다리는 fail-closed tab close transaction을 구현한다.
2. R8-DBG-F003: lifecycle E2E의 premature PASS·stale result·불안정 UI 탐색을 수정하고 동일 binary 3회 연속 PASS를 기록한다.
3. R8-DBG-F002: 실제 10분 expiry 또는 lazy TTL 문서 계약을 정렬한다.
4. R9-DBG-F002: package smoke failure path에서도 uninstall cleanup과 failure artifact를 보장한다.
5. R9-IMP-F001: lifecycle API 명칭과 actual exports를 정렬한다.
6. R7-SEC-F003: verified-delete 위험의 인간 승인 또는 object pinning 구현을 완료한다.
7. 실제 외장 드라이브 identity race와 실제 동시 conflict/physical cross-volume failure injection을 통과한다.

## 8. Accepted Risks

- AR-001 session grant 위험은 기존 승인 조건으로 유지한다.
- verified-delete path rebinding은 **Not Approved**이며 Accepted Risk가 아니다.
- tab-close cancellation failure도 이번 감사에서 승인하지 않았다.

## 9. Needs Spec Clarification

- verified-delete 승인 여부는 인간 보안 책임자 결정이 필요하다.
- tab close 시 cancel IPC 실패가 발생하면 탭을 유지할지, 닫고 global background job으로 승격할지 제품/안전 계약을 명시해야 한다. 현재처럼 상태를 삭제하는 선택은 허용할 수 없다.

## 10. Re-audit Checklist

- [ ] cancel IPC reject/delay/job-not-found에서 tab 또는 global job state가 유지된다.
- [ ] copy/move/archive 모두 cancel ack와 terminal filesystem postcondition을 확인한다.
- [ ] lifecycle E2E는 current source-built app SHA를 기록한다.
- [ ] 동일 binary로 3회 연속 Icons DnD/remount/keyboard-close PASS다.
- [ ] failure run도 고유 result JSON에 stage/error/app SHA를 기록한다.
- [ ] Ctrl+W 후 tab count 감소와 정확한 job ID cancel ack를 assertion한다.
- [ ] delayed-start에서도 premature PASS 없이 stable absence와 backend 종료를 확인한다.
- [ ] badge/progress/cancelling/folder를 exact automation ID로 찾는다.
- [ ] terminal TTL이 문서 의미대로 만료된다.
- [ ] package smoke 의도적 중간 실패 후 registry/directory/process가 0이다.
- [ ] lifecycle 완료 문서가 최신 성공 run과 일치한다.
- [ ] verified-delete 인간 결정 또는 object pinning이 완료된다.
- [ ] 외장 드라이브·동시 conflict·physical cross-volume evidence가 있다.
- [ ] 전체 unit/build/fmt/clippy/audit/UTF-8/AST/diff gate가 재통과한다.

## 11. Final Decision

**HOLD / Request changes**

unit 47/47, Rust debug/release 48/48, 빌드·Clippy·감사 통과와 package artifact 개선은 확인됐다. 그러나 실제 lifecycle gate가 독립 재실행에서 세 번 모두 실패했고, 취소 실패를 숨긴 채 active job을 제거하는 현재 구조는 파일 관리 안전성 요구에 맞지 않는다. verified-delete 위험도 인간이 승인하지 않았다. 그러므로 PASS 또는 PASS WITH KNOWN RISKS를 부여하지 않는다.

## 12. Coder Handoff

`C:/LocalDev/rust/MDI_Cleaner/docs/audit/audit_report_9.md`를 기준으로 R9-DBG-F001, R8-DBG-F003, R9-SEC-F001을 우선 수정한다. tab close를 cancel ack/terminal 기반 fail-closed transaction으로 만들고 lifecycle E2E의 premature PASS와 stale artifact를 제거한다. 현재 source-built binary로 3회 연속 실제 행동 PASS와 failure injection을 기록한 뒤 문서 정본을 갱신하고 재감사를 요청한다.
