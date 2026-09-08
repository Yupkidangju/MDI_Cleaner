# MDI Cleaner 시스템 디자인 명세 (designs.md)

## 2026-09-08 2차 감사 보강

16차 보강: context menu는 활성 menuitem으로만 초기/Up/Down/Home/End focus를 이동한다. 전부 disabled이면 메뉴 container를 focus하고 Escape로 닫을 수 있다. Escape·action·outside close는 invoker를 복원하되 action이 새로 여는 modal의 focus를 사후에 덮어쓰지 않는다.

- 경로 이동의 breadcrumb/Up은 UNC server/share를 단일 절대 root로 취급한다.
- Gallery Shift+Arrow/Home/End는 기존 선택 anchor를 사용한다. 데이터 축소 시 focus index와 가상 scroll을 보정한다. Quick Access는 별도 최초 Tab 진입점을 제공하고 내부 Arrow/Home/End로 순회한다.
- 검색 결과 표면은 실제 탭 전환 widget이 아닌 결과 제어 group이다. search 상태는 polite status, scan 수치는 이름 있는 progressbar로 노출한다.
- archive Cancel은 registry type을 기준으로 IPC를 선택한다. 취소 실패는 오류와 재시도 가능 상태로 표시한다. 같은 pane 작업 중 Delete/rename/붙여넣기 shortcut은 차단하되 반대 pane와 Cancel은 유지한다.
- ScanView unmount는 해당 run의 취소를 요청하고 다음 mount는 진행 중 boolean을 복원하지 않는다. worker terminal의 전체 수명 실기 검증은 2차 감사 evidence의 미완료 항목을 따른다.

이 문서는 **MDI Cleaner**의 사용자 인터페이스(UI), 사용자 경험(UX), 화면 레이아웃 및 디자인 토큰을 규정하는 설계 지침서(Source of Truth)다.

---

## 1. ASCII 기반 프로젝트 디자인 구조도
애플리케이션은 아래와 같은 전형적인 Commander 스타일의 **듀얼 패널(좌/우 독립 뷰) 및 사이드바 트리** 레이아웃을 취한다.

```
┌────────────────────────────────────────────────────────────────────────┐
│  File(F)  Edit(E)  View(V)  Tools(T)  Help(H)              [MenuBar]   │
├────────────────────────────────────────────────────────────────────────┤
│ 🔍 Scan   🗑 Delete  ♻ Recycle Bin | 🌐 EN/KO/JA/ZH | ⚙ Settings [Ribbon] │
├──────────────┬─────────────────────────────────────────────────────────┤
│ [FolderTree] │ [TabGroup]                                              │
│ - Desktop    │ ┌ Tab 1 ┐┌ Tab 2 ┐┌ + ┐                                 │
│ - Documents  │ ├───────────────┴───────────────┬───────────────────────┤
│ - Downloads  │ │ [Left Pane] (Active*)         │ [Right Pane]          │
│   - Work     │ │ Address: C:\Downloads         │ Address: D:\Backup    │
│   - Temp     │ ├───────────────────────────────┼───────────────────────┤
│              │ │ 📂 ..                         │ 📂 ..                 │
│              │ │ 📄 file_final.mp4 (1.2GB)     │ 📄 file_final.mp4     │
│              │ │ 📄 file_final_v2.mp4 (1.1GB)  │ 📄 file_final_v2.mp4  │
│              │ │                               │                       │
│              │ │ [ScanView] (스캔 전환 시 노출) │                       │
│              │ │ [ g1 (Similarity: 0.95) ]     │                       │
│              │ │  [x] file_final_v2.mp4        │                       │
│              │ │  [ ] file_final.mp4           │                       │
├──────────────┴─┴───────────────────────────────┴───────────────────────┤
│ Scanned: 105 files | Groups: 1 | Selected: 2 files (2.3GB) [StatusBar] │
└────────────────────────────────────────────────────────────────────────┘
```

---

## 2. 각 부분별 기능 상세 설명

### 2.1 MenuBar (메뉴바)
- **위치**: 셸 최상단 고정 (`height: 30px`).
- **기능**: 표준 데스크톱 메뉴(파일, 편집, 보기, 도구, 도움말)를 제공한다.
- **클릭 정책**: 각 항목 클릭 시 단축키 안내 팝업 또는 정보 창이 활성화된다.

### 2.2 Ribbon (리본 툴바)
- **위치**: 메뉴바 하단 고정 (`height: 48px`).
- **기능 버튼 정책**:
  - `스캔(Scan)`: 현재 포커싱된 활성 패널의 경로를 스캔 대상으로 지정하여 해당 패널을 `ScanView`로 전환한다.
  - `선택 삭제(Delete)`: 스캔 뷰 또는 파일 패널에서 체크된 파일들을 휴지통으로 안전 삭제하기 위한 삭제 확인 다이얼로그를 띄운다.
  - `휴지통 안내`: 앱 내 복원 기능을 가장하지 않고 Windows 휴지통에서 수동 복원해야 함을 안내한다.
  - `다국어 셀렉터`: 영어/한국어/일본어/중국어 번체/중국어 간체 언어를 실시간 변경한다. Svelte 5 Rune의 `$state` 바인딩을 통해 전체 번역 사전(`t()`)이 갱신된다.

### 2.3 FolderTree (폴더 트리 사이드바)
- **위치**: 메인 영역 좌측 (`default width: 220px`, 드래그 리사이즈 지원).
- **기능**: Desktop/Documents/Downloads와 OS picker에서 사용자가 선택한 외장·NAS session root를 탐색기 트리 구조로 노출한다. 전체 드라이브는 자동 노출하지 않는다.
- **클릭 정책**: 폴더 노드를 싱글 클릭하면, 현재 포커싱을 갖고 있는 **활성 패널(Active Pane)**의 경로가 해당 폴더 경로로 갱신되며 파일 목록이 새로 로드된다.

### 2.4 TabGroup & FilePane (탭 그룹 및 듀얼 패널)
- **위치**: 메인 영역 우측 전반.
- **탭 기능**: 다중 탭 관리 지원. 각 탭은 독립된 `leftPath`, `rightPath`, `leftScan`, `rightScan` 상태를 가진다. `leftView/rightView`처럼 추상 이름만 남기는 방식은 금지하며, 실제 렌더링 분기는 `ScanSessionState.active`로 닫는다.
- **듀얼 패널**:
  - `left`와 `right` 두 개의 `FilePane` 또는 `ScanView` 컴포넌트가 좌우 50% 너비로 나란히 배치된다.
  - 포커싱된 패널 테마는 보더나 하이라이트를 통해 명확히 식별(Active Pane)되어 트리의 조작 및 단축키 대상이 된다.
  - 파일 패널 안에서 파일을 더블클릭하면 폴더일 경우 하위 경로로 진입하고, 파일일 경우 시스템 탐색기를 통해 연동한다.

### 2.5 ScanView (유사 중복 스캔 뷰)
- **위치**: 탭 내의 개별 패널 영역 (`FilePane`에서 스캔 완료 시 전환).
- **스캔 프로그레스 오버레이**: 스캔 진행률(%), 처리 파일 수, 스캔 속도(files/s), 경과 시간, ETA를 실시간 팝업 카드로 띄운다. 오버레이는 반드시 해당 패널 내부의 `position: relative` 컨테이너를 기준으로 렌더링하며, 탭 바 또는 반대쪽 패널 클릭을 차단해서는 안 된다. 취소 버튼 클릭 시 `cancel_scan(scanId)`만 호출한다.
- **그룹핑 뷰 구성**: 유사 중복 파일들을 그룹 헤더(`groupId` 및 대표 공통 토큰 라벨) 아래에 인터리빙(Interleaving) 구조로 리스트 렌더링한다.
- **자동 선택 (Auto Select)**: 버튼 클릭 시 각 그룹 내 최신 수정 날짜이면서 가장 용량이 큰 원본 1개를 제외한 나머지 복사본 파일들을 일괄 선택(`selectedIds`)한다.
- **반대쪽 패널 전송**: 스캔 뷰에서 선택된 중복 파일들을 복사(`copy_files`) 또는 이동(`move_files`)하여 반대쪽 패널의 경로로 대피 및 정리할 수 있는 툴 버튼을 제공한다.


### 2.6 Phase 3A 탭별 ScanView CTA 및 렌더링 정책
탭별 유사도 분석 화면은 `activeTab[side + "Scan"].active`가 `true`일 때만 렌더링한다. `scanSide === "left"`처럼 루트 전역 side 값만으로 렌더링을 결정하는 구현은 실패로 판정한다.

| UI 요소 | 활성화 조건 | 클릭 후 상태 변경 | 금지 동작 |
| --- | --- | --- | --- |
| `Scan` 리본 버튼 | `activeTabId`와 `activePane`이 존재하고 해당 패널의 `path`가 비어 있지 않음 | 해당 패널의 `ScanSessionState.active = true`, 신규 `scanId` 생성 | 다른 탭의 `ScanSessionState` 변경 |
| 폴더 트리 `유사도 스캔` | 우클릭 대상 `nodePath`가 폴더이며 활성 탭이 존재함 | `startScan(activeTabId, activePane, nodePath)` 호출 | 탭 ID 없이 전역 `scanPath`만 변경 |
| `파일뷰로 돌아가기` | 현재 패널의 `ScanSessionState.active === true` | 현재 패널의 스캔 세션만 `Idle`로 리셋 | 탭 전체 닫기 또는 반대쪽 패널 리셋 |
| `취소` | `phase === "scanning" || phase === "grouping"` | `cancel_scan(scanId)` 호출 후 현재 패널만 `cancelled` 처리 | 전역 스캔 취소로 모든 탭 중단 |
| `자동 선택` | `phase === "ready"`이고 `files.length > 0` | 현재 세션의 `selectedIds`만 갱신 | 다른 탭의 선택 집합 공유 |

### 2.7 StatusBar (상태바)
- **위치**: 셸 최하단 고정 (`height: 24px`).
- **기능**: 현재 선택된 폴더 내 전체 파일 수, 유사 그룹 수, 사용자가 선택한 총 용량 및 개수를 실시간 요약하여 출력한다.

---

## 3. 구현 시 주의사항 및 요청사항
- **반응성 바인딩 정책**: Svelte 5 Runes의 `$derived` 및 `$derived.by`를 사용하여 대량의 리스트 필터링(확장자 유형 필터, 크기 임계값 필터, 검색 쿼리 필터) 및 누적 크기 합산 처리를 프레임 지연 없이 O(1) 수준에서 최적화하여 구현해야 한다.
- **대량 리스트 가상 스크롤**: 100,000개 이상의 파일을 노출해도 메모리 릭이나 UI 버벅임이 발생하지 않도록 화면에 노출되는 Row만 물리 DOM으로 렌더링하는 가상 스크롤링 기법을 적용한다.
- **사용자 선택 액션 동기화**: 마우스 클릭(Click), 복수 범위 선택(Shift+Click), 개별 반전 선택(Ctrl+Click) 및 키보드 단축키(A, Delete, Ctrl+Z) 조작이 스크롤 이동 중에도 중단되거나 유실되지 않도록 선택 셋(`Set<string>`) 상태를 완벽히 격리해야 한다.

---

## 4. 디자인 시스템 토큰 명세 (CSS Tokens)

### 4.1 명도대비 5:4:1 기반 컬러 시스템
`designs.md`는 WCAG AAA 텍스트 대비(12.6:1)를 만족하는 아래 전용 팔레트를 동결하여 사용한다.

| 토큰명 | 색상 코드 (HEX) | 역할 및 설명 |
| --- | --- | --- |
| `--bg-base` | `#1e1e1e` | 애플리케이션 최하단 기본 배경색 (명도 5) |
| `--bg-surface` | `#252526` | 패널, 사이드바, 카드 컴포넌트의 기본 배경색 |
| `--bg-elevated` | `#2d2d2d` | 호버 텍스트 배경 및 기본 버튼 컬러 |
| `--border-subtle`| `#3c3c3c` | 테이블 행 구분선 및 기본 격자 보더 (명도 4) |
| `--border-strong`| `#505050` | 활성 패널, 모달 창의 강조 아웃라인 보더 |
| `--bg-selected` | `#264f78` | 리스트에서 선택된 항목의 활성 파란색 배경 |
| `--text-primary` | `#e0e0e0` | 주 텍스트 색상 (명도 1) |
| `--text-secondary`| `#a0a0a0` | 날짜, 파일 크기 등 보조 텍스트 색상 |
| `--text-muted` | `#707070` | 경로 주소 및 단축키 안내 텍스트 색상 |
| `--accent` | `#4a9eff` | 포인트 컬러 - 차갑고 기능적인 블루 |

---

## 5. 화면 흐름 및 레이어 구조
- **기본 상태**: 듀얼 패널이 `FilePane` 모드로 작동하여 파일 관리자 역할 수행.
- **스캔 시**: `startScan(tabId, side, path)` 호출 -> 해당 `TabState.{side}Scan.active = true` -> 패널 내부 스캔 오버레이 표시 -> 완료 시 해당 탭의 해당 패널만 `ScanView` 결과 모드로 유지. 다른 탭의 동일 side 패널은 영향을 받지 않는다.
- **충돌 상태**: 파일 복사/이동 시 이름 중복 발견 시 `ConflictDialog` 모달 레이어가 활성화되어 사용자 피드백(자동 이름변경, 덮어쓰기, 건너뛰기, 모두 적용 등)을 대기함.

---

## 6. 동결된 디자인 결정
- **Phase 3A 화면 전환 정책**: 스캔 뷰 전환은 듀얼 패널 중 스캔을 시도한 **특정 탭의 특정 한쪽 패널**에서만 일어난다. 반대쪽 패널과 다른 탭의 동일 side 패널은 그대로 원본 상태를 유지하여 스캔 결과 정리의 대상지로 활용된다.
- **오버레이 경계 정책**: `.scan-progress-overlay`는 패널 내부만 덮어야 하므로 부모 패널 컨테이너에 `position: relative`를 부여하고, 탭 바는 항상 클릭 가능한 레이어로 남긴다.
- **다이얼로그 노출 방식**: 모든 중요 의사결정(삭제 확인, 덮어쓰기 충돌 등)은 화면 중앙에 배치되는 `modal-overlay` 내부의 카드 컴포넌트로 한정하며, 팝업 윈도우 생성 대신 인-앱 레이어로 강제한다.
---

## Phase 4 — Windows Explorer UX 선별 이식 UI/UX 설계

Phase 4 UI 설계는 `FilePane.svelte`의 이중 패널 구조와 `TabGroup.svelte`의 MDI 탭 구조를 유지하면서, Windows 11 파일 탐색기에서 사용자가 기대하는 보기 전환, Breadcrumb 탐색, Quick access, Details/Preview pane, Gallery 흐름을 `MDI_Cleaner`의 파일 정리 맥락에 맞게 재구성한다. Explorer의 Home, Gallery, Details pane, 탭 복원, 검색과 같은 흐름은 참고하되, 클라우드·계정·Shell 통합은 UI에 암묵적으로 노출하지 않는다.

```text
┌──────────────────────────────────────────────────────────────────────────────┐
│ Ribbon / Command Bar                                                         │
│ [Details] [List] [Tiles] [Large Icons] [Hidden] [Ext] [Checkboxes] [Search]  │
├──────────────────────────────────────────────────────────────────────────────┤
│ Tab Strip: [Tab A] [Tab B] [+]          Session Restore Boundary             │
├───────────────────────────────┬──────────────────────────────────────────────┤
│ Quick access / Folder Tree    │ Active Tab Dual Pane                         │
│ ┌ Favorites                 ┐ │ ┌──────────── Left Pane ────────────┐       │
│ │ Downloads                 │ │ │ Breadcrumb: C: > Users > ...      │       │
│ │ Pictures                  │ │ │ ViewMode: Details/List/Tiles/Icon │       │
│ │ Project Work              │ │ │ File Grid / Virtual List          │       │
│ └───────────────────────────┘ │ └───────────────────────────────────┘       │
│ ┌ Drives                    ┐ │ ┌──────────── Right Pane ───────────┐       │
│ │ C:\                       │ │ │ Breadcrumb: D: > Backup > ...     │       │
│ │ D:\                       │ │ │ File Grid / Gallery / Search Tab  │       │
│ └───────────────────────────┘ │ └───────────────────────────────────┘       │
├───────────────────────────────┴──────────────────────────────────────────────┤
│ Optional Details / Preview Pane: metadata, thumbnail, text preview, warnings │
└──────────────────────────────────────────────────────────────────────────────┘
```

| 영역 | Phase 4 UI 책임 | 구현 주의사항 |
|---|---|---|
| Ribbon 보기 옵션 | `ViewMode`, 숨김 항목, 확장자 표시, 체크박스 토글을 명시적으로 제공한다. | 토글 상태는 활성 탭과 패널 기준으로 저장되어야 하며 전역 단일 상태를 금지한다. |
| Breadcrumb 주소바 | 경로를 세그먼트로 분해하고 각 세그먼트를 클릭 가능한 이동 지점으로 제공한다. | 존재하지 않는 경로와 권한 오류는 경고 메시지 후 기존 경로를 유지한다. |
| Quick access | 자주 쓰는 폴더를 좌측 트리 상단에 고정하고 드라이브 트리와 분리한다. | 즐겨찾기 항목은 사용자가 명시적으로 추가·삭제할 수 있어야 한다. |
| 검색 결과 탭 | Phase 4C에서 조건 검색 결과를 일반 폴더와 분리된 결과 탭으로 표시한다. | 결과 항목의 원본 경로를 보존하고 파일 작업 시 실제 경로를 사용한다. |
| Details/Preview pane | 선택 항목의 메타데이터와 미리보기를 오른쪽 또는 하단 보조 영역으로 표시한다. | 대용량 파일은 미리보기 제한 상태를 명확히 표시한다. |
| Gallery 보기 | 이미지 중심 폴더에서 가시 영역 썸네일을 제공한다. | 썸네일 캐시는 원본 수정 시간과 크기를 키에 포함하고 화면 밖 대기 요청을 제거한다. 유사도 그룹 연동은 Phase 4E.2다. |

### Phase 4A 보기 모드 흐름

```text
사용자 보기 버튼 클릭
  ├─ Details: 기존 컬럼 기반 가상 리스트 유지
  ├─ List: 이름 중심 고밀도 목록 표시
  ├─ Tiles: 이름 + 크기 + 수정일 요약 카드 표시
  └─ Large Icons: 썸네일 또는 파일 유형 아이콘 중심 표시
        ↓
PaneViewSettings(tabId, side)에 저장
        ↓
활성 패널만 재렌더링하고 반대 패널과 다른 탭에는 전파하지 않음
```

### Phase 4B 탐색 생산성 흐름

Breadcrumb와 Quick access는 파일 탐색 속도를 높이되, 사용자가 잘못된 경로로 이동하거나 분리된 드라이브를 선택했을 때 현재 패널 상태를 파괴하지 않아야 한다. 탭 세션 복원은 `TabState`의 좌우 경로, 보기 설정, 스캔 화면 활성 여부를 복원하되, Phase 3A의 진행 중 스캔 자체는 재시작하지 않고 안전한 Idle 상태로 복원한다.

### Phase 4D~4E 판단 보조 흐름

Details pane, Preview pane, Gallery 모드는 삭제·이동 판단을 돕는 보조 화면이다. 현재 Phase 4E Gallery는 파일명, 크기, 버전 썸네일을 가상화해 표시한다. 유사도 점수와 그룹 추천 보존 항목을 함께 비교하는 화면은 Phase 4E.2 후속 계약이다.
### Phase 4A~4F UI 로드맵 순서 고정

| 단계 | UI 범위 | 설계 초점 |
|---|---|---|
| Phase 4A | 보기 모드, 숨김 항목, 확장자 표시, 항목 체크박스 | 탭·패널별 표시 상태 격리 |
| Phase 4B | Breadcrumb, Quick access, 탭 세션 복원 | 탐색 맥락과 즐겨찾기 복원 |
| Phase 4C | 고급 검색, 필터, 결과 탭 | 검색 결과를 일반 폴더와 분리 |
| Phase 4D | Details pane, Preview pane | 선택 항목 판단 정보 제공 |
| Phase 4E | 가상 이미지 갤러리, 파일 버전 썸네일 캐시 | 가시 영역 중심 이미지 정리 화면 |
| Phase 4F | ZIP 압축/해제, 탐색기에서 보기 | 후순위 보관·OS open UI 격리 |


## Phase 4A UI 구현 반영

Phase 4A 리본의 보기 그룹은 현재 활성 패널을 대상으로만 동작한다. 사용자가 `Details`, `List`, `Icons`, `Hidden`, `Ext`, `Checkboxes`를 전환하면 해당 명령은 활성 탭의 활성 패널 `PaneViewSettings`에만 반영되고, 반대 패널과 다른 탭의 표시 상태는 유지된다.

| UI 요소 | 동작 |
|---|---|
| `Details` | 헤더와 이름·크기·수정일·유형 컬럼을 표시하는 상세 목록 |
| `List` | 이름 중심의 간결 목록 |
| `Icons` | 큰 아이콘 중심의 행 표시 |
| `Hidden` | 숨김 항목 포함 여부를 바꾸고 현재 경로를 재조회 |
| `Ext` | 파일명 표시에서 확장자를 보존하거나 숨김 |
| `Checkboxes` | 선택 상태와 연결된 체크박스 컬럼을 노출 |

<!-- PHASE4B_IMPLEMENTATION_START -->

## Phase 4B UI/상태 설계

**버전:** `2.1.0-alpha.5`

```text
App.svelte
 ├─ tabs[]
 │   ├─ leftPath / rightPath
 │   ├─ leftViewSettings / rightViewSettings
 │   └─ leftNavigation / rightNavigation
 │       ├─ back[]
 │       └─ forward[]
 ├─ localStorage: mdi_cleaner_phase4b_session_v1
 └─ TabGroup
     ├─ FilePane(left): Breadcrumb + history
     └─ FilePane(right): Breadcrumb + history

FolderTree
 └─ Quick access(localStorage: mdi_cleaner_phase4b_quick_access_v1)
     └─ validate_path → active pane navigation
```

| UI 영역 | 동작 |
|---|---|
| FilePane 상단 | 뒤로, 앞으로, 상위 이동, Breadcrumb 조각 이동, 주소 직접 입력을 제공한다. |
| FolderTree 상단 | 빠른 실행 목록을 표시하고 우클릭으로 제거 또는 속성 확인을 제공한다. |
| 세션 복원 | 마지막 탭, 활성 패널, 경로, 보기 설정, 히스토리, 트리 폭을 복원한다. |

<!-- PHASE4B_IMPLEMENTATION_END -->


<!-- PHASE4C_IMPLEMENTED_V2_1_0_ALPHA_6 -->

## Phase 4C UI/상태 설계 — 고급 검색 및 결과 탭 (2.1.0-alpha.6)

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

## 2차 감사 보정 UI 구조 (2026-08-17)

```text
FilePane(tabId + side)
 ├─ SearchSessionStore
 │   └─ searchId / running / cancelled / progress / results
 ├─ VirtualGallery
 │   ├─ visible rows + overscan
 │   └─ ThumbnailQueue(max concurrency: 4)
 ├─ PreviewPane
 │   └─ previewGeneration → 최신 선택 응답만 반영
 └─ ArchiveOperation
     └─ jobId → archive-progress → cancel_archive_job(jobId)
```

Phase 4E의 갤러리 내부 유사도 그룹 비교와 독립 썸네일 작업 취소는 Phase 4E.2 후속 범위다. 현재 UI는 가시 행만 렌더링하고 화면 밖 대기 요청을 제거하며, 늦은 응답은 현재 파일 버전 키와 일치할 때만 반영한다.

- 아이콘 보기는 스크롤 높이를 유지하되 가시 행과 위아래 2행만 DOM에 렌더링한다.
- 썸네일 대기열은 파일의 `path + size + modified` 버전 키를 사용하며 목록 변경 시 오래된 응답을 폐기한다.
- 검색과 압축 상태는 탭·패널 또는 작업 ID 경계를 넘어 섞이지 않는다.
- 진행 상태와 동적 결과에는 접근 가능한 이름과 `aria-live` 상태 영역을 제공한다.
- 빈 상태, 자원 한도 초과, 취소, 파일 변경, IPC 실패를 각각 구분해 사용자 언어로 표시한다.

## 4차 감사 동시 작업·접근성 보정 (2026-08-18)

```text
Dual Pane
 ├─ Left FilePane  ─ jobId A ─ local progress/cancel overlay
 └─ Right FilePane ─ jobId B ─ local progress/cancel overlay

Keyboard semantics
 ├─ File/Gallery/Scan: listbox → option → Arrow/Space/Enter
 ├─ FolderTree: tree → treeitem → Arrow/Space/Enter
 └─ ContextMenu: menu → menuitem → Arrow/Enter/Escape
```

- 진행 overlay는 현재 패널의 `position: relative` 경계 안에서만 표시해 반대 패널 조작을 허용한다.
- 반대 패널 복사·이동 메뉴는 선택 원본 패널에서 독립 job을 시작하며 대상 경로는 `oppositePath`로 전달한다.
- 선택은 `aria-selected`, 트리 펼침은 `aria-expanded`, 동적 상태는 `aria-live`로 보조 기술에 전달한다.
- 이 4차 Home 범위 문장은 5·6차 OS picker session grant 결정으로 대체됐다.

## 5·6차 감사 folder grant UI 보정 (2026-08-18)

```text
FolderTree
 ├─ Standard roots: Desktop / Documents / Downloads
 ├─ [폴더 접근 추가…] → Rust command → OS folder picker
 └─ Session roots
     ├─ external drive / mounted NAS / selected Home subtree
     └─ app exit → grants cleared
```

- FolderTree 상단의 native button으로 OS picker를 연다.
- picker 취소는 오류 토스트 없이 기존 트리를 유지한다.
- 선택 결과는 `source: session` root로 표시하고 현재 활성 패널에서 즉시 연다.
- session root 컨텍스트 메뉴는 접근 제거를 제공하며 standard/debug root에는 제거 메뉴를 제공하지 않는다.
- 현재 grant 밖 Quick access 항목은 자동 권한 상승 없이 재선택 안내를 표시한다.
- 4차 문서의 “release Home 아래” 규칙은 폐기되고, 선택된 root 아래 규칙으로 대체된다.

## 3차 감사 다국어·성능 보정 (2026-08-18)

```text
MenuBar
 └─ Language selector (한/영/일/중번/중간)
     └─ 전체 리본·트리·파일 패널·다이얼로그·상태바 즉시 갱신

Dual Gallery Harness
 ├─ Left Gallery: 100,000 items → visible rows + overscan
 └─ Right Gallery: 100,000 items → visible rows + overscan
```

- 언어 선택기는 키보드 접근 가능한 native `select`를 사용하고 접근성 이름도 현재 로케일의 `language` 키를 사용한다.
- 사용자 UI 소스에는 번역 사전 밖의 한국어 문자열을 두지 않는다. 한국어 주석은 사용자 노출 문자열 검사에서 제외한다.
- Phase 4E는 가상 갤러리와 버전 썸네일 캐시까지를 완료 범위로 하며 유사도 갤러리 연동은 Phase 4E.2로 이관한다.

---

## Phase 4D~4F UI/UX 디자인 규격 및 레이아웃 동결 (2.1.0-alpha.7)

본 장은 `AI_IMPLEMENTATION_DOC_STANDARD.md` 규격에 따라 Phase 4D, 4E, 4F의 상세 레이아웃 구조, 스타일 속성 및 상호작용 규칙을 동결 명세화한다.

### 1. 미리보기 및 상세 요약 패널 레이아웃 (`PreviewPane.svelte`)

미리보기 패널은 `FilePane.svelte` 내부에 `flex-direction: row` 구조로 정렬되며, 전체 패널 가로 폭의 일정 비율을 점유한다.

```
┌───────────────────────────────── FilePane.svelte ─────────────────────────────────┐
│ ┌──────────────────────────────────────────────┐ ┌─── PreviewPane (width: 280px) ┐ │
│ │                                              │ │ [ 단일 파일 미리보기 모드 ]    │ │
│ │                                              │ │ 📄 test_image.png             │ │
│ │                                              │ │ ┌───────────────────────────┐ │ │
│ │                                              │ │ │   [썸네일 Base64 렌더러]  │ │ │
│ │              파일 그리드 영역                 │ │ │   (width/height: 120px)   │ │ │
│ │          (details / list / icons)            │ │ └───────────────────────────┘ │ │
│ │                                              │ │ 크기: 1.2 MB  날짜: 2026-06-07│ │
│ │                                              │ ├───────────────────────────────┤ │
│ │                                              │ │ [ 다중 파일 상세 요약 모드 ]    │ │
│ │                                              │ │ ┌───────────────────────────┐ │ │
│ │                                              │ │ │ 선택 수량  │ 합산 용량     │ │ │
│ │                                              │ │ ├───────────┼───────────────┤ │ │
│ │                                              │ │ │ 15개 파일 │ 42.8 MB       │ │ │
│ │                                              │ │ └───────────┴───────────────┘ │ │
│ └──────────────────────────────────────────────┘ └───────────────────────────────┘ │
└───────────────────────────────────────────────────────────────────────────────────┘
```

#### 1.1 UI 스타일링 가이드라인 및 CSS 토큰 적용
- **레이아웃 컨테이너**: `display: flex; flex-direction: column; width: 280px; min-width: 280px; border-left: 1px solid var(--border-subtle); background: var(--bg-surface); padding: 12px; gap: 16px; overflow-y: auto;`
- **이미지 미리보기 래퍼**: `display: flex; justify-content: center; align-items: center; border: 1px dashed var(--border-strong); border-radius: 4px; padding: 8px; background: var(--bg-base); max-height: 200px;`
- **텍스트 미리보기 영역**: `<pre>` 태그 기반의 코드 박스. `font-family: 'Consolas', 'Courier New', monospace; font-size: 11px; color: var(--text-primary); background: var(--bg-base); padding: 8px; border-radius: 4px; overflow: auto; max-height: 300px; border: 1px solid var(--border-subtle);`
- **상세 표 디자인**: `width: 100%; border-collapse: collapse; margin-top: 8px;`
  - `th, td`: `padding: 6px 8px; border: 1px solid var(--border-subtle); text-align: left; font-size: 12px;`
  - `th`: `background: var(--bg-elevated); color: var(--text-secondary); font-weight: 600;`

### 2. 큰 아이콘 이미지 갤러리 뷰 규격 (`GalleryView.svelte`)

갤러리는 격자형 반응형 그리드 뷰를 취하여 대규모 파일 정리 시 시각적 비교 판단을 보조한다.

```
┌───────────────────────────────── GalleryView.svelte ──────────────────────────────┐
│  ┌──────────────┐ ┌──────────────┐ ┌──────────────┐ ┌──────────────┐ ┌──────────────┐  │
│  │ ┌──────────┐ │ │ ┌──────────┐ │ │ ┌──────────┐ │ │ ┌──────────┐ │ │ ┌──────────┐ │  │
│  │ │ 썸네일   │ │ │ │ 고유 아이 │ │ │ │ 썸네일   │ │ │ │ 썸네일   │ │ │ │ 고유 아이 │ │  │
│  │ │ Base64   │ │ │ │ 콘 렌더러 │ │ │ │ Base64   │ │ │ │ Base64   │ │ │ │ 콘 렌더러 │ │  │
│  │ └──────────┘ │ │ └──────────┘ │ │ └──────────┘ │ │ └──────────┘ │ │ └──────────┘ │  │
│  │  img_01.jpg  │ │  doc_02.docx │ │  img_03.webp │ │  img_04.png  │ │  src_05.rs   │  │
│  │  (1.4 MB)    │ │  (45 KB)     │ │  (950 KB)    │ │  (2.1 MB)    │ │  (12 KB)     │  │
│  └──────────────┘ └──────────────┘ └──────────────┘ └──────────────┘ └──────────────┘  │
└───────────────────────────────────────────────────────────────────────────────────┘
```

#### 2.1 CSS 스타일링 명세
- **그리드 컨테이너**: `display: grid; grid-template-columns: repeat(auto-fill, minmax(130px, 1fr)); gap: 12px; padding: 12px; overflow-y: auto; height: 100%; align-content: start;`
- **갤러리 아이템 카드**: `display: flex; flex-direction: column; align-items: center; justify-content: space-between; padding: 10px; border: 1px solid var(--border-subtle); border-radius: 4px; background: var(--bg-surface); cursor: pointer; text-align: center; height: 160px; transition: background 0.15s ease, border-color 0.15s ease;`
  - **호버링 상태 (`:hover`)**: `background: var(--bg-elevated); border-color: var(--border-strong);`
  - **선택 상태 (`.selected`)**: `background: var(--bg-selected); border-color: var(--accent);`
- **카드 썸네일 이미지**: `width: 120px; height: 90px; object-fit: contain; border-radius: 2px; margin-bottom: 6px;`

### 3. 우클릭 컨텍스트 메뉴 확장 및 버튼 활성화 정책 (CTA Policies)

| 컨텍스트 메뉴 항목 | 표시 조건 | 클릭 시 연동 액션 (Bridge API 호출) | UI 갱신 정책 |
| --- | --- | --- | --- |
| **ZIP 파일로 압축** | 복수 또는 단일 파일 선택 상태 | `compress_files(selectedPaths, targetPath)` | 압축 성공 시 해당 패널 파일 리스트 새로고침 |
| **여기에 압축 풀기** | 선택된 단일 파일의 확장자가 `.zip` | `extract_zip(selectedPath, currentDirPath)` | 해제 성공 시 해당 패널 새로고침 및 토스트 알림 |
| **탐색기에서 보기** | 선택 항목 수가 1개인 경우 | 검증된 Shell 어댑터로 파일의 포함 폴더 또는 선택 폴더를 연다. | OS 탐색기가 실행되며 파일 선택 강조·실제 Share UI는 계약하지 않음 |

## 1차 멀티 감사 UI·접근성 보정 설계 (2026-08-31)

```text
App command router {tabId, side, view, generation}
 ├─ TabGroup [tablist → tab → tabpanel]
 │   ├─ Left pane  [focusin → active owner]
 │   │   ├─ FilePane [virtual listbox / Gallery]
 │   │   └─ ScanView [bounded virtual listbox]
 │   └─ Right pane [동일 구조, 독립 job]
 ├─ FolderTree [lazy flat tree, arbitrary depth]
 └─ Modal layer [focus trap → Escape close → invoker focus restore]

장기 copy/move/archive job은 FilePane 컴포넌트보다 오래 사는 lifecycle store가 owner/type/latest progress/cancelling/terminal/error를 소유한다. 탭·view 재마운트는 snapshot을 즉시 replay하며 UI가 이를 기본값으로 덮어쓰지 않는다. mouse ×, Ctrl+W, tab Delete, programmatic close는 App-level FIFO close coordinator 하나로 통합된다. coordinator는 요청 시 tab ID를 예약하고 `tabs.length - reservations.size >= 1`을 강제하며, transaction 완료 뒤에도 최소 한 탭과 유효한 activeTabId를 재검증한다. terminal은 64개/10분 상한으로 정리된다. Icons와 Details/List는 동일한 `list-section` drop surface를 사용한다.
```

- pane wrapper의 click뿐 아니라 `focusin`, checkbox, context menu, keyboard 이동도 active owner를 갱신한다.
- 파일 목록·Gallery·ScanView의 논리 focus index는 전체 데이터 기준이며 `Arrow/Home/End`가 화면 밖 항목을 scroll한 뒤 focus한다. 가상 렌더 항목은 `aria-posinset`과 `aria-setsize`를 가진다.
- `Shift+Arrow`는 공통 anchor~focus 범위를 선택하고 plain click은 단일 선택, `Ctrl+Click`은 토글한다.
- FolderTree는 고정 depth markup을 사용하지 않고 expanded path를 평탄화해 임의 깊이를 lazy 렌더한다. `Right`는 펼치기/첫 자식, `Left`는 접기/부모, `Home/End`는 첫/마지막 visible node로 이동한다.
- dialog는 열릴 때 내부의 안전한 기본 버튼에 focus하고 `Tab/Shift+Tab`을 내부에 가두며 `Escape`로 닫은 뒤 호출자 focus를 복원한다. 삭제 확인은 Cancel을 기본 focus로 사용하고 Enter를 overlay 전역 confirm으로 해석하지 않는다.
- tab, pane/tree resizer, sort header, view toggle, progress/live message는 각 역할과 keyboard 조작을 제공한다.
- close 예약 중인 탭의 mouse ×와 tab Delete는 비활성화한다. 남은 close 가능 수가 0이면 다른 탭의 close UI도 비활성화하고, queue가 해제되면 다시 계산한다. delayed cancel 중 서로 다른 입력 경로가 동시에 close를 요청해도 같은 coordinator를 통과한다.
- lifecycle 진단 surface는 reservation 개수뿐 아니라 정렬된 tab ID를 제공한다. E2E는 mouse ×, Delete, programmatic Invoke 각각의 request/focus/accept/reserve/commit을 독립적으로 기록하고 고정 sleep 대신 lifecycle state의 bounded condition을 기다린다.
- 반복 안정성 gate는 full lifecycle과 concurrent-only profile을 구분한다. concurrent-only는 같은 binary에서 3 session×3 pass를 실행하고 각 run의 입력별 artifact와 duration을 보존한다.
- close commit은 source와 무관하게 결과 active tab 버튼을 focus하되 generation으로 늦은 중간 restore를 폐기한다. mouse ×, Delete, Ctrl+W, UIA Invoke별 독립 E2E는 App tab IDs, DOM automation IDs/selected, UIA TabItem IDs/SelectionItem/focus가 10초 안에 수렴하는지 검사한다.
- concurrent E2E의 tab-add setup도 같은 projection 경계를 사용한다. 각 add commit 뒤 App lifecycle count·ID 집합과 UIA TabItem count·ID 집합·selected active가 10초 안에 일치해야 다음 add 또는 close 입력으로 진행하며, timeout은 transient 성공으로 간주하지 않고 source snapshot과 함께 실패 artifact로 남긴다.
- machine lifecycle ledger는 `aria-live=off`인 non-live automation group으로 실제 tablist와 분리한다. 내부 tab ID·reservation·commit 문자열은 screen-reader status로 발표하지 않는다.
- 파일 staging의 최종 확정은 Windows no-replace move를 사용한다. 두 job이 같은 physical target에 동시에 도달해도 단일 winner만 commit하고 다른 staging은 제거하며 기존 target overwrite를 허용하지 않는다.
- Gallery는 FilePane의 checkbox·selection·DnD controller를 그대로 전달받아 목록 보기와 의미가 달라지지 않는다. `Ctrl=copy`, `Shift=move`, 같은 volume 기본 move, 다른 volume 기본 copy이며 `Alt=link`는 지원하지 않는다고 표시하고 실행하지 않는다.
- 파괴적 자동 선택은 `exactVerified`와 동일 exact key가 있는 행에만 제공한다. heuristic group은 비교·수동 판단 UI로만 남는다.

- **토글 버튼 활성화 상태**: Ribbon의 🔍 버튼은 현재 포커싱된 활성 패널 `PaneViewSettings.showPreview`를 토गल하며, 버튼 온 상태일 경우 `--accent` 컬러의 글로우 테두리를 적용하여 식별성을 극대화한다.
