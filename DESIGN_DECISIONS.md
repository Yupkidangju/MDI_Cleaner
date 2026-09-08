# MDI Cleaner 시스템 의사결정 이력서 (DESIGN_DECISIONS.md)

## 2026-09-08 2차 감사 데이터 보존 결정

존재 확인과 rename 사이 target 생성 경합을 막기 위해 모든 payload 확정을 기존 Windows no-replace helper로 통합했다. 캐시 replacement는 의도된 동작으로 별도 유지한다. rollback은 대상 객체의 소유권을 증명하지 못하면 양쪽 파일을 보존한다. 완전한 parent/child object pinning과 recycle 경계는 별도 미해결이며 이번 변경만으로 안전 PASS를 선언하지 않는다.

close는 신규 admission 차단과 ACK+terminal 공통 deadline을 갖는다. 요청 실패 시 기존 job 추적을 남기고 admission을 다시 연다. package payload hash 불일치를 임의 metadata 변환으로 정당화하지 않고 증명 전 실패로 취급한다.

이 문서는 **MDI Cleaner**의 설계 및 개발 과정에서 발생한 핵심 아키텍처적 의사결정(Design Decisions)과 대안 분석, 그리고 기각 사유를 상세히 기록한 문서(Source of Truth)다.

---

## 1. 프론트엔드 프레임워크 및 CSS 테마 결정

### 1.1 배경
대용량 파일 리스트(100,000개 이상)를 끊김 없이 화면에 그리면서, Windows OS 탐색기 스타일의 마우스/키보드 선택 조작과 반응형 다국어 번역을 실시간 처리해야 했다. 번들 사이즈가 거대하거나 UI 렌더링 성능에 오버헤드가 있는 프레임워크는 배제 대상이었다.

### 1.2 기각된 대안과 기각 사유
- **React.js + TailwindCSS**:
  - React는 상태 변화 시 가상 DOM 재조정(Reconciliation) 과정으로 인해 대용량 리스트 가상 스크롤러 조작 시 프레임 드랍(60fps 미만)이 빈번하게 발생했다.
  - TailwindCSS는 빌드 타임에 스타일이 동결되어 런타임 다크 테마/명도 대비 동적 변경 시 제어가 직관적이지 않고, 불필요하게 클래스명이 장황해져 런타임 디버깅 가독성을 저해했다.

### 1.3 최종 결정
- **Svelte 5 (Vanilla JS) + Vanilla CSS**:
  - Svelte 5의 Runes 시스템(`$state`, `$derived`)은 가상 DOM 없이 컴파일 타임에 정확한 타겟 DOM 세분화 업데이트를 유발하므로 대규모 가상 스크롤링에서 60fps를 상시 보장한다.
  - 빌드 복잡성과 번들 크기를 극한으로 제어하기 위해 Svelte 파일에 직접 바인딩되는 Vanilla CSS 스타일링을 도입했으며, CSS 변수(Custom Properties)를 이용해 AAA 등급 명도대비(12.6:1) 레이아웃 테마를 구현했다.

---

## 2. 폴더 재스캔 최적화를 위한 캐시 구조 결정

### 2.1 배경
한 번 스캔한 10만 개 단위 폴더를 다시 스캔할 때 파일 메타데이터(크기, 날짜)가 동일하다면 I/O가 많이 발생하는 파일 해싱(xxh3_128)을 통째로 건너뛰어야 스캔 레이턴시를 1초 이내로 단축할 수 있다. 이에 따라 고성능 캐시 저장 포맷이 필요했다.

### 2.2 기각된 대안과 기각 사유
- **SQLite 로컬 데이터베이스**:
  - 파일 메타데이터 저장을 위해 SQLite를 구동하는 것은 속도는 수용 가능하나 Rust 컴파일 시 C-의존성 도구 링크가 추가되어 빌드 파이프라인이 무거워지고, 데스크톱 앱 배포 바이너리 용량이 15MB 이상 증가하는 문제가 있었다.
- **단순 JSON 캐시 파일**:
  - JSON은 인간이 읽을 수 있는 장점이 있으나, 10만 개 이상의 파일 메타데이터 목록을 직렬화 및 파싱할 때 1~2초가 넘는 파싱 병목 레이턴시가 발생하여 캐시 도입의 의미가 훼손되었다.

### 2.3 최종 결정
- **크기 제한 JSON + zstd 압축**:
  - unmaintained `bincode`를 제거하고 schema v2 JSON을 decoded 64MiB 이하로 제한한 뒤 `zstd (압축 레벨 3)`로 원자 저장한다.
  - 이를 통해 10만 개 파일 정보 기준 약 8MB 크기의 캐시 데이터를 50ms 미만의 레이턴시로 불러오고 쓸 수 있게 되어 성능 극대화에 성공했다.

---

## 3. 파일 내용 고속 검증 방식 결정

> **상태: 2026-08-31 폐기됨.** 아래의 부분 해시 결정은 역사 기록이며 exact 판정이나 삭제에 사용할 수 없다. 현재 결정은 이 문서의 “1차 멀티 감사 보정 결정”을 따른다.

### 3.1 배경
유사 중복 파일 판정 시 파일명이 비슷하더라도 내용이 완전히 다른 파일들이 존재한다. 이를 필터링하기 위해서는 실제 파일 내용을 읽어야 하지만, 수십 GB 분량의 대용량 동영상이나 아카이브 파일 전체의 MD5/SHA256 해시를 연산하는 것은 심각한 디스크 I/O 부하와 시간 지연을 야기한다.

### 3.2 기각된 대안과 기각 사유
- **전체 파일 바이트 해싱**:
  - 파일 전체의 내용을 디스크에서 로드하여 해싱할 경우, NVMe SSD 환경에서도 기가바이트 단위 파일 여러 개를 만날 시 스캔 속도가 기하급수적으로 느려져 벤치마크 시간 목표(10만 개당 25초 이내) 달성이 불가능했다.

### 3.3 당시 결정(폐기)
- **Head/Tail 4KB 부분 해싱 (Double-Hash)**:
  - 파일의 앞부분 4KB와 뒷부분 4KB만을 Seek 연산으로 선택 조작하여 총 8KB 분량의 데이터만 파일별로 읽어 들인다.
  - 앞 4KB의 `head_hash`, 뒤 4KB의 `tail_hash`를 각각 생성한 뒤 이를 합쳐 `hash`를 결정한다. 8KB 읽기 연산만으로 두 대용량 파일의 실제 내용 일치 여부를 O(1) 수준의 확실성으로 감지할 수 있어 병목을 완전히 제거했다.

---

## 4. Windows 260자 경로 제한 극복 방안 결정

### 4.1 배경
Windows OS의 전통적인 API 환경에서는 파일 전체 경로의 길이가 260자를 초과할 경우 파일 열기 및 메타데이터 읽기 시 `NotFound` 또는 `AccessDenied` 입출력 에러를 무조건적으로 유발하여 스캔 및 파일 복사/이동 프로세스가 도중에 중단되었다.

### 4.2 기각된 대안과 기각 사유
- **기본 std::fs API 유지 및 생략**:
  - 260자가 넘는 파일을 스캔 대상에서 예외(Skip) 처리하고 진행하는 방식은 사용자 드라이브 안의 파일들을 유실 없이 완벽히 정리한다는 정체성에 어긋나며 신뢰도를 떨어뜨렸다.

### 4.3 최종 결정
- **Windows Long Path 프리픽스 `\\?\` 강제 변환 연동**:
  - 백엔드 Rust의 파일 시스템 함수가 구동되기 직전 모든 파일 경로 문자열을 검사하여 `\\?\` 접두사가 없는 경우 이를 자동 삽입하는 `to_long_path` 함수를 설계했다.
  - 이 조치를 통해 OS 기본 커널 수준에서 260자 제한을 우회하여 최대 32,767자 크기의 대규모 깊은 디렉토리 스캔 및 복사/이동 시에도 오류 없이 안전하게 구동되도록 정립했다.

---

## 5. Phase 3A 탭별 유사도 분석 세션 격리 결정

### 5.1 배경
MDI 탭 시스템은 각 탭의 좌우 파일 패널이 독립 경로와 화면 상태를 가져야 한다. 그러나 유사도 분석 기능이 후발로 추가되면서 `scanSide`, `scanPath`가 루트 전역 상태로 배치되면, 한 탭의 왼쪽 스캔 결과가 다른 탭의 왼쪽 패널 렌더링까지 가로채는 구조적 결함이 발생한다. 이 문제는 단순 클릭 이벤트 실패가 아니라 MDI 상태 스코프와 스캔 뷰 상태 스코프가 맞지 않는 설계 불일치다.

### 5.2 기각된 대안과 기각 사유
- **전역 `scanSide/scanPath` 유지 + 탭 클릭 시 임시 숨김 처리**: 화면 증상은 줄일 수 있지만, 진행률 이벤트와 선택 상태가 여전히 전역으로 남아 탭 전환·취소·재스캔 시 상태 오염이 재발한다.
- **ScanView를 앱 루트 싱글턴으로 유지하고 내부에서 activeTab만 분기**: `ScanView` 내부 복잡도가 증가하고, 자동 스캔 `$effect`와 이벤트 리스너 생명주기가 탭 수에 따라 불명확해진다.
- **백엔드 이벤트는 전역으로 두고 프론트엔드만 탭별 상태화**: 늦게 도착한 `scan-progress` 또는 `scan-grouping` 이벤트가 현재 활성 탭의 진행률로 오인될 수 있으므로 완전한 격리가 아니다.

### 5.3 최종 결정
- **Phase 3A 탭별 `ScanSessionState` + `scanId` 기반 이벤트 필터링**을 채택한다. 각 `TabState`는 `leftScan`, `rightScan`을 소유하며, `TabGroup`은 해당 세션의 `active` 값만 보고 `FilePane`과 `ScanView`를 전환한다. 백엔드는 모든 스캔 진행률과 결과 payload에 `scanId`, `tabId`, `side`를 포함한다.

### 5.4 결과
이 결정으로 탭 전환, 새 탭 생성, 스캔 취소와 exact 자동 선택이 탭별·패널별 경계 안에서 동작한다. 앱 내 삭제 Undo는 제공하지 않는다.
---

## Phase 4 설계 결정 — Windows Explorer 기능 선별 이식 기준

Windows 11 파일 탐색기는 범용 OS 파일 관리자이며, `MDI_Cleaner`는 대량 파일 정리와 유사도 분석을 중심으로 한 목적형 도구이다. 따라서 Phase 4에서는 Explorer 기능을 기능 목록 그대로 복제하지 않고, **효용**, **구현 난이도**, **상태 격리 리스크**, **OS 의존성**, **MDI_Cleaner 고유 워크플로와의 결합성**을 기준으로 선별한다.

| 결정 ID | 결정 | 근거 | 결과 |
|---|---|---|---|
| DDR-P4-001 | Phase 4A에서 보기 모드와 표시 옵션을 먼저 구현한다. | 사용자가 즉시 체감하고 현재 `FilePane.svelte` 구조와 충돌이 작다. | `ViewMode`, 숨김 항목, 확장자 표시, 체크박스를 최우선으로 둔다. |
| DDR-P4-002 | Breadcrumb와 Quick access는 Phase 4B로 분리한다. | 탐색 생산성을 높이지만 경로 유효성, 저장소, 세션 복원 정책이 필요하다. | 표시 옵션이 안정화된 뒤 탐색 상태 영속화를 구현한다. |
| DDR-P4-003 | 고급 검색은 결과 탭으로 격리한다. | 검색 결과는 실제 폴더 목록과 의미가 다르며 원본 경로 보존이 중요하다. | 검색 결과 전용 `TabState` 또는 `SearchResultView`를 둔다. |
| DDR-P4-004 | Details/Preview/Gallery는 정리 판단 보조 기능으로 설계한다. | Explorer 복제가 아니라 삭제·이동·보존 판단 속도를 높이는 것이 목적이다. | Phase 4E는 파일명·크기·버전 썸네일을 표시하고 유사도 그룹 연동은 Phase 4E.2로 이관한다. |
| DDR-P4-005 | OneDrive, M365, Entra ID, Android 공유, 실제 Share, Shell 완전 호환은 제외한다. | 계정·권한·OS Shell 확장 의존성이 크고 제품 목표와 직접성이 낮다. | 로컬 경로와 검증된 OS open/show 명령만 유지한다. |

### 기각된 대안

| 대안 | 기각 이유 | 대체 결정 |
|---|---|---|
| Explorer Shell 확장을 앱 내부에 그대로 노출 | 외부 확장 로딩은 충돌, 보안, UI 일관성 문제가 크다. | 앱 내부 컨텍스트 메뉴와 제한된 `open_in_explorer` 유지 |
| 클라우드 계정 통합을 직접 구현 | 인증, 동기화 충돌, 권한, 네트워크 오류 처리가 제품 범위를 크게 초과한다. | 로컬에 동기화된 폴더만 일반 경로로 취급 |
| 보기 설정을 전역 단일 Store로 관리 | Phase 3A에서 확인된 탭 간 상태 오염 문제가 재발한다. | `tabId + side` 기준 `PaneViewSettings` 사용 |
| 미리보기를 모든 파일 형식에 대해 즉시 렌더링 | 대용량 파일, 악성 문서, 렌더러 취약점, 성능 문제가 있다. | 이미지·텍스트 중심으로 시작하고 제한 상태를 명확히 표시 |
| 실제 Windows Share를 포함 | 플랫폼 의존성과 테스트 비용이 크다. | `탐색기에서 보기`와 기본 앱 열기로 범위를 제한 |

> Phase 4의 성공은 Explorer와 동일한 기능 수가 아니라, MDI 탭과 이중 패널에서 상태 오염 없이 파일 정리 판단을 더 빠르게 만드는 기능을 얼마나 안정적으로 제공하는지로 판단한다.
### Phase 4A~4F 결정 순서 고정

| 단계 | 결정 범위 | 결정 이유 |
|---|---|---|
| Phase 4A | 보기 모드, 숨김 항목, 확장자 표시, 항목 체크박스 | 사용자 체감도가 높고 기존 패널 구조와 충돌이 작다. |
| Phase 4B | Breadcrumb, Quick access, 탭 세션 복원 | 보기 설정 안정화 이후 탐색 상태 영속화를 다룬다. |
| Phase 4C | 고급 검색, 필터, 결과 탭 | 대량 파일 정리에 필요하지만 비동기 취소 계약이 선행되어야 한다. |
| Phase 4D | Details pane, Preview pane | 선택 항목 판단을 돕되 미리보기 안전 정책이 필요하다. |
| Phase 4E | 가상 이미지 갤러리, 버전 썸네일 캐시 | 대량 이미지 폴더의 DOM·IPC를 뷰포트에 비례하도록 제한한다. |
| Phase 4F | ZIP 압축/해제, 탐색기에서 보기 | 장기 작업과 Shell open 경계를 제한된 어댑터로 격리한다. |


## Phase 4A 결정: 보기 설정은 전역이 아니라 탭·패널 상태로 소유한다

Phase 4A에서는 Windows 파일 탐색기와 유사한 보기 옵션을 도입하되, MDI Cleaner의 핵심 구조인 다중 탭·듀얼 패널 모델을 훼손하지 않기 위해 보기 설정을 전역 상태로 두지 않기로 결정했다. 따라서 `PaneViewSettings`는 `App.svelte`의 탭 객체 내부에 `leftViewSettings`와 `rightViewSettings`로 저장되며, 리본은 현재 활성 패널에 대한 변경 요청만 전달한다.

| 대안 | 판단 | 이유 |
|---|---|---|
| 전역 보기 설정 1개 | 기각 | 한 패널의 보기 변경이 다른 탭과 반대 패널을 오염시킴 |
| FilePane 내부 독립 상태 | 기각 | 리본 상태 표시와 탭 전환 복원이 어려움 |
| 탭 객체 내부 패널별 상태 | 채택 | 문서 계약의 `tabId + side` 격리 원칙과 일치 |

숨김 항목 필터링은 프런트엔드에서 이름만 보고 처리하지 않고 Rust 목록 조회 명령의 옵션으로 처리한다. 이는 Windows 숨김 속성 판별이 파일 시스템 메타데이터에 가까운 책임이기 때문이다.

<!-- PHASE4B_IMPLEMENTATION_START -->

## Phase 4B 설계 결정 — 선별 이식과 경로 검증 우선

**버전:** `2.1.0-alpha.5`

Phase 4B에서는 Windows 파일 탐색기 기능 중 Breadcrumb, 빠른 실행, 세션 복원만 채택했다. 이 결정은 중복 정리 프로그램의 핵심 흐름이 여러 경로를 반복적으로 비교하고 재방문하는 작업이라는 점에 근거한다. 반면 셸 네임스페이스, OneDrive 통합, 검색 인덱서는 운영체제 결합도가 높고 안정성 위험이 커서 제외했다.

경로 이동은 프런트엔드 문자열 처리만으로 확정하지 않고 Rust `validate_path` 명령을 통해 존재 여부와 디렉터리 여부를 확인한 뒤 수행한다. 이 방식은 빠른 실행에 저장된 오래된 경로나 사용자가 직접 입력한 잘못된 경로가 패널 상태를 오염시키는 문제를 줄인다.

<!-- PHASE4B_IMPLEMENTATION_END -->


<!-- PHASE4C_IMPLEMENTED_V2_1_0_ALPHA_6 -->

## Phase 4C 설계 결정 — 고급 검색 및 결과 탭 (2.1.0-alpha.6)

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

## 2차 감사 보정 결정 — 파일시스템 신뢰 모델과 작업 경계 (2026-08-17)

### 배경

이 절은 2차 감사 당시의 전체 디스크 신뢰 결정을 기록한다. 4차 감사에서 아래 결정은 home scope 축소 결정으로 대체됐다. main WebView 손상 시 광범위한 파일 명령이 악용될 수 있고 전역 취소 상태가 작업 간 간섭을 만들 수 있기 때문이다.

### 결정

- 원격 콘텐츠를 로드하지 않는 패키지된 단일 main WebView를 신뢰한다.
- **대체됨:** 전체 디스크 기능 유지. 최신 결정은 release home scope다.
- capability는 main 창과 실제 호출 command에만 제한한다.
- 장시간 동기 작업은 blocking worker로 격리하고 검색·압축 취소는 작업 ID별로 관리한다.
- 복사·압축·해제는 staging 후 확정하며 실패 시 이번 작업의 산출물을 제거한다.
- 여러 최상위 ZIP 항목의 비원자적 다중 rename을 피하기 위해 해제 결과를 ZIP 파일명 단일 폴더로 묶어 한 번에 확정한다.

### 기각한 대안

- 사용자 선택 루트만 허용: 당시에는 기각했으나 4차 감사에서 보안 우선으로 재평가해 home scope를 채택했다.
- 모든 command를 동기 실행: Tauri main thread와 async worker를 장기 점유하므로 기각한다.
- 기존 대상 선삭제 후 교체: 실패 시 데이터 손실 가능성이 있어 기각한다.

### 결과와 잔여 위험

renderer 손상 시 사용자 계정이 접근 가능한 파일이 노출될 수 있다. CSP, 원격 탐색 금지, main 창 전용 capability, 최소 permission, 경로 경계 테스트를 보상 통제로 사용한다. 별도 비신뢰 WebView를 추가할 경우 파일 명령 capability를 부여하지 않는다.

이 절의 인간 승인 대기 상태는 4차 감사 이전 기록이다. 아래 결정에서 전체 디스크 권한을 제거했으므로 `AR-001`은 위험 수용이 아니라 scope 축소로 닫는다.

## 4차 감사 결정 — AR-001을 home scope로 완화 (2026-08-18)

### 결정

인간 승인 없이 전체 디스크 위험을 수용하지 않는다. main WebView의 파일 IPC를 `%USERPROFILE%` canonical root 아래로 제한하고 드라이브 루트를 UI에서 제거한다. CLI 직접 실행은 별도 신뢰 경계로 유지한다.

### 결과

- AR-001은 `Accepted`가 아니라 `Mitigated by Scope Reduction` 상태로 닫는다.
- 기존 드라이브 간 이중 패널 기능은 축소된다.
- 전체 드라이브 접근 복원은 OS 폴더 선택에서 생성된 비위조 세션 grant가 구현된 뒤에만 허용한다.

## 5·6차 감사 결정 — OS picker session grant 채택 (2026-08-18)

### 상태

Accepted. 4차의 release Home 전체 scope 결정을 대체한다.

### 결정

외장 드라이브·NAS 제품 목표를 유지하되 전체 디스크 또는 Home 전체 권한을 상시 부여하지 않는다. Rust 전용 command가 OS folder picker를 열고, 사용자가 선택한 canonical root만 프로세스 메모리 grant 집합에 등록한다. WebView는 grant 경로를 직접 제출할 수 없다.

### 대안

- Home-only 제품: 구현은 단순하지만 핵심 외장·백업 스토리지 범위를 제거하고 Home 민감 데이터 위험도 남아 기각했다.
- 전체 디스크 permission 복원: 최소 권한 원칙과 renderer compromise 경계를 위반하므로 기각했다.
- 프런트엔드 dialog plugin 결과를 custom command에 전달: 문자열 위조가 가능해 전용 Rust picker command보다 약하므로 기각했다.

### 결과

- 기본 root는 Desktop/Documents/Downloads로 축소된다.
- 외부 루트는 매 실행 시 명시적으로 선택해야 한다.
- grant root 안의 파일은 해당 세션 동안 renderer compromise 영향 범위에 포함된다.
- grant는 저장하지 않으며 앱 재시작 후 자동 복원하지 않는다.

## 1차 멀티 감사 결정 — 검증된 파괴 경계와 선택적 Explorer 기준선 (2026-08-31)

### 배경

`docs/multi_audit/1/final_audit_report_1.md`는 부분 해시가 exact 그룹과 자동 삭제 후보로 이어지고, FolderTree가 보호 루트를 확인 없이 삭제할 수 있으며, 전역 명령·conflict·비동기 결과가 owner identity에 묶이지 않는 문제를 확인했다. 동시에 “Windows 11급” 표현과 실제 ZIP-only·picker-only·경량 preview 구현 사이의 범위도 닫혀 있지 않았다.

### 결정

- edge hash는 후보 축소 전용으로 내리고 exact는 전체 파일 스트리밍 hash와 현재 file identity로만 판정한다.
- 파괴적 작업은 backend protected-root guard와 pre-delete identity 검증을 반드시 거친다.
- 앱 내 복원 token을 만들지 않는 이번 범위에서는 Undo UI를 제거하고 Windows 휴지통 수동 복원만 안내한다.
- 전역 closure 대신 `{tabId, side, view, generation}` owner command router를 사용한다.
- conflict는 `jobId + conflictId` 요청/응답으로 격리하며 안전한 원자 overwrite가 없으므로 overwrite 선택을 제거한다.
- same-pane 동시 작업은 queue가 아니라 두 번째 요청 거부 정책을 사용한다. 사용자가 반대 패널에서는 독립 작업을 계속할 수 있다.
- Explorer 기준선은 Core Required / Product-specific / Explicit Non-goal로 나누고 `spec.md`의 matrix를 단일 권위로 사용한다.
- ZIP·이름 검색·session picker·경량 preview·별도 trusted CLI를 유지한다. RAR/7z/TAR, 실제 Share, 자동 drive 열거, 앱 Undo, 영구 삭제는 비목표다.
- unmaintained bincode cache를 JSON+zstd version 2로 교체하고 cache 크기·개수·원자 쓰기·eviction을 계약으로 둔다.

### 대안과 기각 사유

- **부분 해시 + size만으로 exact 유지**: 같은 edge/size mutation을 구분하지 못해 파괴 경로에 사용할 수 없다.
- **Tree delete를 UI에서만 숨김**: 다른 IPC 호출자가 보호 루트를 삭제할 수 있어 backend 경계를 대신하지 못한다.
- **모든 충돌에 overwrite 구현**: 디렉터리·cross-volume·실패 rollback을 원자적으로 보장할 설계가 없어 기존 대상 손실 위험이 크다.
- **앱 Undo를 문서로만 유지**: 실제 restore API가 없는 안전망을 사용자가 신뢰하게 하므로 허용하지 않는다.
- **Explorer 전체 복제**: Shell·cloud·archive format 범위가 제품의 로컬 정리 목적을 압도하고 검증 가능성을 낮춘다.

### 결과

문서와 UI는 지원 범위를 과대 표현하지 않으며, exact/삭제·작업 owner·path/archive/cache 경계는 실패 모드별 테스트로 추적한다. Windows API 선택은 Rust/Tauri 기억에 의존하지 않고 공식 문서의 `ShellExecuteW`, `GetDiskFreeSpaceExW`, Tauri event listener 수명, WAI-ARIA APG dialog/tree/tabs 지침에 맞춘다.
- Quick access가 현재 grant 밖이면 다시 선택하라는 오류를 표시한다.
