# D3D 통합 재감사 리포트 — 7차

- 감사일: 2026-08-31
- 프로젝트: MDI_Cleaner `2.1.0-alpha.7`
- 기준 문서: `spec.md`, `AI_AUDIT_DOC_STANDARD.md`, `docs/multi_audit/1/re_audit_report_1.md`
- 감사 유형: 수정 반영 재감사, 3-pass 통합
- 최종 판정: **HOLD / Request changes**

## 0. 감사 요약

archive marker 위조를 삭제 권한으로 사용하던 경로와 verified delete의 batch 선검증 실패 모드는 코드와 회귀 테스트에서 해소됐다. Gallery 공통 drop surface, 검색 결과 drag source, commit 직전 취소 checkpoint, frontend/backend thumbnail 동시성 상한도 구현에 연결돼 있다. Node 43건과 Rust debug/release 각 48건, 빌드·fmt·Clippy·감사 게이트는 모두 통과했다.

그러나 PASS 조건은 충족되지 않았다.

1. `spec.md`와 수정 재감사 보고서 일부는 여전히 marker 기반 startup recovery를 완료 계약으로 기록하지만 실제 recovery 함수는 의도적으로 no-op이다.
2. `pane-job-registry.js`는 owner별 job ID만 저장하는 비반응형 `Map`이다. FilePane 재마운트 시 ID는 읽지만 최신 진행/종료 상태를 재생하지 못하고, ScanView에는 복구 소비 경로가 없다. 작업이 종료돼도 새 뷰의 오버레이가 닫히지 않을 수 있다.
3. verified delete의 두 번째 identity+전체 hash 검증과 `trash::delete(path)` 사이에는 여전히 경로 교체 창이 있다. 수정된 회귀 테스트는 첫 항목 처리 중 두 번째 항목 교체만 검증한다.
4. 실제 Icons DnD, 장기 작업 중 view 전환/재마운트, 실제 디스크 100k full-content scan, 물리 장치 race와 NSIS 설치·기동·제거 증거가 없다.

따라서 Windows 11 파일 탐색기 전체 동등성은 입증되지 않았으며 프로젝트 문서도 이를 주장하지 않는다. 현재 판정은 범위를 제한한 Explorer baseline 구현의 품질 재감사 결과다.

### 재감사 매핑

| 수정 주장 | 대조 결과 | 상태 |
| --- | --- | --- |
| 사용자 쓰기 가능 archive marker 기반 자동 삭제 중단 | `recover_archive_staging()`이 0을 반환하고 marker fixture를 보존함 | **Verified** |
| verified delete batch 선검증 제거 | 항목별 이중 검증과 두 번째 항목 교체 회귀 테스트 존재 | **Verified — 잔여 원자성 위험 있음** |
| Gallery 공통 drop surface와 검색 결과 drag | 공통 `list-section`, `sourceFiles`, Gallery mouse callback 연결 확인 | **Partially Verified — 실제 DnD E2E 없음** |
| view 재마운트 job 복구 | FilePane은 ID만 복구, ScanView·진행/종료 replay 없음 | **Needs Fix** |
| commit 직전 취소 checkpoint | 빈 파일, 디렉터리 rename, cross-volume source delete 직전 검사 확인 | **Verified** |
| thumbnail 전역 동시성 4 | frontend semaphore와 backend `Mutex`/`Condvar` gate 확인 | **Verified** |
| FIN-F010 실제 디스크 100k | 문서가 환경 증거 대기로 복구됨 | **Hold** |

## 1. Audit Scope

### 프로젝트·기술 범위

- 경로: `C:/LocalDev/rust/MDI_Cleaner`
- 유형: Windows 11용 Tauri 2 + Rust backend + Svelte 5 단일 WebView 파일 관리자
- 핵심 범위: 파일 탐색·선택·단축키·DnD·copy/move/delete/archive·장기 작업 수명·경로/identity·성능·패키징

### 확인한 문서

- `AGENTS.md`
- `AI_AUDIT_DOC_STANDARD.md`
- `AI_CODING_STANDARD.md`
- `AI_IMPLEMENTATION_DOC_STANDARD.md`
- `spec.md`
- `designs.md`
- `IMPLEMENTATION_SUMMARY.md`
- `README.md`
- `BUILD_GUIDE.md`
- `docs/multi_audit/1/final_audit_report_1.md`
- `docs/multi_audit/1/re_audit_report_1.md`
- `docs/multi_audit/1/re_audit_execution_log_1.md`
- `docs/security/accepted_risks.md`
- `docs/security/dependency_advisories.md`

### 확인한 구현·테스트·설정

- `src-tauri/src/main.rs`
- `src-tauri/src/engine/identity.rs`
- `src-tauri/src/engine/scanner.rs`
- `src/components/FilePane.svelte`
- `src/components/ScanView.svelte`
- `src/components/GalleryView.svelte`
- `src/components/FileOpProgress.svelte`
- `src/components/ConflictDialog.svelte`
- `src/components/PreviewPane.svelte`
- `src/lib/pane-job-registry.js`
- `src/lib/conflict-queue.js`
- `src/lib/drop-operation.js`
- `src/lib/async-semaphore.js`
- `tests/*.test.mjs`
- `scripts/test-tauri-e2e.ps1`
- `scripts/test-package-smoke.ps1`
- `.github/workflows/quality.yml`
- `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `build.ps1`

### 검사한 케이스와 명령

| 검증 | 결과 |
| --- | --- |
| `npm.cmd test` | PASS, 43/43 |
| `npm.cmd run build` | PASS, 160 modules, JS gzip 70.83 kB, CSS gzip 7.33 kB |
| `npm.cmd run test:performance` | PASS, 100k keyboard 4.194 ms, JS gzip 70,834 bytes, CSS gzip 7,329 bytes |
| `cargo test --locked --all-targets` | PASS, 48/48, ignored 0 |
| `cargo test --locked --release --all-targets` | PASS, 48/48, ignored 0 |
| `cargo check --locked --all-targets` | PASS |
| debug/release `cargo clippy --locked --all-targets -- -D warnings` | PASS / PASS |
| `cargo fmt --all -- --check` | PASS |
| `npm.cmd audit --audit-level=low` | PASS, 취약점 0 |
| `npm.cmd install-scripts ls` | PASS, 미검토 script 0 |
| `cargo audit --json` | 취약점 0, unmaintained 17, unsound 3 |
| strict UTF-8 | PASS, 121개 중 오류 0 |
| PowerShell AST | PASS, 3개 중 오류 0 |
| `git diff --check` | 내용 오류 0, 기존 LF→CRLF 경고만 존재 |
| `build.ps1 -Type all` | PASS, 현 소스 portable/NSIS 패키지 생성 |
| runtime fixture | 파일 0, 용량 0, build staging 0 |

Rust 명령을 저장소 루트에서 처음 호출한 시도는 루트 `Cargo.toml` 부재로 실패했다. 같은 명령을 `src-tauri`에서 재실행해 모두 통과했으므로 제품 실패로 계산하지 않았다.

### 현 소스 패키지 산출물

| 산출물 | 크기 | SHA-256 |
| --- | ---: | --- |
| `output/MDI_Cleaner_Portable.exe` | 12,581,888 bytes | `316268F3EDC87D70B85C85CAF6B22FFC6956EA8031E08C0C56E3D760F7A0E2C8` |
| `output/MDI_Cleaner_x64-setup.exe` | 2,901,984 bytes | `5C6F00B15DAC2E386EADFF623553B705F3D7A7A2044C1D10E26EC7D7D21B1ACE` |

## 2. Excluded Scope

- 실제 Icons/Gallery 마우스 DnD copy/move/modifier 행동 E2E
- 장기 copy/move/archive 도중 FilePane↔ScanView 전환, 탭 전환·재마운트 및 종료 event replay E2E
- 실제 두 job의 동시 conflict와 물리 또는 동등한 cross-volume source-delete failure injection
- 외장 드라이브 unplug/replug와 I/O 도중 object/reparse 교체 race
- 실제 디스크 100,000개 파일 full-content hash scan과 25초/메모리 상한 측정
- NSIS silent install → 설치본 기동 → uninstall CI 실행
- 생성된 portable/NSIS의 코드 서명·배포·업데이트 경로
- `node_modules`, `dist`, `src-tauri/target`, `.git`의 생성물·vendor 본문 검토

제외 항목은 미통과가 아니라 증거 부재다. 다만 현재 release gate에 명시된 항목이므로 전체 판정에는 HOLD로 반영한다.

## 3. Pass 1: Implementation Compliance Findings

### [R7-IMP-F001] archive crash recovery 계약이 no-op 구현과 충돌한다

- Pass: Implementation
- Pattern: Design Drift / Contradictory Authority
- Area: archive staging, `spec.md`, 재감사 보고서
- Severity: Major
- Status: Needs Documentation Recovery
- Summary: 최신 사용자 결정과 구현은 marker를 삭제 권한으로 사용하지 않지만, 상위 계약과 완료 표에는 marker 기반 startup/grant recovery가 계속 남아 있다.
- Evidence:
  - `src-tauri/src/main.rs:3246-3250`은 `recover_archive_staging()`에서 항상 `Ok(0)`을 반환한다.
  - `src-tauri/src/main.rs:4050-4067` 테스트는 marker가 있는 staging도 보존함을 확인한다.
  - `spec.md:949`는 자동 삭제 금지를 기록하지만 `spec.md:1055`는 startup/session grant 시 marker가 있는 고아 staging을 복구한다고 기록한다.
  - `spec.md:605`, `IMPLEMENTATION_SUMMARY.md:139`, `docs/multi_audit/1/re_audit_report_1.md:20`도 recovery 완료를 표현한다.
- Expected: 사용자 쓰기 가능 marker를 삭제 권한으로 사용하지 않는 최신 안전 정책이 모든 권위 문서와 상태 표에서 일관돼야 한다.
- Actual: 같은 `spec.md` 안에서도 자동 삭제 금지와 marker 고아 복구가 동시에 유효한 계약처럼 남아 있다.
- Impact: 후속 코더가 취약한 자동 삭제를 복구하거나, 감사자가 FIN-F006을 잘못 PASS 처리할 수 있다.
- Suggested Fix: no-auto-delete를 정본으로 확정하고 `spec.md`, summary, report, archive 테스트 이름을 동기화한다. marker를 진단 정보로 유지할지 제거할지 명시하고, 자동 정리가 필요하면 사용자 쓰기 marker가 아닌 앱 전용 보호 저장소의 journal/handle 기반 소유 증거를 별도 설계한다.
- Re-audit Method: 모든 archive recovery 표현을 검색해 단일 정책인지 확인하고, marker 위조·PID 재사용·crash residue 보존 fixture를 재실행한다.
- Owner: Architect / Coder
- Notes: 원 finding 연결 — FIN-F006 및 추가 archive-marker Critical.

### [R7-IMP-F002] Icons/Gallery에는 drop 가능 상태의 시각 피드백이 연결되지 않았다

- Pass: Implementation
- Pattern: Incomplete UI Consumer
- Area: Gallery DnD UX
- Severity: Minor
- Status: Needs Fix
- Summary: Gallery가 공통 drop hit surface와 mouse callback을 사용하므로 행동 경로는 연결됐지만, drag operation badge와 drop highlight는 Details/List 분기 안에서만 렌더링된다.
- Evidence:
  - `src/components/FilePane.svelte:1719-1732`는 Gallery를 공통 `list-section` 안에 렌더링한다.
  - `src/components/FilePane.svelte:1761-1773`의 `drop-zone-active`와 operation badge는 list 분기에만 존재한다.
  - 실제 Icons DnD E2E는 실행되지 않았다.
- Expected: 동일한 DnD 기능을 제공하는 Icons와 Details/List가 copy/move/unsupported modifier와 drop target 상태를 동등하게 표시해야 한다.
- Actual: Icons 모드에서는 드롭 처리가 가능해도 드롭 가능 여부와 작업 종류를 화면에서 확인할 수 없다.
- Impact: 사용자가 copy/move 의미를 확인하지 못한 채 파일 작업을 시작할 수 있어 조작 신뢰성이 낮아진다.
- Suggested Fix: highlight와 operation badge를 공통 `list-section`으로 올리거나 Gallery에 동등한 상태 prop을 제공한다.
- Re-audit Method: 실제 WebView에서 Icons/Details 각각 배경·폴더 target, Ctrl/Shift/Alt modifier, source=search result를 포인터 E2E로 검증한다.
- Owner: Coder
- Notes: 원 finding 연결 — Gallery DnD 추가 Major의 잔여 UX 항목.

## 4. Pass 2: Debug / Engineering Quality Findings

### [R7-DBG-F001] pane job registry가 진행·종료 상태를 재생하지 못한다

- Pass: Debug
- Pattern: Lifecycle Race / Incomplete State Store
- Area: 장기 file/archive job, view 재마운트
- Severity: Major
- Status: Needs Fix
- Summary: registry는 컴포넌트보다 오래 살지만 job ID만 저장한다. 최신 progress, terminal state, cancel state, subscriber가 없어 재마운트 후 종료를 결정적으로 반영할 수 없다.
- Evidence:
  - `src/lib/pane-job-registry.js:1-23`은 `Map<ownerKey, jobId>`와 `start/finish/active/size`만 제공한다.
  - `src/components/FilePane.svelte:1034-1043`은 mount 시 active ID를 한 번 읽고 overlay를 연다. registry가 비반응형이므로 원 컴포넌트의 `finish()`가 새 컴포넌트 overlay를 닫지 않는다.
  - `src/components/FileOpProgress.svelte:18-48`은 mount 이후 event만 수신하며 이전 진행이나 terminal event를 replay하지 않는다.
  - `src/components/ScanView.svelte`는 registry에 start/finish만 수행하고 mount 시 `active()`를 복구하는 경로가 없다.
  - 현재 Node 테스트는 중복 owner와 전역 8개 제한만 검증한다.
- Expected: 앱 수명 store가 owner, job 종류, ID, 최신 progress, terminal/cancel/error 상태를 소유하고 FilePane과 ScanView가 mount 시 snapshot을 재생받아 동일 UI를 복구해야 한다.
- Actual: FilePane은 ID만 복구하고 ScanView는 복구하지 않는다. 종료 event를 놓친 새 FilePane overlay는 stale 상태로 남을 수 있다.
- Impact: view 전환 후 진행률·취소 UI가 사라지거나, 반대로 완료 후 닫히지 않아 다음 작업을 방해할 수 있다.
- Suggested Fix: observable app-level job store를 만들고 backend event 수신을 컴포넌트 밖의 단일 listener에 둔다. owner/job/type/progress/terminal/error/cancel action을 저장하고 구독자에게 snapshot+후속 변경을 제공한다. tab close 정책도 취소 또는 background 유지 중 하나로 명시한다.
- Re-audit Method: 느린 fixture job에서 FilePane→ScanView→FilePane 전환, terminal event 중 unmount, cancellation 중 remount, tab close를 deterministic test와 실제 WebView E2E로 검증한다.
- Owner: Architect / Coder
- Notes: 원 finding 연결 — FIN-F011 Re-audit #2. 현 보고서의 “활성 job 복구” 완료 표현은 부분 구현이다.

### [R7-DBG-F002] 공식 실행 로그의 수치와 산출물 해시가 현 소스 증거와 다르다

- Pass: Debug
- Pattern: Evidence Drift
- Area: 실행 로그, 패키지 재현성
- Severity: Minor
- Status: Needs Documentation Recovery
- Summary: 사용자 제공 실행 로그는 테이블에서 Rust 48건을 기록한 직후 본문에서 46건이라고 하고, 현 빌드와 다른 bundle 수치 및 수정 전 패키지 해시를 기록한다.
- Evidence:
  - `re_audit_execution_log_1.md:20`은 Rust 48건, `:29`는 Rust 46건이라고 기록한다.
  - 기존 로그는 JS gzip 70.68 KiB, UTF-8 119개, 이전 output 해시를 기록한다.
  - 이번 재실행은 JS gzip 70.83 kB, UTF-8 121개, Rust 48/48이며 현 소스 패키지 해시는 이 보고서 1절과 같다.
- Expected: 완료 주장에 연결되는 명령, revision/worktree 상태, 수치, artifact hash가 동일 실행 단위를 가리켜야 한다.
- Actual: 실행 로그가 여러 시점의 결과를 혼합한다.
- Impact: 어떤 바이너리가 수정 코드를 포함하는지 추적하기 어렵고 재감사 증거의 신뢰도가 낮아진다.
- Suggested Fix: 실행 로그를 append-only run section으로 갱신하고 실행 시각, dirty worktree 식별값, 명령, 결과, 현재 artifact hash를 함께 기록한다. 이전 해시는 삭제하지 말고 superseded로 표시한다.
- Re-audit Method: clean 또는 식별 가능한 worktree에서 전체 gate와 package build를 한 번 실행하고 로그 수치·mtime·hash를 대조한다.
- Owner: Coder / Auditor
- Notes: 원 finding 연결 — FIN-F013 Re-audit #2.

## 5. Pass 3: Security Findings

### [R7-SEC-F001] 사용자 쓰기 marker 기반 archive 자동 삭제

- Pass: Security
- Pattern: Untrusted Authorization Marker
- Area: archive crash recovery
- Severity: Critical (원 finding)
- Status: Verified
- Summary: 사용자 쓰기 가능 marker를 근거로 한 재귀 삭제는 현재 실행되지 않는다.
- Evidence: `recover_archive_staging()`은 no-op이며 marker가 있는 staging도 남기는 회귀 테스트가 debug/release에서 통과했다.
- Expected: 공격자가 만들 수 있는 marker와 재사용 가능한 PID가 삭제 권한을 부여하지 않아야 한다.
- Actual: 현재 코드가 해당 조건을 충족한다.
- Impact: 원래의 임의 재귀 삭제 경로는 차단됐다.
- Suggested Fix: 이 원 finding에 대한 추가 코드 수정은 없다. R7-IMP-F001의 문서 동기화는 필요하다.
- Re-audit Method: marker 위조, PID 값 변경, 유사 staging 이름 모두 보존되는지 유지 테스트한다.
- Owner: Auditor
- Notes: 원 Critical의 특정 실패 모드는 해결됐다.

### [R7-SEC-F002] verified delete batch 선검증 TOCTOU

- Pass: Security
- Pattern: Batch Validation Race
- Area: exact duplicate delete
- Severity: Critical (원 finding)
- Status: Verified
- Summary: 전체 batch를 먼저 검증한 뒤 삭제하던 구조가 항목별 검증/처리로 바뀌어 첫 항목 처리 중 두 번째 경로가 교체되는 fixture를 거부한다.
- Evidence: `src-tauri/src/main.rs:1736-1749`, `:4180-4217`; Rust debug/release 각 48건 통과.
- Expected: 아직 처리하지 않은 항목의 과거 검증 결과를 신뢰하지 않아야 한다.
- Actual: 두 번째 항목은 처리 직전에 다시 검증돼 `STALE_FILE_IDENTITY`로 거부된다.
- Impact: 원 batch-window 실패 모드는 차단됐다.
- Suggested Fix: 원 finding에 대한 추가 수정은 없다. 마지막 검증 이후의 잔여 race는 R7-SEC-F003으로 분리한다.
- Re-audit Method: batch의 첫·중간·마지막 항목을 교체하는 fixture를 유지한다.
- Owner: Auditor
- Notes: 원 Critical의 특정 실패 모드는 해결됐다.

### [R7-SEC-F003] 마지막 검증과 경로 기반 휴지통 호출이 동일 객체에 원자적으로 결합되지 않는다

- Pass: Security
- Pattern: Residual TOCTOU / Path Rebinding
- Area: destructive file operation
- Severity: Major
- Status: Hold
- Summary: identity와 전체 hash를 두 번 읽지만 마지막 검증이 끝난 뒤 `trash::delete(path)`를 호출한다. 이 사이 경로가 다른 객체로 교체돼도 호출 대상은 path 문자열이다.
- Evidence:
  - `src-tauri/src/main.rs:1744-1749`에서 두 번째 검증 후 별도 callback을 호출한다.
  - 실제 command callback은 `src-tauri/src/main.rs:1765-1768`의 `trash::delete(path)`다.
  - 현재 회귀 테스트는 callback 진입 뒤 동일 항목을 교체하는 경우나 고빈도 swap race를 검증하지 않는다.
- Expected: 제품이 “검증된 동일 객체만 휴지통 이동”을 hard boundary로 약속한다면 검증 객체와 삭제 객체가 동일하다는 OS 수준 증거 또는 명시적으로 제한된 보장 범위가 필요하다.
- Actual: 항목 간 race는 닫혔지만 검증→path operation race는 남아 있다.
- Impact: 동시 rename/swap 또는 장치 재연결 타이밍에서 사용자가 확인하지 않은 객체가 휴지통 이동 대상이 될 가능성을 배제하지 못한다.
- Suggested Fix: Windows object/handle/PIDL 기반으로 검증과 recycle operation을 결합할 수 있는지 설계 검증한다. 불가능하면 aggressive same-path swap harness로 실제 동작을 측정하고, Explorer-equivalent best-effort 경계를 명세·UI·Accepted Risk에 명시한다. 실패 시에는 삭제하지 않는 fail-closed 정책을 유지한다.
- Re-audit Method: 두 번째 검증 직후 hook/barrier에서 동일 path를 반복 교체하는 deterministic harness와 실제 NTFS race test를 실행하고, 이동된 객체 identity를 확인한다.
- Owner: Architect / Security / Coder
- Notes: FIN-F001/FIN-F005의 안전 경계와 연결된다. 현재 open Critical로 승격하지는 않지만 PASS 전 해소 또는 명시적 위험 승인이 필요하다.

### [R7-SEC-F004] RustSec warning triage가 현재 Windows build tree를 완전히 설명하지 않는다

- Pass: Security
- Pattern: Incomplete Advisory Reachability Record
- Area: supply chain
- Severity: Minor
- Status: Needs Documentation Recovery
- Summary: 취약점은 0건이지만 17 unmaintained와 3 unsound warning이 있다. 보안 문서는 GUI target 부재와 `unic-*`를 설명하지만 Windows build tree에 존재하는 `rand 0.7.3`, `rand 0.8.5`, `fxhash 0.2.1`을 명시적으로 분류하지 않는다.
- Evidence:
  - `cargo audit --json`: vulnerability 0, unmaintained 17, unsound 3.
  - `RUSTSEC-2026-0097`은 rand 0.7.3/0.8.5 두 경로에 보고된다.
  - Windows target tree에서 GTK/GLib는 없지만 rand는 PHF/Tauri utility build/codegen 경로에, fxhash와 `unic-*`는 Tauri utility 경로에 존재한다.
  - `docs/security/dependency_advisories.md`의 owner와 2026-10-31 기한은 유효하지만 위 경로별 reachability 판단은 없다.
- Expected: 각 warning 또는 정확한 동질 그룹에 runtime/build-time reachability, 결정, owner, 만료 조건이 있어야 한다.
- Actual: “Windows target에 없는 GUI/build transitive warning”이라는 넓은 분류가 실제 Windows build tree의 unsound warning을 구분하지 못한다.
- Impact: 새로운 advisory가 기존 generic 예외에 묻힐 수 있다.
- Suggested Fix: advisory ID별 또는 패키지/경로별로 runtime 미포함과 build-time 실행 가능성을 분리하고 upstream upgrade/feature 축소 가능성을 기록한다. CI에는 Windows target tree 요약을 증거로 보존한다.
- Re-audit Method: 최신 advisory DB로 `cargo audit --json`과 Windows target reverse tree를 다시 생성해 모든 20건이 triage 표에 매핑되는지 확인한다.
- Owner: Security / Coder
- Notes: 원 finding 연결 — FIN-F014 Re-audit #2. 취약점 0이므로 이 항목만으로 release를 차단하지는 않는다.

## 6. Cross-Pass Conflicts

### [R7-XPF-F001] archive 보안 결정과 완료 문서가 반대 결론을 낸다

- Pass: Cross-Pass
- Pattern: Security-to-Documentation Drift
- Area: archive recovery
- Severity: Major
- Status: Needs Documentation Recovery
- Summary: 보안 구현은 자동 삭제 금지인데 Implementation 권위 문서는 marker recovery 완료를 약속한다.
- Evidence: R7-IMP-F001, R7-SEC-F001.
- Expected: 보안 hard boundary와 제품 계약이 같은 문장을 말해야 한다.
- Actual: 코드만 안전한 방향으로 바뀌고 일부 문서가 뒤따르지 않았다.
- Impact: 취약 경로의 재도입 위험.
- Suggested Fix: R7-IMP-F001과 동일.
- Re-audit Method: source/spec/report 양방향 검색.
- Owner: Architect / Coder
- Notes: Gate Impact — HOLD.

### [R7-XPF-F002] job 수명 완료 주장과 실제 상태 소유 모델이 다르다

- Pass: Cross-Pass
- Pattern: Completion Claim Without Terminal Consumer
- Area: FIN-F011, 장기 작업 UX
- Severity: Major
- Status: Needs Fix
- Summary: 문서는 app-lifetime store와 UI 재연결을 완료로 기록하지만 구현은 ID registry와 component-local event listener에 머문다.
- Evidence: `spec.md:949`, `designs.md:421`, `re_audit_report_1.md:56` 대 `pane-job-registry.js`, `FileOpProgress.svelte`, `ScanView.svelte`.
- Expected: 완료 문서와 실제 상태 전이가 일치해야 한다.
- Actual: 생성·ID 복구만 있고 terminal replay/consumer가 없다.
- Impact: 자동 테스트가 green이어도 view 전환 실제 행동은 실패할 수 있다.
- Suggested Fix: R7-DBG-F001과 동일.
- Re-audit Method: store unit test + actual view-switch E2E.
- Owner: Architect / Coder
- Notes: Gate Impact — HOLD.

## 7. Required Fixes Before PASS

1. R7-IMP-F001: archive no-auto-delete 정책으로 모든 계약·요약·상태 표를 동기화한다.
2. R7-DBG-F001: progress와 terminal 상태를 소유·replay하는 observable app-level job store를 FilePane/ScanView에 공통 적용한다.
3. R7-SEC-F003: verified delete의 최종 path rebinding 경계를 해소하거나 정확한 보장 한계와 Accepted Risk를 승인한다.
4. R7-IMP-F002: Icons DnD 상태 피드백을 공통화하고 실제 WebView DnD E2E를 통과한다.
5. R7-DBG-F002와 R7-SEC-F004: 현 실행 단위의 수치·hash와 advisory reachability를 문서에 복구한다.
6. 실제 동시 conflict/cross-volume source-delete failure, 외장 드라이브 identity race, 실제 디스크 100k full hash, NSIS 설치·기동·제거 CI를 통과한다.

## 8. Accepted Risks

- `docs/security/accepted_risks.md`의 AR-001은 session grant 보상 통제, 역할 기반 owner, 2026-11-18 재검토 기한이 있는 기존 승인 위험으로 유지한다.
- R7-SEC-F003과 R7-SEC-F004는 이번 감사에서 새 Accepted Risk로 승인하지 않았다.

## 9. Needs Spec Clarification

- verified delete가 보장해야 하는 수준을 확정해야 한다. “마지막 identity+hash preflight 후 Explorer와 같은 path 기반 휴지통 이동”이 제품 계약인지, “검증한 동일 filesystem object만 이동”이 hard boundary인지 명시가 필요하다. 후자라면 현 구현은 미충족이다.
- archive crash residue는 자동 정리하지 않는 정책이 최신 사용자 결정으로 보이므로 판정 자체는 가능하다. 다만 marker를 진단용으로 계속 남길지, 사용자에게 수동 정리 UX를 제공할지는 후속 계약에 기록해야 한다.

## 10. Re-audit Checklist

- [ ] `spec.md:605`, `:1055`, implementation summary, 수정 재감사 표가 no-auto-delete와 일치한다.
- [ ] marker 위조/PID 변경 fixture가 staging을 삭제하지 않는다.
- [ ] job store가 latest progress, terminal, error, cancellation snapshot을 저장·구독·replay한다.
- [ ] FilePane과 ScanView 양방향 전환 및 terminal-event-during-unmount 테스트가 통과한다.
- [ ] 탭 종료 시 장기 file/archive job 정책이 문서·코드·E2E에서 일치한다.
- [ ] verified delete final swap harness에서 다른 identity가 휴지통으로 이동하지 않는다.
- [ ] Icons/Details DnD copy/move/modifier/search-source E2E와 시각 피드백이 통과한다.
- [ ] 실제 두 job conflict, cross-volume source-delete failure, unplug/replug race가 통과한다.
- [ ] 실제 디스크 100k full-content scan이 25초/메모리 계약을 통과한다.
- [ ] NSIS install/start/uninstall CI artifact가 보존된다.
- [ ] 실행 로그의 test count, bundle 크기, UTF-8 count, artifact hash가 같은 run을 가리킨다.
- [ ] RustSec 20 warning 모두가 정확한 target/reachability triage에 매핑된다.
- [ ] Node/Rust debug/release/build/fmt/Clippy/audit/UTF-8/AST/diff gate가 재통과한다.

## 11. Final Decision

**HOLD / Request changes**

원 archive-marker Critical과 verified-delete batch Critical의 지적된 실패 모드는 해소됐다. 새 open Critical은 확인되지 않았다. 그러나 장기 job 재연결의 실제 상태 모델, verified delete 최종 원자성 경계, archive 계약 충돌이라는 Major가 남아 있고 필수 물리·실행 환경 증거도 미완료다. 자동 테스트 통과와 패키지 생성 성공만으로 파일 관리자 release의 동작 신뢰성과 안전성을 PASS로 판정할 수 없다.

## 12. Coder Handoff

`C:/LocalDev/rust/MDI_Cleaner/docs/audit/audit_report_7.md`를 기준으로 각 finding을 `spec.md`와 실제 source/test에 다시 대조한다. 먼저 archive no-auto-delete 계약을 문서 전체에 동기화하고, observable app-level job store와 FilePane/ScanView terminal replay를 구현한다. verified delete의 마지막 path rebinding 경계를 설계·검증한 뒤 Icons DnD와 잔여 물리/CI gate를 실행한다. 수정 후에는 동일 run의 명령·수치·artifact hash와 RustSec reachability 표를 갱신하고 재감사를 요청한다.
