# D3D 통합 재감사 리포트 — 3차

- 감사일: 2026-08-18
- 프로젝트: MDI Cleaner `2.1.0-alpha.7`
- 기준 리포트: `docs/audit/audit_report_2.md`
- 재감사 대상: 현재 작업 트리 전체
- 최종 판정: **HOLD**

## 0. 재감사 요약

2차 감사 이후 구현 품질은 크게 개선됐다. 압축 작업 ID·진행률·취소 명령, 파일·디렉터리 staging, blocking worker 격리, 썸네일 자원 제한과 가상 갤러리, 검색·미리보기 수명주기 식별자, 자동 테스트, Windows CI, RustSec 검사가 실제 코드와 설정에 추가됐다. 현재 소스로 debug 실행 파일을 다시 빌드한 뒤 Tauri WebView를 실행했으며, `get_system_paths`와 `list_directory` 결과가 실제 화면에 렌더링되는 것도 확인했다.

그러나 PASS 조건은 아직 충족하지 못했다. 압축 사전 용량 순회와 스캔 파일 수집은 취소 신호를 확인하지 않고, archive 진행 이벤트는 64KiB마다 무제한 발행된다. 재귀 복사·압축은 하위 파일 symlink를 따라갈 수 있고, UNC long path 변환은 Windows 공식 형식과 다르다. Phase 4 다국어와 Phase 4E 범위 문서도 여전히 실제 구현과 충돌한다. 자동 테스트 20건 중 프런트 테스트 대부분은 소스 문자열 검증이어서 원 finding의 런타임 실패 모드를 직접 증명하지 못한다.

### Finding 집계

| Pass | Major | Minor |
|---|---:|---:|
| Implementation Compliance | 3 | 1 |
| Debug / Engineering Quality | 3 | 1 |
| Security | 3 | 1 |
| 합계 | 9 | 3 |

Critical finding은 확인되지 않았다. Major 9건과 미완료 Phase gate가 있어 `HOLD`를 유지한다.

## 1. 감사 범위

### 1.1 확인한 주요 산출물

- `docs/audit/audit_report_2.md`
- `docs/audit/audit_remediation_plan_2.md`
- `spec.md`, `designs.md`, `DESIGN_DECISIONS.md`, `IMPLEMENTATION_SUMMARY.md`
- `README.md`, `CHANGELOG.md`, `BUILD_GUIDE.md`, `audit_roadmap.md`
- `src-tauri/src/main.rs`, `src-tauri/src/engine/*`
- `src/App.svelte`, `src/components/*`, `src/lib/*`
- `tests/project-contracts.test.mjs`
- `.github/workflows/quality.yml`
- npm/Cargo/Tauri 매니페스트와 잠금 파일

### 1.2 재감사한 핵심 케이스

- 2차 finding 16건의 코드·문서·검증 증거
- archive job ID, 진행률, 취소, staging, 자원 제한
- 복사·이동의 원자적 확정과 실패 정리
- 검색 탭 수명주기와 미리보기 generation guard
- 썸네일 키·디코딩 한도·가상 갤러리·동시성 제한
- IPC 경로 검증, reparse/symlink, UNC long path
- 다국어 키 집합과 실제 영어 UI
- 현재 빌드의 Tauri WebView 기본 IPC
- 프런트 빌드·테스트, Rust 빌드·테스트·린트·포맷
- npm audit, cargo-audit 최신 DB 결과

## 2. 실행 검증 결과

| 명령/검증 | 결과 |
|---|---|
| `npm.cmd test` | PASS, 10 passed |
| `npm.cmd run build` | PASS, JS gzip 56.75 kB, CSS gzip 7.05 kB |
| `cargo test --manifest-path src-tauri/Cargo.toml` | PASS, 10 passed |
| `cargo check --manifest-path src-tauri/Cargo.toml` | PASS |
| `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` | PASS |
| `cargo build --manifest-path src-tauri/Cargo.toml` | PASS, 현재 debug 실행 파일 재생성 |
| `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` | FAIL, 프로젝트 Rust 파일 포맷 drift |
| `npm.cmd audit --json` | PASS, 취약점 0건 |
| `cargo audit --file src-tauri/Cargo.lock` | 취약점 0건, warning 22건 |
| UTF-8 strict decode | PASS |
| `git diff --check` | PASS |
| 현재 debug Tauri WebView | PASS, Home 목록 17개 항목 렌더링 확인 |
| 일반 브라우저 앱 콘솔 | 앱 출처 error/warning 0건; 확장 프로그램 warning은 제외 |

## 3. 확인된 해소 항목

| 이전 Finding | 재감사 결과 | 증거 |
|---|---|---|
| IMP-F005 버전 동기화 | Verified | npm/Cargo/Tauri/lockfile 자동 테스트 통과 |
| IMP-F006 커맨드 문서 | Verified | handler 25개, main permission/프런트 호출 23개 일치 |
| DBG-F007 clippy | Verified | 동일 `-D warnings` 명령 통과 |
| SEC-F003 RustSec 실행 부재 | Verified | cargo-audit 실행 및 최신 DB 1,216건 대조 |
| DBG-F001 blocking worker | Partially Verified | 스캔·검색·목록·속성·텍스트·썸네일·archive worker 격리 확인 |
| DBG-F002 staging | Partially Verified | 파일 취소 Rust 테스트와 디렉터리 staging 코드 확인 |
| DBG-F003 preview race | Partially Verified | generation/path guard 구현, 실제 느린 A/빠른 B fixture 미실행 |
| IMP-F003 검색 세션 | Partially Verified | 실행 ID·Promise·진행 상태 저장, 실제 탭 왕복 E2E 미실행 |
| DBG-F004 가상 갤러리 | Partially Verified | 10만 항목 범위 테스트 통과, 실제 fps·메모리 미측정 |
| DBG-F006 Portable | Partially Verified | raw exe 계약과 `--no-bundle` 동기화, 전체 배포 스크립트 미실행 |

## 4. Pass 1 — Implementation Compliance Findings

### [R3-IMP-F001] Phase 4 사용자 문자열이 여전히 완전한 5개 언어 경계를 사용하지 않음

- Pass: Implementation
- Severity: Major
- Status: Needs Fix
- Related: `IMP-F004`
- Evidence:
  - `src/components/FolderTree.svelte:53-59`, `199`, `230`, `248`, `285`, `368-398`, `417`
  - `src/components/FilePane.svelte:259`, `428-433`, `684-721`, `762`, `773-777`, `813-818`, `930-1118`
  - `src/components/PropertiesDialog.svelte:132-229`
  - `src/components/ConflictDialog.svelte:70-109`
  - 현재 영어 Tauri UI에서 Quick access 버튼 설명이 한국어로 노출됨
- Expected: 모든 사용자 노출 문자열과 접근성 이름이 `t(key)`를 통해 다섯 로케일에서 제공된다.
- Actual: 사전 키 집합 자체는 일치하지만 다수 토스트·다이얼로그·Quick access·ScanView 문자열이 한국어로 하드코딩돼 있다.
- Impact: 영어·일본어·중국어 UI가 혼합 언어로 표시된다. 기존 정적 테스트는 Phase 4F 일부 문자열만 검사한다.
- Suggested Fix: 사용자 노출 문자열 전체를 AST/템플릿 기준으로 인벤토리화하고 다섯 로케일 DOM 스냅샷을 추가한다.
- Re-audit Method: 다섯 언어 각각에서 주요 화면·오류·대화상자 DOM 텍스트와 접근성 이름을 비교한다.

### [R3-IMP-F002] Phase 4E 마스터 스펙이 축소된 구현 범위와 충돌함

- Pass: Implementation
- Severity: Major
- Status: Needs Documentation Recovery / Needs Fix
- Related: `IMP-F002`
- Evidence:
  - `spec.md:557`은 유사도 그룹 비교 화면을 Phase 4E 필수 산출물로 유지한다.
  - `spec.md:653`은 썸네일 생성을 작업 ID 기준 취소 대상으로 유지한다.
  - `IMPLEMENTATION_SUMMARY.md:119`, `124`는 유사도 연동과 `thumbnailJobId`를 요구한다.
  - `docs/audit/audit_remediation_plan_2.md:61`은 유사도 연동을 Phase 4E 범위에서 제외한다.
  - 실제 `GalleryView.svelte`와 `get_thumbnail`에는 유사도 비교 UI와 thumbnail job 취소 계약이 없다.
- Expected: 최신 사용자 요구를 반영한 `spec.md`가 실제 완료 범위와 동일해야 한다.
- Actual: 하위 remediation 문서가 범위를 축소했지만 상위 Source of Truth는 변경되지 않았다.
- Impact: Phase 4E를 완료로 판정할 authority가 서로 충돌한다.
- Suggested Fix: 유사도 연동·thumbnail 취소를 구현하거나 `spec.md`, designs, README, implementation summary에서 명시적으로 후속 Phase로 이관한다.
- Re-audit Method: Phase 4E 산출물 표와 실제 UI/API/테스트의 양방향 diff를 수행한다.

### [R3-IMP-F003] 압축 입력 자원 제한 문서가 실제 compress 경로에서 강제되지 않음

- Pass: Implementation
- Severity: Major
- Status: Needs Fix
- Related: `IMP-F001`, `SEC-F001`
- Evidence:
  - `docs/audit/audit_remediation_plan_2.md:51`은 압축 입력 파일 20GiB 제한을 확정한다.
  - `src-tauri/src/main.rs:2282-2291`의 `MAX_ARCHIVE_INPUT_BYTES`는 ZIP 해제 입력 컨테이너에만 사용된다.
  - `src-tauri/src/main.rs:2495-2525`의 compress 경로는 source 크기·항목 수·총 크기 상한을 검사하지 않는다.
- Expected: 압축 입력도 동결된 파일 크기·항목 수·총량 예산을 강제한다.
- Actual: 임의 크기 입력 트리를 끝까지 사전 순회하고 압축할 수 있다.
- Impact: 완료 문서가 과대 주장되고, 대규모 입력에서 작업 시간·디스크·이벤트 부하를 제한하지 못한다.
- Suggested Fix: 취소 가능한 metadata 수집 단계에서 파일/항목/총량 한도를 강제하고 별도 boundary test를 추가한다.
- Re-audit Method: 한도 경계와 초과 sparse fixture가 압축 시작 전에 안전 실패하는지 확인한다.

### [R3-IMP-F004] 텍스트 미리보기 백엔드 동작과 구현 요약이 불일치함

- Pass: Implementation
- Severity: Minor
- Status: Needs Documentation Recovery
- Evidence:
  - `IMPLEMENTATION_SUMMARY.md:232`는 10MB 초과 시 `Err("FILE_TOO_LARGE")`를 반환한다고 주장한다.
  - `src-tauri/src/main.rs:2131-2142`는 파일 크기를 검사하지 않고 요청 길이를 최대 10MiB로 잘라 읽는다.
- Expected: 문서와 실제 API의 oversized-file 동작이 동일해야 한다.
- Actual: UI는 목록 메타데이터로 차단하지만 backend API는 prefix를 반환한다.
- Suggested Fix: backend에서 크기 초과 오류를 강제하거나 문서를 “최대 길이 prefix 읽기”로 수정한다.
- Re-audit Method: 10MiB±1 byte fixture로 API 결과를 검증한다.

## 5. Pass 2 — Debug / Engineering Quality Findings

### [R3-DBG-F001] 스캔 수집과 archive 사전 용량 순회가 취소 불가능함

- Pass: Debug
- Severity: Major
- Status: Needs Fix
- Related: `DBG-F001`, `IMP-F001`
- Evidence:
  - `src-tauri/src/engine/scanner.rs:138-145`, `187`의 `collect_paths`는 수집 완료 전 `scanId` 취소를 확인하지 않는다.
  - `src-tauri/src/main.rs:943-974`, `2495`의 `count_total_bytes`는 `archiveJobId`를 받거나 취소를 확인하지 않는다.
  - 첫 archive progress event도 사전 순회 완료 후 `src-tauri/src/main.rs:2497`에서 발행된다.
- Expected: 대량 파일 수집·stat 단계부터 작업 ID 취소가 전파된다.
- Actual: 사용자가 취소해도 전체 파일 열거·용량 계산이 끝날 때까지 worker가 계속 실행된다.
- Impact: 대량/네트워크 경로에서 취소 응답이 장시간 지연될 수 있어 Roadmap 위험 게이트를 통과하지 못한다.
- Suggested Fix: 취소 callback을 collect/count 재귀에 전달하고 배치별 진행률을 발행한다.
- Re-audit Method: 대량 fixture에서 수집 단계 취소 p95 지연과 worker 반환을 측정한다.

### [R3-DBG-F002] archive 진행 이벤트가 64KiB마다 무제한 발행됨

- Pass: Debug
- Severity: Major
- Status: Needs Fix
- Area: 성능 / 이벤트 backpressure
- Evidence: `src-tauri/src/main.rs:2448-2470`, `2628-2651`
- Expected: 진행률 이벤트는 시간 또는 바이트 임계값으로 throttle되고 최종 상태만 반드시 전달된다.
- Actual: 압축·해제 모두 매 64KiB 청크마다 WebView event를 emit한다.
- Impact: 허용된 20GiB 단일 항목은 약 327,680개, 100GiB 총 해제는 약 1,638,400개의 이벤트를 만들 수 있다. UI 및 IPC 직렬화 부하가 파일 I/O보다 큰 병목이 될 수 있다.
- Suggested Fix: copy/move와 동일하게 100~250ms throttle을 적용하고 done event는 별도 보장한다.
- Re-audit Method: 대용량 fixture에서 발생 이벤트 수·main thread long task·취소 지연을 측정한다.

### [R3-DBG-F003] 자동 테스트가 원 finding의 런타임 실패 모드를 충분히 고정하지 못함

- Pass: Debug
- Severity: Major
- Status: Needs Fix
- Related: `DBG-F003`, `DBG-F004`, `DBG-F005`
- Evidence:
  - `npm test` 10건 중 다수는 정규식으로 소스 문자열 존재 여부를 확인한다.
  - 검색 탭 왕복, 느린 미리보기 race, archive 실제 취소/잔여물, directory 오류 주입, junction/UNC, Tauri IPC는 자동 E2E가 없다.
  - 10만 가상 그리드 테스트는 범위 계산만 확인하며 DOM·fps·메모리·두 패널 합산 동시성을 측정하지 않는다.
- Expected: behavior-level fixture가 변경 전 실패하고 수정 후 통과해야 한다.
- Actual: 구조적 회귀 일부만 감지하며 실제 비동기·파일시스템·WebView 행동을 보장하지 않는다.
- Impact: Partially Verified finding을 PASS로 승격할 결정적 증거가 부족하다.
- Suggested Fix: 순수 모듈 테스트 비중을 높이고 Tauri WebDriver/fixture 기반 E2E와 오류 주입 테스트를 추가한다.
- Re-audit Method: 원 report의 Re-audit Method를 그대로 자동 실행하고 결과 artifact를 보존한다.

### [R3-DBG-F004] Rust 포맷 품질 게이트가 실패함

- Pass: Debug
- Severity: Minor
- Status: Needs Fix
- Evidence: `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` 실패
- Expected: CI가 검사하는 Rust 소스가 rustfmt 기준과 일치한다.
- Actual: build.rs, model.rs, scanner.rs, similarity.rs, main.rs에 광범위한 포맷 drift가 있다.
- Impact: 기능 문제는 아니지만 재현 가능한 품질 기준이 불완전하다. 현재 CI에도 fmt step이 없다.
- Suggested Fix: 사용자 변경을 보존한 상태에서 rustfmt를 적용하고 CI에 `cargo fmt --check`를 추가한다.
- Re-audit Method: 동일 명령 통과.

## 6. Pass 3 — Security Findings

### [R3-SEC-F001] 재귀 복사·압축이 하위 파일 symlink를 따라갈 수 있음

- Pass: Security
- Severity: Major
- Status: Needs Fix
- Related: `SEC-F001`, `SEC-F002`
- Evidence:
  - `src-tauri/src/main.rs:1116-1143`은 `entry.metadata()`로 하위 링크를 따라간다.
  - 디렉터리 링크는 재귀 진입 시 거부되지만 파일 링크는 `copy_file_chunked`로 전달된다.
  - `src-tauri/src/main.rs:2422-2447`도 `source.is_dir()`가 false인 파일 링크를 그대로 연다.
  - `is_safe_recursive_directory` 테스트는 일반 디렉터리와 파일만 확인하며 nested symlink/reparse fixture가 없다.
- Expected: 문서화된 경계대로 재귀 작업은 모든 symlink/reparse entry를 건너뛰거나 오류 처리한다.
- Actual: 선택 폴더 안의 파일 symlink가 외부 대상 내용을 복사하거나 ZIP에 포함할 수 있다.
- Impact: 사용자가 선택한 트리 밖의 파일이 예상치 않게 결과에 포함될 수 있다.
- Suggested Fix: 각 child에 `symlink_metadata`를 적용하고 reparse/symlink면 명시적으로 거부한다.
- Re-audit Method: 파일 symlink, 디렉터리 symlink, junction fixture를 복사·검색·압축 각각에 적용한다.

### [R3-SEC-F002] UNC 경로의 extended-length 변환이 Windows 공식 형식과 다름

- Pass: Security
- Severity: Major
- Status: Needs Fix
- Area: 경로 경계 / 호환성
- Evidence:
  - `src-tauri/src/main.rs:793-800`은 모든 경로에 단순히 `\\?\`를 붙인다.
  - UNC `\\server\share\file`은 `\\?\\server\share\file`이 된다.
  - Windows 공식 형식은 `\\?\UNC\server\share\file`이다.
- Expected: drive path와 UNC path를 구분해 올바른 extended path를 생성한다.
- Actual: UNC 경로를 validate한 뒤 실제 I/O 단계에서 잘못된 namespace로 변환할 수 있다.
- Impact: 네트워크 공유·UNC long path에서 조회, 복사, 압축, 삭제가 실패할 수 있다. 경계 검증 테스트도 drive path만 확인한다.
- Suggested Fix: UNC 전용 변환 또는 Rust 표준 경로 API를 사용하고 long UNC fixture를 추가한다.
- Re-audit Method: `\\server\share`, mapped drive, 260자 초과 UNC를 읽기·복사·압축 경로에 적용한다.
- Notes: Microsoft는 UNC extended path에 `\\?\UNC\server\share` 형식을 요구한다: https://learn.microsoft.com/en-us/windows/win32/fileio/maximum-file-path-limitation

### [R3-SEC-F003] 전체 디스크 WebView 잔여 위험이 정식 Accepted Risk로 닫히지 않음

- Pass: Security
- Severity: Major
- Status: Needs Human Risk Acceptance
- Related: `SEC-F002`
- Evidence:
  - `spec.md:852`, `DESIGN_DECISIONS.md:168-191`에 단일 패키지 WebView 신뢰 모델과 renderer 손상 잔여 위험이 기록됐다.
  - 그러나 risk owner, 승인 주체, 재검토/만료 조건이 없다.
- Expected: 전체 디스크 권한 유지 결정을 owner·사유·보상 통제·재검토 조건과 함께 명시적으로 수용한다.
- Actual: 기술 문서화는 됐지만 감사 표준상 유효한 Accepted Risk 기록이 아니다.
- Impact: 보안 hard boundary를 감사자가 임의로 PASS 처리할 수 없다.
- Suggested Fix: 인간 owner가 위험을 승인하거나 session scope/민감 경로 deny를 추가한다.
- Re-audit Method: 승인 기록 또는 실제 scope 정책과 경계 테스트를 확인한다.
- Notes: Tauri는 custom command scope 강제를 command 구현 책임으로 둔다: https://v2.tauri.app/security/scope/

### [R3-SEC-F004] patched 버전이 있는 `anyhow` unsound advisory가 잠금 파일에 남음

- Pass: Security
- Severity: Minor
- Status: Needs Fix or Explicit Deferral
- Evidence:
  - `cargo audit` warning: `RUSTSEC-2026-0190`, `anyhow 1.0.101`
  - `cargo tree -i anyhow@1.0.101`에서 Tauri runtime/build 경로로 연결됨
  - RustSec patched version: `>=1.0.103`
- Expected: 패치 가능한 unsound dependency는 업데이트하거나 affected API 비도달 근거와 재검토일을 남긴다.
- Actual: 취약점 수는 0이지만 affected lockfile version이 유지된다.
- Impact: `Error::context` 뒤 `downcast_mut` 사용 시 undefined behavior 가능성이 있다. 현재 앱에서 해당 함수 직접 사용은 확인되지 않았다.
- Suggested Fix: 호환성을 검증해 anyhow를 `>=1.0.103`으로 갱신하거나 명시적으로 defer한다.
- Re-audit Method: cargo tree, cargo test/clippy, cargo audit를 재실행한다.
- Notes: https://rustsec.org/advisories/RUSTSEC-2026-0190

## 7. Cross-Pass Conflicts

### [R3-XPF-F001] 자동 테스트 PASS와 런타임 gate 미검증이 충돌함

- Related: `R3-DBG-F001`, `R3-DBG-F002`, `R3-DBG-F003`
- Conflict: 20개 테스트는 통과하지만 원 finding이 요구한 archive 취소·탭 왕복·preview race·55fps·junction/UNC 행동 증거가 없다.
- Resolution: 테스트 성공은 개선 증거로 인정하되 Phase PASS로 확장하지 않는다.
- Gate Impact: HOLD

### [R3-XPF-F002] remediation 범위 축소와 spec authority가 충돌함

- Related: `R3-IMP-F002`
- Conflict: remediation plan은 유사도 연동을 제외하지만 spec은 Phase 4E 필수 범위로 유지한다.
- Resolution: `spec.md`를 먼저 갱신하거나 기능을 구현하기 전에는 Gate 4E를 통과시키지 않는다.
- Gate Impact: Gate 4E FAIL

### [R3-XPF-F003] 보안 검사 “취약점 0”과 unsound warning 잔존이 충돌함

- Related: `R3-SEC-F004`
- Conflict: cargo-audit exit code는 0이지만 patched version이 존재하는 unsound advisory가 남는다.
- Resolution: 취약점 0건과 warning 22건을 분리 보고하고 warning을 침묵의 Accepted Risk로 처리하지 않는다.
- Gate Impact: Minor 후속 조치 필요

## 8. 4단계 로드맵 판정

| 단계 | 판정 | 근거 |
|---|---|---|
| Step 1 정합성 | FAIL | i18n 하드코딩, Phase 4E authority 충돌, archive/preview 문서 drift |
| Step 2 위험요소 | FAIL | 사전 순회 취소 불가, nested symlink 추종, UNC 경로 오류 |
| Step 3 아키텍처 | HOLD | worker·가상화는 개선, 실제 10만 파일 25초/55fps·메모리 미측정, archive event 폭주 |
| Step 4 로드맵 | HOLD | Gate 4C~4F의 행동 E2E와 배포 패키징 증거 미완료 |

## 9. PASS 전 필수 조치

1. archive/scan 사전 열거 단계에 작업 ID 취소와 진행률을 전달한다.
2. archive 이벤트를 시간 기반으로 throttle하고 대용량 fixture로 측정한다.
3. 모든 재귀 child의 symlink/reparse를 `symlink_metadata`로 거부한다.
4. UNC extended path 변환을 수정하고 실제 UNC fixture를 추가한다.
5. Phase 4 사용자 문자열 전체를 다섯 로케일로 외부화한다.
6. Phase 4E 유사도·thumbnail 취소 범위를 구현하거나 spec에서 공식 이관한다.
7. 압축 입력 예산과 텍스트 미리보기 계약을 문서·코드 중 하나로 통일한다.
8. source-regex 테스트를 행동 fixture와 Tauri E2E로 보강한다.
9. 10만 파일 성능, archive 취소/롤백, 탭 왕복, preview race, packaging을 실제 측정한다.
10. 전체 디스크 WebView 위험의 인간 승인과 재검토 조건을 기록한다.
11. cargo fmt gate와 patched `anyhow` 업데이트/유예를 처리한다.

## 10. 재감사 체크리스트

- [ ] 수집 단계 archive/scan 취소 지연 측정
- [ ] archive event 수 상한 확인
- [ ] nested file symlink/junction 차단
- [ ] UNC 및 260자 초과 UNC I/O 통과
- [ ] Phase 4 하드코딩 사용자 문자열 0건
- [ ] Phase 4E spec·구현·테스트 범위 일치
- [ ] 검색 탭 왕복·닫기·좌우 동시 E2E
- [ ] 느린 A/빠른 B preview fixture
- [ ] 복사/압축 오류·취소 후 잔여물 0건
- [ ] 10만 항목 실제 fps·메모리·IPC 수 측정
- [ ] NSIS와 raw Portable 산출물 실행 확인
- [ ] cargo fmt, clippy, test, audit 전체 통과
- [ ] 전체 디스크 권한 Accepted Risk 승인 또는 scope 구현

## 11. 최종 결정

**HOLD**

2차 감사 당시보다 구조와 자동 검증은 분명히 개선됐고, 현재 빌드의 기본 Tauri IPC도 동작한다. 하지만 Major 9건이 남아 있으며 특히 취소 가능성, 재귀 경로 경계, UNC 처리, 다국어, Phase 4E authority, 행동 E2E가 닫히지 않았다. 따라서 배포 또는 Phase 완료 PASS로 승격하지 않는다.

## 12. Coder Handoff

`C:/LocalDev/rust/MDI_Cleaner/docs/audit/audit_report_3.md`의 3차 재감사 finding을 현재 `spec.md`와 실제 코드에 대조한다. 취소 가능한 사전 열거, archive event throttle, nested symlink 차단, UNC 변환을 우선 수정하고, 다국어·Phase 4E 문서를 동기화한다. 각 수정은 finding의 Re-audit Method를 행동 테스트와 실행 로그로 증명한다.

## 13. 수정 후 재감사 결과 — 2026-08-18

상세 명령과 fixture 결과는 `docs/audit/re-audit-3-execution-log.md`에 기록했다.

| Finding | 수정 후 상태 | 증거 |
|---|---|---|
| R3-IMP-F001 | Partially Verified | 전체 Svelte UI의 번역 사전 밖 한국어·navigation hardcode gate 통과. backend 오류는 비한국어 로케일에서 안정 코드+현지화 메시지로 변환. 브라우저 주 화면 5개 로케일 DOM·접근성 이름 확인. 모든 오류·대화상자를 5개 언어로 실제 트리거한 snapshot은 미실행. |
| R3-IMP-F002 | Verified | `spec.md`, designs, README 5개 언어, implementation summary가 Phase 4E를 가상 갤러리·버전 캐시로 통일하고 유사도 연동·thumbnail job 취소를 Phase 4E.2로 이관. |
| R3-IMP-F003 | Verified | 압축 생성 입력을 취소 가능한 사전 열거에서 65,000항목·단일 20GiB·총 100GiB로 제한. sparse 초과 fixture와 중간 취소 행동 테스트 통과. |
| R3-IMP-F004 | Verified | backend가 10MiB 초과 텍스트를 `FILE_TOO_LARGE`로 거부하며 10MiB+1 sparse fixture 통과. |
| R3-DBG-F001 | Partially Verified | scan/archive 수집 단계가 각 항목에서 작업 ID 취소를 확인하고 진행 callback을 제공. scan 250개 중 150회 확인 후 취소, archive 20개 중 4회 확인 후 취소 fixture가 500ms 이내 중단. 대규모 네트워크 p95 반복 측정은 미실행. |
| R3-DBG-F002 | Partially Verified | 압축·해제 중간 이벤트를 150ms로 throttle하고 시작·완료는 강제. 20GiB/64KiB 327,680청크 시뮬레이션 이벤트 상한 통과. 실제 WebView long task trace는 미지원. |
| R3-DBG-F003 | Partially Verified | 느린 A/빠른 B preview와 탭·패널 검색 격리 행동 테스트 추가. 양쪽 10만 Gallery 실제 DOM 72개와 스크롤 후 72개 유지 확인. archive Tauri 취소 E2E와 55fps는 미실행. |
| R3-DBG-F004 | Verified | 전체 Rust 소스 rustfmt 적용, 로컬 `cargo fmt --check` 통과, Windows CI에 rustfmt gate 추가. |
| R3-SEC-F001 | Partially Verified | 검색·복사·archive child가 `symlink_metadata`와 reparse 속성으로 link를 거부. 실제 사용자 홈 reparse 행동 테스트 통과. symlink 행동 테스트는 OS 권한 1314로 명시적 ignored 상태. |
| R3-SEC-F002 | Verified | drive와 UNC extended path를 분기하고 `\\?\UNC\server\share` 형식 적용. 프로젝트 내부 260자 초과 loopback UNC 생성·쓰기·읽기·복사·압축 사전 열거 통과, 존재 시 G: 조회 확인. |
| R3-SEC-F003 | Needs Human Risk Acceptance | `docs/security/accepted_risks.md`에 `AR-001` owner·승인 주체·검토 기한·보상 통제 양식을 생성. 인간 승인 전에는 Accepted Risk가 아니며 HOLD 유지. |
| R3-SEC-F004 | Verified | `anyhow 1.0.101 → 1.0.103` 갱신, cargo tree·test·clippy·audit 통과. RustSec warning 22건에서 21건으로 감소. |

### 수정 후 판정

**HOLD 유지**

코드와 문서로 해결 가능한 Major/Minor finding은 수정됐다. 다만 `AR-001`의 인간 위험 승인, 실제 symlink fixture, archive Tauri 취소 E2E, 55fps 측정이 남아 있으므로 PASS로 승격하지 않는다.
