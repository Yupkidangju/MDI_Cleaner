# D3D 통합 감사 리포트 — 2차 재감사

- 감사일: 2026-08-17
- 프로젝트: MDI Cleaner `2.1.0-alpha.7`
- 감사 대상: 현재 작업 트리 전체(추적 및 미추적 변경 포함)
- 기준 문서: `AI_AUDIT_DOC_STANDARD.md`, `audit_roadmap.md`, `spec.md`, `designs.md`
- 최종 판정: **HOLD**

## 0. 감사 요약

프런트엔드 번들, Rust 컴파일, Rust 단위 테스트 1건은 성공했고, 24개 Tauri 커맨드와 capability permission 목록도 정적으로 일치했다. 기존 1차 감사에서 지적한 덮어쓰기 선삭제와 자기 하위 폴더 복사·이동 문제는 안전 축소 또는 차단 방식으로 개선됐다. CSP도 활성화되어 이전보다 WebView 공격 표면이 줄었다.

그러나 Phase 4D~4F의 완료 주장과 실제 구현 사이에 Major 불일치가 남아 있다. 압축·해제는 문서가 약속한 진행률과 취소를 구현하지 않았고, 썸네일은 동기 커맨드와 무제한 요청 구조이며, 검색·미리보기 비동기 상태는 탭 전환 또는 빠른 선택 변경에서 수명주기가 닫히지 않는다. 파일 복사 실패 시 부분 대상이 남을 수 있고, 테스트는 자기 하위 경로 판정 1건뿐이다. 따라서 다음 Phase 또는 배포로 진행할 수 없다.

### Finding 집계

| Pass | Major | Minor | Info |
|---|---:|---:|---:|
| Implementation Compliance | 5 | 1 | 0 |
| Debug / Engineering Quality | 6 | 1 | 0 |
| Security | 2 | 0 | 1 |
| 합계 | 13 | 2 | 1 |

Critical finding은 확인되지 않았다. 다만 해결되지 않은 Major finding이 13건이고, 파일시스템 IPC의 신뢰 경계가 명세화되지 않아 전체 판정은 `HOLD`다.

## 1. 감사 범위

### 1.1 확인한 문서

- `AGENTS.md`
- `AI_AUDIT_DOC_STANDARD.md`
- `AI_CODING_STANDARD.md`
- `AI_IMPLEMENTATION_DOC_STANDARD.md`
- `spec.md`
- `designs.md`
- `DESIGN_DECISIONS.md`
- `IMPLEMENTATION_SUMMARY.md`
- `BUILD_GUIDE.md`
- `README.md`
- `CHANGELOG.md`
- `LESSONS_LEARNED.md`
- `audit_roadmap.md`
- `audit_report_1.md`

### 1.2 확인한 소스·설정

- Rust: `src-tauri/src/main.rs`, `src-tauri/src/engine/*`
- Svelte/JavaScript: `src/App.svelte`, `src/components/*`, `src/lib/*`
- Tauri: `src-tauri/tauri.conf.json`, `src-tauri/capabilities/main.json`, `src-tauri/permissions/allow-custom-commands.json`
- 의존성·빌드: `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `vite.config.js`, `build.ps1`

### 1.3 변경 규모

- 추적 파일 diff: 27개 파일, 2,707줄 추가 / 444줄 삭제
- 미추적 문서 및 신규 컴포넌트 포함
- 테스트: `src-tauri/src/main.rs` 내 단위 테스트 1건
- CI/CD 파일: 없음

### 1.4 검사한 케이스

- Tauri 커맨드 정의, invoke handler, permission 목록, 프런트 호출 정합성
- `scanId`, `searchId`, 탭·패널 상태 격리
- 복사·이동·삭제·압축·해제의 실패 및 롤백 경로
- 미리보기와 썸네일의 크기 제한, 비동기 응답, 캐시 무효화
- 10만 파일 가상 스크롤 및 아이콘 보기 렌더링 구조
- 다국어 키 누락과 영어 로케일 렌더링
- 버전 파일 동기화
- 빌드, 테스트, 린트, JavaScript 의존성 취약점, UTF-8

## 2. 제외 범위와 한계

- 실제 Tauri WebView IPC E2E: 전용 하네스가 없어 제외했다.
- NSIS/포터블 패키징: `build.ps1`이 실행 중 앱 프로세스를 강제 종료하고 기존 `output`을 정리하므로 진단 요청 범위에서 실행하지 않았다.
- 10만 파일 25초, UI 55fps: 대표 하드웨어와 결정적 fixture가 없어 수치 측정을 수행하지 못했다.
- 휴지통 미지원 볼륨, 네트워크 드라이브, 권한 거부, 260자 초과 경로: 격리 fixture가 없어 실제 OS 동작을 재현하지 못했다.
- Rust dependency advisory 전체 검사: `cargo-audit`가 설치되어 있지 않아 제외했다. `cargo tree`와 잠금 파일은 확인했다.
- 일반 브라우저 보완 점검은 UI 렌더링만 확인했다. Tauri IPC 부재로 발생한 콘솔 오류는 제품 결함으로 판정하지 않았다.

## 3. 실행 명령과 결과

| 명령 | 결과 |
|---|---|
| `npm.cmd run build` | PASS, JS 142.30 kB / gzip 49.24 kB, CSS gzip 7.05 kB |
| `cargo test --manifest-path src-tauri\\Cargo.toml` | PASS, 1 passed |
| `cargo check --manifest-path src-tauri\\Cargo.toml` | PASS |
| `cargo clippy --manifest-path src-tauri\\Cargo.toml --all-targets -- -D warnings` | FAIL, 14건 |
| `npm.cmd audit --json` | PASS, 취약점 0건 |
| UTF-8 strict decode 검사 | PASS |
| `cargo test --package mdi-backend --lib engine::scanner` | FAIL, 루트에 `Cargo.toml` 없음 |
| 올바른 manifest/package를 사용한 `--lib engine::scanner` | FAIL, library target 없음 |
| 일반 브라우저 `http://127.0.0.1:1420/` 렌더링 | 화면 렌더링 확인, Tauri IPC는 검증 불가 |

## 4. Pass 1 — Implementation Compliance Findings

### [IMP-F001] Phase 4F 압축·해제 완료 계약이 실제 구현과 불일치함

- Pass: Implementation
- Pattern: `IMP-001`, `IMP-003`, `IMP-004`
- Area: Phase 4F / IPC / 문서
- Severity: Major
- Status: Needs Fix
- Summary: 문서는 압축·해제 진행률, `cancel_file_op`, `FileOpResult`, 64KB 청크 처리를 완료로 주장하지만 구현은 이를 제공하지 않는다.
- Evidence:
  - `spec.md:731`, `spec.md:739-740`, `spec.md:769-775`, `spec.md:824-825`
  - `IMPLEMENTATION_SUMMARY.md:206-227`
  - `src-tauri/src/main.rs:1970-2010`, `src-tauri/src/main.rs:2012-2071`
  - `src/components/FilePane.svelte:1075-1106`
- Expected: 작업 ID별 진행률과 취소, 실패 시 결정적 롤백, 문서와 같은 반환 타입을 제공한다.
- Actual: 두 커맨드는 `Result<(), String>`이며 `Window`, 작업 ID, 진행 이벤트, 취소 확인이 없다. 프런트는 고정 이름 `archive.zip`만 사용한다.
- Impact: Gate 4F 실패. 장시간 작업을 중단할 수 없고 완료 문서를 신뢰할 수 없다.
- Suggested Fix: `archiveJobId` 기반 상태와 별도 `archive-progress` 계약을 정의하고, 임시 산출물·확정 단계·취소 정리를 테스트로 잠근다. 구현 전 `spec.md`와 구현 요약의 완료 표현을 실제 상태로 낮춘다.
- Re-audit Method: 대용량 fixture로 진행률 단조 증가, 동시 작업 격리, 취소 후 임시 파일 0건을 자동 검증한다.
- Owner: Architect / Coder

### [IMP-F002] Phase 4E 썸네일 계약과 캐시 무효화·유사도 연동이 완료되지 않음

- Pass: Implementation
- Pattern: `IMP-001`, `IMP-003`
- Area: Phase 4E / 썸네일 / 갤러리
- Severity: Major
- Status: Needs Fix
- Summary: 문서는 비동기 PNG, 수정 시각과 크기 기반 무효화, 유사도 결과 연동을 약속하지만 구현은 동기 JPEG, 초 단위 mtime 키, 경로 전용 프런트 캐시를 사용한다.
- Evidence:
  - `spec.md:730`, `spec.md:738`, `designs.md:163`, `spec.md:543-544`
  - `src-tauri/src/main.rs:1893-1945`
  - `src/components/GalleryView.svelte:16-35`, `src/components/GalleryView.svelte:48-71`
- Expected: 백그라운드 생성, `path + mtime + size + dimensions + encoderVersion` 키, 원본 변경 시 재요청, 유사도 메타데이터 표시가 있어야 한다.
- Actual: 캐시 키에 파일 크기가 없고 mtime은 초 단위다. 프런트 `thumbnailData[file.path]`가 있으면 백엔드를 다시 호출하지 않는다. 갤러리에는 유사도 점수나 그룹 연결이 없다.
- Impact: 오래된 썸네일, 문서-코드 drift, Gate 4E 실패.
- Suggested Fix: 파일 버전 키를 프런트와 백엔드가 공유하고, 썸네일 작업 큐·동시성 제한·취소 ID를 추가한다. 유사도 연동을 구현하지 않을 경우 완료 범위에서 제거한다.
- Re-audit Method: 동일 경로의 크기/mtime 변경 후 새 캐시 생성과 UI 갱신을 검증하고 유사도 결과 fixture를 확인한다.
- Owner: Architect / Coder

### [IMP-F003] 실행 중 검색 세션이 탭 전환 수명주기를 보존하지 못함

- Pass: Implementation
- Pattern: `IMP-001`, `DBG-002`
- Area: Phase 4C / 상태 격리
- Severity: Major
- Status: Needs Fix
- Summary: 완료된 검색 결과는 Map에 저장되지만 실행 중인 검색의 ID와 running/cancel 상태는 저장되지 않는다.
- Evidence: `src/components/FilePane.svelte:3-5`, `src/components/FilePane.svelte:102-135`, `src/components/FilePane.svelte:735-779`, `src/components/TabGroup.svelte:92-106`
- Expected: `tabId + side + searchId` 세션이 탭 전환과 컴포넌트 재생성 후에도 동일하게 추적되거나, 이탈 시 명시적으로 취소되어야 한다.
- Actual: cleanup 저장 객체에 `activeSearchId`, `searchRunning`, `cancelledSearchIds`가 없다. 실행 중 탭 전환 시 새 컴포넌트는 검색을 유휴 상태로 복원하고 늦은 결과를 소비하지 못한다.
- Impact: 검색 결과 유실, 백그라운드 작업 고아화, Phase 4C 상태 격리 게이트 실패.
- Suggested Fix: 검색 세션을 App의 탭 상태로 승격하거나 이탈 시 job을 취소하고 lifecycle을 명시한다. 탭 닫기 시 Map 정리도 추가한다.
- Re-audit Method: Tab A 검색 중 Tab B 왕복, 탭 닫기, 동시 좌우 검색 fixture를 자동화한다.
- Owner: Coder

### [IMP-F004] Phase 4 사용자 문자열의 5개 언어 계약이 깨짐

- Pass: Implementation
- Pattern: `IMP-001`
- Area: i18n / UI
- Severity: Major
- Status: Needs Fix
- Summary: 정적 키 검사에서 `preview`가 사전에 없고, 영어 로케일 브라우저에서도 Phase 4 버튼·검색·미리보기 문자열이 한국어 또는 혼합 언어로 렌더링됐다.
- Evidence:
  - `src/components/PreviewPane.svelte:111-188`
  - `src/components/Ribbon.svelte:48-119`
  - `src/components/FilePane.svelte:723-779`, `src/components/FilePane.svelte:1402-1418`
  - 정적 검사: 사용 키 56개 중 `preview` 누락
  - 브라우저 관찰: 영어 기본 화면에서 `숨김`, `확장자`, 한국어 검색 버튼 노출
- Expected: 모든 사용자 노출 문자열이 한/영/일/중번/중간 사전을 통해 렌더링된다.
- Actual: 다수 문자열이 하드코딩되고 `t("preview")`는 키 자체를 반환한다.
- Impact: 명시된 사용자 언어 지원과 접근성 이름이 일치하지 않는다.
- Suggested Fix: Phase 4 전체 문자열 인벤토리를 만든 뒤 다섯 사전에 동일 키를 추가하고 하드코딩을 제거한다.
- Re-audit Method: 다섯 로케일별 DOM 텍스트 스냅샷과 누락 키 정적 테스트를 추가한다.
- Owner: Coder

### [IMP-F005] 버전 파일 동기화 게이트가 실패함

- Pass: Implementation
- Pattern: `DEP-001`, `IMP-004`
- Area: 버전 / 잠금 파일
- Severity: Major
- Status: Needs Fix
- Summary: 제품·Cargo 설정은 `2.1.0-alpha.7`이지만 `package-lock.json`은 `2.1.0-alpha.6`이다.
- Evidence: `package.json:3`, `package-lock.json:3`, `package-lock.json:9`, `src-tauri/Cargo.toml:3`, `src-tauri/tauri.conf.json:4`
- Expected: 릴리스 식별 파일의 버전이 일치한다.
- Actual: npm 잠금 파일만 이전 버전이다.
- Impact: 패키지 메타데이터와 릴리스 추적성이 깨진다.
- Suggested Fix: package metadata를 동기화하고 lockfile 변경을 검증한다.
- Re-audit Method: 관련 네 파일의 version 필드 일치 검사를 자동화한다.
- Owner: Coder

### [IMP-F006] 명령·README·감사 명령 문서가 현재 구조보다 뒤처짐

- Pass: Implementation
- Pattern: `IMP-004`, `BUILD-001`
- Area: 문서 정합성
- Severity: Minor
- Status: Needs Documentation Recovery
- Summary: 핵심 스펙과 감사 로드맵은 “16개 커맨드”를 기준으로 하지만 실제는 24개다. Phase 4D~4F는 README에서 여전히 예정 기능으로 주로 표현되고, scanner/similarity 검증 명령은 현재 binary-only crate에서 실행될 수 없다.
- Evidence: `spec.md:150-166`, `audit_roadmap.md:12`, `audit_roadmap.md:49-62`, `README.md:520-595`, `src-tauri/src/main.rs:2085-2109`
- Expected: 현재 커맨드 인벤토리, 구현 상태, 실행 가능한 검증 명령이 하나의 최신 기준을 공유한다.
- Actual: 추가 문단으로 기능이 누적됐지만 원래 목록과 검증 명령이 갱신되지 않았다.
- Impact: 감사 자동화와 구현자 인계가 잘못된 명령 또는 오래된 완료 상태를 사용한다.
- Suggested Fix: 커맨드 목록을 생성 원본 하나로 통합하고, Phase 4D~4F README를 다국어로 실제 상태에 맞춘다. 엔진 테스트를 library target으로 분리하거나 유효한 test filter를 문서화한다.
- Re-audit Method: 문서 커맨드 전수 실행 및 실제 handler/permission 목록 diff를 수행한다.
- Owner: Architect / Coder

## 5. Pass 2 — Debug / Engineering Quality Findings

### [DBG-F001] 장시간 파일 I/O와 CPU 작업이 blocking 격리 없이 실행됨

- Pass: Debug
- Pattern: `DBG-001`, `ARCH-001`
- Area: Tauri 런타임 / 성능
- Severity: Major
- Status: Needs Fix
- Summary: 스캔, 검색, 속성 재귀 계산은 async 커맨드 내부에서 동기 작업을 직접 실행하고, 썸네일은 동기 커맨드다.
- Evidence: `src-tauri/src/main.rs:413-505`, `src-tauri/src/main.rs:257-295`, `src-tauri/src/main.rs:1808-1876`, `src-tauri/src/main.rs:1893-1945`
- Expected: 장시간 I/O·Rayon·이미지 디코딩은 `spawn_blocking` 또는 작업 큐로 격리된다.
- Actual: async 함수 본문에서 동기 재귀/디스크 작업을 수행하며 `get_thumbnail`은 동기 커맨드다.
- Impact: 메인 스레드 또는 async runtime worker 장기 점유, 응답 지연, 취소 전달 지연.
- Suggested Fix: 입력 검증 후 blocking worker로 이동하고 이벤트/취소 상태만 async 경계에서 처리한다.
- Re-audit Method: 대량 fixture에서 UI 응답성, 작업 취소 지연, runtime thread long task를 측정한다.
- Owner: Coder
- Notes: Tauri 공식 문서는 무거운 작업에 async command를 권장하고, 동기 command는 기본적으로 main thread에서 실행된다고 설명한다: https://v2.tauri.app/develop/calling-rust/

### [DBG-F002] 복사·이동 실패 시 부분 대상 롤백이 완전하지 않음

- Pass: Debug
- Pattern: `TEST-001`
- Area: 파일 무결성
- Severity: Major
- Status: Needs Fix
- Summary: 취소된 현재 파일은 삭제하지만 일반 read/write 오류와 디렉터리 중간 실패에서는 이미 생성된 대상 파일·폴더가 남는다.
- Evidence: `src-tauri/src/main.rs:832-889`, `src-tauri/src/main.rs:891-930`, `src-tauri/src/main.rs:1200-1246`, `src-tauri/src/main.rs:1453-1513`
- Expected: 실패 또는 취소 시 이번 작업이 만든 부분 산출물을 식별해 제거하거나 staging에서 성공 후 확정한다.
- Actual: `read`/`write_all` 오류 경로는 대상 파일 삭제를 수행하지 않고, 디렉터리 재귀 실패도 상위 대상 트리를 정리하지 않는다.
- Impact: 불완전 파일을 정상 파일로 오인할 수 있고 재시도 충돌이 발생한다.
- Suggested Fix: 항목별 임시 이름과 성공 시 원자적 rename을 사용하고, 작업 manifest로 생성 산출물을 롤백한다.
- Re-audit Method: 읽기/쓰기 오류 주입, 디스크 부족, 권한 변경, 중간 취소 테스트 후 대상 잔여물 0건을 확인한다.
- Owner: Coder

### [DBG-F003] 미리보기의 늦은 비동기 응답이 현재 선택을 덮어쓸 수 있음

- Pass: Debug
- Pattern: `DBG-002`, `TEST-001`
- Area: Phase 4D / 비동기 상태
- Severity: Major
- Status: Needs Fix
- Summary: 파일 A 미리보기 요청 뒤 파일 B를 선택해도 A 응답을 폐기할 request token 검사가 없다.
- Evidence: `src/components/PreviewPane.svelte:25-37`, `src/components/PreviewPane.svelte:39-84`
- Expected: 응답의 path 또는 generation ID가 현재 선택과 같은 경우에만 상태를 갱신한다.
- Actual: 모든 완료 응답이 `imageSrc`, `textContent`, `loading`을 직접 갱신한다.
- Impact: B 파일명 아래 A 파일 내용이 표시되어 삭제·이동 판단을 오도할 수 있다.
- Suggested Fix: `previewRequestId`/Abort 전략을 도입하고 unmount·선택 변경 시 이전 응답을 폐기한다.
- Re-audit Method: 느린 A와 빠른 B fixture를 연속 선택하여 최종 DOM이 B만 표시하는지 검증한다.
- Owner: Coder

### [DBG-F004] 아이콘 보기가 10만 파일 성능 게이트를 구조적으로 우회함

- Pass: Debug
- Pattern: 성능 예산
- Area: Phase 4E / 렌더링
- Severity: Major
- Status: Needs Fix
- Summary: details/list는 가상 스크롤을 사용하지만 icons는 전체 `displayFiles`를 렌더링하고 모든 이미지에 동시 IPC를 시작한다.
- Evidence: `src/components/FilePane.svelte:278-296`, `src/components/FilePane.svelte:1425-1432`, `src/components/GalleryView.svelte:18-35`, `src/components/GalleryView.svelte:48-71`
- Expected: 모든 대용량 보기 모드가 가상화되고 썸네일 요청에 동시성·가시 영역 제한이 있다.
- Actual: `files.forEach(async ...)`와 전체 `{#each files}`를 사용한다.
- Impact: DOM 폭증, IPC 요청 폭주, 메모리 증가, Gate 4E와 55fps 목표 실패 가능성이 높다.
- Suggested Fix: 가상 그리드, viewport 기반 lazy loading, bounded queue, 취소와 backpressure를 도입한다.
- Re-audit Method: 10만 항목 fixture에서 DOM 노드 수, 프레임, 메모리, 동시 IPC 수를 측정한다.
- Owner: Coder

### [DBG-F005] 핵심 실패 모드 회귀 테스트와 CI가 사실상 없음

- Pass: Debug
- Pattern: `TEST-001`, `BUILD-001`
- Area: 테스트 / 자동화
- Severity: Major
- Status: Needs Fix
- Summary: Rust 테스트는 자기 하위 경로 판정 1건뿐이며 프런트·IPC·검색·압축·캐시·롤백 테스트와 CI가 없다.
- Evidence: `src-tauri/src/main.rs:2123-2144`, 저장소 내 CI 파일 없음, `cargo test` 결과 1 passed
- Expected: Phase gate별 결정적 실패 모드가 자동화되고 빌드·린트·테스트가 CI에서 반복된다.
- Actual: 대부분의 완료 주장이 수동 계획 또는 정적 존재 검사에 의존한다.
- Impact: 이미 수정한 race·데이터 안전 문제의 재발을 차단할 수 없다.
- Suggested Fix: 순수 로직을 library 모듈로 분리하고 tempfile 기반 파일 작업 테스트, Svelte 상태 테스트, Tauri IPC smoke를 추가한다.
- Re-audit Method: CI에서 모든 gate를 실행하고 실패 fixture가 실제 회귀를 잡는지 확인한다.
- Owner: Architect / Coder

### [DBG-F006] 배포·포터블 빌드 가이드와 스크립트의 산출물 계약이 다름

- Pass: Debug
- Pattern: `BUILD-001`
- Area: 배포 / 빌드
- Severity: Major
- Status: Needs Fix
- Summary: BUILD_GUIDE는 `portable` bundle과 임시 압축 해제 실행 파일을 설명하지만 설정은 NSIS만 지정하고 스크립트의 portable 경로도 NSIS 빌드 후 raw exe를 복사한다.
- Evidence: `BUILD_GUIDE.md:50-65`, `BUILD_GUIDE.md:108-119`, `src-tauri/tauri.conf.json:23-27`, `build.ps1`의 `$TauriArgs` 및 Portable 절
- Expected: 문서의 산출물 형식, Tauri target, 스크립트 복사 대상이 동일해야 한다.
- Actual: “portable”의 의미가 raw exe와 self-extracting 설명 사이에서 충돌한다.
- Impact: 배포 검증과 사용자 기대가 잘못된 산출물을 기준으로 진행된다.
- Suggested Fix: portable 정의를 확정하고 지원되는 bundle target 또는 raw binary 배포 절차 중 하나로 문서·스크립트를 통일한다.
- Re-audit Method: 깨끗한 output에서 빌드 후 실제 파일명, 형식, 독립 실행, WebView2 전제조건을 확인한다.
- Owner: Architect / Coder

### [DBG-F007] `cargo clippy -D warnings` 체크포인트가 14건으로 실패함

- Pass: Debug
- Pattern: `BUILD-001`
- Area: 품질 게이트
- Severity: Minor
- Status: Needs Fix
- Summary: cargo check/test는 통과하지만 프로젝트 로드맵의 무경고 clippy 기준은 실패한다.
- Evidence: `audit_roadmap.md:105-109`; 실행 결과 `empty_line_after_doc_comments`, `implicit_saturating_sub`, `manual_abs_diff`, `too_many_arguments` 등 14건
- Expected: 정의된 checkpoint 명령이 warning 없이 통과한다.
- Actual: `-D warnings`에서 빌드가 중단된다.
- Impact: 로드맵 자체의 자동 품질 게이트 미충족.
- Suggested Fix: 의미 있는 경고를 수정하고 의도적 예외만 좁은 범위에서 설명과 함께 allow 처리한다.
- Re-audit Method: 동일 clippy 명령 재실행.
- Owner: Coder

## 6. Pass 3 — Security Findings

### [SEC-F001] 압축 해제와 이미지 디코딩에 자원 제한이 없음

- Pass: Security
- Pattern: `SEC-004`, `TEST-001`
- Area: 비신뢰 파일 / 자원 고갈
- Severity: Major
- Status: Needs Fix
- Summary: ZIP 경로 traversal은 `enclosed_name()`으로 완화했지만 항목 수, 총 해제 크기, 압축 비율, 단일 파일 크기 제한이 없다. 썸네일 명령도 파일 바이트·픽셀 한도를 강제하지 않는다.
- Evidence: `src-tauri/src/main.rs:2012-2067`, `src-tauri/src/main.rs:1893-1938`
- Expected: 비신뢰 ZIP/이미지에 명시적 자원 예산과 실패 전 사전 검증을 적용한다.
- Actual: 사용자 선택 파일을 끝까지 해제·디코딩할 수 있다.
- Impact: 악성 또는 비정상 파일로 디스크·메모리·CPU 고갈이 가능하다.
- Suggested Fix: 최대 항목 수, 총 uncompressed bytes, compression ratio, 이미지 dimensions/decoded bytes를 제한하고 worker timeout·취소를 적용한다.
- Re-audit Method: zip bomb 메타데이터 fixture, 초대형 dimensions 이미지, 경계값 테스트로 안전 실패를 확인한다.
- Owner: Architect / Coder

### [SEC-F002] 24개 파일시스템 IPC의 신뢰 경계와 scope 정책이 명세화되지 않음

- Pass: Security
- Pattern: `SEC-004`, `SEC-005`
- Area: Tauri capability / 임의 경로 접근
- Severity: Major
- Status: Needs Spec Clarification
- Summary: CSP와 permission 정합성은 개선됐지만 main WebView는 임의 경로 읽기·쓰기·삭제·셸 실행 커맨드 24개를 하나의 custom permission으로 호출할 수 있다. 사용자 선택 루트, 금지 경로, renderer compromise threat model이 없다.
- Evidence: `src-tauri/capabilities/main.json`, `src-tauri/permissions/allow-custom-commands.json`, `src-tauri/src/main.rs:2085-2109`
- Expected: 파일 관리자에 필요한 전체 디스크 접근의 신뢰 가정과 세션별 허용 루트·민감 경로 정책을 문서와 코드에서 정한다.
- Actual: 명령 allowlist만 있고 인수 경로 scope는 각 command의 최소 검증에 의존한다. 정적 호출이 없는 `open_in_explorer`, `get_zip_info`도 프런트에 노출된다.
- Impact: renderer가 손상되면 앱 권한으로 광범위한 로컬 파일 조작이 가능하다.
- Suggested Fix: 제품 threat model을 먼저 확정하고, 사용자 승인 루트 기반 세션 allowlist 또는 custom command scope를 구현한다. 사용하지 않는 프런트 권한은 제거한다.
- Re-audit Method: 허용/금지 루트, 심볼릭 링크·junction, UNC, 상대 경로, 민감 경로 fixture로 각 명령을 검사한다.
- Owner: Architect / Human
- Notes: Tauri 공식 문서는 capability runtime authority와 custom command scope의 실제 강제가 command 구현 책임임을 설명한다: https://v2.tauri.app/security/runtime-authority/ , https://v2.tauri.app/security/scope/

### [SEC-F003] Rust 의존성 advisory 검사가 실행되지 않음

- Pass: Security
- Pattern: 공급망 검사
- Area: Rust dependencies
- Severity: Info
- Status: Hold
- Summary: JavaScript 의존성은 취약점 0건이지만 로컬에 `cargo-audit`가 없어 RustSec 전체 대조를 완료하지 못했다.
- Evidence: `cargo audit --version` → `no such command: audit`; `cargo tree`로 direct dependency 버전만 확인
- Expected: 잠금 파일 전체를 현재 RustSec DB와 대조한다.
- Actual: advisory gate 증거가 없다.
- Impact: 알려진 transitive vulnerability를 놓칠 수 있다.
- Suggested Fix: CI에 `rustsec/audit-check` 또는 `cargo deny check advisories`를 고정한다.
- Re-audit Method: 최신 RustSec DB로 `src-tauri/Cargo.lock` 검사 결과를 첨부한다.
- Owner: Coder
- Notes: RustSec는 advisory DB와 cargo-audit/CI 사용 경로를 제공한다: https://rustsec.org/

## 7. Cross-Pass Conflicts

### [XPF-F001] 빌드 성공과 Phase 통과 가능성이 충돌함

- Related Findings: `DBG-F004`, `DBG-F005`, `DBG-F007`, `SEC-F003`
- Conflict: npm build, cargo check, cargo test는 성공했지만 성능·실패모드·린트·Rust advisory gate는 통과하지 않았다.
- Resolution: 빌드 가능은 구현 존재 증거로만 인정하고 배포 가능 판정으로 확장하지 않는다.
- Gate Impact: HOLD
- Required Fix Before PASS: 자동 회귀 테스트, 성능 fixture, clippy, Rust advisory 증거를 추가한다.

### [XPF-F002] Phase 4D~4F 완료 문서와 실제 기능이 충돌함

- Related Findings: `IMP-F001`, `IMP-F002`, `DBG-F003`, `DBG-F004`, `SEC-F001`
- Conflict: 문서는 구현·검증 완료를 선언하지만 취소, 진행률, 캐시 무효화, 비동기 안전성, 자원 제한이 없다.
- Resolution: 기능을 완성하거나 완료 문구를 `부분 구현/검증 대기`로 낮춰야 한다.
- Gate Impact: Gate 4D, 4E, 4F 실패
- Required Fix Before PASS: 각 gate의 결정적 테스트와 실제 결과를 문서에 반영한다.

### [XPF-F003] 파일 관리자 전체 디스크 기능과 최소권한 원칙이 충돌함

- Related Findings: `SEC-F002`
- Conflict: 제품 특성상 넓은 경로 접근이 필요하지만 renderer compromise 시 허용 범위를 제한하는 정책이 없다.
- Resolution: 인간/아키텍트가 threat model과 승인 경계를 명시한 뒤 scope 수준을 결정해야 한다.
- Gate Impact: 보안 hard boundary 불명확으로 HOLD
- Required Fix Before PASS: 명시적 accepted risk 또는 경로 scope 구현이 필요하다.

## 8. 4단계 감사 결과

| 단계 | 판정 | 핵심 근거 |
|---|---|---|
| Step 1 정합성 | FAIL | 24개 명령 자체는 permission과 일치하지만 Phase 4 API, i18n, 버전, 문서 명령 불일치 존재 |
| Step 2 위험요소 | FAIL | 복사 실패 잔여물, 미리보기 race, archive/image 자원 제한 부재 |
| Step 3 아키텍처 | FAIL | blocking 격리 누락, 아이콘 전체 렌더링·무제한 썸네일 요청, 성능 측정 없음 |
| Step 4 로드맵 | HOLD | Phase 3A는 정적 구조상 개선됐으나 E2E 미검증, Gate 4C~4F 미통과 |

## 9. 1차 감사 Finding 재감사 매핑

| 1차 ID | 2차 상태 | 근거 |
|---|---|---|
| IMP-F001 권한 누락 | Verified(정적) | 24개 command와 24개 permission 일치 |
| IMP-F002 검색 enum | Verified | Rust가 단수·복수값 수용 |
| IMP-F003 검색 상태 | Needs Fix | 완료 상태 저장은 개선됐으나 실행 중 탭 전환 수명주기 미완료 (`IMP-F003`) |
| IMP-F004 늦은 검색 응답 | Partially Verified | 동일 mounted 세션 필터는 존재, unmount 상태는 미완료 |
| IMP-F005 오래된 검색 결과 | Verified(정적) | 파일 작업 후 결과 탭 닫기 호출 존재 |
| IMP-F006 압축 계약 | Needs Fix | 진행률·취소·반환 계약 미완료 (`IMP-F001`) |
| IMP-F007 삭제 Undo | Verified(안전 축소) | 실제 복원 없는 UI 비활성화 유지 |
| IMP-F008 실행 없는 UI | Verified(안전 축소) | 메뉴·Pattern 비활성화, share 명칭 축소 |
| DBG-F001 덮어쓰기 선삭제 | Verified(안전 축소) | overwrite 요청 거부 및 기존 대상 보존 |
| DBG-F002 자기 하위 작업 | Verified | 차단 함수와 단위 테스트 1건 통과 |
| DBG-F003 테스트 0건 | Partially Fixed | 1건 추가됐지만 핵심 테스트 공백 유지 (`DBG-F005`) |
| DBG-F004 전역 취소 | Deferred | UI는 비활성화됐지만 작업 ID 계약은 미구현 |
| DBG-F005 썸네일 키 | Partially Fixed | 크기별 dimensions는 포함, 파일 크기·프런트 무효화는 미완료 (`IMP-F002`) |
| DBG-F006 경고 | Reopened | cargo check는 깨끗하나 정의된 clippy gate가 14건으로 실패 (`DBG-F007`) |
| SEC-F001 WebView 경계 | Partially Fixed | CSP 활성화, 경로 scope/threat model은 미완료 (`SEC-F002`) |

## 10. PASS 전 필수 수정 순서

1. 문서의 Phase 4D~4F 완료 상태를 실제 구현 수준으로 즉시 정렬한다.
2. 복사·이동과 압축·해제에 staging, 작업 ID, 진행률, 취소, 실패 롤백을 구현한다.
3. 스캔·검색·속성·썸네일 blocking 작업을 worker 경계로 이동한다.
4. 검색·미리보기·썸네일의 비동기 수명주기와 탭/패널 격리를 테스트로 잠근다.
5. 갤러리 가상화와 bounded thumbnail queue를 구현하고 10만 항목 성능을 측정한다.
6. ZIP/image 자원 제한과 파일시스템 IPC threat model을 확정한다.
7. Phase 4 사용자 문자열을 5개 언어로 외부화한다.
8. package-lock 버전, README, BUILD_GUIDE, command inventory, audit 명령을 동기화한다.
9. clippy, RustSec, 프런트 테스트, Tauri IPC smoke를 CI gate로 만든다.

## 11. Accepted Risks

명시적 owner, 사유, 만료 조건을 갖춘 Accepted Risk는 현재 없다.

## 12. Needs Spec Clarification

### [NSC-001] 파일시스템 IPC 신뢰 모델

- main WebView를 완전 신뢰할지, 사용자 선택 루트만 허용할지 결정이 필요하다.
- junction/symlink, UNC, 시스템 폴더, 앱 데이터 폴더의 허용 정책이 필요하다.

### [NSC-002] 성능 기준의 대표 환경

- “10만 파일 25초”, “55fps 이상”을 재현할 CPU, 디스크 종류, 파일 크기 분포, cold/warm cache 조건이 필요하다.

### [NSC-003] 포터블 배포 형식

- raw exe, self-extracting package, Tauri bundle 중 무엇을 `Portable`로 부를지 확정해야 한다.

## 13. 남은 리스크

- 휴지통 미지원 볼륨의 실제 사용자 안내와 복구 경로가 검증되지 않았다.
- OneDrive Files On-Demand, 네트워크 드라이브, junction 순환 구조가 스캔·검색·압축에서 검증되지 않았다.
- `to_long_path`의 UNC/상대 경로 동작이 테스트되지 않았다.
- 취소된 `scanId`/`searchId` 집합과 프런트 세션 Map의 정리 정책이 없어 장기 실행 메모리 증가 가능성이 있다.
- 일반 브라우저 관찰은 Tauri WebView의 CSP·IPC 실제 동작을 보장하지 않는다.

## 14. 재감사 체크리스트

- [ ] 24개 커맨드의 문서·handler·permission·frontend contract 일치
- [ ] package/Cargo/Tauri/lockfile 버전 일치
- [ ] Phase 4 전체 다국어 키 누락 0건
- [ ] 검색 중 탭 전환·탭 닫기·동시 좌우 검색 통과
- [ ] 미리보기 빠른 선택 변경 race 통과
- [ ] 썸네일 원본 변경 무효화와 bounded queue 통과
- [ ] 10만 아이콘 항목 가상화 및 55fps 기준 통과
- [ ] 복사/이동/압축/해제 실패 주입 후 부분 산출물 0건
- [ ] archive job별 진행률·취소 격리 통과
- [ ] ZIP/image 자원 한도 테스트 통과
- [ ] `npm run build`, `cargo check`, `cargo test`, `cargo clippy -D warnings` 통과
- [ ] npm audit와 RustSec advisory 검사 통과
- [ ] 실제 Tauri WebView IPC/CSP smoke 통과
- [ ] 포터블/설치본 산출물과 BUILD_GUIDE 일치

## 15. 최종 결정

**HOLD**

빌드 가능성과 일부 안전 개선은 확인됐지만, Major finding 13건과 불명확한 파일시스템 보안 경계가 남아 있다. Phase 4D~4F는 “완료”가 아니라 “부분 구현 및 재작업 필요” 상태로 보는 것이 증거에 부합한다.

## 16. Coder Handoff

`C:/LocalDev/rust/MDI_Cleaner/docs/audit/audit_report_2.md`를 기준으로 finding을 현재 프로젝트 문서와 실제 코드에 다시 대조한다. 계약 변경이 필요한 경우 `spec.md`와 관련 설계 문서를 먼저 갱신하고, 데이터 무결성·작업 ID·비동기 수명주기·자원 제한 순으로 수정한다. 수정 후 각 finding의 Re-audit Method를 자동 테스트 또는 실행 로그로 증명한다.

## 17. 수정 후 재감사 실행 결과 — 2026-08-18

### 17.1 Finding별 결과

| Finding | 상태 | 수정 및 재감사 증거 |
|---|---|---|
| IMP-F001 | Partially Verified | `jobId`, `archive-progress`, `cancel_archive_job`, 64KiB 취소 확인, staging, `FileOpResult` 구현. Rust 작업 ID 격리 테스트 통과. 실제 대용량 Tauri 취소 후 잔여물 검사는 미실행. |
| IMP-F002 | Partially Verified | `DirEntry.modifiedNanos`와 PNG worker 캐시 키를 연결하고 최대 실행 4개·가시 대기열 pruning·메모리 캐시 256개·가상 그리드를 구현. 키 변경·100k 범위 자동 테스트 통과. 실제 파일 교체 UI 재요청 E2E는 미실행. |
| IMP-F003 | Partially Verified | 실행 ID·running·cancelled·completion을 세션에 저장하고 탭 닫기 취소/정리 구현. 정적 계약 테스트 통과. 자동 Tab A/B 왕복 E2E는 미실행. |
| IMP-F004 | Partially Verified | 5개 사전 키 집합 동등성 및 Phase 4F 압축·진행 UI 외부화 테스트 통과. 일반 브라우저와 실제 Tauri 영어 UI에서 리본·검색·미리보기 주요 문자열 확인. 빠른 실행과 일부 기존 토스트의 한국어 하드코딩, 5개 로케일별 DOM 스냅샷은 남아 있음. |
| IMP-F005 | Verified | package, lockfile root, Cargo, Tauri 버전 자동 일치 테스트 통과. |
| IMP-F006 | Verified | 25개 등록 command, 23개 main WebView permission/프런트 호출 계약으로 문서 갱신. 자동 diff 테스트 통과. |
| DBG-F001 | Partially Verified | 스캔·검색·10만 항목 진입점 `list_directory`·재귀 속성·텍스트·썸네일·압축·해제를 worker로 격리. 실제 대량 fixture 취소 지연 측정은 미실행. |
| DBG-F002 | Partially Verified | 파일과 디렉터리 staging 구현. 파일 중간 취소 후 대상·임시 파일 0건 Rust 테스트 통과. 디스크 부족·권한 변경 주입은 미실행. |
| DBG-F003 | Partially Verified | preview generation/path 이중 검사 구현 및 정적 테스트 통과. 느린 A/빠른 B 브라우저 자동 fixture는 미실행. |
| DBG-F004 | Partially Verified | 100,000개/8열/900px fixture에서 선택 범위 최대 80개 자동 테스트 통과, 동시 IPC 4개·가시 대기열·캐시 256개 상한 확인. 실제 55fps·메모리 측정은 미실행. |
| DBG-F005 | Partially Verified | Node 10건, Rust 10건, Windows CI 품질 게이트 추가. 실제 archive/search Tauri E2E 자동화는 없음. |
| DBG-F006 | Partially Verified | Portable을 raw exe로 확정하고 `--no-bundle` 및 문서를 동기화. 파괴적 정리가 포함된 전체 패키징 스크립트는 미실행. |
| DBG-F007 | Verified | 동일 `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` 통과. |
| SEC-F001 | Partially Verified | `ZipArchive` 전 20GiB 입력·65,000항목·64MiB 중앙 디렉터리 EOCD 예산과 comment length·disk·파일 범위 검증, 이후 총/단일 크기·정확한 압축률·이미지 한도 구현. 가짜 EOCD 회귀 테스트와 단일 결과 폴더 atomic rename 통과. 실제 bomb 파일 디코딩은 미실행. |
| SEC-F002 | Partially Verified | 패키지 main WebView 신뢰 모델 문서화, canonicalize 전 전체 경로 구성요소의 symlink/reparse 거부, 미사용 permission 2개 제거. 실제 Windows junction·UNC·민감 경로 전수 fixture는 미실행. |
| SEC-F003 | Verified | `cargo-audit 0.22.2`로 최신 DB 1,216건 대조. 초기 취약점 3건을 `crossbeam-epoch 0.9.20`, `plist 1.10.0`, `quick-xml 0.41.0`으로 해소. 최종 취약점 0건, 허용 warning 22건. |

### 17.2 실행 결과

| 명령/검증 | 결과 |
|---|---|
| `npm.cmd test` | PASS, 10 passed |
| `npm.cmd run build` | PASS, Vite 7.3.6, JS gzip 56.75 kB, CSS gzip 7.05 kB |
| `cargo test --manifest-path src-tauri/Cargo.toml` | PASS, 10 passed |
| `cargo check --manifest-path src-tauri/Cargo.toml` | PASS |
| `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` | PASS |
| `npm.cmd audit --json` | PASS, 취약점 0건 |
| `cargo audit --file src-tauri/Cargo.lock` | PASS, 취약점 0건, warning 22건 |
| 일반 브라우저 UI | PASS, 새 앱 출처 console error/warning 0건, 영어 접근성 이름 확인 |
| 실제 Tauri WebView IPC smoke | PASS, 버전 불일치 제거 후 `get_system_paths`와 `list_directory`로 Home 16개 항목 렌더링 확인 |
| `cargo fmt --check` | 기존 파일 전체 포맷 drift로 FAIL; 이번 감사의 clippy/빌드 게이트와 분리 기록 |

### 17.3 수정 후 판정

**HOLD 유지**

코드 수준의 주요 차단 요소와 공급망 취약점은 수정됐고 실제 Tauri 기본 IPC smoke도 통과했다. 그러나 finding의 원래 Re-audit Method가 요구한 대용량 archive 취소·오류 주입, 탭 왕복 검색 E2E, 미리보기 race fixture, 10만 항목 실제 55fps/메모리, junction·UNC 전수 경계, 전체 NSIS/Portable 패키징은 아직 실행 증거가 없다. 해당 항목을 대체 증거로 PASS 처리하지 않는다.
