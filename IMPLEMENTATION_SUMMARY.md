# MDI Cleaner 시스템 구현 요약서 (IMPLEMENTATION_SUMMARY.md)

## 2026-09-08 2차 통합 감사 수정 현황

수정 범위·각 finding 판정·실행 및 미실행 경계는 `docs/multi_audit/2/remediation_plan.md`와 `remediation_evidence.md`가 정본이다. no-replace/root mutation, ZIP namespace, scan 누락·취소, close admission/deadline, 검색/thumbnail/keyboard와 package cleanup에 변경이 있다. 전체 감사 판정은 HOLD를 유지하며 이전 exact-artifact 승인은 새 source에 전이하지 않는다.

이 문서는 **MDI Cleaner**의 전체 런타임 동작 메커니즘, 파일별 아키텍처적 책임, 시스템 분해 정보 및 구현 순서를 기술하여, 신규 개발자가 추가 회의 없이 기능 구현에 나설 수 있도록 이정표를 제시하는 가이드라인(Source of Truth)이다.

---

## 1. 전체 런타임 흐름 (Runtime Flow)
애플리케이션이 구동되고 스캔이 실행되는 전체 흐름은 아래와 같다.

1. **초기화 및 앱 로드**:
   - `main.rs` -> `run_tauri()`가 구동되면서 Tauri 데스크톱 웹 뷰 셸을 생성하고 28개의 커맨드 핸들러를 등록한다. main WebView permission은 실제 프런트 호출 27개만 허용한다.
   - 프론트엔드(`App.svelte`) 로드 시 `globals.js`로 전역 변수를 선언하고, `i18n.svelte.js`의 저장된 다국어 정보에 따라 UI를 렌더링한다.
2. **트리 탐색 및 폴더 포커스**:
   - 사용자가 `FolderTree`에서 폴더를 누르면 `onTreeSelect` 함수를 타고 활성 패널(Active Pane)의 경로(`leftPath` 또는 `rightPath`)가 변경된다.
   - 각 패널(`FilePane`)은 백엔드 `list_directory` 커맨드를 호출하여 경로 하위 파일 목록을 획득하고 반응성 변수에 상태를 할당한다.
3. **유사도 스캔 작동**:
   - `startScan(tabId, side, path)` 호출 시, 프론트엔드는 해당 탭의 `leftScan` 또는 `rightScan`에 신규 `scanId`를 기록하고 백엔드 `prepare_scan(scanId)`을 거쳐 `scan_path(scanId, path, tabId, side)` 비동기 커맨드를 호출한다.
   - **Stage 1 (Scan & Hash)**: `scanner.rs`가 각 경로 성분의 symlink/reparse를 거부하며 파일을 열거하고, 고해상도 identity cache 검사 후 신규/변경 파일 전체를 스트리밍 `xxh3_128` 해싱한다. 진행 상태는 최대 150ms 간격의 `scan-progress` 이벤트로 발송된다.
   - **Stage 2 (Similarity Grouping)**: `similarity.rs` 모듈이 실행되어 해시 일치 완전 중복(Phase 1), 인버티드 인덱싱(Phase 2), Rayon 병렬 Jaccard+Levenshtein 유사도 계산 및 Union-Find 병합(Phase 3)을 순차 구동한다. 진행률은 `scan-grouping` 이벤트로 발송된다.
   - **Cache Save**: 최종 그룹핑 통계 결과를 zstd 압축 데이터로 APPDATA 캐시 폴더에 저장하고 프론트엔드로 `ScanResult`를 반환한다.
4. **결과 정리 및 삭제**:
   - 프론트엔드는 `ScanView`로 전환되어 그룹핑 리스트를 화면에 렌더링한다.
   - `autoSelectDuplicates` 버튼을 누르면 내부 최적 단일 패스 루프에 의해 원본 제외 복사본 파일들이 일괄 선택된다.
   - 사용자가 삭제를 요청하면 backend protected-root와 현재 identity를 검증한 뒤 `trash` 크레이트로 시스템 휴지통에 이동한다. 앱 내 복원 API는 제공하지 않으며 수동 휴지통 복원 정책을 UI와 문서에 동일하게 표시한다.

---

## 2. 시스템 분해 및 파일별 책임 명세 (System Decomposition)

### 2.1 Rust 백엔드 책임 명세

| 파일 경로 | 시스템 모듈 | 아키텍처적 책임 및 핵심 역할 |
| --- | --- | --- |
| [main.rs](file:///c:/LocalDev/rust/MDI_Cleaner/src-tauri/src/main.rs) | `Main App & IPC` | Tauri 진입점, 28개 커맨드 등록·27개 main WebView 허용, OS picker session grant, worker 격리, 작업 ID별 취소, 공통 경로 serializer, staging 롤백과 자원 한도를 담당한다. |
| [engine/mod.rs](file:///c:/LocalDev/rust/MDI_Cleaner/src-tauri/src/engine/mod.rs) | `Engine Module Exporter` | 하위 엔진 서브모듈(`cache`, `model`, `scanner`, `similarity`)의 빌드 구성 및 공개 인터페이스 정의 |
| [engine/model.rs](file:///c:/LocalDev/rust/MDI_Cleaner/src-tauri/src/engine/model.rs) | `Data Model Structs` | `FileEntry`, `Stats`, `ScanResult` 등 IPC 통신 시 직렬화될 공통 핵심 데이터 구조 선언 |
| [engine/cache.rs](file:///c:/LocalDev/rust/MDI_Cleaner/src-tauri/src/engine/cache.rs) | `Bounded Zstd Cache Engine` | APPDATA의 JSON+zstd schema v2를 크기 제한으로 decode하고 고해상도 identity, atomic write, 파일 수·총량 eviction을 처리한다. |
| [engine/scanner.rs](file:///c:/LocalDev/rust/MDI_Cleaner/src-tauri/src/engine/scanner.rs) | `File Scanner & Hasher` | no-follow 디렉터리 열거, 파일 전체 스트리밍 `xxh3_128`, Windows file identity 수집, `scanId`별 취소 감시, 고해상도 cache hit 검증 및 150ms 진행 throttle을 담당한다. |
| [engine/similarity.rs](file:///c:/LocalDev/rust/MDI_Cleaner/src-tauri/src/engine/similarity.rs) | `Grouping Engine` | 3단계 그룹핑 파이프라인 제어. 완전 일치 매칭, 토큰화, 역색인(Inverted Index) 생성, Rayon 병렬 Jaccard+Levenshtein 유사도 계산 및 Union-Find 그룹 병합 알고리즘 구현 |

### 2.2 Svelte 5 프론트엔드 책임 명세

| 파일 경로 | 시스템 모듈 | 아키텍처적 책임 및 핵심 역할 |
| --- | --- | --- |
| [App.svelte](file:///c:/LocalDev/rust/MDI_Cleaner/src/App.svelte) | `Root Layout Shell` | 전체 데스크톱 윈도우 프레임 정의, 듀얼 패널(`left`/`right`) 관리, 리사이저 마우스 드래그 핸들러, 멀티 탭 생성/닫기 상태 관리 및 탭별 `ScanSessionState` 생성·갱신 책임. 루트 전역 `scanSide/scanPath` 렌더링 상태는 제거 대상이다. |
| [components/ScanView.svelte](file:///c:/LocalDev/rust/MDI_Cleaner/src/components/ScanView.svelte) | `Scan View Component` | run ID별 스캔 진행, bounded virtual 그룹 렌더링, exact 항목만의 자동 선택, 검증된 휴지통 이동, 반대 패널 전송을 담당한다. 이벤트와 결과는 현재 run/owner가 일치할 때만 반영한다. |
| [components/FilePane.svelte](file:///c:/LocalDev/rust/MDI_Cleaner/src/components/FilePane.svelte) | `File Manager Pane` | 디렉토리 목록 가상 렌더링, 키보드 탐색, 패널별 job 진행/취소, 클립보드 및 반대 패널 직접 복사·이동을 담당한다. |
| [components/FolderTree.svelte](file:///c:/LocalDev/rust/MDI_Cleaner/src/components/FolderTree.svelte) | `Folder Tree Sidebar` | 표준 root와 OS picker session root, grant 철회, 하위 폴더 탐색, 트리 copy/move 진행·취소를 담당한다. |
| [lib/i18n.svelte.js](file:///c:/LocalDev/rust/MDI_Cleaner/src/lib/i18n.svelte.js) | `i18n Localization` | Svelte 5 Reactive Store 기반 5개 국어(한/영/일/중번/중간) 번역 리소스 사전 및 `t()` 번역 함수 선언 |
| [lib/tauri.js](file:///c:/LocalDev/rust/MDI_Cleaner/src/lib/tauri.js) | `Tauri API Bridge` | Tauri v2 전역 객체 유무 판정 후 `invoke` 및 `listen` 기능을 수행하는 안전 래퍼 브리지 구현 |
| [lib/utils.js](file:///c:/LocalDev/rust/MDI_Cleaner/src/lib/utils.js) | `UI Helpers` | 바이트 크기 포맷팅(`formatSize`), 파일 날짜 변환 등 공통 헬퍼 |

---

## 3. 핵심 계약 사양 (Contract Signatures)
### 3.1 백엔드 런타임 API 시그니처 (Tauri Bridge)
- `prepare_scan(scanId: string) -> Promise<void>`
- `scan_path(scanId: string, path: string, tabId: string, side: "left" | "right") -> Promise<ScanResult>`
- `cancel_scan(scanId: string) -> Promise<void>`
- `copy_files(jobId: string, sources: string[], destDir: string, onConflict: string) -> Promise<FileOpResult>`
- `move_files(jobId: string, sources: string[], destDir: string, onConflict: string) -> Promise<FileOpResult>`
- `cancel_file_op(jobId: string) -> Promise<void>`
- `delete_items(paths: string[]) -> Promise<FileOpResult>`
- `get_item_properties(path: string) -> Promise<ItemProperties>`
- `grant_external_root() -> Promise<SystemPath | null>`
- `revoke_external_root(path: string) -> Promise<void>`

copy/move 진행 UI는 각 작업 진입점이 생성한 `jobId`를 소유하고 `file-op-progress` 중 일치하는 job만 소비한다. 5·6차 제품 결정에 따라 main WebView의 release 파일 IPC는 Desktop/Documents/Downloads와 Rust OS picker가 현재 프로세스에 등록한 session root만 허용한다. canonical `\\?\` 경로는 일반 DOS/UNC 표기로 변환해 프런트에 반환한다.

`FileOpResult.completedPaths`는 move/delete에서 실제로 소비된 원본 경로를 뜻한다. FilePane·FolderTree의 cut 클립보드와 ScanView는 이 집합만 제거하고, 취소·skip·오류·원본 삭제 실패로 `partial`이 된 경로는 재시도할 수 있도록 남긴다.

### 3.2 프론트엔드 활성 owner 명령 라우터
```javascript
commandRouter.register(
    { tabId, side, view: 'files' | 'scan' },
    { copy, cut, paste, delete, rename, newFolder, refresh }
)
```

라우터는 registration generation을 부여하고 최신 owner 하나만 유지한다. 이전 view의 cleanup은 generation이 다른 새 owner를 제거하지 않으며 editable target 또는 modal focus에서는 파일 shortcut을 중단한다.

---

## 4. 코어 알고리즘 튜닝 규칙 (similarity.rs)
- **파일명 정규화**: Jaccard 비교 시 영문은 소문자로 강제 변환하며, 유니코드 범위의 한글/일어/중국어는 손실 없이 통과시켜 토큰을 추출한다.
- **인버티드 인덱싱**: 토큰별 최대 512개 파일과 scan당 최대 1,000,000쌍을 상한으로 두고 공통 토큰 후보만 비교한다. 상한을 넘는 분포는 `complete: false` warning으로 반환하며 후보를 무제한 materialize하지 않는다.

## 1차 멀티 감사 보정 구현 경계 (2026-08-31)

| 경계 | 책임 |
| --- | --- |
| `engine/scanner.rs` | no-follow 열거, 전체 스트리밍 hash, 현재 identity 수집, cache hit 검증 |
| `engine/similarity.rs` | exact/heuristic 분리, token/pair budget, 150ms 진행 throttle, incomplete warning |
| `engine/cache.rs` | JSON+zstd v2, decoded/compressed cap, atomic write, eviction |
| `main.rs` | protected/verified delete, session root identity, conflict correlation, cross-volume digest, archive free-space와 crash residue 보존, trusted Windows Shell |
| App/TabGroup command router | 최신 `{tabId, side, view, generation}` 하나에만 Ribbon/shortcut 명령 전달 |
| FilePane/ScanView/FolderTree | request/run/job ID 소유, 결과 generation 검사, unmount cancel, 공통 결과·확인 표시 |
| Modal/list/tree/tab UI | WAI-ARIA APG focus·keyboard·role semantics와 live progress 제공 |
| CI/build | immutable install/locked build, WinApp CLI 기반 실제 Tauri UI Automation, high-risk integration, package smoke를 실패 gate로 실행 |

구현·검증 결과와 남은 환경 증거는 `docs/multi_audit/1/re_audit_execution_log_1.md` 및 `re_audit_report_1.md`에 기록했다.
- **편집 거리 상한**: Levenshtein 연산은 두 파일 중 더 긴 이름 길이의 30%를 연산 한계선으로 강제하고 초과 시 즉시 포기하여 속도를 높인다.

---

## 5. 유지보수 및 확장 규칙
- **새로운 언어 리소스 추가 시**: `i18n.svelte.js` 내의 번역 사전 `TR` 객체에 신규 언어 코드를 키로 하여 명시된 공통 키 목록에 대한 번역문을 누락 없이 입력하고, `LANGUAGES` 상수에 노드를 추가해야 한다.
- **Tauri 커맨드 확장 시**: `main.rs`에 함수 선언 후 반드시 `to_long_path` 유틸을 경유하도록 설계하고, `run_tauri` 핸들러 목록에 이름을 명시적으로 선언해야 오동작을 피할 수 있다.

---

## 6. Phase 3A 구현 순서: 탭별 유사도 분석 세션 격리
Phase 3A는 코드 작성 전에 문서로 동결된 구조 변경이며, 아래 순서 외의 우회 구현은 허용하지 않는다.

| 순서 | 대상 파일 | 구현 내용 | 완료 검증 |
| --- | --- | --- | --- |
| 1 | `App.svelte` | `createEmptyScanSession()`과 `TabState.leftScan/rightScan` 초기값을 추가하고 기존 전역 `scanSide/scanPath`를 제거한다. | 새 탭 생성 시 두 패널 모두 `phase: "idle"`이다. |
| 2 | `TabGroup.svelte` | 렌더링 분기를 `activeTab.leftScan.active`, `activeTab.rightScan.active` 기준으로 변경한다. | Tab A 스캔 결과 표시 중 Tab B 클릭 시 Tab B 패널이 독립 렌더링된다. |
| 3 | `Ribbon.svelte`, `FolderTree.svelte`, `FilePane.svelte` | 모든 스캔 진입점이 `startScan(tabId, side, path)`를 호출하도록 정규화한다. | 경로만 넘기는 `window.__mdi_startScan(path)` 직접 호출이 남아 있지 않다. |
| 4 | `ScanView.svelte` | `session`, `scanId`, `onSessionChange`, `onClose` 계약으로 변경하고 내부 선택·정렬·필터 상태를 세션 또는 명시적 로컬 상태로 분리한다. | 스캔 결과 선택 상태가 탭 전환 후 유지되고 다른 탭에는 복제되지 않는다. |
| 5 | `main.rs`, `scanner.rs` | `prepare_scan(scanId)`, `cancel_scan(scanId)`, `scan_path(scanId, path, tabId, side)`로 세션 ID를 전달하고 이벤트 payload에 포함한다. | Tab B 취소가 Tab A 진행률 또는 결과를 취소하지 않는다. |
| 6 | 통합 검증 | `npm run build`, `npx tauri dev` 수동 시나리오를 수행한다. | spec.md 16.3의 6단계 검증을 모두 통과한다. |

### 6.1 구현 금지 항목
`scanSide`, `scanPath`, `scanFiles`, `selectedScanIds`와 같이 탭 ID 없이 루트에 존재하는 스캔 화면 상태는 새로 만들지 않는다. 단, 하위 호환을 위한 `window.__mdi_startScan` 래퍼는 내부에서 즉시 `activeTabId`와 `activePane`을 해석하여 `startScan(activeTabId, activePane, path)`로 위임하는 경우에만 허용한다.
---

## Phase 4 — Windows Explorer UX 선별 이식 구현 요약

Phase 4 구현은 Phase 3A에서 확정한 탭별 스캔 세션 격리 구조를 일반 파일 탐색 UI 상태까지 확장하는 작업이다. 핵심 원칙은 `FilePane.svelte`에 표시 옵션을 몰아넣더라도 실제 상태 소유권은 `TabState.{left,right}` 또는 명시적인 패널 설정 객체에 두는 것이다.

| 단계 | 주요 파일 | 책임 | 산출물 |
|---|---|---|---|
| Phase 4A | `src/App.svelte`, `src/components/FilePane.svelte`, `src/components/Ribbon.svelte`, `src-tauri/src/main.rs` | 보기 모드와 표시 옵션 상태를 탭·패널별로 연결하고 `list_directory` 옵션을 확장한다. | `PaneViewSettings`, 보기 버튼, 숨김/확장자/체크박스 토글 |
| Phase 4B | `src/App.svelte`, `src/components/FolderTree.svelte`, `src/components/FilePane.svelte`, 설정 저장 모듈 | Breadcrumb, Quick access, 탭 세션 복원을 구현한다. | `BreadcrumbSegment`, `QuickAccessEntry`, 세션 복원 저장소 |
| Phase 4C | `src/components/SearchPanel.svelte`, `src/components/TabGroup.svelte`, Rust 검색 엔진 | 조건 검색, 필터, 결과 탭을 비동기 작업으로 분리한다. | `SearchQueryState`, `search-progress`, `cancel_advanced_search` |
| Phase 4D | `src/components/DetailsPane.svelte`, `src/components/PreviewPane.svelte`, `src-tauri/src/engine/model.rs` | 선택 항목 메타데이터와 안전한 미리보기를 제공한다. | `PreviewPaneState`, 미리보기 제한 정책 |
| Phase 4E | `src/components/GalleryView.svelte`, `src/lib/virtual-gallery.js`, Rust 썸네일 캐시 | 가시 영역 가상 갤러리와 파일 버전 캐시를 제공한다. | 썸네일 캐시, 가상 갤러리, bounded queue |
| Phase 4F | Rust ZIP 엔진, 진행률 이벤트, Windows Shell open 어댑터 | ZIP staging/free-space와 crash residue 보존 정책, 탐색기에서 보기 기능을 격리한다. | `archive-progress`, 취소 가능한 ZIP 작업 |

### 구현 순서 원칙

Phase 4A는 사용자에게 즉시 보이는 표시 옵션이지만 동시에 이후 단계의 상태 격리 기반이다. 따라서 `ViewMode`와 표시 토글의 저장소를 먼저 안정화한 뒤 Breadcrumb, Quick access, 검색, 미리보기, 갤러리 순서로 확장한다. 검색과 압축은 `queryId`, `archiveJobId`로 격리한다. 썸네일은 별도 job ID 대신 파일 버전 키, 가시 대기열 pruning, 현재 generation 검사를 사용한다. 갤러리 내부 유사도 그룹 비교와 독립 썸네일 취소는 Phase 4E.2로 이관한다.

### 파일별 구현 책임

| 파일 또는 모듈 | Phase 4 책임 |
|---|---|
| `App.svelte` | 탭별 좌우 패널의 보기 설정, Quick access 설정, 세션 복원 루트 상태를 소유한다. |
| `TabGroup.svelte` | 활성 탭과 패널에 맞는 FilePane, ScanView, SearchResultView, GalleryView를 선택적으로 렌더링한다. |
| `FilePane.svelte` | 보기 모드별 리스트/타일/아이콘 UI와 Breadcrumb, 체크박스 선택을 제공한다. |
| `Ribbon.svelte` | 현재 활성 패널에 대한 명령만 발생시키며 전역 표시 상태를 직접 변경하지 않는다. |
| `FolderTree.svelte` | Quick access와 드라이브 트리를 분리하고 즐겨찾기 경로 이동을 담당한다. |
| `src-tauri/src/main.rs` | 표시 옵션이 포함된 목록 조회, 검색, 미리보기, 압축 명령을 IPC로 노출한다. |
| `src-tauri/src/engine/model.rs` | `DirEntry`, 검색 결과, 미리보기, 썸네일, 압축 진행률 타입을 직렬화 가능하게 정의한다. |


## Phase 4A 구현 완료 요약

**Phase 4A 보기 옵션 1차 이식이 구현되었다.** `src/App.svelte`는 각 탭의 `leftViewSettings`와 `rightViewSettings`를 생성·보유하고, `src/components/Ribbon.svelte`는 활성 패널의 보기 설정만 변경하는 명령 표면을 제공한다. `src/components/TabGroup.svelte`는 탭·패널별 설정을 `FilePane`으로 전달하며, `src/components/FilePane.svelte`는 보기 모드 클래스, 체크박스 컬럼, 확장자 표시 제어, 숨김 항목 재조회 트리거를 담당한다. `src-tauri/src/main.rs`의 `list_directory`는 `ListDirectoryOptions.showHidden`을 수신하여 Windows 숨김 속성과 도트 파일 규칙을 기준으로 표시 여부를 결정한다.

| 파일 | 변경 요약 |
|---|---|
| `src/App.svelte` | `PaneViewSettings` 기본값과 탭·패널별 갱신 함수 추가 |
| `src/components/Ribbon.svelte` | Details/List/Icons, Hidden, Ext, Checkboxes 보기 명령 추가 |
| `src/components/TabGroup.svelte` | 좌/우 `FilePane`에 독립 보기 설정 전달 |
| `src/components/FilePane.svelte` | 숨김 재조회, 확장자 렌더링, 체크박스 선택, 보기 모드 CSS 적용 |
| `src-tauri/src/main.rs` | `list_directory(path, options)` 계약과 숨김 항목 필터링 추가 |

<!-- PHASE4B_IMPLEMENTATION_START -->

## Phase 4B 구현 요약

**버전:** `2.1.0-alpha.5`

Phase 4B 구현으로 MDI_Cleaner는 Windows 11 파일 탐색기형 경로 이동 UX 중 핵심 생산성 요소를 갖추게 되었다. `App.svelte`는 탭별·패널별 탐색 히스토리와 세션 복원을 담당하며, `FilePane.svelte`는 Breadcrumb 주소바와 검증 기반 이동을 담당한다. `FolderTree.svelte`는 빠른 실행 목록을 관리하고, Rust 백엔드는 `validate_path` 명령으로 경로의 존재성과 디렉터리 여부를 확인한다.

<!-- PHASE4B_IMPLEMENTATION_END -->


<!-- PHASE4C_IMPLEMENTED_V2_1_0_ALPHA_6 -->

## Phase 4C 구현 요약 — 고급 검색 및 결과 탭 (2.1.0-alpha.6)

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

## Phase 4D~4F 시스템 세부 구현 요약 (2.1.0-alpha.7)

본 장은 `AI_IMPLEMENTATION_DOC_STANDARD.md`에 근거하여 Phase 4D~4F 신규 기능의 Rust 백엔드 스레드 제어, 데이터 전송 흐름 및 프론트엔드 비동기 연동 메커니즘을 상세히 명세한다.

### 1. 비동기 썸네일 생성 및 캐싱 라이프사이클 (Phase 4E)

```
[GalleryView/PreviewPane] ──(invoke: get_thumbnail)──> [main.rs (Tauri Command)]
                                                             │
   ┌─────────────────────────────────────────────────────────┘
   ▼
[Mtime & Path 해시 확인]
   ├─ 캐시 파일이 존재함 (Hit) ──> 캐시 파일 읽기 ──> Base64 인코딩 ──> 응답 반환
   └─ 캐시 없음 (Miss) ─────────> [Image Decoding Task (rayon 스레드)]
                                         │
                                         ▼
                                   [120x120 축소] ──> PNG 인코딩
                                         │
                                         ├─> 캐시 디렉터리에 저장
                                         └─> Base64 변환 후 응답 반환
```

- **디스크 캐시 정합성**: 캐시 파일명의 키는 `path` 문자열과 파일의 `modified_time` (Unix timestamp) 값을 결합한 후 `xxh3_128` 해시를 취하여 결정한다. 이를 통해 파일 내용이 변경(Mtime 갱신)되면 즉시 구버전 캐시가 무효화된다.
- **성능 안전성**: 백엔드 이미지 처리는 Tauri 메인 IPC 스레드를 블록하지 않도록 `tokio::task::spawn_blocking` 또는 `rayon::spawn`을 이용해 전용 CPU 풀로 연산 부하를 위임한다.

### 2. 비동기 ZIP 압축 및 해제 취소 메커니즘 (Phase 4F)

```
[컨텍스트 메뉴: 압축] ──(invoke: compress_files)──> [main.rs (spawn_blocking Thread)]
                                                             │
                                                             ▼
                                                [ZipWriter 생성 및 순회]
                                                ├── 64KB 단위 버퍼 스트림 기록
                                                ├── `file-op-progress` 이벤트 emit
                                                └── [취소 플래그 실시간 체크]
                                                          │
                                         ┌────────────────┴────────────────┐
                                   [Cancel = false]                  [Cancel = true]
                                         │                                 │
                                    (루프 계속)                       (루프 브레이크)
                                                                           │
                                                                           ▼
                                                                  [임시 ZIP 파일 삭제]
                                                                  [FILE_OP_CANCELLED 반환]
```

- **임시 파일 롤백**: 압축이 완료되기 전 사용자가 `cancel_archive_job(jobId)`을 호출하거나 에러가 발생하면 부분 ZIP staging 파일을 제거한다.
- **버퍼 크기 통일**: 모든 스트림 아카이빙 작업은 `ARCHIVE_BUFFER_SIZE`인 `65,536` 바이트 단위 버퍼를 경유하여 파일 시스템 부하를 억제한다.

### 3. 파일 미리보기 용량 세이프가드 (Phase 4D)

- **텍스트 로딩 제한**: 텍스트 미리보기(`read_text_file` API) 호출 시 백엔드는 지정 파일의 크기를 먼저 측정하여, `10,485,760` 바이트(10MB)를 초과할 경우 실제 데이터를 디스크에서 로딩하지 않고 즉시 `Err("FILE_TOO_LARGE")`를 응답하여 메모리 부족(OOM) 오류를 차단한다.
- **프론트엔드 에러 매핑**: 프론트엔드 `PreviewPane.svelte`는 이 오류 스트링을 수신하면 에러 경고 다이얼로그나 붉은색 안내 텍스트로 전환하여 사용자에게 상태를 알린다.

---

## 2차 감사 수정 구현 요약 (2026-08-18)

- `main.rs`: 모든 주요 장시간 작업을 blocking worker로 격리하고 절대 경로 경계, 파일·디렉터리 staging, 작업 ID별 archive 취소·진행률, ZIP/이미지 자원 예산을 구현했다.
- `FilePane.svelte`: 실행 중 검색 세션의 ID·취소·promise를 탭·패널별로 보존하고 탭 닫기 정리를 추가했다.
- `PreviewPane.svelte`: selection generation 검사를 추가해 늦은 비동기 응답을 폐기한다.
- `GalleryView.svelte`, `virtual-gallery.js`: 가상 행과 overscan, 최대 4개 썸네일 대기열, 파일 버전 키를 적용했다.
- `i18n.svelte.js`: Phase 4 표시 문자열을 한국어·영어·일본어·중국어 번체·중국어 간체에 동일 키로 추가했다.
- `tests/project-contracts.test.mjs`, `.github/workflows/quality.yml`: Node 계약 테스트 10건과 Rust 회귀 테스트 10건으로 문서·IPC·버전·Phase 4F i18n·100k 가상화·ZIP EOCD 사전 예산·재귀 경계를 자동화했다.

과거 2차 감사 시점의 미실행 상태는 8차 run으로 대체됐다. 실제 100k full-content scan, Icons DnD, job remount replay, portable/NSIS install/start/uninstall cleanup은 체크인된 gate와 보존 artifact로 검증됐다.

## 3차 감사 수정 구현 요약 (2026-08-18)

- `engine/scanner.rs`: no-follow 수집 단계부터 scan ID 취소를 확인하고 시간 기반으로 제한된 진행률을 보고한다.
- `main.rs`: 압축 입력을 취소 가능하게 사전 열거하며 항목·단일·총량 예산을 적용한다. archive 중간 이벤트는 150ms throttle을 사용한다.
- `main.rs`: 재귀 child의 symlink/reparse를 거부하고 UNC를 `\\?\UNC\` 형식으로 변환한다.
- `request-generation.js`, `search-session-store.js`: preview race와 탭·패널 검색 격리를 행동 테스트 가능한 순수 모듈로 분리했다.
- 전체 Svelte UI 사용자 문자열을 5개 언어 사전으로 외부화하고 MenuBar 언어 선택기를 추가했다.
- `tests/browser/GalleryHarness.svelte`: 양쪽 100,000항목 실제 가상화 검증 표면을 제공한다.
- `.github/workflows/quality.yml`: rustfmt와 npm audit를 merge 전 품질 gate에 포함한다.

## 10차 감사 수정 구현 요약 (2026-08-31)

- `tab-close-coordinator.js`: 서로 다른 탭 close를 전역 FIFO로 직렬화하고 첫 `await` 전에 tab ID를 예약한다. `tabs.length - reservations.size > 1`인 요청만 승인하고 transaction 완료 뒤 남은 탭과 `activeTabId`를 다시 계산한다.
- `App.svelte`, `TabGroup.svelte`: mouse ×, tab Delete, Ctrl+W, programmatic close를 coordinator 하나로 연결했다. 예약 중인 close와 최소 탭 수를 위반하는 추가 close 버튼은 비활성화하며 `mdi-tab-lifecycle-state`가 탭 수·active 유효성·reservation 해제를 행동 테스트에 제공한다.
- `main.rs`: debug E2E에서 실제 취소 플래그를 먼저 기록하고 cancel ack만 제한 시간 동안 지연하는 `MDI_E2E_CANCEL_ACK_DELAY_MS`를 추가했다. release 빌드에는 이 주입 경로가 없다.
- `interaction-policy.test.mjs`: delayed barrier 동안 서로 다른 세 close가 FIFO peak 1로 실행되고 한 탭과 유효 active ID를 남기는 회귀 테스트를 추가했다.
- `test-r8-lifecycle-e2e.ps1`, `test-r9-lifecycle-e2e.ps1`: 4탭에서 mouse ×, tab Delete, UIA programmatic Invoke를 같은 cancel-ack barrier에 넣는다. 전역 이름 탐색과 setup용 SendKeys를 제거하고 `tabId + side + logical index + expected name`과 정확 tab-add ID를 사용한다.
- 정본 session `session-20260831-162506-883`은 동일 debug binary에서 positive 3회 모두 `count=1; valid=true; reserved=0`을 기록했고 cancel-reject 음수 주입도 non-zero로 종료했다.

## 11차 감사 수정 구현 요약 (2026-08-31)

- `App.svelte`: lifecycle 진단 state에 `reservedIds`, bounded `committedIds`, hydration terminal을 추가했다. E2E는 Windows UIA tree의 늦은 갱신을 commit 근거로 사용하지 않고 App coordinator ledger를 정본으로 사용한다.
- `test-r8-lifecycle-e2e.ps1`: mouse ×, tab Delete, UIA Invoke마다 tab ID, 요청·focus·acceptance·reservation·commit·오류·timestamp·lifecycle state를 즉시 artifact에 기록한다. Delete는 exact keyboard focus를 확인하고 각 입력은 해당 reservation ID를 bounded wait한다.
- `test-r11-concurrent-e2e.ps1`: concurrent-only profile을 동일 binary로 3 session×3 pass 실행한다. 정본 batch `batch-20260831-172041-965`은 9/9 PASS, 27/27 입력 acceptance/commit, Delete focus 9/9, 총 144,663ms를 기록했다.
- session grant runtime은 invalid identity grant를 유효 UI 목록에서 제외하되 tombstone으로 유지한다. unrelated path validation은 이를 제거하지 않으며 해당 root 후속 요청은 계속 `SESSION_GRANT_IDENTITY_CHANGED`를 반환한다.
- Rust grant 보안 테스트는 `GrantTestIsolation`이 global grant snapshot을 비우고 `Drop`에서 복원한다. poisoned serial lock은 다음 획득에서 복구하므로 한 assertion failure가 후속 테스트를 연쇄 실패시키지 않는다.
- `test-r11-grant-stability.ps1`: 8개 high-risk test를 8 thread로 실행하는 test binary를 외부 병렬도 4로 100회 반복했다. 정본 run은 첫 iteration부터 800/800 PASS, 총 6,551ms였다.
- `tests/.runtime/r10-readiness-diagnose`의 WebView profile 141개/9,994,891 bytes를 Windows 휴지통으로 이동했고 최종 project runtime recursive file/byte는 0이다.

## 12차 감사 수정 구현 요약 (2026-08-31)

- `App.svelte`: close commit의 `context.source`를 받아 Svelte `tick()` 이후 결과 active tab 버튼에 focus한다. 20 frame bounded retry와 generation 검사를 사용해 연속 close의 늦은 중간 focus 복원을 폐기한다.
- lifecycle ledger는 tab IDs, active/commit/reservation, focus source/target/restored를 최대 32 commit 범위로 제공한다. `role=status`를 제거하고 `role=group`, `aria-live=off`로 바꿔 screen-reader live announcement와 분리했다.
- `test-r8-lifecycle-e2e.ps1`: mouse close-button, tab Delete, Ctrl+W, UIA Invoke를 독립 앱 instance에서 실행하고 App tab IDs, UIA TabItem IDs, SelectionItem, focused automation ID, ledger non-live 상태가 10초 안에 수렴해야 PASS한다.
- WebView2 UIA Invoke는 DOM에 button click transport로 투영되므로 App focus source는 `mouse-x`로 정규화하고 artifact에 실제 input transport와 reported focus source를 함께 기록한다.
- 정본 batch `batch-20260831-182720-458`은 동일 binary에서 3 session×3 pass, focus convergence 36/36, selected/focus/non-live 36/36을 통과했다. 수렴 시간은 102–155ms, 평균 127.5ms였다.
- Rust session-grant 안정성 gate도 현재 worktree에서 100 iterations·800/800을 유지했다.

## 13차 감사 물리 gate 구현 요약 (2026-08-31)

- verified-delete의 handle/PIDL recycle pinning은 Windows 공식 API에서 file ID 결합이 보장되지 않고 delete-sharing을 막은 handle은 recycle도 차단하므로 구현 완료를 주장하지 않았다. 방은호 개발책임자가 안정성 테스트 목적, 디스크 내용의 파일 생성·삭제를 포함한 범위로 2026-08-31까지 잔여 위험을 명시 승인했다.
- `physical-tests` Cargo feature는 기본 suite와 분리된 실제 장치 테스트 3개를 등록한다. `test-r13-physical-gates.ps1`은 non-system USB removable disk를 확인하고 D:/local 전용 fixture만 생성하며 JSON marker와 cleanup을 보존한다.
- D: SanDisk Ultra/FAT32에서 grant root same-path object 교체가 `SESSION_GRANT_IDENTITY_CHANGED`를 반환했다.
- C: source와 D: target에서 실제 copy/digest 후 source handle의 delete sharing을 차단해 `MOVE_SOURCE_DELETE_FAILED`, source/target 보존과 digest 일치를 확인했다.
- 최초 simultaneous conflict 실행은 FAT32에서 두 staging rename이 모두 success가 되어 overwrite race를 재현했다. file commit을 `MoveFileExW` flags 0 no-replace로 교체한 뒤 재실행에서 winner 1, loser conflict, staging 0을 확인했다.
- 변경 후 R12 UIA 3 session×3 pass와 focus convergence 36/36, Rust grant 800/800을 유지했다.
