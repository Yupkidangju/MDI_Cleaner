# MDI Cleaner 시스템 감사 로드맵 (audit_roadmap.md)

이 문서는 **MDI Cleaner**의 단계별 개발 진행 상태를 추적하고, 시스템 무결성을 통제하기 위해 정의된 4단계 감사 프로세스(정합성, 위험요소, 아키텍처, 로드맵) 및 감사 기준 프레임워크(Source of Truth)다.

---

## 1. 4단계 감사 프로세스 정의

### 1.1 Step 1: 정합성 감사 (Consistency Audit)
- **목적**: 기획 스펙(`spec.md`), 화면 설계(`designs.md`), 소스 코드의 세부 API 규격 및 변수명이 동기화되어 일치하는지 감사한다.
- **주요 감사 항목**:
  - `main.rs`의 등록 command 25개, main WebView permission 23개, 실제 프런트 호출 23개가 `spec.md`와 일치하는가.
  - Svelte UI에서 사용 중인 i18n 번역 키값이 `i18n.svelte.js` 사전에 완전하게 정의되어 있는가.
- **통과 기준**: API 메서드 및 데이터 필드 불일치 건수 0건.

### 1.2 Step 2: 위험요소 감사 (Risk Audit)
- **목적**: 런타임 상에서 발생 가능한 OS 레벨 보안 취약점과 입출력 파일 유실 리스크를 점검한다.
- **주요 감사 항목**:
  - `rename_item` 및 `create_directory` 호출 시 상위 디렉토리 참조 인자(`/`, `\`)가 적절히 유효성 검사 차단되는가.
  - 파일 삭제 시 `trash` 연동이 불가능한 볼륨(네트워크 드라이브 등)에 대한 예외 처리가 마련되어 있는가.
  - 스캔 중 취소 플래그가 전파되었을 때 백엔드 Rayon 병렬 루프가 자원 누수 없이 즉시 반환하는가.
- **통과 기준**: High 등급 취약점 및 미처리 예외 0건.

### 1.3 Step 3: 아키텍처 감사 (Architecture Audit)
- **목적**: 디스크 I/O 최적화 수준, CPU 코어 스케일링, 메모리 릭 여부 및 프론트엔드 렌더링 부하를 검사한다.
- **주요 감사 항목**:
  - 동일 폴더 재스캔 시 캐시 히트(zstd/bincode)가 발생하여 파일 해싱 단계(Stage 1)를 건너뛰는가.
  - 10만 개 이상 대용량 파일 리스트 노출 시 Svelte 가상 스크롤이 끊김 없이 60fps 이상으로 반응하는가.
  - 파일 복사/이동 시 메인 UI 스레드가 블로킹되지 않도록 `spawn_blocking` 스레드 풀 격리가 구현되어 있는가.
- **통과 기준**: 10만 파일 스캔 25초 이내, UI 렌더링 프레임 55fps 이상 유지.

### 1.4 Step 4: 로드맵 감사 (Roadmap Audit)
- **목적**: 정의된 Phase별 마일스톤 산출물이 기준 규격에 도달하여 다음 Phase로의 이행이 가능한지 판단한다.
- **주요 감사 항목**:
  - 각 Phase의 완료 시점에 배포 전 체크리스트가 수행되고 통과되었는가.
  - Phase 3A 탭별 유사도 분석 세션 격리 게이트에서 전역 스캔 상태가 제거되고 `scanId` 이벤트 필터링이 구현되었는가.
- **통과 기준**: Phase별 모든 체크포인트 체크 완료.

---

## 2. Phase별 로드맵 및 검증 가이드

### 2.1 Phase 1: 백엔드 스캐너 및 해싱 모듈 검증
- **구현 항목**: `scanner.rs` 파일 수집, Head/Tail 4KB 버퍼 Seek 및 xxhash 해싱 로직, zstd 캐싱 파이프라인.
- **실제 알고리즘**:
  - `WalkDir` 병렬 탐색 및 `compute_hashes` 함수 내의 Head/Tail 8KB 추출.
- **검증 포인트**:
  - 캐시 파일 `%APPDATA%/mdi-cleaner/cache/{hash}.mdc.zst`가 올바르게 생성되고, 재스캔 시 `Cache: HIT` 상태가 유지되는가.
- **검증 명령**:
  ```bash
  cargo test --package mdi-backend --lib engine::scanner
  ```

### 2.2 Phase 2: 유사도 판정 및 Union-Find 그룹핑 최적화
- **구현 항목**: `similarity.rs` 3단계 그룹 파이프라인. 인버티드 인덱싱, 크기 차이 프리필터링, Rayon 병렬 levenshtein_bounded 편집 거리 연산 및 그룹 ID 빌더.
- **실제 알고리즘**:
  - 토큰 셋 Jaccard 점수 계산 및 30% 한계선의 Levenshtein early-exit.
- **검증 포인트**:
  - 크기 비율 1.5배 이상 파일들의 연산 skip 기능이 올바르게 구동되는가.
- **검증 명령**:
  ```bash
  cargo test --package mdi-backend --lib engine::similarity
  ```

### 2.3 Phase 3: Svelte 5 듀얼 패널 탭 시스템 및 IPC 연동
- **구현 항목**: `App.svelte`, `FilePane.svelte`, `ScanView.svelte` 및 `tauri.js` 브리지 모듈.
- **검증 포인트**:
  - 좌/우 패널 독립 경로 이동, 탭 생성 및 닫기, 스캔 진행률(%) 및 그룹핑 단계 안내 팝업의 유기적 표시 여부.
- **검증 명령**:
  ```bash
  npm run build
  npx tauri dev
  ```


### 2.3A Phase 3A: 탭별 유사도 분석 세션 격리 리팩터링
- **구현 항목**: `TabState.leftScan/rightScan` 도입, 루트 전역 `scanSide/scanPath` 제거, `startScan(tabId, side, path)` 진입점 통합, `scanId` 기반 `scan-progress`/`scan-grouping` 이벤트 필터링, `cancel_scan(scanId)` 세션별 취소.
- **실제 알고리즘 메모**:
  - 렌더링 분기는 `activeTab.leftScan.active`와 `activeTab.rightScan.active`만 사용한다.
  - 이벤트 리스너는 `payload.scanId !== session.scanId`인 경우 즉시 반환한다.
  - 새 탭 생성 시 `leftScan/rightScan`은 `active: false`, `scanId: null`, `phase: "idle"` 초기값을 갖는다.
- **검증 포인트**:
  - Tab A 왼쪽 스캔 결과가 열린 상태에서 Tab B를 생성하고 클릭해도 Tab B 왼쪽 패널은 Tab A의 `ScanView`를 렌더링하지 않는다.
  - Tab B에서 스캔을 취소해도 Tab A의 진행률, 결과, 선택 상태가 변경되지 않는다.
  - `.scan-progress-overlay`가 패널 내부만 덮고 탭 바 클릭을 차단하지 않는다.
- **검증 명령**:
  ```bash
  npm run build
  npx tauri dev
  ```
- **Phase Gate**: 이 항목은 Major 정합성 게이트이며, 통과 전에는 Phase 4 통합 안정성 검증으로 넘어갈 수 없다.

### 2.4 Phase 4: OS 파일 예외 처리 및 통합 안정성 검증
- **구현 항목**: 파일 복사/이동, 중복 이름 자동 넘버링 해결 다이얼로그(`ConflictDialog`), 권한 거부 예외 변역 처리, 휴지통 삭제 및 복원.
- **검증 포인트**:
  - 쓰기 금지 폴더 삭제 시도 시 "관리자 권한 필요" 메시지가 누락 없이 나타나는가.
  - 파일 복사 도중 취소 시 타겟 경로의 임시 쓰기 파일이 롤백되어 제거되는가.
- **검증 명령**:
  ```powershell
  .\build.ps1 -Type portable
  ```

---

## 3. 체크포인트 감사 정책 (Checkpoint Audit Policy)
매 변경 단위 또는 빌드 완료 시점에 다음 명령을 통해 통합 정적 감사를 자동 가동한다.
- **Rust 코드 스타일 및 린트**: `cargo clippy` 실행 시 warning 및 error가 발생하지 않아야 한다.
- **프론트엔드 코드 문법 검사**: `npm run build` 실행 시 번들링 오류가 발생하지 않아야 한다.

---

## 4. 현재 식별된 잔여 핵심 리스크 (Remaining Risks)
- **클라우드 동기화 드라이브 동기화 부하**: OneDrive, Google Drive 등의 로컬 동기화 폴더를 대량 스캔할 경우 파일 온디맨드(On-demand) 다운로드 트리거를 건드려 다운로드 레이턴시로 인한 스캔 대기 상태가 발생할 수 있다. (사용 가이드에 관련 경고 추가 필요)
- **휴지통을 지원하지 않는 외부 디스크 예외**: USB 등 FAT32 포맷 볼륨에서 삭제 명령 수행 시 trash 라이브러리가 에러를 유발한다. (이동/복사 등으로 안전 복원할 것을 권장하는 안내 필요)
- **탭별 스캔 세션 미분리 리스크**: 전역 스캔 상태 또는 전역 이벤트 payload가 남아 있으면 새 탭 클릭이 무시되는 것처럼 보이는 Major UI 결함이 재발한다. Phase 3A 완료 전까지 이 리스크는 수용하지 않는다.
---

## Phase 4 감사 로드맵 — Windows Explorer UX 선별 이식

Phase 4 감사는 기능 존재 여부보다 **상태 격리, 경로 안전성, 비동기 작업 취소, 성능, 비목표 준수**를 우선 검증한다. Phase 3A에서 발생한 전역 스캔 상태 오염 문제가 Phase 4의 보기 설정, 검색, 미리보기, 썸네일, 압축 작업에서 반복되지 않는지 확인하는 것이 핵심이다.

| 감사 게이트 | 대상 단계 | 필수 통과 기준 | 주요 위험 |
|---|---|---|---|
| Gate 4A | 보기 모드, 숨김 항목, 확장자 표시, 체크박스 | 탭·좌우 패널별 `PaneViewSettings`가 독립적으로 유지된다. | 전역 Store로 인한 보기 설정 오염 |
| Gate 4B | Breadcrumb, Quick access, 탭 세션 복원 | 잘못된 경로와 분리된 드라이브를 안전하게 처리하고 앱 재시작 후 경로·보기 상태를 복원한다. | 존재하지 않는 경로 복원, 권한 오류 미처리 |
| Gate 4C | 고급 검색, 필터, 결과 탭 | 검색 작업이 `queryId`로 식별되고 취소 가능하며 결과 탭은 원본 경로를 보존한다. | UI 블로킹, 늦은 이벤트가 다른 탭을 덮어씀 |
| Gate 4D | Details pane, Preview pane | 선택 변경 시 메타데이터와 미리보기가 현재 패널의 선택에만 반응한다. | 대용량 미리보기로 인한 성능 저하 |
| Gate 4E | 이미지 갤러리, 썸네일 캐시, 유사도 연동 | 캐시 무효화가 원본 수정 시간과 크기 변경을 반영하고 유사도 그룹과 연결된다. | 오래된 썸네일, 메모리 사용량 증가 |
| Gate 4F | 압축/해제, 선택적 Windows Share | 압축 작업은 진행률·취소·오류 복구를 제공하고 Share는 Windows 전용 경계에 격리된다. | 불완전한 압축 파일, 플랫폼 조건 누락 |

### 공통 감사 체크리스트

| 점검 항목 | 확인 방법 | 실패 판정 |
|---|---|---|
| 문서 우선 준수 | 구현 커밋 전에 `spec.md`, `designs.md`, `IMPLEMENTATION_SUMMARY.md`, `DESIGN_DECISIONS.md`, `audit_roadmap.md`, `BUILD_GUIDE.md`, `LESSONS_LEARNED.md`, `README.md`, `CHANGELOG.md`가 갱신되었는지 확인한다. | 기능 코드가 문서 갱신보다 먼저 변경됨 |
| 상태 식별자 | `tabId`, `side`, `queryId`, `thumbnailJobId`, `archiveJobId` 등 작업 식별자가 이벤트에 포함되는지 확인한다. | 이벤트가 현재 활성 전역 상태만 참조함 |
| 비목표 준수 | OneDrive, M365, Entra ID, Android 공유, Shell 완전 호환 코드가 추가되지 않았는지 확인한다. | 클라우드·Shell 의존 코드가 명시 승인 없이 추가됨 |
| UTF-8 | 문서와 소스가 UTF-8로 저장되었는지 확인한다. | 한글 깨짐 또는 cp949 의존 파일 I/O 발생 |
### Phase 4A~4F 감사 순서 고정

| 단계 | 감사 초점 | 통과 조건 |
|---|---|---|
| Phase 4A | 보기 모드, 숨김 항목, 확장자 표시, 항목 체크박스 | 패널별 표시 설정이 독립적으로 유지된다. |
| Phase 4B | Breadcrumb, Quick access, 탭 세션 복원 | 경로 오류와 앱 재시작 복원을 안전하게 처리한다. |
| Phase 4C | 고급 검색, 필터, 결과 탭 | `queryId` 기반 진행률·취소·결과 격리가 동작한다. |
| Phase 4D | Details pane, Preview pane | 현재 선택 항목에만 반응하고 대용량 파일 제한을 적용한다. |
| Phase 4E | 이미지 갤러리, 썸네일 캐시, 유사도 결과 연동 | 썸네일 캐시 무효화와 유사도 그룹 연결이 정확하다. |
| Phase 4F | 압축/해제, 선택적 Windows Share | 압축 작업 취소와 Windows 전용 Share 경계가 검증된다. |


## Phase 4A 감사 기준

Phase 4A 감사는 **상태 격리**, **표시 전용 변환**, **숨김 항목 IPC 계약**을 중심으로 수행한다. 보기 옵션은 사용자 경험 기능이지만, 파일 작업 경로를 변경하거나 전역 상태를 오염시키면 데이터 손실 위험으로 확대될 수 있으므로 기능 테스트와 코드 계약 검증을 함께 수행한다.

| 감사 항목 | 실패 조건 |
|---|---|
| 탭·패널 격리 | 한 패널의 보기 변경이 다른 탭 또는 반대 패널에 반영됨 |
| 확장자 숨김 | 표시명 변경이 실제 파일 경로·작업 대상에 영향을 줌 |
| 숨김 토글 | 옵션 변경 후 동일 경로 재조회가 발생하지 않음 |
| 체크박스 | 체크박스와 기존 클릭/Ctrl/Shift 선택 상태가 불일치 |

<!-- PHASE4B_IMPLEMENTATION_START -->

## Phase 4B 감사 기준

**버전:** `2.1.0-alpha.5`

Phase 4B 감사는 탐색 상태 격리, 경로 검증, 세션 복원 안정성에 집중한다. 감사자는 좌우 패널에서 서로 다른 경로를 열고 뒤로/앞으로를 반복한 뒤 탭을 전환해도 히스토리가 섞이지 않는지 확인해야 한다. 또한 존재하지 않는 경로, 파일 경로, 삭제된 빠른 실행 경로를 클릭했을 때 패널 경로가 잘못 확정되지 않아야 한다.

| 감사 항목 | 통과 기준 |
|---|---|
| 히스토리 격리 | 좌/우 패널과 탭 간 `back/forward` 스택이 독립적이어야 한다. |
| Breadcrumb 이동 | 중간 경로 클릭 시 해당 패널만 이동해야 한다. |
| 빠른 실행 | 저장된 경로는 검증 후 활성 패널에만 적용되어야 한다. |
| 세션 복원 | 재시작 후 마지막 탭·패널·경로·보기 설정·히스토리가 복원되어야 한다. |
| 비목표 준수 | 셸 통합, 검색 인덱서, OneDrive 등의 범위 외 기능이 추가되지 않아야 한다. |

<!-- PHASE4B_IMPLEMENTATION_END -->


<!-- PHASE4C_IMPLEMENTED_V2_1_0_ALPHA_6 -->

## Phase 4C 감사 기준 — 고급 검색 및 결과 탭 (2.1.0-alpha.6)

Phase 4C에서는 Windows 11 파일 탐색기의 검색 경험 중 MDI_Cleaner의 이중 패널 구조에 직접 필요한 기능만 선별하여 구현했다. 구현 범위는 현재 패널 경로를 기준으로 한 **고급 검색 패널**, 하위 폴더 포함 여부, 대소문자 구분, 파일·폴더·전체 대상 필터, 최대 결과 수 제한, 진행률 표시, 검색 취소, 그리고 검색 결과를 기존 파일 목록과 별도 상태로 유지하는 **결과 탭**이다. 이 기능은 Phase 4A의 패널별 보기 설정 및 Phase 4B의 탭·패널별 네비게이션 상태와 충돌하지 않도록 `tabId + side + searchId` 기반으로 격리된다.

| 항목 | 확정 구현 내용 | 검증 관점 |
|---|---|---|
| 검색 조건 | `SearchCriteria` 계약에 따라 `searchId`, `tabId`, `side`, `rootPath`, `query`, `includeSubfolders`, `matchCase`, `itemKind`, `maxResults`, `showHidden`을 전달한다. | 프런트엔드 호출과 Rust 명령의 필드명이 일치해야 한다. |
| 검색 실행 | `search_files` Tauri 명령이 파일 시스템을 순회하고 조건에 맞는 항목을 `FileInfo` 호환 구조로 반환한다. | 기존 파일 행 렌더링과 선택 로직을 재사용할 수 있어야 한다. |
| 검색 취소 | `cancel_search` Tauri 명령이 검색 ID별 취소 집합을 갱신하여 다른 탭·패널 검색을 중단하지 않는다. | 동시에 다른 검색 세션이 존재해도 취소 범위가 searchId로 제한되어야 한다. |
| 진행률 | `search-progress` 이벤트가 처리 수, 매칭 수, 현재 경로, 완료 여부를 전달한다. | UI는 활성 검색 ID와 일치하는 이벤트만 반영해야 한다. |
| 결과 탭 | 검색 결과는 일반 폴더 목록과 분리된 `searchResults` 및 `searchResultTabOpen` 상태로 관리한다. | 결과 지우기 후 기존 폴더 목록과 네비게이션 상태가 보존되어야 한다. |
| 비목표 | Windows Search 인덱서, 내용 전문 검색, OCR, 네트워크 검색 최적화, 영구 검색 인덱스는 제외한다. | Phase 4C 범위를 넘어서는 백그라운드 인덱싱 의존성이 없어야 한다. |

> Phase 4C의 핵심 원칙은 **검색을 파일 목록의 확장이 아니라 탭·패널에 종속된 독립 세션으로 취급하는 것**이다. 따라서 검색 결과는 현재 디렉터리 목록을 파괴하지 않으며, 취소 명령도 전역 플래그가 아니라 검색 ID별 상태를 통해 적용된다.

---

## Phase 4D~4F 감사 기준 (2.1.0-alpha.7)

Phase 4D~4F 감사는 미리보기 세이프가드, 썸네일 디스크 캐시 관리, 그리고 비동기 파일 작업 롤백 검증에 초점을 맞춘다.

### 1. 세부 감사 점검표

| 감사 단계 | 대상 기능 | 통과 기준 (Acceptance Criteria) | 실패 조건 |
| --- | --- | --- | --- |
| **Gate 4D** | Details & Preview Pane | - 10MB 초과 텍스트 선택 시 "파일 너무 큼" 경고 노출<br>- 이미지 미리보기 파일이 백그라운드 지연 없이 렌더링됨 | - 10MB 초과 파일 로딩 시 UI 렉 또는 멈춤 현상 발생<br>- 미리보기 토글이 탭/패널 경계를 침범함 |
| **Gate 4E** | Gallery & Thumbnail | - `%APPDATA%/mdi-cleaner/thumbnails/` 경로에 캐시 생성<br>- 이미지 mtime 변경 시 캐시 무효화 및 새 썸네일 생성 | - 썸네일 무한 로딩 발생<br>- 원본 내용 수정 후 재진입 시 구버전 썸네일이 계속 표시됨 |
| **Gate 4F** | Archive & Windows Share | - 압축 도중 `cancel_file_op` 호출 시 스트림 즉각 해제 및 임시 파일 자동 삭제<br>- 공유 호출 시 explorer.exe 프로세스가 안전하게 강조 구동됨 | - 취소 후에도 찌꺼기 `.zip` 파일이 디스크에 남아 있음<br>- 비-Windows 환경에서 공유 시 무제한 대기/크래시 발생 |

### 2. 빌드 및 배포 사전 체크리스트
- `cargo check`와 `npm run build` 결과 에러가 없어야 한다.
- 모든 파일 I/O는 Windows Long Path prefix `\\?\` 처리가 되어있어야 한다.
- 소스 코드 내부 주석 및 사용자 제공 문서는 UTF-8 한글 포맷을 준수해야 한다.
# 3차 감사 보정 게이트 (2026-08-18)

- scan/archive 사전 열거는 항목별 취소 확인과 진행 callback을 가져야 한다.
- archive 중간 이벤트는 150ms throttle을 적용하고 시작·완료 이벤트는 강제한다.
- 재귀 child는 `symlink_metadata` 기준으로 파일·디렉터리 link/reparse를 모두 거부한다.
- UNC extended path는 `\\?\UNC\server\share` 형식을 사용하고 260자 초과 행동 fixture를 통과해야 한다.
- Phase 4E는 가상 갤러리·버전 캐시 범위로 감사하며 Phase 4E.2 후속 범위를 완료로 오인하지 않는다.
- CI는 npm test/build/audit, cargo fmt/test/clippy, RustSec를 모두 실행한다.
- `AR-001` 인간 승인 전 전체 디스크 WebView 보안 gate는 HOLD다.
