# D3D 통합 재감사 리포트 — 15차 최종

- 감사일시: 2026-08-31 23:38 KST
- 프로젝트: MDI_Cleaner `2.1.0-alpha.7`
- 기준 리포트: `docs/audit/audit_report_14.md`
- 감사 기준: `spec.md`, `AI_AUDIT_DOC_STANDARD.md`, R14 요청·실행 로그 18절·release/multibatch/security/physical artifacts
- 감사 유형: 최종 artifact-scoped release audit, 3-pass 통합
- 최종 판정: **PASS WITH KNOWN RISKS — Exact Artifacts Only**

## 0. 최종 요약

14차의 두 Major와 문서 Minor가 해소됐다.

- tab-add는 각 요청마다 App lifecycle count/tab IDs와 Windows UIA TabItem count/IDs/SelectionItem active가 10초 안에 수렴해야 다음 add로 진행한다.
- 사용자 정본은 retry 없이 3 independent batches × 3 sessions × 3 passes, 총 27/27을 통과했다.
- 현재 R14 debug SHA에서 감사자가 독립 1 batch × 3 sessions × 3 passes, 9/9를 추가 재현했다.
- physical RED에서 수정한 FAT32 no-replace commit을 포함한 current source로 Portable/NSIS를 재빌드했다.
- release-chain은 build 전 worktree hash와 `main.rs` hash, build log, 두 artifact hash, 정상 package smoke와 주입 실패 cleanup을 한 run에 연결한다.
- 정상 install/start/uninstall과 설치 후 주입 실패 모두 registry·설치 디렉터리를 제거했다.
- accepted-risk header와 detail이 verified-delete Approved/2026-08-31 만료로 정렬됐으며 승인 범위는 이번 두 고정 artifact hash로 제한됐다.
- 실제 USB/FAT32 identity race, simultaneous conflict와 C:→D: physical source-delete failure가 모두 PASS다.
- Node 55/55, Rust debug/release 50/50, R13/R14 UIA·Rust 안정성·build·Clippy·audit·format·UTF-8·AST·diff가 통과했다.

따라서 아래 두 exact artifact에는 **PASS WITH KNOWN RISKS**를 부여한다.

| Artifact | Size | SHA-256 | 생성 시각 |
| --- | ---: | --- | --- |
| `output/MDI_Cleaner_Portable.exe` | 12,590,080 bytes | `61BD1C54B0F68949180A0B06F0761ECE9D00229BC801542875EBB9F86EF97A04` | 2026-08-31 23:16:12 +09:00 |
| `output/MDI_Cleaner_x64-setup.exe` | 2,906,366 bytes | `13773BA9E38B8E201F697DB59F1800A73BB1A4F3E9C65AEEF08800EF8BB3A91E` | 2026-08-31 23:16:12 +09:00 |

이 판정은 프로젝트 전체의 미래 build에 대한 blanket PASS가 아니다. 위 hashes가 달라지거나 2026-09-01 이후 새로 생성·재빌드하는 artifact에는 verified-delete 위험 재승인 또는 filesystem object pinning이 필요하다.

## 1. Audit Scope

### 포함 범위

- current worktree/source와 release-chain 연결
- Portable/NSIS build·hash·install/start/uninstall
- injected package failure cleanup
- tab-add/App/UIA convergence multi-batch
- job lifecycle/cancellation/concurrent close/accessibility 회귀
- Rust session-grant high-risk stability
- 실제 USB identity/conflict/cross-volume failure gates
- verified-delete Accepted Risk owner/scope/reason/expiry/review conditions
- dependency/install-script/format/lint/build/runtime cleanup

### 확인한 핵심 artifacts

- `artifacts/release-r14-final-pass/release-20260831-231454-005/result.json`
- `artifacts/tauri-e2e-r14/multibatch-20260831-225446-007/summary.json`
- 독립 `artifacts/tauri-e2e-r14-independent/multibatch-20260831-233122-860/summary.json`
- `artifacts/physical-gates-r13/latest.json`
- `artifacts/rust-grant-r14/latest.json`
- 독립 `artifacts/rust-grant-r14-independent/latest.json`
- `docs/security/accepted_risks.md`
- 실행 로그 17·18절

### 제외 범위

- verified-delete filesystem object pinning 구현
- 2026-09-01 이후 생성할 새 package
- 위 두 SHA-256과 다른 binary
- 이미 Windows 휴지통으로 이동된 과거 fixture의 영구 삭제

## 2. 최종 검증 결과

| 검증 | 결과 |
| --- | --- |
| R14 user multi-batch | PASS, 3 batches × 3 sessions × 3 passes = 27/27, retry 0 |
| R14 independent batch | PASS, 1 batch × 3 sessions × 3 passes = 9/9, retry 0 |
| tab-add convergence | PASS, user run 81/81 |
| focus/UIA convergence | PASS, user run 108/108 |
| Rust grant user stability | PASS, first attempt, 800/800 |
| Rust grant independent stability | PASS, first attempt, 800/800 |
| physical USB gates | PASS, identity/conflict/cross-volume 3/3 |
| Node | PASS, 55/55 |
| Rust debug/release | PASS, 50/50 each, ignored 0 |
| Vite build/performance | PASS, JS gzip 74.10 kB, CSS gzip 7.39 kB |
| cargo check/fmt/Clippy | PASS, debug/release/physical feature |
| npm audit/install scripts | vulnerability 0 / unreviewed 0 |
| cargo audit | vulnerability 0, warning 20 target-aware triage 유지 |
| strict UTF-8 | PASS, 현재 감사 전 inventory 140개 중 오류 0 |
| PowerShell AST | PASS, 11개 중 오류 0 |
| `git diff --check` | 내용 오류 0, line-ending warning만 존재 |
| runtime/install/process cleanup | 모두 0 |

## 3. Pass 1: Implementation Compliance

### [R14-IMP-F001 Re-audit #1] accepted-risk metadata

- Pass: Implementation
- Severity: Minor (원 finding)
- Status: Verified
- Evidence: register header가 `Accepted Risk(2026-08-31 만료)`로 detail과 일치하고 exact release hashes 적용 범위를 기록한다.
- Expected: summary/detail/expiry/artifact scope 일치.
- Actual: 충족.
- Re-audit Method: risk register와 release-chain hashes 대조.
- Owner: Auditor

새로운 implementation finding은 없다.

## 4. Pass 2: Debug / Engineering Quality

### [R14-DBG-F001 Re-audit #1] tab-add deterministic convergence

- Pass: Debug
- Severity: Major (원 finding)
- Status: Verified
- Evidence: 각 add 후 App/UIA projection convergence, user 27/27, independent 9/9, retry count 0.
- Expected: UIA provider timing과 무관한 bounded setup.
- Actual: 충족.
- Re-audit Method: multi-batch no-retry gate.
- Owner: Auditor

### [R14-DBG-F002 Re-audit #1] current release artifact freshness

- Pass: Debug
- Severity: Major (원 finding)
- Status: Verified
- Evidence:
  - pre-build worktree `6BD180C7...20D60`, 195 entries.
  - `main.rs` `3B214A02...AFDE3`, current source와 일치.
  - artifact 생성 시각 23:16:12, approval expiry 이전.
  - Portable/NSIS/installed exe hashes와 정상·주입 실패 cleanup 보존.
  - build 후 source·script 변경 없음; 이후 worktree hash 차이는 감사 문서 갱신이다.
- Expected: physical fix를 포함한 source→package→installed executable 단일 증거 chain.
- Actual: 충족.
- Re-audit Method: exact hashes와 release-chain JSON/build log 대조.
- Owner: Auditor

새로운 debug/engineering finding은 없다.

## 5. Pass 3: Security

### [R7-SEC-F003 Re-audit #8] verified-delete final path rebinding

- Pass: Security
- Pattern: Time-Bounded Accepted Risk
- Severity: Major
- Status: Accepted Risk
- Evidence:
  - 책임자: 방은호 / 개발책임자 / 본인 명시 승인.
  - 범위: verified-delete final path rebinding을 포함한 file create/delete 동작.
  - 사유: 안정성 테스트.
  - 만료: 2026-08-31 23:59:59 +09:00 artifact 생성 기준.
  - 재검토: 만료, 구현·scope·remote/plugin 변경 중 가장 빠른 시점.
  - 적용 artifact: 이 보고서의 Portable/NSIS exact hashes.
- Expected: owner/reason/scope/expiry/review/artifact binding.
- Actual: 충족.
- Residual Risk: preflight와 path-based recycle 사이 object rebinding 가능성은 기술적으로 남아 있다.
- Required Follow-up: 다른 hash 또는 2026-09-01 이후 재빌드는 재승인/object pinning 전 HOLD.

### [R13-SEC-F001 Re-audit #1] physical USB boundaries

- Pass: Security
- Severity: Major (기존 HOLD 조건)
- Status: Verified
- Evidence:
  - SanDisk Ultra USB/Removable/FAT32/non-system disk.
  - same-path replacement identity rejection.
  - C:→D: source delete failure에서 양쪽 digest 보존.
  - simultaneous conflict single winner, target hash valid, staging 0.
  - cleanup/free-space delta 0.
- Expected: 실제 device/filesystem fail-closed postconditions.
- Actual: 충족.

새로운 security finding은 없다.

## 6. Cross-Pass Conflicts

없음. spec/source/tests/physical results/release artifacts/accepted-risk register가 이 보고서 범위의 두 hashes에 대해 같은 결론을 지지한다.

## 7. Accepted Risks

### verified-delete final path rebinding

- 승인 상태: Accepted Risk
- 적용 대상: 이 보고서의 두 exact artifact hashes
- 기술적 상태: object pinning 미구현
- 만료/변경 규칙: 2026-09-01 이후 새 build, hash 변경, scope/implementation 변경 시 자동 재승인 필요

### AR-001 session grant

- 기존 승인·완화·2026-11-18 재검토 조건 유지

## 8. Release Conditions

다음 조건에서만 이 PASS WITH KNOWN RISKS가 유효하다.

1. 배포 binary hash가 이 보고서의 exact Portable 또는 NSIS hash와 일치한다.
2. package를 재빌드·수정·재서명해 hash가 바뀌지 않는다.
3. verified-delete 또는 filesystem/WebView scope가 변경되지 않는다.
4. artifact 승인 기록과 release-chain evidence를 함께 보존한다.

조건을 벗어나면 판정은 자동으로 **HOLD**로 돌아간다.

## 9. Re-audit Checklist

- [ ] 배포 직전 SHA-256을 exact approved hashes와 비교한다.
- [ ] 다른 hash 또는 새 build면 verified-delete 재승인/object pinning을 요구한다.
- [ ] physical-tests와 R14 multi-batch/Rust stability 회귀 gate를 유지한다.
- [ ] dependency/security review dates를 준수한다.

## 10. Final Decision

**PASS WITH KNOWN RISKS — Exact Artifacts Only**

현재 두 artifact는 승인 유효기간 내 current source에서 생성됐고, physical fix·UIA convergence·package smoke·security regression evidence가 모두 연결됐다. verified-delete path rebinding은 기술적으로 남아 있으나 명시적으로 승인된 위험이다. 따라서 이 두 hashes에 한해 release 가능 판정을 부여한다.

## 11. Coder / Release Handoff

`C:/LocalDev/rust/MDI_Cleaner/docs/audit/audit_report_15.md`의 exact Portable/NSIS SHA-256을 배포 직전에 다시 확인한다. hash가 다르거나 재빌드가 필요하면 release를 중단하고 verified-delete 위험 재승인 또는 filesystem object pinning을 완료한 뒤 재감사한다. 현재 artifacts는 재빌드하지 말고 release-chain 및 accepted-risk 기록과 함께 보존한다.
