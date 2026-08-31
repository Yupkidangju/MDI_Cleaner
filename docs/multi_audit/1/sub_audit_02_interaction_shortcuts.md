# Sub Audit Report

## 1. Audit Metadata

- Audit Turn: `1`
- Perspective: UI·접근성·마우스·키보드·선택 모델
- User Goal: Windows 11 파일 탐색기 수준의 기본 기능 동등성, 키보드/선택 단축키 정상 동작, 파일 관리 신뢰성·안전성, 마우스 드래그·클릭과 키보드 UX 완전 지원 여부
- Audit Basis: Standard-backed / Goal-driven
- Standard Path: `C:\LocalDev\rust\MDI_Cleaner\AI_AUDIT_DOC_STANDARD.md`
- Report Contract: `C:\Users\temp\.codex\skills\multi-audit\references\report-contract.md`
- 독립성: 다른 감사보고서(`audit_report*`, `docs/audit/*`)는 읽지 않고 현재 소스·테스트·제품 문서만 조사했다.

## 2. Assigned Scope

- `FilePane.svelte`: 파일 목록, 주소바/검색, 선택, 가상 스크롤, 파일 작업 단축키, 커스텀 드래그·드롭
- `GalleryView.svelte`: 아이콘 보기, 썸네일 큐, 논리 키보드 이동 및 가상화
- `FolderTree.svelte`: 트리 선택·확장, Quick access, 트리 드래그·드롭 및 컨텍스트 메뉴
- `ScanView.svelte`: 스캔 결과 선택, 그룹 접기/펼치기, 삭제/Undo, 반대 패널 전송, 결과 키보드 조작
- `ContextMenu.svelte`, `ConfirmDialog.svelte`, `ConflictDialog.svelte`, `PropertiesDialog.svelte`, `FileOpProgress.svelte`: 컨텍스트 메뉴 및 다이얼로그 포커스/키보드/ARIA
- `TabGroup.svelte`, `Ribbon.svelte`, `MenuBar.svelte`, `App.svelte`: 탭 추가·닫기, 활성 패널, 리본/메뉴 호출 계약
- `PreviewPane.svelte`, `global.css`, `virtual-keyboard.js`, `virtual-gallery.js`: 선택 연계, 포커스 스타일, 가상 목록 경계
- UI 호출 계약 확인: `src/lib/tauri.js`, 관련 `src-tauri/src/main.rs` command 이름·권한 매핑
- 테스트/하네스: `tests/project-contracts.test.mjs`, `tests/virtual-keyboard.test.mjs`, `tests/browser/*`

## 3. Excluded and Uninspected Scope

- `node_modules/`, `target/`, `dist/`, `.git/`와 생성·벤더 산출물은 조사하지 않았다.
- Rust 파일 시스템 구현의 내부 알고리즘, OS 휴지통 자체, 실제 Windows Shell 동작은 이 관점의 호출 계약 확인을 제외하고 판정하지 않았다.
- 실제 Tauri/WebView2에서 사용자 파일을 열거나 복사·이동·삭제하는 E2E는 실행하지 않았다. 사용자 데이터 변경을 피하기 위해 파일 작업 command는 호출하지 않았다.
- Chrome DevTools MCP가 연결되어 있지 않아 전체 UI의 접근성 트리/콘솔/네트워크 검사를 수행하지 못했다. 제공된 Gallery 하네스 소스는 검사했으나, 임시 프로필 headless 실행은 유효한 DOM 결과를 반환하지 않아 런타임 증거로 채택하지 않았다.
- 이 보고서 작성 중 소스·테스트·제품 문서는 수정하지 않았다. `npm run build`가 생성하는 `dist/`는 제외 산출물이다.

## 4. Evidence Examined

### 권위 문서 및 제품 계약

- `spec.md:19-41, 130-142, 296-352, 897`: 안전 삭제/Undo, 탭·패널 격리, 스캔 세션, 가상 목록 logical focus 계약
- `designs.md:39-70, 90-93, 130-185, 278-284, 286-302`: 메뉴·리본 책임, 파일 활성화, 선택·키보드, 동적 상태 `aria-live`, Phase 4 UI 설계
- `README.md:98-106, 178-194, 533-563`: 사용자-facing 선택/Undo/Phase 4 완료 주장
- `IMPLEMENTATION_SUMMARY.md:13-24, 45-48, 73-76`: 구현 책임 및 Undo/키보드 주장
- `BUILD_GUIDE.md:132-163`: Phase 4 수동 검증 시나리오
- `CHANGELOG.md:181-208, 240-246`: 단축키·선택·드래그 완료 주장
- Windows 11 기본 단축키 비교 기준: [Microsoft Support - Keyboard shortcuts in Windows](https://support.microsoft.com/en-us/windows/keyboard-shortcuts-in-windows-dcc61a57-8ff0-cffe-9796-cb9706c75eec) (File Explorer 표에 `Alt+D`, `Ctrl+E/F`, `Ctrl+Shift+N`, `Alt+P`, `Alt+Enter`, `Alt+Left/Right/Up`, `Home/End`, `F2`, `F5`, `Ctrl+T/W/Tab`, `Shift+F10`, `Shift+Delete`, `Ctrl/Shift/Alt+mouse drag`가 명시됨)

### 소스 및 테스트

- `src/App.svelte:17-35, 89-106, 218-244, 310-351, 385-445`
- `src/components/FilePane.svelte:75-227, 273-411, 454-530, 538-780, 905-1185, 1287-1455, 1458-1778`
- `src/components/GalleryView.svelte:18-47, 103-163, 166-207`
- `src/components/FolderTree.svelte:210-265, 267-515, 518-642`
- `src/components/ScanView.svelte:248-339, 373-475, 478-541, 607-808, 1030-1137`
- `src/components/ContextMenu.svelte:11-62`
- `src/components/ConfirmDialog.svelte:17-76`, `ConflictDialog.svelte:26-143`, `PropertiesDialog.svelte:61-232`, `FileOpProgress.svelte:101-165`
- `src/components/TabGroup.svelte:43-177`, `Ribbon.svelte:46-129`, `MenuBar.svelte:6-29`, `PreviewPane.svelte:125-208`, `src/global.css:128-183, 341-347`
- `src/lib/virtual-keyboard.js:4-35`, `src/lib/virtual-gallery.js:5-26`
- `tests/project-contracts.test.mjs:217-241, 243-280`, `tests/virtual-keyboard.test.mjs:8-25`, `tests/browser/GalleryHarness.svelte:9-63`, `tests/browser/gallery-harness.js:25-53`

### 실행 증거

- `npm.cmd test`: 24개 테스트 모두 통과. 다만 UI 테스트는 대부분 소스 정규식 계약 검사이며, 실제 FilePane/FolderTree/ScanView/Dialog 상호작용 테스트는 없다.
- `npm.cmd run build`: Vite `7.3.6` 번들 성공(`150 modules transformed`). 빌드 성공은 아래 키보드·포커스·드래그 결함을 검증하지 않는다.

## 5. Findings

### [A02-F001] Windows 탐색기 핵심 단축키 집합이 누락되고 Ctrl+N 의미가 충돌한다

- Area: `FilePane`, `ScanView`, `TabGroup`, `MenuBar`, 주소바/검색/보기 명령
- Pass: Implementation Compliance
- Severity: Major
- Status: Confirmed
- Summary: FilePane 전역 핸들러는 `Ctrl+C/X/V`, `Delete`, `F2`, `F5`, `Escape`, `Ctrl+A`, `Ctrl+N`만 처리한다. 요구된 `Alt+Left/Right/Up`, `Alt+D`, `Ctrl+E/F`, `Alt+Enter`, `Alt+P`, `Home`, `End`, `Shift+F10`, 탭용 `Ctrl+T/W/Tab` 경로가 없다. ScanView에는 `Ctrl+A`, `Delete`, `Ctrl+Z`만 있고 F2/F5·주소/보기/탭 단축키가 없다.
- Evidence:
  - `src/components/FilePane.svelte:1299-1332`에 나열된 분기 외 Alt/Home/End/Shift+F10/Ctrl+Z 처리가 없다.
  - `src/components/FilePane.svelte:1470-1535`의 뒤로/앞으로/위로 버튼과 주소 표시 영역은 클릭만 제공하며 키보드 shortcut dispatcher가 없다.
  - `src/components/ScanView.svelte:781-808`은 `Escape`, `Ctrl/Meta+A`, `Delete`, `Ctrl/Meta+Z`만 처리한다.
  - `src/components/TabGroup.svelte:43-65`는 탭 선택, 마우스용 닫기 span, `+` 버튼만 구현한다.
  - `src/components/MenuBar.svelte:8-12`의 File/Edit/View/Tools/Help 버튼은 모두 `disabled`다.
  - `src/components/Ribbon.svelte:55`와 FilePane context menu `src/components/FilePane.svelte:1361-1366`은 새 폴더를 `Ctrl+N`으로 표시한다. FilePane는 Shift 여부를 확인하지 않으므로 `Ctrl+Shift+N`도 우연히 같은 branch를 타지만, Explorer의 `Ctrl+N`(새 창)과 제품 의미가 충돌한다.
  - Microsoft 공식 표는 위 단축키를 File Explorer 기본 동작으로 정의한다.
- Expected Basis: 사용자 목표의 “Windows 11 파일 탐색기 수준” 및 Microsoft 공식 File Explorer shortcut 표. 제품 설계 `designs.md:47-50, 90-93`의 탐색/선택/키보드 책임.
- Actual: 마우스 버튼과 일부 FilePane shortcut만 동작한다. 스캔 뷰·검색/주소 입력·탭·보기 토글은 키 조합이 일관되게 연결되지 않는다.
- Impact: 키보드 전용 사용자는 주소 이동, 검색 포커스, 속성, 미리보기, 탭 추가·닫기·전환을 수행할 수 없다. `Ctrl+N`은 새 탭/새 창이 아니라 새 폴더를 시작해 사용자의 의도와 데이터 변경 표면을 혼동시킨다.
- Suggested Action: 활성 `paneId/tabId`를 입력으로 받는 중앙 shortcut dispatcher를 두고 editable target을 예외 처리한 뒤, FilePane/Gallery/Scan/TabGroup/Ribbon의 명령을 같은 표로 연결한다. 제품이 `Ctrl+N`을 새 폴더로 유지할지 `Ctrl+Shift+N`으로 교정할지 명세를 먼저 닫는다.
- Re-audit Method: 각 명령에 대해 FilePane/Icons/ScanView와 좌우 패널·두 탭을 열고 실제 `KeyboardEvent` 표를 순회하여 포커스, 상태 변화, 호출 command를 기록한다. `Ctrl+T`, `Ctrl+W`, `Ctrl+Tab`, `Shift+F10`, Alt 조합, Home/End를 포함한다.
- Confidence: High
- Notes: `Shift+Delete`는 F001에 포함하지 않았다. 현재 안전 정책(`spec.md:40`)은 영구 삭제를 비목표로 하므로 아래 A02-F010에서 명세 충돌로 별도 분류한다.

### [A02-F002] FilePane·ScanView의 선택 모델과 키보드 선택 semantics가 서로 다르다

- Area: Ctrl/Shift click, Space/Enter, Arrow navigation, tab/pane selection state
- Pass: Implementation Compliance
- Severity: Major
- Status: Confirmed
- Summary: 일반 파일 패널은 일반 click을 단일 선택으로 만들지만, ScanView는 일반 click/Space/Enter를 토글로 처리한다. FilePane의 Shift click은 앵커 범위로 집합을 교체하고 ScanView의 Shift click은 기존 집합에 범위를 추가한다. ScanView는 선택된 행만 `tabindex=0`이고 선택이 없으면 파일 행에 키보드 진입점이 없다.
- Evidence:
  - `src/components/FilePane.svelte:509-535`는 일반 click에서 `new Set([id])`, Ctrl click에서 toggle, Shift click에서 `rangeIds`로 교체한다.
  - `src/components/FilePane.svelte:205-227`은 `Enter`, Space, ArrowUp/Down만 처리하며 Arrow 이동 시 선택 집합을 갱신하지 않는다.
  - `src/components/ScanView.svelte:482-506`은 일반 click을 `toggleSelect`로 처리하고 Shift 범위를 기존 `selectedIds`에 더한다.
  - `src/components/ScanView.svelte:508-519`은 파일 option만 ArrowUp/Down으로 순회하며 group header를 건너뛴다. `src/components/ScanView.svelte:1075-1081`은 선택된 파일만 `tabindex=0`으로 만든다.
  - `src/App.svelte:96-99`에 `leftSelected/rightSelected` 필드가 생성되지만 `TabGroup.svelte:94-107,159-172`는 FilePane에 전달하지 않고 FilePane 자체 `selectedIds`만 사용한다. 따라서 탭 전환 시 일반 파일 패널 선택은 보존되지 않는다.
- Expected Basis: `designs.md:90-93, 293-301`, `spec.md:23-24, 41, 352`의 격리된 선택 집합과 Windows Explorer식 click/Ctrl+click/Shift+click/키보드 조작.
- Actual: 같은 앱에서 FilePane와 ScanView의 plain click·Shift range 결과가 다르고, ScanView는 첫 선택 전 또는 선택 행이 가상 범위 밖에 있을 때 키보드 진입이 끊긴다. 탭 상태에 선언된 일반 패널 선택 필드는 소비되지 않는다.
- Impact: 사용자가 동일한 선택 동작을 예측할 수 없고, Space/Enter로 선택할 때 실수로 기존 집합을 해제할 수 있다. 탭 전환 후 작업 명령을 실행하면 이전 선택이 사라져 안전한 파일 정리 흐름을 방해한다.
- Suggested Action: `selectedIds`와 `anchorId/focusedId`를 공통 selection controller로 정의하고 plain/Ctrl/Shift click 및 Space/Arrow/Home/End의 정책을 FilePane·Gallery·Scan에 동일하게 적용한다. 선택 집합을 탭·패널 상태에 명시적으로 저장하거나 저장하지 않는다면 그 정책을 명세에 기록한다. ScanView group header와 file option의 roving focus도 한 모델로 통합한다.
- Re-audit Method: A/B 탭과 좌우 패널에서 1→3→5 plain/Ctrl/Shift click, checkbox, Space/Enter, Arrow/Shift+Arrow, Ctrl+Arrow+Space, 탭 왕복을 수행하고 선택 ID·앵커·포커스·ARIA를 비교한다.
- Confidence: High

### [A02-F003] 전역 키 핸들러가 검색/주소/인라인 입력의 편집 단축키를 가로채며 Escape 취소가 commit으로 이어질 수 있다

- Area: FilePane/ScanView `svelte:window` keydown, address/new-folder/rename/search inputs
- Pass: Debug / Engineering Quality
- Severity: Major
- Status: Confirmed
- Summary: FilePane와 ScanView의 전역 keydown은 `editing`, `renamingPath`, `creatingFolder` 일부 상태만 확인하고 실제 `event.target`이 text input/select인지 확인하지 않는다. 검색어 입력 중 Ctrl+A/C/V/X/Delete 등이 파일 작업으로 실행된다. 주소 입력과 새 폴더 생성은 Escape에서 상태 flag만 끄고 blur handler는 취소 여부를 확인하지 않아 입력값을 commit할 수 있다.
- Evidence:
  - `src/components/FilePane.svelte:1300-1304`는 `editing/renamingPath/creatingFolder`만 제외하고 `event.target`/`isContentEditable`를 검사하지 않는다.
  - 같은 파일에 검색 input `src/components/FilePane.svelte:1530-1535`, 고급 검색 input `1542-1549`, 새 폴더 input `1647-1661`, 이름 변경 input `1715-1726`이 있다.
  - `src/components/ScanView.svelte:784-807`에도 editable target guard가 없고 toolbar search는 `995-1000`에 있다.
  - `src/components/FilePane.svelte:1483-1492`의 주소 input Escape branch는 `editing=false`만 실행한 뒤 `onblur={commitEdit}`를 남긴다.
  - `src/components/FilePane.svelte:1653-1661`의 새 폴더 input Escape branch는 `creatingFolder=false`만 실행하며 `onblur={commitCreateFolder}`가 항상 연결되어 있다. `commitCreateFolder`(`1197-1221`)에는 취소 flag 검사가 없다.
  - 이름 변경만 `renameCancelled`(`src/components/FilePane.svelte:1110-1185`)를 별도로 두어 이 위험을 완화한다.
- Expected Basis: 일반 데스크톱 앱의 편집 컨트롤 불변조건(입력 중 Ctrl+A/C/V/X는 텍스트 편집), 제품 설계의 Escape 취소 및 File Explorer식 이름/폴더 입력 UX.
- Actual: 검색창에서 Ctrl+A를 누르면 검색 문자열이 아닌 파일 전체 선택 branch가 실행되고, Ctrl+V는 내부 파일 paste를 시도한다. 주소/새 폴더 Escape의 취소와 blur commit 순서는 보장되지 않는다.
- Impact: 사용자가 검색어를 편집하다가 파일 작업을 실행하거나, Escape로 취소했다고 믿은 경로 이동/새 폴더 생성이 실제로 수행될 수 있다. 새 폴더 생성은 파일 시스템 변경이므로 안전성 영향이 Major다.
- Suggested Action: 공통 `isEditableTarget(event.target)` guard를 모든 전역 shortcut에 적용하고 입력 자체가 처리해야 하는 이벤트는 `preventDefault`하지 않는다. 주소/새 폴더에 `cancelled` flag 또는 DOM 제거 전 blur 억제 처리를 추가하고 Escape/Enter/blur 순서를 테스트한다.
- Re-audit Method: 검색·주소·이름·새 폴더·select/number input 각각에서 Ctrl+A/C/X/V, Delete, Escape, Enter, blur를 실행해 값·선택 집합·IPC 호출을 캡처한다.
- Confidence: High for shortcut leak; Medium-High for Escape/blur ordering because a full browser event trace is unavailable. Escape/blur ordering은 런타임 이벤트 순서에 따라 Probable로 남긴다.

### [A02-F004] 커스텀 드래그·드롭이 GalleryView와 동일 패널 폴더를 지원하지 않고 modifier 상태를 잃는다

- Area: FilePane/GalleryView/FolderTree mouse drag, same/opposite pane drop target, Ctrl/Shift/Alt modifier
- Pass: Implementation Compliance
- Severity: Major
- Status: Confirmed
- Summary: 파일 드래그 시작과 FilePane 드롭 판정은 Details/List의 `.file-list`에만 연결되어 Icons/Gallery에는 연결되지 않는다. 동일 패널의 하위 폴더는 `sourceSide !== side` 조건 때문에 drop target이 되지 않는다. 드롭 시 이동/복사는 mouseup의 Ctrl만 보고 결정하며 시작 시점의 Shift/Alt/Ctrl 정책을 보존하지 않는다.
- Evidence:
  - `src/components/FilePane.svelte:586-647`의 커스텀 drag 시작은 FilePane 행 mousedown을 전제로 하고, `src/components/FilePane.svelte:675-695`는 `listEl`이 없으면 즉시 return한다.
  - Icons 분기는 `src/components/FilePane.svelte:1598-1605`에서 GalleryView에 click/dblclick/context menu만 전달한다. GalleryView `src/components/GalleryView.svelte:166-207`에는 mousedown/mousemove/drop target handler가 없다. 따라서 Icons에서 시작하거나 Icons로 드롭할 수 없다.
  - `src/components/FilePane.svelte:773-775`는 폴더 hover target을 `window.__mdi_dragging.sourceSide !== side`일 때만 설정한다. 같은 패널의 폴더 target이 배제된다.
  - `src/components/FilePane.svelte:630-641, 682-711`은 drop 시 `ctrlKey`만 전달·사용하고 Shift/Alt/start modifier를 저장하지 않는다. Ctrl을 누르고 시작했다가 놓고 drop하면 이동으로 해석될 수 있다.
  - 검색 결과 source는 `sourceFiles`인데 drag path 수집은 `src/components/FilePane.svelte:600-608`에서 `files.filter(...)`를 사용한다. 하위 폴더 검색 결과처럼 `files` 원본 목록에 없는 항목은 드래그할 수 없다.
  - `FolderTree.svelte:428-515`는 트리 target을 제공하지만, 일반 FilePane/Gallery parity를 보완하지 못한다.
  - Microsoft 공식 표는 `Ctrl+mouse drag=copy`, `Shift+mouse drag=move`, `Alt+mouse drag=shortcut`을 구분한다.
- Expected Basis: 사용자 목표의 “동일/반대 패널, drop target, modifier”와 Microsoft 공식 drag shortcut, `designs.md:61-70, 156-163`의 듀얼 패널/가상 UI 책임.
- Actual: Details/List의 서로 다른 패널과 트리 일부에서만 제한적으로 동작하며, Icons에는 드래그 경로가 없다. Ctrl/Shift/Alt 동작이 Windows와 동일하게 보존되지 않는다.
- Impact: 사용자는 보이는 아이콘을 드래그해도 아무 작업이 일어나지 않거나, 같은 패널 하위 폴더로 이동할 수 없다. modifier 손실은 복사 대신 이동을 수행할 수 있어 파일 안전성에 직접 영향을 준다.
- Suggested Action: DOM 종류와 무관한 pane-level pointer drag controller를 만들고 `pointerdown` 시 modifier/source selection을 캡처한다. Gallery item 및 list/tree를 공통 drop target registry에 등록하고 same-pane child path, same-folder no-op, self/descendant drop를 명시적으로 검증한다. 제품이 Alt shortcut을 지원하지 않으면 지원 범위를 문서에서 명시하고 UI에서 표시하지 않는다.
- Re-audit Method: Details↔Details, Details↔Icons, Icons↔Icons, List↔Tree 및 동일 패널 parent→child에 단일/다중 선택을 드래그한다. Ctrl/Shift/Alt를 시작·중간·drop까지 유지/해제하는 조합별 실제 `copy_files`/`move_files`/shortcut 결과를 확인한다.
- Confidence: High

### [A02-F005] 활성 패널과 리본 command target이 키보드/checkbox/context menu에서 안정적으로 전환되지 않는다

- Area: TabGroup pane activation, FilePane checkbox/context menu, global `__mdi_fileOps`, ScanView replacement
- Pass: Implementation Compliance
- Severity: Major
- Status: Confirmed
- Summary: 활성 패널은 pane wrapper의 mouse click으로만 바뀐다. checkbox click은 propagation을 중지하고, contextmenu와 keyboard focus에는 pane activation 경로가 없다. FilePane이 unmount될 때 `window.__mdi_fileOps`를 정리하지 않아 ScanView로 교체된 뒤 Ribbon command가 이전 FilePane closure를 가리킬 수 있다.
- Evidence:
  - `src/components/TabGroup.svelte:72-77, 136-142`는 좌우 wrapper에 `onclick`만 두고 `tabindex`, `onfocus`, key handler를 두지 않는다.
  - `src/components/FilePane.svelte:1703-1707`의 checkbox click은 `stopPropagation()`을 수행하므로 right pane checkbox를 눌러도 `onPaneActivate("right")`가 호출되지 않는다.
  - FilePane 목록 contextmenu는 `src/components/FilePane.svelte:1628-1637`에만 있고 pane activation을 호출하지 않는다. row keyboard focus에도 `onfocus`가 없다.
  - `src/components/FilePane.svelte:1438-1455`는 active일 때만 `window.__mdi_fileOps`를 설정하고 cleanup/비활성 시 reset하지 않는다.
  - `src/components/TabGroup.svelte:78-91,143-156`은 active pane을 ScanView로 교체할 수 있지만 ScanView에는 동일한 `__mdi_fileOps` 등록이 없다.
- Expected Basis: `designs.md:55, 60-63, 73-82, 286-301`의 Active Pane이 트리·단축키 대상이라는 계약과 탭/패널 격리 원칙.
- Actual: 마우스로 row를 누르는 일부 경로에서만 활성 패널이 맞춰진다. checkbox/contextmenu/keyboard 사용자는 선택한 패널과 Ribbon/FolderTree가 명령 대상으로 삼는 패널이 달라질 수 있다. ScanView 활성 상태에서도 이전 FilePane command object가 잔류한다.
- Impact: 복사·삭제·새 폴더·새로고침이 사용자가 보고 선택한 패널이 아닌 다른 패널 또는 이미 교체된 FilePane에 적용될 수 있다. 이는 듀얼 패널 파일 관리 신뢰성을 훼손한다.
- Suggested Action: pane wrapper를 명시적 focusable region으로 만들고 `focusin`, contextmenu, checkbox interaction, keyboard entry 모두 `onPaneActivate`를 거치게 한다. `__mdi_fileOps` 전역을 제거하거나 `{tabId, side, view, generation}`을 검증하는 active-command registry로 교체하고 unmount cleanup을 보장한다. Ribbon은 현재 view가 ScanView인지에 따라 ScanView API를 호출한다.
- Re-audit Method: 마우스·Tab/Shift+Tab·Shift+F10으로 좌우 pane을 교대 진입한 뒤 checkbox, row, context menu, Ribbon command를 실행하고 각 command의 `tabId/side/path`를 기록한다. FilePane→ScanView→FilePane 교체와 탭 전환도 포함한다.
- Confidence: High

### [A02-F006] FolderTree가 깊은 계층을 렌더링하지 않고 Explorer식 좌우 화살표 semantics도 완성하지 못한다

- Area: FolderTree depth/rendering, tree keyboard navigation, tree destructive context action
- Pass: Implementation Compliance
- Severity: Major
- Status: Confirmed
- Summary: 마크업은 root, depth-1 child, depth-2 sub까지만 렌더링한다. depth-2 노드에서 `toggleExpand`가 children을 로드해도 그 children을 표시하는 template가 없다. ArrowRight는 닫힌 노드 확장만 하고 이미 열린 노드의 첫 child로 이동하지 않으며, ArrowLeft는 열린 노드 접기만 하고 닫힌 노드에서 parent로 이동하지 않는다. 트리 컨텍스트 메뉴의 Delete는 확인 없이 즉시 `delete_items`를 호출한다.
- Evidence:
  - `src/components/FolderTree.svelte:241-255`의 ArrowRight/Left 분기는 각각 `toggleExpand`만 호출한다.
  - `src/components/FolderTree.svelte:556-632`에 root/depth-1/depth-2 template만 존재하며 depth-2 아래 recursive group/template가 없다.
  - `src/components/FolderTree.svelte:604-629`의 `sub`에도 child render block이 없고, `loadChildren`은 `src/components/FolderTree.svelte:159-166`에서 데이터만 캐시한다.
  - treeitem에는 `aria-level`, `aria-posinset`, `aria-setsize`와 nested `role="group"`이 없고, quick access는 `aria-expanded` 없이 같은 tree에 섞인다(`518-634`).
  - `src/components/FolderTree.svelte:363-379`의 Delete action은 ConfirmDialog를 거치지 않고 즉시 `cmd("delete_items", ...)`를 호출한다.
- Expected Basis: 사용자 목표의 Explorer-level tree navigation, `designs.md:52-55, 293-301`, 안전 삭제 확인 정책 `designs.md:47-50` 및 Microsoft의 tree Arrow behavior.
- Actual: 3단계 이상 경로는 실제 트리로 탐색할 수 없고, Arrow 키로 parent/first-child 이동이 되지 않는다. 우클릭 Delete는 파일 패널/스캔 뷰와 달리 무확인 실행된다.
- Impact: 깊은 폴더 탐색이 막히고 screen reader가 트리 계층을 알 수 없다. 오조작 시 확인 없이 폴더를 휴지통으로 이동할 수 있어 안전성·일관성이 Major다.
- Suggested Action: recursive tree renderer 또는 명시적 flatten model(`level/posinset/setsize/parent`)을 도입하고 APG tree keyboard semantics를 구현한다. 트리 Delete도 공통 ConfirmDialog와 결과/부모 refresh 경로를 사용한다.
- Re-audit Method: 4단계 이상 임시 fixture에서 expand/ArrowRight/Left/Up/Down/Enter/Space를 순회하고 DOM tree/accessibility tree를 비교한다. 우클릭 Delete는 취소 시 command 미호출, 확인 시 단 한 번 호출인지 검증한다.
- Confidence: High

### [A02-F007] 확인·충돌·속성·작업 다이얼로그의 포커스 격리와 Escape 계약이 불완전하다

- Area: ConfirmDialog, ConflictDialog, PropertiesDialog, FileOpProgress modal behavior
- Pass: Implementation Compliance
- Severity: Major
- Status: Confirmed
- Summary: ConfirmDialog와 PropertiesDialog는 ARIA role 일부만 선언하고 열릴 때 첫 포커스를 이동시키거나 닫힌 뒤 이전 포커스를 복원하지 않는다. focus trap/inert background가 없으며, ConfirmDialog의 overlay keydown은 포커스된 버튼 종류를 확인하지 않고 Enter를 항상 confirm으로 처리한다. ConflictDialog와 FileOpProgress에는 modal/dialog semantics와 Escape 경로가 없다.
- Evidence:
  - `src/components/ConfirmDialog.svelte:27-31, 34-76`은 overlay descendant keydown만 듣고 `Enter`에서 무조건 `handleConfirm()`을 호출한다. Cancel 버튼에 포커스한 뒤 Enter를 눌러도 confirm 경로다. 열림 시 focus 호출, trap, return focus가 없다.
  - Confirm overlay에는 `tabindex`가 없고 `src/components/FilePane.svelte:1777-1788`의 전역 keydown은 다이얼로그가 떠도 계속 등록된다. 포커스가 underlying row에 남으면 overlay keydown이 수신되지 않는다.
  - `src/components/PropertiesDialog.svelte:103-115`는 `role="dialog"`, `aria-modal`, `tabindex="-1"`만 제공하고 focus 이동/trap/restore를 구현하지 않는다. Escape는 `65-67`의 overlay descendant handler에 의존한다.
  - `src/components/ConflictDialog.svelte:66-143`에는 `role="dialog"/aria-modal/aria-labelledby`와 keydown/Escape handler가 없다.
  - `src/components/FileOpProgress.svelte:101-165`는 단순 overlay와 cancel button만 렌더링하며 `role="dialog"`, `role="progressbar"`, Escape 취소가 없다.
- Expected Basis: report scope의 “dialog focus/escape”, `designs.md:278-284, 293-301`의 접근 가능한 동적 상태, WAI-ARIA modal invariant 및 기본 keyboard dialog behavior.
- Actual: 키보드 사용자가 다이얼로그를 열어도 focus가 배경에 남을 수 있고, Escape가 닫히지 않거나 Cancel focused Enter가 confirm으로 바뀐다. 복사/이동 충돌에서는 keyboard-only 취소도 보장되지 않는다.
- Impact: 확인 없이 destructive action을 실행하거나, 충돌 대화상자에서 작업이 멈춘 채 사용자가 조작할 수 없는 상태가 된다. screen reader는 modal 경계와 현재 focus를 안정적으로 알 수 없다.
- Suggested Action: 공통 Modal primitive에서 open 시 첫 안전 버튼/제목에 focus, `Tab/Shift+Tab` trap, close 시 invoker 복원, background inert/shortcut suspension을 제공한다. Enter는 실제 focused button의 native activation에 맡기고 Escape는 모든 modal에 명시한다. Conflict/FileOpProgress에 dialog/status/progressbar 이름과 값도 추가한다.
- Re-audit Method: keyboard-only로 Delete→Confirm에서 Cancel/Confirm 각각 Enter, Escape, Tab 순환을 반복하고, 충돌/속성/작업 overlay에서 같은 시나리오 및 screen-reader accessibility tree를 확인한다.
- Confidence: High

### [A02-F008] ARIA 구조와 동적 상태 알림이 가상 목록·탭·토글의 실제 UX를 설명하지 못한다

- Area: FilePane/Gallery/Scan listbox, FolderTree, result tabs, Ribbon toggles, progress/search status
- Pass: Implementation Compliance
- Severity: Major
- Status: Confirmed
- Summary: listbox/option과 tree/treeitem의 최소 role·`aria-selected`는 있으나 가상 목록의 setsize/posinset, active descendant 또는 logical focus 정보가 없다. ScanView listbox 안에 group header `role="button"`과 option이 혼합되고, 결과 tab 버튼에는 `role="tab"/aria-selected`가 없다. Ribbon 토글에는 `aria-pressed`가 없고, 소스 전반에 `aria-live`가 없어 검색/스캔/작업 진행과 결과 변화가 screen reader에 공지되지 않는다.
- Evidence:
  - `src/components/FilePane.svelte:1628-1683`와 `GalleryView.svelte:166-186`은 listbox/option/selected만 선언한다. 가상 logical 전체 크기·위치 속성이 없다.
  - `src/components/ScanView.svelte:1031-1081`은 listbox direct children으로 group header `role="button"`과 file option을 함께 렌더링하며, group header에 `aria-controls`가 없다.
  - `src/components/FilePane.svelte:1588-1592`의 result tablist 버튼에는 `role="tab"`, `aria-selected`, `aria-controls`가 없다.
  - `src/components/FolderTree.svelte:533-634`는 treeitem의 계층 속성과 nested group semantics가 없다.
  - `src/components/Ribbon.svelte:95-119`의 Hidden/Extensions/Checkbox/Preview 토글은 visual `class:active`만 있고 `aria-pressed`가 없다.
  - `rg -n 'aria-live' src` 결과는 `tests/browser/GalleryHarness.svelte`에만 존재하며 제품 component에는 없다. `designs.md:280-284`는 동적 상태와 오류를 `aria-live`로 제공하도록 요구한다.
- Expected Basis: `designs.md:280-284, 293-301`, 사용자 목표의 screen-reader 상태 확인, ARIA listbox/tree/tab/modal 계약.
- Actual: 화면을 보는 사용자는 일부 색상/포커스 변화를 볼 수 있지만 보조 기술은 가상 전체 목록 위치, 선택·확장 상태의 계층, 진행/오류/검색 결과 변화를 일관되게 알 수 없다.
- Impact: 대량 파일에서 화면 밖 item을 탐색하는 screen-reader 사용자는 현재 위치·전체 크기를 알 수 없고, 작업 완료/취소/오류를 놓칠 수 있다. 토글 상태를 읽지 못해 Hidden/Preview를 잘못 사용할 수 있다.
- Suggested Action: FilePane/Gallery/Scan에 roving focus와 `aria-setsize/posinset` 또는 `aria-activedescendant`를 연결하고, tree는 nested group/level/position semantics를 구현한다. result tabs와 Ribbon 토글을 APG tab/button contract로 보강하고, 검색/스캔/file-op/empty/error 상태에 localized live region을 추가한다.
- Re-audit Method: accessibility tree에서 각 view의 name/role/selected/expanded/posinset/level/live 상태를 확인하고, 100k fixture에서 screen-reader focus가 logical index와 일치하는지 검증한다.
- Confidence: High

### [A02-F009] FilePane/ScanView의 가상 목록은 스크롤·경로 변경 후 키보드 진입점을 잃고 ScanView는 전체 결과를 비가상 렌더링한다

- Area: FilePane virtual list, Gallery virtual grid, ScanView large result list, Home/End boundaries
- Pass: Debug / Engineering Quality
- Severity: Major
- Status: Confirmed
- Summary: FilePane의 row `tabindex`는 `lastAnchor`가 현재 visible range에 있을 때만 0이고 Gallery는 `focusedIndex`가 visible range에 있을 때만 0이다. 마우스 wheel로 멀리 스크롤하거나 새 경로/검색 결과로 바뀌어 anchor가 범위 밖이 되면 모든 visible row가 `tabindex=-1`이 되어 Tab으로 재진입할 수 없다. Home/End handler도 없다. Gallery column 계산은 CSS grid의 실제 auto-fill 계산과 off-by-one이 될 수 있고, ScanView는 `displayItems` 전체를 `#each`로 렌더링한다.
- Evidence:
  - `src/components/FilePane.svelte:1680-1683`은 `idx === lastAnchor` 또는 초기 idx 0만 focusable로 만든다. `src/components/FilePane.svelte:230-244`의 scroll reset은 anchor를 reset하지 않는다.
  - `src/components/GalleryView.svelte:23,36-47,184-186`은 `focusedIndex`를 유지한 채 visible slice만 렌더링한다. `src/components/GalleryView.svelte:36`의 `floor((viewportWidth - 32) / 146)`은 CSS `minmax(130px,1fr)+gap:16px`의 경계에서 실제 column count와 달라질 수 있다.
  - `src/components/FilePane.svelte:216-227`와 `GalleryView.svelte:140-163`에는 Arrow만 있고 Home/End handler가 없다.
  - `src/components/ScanView.svelte:249-329, 1044-1105`는 displayItems를 전부 계산·렌더링하며 virtual range/overscan이 없다.
  - 현재 pure tests `tests/virtual-keyboard.test.mjs:8-25`와 `tests/project-contracts.test.mjs:145-158`는 수학 함수만 검증하고 scroll 후 DOM focus, CSS column boundary, ScanView 규모를 검증하지 않는다.
- Expected Basis: `spec.md:69, 897`, `designs.md:90-93, 163, 278-284`의 100k 가상 스크롤·logical focus 계약 및 사용자 요청의 virtual scrolling boundary.
- Actual: offscreen Arrow 이동을 일부 계산하지만 wheel/path-change로 focusable DOM이 사라질 수 있고, ScanView large result는 DOM 규모가 결과 수에 선형이다.
- Impact: 키보드 사용자가 대량 목록을 스크롤한 뒤 목록에 다시 들어갈 수 없고, 100k 유사 그룹 결과에서 프레임·메모리 예산을 초과할 수 있다. Home/End가 없어 끝 경계 확인도 불가능하다.
- Suggested Action: `focusedId`를 index와 분리해 visible range가 바뀌면 nearest visible item으로 roving focus를 보정하고, path/result 변경 시 anchor를 명시적으로 reset한다. Home/End/Page 이동을 logical index로 구현한다. Gallery column count는 실제 content width/gap 공식과 동일하게 계산하고 ScanView도 bounded virtual list를 도입한다.
- Re-audit Method: 100k List/Icon fixture에서 top→middle→bottom wheel 후 Tab/Arrow/Home/End를 반복하고 visible DOM 수, focused logical index, scrollTop을 기록한다. ScanView 10k/100k group fixture에서 render time/DOM count를 측정한다.
- Confidence: High for stale tabindex/Home-End and non-virtual ScanView; Medium-High for CSS column boundary until live layout is measured.

### [A02-F010] Ctrl+Z Undo는 실제 복원을 수행하지 않으며 Shift+Delete 정책이 사용자 목표와 명세 사이에서 닫히지 않았다

- Area: ScanView/FilePane deletion and undo safety
- Pass: Implementation Compliance
- Severity: Major
- Status: Confirmed
- Summary: ScanView는 삭제된 항목을 `deleteStack`에 쌓지만 `doUndo()`가 복원 command 없이 안내 toast만 표시한다. FilePane에는 Ctrl+Z branch 자체가 없다. 반면 `spec.md`와 README는 삭제된 파일 복원 Undo를 성공 기준/사용자 기능으로 기술한다. Shift+Delete는 현재 Delete와 같은 휴지통 경로로 처리되며 영구 삭제를 하지 않는데, 이것은 안전 정책에는 부합할 수 있으나 Windows shortcut parity와의 우선순위가 문서에 명확하지 않다.
- Evidence:
  - `src/components/ScanView.svelte:625-668`에서 `delete_files` 후 `deleteStack`만 갱신하고 `doUndo()`(`665-668`)는 `restoreRecycleNotice` toast만 보낸다.
  - `src/components/ScanView.svelte:784-807`의 Ctrl+Z branch는 no-op `doUndo()`를 호출한다.
  - `src/components/FilePane.svelte:1306-1332`에는 Ctrl+Z branch가 없다.
  - `spec.md:23,32`는 Undo stack과 삭제 파일 복원을 목표/성공 기준으로 둔다. `README.md:103-106`도 Undo로 복원한다고 안내하며, `IMPLEMENTATION_SUMMARY.md:21-24`는 복원 처리를 주장한다.
  - `src/components/FilePane.svelte:1315-1317` 및 ScanView `800-803`은 Shift 여부와 무관하게 Delete 확인을 실행한다.
  - Microsoft 공식 표는 Shift+Delete를 Recycle Bin을 건너뛰는 영구 삭제로 명시하지만, `spec.md:40`은 영구 삭제를 비목표로 둔다.
- Expected Basis: `spec.md:23,32,40`, README 사용 가이드, 사용자 목표의 파일 관리 신뢰성·안전성. Shift+Delete는 안전 정책과 Windows 기준의 충돌이므로 명세 authority 확인이 필요하다.
- Actual: Ctrl+Z를 눌러도 파일이 Recycle Bin에서 복원되지 않는다. FilePane 삭제 후에는 Ctrl+Z가 아무 동작도 하지 않는다. Shift+Delete는 안전 휴지통 삭제와 같은 결과다.
- Impact: 사용자는 “Undo”를 믿고 삭제할 수 있지만 실제 복원이 불가능하다. 잘못된 삭제를 되돌릴 수 없어 데이터 관리 신뢰성의 핵심 성공 기준을 충족하지 못한다.
- Suggested Action: 휴지통 항목과 원래 경로를 추적하는 명시적 restore API/계약을 설계하거나, 복원이 지원되지 않는다면 Undo UI·문서·shortcut을 제거하고 acceptance를 명세에서 수정한다. Shift+Delete는 영구 삭제를 금지하는 안전 정책을 유지할지, 별도 확인 후 지원할지 `spec.md`에 결정하고 UI shortcut 표와 테스트를 동기화한다.
- Re-audit Method: 격리된 fixture를 휴지통으로 이동한 뒤 ScanView/FilePane에서 Ctrl+Z를 반복하고 원래 경로·파일 내용·stack 상태를 확인한다. Shift+Delete는 명세 결정에 따라 영구/휴지통 결과 및 confirm 문구를 검증한다.
- Confidence: High for no-op Undo and current Shift+Delete actual; intended Shift+Delete policy requires clarification.

### [A02-F011] 파일 더블클릭 활성화가 폴더에만 구현되어 Explorer 기본 파일 열기가 없다

- Area: FilePane/GalleryView file activation
- Pass: Implementation Compliance
- Severity: Major
- Status: Confirmed
- Summary: Details/List와 Gallery의 double-click/Enter는 `enterFolder(file)`만 호출하고, 이 함수는 `file.isDir`일 때만 `navigateTo`한다. 일반 파일은 아무 동작도 하지 않는다. 문서의 FilePane 책임은 파일 더블클릭 시 시스템 탐색기 연동을 명시한다.
- Evidence:
  - `src/components/FilePane.svelte:500-504`의 `enterFolder`는 디렉터리 조건만 처리한다.
  - Details row `src/components/FilePane.svelte:1688-1689`, Gallery binding `1598-1605`, Gallery item `src/components/GalleryView.svelte:187-192`은 모두 같은 callback을 사용한다.
  - `src-tauri/src/main.rs:728,3197-3203,3242-3250`에는 `open_in_explorer`/`share_file_windows`가 등록되지만 FilePane double-click에서 호출하는 `cmd` 경로는 없다. `share_file_windows`는 컨텍스트 메뉴의 “탐색기에서 표시” 용도(`FilePane.svelte:1268-1276`)다.
  - `designs.md:61-63`은 파일 더블클릭 시 시스템 탐색기 연동을 기대한다.
- Expected Basis: `designs.md:61-63`, `spec.md:164-179` command contract 및 Windows Explorer 기본 파일 활성화.
- Actual: 폴더만 진입하고 파일 double-click/Enter는 무반응이다.
- Impact: 파일 관리자 기본 동작인 열기/활성화가 없어 Explorer 동등성이 성립하지 않는다. 사용자는 “반응 없음”을 오류로 인식한다.
- Suggested Action: 파일 종류별 명시적 open policy를 정하고 `open_in_explorer` 또는 안전한 OS open command를 WebView permission/IPC 계약에 연결한다. 지원하지 않을 경우 file activation을 “미지원”으로 시각·접근성 상태에 표시하고 문서의 완료 주장을 낮춘다.
- Re-audit Method: txt/image/archive/executable fixture에서 double-click, Enter, context menu “탐색기에서 표시”를 각각 수행하고 대상 앱/Explorer focus 및 오류 상태를 확인한다.
- Confidence: High

### [A02-F012] 현재 자동화는 상호작용 회귀를 검증하지 못한다

- Area: Tests/harness coverage for keyboard, selection, drag/drop, dialogs, tabs
- Pass: Debug / Engineering Quality
- Severity: Major
- Status: Confirmed
- Summary: `npm test`는 24개 테스트가 통과하지만 UI 핵심 테스트는 문자열/정규식으로 role과 handler의 존재만 확인한다. 실제 click modifier, keyboard event propagation, focus, modal trap, drag/drop target, command payload, tab isolation을 실행하는 harness는 없다. 브라우저 하네스는 100k Gallery 성능·가상 DOM 관찰과 단일 selection callback만 제공한다.
- Evidence:
  - `tests/project-contracts.test.mjs:217-241`은 `role`, `aria-selected`, handler 문자열 존재만 assert한다.
  - `tests/project-contracts.test.mjs:243-280`도 command에 `jobId`와 component markup 존재만 검사한다.
  - `tests/virtual-keyboard.test.mjs:8-25`는 순수 `nextVirtualIndex`/`scrollTopForVirtualIndex` 수학만 검사한다.
  - `tests/browser/GalleryHarness.svelte:17-23`의 `selectItem`은 항상 `new Set([file.path])`로 교체하므로 Ctrl/Shift selection semantics를 검증하지 않는다. `tests/browser/gallery-harness.js:25-53`은 scroll/performance 결과만 측정한다.
  - FilePane, FolderTree, ScanView, ContextMenu, Confirm/Conflict/Properties/FileOpProgress, TabGroup에 대응하는 runtime harness가 없다.
- Expected Basis: `AI_AUDIT_DOC_STANDARD.md`의 결정적 검증·실행 증거 요구, `BUILD_GUIDE.md:139-163` Phase 4 수동 시나리오, 사용자 목표의 complete support.
- Actual: build/test green은 정적 계약과 순수 수학만 보장한다. 이 보고서의 Major 결함 대부분을 현재 테스트가 실패로 잡지 못한다.
- Impact: 회귀가 통과 상태로 배포될 수 있고, 특히 잘못된 modifier/drop/confirm/active-pane command 같은 데이터 변경 위험을 자동 검출하지 못한다.
- Suggested Action: 최소한 isolated mock `cmd/listen` 기반 component harness 또는 Playwright/WebView2 harness를 추가해 shortcut matrix, selection model, virtual focus, drag/drop, modal focus, tab/pane routing, IPC payload를 행동 assertion으로 잠근다. `aria-live`, role/name/selected/expanded도 accessibility tree 검사로 보강한다.
- Re-audit Method: 실제 browser/Tauri 환경에서 각 시나리오를 deterministic fixture와 mock backend로 실행하고, command call log·DOM focus·ARIA snapshot·console error를 저장한다. 사용자 파일을 쓰는 E2E는 temp fixture와 cleanup guard 안에서만 수행한다.
- Confidence: High

## 6. Uncertainties and Clarifications Needed

### [A02-C001] Shift+Delete 안전 정책의 우선순위

- 현재 구현은 Shift+Delete를 일반 Delete와 동일하게 휴지통으로 보낸다. 이는 `spec.md:40`의 영구 삭제 비목표와 일치하지만 Microsoft Explorer shortcut parity에는 불일치한다.
- 제품 authority가 안전 정책이면 UI/README에서 “Shift+Delete도 복구 가능한 삭제”로 명시하고 shortcut 비교 범위를 축소해야 한다. Explorer parity가 authority면 별도 영구 삭제 확인·권한·복구 불가 경고가 필요하다. 결정 전에는 이를 `Needs Spec Clarification`으로 유지한다.

### [A02-C002] 일반 FilePane 선택의 탭 전환 persistence

- `App.createTab`에는 `leftSelected/rightSelected`가 있으나 실제 FilePane은 내부 state를 사용한다. 일반 파일 패널 선택을 탭 왕복 후 유지해야 하는지, 탭 전환 시 선택을 의도적으로 초기화해야 하는지 현재 문서가 ScanView만큼 명확하지 않다.

### [A02-C003] 파일 double-click의 의도된 OS 동작

- 설계 문서는 파일 double-click OS 연동을 요구하지만 현재 permission 표는 `open_in_explorer`를 WebView에 허용하지 않는다. “파일 열기”를 OS 기본 앱으로 할지, Explorer에서 표시할지, 앱 내부 preview만 제공할지 명세와 permission authority를 닫아야 한다.

### [A02-C004] 실제 Tauri/WebView2에서 Shift+F10과 contextmenu event 합성

- 소스에는 명시적 Shift+F10 handler가 없지만 일부 WebView는 focused element에 native `contextmenu` event를 합성할 수 있다. ScanView에는 contextmenu binding 자체가 없으므로 전체 view parity는 불충분하다. WebView2 runtime에서 event 발생·target·focus restore를 직접 확인해야 한다.

## 7. Perspective Decision

`REWORK REQUIRED`.

현재 빌드와 정적 계약 테스트는 통과하지만, 사용자 핵심 목표인 Windows Explorer 수준의 키보드/선택/드래그/탭·패널 포커스와 파일 관리 안전성에 대해 Major confirmed finding이 남아 있다. 특히 A02-F001, A02-F004, A02-F005, A02-F007, A02-F009, A02-F010은 실제 사용자 조작 또는 파일 변경 경로를 차단·오염시킬 수 있으므로 이 관점에서 PASS로 판정할 수 없다. A02-F010의 Undo no-op은 `spec.md`의 안전성 성공 기준과 직접 충돌한다.

### 우선 수정 순서

1. A02-F010: 실제 Undo 또는 명세·UI·README 정렬, Shift+Delete 정책 확정
2. A02-F005/A02-F007: active pane/command registry와 modal focus/keyboard boundary 정리
3. A02-F001/A02-F003: shortcut dispatcher 및 editable target guard, Escape cancel semantics
4. A02-F002/A02-F009: 공통 selection/roving focus/logical virtual list model
5. A02-F004/A02-F006/A02-F011: Gallery·same-pane DnD, recursive tree, 파일 activation
6. A02-F012: runtime UI/E2E 및 accessibility 회귀 harness 추가

## 8. Re-audit Checklist

- [ ] Microsoft shortcut matrix의 각 조합이 view·pane·tab별로 기대 command/state를 만든다.
- [ ] Ctrl/Shift click, Ctrl+Arrow+Space, Shift+Arrow, Space/Enter, Home/End가 FilePane/Gallery/Scan에서 일관된다.
- [ ] 검색/주소/rename/new-folder 입력 중 전역 shortcut이 텍스트 편집을 가로채지 않는다.
- [ ] Escape는 주소/새 폴더/rename/modal에서 commit 없이 취소되고, Enter는 focused action만 실행한다.
- [ ] Details/List/Gallery/Tree의 drag 시작·hover·drop이 same/opposite pane과 nested target에서 동작하고 Ctrl/Shift/Alt modifier를 보존한다.
- [ ] active pane은 click, checkbox, contextmenu, focus, keyboard 모두에서 일치하며 ScanView 전환/탭 전환 뒤 stale global command가 없다.
- [ ] tree 깊이·Arrow parent/child semantics와 `aria-level/posinset/setsize`가 정확하다.
- [ ] 모든 modal이 initial focus, trap, restore, Escape, dialog name을 갖고 background shortcut을 차단한다.
- [ ] listbox/tab/toggle/progress/search 상태에 role/name/selected/expanded/pressed/live/position semantics가 있다.
- [ ] wheel/path/result 변화 후 항상 하나의 visible logical focus target이 있고 Home/End가 가상 범위를 끝까지 이동한다.
- [ ] ScanView large result가 bounded DOM을 유지한다.
- [ ] Ctrl+Z가 실제 Recycle Bin 복원을 검증하고, product policy에 따라 Shift+Delete 동작과 문서가 일치한다.
- [ ] 행동 기반 browser/Tauri harness가 command payload, focus, ARIA snapshot, console error를 기록한다.

## 9. Coder Handoff

`C:\LocalDev\rust\MDI_Cleaner\docs\multi_audit\1\sub_audit_02_interaction_shortcuts.md`를 먼저 읽고, 각 finding을 현재 `spec.md`·`designs.md` 및 실제 코드에 대조하여 검토한 뒤 우선순위대로 수정하세요. 계약 변경이 필요하면 관련 문서를 먼저 갱신하고, 수정 후 keyboard/selection/drag/drop/dialog/tab 행동 테스트와 빌드·재감사 증거를 기록하세요.
