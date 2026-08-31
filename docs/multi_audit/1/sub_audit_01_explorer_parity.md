# Sub Audit Report

## 1. Audit Metadata

- Audit Turn: 1
- Perspective: Windows 11 File Explorer 기능 동등성, 파일 관리자 제품 계약, 문서-구현 정합성
- User Goal: 파일 편집기의 Windows 11 파일 탐색기 수준 동등성, 키보드/파일 선택 단축키 정상 동작, 파일 관리 안전성과 신뢰성, 마우스·키보드 조작 완성도 감사
- Audit Basis: Standard-backed / Goal-driven
- Standard Path: `C:\LocalDev\rust\MDI_Cleaner\AI_AUDIT_DOC_STANDARD.md`
- Report Contract: `C:\Users\temp\.codex\skills\multi-audit\references\report-contract.md`
- 판단 기준: Windows 전체 복제가 아닌 “기본 파일 관리자 체급”을 기준으로, 제품 문서가 선별 이식 또는 비목표로 명시한 기능은 별도 분류했다.

## 2. Assigned Scope

- 포함: `spec.md`, `designs.md`, `README.md`, `IMPLEMENTATION_SUMMARY.md`, `BUILD_GUIDE.md`, `DESIGN_DECISIONS.md`, `CHANGELOG.md`, `LESSONS_LEARNED.md`, `audit_roadmap.md`, `package.json`, Vite/Tauri 설정, Svelte UI, Rust IPC·파일 작업·아카이브 코드, 테스트와 검증 명령
- 중점 표면: Home/Quick access/드라이브/네트워크/Breadcrumb/뒤로·앞으로, 탭과 세션 복원, 검색, 보기·숨김·확장자·체크박스·정렬, Details/Preview/Gallery, 파일 작업·휴지통·속성, ZIP/RAR/7z/TAR, 공유, 컨텍스트 메뉴, 마우스 드래그, 키보드와 다중 선택
- 외부 기준은 Microsoft 공식 지원/학습 문서만 사용했다.

## 3. Excluded and Uninspected Scope

- `node_modules`, `target`, `dist`, 생성 아이콘 및 생성 schema는 기능 판정에서 제외했다.
- `docs/multi_audit`, 기존 `audit_report*`, `docs/audit/audit_report_*`, 재감사 실행 로그는 읽지 않았다.
- 실제 사용자 데이터에 대한 삭제·이동·휴지통 검증은 수행하지 않았다.
- 실제 Tauri/WebView UI 상호작용은 실행하지 않았다. 사용자 지시의 안전한 검증 명령 범위(읽기·빌드·테스트·정적 검사)에 따라 소스·계약·정적 테스트로 판정하고, 필요한 런타임 검증은 재감사 방법으로 남겼다.
- Windows Shell의 전체 컨텍스트 메뉴, OneDrive/Microsoft 365/Entra ID/Android 연동은 제품 문서상 비목표이므로 기본 동등성 판정에서 제외했다. 단, “공유”처럼 현재 문서와 구현의 명칭이 충돌하는 부분은 불확실성 또는 finding으로 기록했다.

## 4. Evidence Examined

### 4.1 프로젝트 문서와 설정

- `spec.md:547-666` — Phase 4 선별 이식 범위, 비목표, 상태/API 계약
- `spec.md:669-734` — Phase 4A~4C 구현 범위
- `spec.md:738-898` — Phase 4D~4F 계약, 안전 범위, external-drive session grant, 키보드/가상 목록 계약
- `designs.md:7-93` — 기본 레이아웃, 파일 열기, Undo, 선택·키보드 요구사항
- `designs.md:130-195,213-284,340-409` — Explorer UX 설계, 탐색·검색·Details/Preview/Gallery·아카이브·공유 정책
- `README.md:36-66,525-544` — 사용자 기능 주장과 Phase 4 구현 주장
- `IMPLEMENTATION_SUMMARY.md:7-24,41-52,114-182,186-260` — 구현 책임과 Undo/Phase 4 구현 주장
- `BUILD_GUIDE.md:125-151` — 배포 전 체크리스트와 Phase 4 수동 검증 기대값
- `package.json`, `vite.config.js`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src-tauri/permissions/allow-custom-commands.json`

### 4.2 소스와 테스트

- `src/App.svelte:89-308` — 탭·패널 보기 상태와 세션 복원
- `src/components/TabGroup.svelte:43-176` — 탭과 듀얼 패널 렌더링
- `src/components/FilePane.svelte:205-272,314-535` — 가상 목록, 정렬, Breadcrumb, 뒤로·앞으로, 선택
- `src/components/FilePane.svelte:537-769` — 파일 마우스 드래그·드롭
- `src/components/FilePane.svelte:797-1434` — Quick access 이벤트, 검색, 복사·이동·붙여넣기·삭제·이름 변경·새 폴더·아카이브·공유·컨텍스트 메뉴
- `src/components/FilePane.svelte:1458-1795` — 주소바·검색·목록·Gallery/Preview 연결·키보드 이벤트
- `src/components/FolderTree.svelte:51-265,267-515,518-642` — Quick access, 트리, 트리 작업·삭제·드롭·키보드
- `src/components/Ribbon.svelte:46-129`, `src/components/MenuBar.svelte:6-12` — 작업/보기 리본과 비활성 메뉴바
- `src/components/GalleryView.svelte:49-207` — 가상 갤러리, 썸네일 큐, 선택·키보드
- `src/components/PreviewPane.svelte:47-205`, `src/components/PropertiesDialog.svelte:37-231` — 미리보기와 속성 모달
- `src/components/ContextMenu.svelte:11-61`, `src/components/ConflictDialog.svelte:26-141`, `src/components/FileOpProgress.svelte:23-165`
- `src/components/ScanView.svelte:373-475,605-808,1031-1090` — 스캔 결과 삭제·Undo·선택·키보드
- `src-tauri/src/main.rs:407-569,772-916` — 경로 검증, 시스템 경로, 트리·목록 조회
- `src-tauri/src/main.rs:952-1177,1599-2179` — IPC 경계와 복사·이동·이름 변경·새 폴더
- `src-tauri/src/main.rs:2187-2329` — 휴지통 삭제와 ZIP 정보
- `src-tauri/src/main.rs:2924-3204` — ZIP 압축·해제와 `share_file_windows`
- `tests/project-contracts.test.mjs`, `tests/virtual-keyboard.test.mjs`, `src-tauri/src/main.rs` 내 unit tests

### 4.3 실행한 안전 검증 명령

- `npm test` — 24건 통과
- `npm run build` — Vite production build 성공
- `cargo check` (`src-tauri`) — 성공
- `cargo test` (`src-tauri`) — 25건 통과, 2건 ignored (UNC 관리 공유 및 Windows symlink 권한 필요)
- `cargo clippy --all-targets -- -D warnings` (`src-tauri`) — 성공

### 4.4 Microsoft 공식 기대 기준

- [File Explorer in Windows](https://support.microsoft.com/en-us/windows/experience/fileexplorer/file-explorer-in-windows): Home/Quick access, 네비게이션 창, 공유, Cut/Copy/Paste, View, 검색, 숨김 항목·확장자·체크박스, 컨텍스트 메뉴
- [Use a screen reader to explore and navigate File Explorer in Windows](https://support.microsoft.com/en-us/accessibility/windows/use-a-screen-reader-to-explore-and-navigate-file-explorer-in-windows): 탭·네비게이션 창·콘텐츠 창·툴바의 키보드 순서, Enter 열기, F6, Alt+Left/Right, Ctrl+E, Shift+F10, 다중 선택
- [Keyboard shortcuts in Windows](https://support.microsoft.com/en-us/windows/keyboard-shortcuts-in-windows-dcc61a57-8ff0-cffe-9796-cb9706c75eec): File Explorer의 Ctrl+T/W/Tab, Ctrl+Shift+N, Ctrl+E/F, F2, Delete, Shift+Delete, Alt+Enter/P/Shift+P/Left/Right/Up, Home/End, Shift+F10 등
- [Zip and unzip files](https://support.microsoft.com/en-US/Windows/Experience/Storage-FileManagement/zip-and-unzip-files): Windows 11 24H2의 ZIP/RAR/7z/TAR 지원 및 Extract All

## 5. Findings

### 5.1 Explorer parity matrix

| 작업 표면 | 판정 | 구현 증거와 실제 범위 |
|---|---|---|
| Home/Quick access | 부분 구현 | Quick access 고정·삭제·경로 검증은 `FolderTree.svelte:12-63`과 localStorage에 있다. 그러나 Windows Home의 기본 landing/recent/favorites 섹션이나 Desktop/Documents/Downloads/Pictures/Music/Videos 기본 집합은 없다. `get_system_paths`는 `main.rs:543-568`에서 Desktop/Documents/Downloads와 session grant만 반환한다. |
| 드라이브/네트워크 | 부분 구현·명세 불명확 | OS folder picker로 외장 드라이브/NAS를 session root로 추가할 수 있지만 자동 드라이브/네트워크 위치 목록은 없다. `spec.md:562-572,884-895`는 자동 노출을 제한하는 반면 사용자 목표는 드라이브/네트워크 탐색을 요구하므로 범위 결정을 다시 고정해야 한다. |
| Breadcrumb/주소 입력 | 구현 | `FilePane.svelte:431-472,1482-1514`가 세그먼트와 직접 입력을 제공하고 `validate_path`로 존재·디렉터리 여부를 검증한다. |
| 뒤로/앞으로/상위 | 부분 구현 | 버튼과 패널별 스택은 `FilePane.svelte:453-497`, `App.svelte:104-105`에 있다. Alt+Left/Alt+Right/Backspace/Alt+Up 키와 트리·Quick access 이동의 히스토리 반영은 누락됐다. |
| 탭 | 마우스 구현, 키보드 부재 | `TabGroup.svelte:43-66`에서 선택·추가·닫기를 제공하고 `App.svelte:273-307`에서 경로/보기/히스토리를 복원한다. Ctrl+T/W/Tab/Shift+Tab/Ctrl+1..9 및 닫힌 탭 복원은 없다. |
| 검색 | 부분 구현 | 현재 목록 이름 필터와 현재 폴더 기준 비동기 이름 검색·하위 폴더·대소문자·종류·최대 결과·취소·결과 탭은 `FilePane.svelte:811-902`, `main.rs:243-385`에 있다. 확장자·크기·날짜 조건은 문서에 기대값으로 남아 있으나 구현되지 않았다. 내용/인덱서 검색은 명시적 비목표다. |
| 보기/숨김/확장자/체크박스 | 목록에서는 구현, Gallery에서는 부분 | Details/List/Icons 및 숨김 재조회는 `FilePane.svelte:257-353,1598-1624`, `Ribbon.svelte:71-119`에 있다. Icons 모드의 Gallery는 확장자 표시 토글과 체크박스 상태를 소비하지 않는다(`GalleryView.svelte:166-207`). |
| 정렬 | 마우스 부분 구현 | 이름·크기·날짜·유형 열 클릭 정렬은 `FilePane.svelte:326-350,1608-1623`에 있다. 열 헤더는 키보드 버튼이 아니고 Explorer의 키보드 정렬 흐름을 제공하지 않는다. |
| Details/Preview | 부분 구현 | 이미지/텍스트/다중 선택 요약은 `PreviewPane.svelte:47-205`, 전체 속성은 별도 `PropertiesDialog.svelte:37-231`에 있다. optional pane 안에는 생성·수정·접근일, 공유 상태 등 속성이 없고, Windows Details pane과 동일한 역할은 아니다. |
| Gallery | 부분 구현 | `GalleryView.svelte:18-117`은 가시 영역·overscan·최대 4개 썸네일 큐·버전 키를 제공한다. 파일명/크기만 표시하고 수정일·유사도는 표시하지 않으며, 카드 드래그/체크박스도 없다. 유사도는 `spec.md:866-868`에서 후속 범위로 명시됐다. |
| 열기 | 부재 | 폴더 더블클릭/Enter만 `enterFolder`로 진입하고 파일은 아무 동작도 하지 않는다(`FilePane.svelte:205-214,499-504`). |
| 복사/잘라내기/붙여넣기/이동 | 내부 기능 구현, OS 통합 부분 | `FilePane.svelte:968-1090`, `FolderTree.svelte:289-340`, `main.rs:1599-2117`에서 내부 global clipboard와 job별 진행·취소를 제공한다. OS clipboard와 외부 앱 간 파일 clipboard 계약은 없다. |
| 이름 변경/새 폴더 | 구현 | `FilePane.svelte:1137-1221`, `main.rs:2120-2185`에서 경로 구분자 방지와 인라인 편집/생성을 제공한다. 단축키는 Windows 표준과 어긋난다(A01-F002). |
| 삭제/휴지통 | 부분·안전성 결함 | FilePane 삭제는 확인 후 `delete_items`/`trash`를 사용하지만 `FolderTree` 삭제는 확인 없이 호출한다. 앱 내부 복원 API는 없다. |
| 속성 | 부분 구현 | `get_item_properties`와 속성 모달이 이름·경로·크기·날짜·읽기 전용·재귀 집계를 제공한다(`main.rs:2331-2475`, `PropertiesDialog.svelte:161-223`). Shell 속성 전체·권한/보안 탭·Open with는 없다. |
| 압축/해제 | ZIP만 구현 | staging·취소·자원 한도·진행률을 갖춘 `compress_files`/`extract_zip`은 `main.rs:2924-3194`에 있다. RAR/7z/TAR는 `zip::ZipArchive` 기반이라 지원하지 않는다. |
| 공유 | 실제 Windows Share 부재 | `share_file_windows`는 `explorer /select`를 호출한다(`main.rs:3196-3204`). UI 라벨도 `showInExplorer`이며 Windows Share picker/API가 아니다. |
| 세션 복원 | 부분 구현 | 탭·활성 패널·경로·보기 설정·navigation history·트리 폭을 검증 후 복원한다(`App.svelte:138-155,249-308`). 진행 중 작업/검색·OS clipboard는 복원하지 않으며, 검색 세션은 메모리 store다. |
| 컨텍스트 메뉴 | 내부 마우스 구현, 키보드/조건 부분 | `ContextMenu.svelte:33-59`는 열린 메뉴의 Arrow/Escape를 지원하고 FilePane 우클릭 메뉴는 작업을 연결한다. Shift+F10/메뉴 호출은 없고, Extract/Share 등 메뉴가 조건 없이 표시된다. |
| 드래그 | 목록·트리 부분 구현, Gallery 부재 | `FilePane.svelte:586-769`와 `FolderTree.svelte:424-515`가 custom mouse DnD를 제공한다. Icons 모드 `GalleryView.svelte:178-192`에는 drag start/drop 연결이 없다. |
| 키보드 선택 | 부분 구현 | 목록/갤러리/트리의 role·Arrow·Space·Enter가 있다. Ctrl+Arrow+Space, Shift+Arrow, Home/End, PageUp/Down, 파일 Enter 열기, Shift+F10 등은 없다. |

### Pass 1: Implementation Compliance

#### [A01-F001] 파일 항목의 더블클릭/Enter 열기 경로가 끊겨 있음

- Pass: Implementation
- Pattern: `IMP-001`, 문서-구현 forward sync
- Area: 파일 열기, 콘텐츠 창, 기본 파일 관리자 동작
- Severity: Major
- Status: Confirmed
- Summary: 폴더는 진입하지만 파일을 더블클릭하거나 Enter로 실행하는 경로가 없다. 제품 디자인도 파일 더블클릭 시 시스템 탐색기 연동을 요구하지만 실제 핸들러는 디렉터리만 처리한다.
- Evidence: `src/components/FilePane.svelte:205-214`의 Enter 처리와 `:499-504`의 `enterFolder`는 `file.isDir`일 때만 `navigateTo`한다. `TabGroup.svelte:1689-1691`은 테이블 더블클릭을 같은 함수에 연결하고, `GalleryView.svelte:178-192`도 폴더/파일을 구분하지 않고 콜백을 전달한다. `designs.md:57-64`는 파일 더블클릭 시 시스템 탐색기 연동을 명시한다. Rust의 `open_in_explorer`는 존재하지만 `spec.md:179` 및 permission 계약상 main WebView에서 허용되지 않고 프런트에서 직접 호출되지 않는다.
- Expected Basis: Microsoft 공식 접근성 문서의 콘텐츠 창 기준(선택한 폴더/파일을 Enter로 연다)과 `designs.md:63`의 제품 계약. 파일은 연결 앱으로 열고 폴더는 콘텐츠 창으로 진입해야 한다.
- Actual: 파일 더블클릭/Enter가 아무 동작도 하지 않는다. `share_file_windows`는 “열기”가 아니라 Explorer에서 선택 표시만 한다.
- Impact: 파일 관리자로서 가장 기본적인 열기 흐름이 실패하고, 키보드 사용자는 선택 후 Enter를 눌러도 피드백을 받지 못한다.
- Suggested Action: 파일은 OS 기본 연결 앱으로 여는 명시적 IPC/어댑터를 추가하고, 폴더는 현재 진입 동작을 유지한다. 파일·폴더·Gallery·검색 결과 각각에 Enter/더블클릭 성공·실패 피드백을 연결하거나, 열기를 비목표로 할 경우 문서와 UI를 명시적으로 낮춘다.
- Re-audit Method: 안전한 임시 fixture에서 `.txt`와 이미지 파일을 선택한 뒤 테이블/Gallery 더블클릭 및 Enter를 각각 실행해 연결 앱 실행 또는 명확한 오류를 확인한다.
- Confidence: High
- Notes: 이는 전체 Shell 통합이 아니라 기본 파일 관리자의 “열기” 동작에 대한 finding이다.

#### [A01-F002] Windows 표준 키보드·탭 단축키가 누락되고 Ctrl+N이 다른 작업에 매핑됨

- Pass: Implementation
- Pattern: `IMP-002`, `TEST-001`
- Area: 키보드 조작, 탭, 탐색, 다중 선택
- Severity: Major
- Status: Confirmed
- Summary: 구현된 전역 키는 Ctrl+C/X/V, Delete, F2, F5, Escape, Ctrl+A, Ctrl+N뿐이다. Ctrl+N은 새 폴더로 매핑되어 Windows의 새 창 의미와 충돌하며, Ctrl+Shift+N은 구현되지 않았다. 탭·검색·뒤로/앞으로·컨텍스트 메뉴의 표준 키도 없다.
- Evidence: `src/components/FilePane.svelte:1299-1333`의 `handleKeydown`과 `:205-237`의 항목 키 처리는 위 키 외의 Ctrl+T/W/Tab/Shift+Tab/Ctrl+1..9, Ctrl+E/F/F3/F4/F6, Alt+Left/Right/Up, Backspace, Shift+F10, Home/End, Shift+Arrow/Ctrl+Arrow+Space를 처리하지 않는다. `TabGroup.svelte:43-66`에는 탭 키보드 핸들러가 없다. `FilePane.svelte:1329-1332` 및 `Ribbon.svelte:55`는 Ctrl+N을 새 폴더로 표시한다.
- Expected Basis: [Microsoft Keyboard shortcuts](https://support.microsoft.com/en-us/windows/keyboard-shortcuts-in-windows-dcc61a57-8ff0-cffe-9796-cb9706c75eec)는 Ctrl+N=새 창, Ctrl+Shift+N=새 폴더, Ctrl+T/W/Tab=탭, Ctrl+E/F=검색, Alt+Left/Right/Up=탐색, Shift+F10=컨텍스트 메뉴, Ctrl+Arrow+Space/Shift+Arrow=다중 선택으로 정의한다. [Microsoft File Explorer 접근성 문서](https://support.microsoft.com/en-us/accessibility/windows/use-a-screen-reader-to-explore-and-navigate-file-explorer-in-windows)는 F6, Enter, Arrow, Alt 탐색과 콘텐츠 창 다중 선택을 요구하는 기준을 제공한다.
- Actual: 마우스로만 탭을 추가·닫고 검색 입력에 도달할 수 있다. Ctrl+N을 누르면 새 폴더 입력이 열려 사용자의 예상과 다른 파일시스템 변경 경로가 시작된다. 키보드로 탭 전환, 검색 상자 포커스, 뒤로/앞으로, 메뉴 열기, 화면 밖 다중 선택을 할 수 없다.
- Impact: 키보드-only 사용성 및 Windows 습관 호환성이 낮고, Ctrl+N 오매핑은 의도하지 않은 새 폴더 생성으로 이어질 수 있다.
- Suggested Action: 활성 탭·패널을 단일 앱-level dispatcher에서 관리하고 텍스트 편집 중 예외를 둔다. 제품 결정을 거쳐 Ctrl+N을 새 탭/창으로, Ctrl+Shift+N을 새 폴더로 분리하고, Ctrl+T/W/Tab, Alt 탐색, Ctrl+E/F, F3/F4, Shift+F10, Home/End 및 Ctrl/Shift 다중 선택을 구현한다.
- Re-audit Method: 실제 WebView에서 표·Gallery·트리·검색 입력·탭을 각각 포커스한 상태로 Microsoft 키 표를 순회하고, 각 키가 정확히 한 동작만 수행하는지 확인한다.
- Confidence: High
- Notes: 프로젝트가 의도적으로 Microsoft 전체 복제를 하지 않더라도, 기본 파일 관리자 체급에 필요한 키의 포함/비목표를 명세해야 한다.

#### [A01-F003] Undo가 문서·UI에는 있지만 실제 파일 복원은 수행하지 않음

- Pass: Implementation
- Pattern: `IMP-003`, `DOC-BACKFILL-001`
- Area: 삭제 안전성, 휴지통, Undo
- Severity: Major
- Status: Confirmed
- Summary: 삭제된 항목을 스캔 결과에서 제거하고 `deleteStack`에 저장하지만 Undo는 복원 API를 호출하지 않고 안내 토스트만 표시한다. 일반 FilePane 삭제에는 Undo stack도 없다.
- Evidence: `spec.md:19-33`은 안전 삭제와 Undo 스택·복원을 성공 기준으로 둔다. `designs.md:44-50`과 `:90-93`도 Ribbon Undo 및 Ctrl+Z를 요구한다. `IMPLEMENTATION_SUMMARY.md:21-24`는 “Undo 요청 시 복원 처리”를 주장한다. 그러나 `src/components/ScanView.svelte:625-668`의 `doUndo`는 `restoreRecycleNotice` 토스트만 보내고, `src/components/FilePane.svelte:1092-1134`의 삭제 경로에는 복원 토큰/API가 없다. FilePane `handleKeydown`에도 Ctrl+Z 분기가 없다.
- Expected Basis: 제품의 `spec.md`/`designs.md` 계약과 Microsoft 키보드 문서의 Ctrl+Z=이전 동작 Undo 기준.
- Actual: Ctrl+Z는 ScanView에서 “Windows 휴지통에서 직접 복원” 안내만 보여주며, FilePane에서는 아무 Undo 동작도 하지 않는다. 문서의 복원 성공 주장은 실제 코드와 불일치한다.
- Impact: 사용자가 앱 내 Undo를 신뢰하고 삭제한 뒤 원래 경로 복구를 기대할 수 있어 데이터 관리 안전성이 과대 주장된다.
- Suggested Action: 휴지통 항목의 원본 경로/식별자를 보존하고 OS 복원 어댑터 또는 안전한 transaction 복구를 구현한 뒤 ScanView와 FilePane 모두 Ctrl+Z/Ribbon에 연결한다. 복원이 제품 비목표라면 Undo UI·키·README·spec·BUILD_GUIDE·구현 요약의 성공 주장을 제거하고 “휴지통에서 수동 복원”으로 명확히 낮춘다.
- Re-audit Method: fixture 파일을 FilePane와 ScanView에서 삭제한 뒤 Ctrl+Z/Ribbon Undo를 실행해 원래 경로에 실제로 복원되는지 확인하고, 취소·재시작·다중 삭제의 stack 경계도 확인한다.
- Confidence: High
- Notes: `deleteStack`의 존재만으로 Undo를 통과시키면 안 되며, 표준의 orphan/소비 경로 규칙상 실제 후속 상태 변화를 확인해야 한다.

### Pass 2: Debug / Engineering Quality

#### [A01-F004] 실제 UI 동작을 검증하는 E2E/행동 테스트가 없어 기능 주장을 재현할 수 없음

- Pass: Debug
- Pattern: `TEST-001`, `DBG-002`
- Area: UI/IPC 행동 검증, 회귀 테스트, 재현성
- Severity: Major
- Status: Confirmed
- Summary: 자동 테스트는 소스 정규식·순수 유틸리티·Rust 내부 helper를 검증하지만 App/FilePane/Tauri IPC를 실제로 마운트해 열기, 단축키, 삭제 확인, 드래그, 세션 복원, 검색·아카이브·공유 흐름을 검증하지 않는다.
- Evidence: `package.json`의 test script는 `node --test tests/*.test.mjs`뿐이다. `tests/project-contracts.test.mjs:93-324`는 handler 수·문자열·정규식·가상 범위만 확인하고, `tests/virtual-keyboard.test.mjs`는 계산 함수만 확인한다. `tests/browser/GalleryHarness.svelte`는 Gallery 100k fixture를 제공하지만 package script나 browser runner가 없어 자동 실행되지 않으며 App/Tauri 파일 작업도 다루지 않는다. 실행 결과도 `npm test` 24건, `cargo test` 25 passed/2 ignored로 UI 행동 증거는 아니다. `BUILD_GUIDE.md:137-151`은 중요한 검증을 수동 체크리스트로만 남긴다.
- Expected Basis: `AI_AUDIT_DOC_STANDARD.md`의 Pass 2/`TEST-001` 기준과 사용자 요청의 “정상 동작” 확인 요구. 존재/정규식 계약은 실제 결과와 후속 상태 변화를 대신할 수 없다.
- Actual: 빌드와 정적 계약은 통과하지만, 파일 열기·키보드·드래그·휴지통 확인·Undo·압축/해제·세션 복원에 대한 실행 가능한 회귀 증거가 없다.
- Impact: A01-F001~F003 및 후속 UI 상태 결함이 빌드/정적 테스트를 통과한 채 배포될 수 있다. 100k Gallery helper 검증을 전체 파일 관리자 성능/조작성 증거로 해석할 수 없다.
- Suggested Action: 파괴적 작업은 격리된 temp fixture와 mock/OS 휴지통 경계를 사용해 Tauri 또는 WebView E2E를 추가한다. 최소 시나리오는 파일 열기, 표/Gallery/트리 키보드, Ctrl+C/X/V/Delete/F2, Ctrl+Z, 탭 전환/복원, Breadcrumb back/forward, 조건 검색 취소, Gallery DnD, 충돌, ZIP 실패/취소, scope 밖 경로다. 테스트 실행 명령과 Windows 환경 결과를 BUILD_GUIDE에 기록한다.
- Re-audit Method: clean Windows 환경에서 documented E2E command를 실행해 각 시나리오의 파일시스템 결과·IPC payload·UI focus/selection을 fixture snapshot과 대조한다.
- Confidence: High
- Notes: 실제 UI를 이번 감사에서 실행하지 않은 것은 사용자 지시의 안전한 검증 범위 때문이다. 이 finding은 “검증되지 않음”을 “실패 확정”과 혼동하지 않지만, PASS 근거로도 사용할 수 없음을 뜻한다.

### Pass 3: Security / Safety

#### [A01-F005] FolderTree 컨텍스트 삭제가 확인 절차를 우회하고 보호 루트 삭제를 허용함

- Pass: Security
- Pattern: `SEC-005`, `SEC-007`
- Area: 파괴적 파일 작업, 휴지통, 루트 보호, UX 안전성
- Severity: Major
- Status: Confirmed
- Summary: FilePane 삭제는 ConfirmDialog를 거치지만 FolderTree의 우클릭 Delete는 확인 없이 `delete_items`를 호출한다. `validate_ipc_path`는 허용 루트 자체를 통과시키므로 Desktop/Documents/Downloads 또는 session root 자체를 휴지통으로 보낼 수 있다.
- Evidence: `src/components/FolderTree.svelte:363-380`의 Delete action은 `cmd("delete_items", { paths: [nodePath] })`를 즉시 호출한다. 반대로 `src/components/FilePane.svelte:1093-1108`은 확인 다이얼로그를 만든다. `src-tauri/src/main.rs:952-1015`와 `:2189-2239`는 허용 scope 안의 경로를 삭제 대상으로 받고, 루트 자체를 거부하는 별도 guard가 없다. `designs.md:117-127`은 중요 의사결정과 삭제 확인을 modal로 제한한다.
- Expected Basis: 프로젝트 안전 설계의 “모든 중요 의사결정은 확인” 계약, 휴지통 기반 비파괴 삭제 원칙, 사용자 목표의 안전성과 신뢰성.
- Actual: 트리에서 루트/폴더를 우클릭하고 Delete를 선택하면 확인 없이 `trash::delete`가 실행된다. 휴지통은 복구 가능성이 있지만, Desktop 등의 대규모 경로 전체 이동은 중대한 사용자 데이터 손상과 동일한 운영 위험을 만든다.
- Impact: 오클릭 한 번으로 큰 폴더가 휴지통으로 이동할 수 있고, FilePane와 Tree의 안전 정책이 달라 사용자가 보호 수준을 예측할 수 없다.
- Suggested Action: 공통 확인 다이얼로그를 Tree 삭제에도 적용하고, standard/session root 자체 삭제는 기본 거부하거나 명시적 “root 전체” 경고와 별도 확인 단계를 요구한다. 대상이 reparse/권한 경계와 맞는지 재검증하고, 취소 시 IPC가 호출되지 않는지 고정한다.
- Re-audit Method: 격리 fixture의 root/child/파일에 대해 Tree 우클릭 Delete를 취소·확인 각각 실행한다. standard root 및 session grant root는 fixture 외 실제 사용자 경로를 사용하지 않고 mocked command/guard 테스트로 root 거부를 확인한다.
- Confidence: High
- Notes: 휴지통 사용 자체는 `main.rs:2220-2235`에서 확인되지만, 확인 누락과 root guard 부재가 별도의 위험이다.

#### [A01-F006] Windows 11 24H2 아카이브 포맷과 Share 기능의 제품 범위가 구현과 충돌함

- Pass: Implementation
- Pattern: `IMP-004`, `SPEC-GAP-001`
- Area: 아카이브, 공유, Explorer parity, 제품 계약
- Severity: Major
- Status: Needs Clarification
- Summary: 사용자 목표는 ZIP/RAR/7z/TAR와 공유 확인을 요구하지만 현재 제품 계약은 `compress_files`/`extract_zip` 중심 ZIP 구현이며, Share 명칭은 실제로 Explorer에서 선택 표시하는 기능으로 정정되어 있다. 구현 부재 자체는 확인되지만, “기본 파일 관리자 체급”에서 이 범위를 의도적 비목표로 수용할지 명세를 다시 결정해야 한다.
- Evidence: [Microsoft Zip and unzip](https://support.microsoft.com/en-US/Windows/Experience/Storage-FileManagement/zip-and-unzip-files)는 Windows 11 24H2가 ZIP, RAR, 7z, TAR의 압축/해제를 지원한다고 명시한다. 프로젝트 `src-tauri/Cargo.toml`은 `zip = "0.6"`만 사용한다. `main.rs:2242-2329`의 `get_zip_info` 확장자도 zip/jar/war/ear/apk/aar뿐이고, `:3033-3194`의 해제는 `ZipArchive`만 사용한다. `FilePane.svelte:1223-1265`는 항상 `archive.zip`과 `extract_zip`만 호출한다. 공유는 `FilePane.svelte:1268-1277` → `main.rs:3196-3204`의 `explorer /select`이며 `CHANGELOG.md:66`도 “Windows 공유”를 “탐색기에서 표시”로 정정했다고 기록한다. `designs.md:401-409`와 `spec.md:738-760`에는 ZIP/선택적 Windows Share라는 혼재된 표현이 있다.
- Expected Basis: 사용자 감사 목표의 명시적 포맷·공유 확인과 Microsoft 공식 지원 문서. 다만 `spec.md:547-572,738-760`은 전체 Explorer 복제가 아닌 선별 이식과 ZIP/Explorer 표시 범위를 설명한다.
- Actual: ZIP 생성/해제는 구현됐지만 RAR/7z/TAR를 열거나 추출할 수 없고, Windows Share UI/API 대신 Explorer 선택 표시만 한다. 암호화 archive는 Microsoft도 지원하지 않지만, 현재 앱은 비암호화 RAR/7z/TAR도 지원하지 않는다.
- Impact: Windows 11과 동등하다고 홍보할 경우 archive/share 기능이 과대 주장된다. 범위가 불명확한 상태로 기능을 추가하면 dependency·보안·resource budget 정책이 달라진다.
- Suggested Action: 제품 책임자가 (a) RAR/7z/TAR와 실제 Windows Share를 Phase 4F에 포함할지, (b) ZIP-only 및 “탐색기에서 표시”를 명시적 비목표로 둘지 결정한다. 포함 시 libarchive/OS Share 경계, 암호화 archive 거부, staging/resource budget, UI 조건을 새 계약으로 고정한다. 제외 시 README/spec/designs/CHANGELOG의 “동등성/Share” 표현을 정리한다.
- Re-audit Method: 결정된 포맷 목록으로 비암호화 ZIP/RAR/7z/TAR fixture의 목록·추출·실패 경계를 검증하고, Windows Share 포함 결정 시 Share picker가 열리는지와 Explorer select와 구분되는 UI/IPC 결과를 확인한다.
- Confidence: High (구현 부재), Medium (최종 제품 범위)
- Notes: 외장/NAS 경로의 session grant 및 archive safety budget 자체는 `main.rs:989-1015,2641-2719`와 관련 unit tests로 일부 검증됐다.

#### [A01-F007] Tree/Quick access 이동이 패널 뒤로가기 히스토리를 갱신하지 않음

- Pass: Implementation
- Pattern: `IMP-005`, `DBG-002`
- Area: Breadcrumb, Quick access, navigation history
- Severity: Minor
- Status: Confirmed
- Summary: FilePane 내부 폴더 더블클릭·Breadcrumb 이동은 `navigateTo`를 통해 back stack에 현재 경로를 추가하지만, FolderTree와 Quick access는 App의 `onTreeSelect`를 통해 path만 직접 교체한다. 따라서 동일한 탐색 세션에서 이동 출처에 따라 Back 결과가 달라진다.
- Evidence: `src/components/FilePane.svelte:453-458`는 `setNavigationStacks(path ? [...historyBack, path] : historyBack, [])` 후 `onNavigate`를 호출한다. 그러나 `src/App.svelte:168-179`의 `onTreeSelect`는 활성 탭의 `leftPath/rightPath`만 설정한다. `FolderTree.svelte:51-60`의 Quick access 선택도 `onSelect`만 호출한다.
- Expected Basis: Microsoft File Explorer의 Back/Forward가 이전/다음 폴더 보기로 이동한다는 공식 문서와 `designs.md:213-239`, `audit_roadmap.md:164-175`의 패널별 navigation history 계약.
- Actual: 트리나 Quick access에서 폴더를 바꾼 뒤 Back 버튼을 누르면 그 이동 전 경로가 stack에 없을 수 있다. 세션에 저장된 stack도 이 누락을 그대로 복원한다.
- Impact: 사용자가 이동 방식을 바꿀 때 탐색 맥락을 잃고, “뒤로/앞으로가 정상”이라는 기대가 깨진다.
- Suggested Action: 모든 경로 변경을 하나의 `navigate(tabId, side, path, source)` 경로로 통합해 성공한 이동만 back/forward stack에 기록한다. 동일 경로·복원·grant 철회는 중복/무효 항목으로 만들지 않는다.
- Re-audit Method: fixture에서 폴더 A→B를 더블클릭, B→C를 Tree/Quick access로 이동한 뒤 Back/Forward와 탭 복원을 순회한다.
- Confidence: High

#### [A01-F013] Home·드라이브·네트워크 탐색 표면이 없고 picker 범위와 제품 목표가 충돌함

- Pass: Implementation
- Pattern: `SPEC-GAP-001`, `IMP-011`
- Area: Home, Quick access, 드라이브, 네트워크, 탐색 트리
- Severity: Major
- Status: Needs Clarification
- Summary: Quick access와 선택한 외부 root는 탐색할 수 있지만 Windows Explorer의 Home/This PC식 드라이브·네트워크 탐색 표면과 자동 계층은 없다. 제품 문서는 자동 노출을 제한하는 picker/session grant 방향을 확정한 반면 사용자 감사 목표와 설계 ASCII에는 드라이브·네트워크 탐색이 포함되어 있어 parity 기준을 결정할 수 없다.
- Evidence: `src-tauri/src/main.rs:543-568`의 `get_system_paths`는 Desktop/Documents/Downloads와 session grant만 반환하고 드라이브·network location·Home 항목을 열거하지 않는다. `src/components/FolderTree.svelte:556-632`는 roots, depth-1 child, depth-2 sub만 렌더링해 임의 깊이 트리를 재귀적으로 표시하지 않는다. `designs.md:141-150`에는 Quick access와 `C:\`, `D:\` Drives 영역이 설계되어 있으나 실제 tree에는 없다. `spec.md:562-572,884-895`와 `README.md:540-544`는 OneDrive/네트워크 자동 노출을 제한하고 OS picker로 선택한 root만 허용한다고 기록한다.
- Expected Basis: Microsoft [File Explorer in Windows](https://support.microsoft.com/en-us/windows/experience/fileexplorer/file-explorer-in-windows)의 Home/Quick access와 navigation pane(폴더·드라이브·network location) 기준, 그리고 프로젝트의 설계 ASCII. 단, 현재 spec의 session grant 결정은 반대 범위를 명시하므로 clarification이 필요하다.
- Actual: 기본 화면에는 Home 또는 This PC가 없고 standard roots 세 개만 보인다. 외장 드라이브/NAS는 사용자가 picker를 거쳐 선택한 root로만 접근하며, Windows Explorer처럼 사용 가능한 드라이브·네트워크를 바로 탐색할 수 없다.
- Impact: 외부 드라이브/NAS를 주 대상으로 하는 제품이 기본 파일 관리자 동등성을 주장하기 어렵고, 사용자가 원하는 경로를 찾기 위해 별도 picker를 반복 사용해야 한다.
- Suggested Action: 제품 책임자가 (a) picker-selected session root를 의도적 비목표로 수용할지, (b) Home/This PC/drive/network enumeration과 임의 깊이 tree를 Phase 범위에 넣을지 결정한다. 전자를 택하면 README/spec/designs의 Explorer parity 표현을 “선별된 root 탐색”으로 정리하고, 후자를 택하면 안전한 drive/network allowlist와 재귀 tree/오류·권한 상태를 계약화한다.
- Re-audit Method: 결정된 범위에 따라 standard roots, picker-selected drive, UNC/NAS, 권한 거부, 임의 깊이(3단계 이상) 경로를 fixture 또는 mocked picker로 탐색하고, Home/drive/network 표시·검증·세션 복원을 확인한다.
- Confidence: High (현재 표면), Medium (제품 범위)

#### [A01-F008] 아카이브/공유/속성 컨텍스트 메뉴가 조건 없이 표시되어 무동작 또는 오류 경로를 노출함

- Pass: Implementation
- Pattern: `IMP-006`, `UX-001`
- Area: 컨텍스트 메뉴, CTA 활성화 조건, 사용자 피드백
- Severity: Minor
- Status: Confirmed
- Summary: 제품 설계는 Extract는 단일 `.zip`, Share는 단일 선택일 때만 표시하도록 했지만 FilePane은 선택·확장자와 무관하게 메뉴 항목을 항상 만든다. Properties와 ZIP 작업도 실행 조건이 충족되지 않으면 메뉴에서 사전 안내 없이 아무 동작도 하지 않거나 backend 오류 토스트를 만든다.
- Evidence: `designs.md:401-409`의 표시 조건과 달리 `src/components/FilePane.svelte:1341-1430`은 Copy/Cut/Paste/Delete/Rename/New/ZIP 압축/ZIP 해제/Explorer 표시/Properties를 무조건 `menuItems`에 넣는다. 실제 `doExtract`는 `paths.length !== 1`일 때 조용히 반환한다(`:1246-1249`), `doShare`도 단일 선택이 아니면 조용히 반환한다(`:1268-1271`).
- Expected Basis: `designs.md` CTA policy, Windows 11 streamlined context menu의 선택 대상별 명령 노출 원칙, 사용자가 수행할 수 없는 작업은 비활성/숨김이어야 한다는 UI 불변조건.
- Actual: 빈 선택·복수 선택·비-ZIP 파일에서도 Extract/Share가 보이며, 클릭 시 무동작 또는 generic 오류가 발생한다. 메뉴는 keyboard-disabled 상태도 표현하지 않는다.
- Impact: 사용자는 기능이 지원된다고 오인하고 실패 원인을 알기 어렵다. 파괴적 작업과 무해한 작업의 활성 상태가 구분되지 않는다.
- Suggested Action: 메뉴 생성 시 선택 수·파일 종류·현재 경로·클립보드·작업 상태를 계산해 조건 불충족 항목을 숨기거나 `aria-disabled`와 설명을 제공한다. 모든 no-op에는 이유 토스트를 주고, ZIP/Share 명칭을 실제 동작과 일치시킨다.
- Re-audit Method: 빈 선택, 폴더 단일, ZIP 단일, 비-ZIP 단일, 복수 파일 각각에서 메뉴 항목과 키보드 활성 상태를 snapshot/행동 테스트로 확인한다.
- Confidence: High

#### [A01-F014] 충돌 대화상자의 덮어쓰기가 항상 실패하고 onConflict 계약도 소비되지 않음

- Pass: Implementation
- Pattern: `IMP-012`, `TEST-001`
- Area: 복사·이동 충돌, 파일 작업 신뢰성, 데이터 보존
- Severity: Major
- Status: Confirmed
- Summary: ConflictDialog는 Overwrite를 선택지로 제공하지만 backend는 `_on_conflict` 인수를 무시하고, overwrite 응답을 언제나 오류로 거부한다. 안전을 위해 기존 대상을 보존하는 선택 자체는 이해할 수 있으나, 사용자에게 실행 가능한 옵션으로 노출된 동작과 실제 계약이 불일치한다.
- Evidence: `src/components/ConflictDialog.svelte:113-138`은 Overwrite/Rename/Skip/Cancel 버튼을 노출한다. `src-tauri/src/main.rs:1526-1530`은 `on_conflict` 정책을 문서화하지만 `copy_files_sync`/`move_files_sync` 시그니처는 `_on_conflict`로 받지 않고 사용하지 않는다(`:1619-1625`, `:1864-1870`). `:1745-1753` 및 `:1996-2004`는 overwrite 선택 시 “현재 지원하지 않습니다” 오류를 반환한다. `FolderTree.svelte:300-318`은 tree paste에 `auto_rename`을 전달하지만 backend에서 소비되지 않는다.
- Expected Basis: `designs.md:117-127,401-407`의 충돌 시 자동 이름변경·덮어쓰기·건너뛰기 정책과 Microsoft File Explorer의 Cut/Copy/Paste 관리 흐름. 데이터 보존을 위해 overwrite를 제한할 수 있지만, 그 경우 UI와 API가 명시적으로 제한되어야 한다.
- Actual: 사용자가 Overwrite를 클릭하면 파일이 덮어써지지 않고 오류가 발생한다. tree paste의 `auto_rename`도 실제 자동 적용이 아니라 충돌 대화상자 경로로 흘러간다.
- Impact: 복사·이동 결과가 예상과 다르고, 사용자는 실패를 재시도하며 작업을 중복할 수 있다. 지원하지 않는 덮어쓰기를 선택지로 노출하는 것은 데이터 작업 신뢰성을 떨어뜨린다.
- Suggested Action: 원자적 교체·백업·실패 복구까지 구현할 때만 Overwrite를 활성화하고, 그렇지 않으면 버튼을 제거/비활성화하고 문구를 “기존 대상 보존”으로 바꾼다. `onConflict` 정책을 실제로 소비해 `ask/auto_rename/skip`을 진입점별로 일관되게 적용하거나 계약에서 제거한다.
- Re-audit Method: 동일 이름 파일·폴더를 fixture로 만들어 FilePane/Tree/ScanView 각 진입점의 ask, auto_rename, skip, overwrite, cancel 결과와 원본·대상·staging 잔여물을 확인한다.
- Confidence: High

#### [A01-F009] Icons/Gallery 보기에서 확장자·체크박스·드래그 계약이 끊김

- Pass: Implementation
- Pattern: `IMP-007`, `UX-002`
- Area: 보기 옵션, Gallery, 마우스 드래그, 선택
- Severity: Minor
- Status: Confirmed
- Summary: Ribbon이 패널 단위 `showExtensions`와 `showItemCheckboxes`를 토글하지만 Icons 모드의 Gallery는 이를 전달받지 않아 UI 상태와 표시가 달라진다. 또한 목록에 있는 custom DnD가 Gallery 카드에는 연결되지 않는다.
- Evidence: `FilePane.svelte:388-392`는 `displayName`에서 확장자를 숨기지만 Icons 분기는 `:1598-1605`에서 `GalleryView`에 `files/selectedIds`만 전달한다. `GalleryView.svelte:202-203`은 항상 `file.name`을 표시하고 checkbox input이 없다. 목록 DnD는 `FilePane.svelte:586-769`에 있으나 Gallery item에는 `:178-192`의 click/dblclick/keydown만 있다.
- Expected Basis: `spec.md:669-679`, `designs.md:156-176,198-209`의 패널 보기 토글 일관성 및 사용자 목표의 마우스 드래그 지원.
- Actual: Icons에서 Ext를 끄거나 Checkboxes를 켜도 파일명과 카드 선택 UI가 그대로이며, Gallery에서 다른 패널/트리로 파일을 드래그할 수 없다.
- Impact: 동일한 보기 설정이 모드별로 다르게 작동하고, 이미지 중심 정리 흐름에서 마우스 파일 관리가 끊긴다.
- Suggested Action: Gallery에 표시명/확장자·checkbox·pointer drag 계약을 전달하고 공통 selection/DnD controller를 사용한다. 가상화 경계에서 visible item의 drag source와 tree/반대 패널 drop target을 안전하게 유지한다.
- Re-audit Method: Details/List/Icons 각 모드에서 Ext/Checkbox 토글을 비교하고, 단일·복수 이미지와 폴더를 Gallery에서 반대 패널·Tree로 드래그해 copy/move·취소·refresh 결과를 확인한다.
- Confidence: High

#### [A01-F010] 고급 검색 조건이 문서 기대값과 일치하지 않아 검색 체급 판정이 불가능함

- Pass: Implementation
- Pattern: `SPEC-GAP-001`, `IMP-008`
- Area: 검색 조건, 검색 결과, 문서-구현 정합성
- Severity: Major
- Status: Needs Clarification
- Summary: 최종 Phase 4C 요약은 이름·종류·대소문자·하위 폴더·최대 결과 검색으로 좁혀져 있지만 BUILD_GUIDE와 초기 SearchQueryState는 확장자·크기·날짜(및 regex)를 기대한다. 현재 어떤 계약이 권위인지 문서가 충돌한다.
- Evidence: `BUILD_GUIDE.md:137-151`의 Phase 4C 체크리스트는 “확장자·크기·날짜 조건 검색”을 요구한다. `spec.md:606-619`의 `SearchQueryState` 초안도 extension/min/max size/modified/useRegex를 포함한다. 반면 실제 `FilePane.svelte:1540-1572` UI는 query, itemKind, maxResults, includeSubfolders, matchCase만 제공하고 `main.rs:62-80`의 `SearchCriteria`도 같은 필드만 가진다. `spec.md:721-734`와 `designs.md:246-259`의 확정 Phase 4C 표는 이 축소 범위를 설명한다.
- Expected Basis: 사용자 목표의 Windows Explorer 검색 체급, `BUILD_GUIDE.md`의 현재 검증 체크리스트, `spec.md`/`designs.md`의 상충하는 계약. 명세가 충돌하므로 새 요구를 임의로 만들지 않고 clarification으로 분류한다.
- Actual: 이름 부분 문자열 기반 검색과 종류/대소문자/하위 폴더/최대 결과만 실행된다. 확장자·크기·수정일 검색 입력이나 backend 필터가 없다.
- Impact: 검색이 제품 요구를 충족했는지 판정할 기준이 없고, 사용자는 문서에 있는 조건을 찾을 수 없다. UI를 추가하면 SearchCriteria·진행/취소·결과 탭 회귀 범위가 바뀐다.
- Suggested Action: 제품 책임자가 확장자·크기·수정일·regex를 현재 Phase에 포함할지 결정하고 `spec.md`, `designs.md`, `BUILD_GUIDE.md`, README의 하나의 계약으로 동결한다. 포함 시 타입·UI·backend predicate·회귀 fixture를 추가하고, 제외 시 체크리스트와 초안 인터페이스를 제거/비목표로 표시한다.
- Re-audit Method: 동결된 조건 조합(이름/확장자/size/date/kind/hidden)을 fixture에 만들고 결과 수·경로·취소·탭 격리를 검증한다.
- Confidence: High (필드 부재), Medium (권위 계약)

#### [A01-F011] Details/Preview 패널은 Explorer Details pane과 다른 축소 정보만 제공함

- Pass: Implementation
- Pattern: `IMP-009`, `DOC-BACKFILL-001`
- Area: Details pane, Preview pane, metadata
- Severity: Minor
- Status: Needs Clarification
- Summary: PreviewPane은 이미지·텍스트·다중 선택 요약을 제공하고 속성 모달은 더 많은 메타데이터를 제공하지만, 하나의 optional pane이 Windows Details pane의 contextual metadata와 Preview pane을 모두 대체하는지 문서가 불명확하다.
- Evidence: `src/components/FilePane.svelte:1750-1753`은 `showPreview`일 때 `PreviewPane`만 삽입한다. `PreviewPane.svelte:166-205`의 image/text 표시에는 이름·크기 위주이고, unsupported detail에는 type/size/path만 있다. 생성·수정·접근일 및 readonly/재귀 집계는 `PropertiesDialog.svelte:161-223`의 별도 모달에서만 보인다. `designs.md:152-163`은 “Details/Preview pane: metadata, thumbnail, text preview”를 하나의 보조 영역으로 서술하고 `BUILD_GUIDE.md:149`는 Details/Preview가 현재 선택에 맞게 갱신될 것을 요구한다. Microsoft 공식 업데이트/접근성 문서의 Details pane은 선택 파일의 contextual information을 제공하는 별도 optional pane이다.
- Expected Basis: `designs.md`/`spec.md`의 Phase 4D 계약과 Microsoft 공식 File Explorer Details/Preview 흐름. exact field set이 명세에 고정되지 않았으므로 clarification을 유지한다.
- Actual: 선택 변경 시 비동기 image/text preview는 갱신되지만, Details pane의 날짜·공유·상태 정보는 modal Properties를 별도로 열어야 한다. PDF, Office 등은 unsupported로 표시된다.
- Impact: 삭제·이동 판단에 필요한 메타데이터를 한 번에 비교하기 어렵고 Windows Explorer의 Details/Preview parity를 과대 해석할 수 있다.
- Suggested Action: Phase 4D의 목표를 “경량 Preview + Properties modal”로 명시하거나, 선택 파일 metadata와 preview를 함께 표시하는 Details/Preview pane 계약을 동결한다. 지원 확장자·대용량·오류·공유 상태의 사용자 노출을 문서화한다.
- Re-audit Method: image/text/unsupported/PDF/large/multi-selection을 같은 패널에서 전환하며 stale response, metadata field, pane toggle, error copy를 확인한다.
- Confidence: Medium

#### [A01-F012] 메뉴바가 전부 disabled이고 컨텍스트 메뉴의 keyboard invocation이 없음

- Pass: Implementation
- Pattern: `IMP-010`, `UX-003`
- Area: 명령 표면, 컨텍스트 메뉴, 키보드-only UX
- Severity: Minor
- Status: Confirmed
- Summary: 제품 디자인은 File/Edit/View/Tools/Help 표준 메뉴와 command bar를 그리지만 현재 MenuBar의 다섯 버튼이 모두 disabled다. 내부 ContextMenu는 메뉴가 열린 뒤 Arrow/Escape만 처리하고 Shift+F10 또는 선택 항목의 keyboard context menu 진입은 없다.
- Evidence: `src/components/MenuBar.svelte:6-12`의 모든 menu button이 `disabled`와 `menuUnavailable`을 사용한다. `src/components/ContextMenu.svelte:33-43`은 이미 열린 메뉴의 Arrow/Escape만 처리하고, `FilePane.svelte:1335-1434`는 `oncontextmenu` 이벤트만 메뉴를 연다. Microsoft Keyboard shortcuts 문서는 Shift+F10을 선택 항목의 shortcut menu 표시로 정의한다. `designs.md:39-42`는 메뉴 클릭 시 단축키 안내/정보 창을 요구한다.
- Expected Basis: `designs.md`의 표준 메뉴 계약과 Microsoft 공식 Shift+F10/컨텍스트 메뉴 접근성 기준.
- Actual: 마우스 우클릭 없이는 메뉴를 열 수 없고 상단 메뉴는 시각적 placeholder다.
- Impact: 키보드-only 사용자와 마우스 없이 작업하는 파일 정리 흐름이 단절된다. 메뉴바가 기능이 있는 것처럼 보여 제품 계약과 실행 표면이 다르다.
- Suggested Action: 메뉴바를 실제 명령/보기/도움말 표면으로 연결하거나, placeholder라면 UI에서 제거한다. Shift+F10/ContextMenu key invocation, focus 반환, 메뉴 항목 disabled 상태를 구현한다.
- Re-audit Method: 선택한 파일/폴더에서 Shift+F10을 실행하고 메뉴 포커스·Arrow·Enter·Escape·원래 항목 focus 반환을 확인한다.
- Confidence: High

## 6. Uncertainties and Clarifications Needed

1. **Drive/Network/Home 범위**: `spec.md`는 기본 scope를 Desktop/Documents/Downloads + OS picker session grant로 제한하고 자동 드라이브/네트워크 탐색을 제외한다. 사용자 목표는 Home/드라이브/네트워크 탐색을 명시하므로, picker로 선택한 root가 기본 파일 관리자 동등성에 충분한지 결정해야 한다.
2. **Archive 범위**: ZIP-only가 선별 이식의 의도인지 Windows 11 24H2의 RAR/7z/TAR까지 포함해야 하는지 결정해야 한다. 암호화 archive는 Microsoft 문서도 비지원으로 설명하므로 포함하더라도 명시적으로 거부할 수 있다.
3. **Share 의미**: `share_file_windows`의 실제 계약은 Explorer `/select`이고, 문서 일부는 Windows Share로 부른다. “탐색기에서 표시”를 유지할지 Windows Share picker를 추가할지 결정해야 한다.
4. **검색 조건 권위**: `spec.md:606-619`/`BUILD_GUIDE.md:148`의 확장자·크기·날짜 조건과 `spec.md:721-734`/`designs.md:246-259`의 축소 확정 범위 중 하나를 canonical로 선택해야 한다.
5. **Details/Preview 제품 정의**: lightweight image/text preview + Properties modal이면 충분한지, Windows Details pane의 contextual metadata를 같은 pane에 요구하는지 명세해야 한다.
6. **파일 열기 비목표 여부**: 디자인에는 파일 더블클릭 시스템 연동이 있지만 현재 permission/프런트 경로에는 없다. 기본 파일 관리자에 연결 앱 열기가 필수인지, Explorer에서 선택 표시만 허용할지 결정해야 한다.
7. **Undo**: 현재 문서의 “복원 성공”은 구현과 충돌한다. OS 휴지통 수동 복원을 의도적 범위로 수용할지, 앱 내 원래 경로 복원을 추가할지 결정해야 한다.

## 7. Perspective Decision

- 구현된 기본 뼈대: 패널별 목록 조회, Quick access 고정, Breadcrumb와 버튼형 history, 마우스 탭, 이름 검색·취소·결과 탭, 목록 보기/숨김/확장자/체크박스/클릭 정렬, 이미지·텍스트 preview, 가상 Gallery, copy/cut/paste/move/rename/new/delete/recycle/properties, 취소 가능한 ZIP, custom right-click 메뉴는 코드 경로가 확인된다.
- 통과를 막는 confirmed Major: A01-F001(파일 열기 부재), A01-F002(키보드/탭 단축키 누락 및 Ctrl+N 오매핑), A01-F003(Undo no-op), A01-F004(UI 행동 검증 공백), A01-F005(Tree 삭제 확인·root 보호 부재), A01-F014(충돌 덮어쓰기 계약 불일치).
- 범위 결정이 필요한 Major: A01-F006(Windows 11 RAR/7z/TAR/Share와 ZIP/Explorer-select 구현의 충돌), A01-F010(검색 조건 문서 충돌), A01-F013(Home/drive/network 탐색 범위).
- 추가 parity/UX 위험: A01-F007~A01-F013.
- 안전한 명령 기준의 build/check/clippy와 Rust/Node 정적 테스트는 통과했지만, 실제 UI 행동·파일시스템 결과에 대한 자동 증거는 없다(A01-F004).
- Final decision: **REWORK REQUIRED**. 현재 구현은 Windows Explorer 전체 복제가 아니라 선별된 내부 파일 관리자 프로토타입 수준이다. 기본 파일 관리자 체급으로 승격하려면 파일 열기, 키보드/탭 조작, 실제 Undo 또는 명시적 범위 축소, Tree 삭제 보호를 우선 수정하고, Home/drive/network·검색 조건·archive/share·Details/Preview의 범위를 문서로 확정한 뒤 재감사해야 한다.
