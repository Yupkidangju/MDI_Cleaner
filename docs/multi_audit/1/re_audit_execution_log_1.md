# 1차 멀티 감사 수정 실행 로그

> **정본:** 18절의 14차 tab-add multi-batch/current release package run. 이전 절의 “미실행/환경 증거 대기”와 과거 HOLD는 당시 이력이며 후속 절에서 명시적으로 갱신된 항목은 superseded다.

## 1. 실행 정보

- 기준 리포트: `docs/multi_audit/1/final_audit_report_1.md`
- 실행일: 2026-08-31 (Asia/Seoul)
- 운영체제: Windows NT 10.0.26200.0
- Node.js / npm: 24.14.1 / 11.19.0
- Rust / Cargo: 1.96.0 / 1.96.0
- PowerShell: 7.6.4
- 원칙: 사용자 파일에는 파괴적 작업을 실행하지 않았고, 실제 삭제 UI는 프로젝트 내부의 격리 fixture에서 확인 후 취소했다. `src-tauri/target` 빌드 캐시는 사용자의 요청대로 유지했다.

## 2. 자동 검증 결과

| 명령 | 결과 | 핵심 수치 |
| --- | --- | --- |
| `npm test` | PASS | 43 passed, 0 failed |
| `npm run build` | PASS | 160 modules, JS gzip 70.68 KiB, CSS gzip 7.33 KiB |
| `npm run test:performance` | PASS | 100k keyboard 100,000회 3.80ms, bundle budget 통과 |
| `cargo test --locked --all-targets` | PASS | 48 passed, 0 failed, 0 ignored |
| `cargo test --locked --release --all-targets` | PASS | 48 passed, 0 failed, 0 ignored |
| debug Clippy `-D warnings` | PASS | 경고 0건 |
| release Clippy `-D warnings` | PASS | 경고 0건 |
| `cargo fmt --all -- --check` | PASS | 포맷 차이 0건 |
| `npm audit --audit-level=high` | PASS | 취약점 0건 |
| `npm install-scripts ls` | PASS | 미검토 install script 0건 |
| `cargo audit --file src-tauri/Cargo.lock` | PASS WITH TRIAGE | vulnerability 오류 0건, allowed warning 20건 |

Rust 46건에는 same-edge/different-middle 전체 hash, 같은 크기·같은 경로 교체 identity, verified delete, 보호 root, job/conflict 취소, move digest와 완료 원본 경로, grant object 교체, 실제 nested junction 스캔·archive 거부, 260자 초과 loopback UNC 생성·읽기, archive 용량·복구·이벤트, cache corruption/atomic replace/eviction이 포함된다.

## 3. RED → GREEN 회귀 증거

| 실패 모드 | RED | GREEN |
| --- | --- | --- |
| 부분 성공 move의 cut 클립보드 | `file-operation-result.js`가 없어 targeted Node test가 `ERR_MODULE_NOT_FOUND`로 실패 | 완료 증거가 있는 원본만 소비하고 실패·취소 경로를 보존하는 2건 통과 |
| Share 비목표와 IPC 권한 | `open_in_explorer` 노출로 기존 “비노출” 계약 테스트 실패 | 문서를 먼저 갱신하고 중복 `share_file_windows`를 제거한 뒤 handler/call/permission 집합 테스트 통과 |
| move 완료 경로 의미 | backend가 대상 경로를 반환해 UI의 원본 소비 집합과 불일치 | move는 실제 제거된 원본만 `completedPaths`에 기록하는 Rust 테스트 통과 |

## 4. 실제 Tauri 행동·접근성 검증

### 4.1 패키지된 release 앱

- `output/MDI_Cleaner_Portable.exe` 실행: 프로세스 유지, `MainWindowHandle` 생성, 창 제목 `MDI Cleaner` 확인.
- WebView2 `--force-renderer-accessibility` 환경에서 UI Automation descendant 104개, tab 1개, button 41개와 `New Tab`을 관측했다.
- `Ctrl+T`: tab 1 → 2, `Ctrl+W`: 2 → 1.
- `Alt+D`: `ControlType.Edit`, 이름 `Path:`로 포커스 이동.
- `Ctrl+E`: `ControlType.Edit`, 이름 `Search`로 포커스 이동.

### 4.2 debug 격리 fixture

`tests/.runtime/manual-e2e`에 `alpha.txt`, `beta.txt`를 일시 생성하고 debug 전용 session grant로만 노출했다.

| 시나리오 | 결과 |
| --- | --- |
| tree의 `manual-e2e` 선택 후 파일 2개 표시 | PASS |
| 첫 항목 선택 후 `Shift+Down` | PASS — `2 selected` |
| `Alt+Enter` 속성 모달 열기, `Escape` 닫기 | PASS |
| `Delete` 확인 모달 열기, `Escape` 닫기 | PASS |
| 취소 후 두 fixture 파일 보존 | PASS |
| fixture 정리 | PASS — workspace runtime 파일 0건 |

## 5. 100k 실제 브라우저 성능·키보드 검증

Vite의 `tests/browser/gallery-harness.html?perf=1`을 실제 인앱 Chromium에서 실행했다.

| 지표 | 관측값 | 계약 | 판정 |
| --- | ---: | ---: | --- |
| 100k × 2 Gallery FPS | 60.6 | 55 이상 목표 | PASS |
| JS heap | 62.5 MiB | 관측·회귀 기준 | PASS |
| DOM | 측정 종료 264, 안정 상태 244 | 300 이하 | PASS |
| 렌더된 option | 44 | bounded virtual DOM | PASS |
| 양쪽 scrollTop | 5,799,241 / max 5,799,260 | 끝까지 실제 스크롤 | PASS |
| 콘솔 warning/error | 0 | 0 | PASS |
| `End` | `aria-posinset=100000`, setsize 100000 | offscreen focus | PASS |
| `Home` | `aria-posinset=1`, scrollTop 0 | offscreen focus | PASS |

Rust release의 공통 token 100,000개 최악 분포도 별도로 실행해 423.3833ms, `candidate_pairs=0`, `complete=false`와 `TOKEN_FREQUENCY_LIMIT` warning을 확인했다. 실제 디스크에 10만 파일을 만들지는 않았다.

## 6. 패키징 결과

`build.ps1 -Type all`은 `$PSScriptRoot`, `npm ci`, Cargo `--locked`, 정확한 산출물 assertion으로 성공했다.

| 산출물 | 크기 | SHA-256 |
| --- | ---: | --- |
| `output/MDI_Cleaner_Portable.exe` | 12,636,672 bytes | `1D5AE5AE68116A8B2FF7160C97C4467160112A42A54D9740157C0CB6BFC767F8` |
| `output/MDI_Cleaner_x64-setup.exe` | 2,910,482 bytes | `8022AAFC521A532670177442264B76337ED7FC175DDF6E8865CD4D2124D9EE34` |

portable은 실제 기동·UI Automation을 통과했다. 로컬 사용자 환경을 변경하는 NSIS silent install/uninstall은 실행하지 않았고, `.github/workflows/quality.yml`의 격리된 Windows `package-smoke` job에 non-zero gate로 추가했다. 해당 CI run 결과가 나오기 전에는 NSIS install/uninstall을 PASS로 간주하지 않는다.

## 7. 공급망·파일 무결성

- Windows target tree에 `bincode`, `gtk`, `glib`, `atk`, `gdk`가 없음을 확인했다. `unic-*` warning은 Tauri `urlpattern` 경로에 남아 있으며 `docs/security/dependency_advisories.md`의 2026-10-31 재검토 대상으로 기록했다.
- scan cache는 JSON+zstd schema v2, compressed 32MiB/decoded 64MiB, 64개/256MiB eviction과 atomic replace를 사용한다.
- thumbnail cache는 512개/256MiB와 atomic write/eviction을 사용한다.
- strict UTF-8, PowerShell AST, `git diff --check` 결과는 최종 문서 반영 후 다시 확인한다.

최종 확인 결과 strict UTF-8은 텍스트 119개 중 오류 0건, PowerShell AST는 스크립트 3개 중 오류 0건, `git diff --check`는 내용 오류 0건이었다. Git은 기존 Windows line-ending 정책에 따른 향후 LF→CRLF 변환 warning만 표시했다.

## 8. 미실행·잔여 증거

- 실제 외장 드라이브 unplug/replug와 I/O 도중 reparse 교체 race는 물리 장치·권한 전제가 없어 미실행이다. 같은 경로의 object identity 교체와 nested junction은 실행했다.
- 실제 두 job의 동시 UI conflict와 물리적 cross-volume source-delete failure 주입은 미실행이다. job/conflict correlation, cancel waiter, digest, partial 결과와 DnD modifier는 deterministic 테스트로 통과했다.
- NSIS 실제 설치·기동·제거는 로컬에서 미실행이며 CI 실행 증거가 필요하다.
- 실제 디스크 100k full-content hash scan은 미실행이다. 메모리 adversarial grouping과 실제 브라우저 100k×2 renderer는 통과했다.

## 9. fixture 정리

- 현재 실행이 만든 `tests/.runtime` 파일은 0건이다.
- 과거 중단 실행의 `%TEMP%\mdi-cleaner-*` 파일 5개(32,783바이트)는 삭제했다. shell 정책상 비어 있는 디렉터리 7개 자체는 남았지만 파일·사용 용량은 0이다.
- 프로젝트 실행 프로세스는 0개이며 `src-tauri/target` 빌드 캐시는 유지했다.

## 10. 추가 Request changes 수정

- 위조 가능한 archive marker 기반 startup/grant 자동 삭제를 폐기했다. marker fixture의 일반 폴더가 보존되는 Rust 테스트를 추가했다.
- verified delete batch 도중 다음 경로를 교체하는 fixture를 추가해 교체 파일 보존과 `STALE_FILE_IDENTITY`를 확인했다.
- 빈 파일 commit 직전 취소, 디렉터리 staging commit 직전 취소, cross-volume 원본 삭제 직전 취소를 추가했다.
- Icons drop surface, 검색 결과 drag, Preview 전역 semaphore, backend thumbnail 4개 gate, pane job 재연결, stale conflict 제거를 구현했다.
- 실제 디스크 100k full-content hash scan 전까지 FIN-F010은 환경 증거 대기다.

## 11. 7차 감사 수정 동일 실행 단위 — 2026-08-31 11:09 KST

- worktree 상태 식별 SHA-256: `CF5EA847E3FC38116088EB6B6B1E0676F1B75D1BDFE98DBD45F2ED0250A8E644`
- `npm test`: 44 passed, 0 failed
- Rust debug/release: 각각 48 passed, 0 failed, 0 ignored
- Vite: 161 modules, JS gzip 71.41 kB, CSS gzip 7.33 kB
- 100k logical keyboard: 5.3185ms, bundle JS/CSS 71,295/7,329 bytes로 budget 통과
- debug/release Clippy `-D warnings`, rustfmt, npm audit 0, RustSec vulnerability 0 / unmaintained 17 / unsound 3 통과 또는 triage
- strict UTF-8: 121개, 오류 0. PowerShell AST: 3개, 오류 0. `git diff --check`: 내용 오류 0

### 실제 Tauri 행동

- Icons↔Icons 동일 볼륨 포인터 DnD: operation badge 관측 3개, `source=false`, `target=true`, PASS
- 장기 copy 중 `Ctrl+T → Ctrl+W` 재마운트: progressbar replay, Cancel UI replay, 10MiB 대상 완료, PASS
- tab close 정책은 observable store에서 해당 탭의 file/archive job을 cancelling으로 전환하고 backend cancel command를 호출한다.

### 실제 디스크 100k

- fixture: NTFS 파일 100,000개, 각 1 byte, 공통 token 이름 분포
- 생성: 65.570초
- release full-content scan: **17.266초**
- peak working set: **445.9 MiB**
- CLI JSON: 71,801,730 bytes, exit 0
- fixture/output 정리: PASS

### 현 source 패키지

| 산출물 | 크기 | SHA-256 |
| --- | ---: | --- |
| `output/MDI_Cleaner_Portable.exe` | 12,582,400 bytes | `28E80F5051519EF3D77AFA3F8C9DBAD2C23A7FBE2ED74A3FE25454AC338E4AB6` |
| `output/MDI_Cleaner_x64-setup.exe` | 2,902,708 bytes | `F1747C8D59068560192CDD920DF05509E20F70E3D381D4A0BB70B535B62EB6D7` |

최종 NSIS artifact는 silent install exit 0 → 설치본 창 기동 → silent uninstall exit 0을 통과했고 registry와 설치 디렉터리가 제거됐다. 실제 실행에서 따옴표가 포함된 `InstallLocation`을 발견해 package-smoke script가 이를 trim하도록 수정했다.

### 남은 외부 증거

- verified delete 최종 preflight와 path 기반 recycle 호출 사이의 object 원자성은 미보장이다. 인간 보안 책임자 승인을 요청하며 그 전까지 HOLD다.
- 실제 외장 드라이브 unplug/replug와 동시 두-job physical cross-volume source-delete failure injection은 장치/CI 환경 증거가 남아 있다.

## 12. 8차 lifecycle·checked-in E2E 정본 run — 2026-08-31 12:38 KST

- worktree evidence: `5D470ABC557038B7BF58DA1F6C3ED597349168C1ECBAF42A468418405A7BF19D`
- 방법: `scripts/get-worktree-evidence-hash.ps1` — generated dirs와 self-referential execution log를 제외한 cached+untracked 파일 181개의 per-file SHA-256 manifest를 경로 정렬·LF join한 뒤 UTF-8 SHA-256
- Node: 47 passed, 0 failed
- Rust debug/release: 각각 48 passed, 0 failed, ignored 0
- Vite: 161 modules, JS gzip 71.91 kB, CSS gzip 7.33 kB
- 100k logical keyboard: 4.3558ms, JS/CSS gzip 71,914/7,329 bytes
- final Node: 47/47, Rust debug/release: 48/48, ignored 0, debug/release Clippy·rustfmt PASS
- strict UTF-8: 124개 오류 0, PowerShell AST: 체크인 스크립트 5개 오류 0, diff 내용 오류 0
- runtime fixture 0, 설치 registry entry 0, 실행 중 app process 0
- lifecycle unit: failed/cancel/terminal replay, 10,000 job churn 후 terminal 최대 64개, empty subscriber 0
- close contract: mouse ×, Ctrl+W, tab Delete가 `App.closeTab()` 하나를 사용하고 마지막 탭 close 거부 시 cancel event 없음

### 체크인 Tauri E2E

- script: `scripts/test-r8-lifecycle-e2e.ps1`
- debug app SHA-256: `8CBE454F85021CA4D502EB9061889CEEFAA24FB177020B72ED0EEFC109FA1134`
- Icons DnD: badge observed, source/target filesystem 결과 PASS
- job remount: progress replay, cancelling UI replay, 10MiB copy completion PASS
- job-owning tab Ctrl+W: target 없음, staging 0, cancel cleanup PASS
- artifact: `artifacts/tauri-e2e-r8/result.json`
- CI는 WinApp 사용 가능 시 UIA tree와 screenshot도 같은 artifact에 보존한다.

### 강화된 package smoke

- script: `scripts/test-package-smoke.ps1`
- expected version: `2.1.0-alpha.7`
- portable: 12,582,912 bytes, `F3ABF24B3E140BE611AA4760BBC4E5D4A40CDD9D99AEE9CA26661B873C67B6DF`
- NSIS: 2,905,417 bytes, `361A12E874114F25BA77287B60CC0C10CAA6066F72E2089C644D1FE003A4D3B3`
- installed exe: version `2.1.0-alpha.7`, 12,582,912 bytes, `442BDDA458CD7D17F998E282CF1550766BF378389573EED6266796B278CB4C65`
- exact 새 registry entry, install/start/uninstall exit 0, post-uninstall registry·install directory 부재 PASS
- artifact: `artifacts/package-smoke/result.json`

### 최신 HOLD

1. verified-delete final path rebinding 위험: 인간 보안 책임자 **승인하지 않음**, HOLD
2. 실제 외장 드라이브 unplug/replug identity race
3. 실제 동시 conflict와 physical cross-volume source-delete failure injection

100k 실제 scan과 NSIS cleanup은 더 이상 HOLD 조건이 아니다.

## 13. 9차 fail-closed close transaction 정본 run — 2026-08-31 14:34 KST

- worktree evidence: `DDDB147E2AEB8F305002EE5D77C1209C3C47AF909916C01EB2EBC244FDE8595F`, 184 entries
- Node: 50 passed, 0 failed
- Vite: 162 modules, JS gzip 73.16 kB, CSS gzip 7.37 kB
- Rust debug/release: 각각 48 passed, ignored 0; debug/release Clippy `-D warnings`, rustfmt PASS
- performance keyboard: 5.9703ms; npm vulnerability 0; RustSec vulnerability 0/unmaintained 17/unsound 3
- strict UTF-8: 127개 오류 0; PowerShell AST: 6개 오류 0; diff 내용 오류 0
- runtime fixture 0, 설치 entry 0, app process 0

### lifecycle

- checked-in wrapper: `scripts/test-r9-lifecycle-e2e.ps1`
- source-built debug app SHA-256: `13736B9CF2A057D5EB0BE79ADEDB527C6165CB7BD476C59A0DFB1FEC8221ABC8`
- session: `session-20260831-145625-708`
- pass-1/pass-2/pass-3: 동일 SHA, Icons DnD·remount replay·job-owning Ctrl+W cancelled terminal/target 없음/staging 0 PASS
- cancel-failure: `INJECTED_CANCEL_FAILURE`, non-zero, fresh failed artifact, tab 유지와 background completion 확인
- summary: `artifacts/tauri-e2e-r9/session-20260831-145625-708/summary.json`
- run 시작 즉시 `running` artifact를 쓰고 catch/finally에서 status, stage, error, app SHA를 갱신한다.

### package positive/failure

- portable: 12,583,936 bytes, `D7B6E3F7016A745D7CDDE580BF4CAC8B0C7FEB32E3357045FED1286095B430D9`
- NSIS: 2,904,689 bytes, `A737BF71B4C05229F85F91C0A023448F4E0C0D8CED5AE138FBD8149B4A413510`
- installed exe: `B895C4E43150C36DF4894C65300EAE2421AB79010CFED572496DB254AE63D780`
- positive: install/start/uninstall exit 0, registry/directory removed
- injected failure after install: non-zero, `expectedFailureObserved=true`, outer finally uninstall, registry/directory removed
- artifacts: `artifacts/package-smoke-r9-final/result.json`, `artifacts/package-smoke-r9-final-failure/result.json`

### 보안 상태

- tab-close cancel failure는 승인하지 않으며 fail-closed transaction으로 해소했다.
- verified-delete final path rebinding은 인간 보안 책임자 Not Approved, release HOLD 유지.

## 14. 10차 concurrent tab-close 정본 run — 2026-08-31 16:28 KST

- worktree evidence: `FDC5706F7B69A03B464DD19CCF9A2E265F065AAE615EE3E8C261E24FD50B13FC`, 186 entries
- Node: 52 passed, 0 failed
- Vite/Tauri frontend: 163 modules, JS gzip 73.79 kB, CSS gzip 7.39 kB
- Rust debug/release: 각각 48 passed, 0 failed, ignored 0
- debug/release Clippy `-D warnings`, rustfmt, cargo check PASS
- performance keyboard: 5.6152ms; bundle JS/CSS gzip 73,793/7,392 bytes
- npm vulnerability 0; install-script 미검토 0
- RustSec vulnerability 0, 기존 triage warning 20
- 중단 진단 fixture 562,725,349 bytes는 검증된 단일 경로를 Windows 휴지통으로 이동했고, 최종 runtime fixture 0·app process 0·설치 entry 0

### R10 lifecycle barrier

- wrapper: `scripts/test-r9-lifecycle-e2e.ps1` (R10 barrier assertion 포함)
- source-built debug app SHA-256: `28AD7D0B394EA892B92B3E8A74BA2BFC7B185A9A82F3C08A3F95D4219F6B9096`
- session: `session-20260831-162506-883`
- pass-1/pass-2/pass-3: 동일 SHA, 각각 `count=1; active=<remaining tab>; valid=true; reserved=0`
- 입력: 실제 mouse ×, tab Delete, UI Automation Invoke(programmatic activation)
- filesystem postcondition: target 없음, staging 0, app process 생존
- cancel-failure: `INJECTED_CANCEL_FAILURE`, non-zero, tab 유지와 background completion 확인
- summary: `artifacts/tauri-e2e-r10/session-20260831-162506-883/summary.json`
- summary SHA-256: `76951BD50000B79BBBCC794987656A23292FDE331E94FFBCE40B2D8184F5A469`
- negative artifact SHA-256: `8BC555E3027151201BE9678282F7D604A89843E994D5E6599067340926CE42E2`

### 최신 HOLD

1. verified-delete final path rebinding 인간 보안 책임자 미승인
2. 실제 외장 드라이브 unplug/replug identity race
3. 실제 동시 conflict와 physical cross-volume source-delete failure injection

## 15. 11차 deterministic lifecycle·grant isolation 정본 run — 2026-08-31 17:23 KST

- worktree evidence: `C592B389469F69627690263CE6D8376854DB818FBF03A2E6E8112F55BC9050BF`, 189 entries
- current Tauri debug app SHA-256: `6906489C31883D0326D20A64D469E1476D57C0AFC3F02B73DCDB32A278919843`
- runtime cleanup: `tests/.runtime` recursive file 0, bytes 0, app process 0
- 정리 대상: `tests/.runtime/r10-readiness-diagnose`, 141 files / 9,994,891 bytes, Windows 휴지통 이동
- Node: 52 passed, 0 failed
- Rust debug 최초 전체 실행/release: 각각 50 passed, 0 failed, ignored 0
- Vite: 163 modules, JS/CSS gzip 73,857/7,392 bytes
- performance keyboard: 3.3972ms
- cargo check, debug/release Clippy `-D warnings`, rustfmt PASS
- npm vulnerability 0, install-script 미검토 0
- RustSec vulnerability 0, 기존 triage warning 20
- strict UTF-8: 128개 오류 0, PowerShell AST: 7개 오류 0, diff 내용 오류 0

### concurrent E2E 3 session×3 pass

- wrapper: `scripts/test-r11-concurrent-e2e.ps1`
- batch: `artifacts/tauri-e2e-r11/batch-20260831-172041-965`
- sessions: 3, passes/session: 3, total: 9/9 PASS
- 동일 app SHA: 9/9 일치, 실행 중 binary hash 변경 0
- 입력 artifact: 27/27 requested·accepted·reserved·committed, error 0
- Delete exact focus: 9/9
- pass duration: min 14,976ms, max 18,650ms, mean 16,014ms
- batch duration: 144,663ms
- batch summary SHA-256: `56D97AB47481CF4EDA7BD538A6638E30D066CB11266F9D1749FDC085FF3E9DC6`
- session summary SHA-256: session-1 `51454E7A57A5443CF154E82315D04BCC563B73C1D4B82FB771E0D45191EBCDAB`, session-2 `6D91C45E2B9921A1394913FADBAF59E69681778362523AA015B8CCD39E4CB015`, session-3 `122859888FF231341726487A9E7FF0B9AF54AC853A56AE5A5E0B9170C95B87FE`
- App lifecycle state가 count/active/valid/reservation/commit의 정본이다. Windows UIA final tab snapshot은 늦을 수 있어 artifact에 `uia.synchronized` 관측값으로 분리하고 입력 focus/Invoke 경계에서만 gate로 사용한다.

### Rust session-grant high-risk stability

- script: `scripts/test-r11-grant-stability.ps1`
- run: `run-20260831-172320-092`
- high-risk tests: 8, `--test-threads=8`, iterations 100, 외부 parallelism 4
- first attempt PASS, completed iterations 100/100, total test executions 800/800, failures 0
- iteration duration: min 119ms, max 323ms, mean 160.64ms
- total duration: 6,551ms
- test executable SHA-256: `6A8B27A287FE2AC3D58A496BD5C6C14D8991D49A7E3291AD6BE432B0682A6185`
- latest artifact SHA-256: `352A487749635E539647B860CBC790BCFF5D707D5B4F96B73A44C9410529FE12`

### formal HOLD 재대조

1. verified-delete final path rebinding 인간 보안 책임자 미승인
2. 실제 외장 드라이브 unplug/replug identity race
3. 실제 동시 conflict와 physical cross-volume source-delete failure injection

## 16. 12차 tab focus·UIA convergence 정본 run — 2026-08-31 18:31 KST

- worktree evidence: `8C94977998A3F55AAB14561370D573B6AB849BDD18018300A60223C87999B88D`, 190 entries
- current Tauri debug app SHA-256: `818561F42D6E7A48E8AF2AD0630F2B3CDD104E3C6E444F3FCAC6C49F622F6B07`
- Node: 52 passed, 0 failed
- Rust debug/release: 각각 50 passed, 0 failed, ignored 0
- Vite: 163 modules, JS/CSS gzip 74,102/7,392 bytes
- performance keyboard: 4.6554ms
- cargo check, debug/release Clippy `-D warnings`, rustfmt PASS
- npm vulnerability 0, install-script 미검토 0, RustSec vulnerability 0·기존 warning 20
- strict UTF-8: 129개 오류 0, PowerShell AST: 7개 오류 0, diff 내용 오류 0
- runtime file/byte 0, app process 0
- E2E batch: `artifacts/tauri-e2e-r12/batch-20260831-182720-458`
- sessions 3, passes/session 3, total 9/9 PASS, 동일 binary 유지
- batch duration: 238,202ms
- focus convergence: 4 sources/pass, total 36/36 PASS
- App/UIA tab ID 집합 일치 36/36, SelectionItem active 일치 36/36, keyboard focus 일치 36/36
- internal ledger non-live Group: 36/36 (`Off` 또는 provider `NotSupported`)
- convergence duration: min 102ms, max 155ms, mean 127.5ms, budget 10,000ms
- batch summary SHA-256: `AE5D2214BF80434812ACBC8289A5B51F80958BAD418212BA6F38A8A604D025F4`
- session summary SHA-256: session-1 `0CDABF6E89A18E55CF6757EEC0D1C7E058EB0586F6FB690CEE60BCA83011683B`, session-2 `93E1520C6DEB8EAB6A1A8EF3D2C4FC11F04644B629EA4A04B83581836BECBC04`, session-3 `FC831DCC1FF2DB6E3AA454BA77AFE1B5665287C2A3F0F62158A491CD45FB12BD`

### source별 focus 결과

- mouse close-button → App focus source `mouse-x`
- tab Delete → App focus source `tab-delete`
- Ctrl+W → App focus source `ctrl-w`
- UIA Invoke → input transport `uia-programmatic-invoke`, WebView2 DOM projection/App focus source `mouse-x`
- 모든 source는 결과 active tab의 DOM ID, UIA TabItem ID, selected ID, focused automation ID가 일치했다.

### 유지 회귀

- Rust grant run: `artifacts/rust-grant-r12/latest.json`, `run-20260831-183632-464`
- first attempt PASS, iterations 100/100, total 800/800, failures 0, duration 3,146ms
- Rust artifact SHA-256: `71FAC74D72F4E3E2A164765B78B089C2DBDDA905FEA53CE26E7F28453DC28A70`

### formal HOLD

1. verified-delete final path rebinding 인간 보안 책임자 미승인
2. 실제 외장 드라이브 unplug/replug identity race
3. 실제 동시 conflict와 physical cross-volume source-delete failure injection

## 17. 13차 Security 승인·USB physical gate 정본 run — 2026-08-31 21:50 KST

- worktree evidence: `CED01D4C3584C3B510198347029AA161CCEB75F7CF9C5DF0DE7CE59095EDCE61`, 192 entries
- Node: 53 passed, 0 failed
- Rust default debug/release: 각각 50 passed, 0 failed, ignored 0
- Vite: 163 modules, JS/CSS gzip 74,102/7,392 bytes
- performance keyboard: 4.8429ms
- cargo check, debug/release Clippy `-D warnings`, physical-tests feature Clippy, rustfmt PASS
- npm vulnerability 0, install-script 미검토 0, RustSec vulnerability 0·기존 warning 20
- strict UTF-8: 131개 오류 0, PowerShell AST: 8개 오류 0, diff 내용 오류 0
- runtime file 0, D: `MDI_Cleaner_R13_*` fixture 0, app process 0

### verified-delete 인간 보안 승인

- 책임자: 방은호 / 개발책임자 / 본인 명시 승인
- 승인 사유: 안정성 테스트
- 적용 범위: 디스크 내용의 파일 생성 및 삭제를 포함한 모든 동작 허용. verified-delete final path rebinding 잔여 위험 포함
- 만료일: 2026-08-31
- 재검토: 만료, verified-delete 구현 변경, filesystem/WebView 권한 scope 변경 중 가장 빠른 시점
- 기술적 한계: `FILE_ID_INFO`는 handle identity 비교를 제공하지만 `IFileOperation` recycle을 handle에 결합하지 않는다. `FILE_SHARE_DELETE`를 제외한 handle은 교체와 recycle을 함께 차단하므로 object pinning 완료를 주장하지 않고 인간 승인으로 처리했다.
- 공식 근거: Microsoft `FILE_ID_INFO`, `CreateFile`, `IFileOperation`, `IFileOperation::SetOperationFlags` 문서

### D: USB physical gates

- final run: `artifacts/physical-gates-r13/run-20260831-214520-502-31888/result.json`
- hardware: SanDisk Ultra, BusType USB, DriveType Removable, FAT32, non-system disk
- result/latest SHA-256: `F0898914768B1CF20E32AC5F40C9FE8E1713C097B7B384E88309FA1F2BC01E37`
- test output SHA-256: `8DF8164130DFD6C488D1F1C3D3CDAC3115A59B9A5C6062D3A771CFA9FB4E5808`
- external identity race: same path original/replace file ID 불일치, `SESSION_GRANT_IDENTITY_CHANGED`, PASS
- physical cross-volume failure: source volume `06096ec0`(C:) → target volume `09233250`(D:), source delete sharing error 32, source/target 보존, PASS
- simultaneous conflict: job A success, job B conflict, winner 1, target hash `b5fee8c08313766b0b6ba334425af935`, staging 0, PASS
- cleanup: USB/local fixture removed, USB free-space delta 0
- 중간 RED run `run-20260831-214308-984-29036`: FAT32에서 job A/B 모두 success를 재현했다. `MoveFileExW` flags 0 no-replace 수정 후 final run에서 단일 winner로 GREEN 전환했다.

### R12/R11 regression 유지

- Tauri batch: `artifacts/tauri-e2e-r13/batch-20260831-214622-433`
- app SHA-256: `2A4A9E8985604C622E97F60D13B3F7CAB07E2953DCF012ADCA217B659A290CCF`
- 3 sessions×3 passes 9/9, focus convergence 36/36
- batch summary SHA-256: `AFBE67A4AFFC679691B030067D091AFB69210B04029A35BC938B839A6AB129FE`
- Rust grant run: `artifacts/rust-grant-r13/latest.json`, `run-20260831-215117-717`
- first attempt PASS, iterations 100/100, total 800/800, artifact SHA-256 `41484893F26818005D6FE0BC31D72793345B2403CE89EB45B76D732068A0E0D2`

### 13차 HOLD 처리 상태

1. verified-delete: 인간 승인으로 해제 증거 확보. 단, 2026-08-31 이후 재승인 필요
2. 외장 drive identity race: D: physical PASS
3. simultaneous conflict/physical cross-volume failure: D: physical PASS

세 조건 모두 현재 실행 단위에서 처리됐다. 최종 release PASS는 13차 재감사 판정에 따른다.

## 18. 14차 tab-add determinism·current package 정본 run — 2026-08-31 23:16 KST

### R14-DBG-F001 — bounded tab-add App/UIA convergence

- 정본 outer artifact: `artifacts/tauri-e2e-r14/latest.json`
- run: `multibatch-20260831-225446-007`
- current source-built debug app SHA-256: `26B200594680B7AF54A61BB72F3CB26E9DF1E01D9930E8A69DD61DA3A51FE2E5`
- 실행 구조: independent batch 3개 × session 3개 × pass 3개, 총 27/27 PASS, attempt 1, retry 0
- tab-add projection: 81/81 PASS, 평균 122.2ms, 최대 215ms. 각 add는 expected/App/UIA count, App/UIA IDs, active/selected ID, lifecycle label, 요청 시각과 수렴 시간을 보존한다.
- close focus projection: 108/108 PASS, 최대 166ms
- batch duration: 263,424ms / 258,804ms / 257,239ms, outer 779,821ms
- child summary SHA-256: `217F9E3552DB74E1C6D78869DCC150DBA42E92B2378C2D083B1FAC0206B4D994`, `FE1885C2FEBFF3EF750F6317695C52FB8A563AC88855A002AE185613A3FC57B0`, `90F476B4AD874A20922EB4109FCC2824CB5B10EB0B41CFEF91DABBEAEEE4E270`
- outer latest SHA-256: `A79E95F9D2B50B3E7112856CA4F794438691273CFA9D3AE5D656EB274D533F73`
- 선행 1×1×1 행동 smoke도 첫 시도 PASS했으며 각 add 수렴은 198/118/180ms였다. 최종 판정에는 3×3×3 정본 run만 사용한다.

### R14-DBG-F002 — current source Portable/NSIS release chain

- 정본 artifact: `artifacts/release-r14-final-pass/latest.json`
- run: `release-20260831-231454-005`, status PASS
- build 전 worktree evidence: `6BD180C79B1D3178F840A490D93F5646CE0DEE63691D29C809A19BA55AF20D60`, 195 entries
- no-replace 구현 포함 `src-tauri/src/main.rs` SHA-256: `3B214A029D07760CD37796EEB1761108CD643B65DCA376A0F97E3FFAD4FAFDE3`
- build: `build.ps1 -Type all`, 시작 23:14:54 +09:00, 완료 23:16:15 +09:00, build log SHA-256 `2B8A7F04BF6B284ABA212728A9677EF814080A06E55487AAEE2AAAF3A1C231EF`
- Portable: 12,590,080 bytes, 생성 23:16:12 +09:00, SHA-256 `61BD1C54B0F68949180A0B06F0761ECE9D00229BC801542875EBB9F86EF97A04`
- NSIS: 2,906,366 bytes, 생성 23:16:12 +09:00, SHA-256 `13773BA9E38B8E201F697DB59F1800A73BB1A4F3E9C65AEEF08800EF8BB3A91E`
- installed exe: 12,590,080 bytes, SHA-256 `B3AAA75A1EFB9D6AE0235FDC21144366ABE97382DDDB165F7B2E6B5432A29149`
- 정상 smoke: portable start, silent install exit 0, installed app start, silent uninstall exit 0, registry removed, install directory removed
- 주입 실패 smoke: install 직후 `INJECTED_PACKAGE_FAILURE` 예상 실패, silent uninstall exit 0, registry removed, install directory removed
- 정본 latest SHA-256: `7F52FD115F4D692D318D71DF42DCB53B89742A447EF32E94C68A32B2FDAEABED`
- 복구 이력: 첫 run은 package smoke 절대경로 중복 결합을 설치 전 발견해 실패했고 resolver를 수정했다. 두 번째 run은 정상 package smoke가 실제 PASS·cleanup했으나 Portable/설치본 hash 동일성을 잘못 요구한 wrapper assertion으로 실패했다. NSIS bundle metadata로 두 독립 hash가 달라질 수 있어 크기·버전·기동·독립 hash 계약으로 교정한 뒤 세 번째 run을 build부터 재실행해 PASS했다. 실패 run도 삭제하지 않았다.

### R14-IMP-F001 및 승인 유효성

- 승인 대장 header/detail 모두 verified-delete `Accepted Risk`, 만료 2026-08-31로 일치한다.
- 승인 해석 만료 시각: 2026-08-31 23:59:59 +09:00
- 정본 Portable/NSIS 생성: 2026-08-31 23:16:12 +09:00, `approvalValidAtArtifactCreation=true`
- 승인은 위 고정 hash artifact에만 적용한다. 2026-09-01 이후 새 build/release에는 재승인 또는 filesystem object pinning이 필요하다.

### 전체 회귀·품질 gate

- Node: 55 passed, 0 failed
- Vite: 163 modules, JS/CSS gzip 74,102/7,392 bytes
- performance keyboard: 5.2727ms
- Rust default debug/release: 각각 50 passed, 0 failed, ignored 0
- cargo check, debug/release Clippy `-D warnings`, physical-tests feature Clippy, rustfmt PASS
- npm vulnerability 0, RustSec vulnerability 0·기존 warning 20
- package cleanup 후 uninstall entry 0, app process 0, install directory 없음
- Rust grant 유지 run: `artifacts/rust-grant-r14/latest.json`, `run-20260831-232423-501`, first attempt, 100/100 iterations, 800/800 executions, failure 0, 3,843ms, artifact SHA-256 `0955D6CDA39E6FCAEC8D942CCF7C05DD0463FCEBAC720E53368721B9061C89C3`
- tests runtime: file 0, bytes 0. 기존 빈 진단 디렉터리만 유지하며 build cache는 정리하지 않았다.
- strict UTF-8: 141개 오류 0, PowerShell AST: 11개 오류 0, `git diff --check`: 내용 오류 0(기존 LF→CRLF warning만 존재)
- final post-document worktree evidence: `1E11EDE200FF9A0492EC916D06FDF64649B6F3EA06495FBF9CCCD96DB33A8328`, 195 entries. package build 이후 변경은 이 18절·재감사 보고서·승인 대장·CHANGELOG의 증거 동기화이며 production Rust/Svelte source는 변경하지 않았다. package chain의 `main.rs` hash는 final source와 동일하다.

### 14차 재감사 요청

R14-DBG-F001, R14-DBG-F002, R14-IMP-F001을 coder 기준으로 처리했다. tab-add 3 independent batches는 retry 없이 통과했고, physical no-replace fix 이후 current source의 새 package와 install/start/uninstall 증거가 승인 유효기간 안에 생성됐다. 이 정본 artifact와 해시를 기준으로 14차 재감사를 요청한다.
