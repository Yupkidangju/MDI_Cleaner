# Sub Audit Report

## 1. Audit Metadata

- Audit Turn: `1`
- Perspective: 대량 파일 성능·동시성·UI 반응성
- User Goal: Windows 11급 기본 파일 관리자 기능, 키보드/선택 단축키, 파일 작업 신뢰성, 마우스·키보드 UX의 대량 데이터 및 동시 작업 대응을 독립적으로 감사
- Audit Basis: Standard-backed / Goal-driven
- Standard Path: `C:\LocalDev\rust\MDI_Cleaner\AI_AUDIT_DOC_STANDARD.md`
- Report Contract: `C:\Users\temp\.codex\skills\multi-audit\references\report-contract.md`
- 판단 원칙: `spec.md`의 100,000개 25초, 55fps, 뷰포트 비례 DOM/IPC, 작업 ID별 취소 요구와 실제 코드·테스트·런타임 증거를 분리했다. 측정되지 않은 수치는 PASS 근거로 사용하지 않았다.

## 2. Assigned Scope

- 프런트엔드: `FilePane.svelte`, `GalleryView.svelte`, `ScanView.svelte`, `PreviewPane.svelte`, `PropertiesDialog.svelte`, `FileOpProgress.svelte`, `TabGroup.svelte`, `App.svelte`, 관련 순수 유틸리티
- 백엔드: `src-tauri/src/main.rs`, `engine/scanner.rs`, `engine/similarity.rs`, `engine/cache.rs`, `engine/model.rs`
- 검증 표면: `tests/project-contracts.test.mjs`, `tests/virtual-keyboard.test.mjs`, `tests/browser/GalleryHarness.svelte` 및 해당 HTML/부트스트랩, package/Cargo 빌드 명령
- 집중 질문: 100k list/gallery virtual scroll, DOM 상한, offscreen keyboard focus, thumbnail queue/cache/cancellation, scan collection/hash/cache/grouping, recursive search/cancel, recursive properties count, archive progress throttle, copy/move job concurrency, event backpressure, memory growth, stale jobs

## 3. Excluded and Uninspected Scope

- 다른 감사 보고서와 실행 로그는 독립성 유지를 위해 읽지 않았다. `docs/audit/**`의 보고서·로그와 `docs/multi_audit/**`의 다른 원본은 조사하지 않았다.
- 사용자가 제외한 `node_modules`, `target`, `dist` 내부는 조사하지 않았다. `npm run build`가 생성한 `dist` 산출물 내부도 열어보지 않았다.
- 대량 실사용 파일·폴더를 만들거나 삭제하는 검사는 수행하지 않았다. 100k 후보 쌍의 수치는 코드 구조에 대한 산술 상한일 뿐 실제 할당/벤치마크가 아니다.
- 프로젝트에 Chrome DevTools MCP 설정이 없고 `chrome`/`msedge` 실행 파일도 PATH에서 확인되지 않아 브라우저 하네스의 실제 DOM, FPS, long task, heap trace를 수집하지 못했다. Vite가 하네스 HTML을 `200`으로 제공하는지만 확인했다.
- 실사용 NAS/OneDrive, 실제 Windows Explorer 비교, NSIS/portable 실행, 실제 100k 파일 스캔·썸네일 생성은 이 관점에서 미검증이다.

## 4. Evidence Examined

### 문서 및 설정

- `spec.md:27-33`: Ryzen 7 5800X/NVMe/Windows 11 기준 1k/10k/100k 스캔·그룹화 목표와 100k 탭 격리 기준
- `spec.md:557-559,649-660,850-864,872-898`: Phase 4 검색·갤러리·작업 취소·DOM/IPC 비례·blocking worker·archive throttle·offscreen focus 계약
- `designs.md:91-93,267-282,329-336`: O(1) 반응성 주장, 가상 목록/썸네일 큐, 양쪽 100k 갤러리 설계
- `audit_roadmap.md:24-30,118-129,200-223`: 25초/55fps 게이트, Phase 4 성능·취소·이벤트 기준
- `README.md:44-48,68-76`: 100k 60fps와 1k/10k/100k 벤치마크 표 주장
- `IMPLEMENTATION_SUMMARY.md:247-260`: 자동 테스트와 하네스 목록, 실제 100k 55fps 및 archive/패키징 검증이 남아 있다는 기록
- `package.json:5-13`, `src-tauri/Cargo.toml`: 브라우저 성능 실행 스크립트·criterion 벤치마크 스크립트가 없고 일반 test/build만 존재

### 핵심 소스

- `src/components/FilePane.svelte:257-373,400-416,509-535,961-1090,1300-1332`: 디렉터리 로드, 전체 배열 정렬/필터/선택, copy/move, 키보드 단축키
- `src/components/GalleryView.svelte:23-115,139-161,167-207`: visible slice, 최대 4개 썸네일 큐, 큐 pruning, logical focus
- `src/components/ScanView.svelte:248-329,373-475,508-519,834-850,1030-1107`: 그룹 결과 생성 및 전체 DOM 렌더, 스캔 취소·재시작·정리, 키보드
- `src/components/PreviewPane.svelte:15-70`: 선택 변경 generation guard는 있으나 underlying request 취소는 없음
- `src/components/PropertiesDialog.svelte:19-59`: 속성 요청 및 비식별 progress listener 수명주기
- `src/components/FileOpProgress.svelte:9-67`: 단일 `fileOpJobId`/`archiveJobId`를 소비하는 진행 UI
- `src-tauri/src/engine/scanner.rs:138-164,191-343`: 전체 경로 수집, Rayon 해싱, 캐시, 그룹핑 호출 및 결과 캐시 저장
- `src-tauri/src/engine/similarity.rs:174-316`: 토큰 인덱스, 후보 쌍 materialization, Rayon 비교, count-based progress emit
- `src-tauri/src/engine/cache.rs:22-135`: 초 단위 cache invalidation, 직접 파일 저장, 무제한 cache load
- `src-tauri/src/main.rs:243-384`: 재귀 검색과 취소/progress
- `src-tauri/src/main.rs:706-723,846-916`: 동기 삭제와 전체 디렉터리 IPC 조회
- `src-tauri/src/main.rs:1181-1523,1599-2117`: 파일 작업 사전 열거, 청크 복사/이동, 작업 상태
- `src-tauri/src/main.rs:2359-2475,2506-2639`: 속성 재귀 집계, 이미지 자원 한도·썸네일 worker
- `src-tauri/src/main.rs:2733-3189`: archive throttle, 사전 열거, 압축/해제 worker 및 staging

### 실행 명령과 관측 결과

| 명령 | 결과 | 성능 판단에 대한 의미 |
|---|---|---|
| `npm.cmd test` | 24 passed, 0 failed, 0 skipped, 약 619ms | 순수 유틸·정적 계약·가상 범위 계산만 검증. 실제 browser/runtime FPS는 아님 |
| `cargo test --manifest-path src-tauri/Cargo.toml` | 25 passed, 2 ignored, 0 failed, 테스트 약 0.18s | Rust 단위 경계·throttle·archive 예산·scan collect 취소만 검증. 100k scan/grouping 없음 |
| `cargo test --manifest-path src-tauri/Cargo.toml --release` | release compile 55.37s, 25 passed, 2 ignored, 0 failed, 테스트 약 0.32s | 최적화 바이너리 단위 테스트 통과. 제품 데이터 성능 측정은 아님 |
| `npm.cmd run build` | Vite 7.3.6, 150 modules transformed, 성공 약 1.96s | 번들 컴파일만 통과. 100k 데이터 렌더·IPC는 실행하지 않음 |
| 문서 명령 `cargo test --package mdi-backend --lib engine::scanner` (`src-tauri`) | `package ID specification mdi-backend did not match any packages` | 문서화된 scanner 검증 명령은 현재 패키지명/target과 재현되지 않음 |
| Vite dev server + `GET http://localhost:1420/tests/browser/gallery-harness.html` | HTTP 200, HTML length 390 | 하네스가 제공될 수 있음만 확인. 브라우저 실행·trace·assertion 결과 없음 |
| 정적 산술: 100,000개가 같은 토큰·비슷한 크기일 때 | 후보 쌍 4,999,950,000개, pair payload 하한 약 74.5 GiB, 1,000쌍 단위 progress 약 4,999,950회 | 실제 할당이 아닌 `similarity.rs` worst-case 상한 계산 |

## 5. Findings

### [A05-F001] 유사도 후보 쌍을 무제한 materialize하여 100k worst-case가 OOM으로 확장됨

- Area: scan/grouping CPU·메모리·취소
- Severity: Major
- Status: Confirmed
- Summary: 인버티드 인덱스 자체는 있지만, 공통 토큰을 가진 모든 쌍을 `seen_pairs`와 `candidate_pairs`에 먼저 저장한 뒤에야 Rayon 비교를 시작한다. 후보 상한, 스트리밍 청크, 후보 수 초과 fallback이 없다.
- Evidence: `src-tauri/src/engine/similarity.rs:185-238`에서 토큰별 모든 `(i, other)` 쌍을 `HashSet`과 `Vec`에 추가하고, `:240-316`에서 materialized vector를 병렬 소비한다. `:205-218`의 취소 확인은 바깥 `i` 루프와 토큰 경계에서만 수행된다. 100k 동일 토큰·크기 조건의 산술 상한은 4,999,950,000쌍이며, `Vec<(usize,usize)>` payload만 약 74.5 GiB다.
- Expected Basis: `spec.md:27-30`의 100k 스캔·그룹화 25초, `spec.md:557-559`의 대량 목록/갤러리 성능 계약, `README.md:38-41`의 O(n²) 회피 주장
- Actual: 후보 집합이 실제 비교보다 먼저 전체 메모리를 요구한다. 흔한 `IMG`, `backup`, 날짜 등 공통 토큰이 있는 대규모 폴더에서 크기 필터가 충분히 줄이지 못하면 OOM·장시간 정지 가능성이 구조적으로 존재한다. 측정되지 않은 25초 목표를 PASS로 볼 수 없다.
- Impact: 그룹화 시작 전 메모리 고갈, 취소 지연, progress 이벤트 폭증, 100k 기준 미달 가능성이 높다.
- Suggested Action: 후보 생성을 크기·확장자·토큰 빈도 bucket으로 제한하고, 후보 예산을 넘으면 안전한 “너무 넓은 비교 범위” 상태로 종료하거나 chunk 단위로 비교한다. 각 batch와 inner pair에서 취소를 확인하고 후보 수·peak memory를 계측한다.
- Re-audit Method: release 모드에서 공통 토큰/유사 크기 synthetic fixture를 단계적으로 10k→100k까지 별도 임시 경로에 만들고, 후보 수·peak RSS·취소 지연·총 시간을 측정한다. 후보 vector가 전체 메모리를 선점하지 않고 25초 기준에 대해 실제 장비 관측값이 기록되어야 한다.
- Confidence: High
- Notes: 위 산술은 구현의 worst-case 상한이지 실행 중 실제 메모리 관측값이 아니다.

### [A05-F002] 그룹핑 progress가 시간 기반 backpressure 없이 후보 수에 비례해 이벤트를 발행함

- Area: event backpressure / UI 반응성
- Severity: Major
- Status: Confirmed
- Summary: 그룹핑 비교는 1,000쌍마다 `window.emit("scan-grouping")`를 호출한다. archive/search처럼 150ms throttle이나 latest-only coalescing이 없다.
- Evidence: `src-tauri/src/engine/similarity.rs:243-255`의 `done.is_multiple_of(1000)`와 `on_progress` 호출, `src-tauri/src/main.rs:643-661`의 매 callback `scan-grouping` emit. 같은 100k 상한에서 약 4,999,950회 callback/이벤트가 계산된다.
- Expected Basis: `spec.md:657-658`의 장시간 UI blocking 금지 및 취소 가능성, `audit_roadmap.md:120-129`의 비동기 작업·성능 우선 감사, archive에 대해서만 명시된 `spec.md:646-647,858-859`의 이벤트 빈도 기준을 그룹핑에도 적용해야 하는 UI 불변조건
- Actual: 후보 수가 커질수록 IPC serialization과 WebView event dispatch가 증가한다. 큐가 포화되면 progress가 실제 작업을 늦추거나 오래된 중간 상태가 누적될 수 있다. count-based cadence는 디스크/CPU 속도와 무관하다.
- Impact: 그룹핑 중 프레임 저하, 이벤트 backlog, 취소 신호 처리 지연 및 stale progress 표시
- Suggested Action: 작업별 bounded/latest-only progress channel을 두고 100~150ms 시간 throttle을 적용한다. 시작·완료만 강제하고 중간 payload는 최신값으로 합치며, queue depth와 dropped intermediate event를 계측한다.
- Re-audit Method: 후보 수를 통제한 release fixture에서 초당 emit 수, WebView long task, cancel-to-return latency를 측정하고, 중간 이벤트가 bounded 상태인지 확인한다.
- Confidence: High

### [A05-F003] ScanView 그룹 결과는 가상화되지 않아 100k 파일에서 전체 DOM을 생성함

- Area: result rendering / DOM cap / offscreen keyboard
- Severity: Major
- Status: Confirmed
- Summary: FilePane/Gallery에는 가상 범위가 있지만, 실제 스캔 결과를 보여주는 ScanView는 `displayItems` 전체를 DOM으로 순회한다. 그룹 목록은 단순 `overflow-y:auto`일 뿐 row virtualization이나 DOM 상한이 없다.
- Evidence: `src/components/ScanView.svelte:248-329`가 전체 `files`를 매번 group map·filter·sort하여 `displayItems`를 만든다. `:1031-1107`의 `{#each displayItems}`가 그룹 헤더와 파일 행을 모두 렌더한다. `:1253-1258`은 overflow만 설정한다. `:508-519`는 키보드 이동 때 현재 listbox의 모든 `[role="option"]`을 배열로 복사한다.
- Expected Basis: `spec.md:63,559`, `designs.md:91-93,280`, `audit_roadmap.md:28-30`의 100k DOM/60fps 및 가상 렌더링 기준
- Actual: 100k 파일이 2개 이상 그룹에 남으면 파일 행과 헤더가 거의 100k개가 될 수 있다. 검색·필터·정렬·접기마다 full `displayItems`를 재생성하고, score 정렬 comparator에는 `Math.max(...largeArray)`도 있다. offscreen focus는 이미 존재하는 대량 DOM에 의존하므로 FilePane/Gallery의 logical focus 계약을 ScanView가 충족하지 않는다.
- Impact: 초기 렌더·필터·정렬 시 긴 main-thread task, 큰 DOM/메모리, keyboard 이동 지연 또는 브라우저 hang
- Suggested Action: 그룹 헤더와 파일 행을 논리 인덱스로 평탄화한 virtual list를 도입하고, 가변 그룹 높이를 위한 prefix offset/index를 유지한다. 안정적인 key를 사용하고 정렬용 aggregate를 사전 계산한다. ScanView도 offscreen focus를 logical index→scroll→post-render focus 순서로 처리한다.
- Re-audit Method: 100k 스캔 결과 fixture(그룹 수/그룹 크기별)를 브라우저에서 열어 실제 DOM count, first render, filter/keyboard INP, long task, heap을 측정하고 55fps/DOM budget을 확인한다.
- Confidence: High

### [A05-F004] FilePane 가상화가 전체 배열의 동기 정렬·선택 비용을 제거하지 못함

- Area: list preprocessing / selection / keyboard interaction
- Severity: Major
- Status: Confirmed
- Summary: 물리 DOM만 뷰포트 범위로 줄였지만, `displayFiles` 계산과 선택 요약은 전체 목록을 매번 순회한다. 100k 클릭·Ctrl+A·Shift 범위 선택은 main thread에서 동기 수행된다.
- Evidence: `src/components/FilePane.svelte:317-353`가 `sourceFiles`를 복사하고 검색 필터 및 `sort`를 수행한다. `:410-416`의 `selectionSummary`와 `:76-78`의 `selectedFiles`가 전체 source를 filter/reduce한다. `:509-528`은 클릭마다 `displayFiles.findIndex`를 수행하고 Shift 범위에서 전체 구간을 순회한다. `:1306-1329`의 Ctrl+A는 `displayFiles.map`으로 100k ID를 즉시 Set으로 만든다.
- Expected Basis: `spec.md:27-30,63,657`, `designs.md:91-93`의 55fps/프레임 지연 없는 대량 선택·필터 기준
- Actual: 목록이 100k이면 한 번의 보이는 행 클릭도 `findIndex` O(n)이고, 선택 변경 후 두 개 이상의 전체 filter가 재실행된다. 헤더 정렬은 전체 O(n log n) 정렬이며, 뷰포트 virtual DOM 상한만으로는 이 동기 계산을 숨길 수 없다. 실행 trace가 없어 55fps 실패 수치는 아직 관측하지 못했지만 긴 task 위험은 코드상 확인된다.
- Impact: 클릭, Ctrl+A, Shift 선택, 정렬·검색 입력의 INP 저하와 프레임 손실
- Suggested Action: 파일 ID→논리 인덱스 Map, 사전 계산된 sort/filter index, 선택 count/size 누적값을 도입한다. 큰 정렬·필터는 worker 또는 idle/chunk 실행으로 분할하고 UI 입력에 debounce/latest generation을 적용한다.
- Re-audit Method: 100k 목록에서 click/Ctrl+A/Shift/column sort/search 입력을 DevTools trace로 반복 측정하고 50ms 초과 task, INP 및 selection 결과 정합성을 확인한다.
- Confidence: High

### [A05-F005] 디렉터리 조회에 latest-request guard가 없어 빠른 탐색에서 stale 목록이 현재 경로를 덮어쓸 수 있음

- Area: list IPC concurrency / stale jobs / UI state
- Severity: Major
- Status: Confirmed
- Summary: `doLoadFiles`는 path/load generation을 저장하지 않고 모든 `list_directory` 응답을 현재 `files`에 대입한다. 빠른 폴더 이동, F5 또는 refresh 이벤트에서 이전 대형 조회가 계속 실행되고 늦게 도착한 결과가 새 경로를 덮을 수 있다.
- Evidence: `src/components/FilePane.svelte:260-299`에서 `doLoadFiles`는 await 후 무조건 `files = result || []`, `selectedIds = new Set()`, `loading = false`를 실행한다. `:301-309`, `:1321-1324`에서 추가 호출 경로가 있고, 경로·요청 세대 확인이 없다. `src-tauri/src/main.rs:908-915`는 각 호출을 별도 `spawn_blocking`으로 실행한다.
- Expected Basis: Windows Explorer 탐색의 현재 경로 정합성, `spec.md:557-558,657`의 UI 비블로킹 및 상태 격리, stale asynchronous result를 현재 상태에 반영하지 않는 일반 불변조건
- Actual: 이전 디렉터리의 큰 Vec/IPC payload와 새 조회가 동시에 살아 있고, 늦은 응답이 현재 pane의 파일·선택·loading 상태를 오염시킬 수 있다. UI는 비동기이지만 worker/IPC contention과 결과 교체는 제한되지 않는다.
- Impact: 잘못된 파일 표시·선택, 불필요한 메모리/worker 사용, 빠른 키보드 탐색의 반응성 저하
- Suggested Action: 요청 generation과 requested path를 함께 보존하고 최신 요청만 commit한다. 같은 pane의 이전 요청을 취소하거나 coalesce하며, F5/refresh도 동일한 latest-only 경로를 사용한다.
- Re-audit Method: 지연을 주입한 두 디렉터리 조회를 A→B→A 순서로 빠르게 실행하고, 응답 역순에서도 마지막 path만 화면에 반영되는지와 outstanding worker 수를 확인한다.
- Confidence: High

### [A05-F006] ScanView 닫기·탭 전환·재시작 시 백엔드 스캔 job이 살아 있고 동일 scanId가 재사용됨

- Area: scan job lifecycle / cancellation / stale result
- Severity: Major
- Status: Confirmed
- Summary: ScanView는 취소 명령을 보내지만 worker가 종료될 때까지 기다리지 않는다. 컴포넌트 정리 시 `cancel_scan`을 호출하지 않으며, 같은 ScanView에서 다시 Scan을 누르면 prop으로 받은 동일 `scanId`를 재사용한다.
- Evidence: `src/components/ScanView.svelte:373-456`의 `startScan`은 전달받은 `scanId`를 그대로 사용한다. `:471-475`의 `cancelScan`은 `cancel_scan`과 session patch만 수행하고 join/finish를 기다리지 않는다. `:843-850` 정리 effect는 timer/listener만 정리한다. `src/components/TabGroup.svelte:78-91,143-156`의 `{#key}`는 탭 전환 시 ScanView를 파괴한다. `src-tauri/src/engine/scanner.rs:28-64`와 `src-tauri/src/main.rs:573-588`에는 scan ID 작업 registry/완료 시 제거가 없고, `prepare_scan`은 같은 ID의 취소 플래그를 다시 제거한다.
- Expected Basis: `spec.md:130-143,151-153`, `spec.md:854,863`의 scanId별 취소·늦은 결과 방지·blocking worker 수명주기
- Actual: 취소 직후 다시 시작하면 `prepare_scan`이 old worker의 cancellation 상태를 지워 두 작업이 같은 ID로 동시에 진행할 수 있다. 탭을 닫거나 ScanView를 닫으면 backend scan은 계속 진행하고, 원래 listener가 없는 상태에서 CPU·이벤트를 소비한다. 완료된 scan ID도 취소 집합에서 제거되지 않는다.
- Impact: 중복 스캔 CPU/메모리, progress/result race, 취소 후 stale 결과 오염, 탭 전환 후 orphan worker
- Suggested Action: 매 실행마다 새 immutable run ID를 만들고 backend에 active job registry와 join/cancel token을 둔다. unmount/tab close/close scan에서 cancel을 발행하고 종료를 기다리며, 완료·실패·취소 시 ID를 제거한다. 동일 ID 동시 실행은 거부한다.
- Re-audit Method: Scan 중 탭 전환, close, cancel→즉시 restart를 반복하고 backend job count, 이벤트 ID, 최종 result, CPU/peak memory를 확인한다.
- Confidence: High

### [A05-F007] 썸네일 per-view 4개 제한이 허용된 이미지 decode envelope와 전역 작업 수를 제한하지 못함

- Area: thumbnail CPU/memory/cancellation/cache
- Severity: Major
- Status: Probable
- Summary: GalleryView는 인스턴스마다 최대 4개의 요청만 실행하지만 전역 semaphore가 없고 active request를 abort하지 않는다. 백엔드는 최대 100M pixel과 `max_alloc = pixels * 4`를 허용하므로 양쪽 GalleryView와 PreviewPane이 동시에 최악의 이미지들을 처리하면 메모리 envelope가 매우 커진다.
- Evidence: `src/components/GalleryView.svelte:27-82`의 `MAX_THUMBNAIL_CONCURRENCY = 4`, `activeKeys`/queue는 component-local이고 active Promise 취소는 없다. `:42-58`의 onMount cleanup은 ResizeObserver만 정리한다. `src-tauri/src/main.rs:2506-2510,2611-2618`은 100MiB 파일, 100M pixel, 400MiB 수준의 decode allocation budget을 허용한다. 2개 GalleryView×4 요청의 4-byte/pixel 산술 envelope는 약 3.0 GiB이며 WebView/base64/decoder 부가 메모리는 제외한 값이다. `PreviewPane.svelte:44-63`도 별도 get_thumbnail을 호출한다.
- Expected Basis: `spec.md:856,861,863`, `designs.md:163,278-282`의 최대 4개 가시 요청·버전 캐시·UI 비블로킹·메모리 안정성
- Actual: per-view queue/pruning은 queued 작업만 줄이고 이미 실행 중인 decode는 계속한다. 탭 전환/컴포넌트 파괴 뒤에도 Promise와 backend worker가 완료까지 살아 있다. 동일 파일을 두 pane이 동시에 요청하면 in-flight coalescing도 없다. 실제 peak RSS는 측정하지 못했으므로 OOM은 관측값이 아니라 허용 상한 기반 위험이다.
- Impact: 대형 이미지 폴더의 RSS 급증, WebView jank/OOM, 탭 전환 후 stale decode 및 중복 디코드
- Suggested Action: 앱 전역 decode semaphore와 request coalescing을 두고, active request도 cancellation token으로 중단한다. decode pixel/원본 크기 예산을 사용자 메모리 budget에 맞춰 낮추고, cache에 byte/count eviction을 둔다.
- Re-audit Method: 대표 대형 이미지로 두 GalleryView+PreviewPane, 빠른 scroll/tab switch를 반복해 peak RSS, active worker, cancel latency, cache hit/miss를 측정한다.
- Confidence: Medium

### [A05-F008] 스캔 수집·캐시 저장이 전체 데이터를 중복 보유하고, cache 쓰기/무효화가 동시 실행에 안전하지 않음

- Area: scan collection/hash/cache memory and latency
- Severity: Major
- Status: Confirmed
- Summary: 스캔은 모든 path를 먼저 Vec에 모은 뒤 FileEntry Vec를 만들고, 결과 cache를 별도 HashMap으로 만들며, `save_cache`에서 다시 clone한다. cache write는 임시 파일/rename 없이 직접 열고, 변경 시각은 초 단위다.
- Evidence: `src-tauri/src/engine/scanner.rs:147-164`의 전체 path Vec, `:223-284`의 cache map과 FileEntry Vec, `:308-323`의 별도 `new_cache`와 저장 호출. `src-tauri/src/engine/cache.rs:99-114`는 `entries.clone()` 후 cache 경로를 직접 `File::create`하고, `:119-135`는 `modified_secs`(초)와 size만 비교한다.
- Expected Basis: `spec.md:27-30,47,73-77,863`, `DESIGN_DECISIONS.md:27-38`의 100k 시간·캐시 재사용·안정적인 memory/latency
- Actual: 100k에서 paths, files, cache map, new_cache, serialize buffer가 겹치는 peak가 생기고 cache save는 결과 반환 전에 동기 수행된다. 동일 root를 두 scan worker가 동시에 저장하면 한 파일을 truncate/overwrite할 수 있어 손상 후 full scan fallback이 발생할 수 있다. 같은 초 안에 내용이 바뀌고 크기가 같으면 stale hash가 hit될 수 있다.
- Impact: 25초 목표 악화, peak RSS 증가, 동시 scan cache 손상 및 stale grouping
- Suggested Action: path/entry를 bounded streaming 또는 compact metadata로 처리하고 cache serialize를 결과 경로와 분리한다. cache write는 unique temp+flush+atomic replace로 만들고 root/run별 write lock을 둔다. 파일 system timestamp precision 또는 content/version policy를 명시한다.
- Re-audit Method: 동일 root concurrent scan, cache warm/cold, 같은 초 내 동일 크기 수정 fixture를 release에서 측정하고 cache integrity, hit 정확성, peak RSS, wall time을 기록한다.
- Confidence: High

### [A05-F009] 스캔 취소 ID와 썸네일 디스크 cache의 retention 상한이 없음

- Area: long-lived process memory/disk growth
- Severity: Minor
- Status: Confirmed
- Summary: scan 취소 집합은 시작 시 해당 ID를 remove할 뿐 완료·취소 후 정리하지 않는다. 썸네일 frontend map은 256개로 제한되지만 backend disk cache 파일에는 count/byte/age eviction이 없다.
- Evidence: `src-tauri/src/engine/scanner.rs:28-64`의 `CANCELLED_SCAN_IDS`, `reset_scan_cancel_for`는 `prepare_scan`에서만 호출되고 완료 경로에는 remove가 없다. `src-tauri/src/main.rs:665-687`은 결과만 반환한다. `src-tauri/src/main.rs:2525-2542,2553-2605,2627`은 thumbnail file을 계속 생성/읽고 eviction을 구현하지 않는다. `GalleryView.svelte:28-54`의 frontend cache bound는 backend disk bound가 아니다.
- Expected Basis: 사용자 목표의 장시간 desktop session 안정성, `designs.md:92,281-282`의 memory leak/버전 cache 기준
- Actual: 매 실행마다 unique scan ID와 원본 version/size가 다른 thumbnail key가 남아 프로세스·APPDATA 사용량이 증가한다. 런타임 반복 측정은 하지 않았지만 retention 정책이 코드에 없다.
- Impact: 장시간 사용 시 작은 문자열 집합과 disk cache가 선형 증가하고 cache lookup/백업 부담이 누적됨
- Suggested Action: 완료/취소/failure 공통 finally에서 scan ID를 제거하고, cache에 byte/count/age 기반 LRU 또는 주기적 vacuum을 추가한다.
- Re-audit Method: 수천 회 scan/cancel과 thumbnail version 변경을 별도 fixture에서 반복해 map size와 cache directory bytes/file count가 bounded인지 확인한다.
- Confidence: High

### [A05-F010] 속성 재귀 집계는 취소·세대·이벤트 식별자 없이 장시간 worker와 stale progress를 남김

- Area: properties count / worker lifecycle / event scope
- Severity: Major
- Status: Probable
- Summary: 디렉터리 속성은 전체 하위 항목을 재귀 순회하지만 cancellation token, item/job ID, max entry budget이 없다. progress payload에도 path/job ID가 없어 두 pane의 동시 속성 조회가 서로의 카운터를 소비할 수 있다.
- Evidence: `src-tauri/src/main.rs:2359-2398`의 `count_dir_contents_with_progress`는 재귀·무제한 카운트이며 취소 검사가 없다. `:2401-2475`는 worker에서 호출하지만 job cancellation은 없다. `PropsProgress`는 `:2350-2357`에서 count/size만 보낸다. `src/components/PropertiesDialog.svelte:19-59`는 모든 `props-progress`를 무조건 반영하고, close/reopen generation guard가 없다.
- Expected Basis: `spec.md:558,657,863`의 지연 없는 details/preview 및 blocking worker 격리, 사용자 목표의 대량 properties 반응성
- Actual: 큰 폴더를 닫아도 worker가 끝까지 순회한다. 두 pane에서 동시에 조회하면 listener가 path/job을 구별하지 않아 progress가 혼합될 수 있고, 재오픈 시 이전 응답이 새 선택에 반영될 여지가 있다.
- Impact: worker pool contention, 오래 지속되는 I/O, 잘못된 진행 카운터 및 stale properties 표시
- Suggested Action: request ID와 cancellation token을 payload/상태에 포함하고 active generation일 때만 commit한다. 재귀를 iterative/bounded traversal로 바꾸고 close 시 cancel/join한다.
- Re-audit Method: 100k-entry directory, 두 pane concurrent properties, close→reopen 시나리오에서 cancel latency, final path/count, progress event routing, worker 수를 측정한다.
- Confidence: Medium

### [A05-F011] 삭제 명령이 동기 Tauri command라 대량 삭제에서 main runtime을 직접 점유함

- Area: file operation responsiveness
- Severity: Major
- Status: Confirmed
- Summary: 실제 UI가 사용하는 `delete_items`와 ScanView가 사용하는 legacy `delete_files` 모두 async/spawn_blocking 없이 순차적으로 휴지통 API를 호출한다.
- Evidence: `src-tauri/src/main.rs:706-723`의 `fn delete_files`와 `:2190-2240`의 `fn delete_items`에 loop 및 `trash::delete`가 직접 있다. 반면 `:908-915,2467-2475,2499-2504,2634-2639` 등 다른 장시간 명령은 `spawn_blocking`을 사용한다. `FilePane.svelte:1113`, `ScanView.svelte:637`, `FolderTree.svelte:369`가 삭제 command를 호출한다.
- Expected Basis: `spec.md:537,657,863`의 무거운 I/O main loop 격리와 Windows Explorer급 반응성
- Actual: 선택 항목 수만큼 휴지통 이동을 command 호출 스레드에서 순차 실행하며 progress/cancel/job ID도 없다. 파일 수가 많거나 외장/느린 볼륨이면 UI event loop를 점유할 수 있다.
- Impact: Delete/Ctrl+Delete 중 입력·탭 전환·progress가 멈추고, 취소/복구 feedback이 없다.
- Suggested Action: 삭제도 job ID별 `spawn_blocking`/progress/cancel 계약으로 통합하고, 대량 삭제의 partial failure와 휴지통 미지원 볼륨을 명시한다.
- Re-audit Method: 복사하지 않는 별도 temporary fixture를 사용해 수량을 단계적으로 늘려 delete latency, frame delivery, cancel semantics를 관찰한다. 기존 사용자 데이터는 사용하지 않는다.
- Confidence: High

### [A05-F012] copy/move는 같은 pane의 동시 실행을 막지 않고 단일 진행 UI·전역 conflict 응답을 공유함

- Area: copy/move job concurrency / progress routing / conflict wait
- Severity: Major
- Status: Confirmed
- Summary: backend는 job ID가 다르면 여러 copy/move worker를 동시에 시작할 수 있지만 frontend pane에는 단일 `fileOpJobId`/overlay만 있다. 키보드 handler와 toolbar는 기존 file operation 중 새 작업을 막지 않는다. conflict payload/response에는 job ID가 없어 concurrent conflict가 서로의 응답을 소비할 수 있다.
- Evidence: `src/components/FilePane.svelte:983-1024,1027-1090,1300-1332`는 각 호출에 새 ID를 만들지만 `fileOpJobId` 하나만 유지하고 `fileOpVisible` guard가 없다. `ScanView.svelte:673-779`, `FolderTree.svelte:98-107`도 단일 상태다. `FileOpProgress.svelte:9-45`는 한 ID만 필터링한다. `src-tauri/src/main.rs:1599-1615,1844-1860`은 각 ID를 별도 worker로 실행하고, `:1566-1593`의 `ask_conflict_resolution`은 `file-conflict-response`를 job 없이 첫 waiter가 받는다. `ConflictDialog.svelte:27-49`도 singleton/global response다.
- Expected Basis: `spec.md:876-879,896`, `designs.md:274-282`의 job별 진행·취소와 좌우 패널 독립 작업
- Actual: 같은 pane에서 second copy/move/archive가 시작되면 overlay/ID가 새 작업으로 교체되어 first job의 이벤트와 취소 버튼이 사라진다. backend 작업은 계속된다. 동시에 충돌이 발생하면 한 작업의 응답이 다른 작업 listener를 깨우거나, 다른 worker가 300초 timeout까지 대기할 수 있다. 여러 job을 global semaphore로 제한하지도 않는다.
- Impact: 작업 상태 미표시·잘못된 취소, 대상 충돌 처리 불확실성, blocking worker pool 고갈, 데이터 작업 신뢰성 저하
- Suggested Action: 같은 pane의 admission policy를 명확히 해 queue/reject하고, 여러 pane job은 bounded scheduler로 제한한다. conflict request/response에 job ID와 conflict token을 넣고 per-job channel을 사용한다. tab close/unmount 시 active job 취소를 연결한다.
- Re-audit Method: 동일 pane에서 큰 copy와 move를 동시에 시작하고 두 destination에 충돌을 준비한 뒤, 각 job의 progress/cancel/conflict response가 교차하지 않는지와 timeout/worker 수를 확인한다.
- Confidence: High

### [A05-F013] copy/move의 사전 용량 계산이 동일 트리를 다시 순회하며 첫 progress까지 사용자에게 무기한 indeterminate 상태를 보임

- Area: file operation preflight / progress latency
- Severity: Minor
- Status: Confirmed
- Summary: copy/move는 총 용량 계산을 위해 전체 source tree를 먼저 순회하고, 실제 복사/이동에서 다시 재귀 순회한다. preflight 중에는 `file-op-progress`가 아직 emit되지 않는다.
- Evidence: `src-tauri/src/main.rs:1631-1648,1876-1891`은 `count_total_bytes_for` 후 첫 progress를 발행한다. `:1181-1216`은 metadata/read_dir 재귀를 하고, `:1407-1487`은 actual copy에서 다시 read_dir/metadata를 한다.
- Expected Basis: `spec.md:132,876-879`, 사용자 목표의 대량 파일 작업 feedback 및 cancel responsiveness
- Actual: 큰 tree에서 metadata/디렉터리 I/O가 최소 두 번 발생하며, UI overlay는 preflight가 끝날 때까지 total/bytes 이벤트를 받지 못한다. 취소 check는 있으나 enumeration count가 progress로 노출되지 않는다.
- Impact: copy/move 시작 latency 증가, 사용자가 멈춤으로 오인, 느린 볼륨에서 cancellation feedback 지연
- Suggested Action: enumeration manifest를 한 번 만들고 copy에 재사용하거나 preflight progress를 job ID별로 emit한다. manifest 크기와 변경 race 정책을 명시한다.
- Re-audit Method: nested directory fixture를 단계적으로 늘려 preflight 시간, actual traversal 수, first progress latency, cancel-to-return 시간을 측정한다.
- Confidence: High

### [A05-F014] 검색은 worker/max-results/throttled progress는 있으나 취소 등록 race와 unmount/path lifecycle이 미검증임

- Area: recursive search / cancellation / stale result
- Severity: Major
- Status: Probable
- Summary: 검색은 재귀 worker와 결과 상한을 갖지만 `search_files`가 취소 상태를 reset한 뒤 worker를 시작한다. 사용자의 즉시 취소가 그 사이에 들어오면 cancellation이 지워질 수 있고, path 변경 시 이전 검색을 자동 취소하는 계약이 없다.
- Evidence: `src-tauri/src/main.rs:243-323`은 항목마다 cancel을 확인하지만, `:344-358`은 `reset_search_cancel` 후 `spawn_blocking`을 시작한다. `:366-384`는 worker가 끝난 뒤에만 cleanup한다. `src/components/FilePane.svelte:811-876`은 cancel command 후 frontend 상태만 바꾸며 path 변경 effect에는 active search cancel이 없다. 검색 progress listener `:886-902`는 async 등록 완료가 cleanup 뒤에 도착할 때 orphan 가능성이 있다.
- Expected Basis: `spec.md:557,638-645,854,863`, `BUILD_GUIDE.md:197-206`의 searchId별 cancel·늦은 결과 미표시·대량 폴더 UI 비블로킹
- Actual: 일반적인 늦은 결과는 `activeSearchId`/`cancelledSearchIds`로 숨겨지지만 backend 작업은 취소되지 않은 채 끝까지 돌 수 있다. cancel이 reset보다 먼저 실행되는 scheduling race에서는 worker가 취소를 놓칠 수 있다. recursive depth/processed count에는 별도 budget이 없다.
- Impact: 취소 후 CPU/디스크가 계속 사용되고, 빠른 새 검색·탭 전환과 worker가 경쟁하며, 취소 동작의 결정성이 약하다.
- Suggested Action: ID 등록과 worker 시작을 atomic하게 하고 reset을 외부 prepare 단계로 분리한다. path/unmount/new search에서 old ID를 cancel하며 join/cleanup한다. traversal depth/entry budget과 bounded progress를 명시한다.
- Re-audit Method: search start 직후 cancel, cancel→new search, path change, tab close를 반복하고 backend processed count/return latency/late result/worker 수를 확인한다.
- Confidence: Medium

### [A05-F015] 100k 성능 벤치마크와 브라우저 하네스가 실제 acceptance gate를 증명하지 못함

- Area: benchmark evidence / documentation overclaim / harness validity
- Severity: Major
- Status: Confirmed
- Summary: README는 100k `~15초 / ~8초 / ~50ms`와 60fps를 실제 벤치마크처럼 제시하지만 재현 가능한 benchmark script·trace·threshold assertion이 없다. 제공된 gallery harness는 실제 scroll container가 아닌 `.gallery-grid`를 조작하고 평균 rAF만 출력한다.
- Evidence: `README.md:68-76,172-176`의 수치/60fps 주장. `IMPLEMENTATION_SUMMARY.md:251`은 실제 100k 55fps가 별도 대표 환경 검증으로 남았다고 기록한다. `tests/browser/GalleryHarness.svelte:30-52`는 `.gallery-grid`를 선택해 `gallery.scrollTop`을 변경하고 평균 `frames / elapsedSeconds`, 선택적 `performance.memory`, 전체 `*` count를 문자열로 출력할 뿐 assert/threshold/long-task 측정이 없다. 실제 overflow scroller는 `src/components/GalleryView.svelte:167,210-215`의 `.gallery-view`다. `package.json:5-13`에도 browser/perf test script가 없다.
- Expected Basis: `spec.md:27-30,559,649-660`, `audit_roadmap.md:24-30`의 Ryzen/NVMe/Win11 100k 25초 및 55fps gate, 성능 skill의 측정 전 최적화 금지 원칙
- Actual: 현재 실행 증거는 Node/Rust 단위 테스트와 Vite compile뿐이다. harnes HTML HTTP 200은 확인했지만 DevTools 실행·DOM·FPS·heap 결과는 없다. README 수치는 감사 가능한 provenance가 없어 acceptance PASS로 사용할 수 없다.
- Impact: 성능 회귀를 검출할 CI gate가 없고, 25초/55fps 및 Windows Explorer급 반응성을 검증되지 않은 주장으로 배포할 위험
- Suggested Action: 실제 scroller를 대상으로 하는 browser harness를 수정하고, frame duration p50/p95, long task, DOM count, heap delta, interaction latency를 수집해 명시적 threshold로 실패시키는 script를 추가한다. Rust release scan benchmark도 1k/10k/100k fixture와 cold/warm cache를 분리해 기록한다. 측정 전까지 README 수치를 “목표/미검증”으로 표시한다.
- Re-audit Method: 지정 Ryzen 7 5800X/NVMe/Windows 11 또는 그 차이를 명시한 장비에서 동일 명령을 반복해 median/p95와 variance를 기록하고, 실제 100k scan/grouping/list/gallery/search/thumbnail 시나리오를 trace와 함께 재검증한다.
- Confidence: High

## 6. Uncertainties and Clarifications Needed

- `spec.md`는 100k 가상 목록과 스캔 25초를 정의하지만, grouping 결과 `ScanView`에도 동일 DOM/55fps gate를 적용하는지 문구가 완전히 분리되어 있지 않다. 현재 구현은 ScanView에서 가장 큰 gap이 있으므로 적용 여부를 확정해야 한다.
- 같은 pane에서 copy/move/archive를 동시에 허용할지, queue할지, reject할지 제품 계약이 필요하다. 현재 단일 overlay/ID는 다중 허용과 양립하지 않는다.
- 55fps의 측정 정의(평균 FPS인지, p95 frame time인지), DOM 상한, peak RSS, event/sec, cancel-to-return 최대 지연이 문서에 없다. acceptance gate를 정량화하지 않으면 재감사 판정이 반복해서 불가능하다.
- README의 100k 수치가 어떤 fixture(파일 크기·이름 token 분포·그룹 수·cold/warm cache)를 사용했는지와 실제 실행 주체가 기록되어 있지 않다. provenance가 복구되어야 한다.
- 대형 이미지의 `MAX_IMAGE_PIXELS`/decode memory 예산은 보안 상한인지 일반 사용자 memory budget인지 명확하지 않다. 양쪽 pane 동시 처리 시 허용 peak RSS를 결정해야 한다.

## 7. Perspective Decision

**REWORK REQUIRED (성능·동시성 관점)**

FilePane와 GalleryView의 논리 범위/썸네일 큐/일부 blocking worker 및 archive 150ms throttle은 정적 계약과 단위 테스트를 통과했다. 그러나 다음 차단급 성능 리스크가 남아 있다.

- 유사도 후보 쌍과 progress 이벤트가 입력 분포에 따라 무제한으로 확장된다.
- ScanView는 100k 결과를 전체 DOM으로 렌더한다.
- FilePane는 가상화와 별개로 전체 정렬·선택 계산을 main thread에서 수행한다.
- 탐색·스캔·속성·썸네일·copy/move의 stale job 또는 동시 작업 수명주기가 완전히 닫히지 않았다.
- 100k/25초/55fps를 입증하는 실행 trace와 threshold gate가 없고 README의 수치는 재현 가능한 증거가 아니다.

따라서 이 관점에서는 `PASS` 또는 `PASS WITH KNOWN RISKS`를 부여하지 않는다. 위 Major finding을 수정한 뒤 동일 장비·동일 fixture의 release benchmark, 실제 브라우저 trace, cancel/concurrency 시나리오를 다시 기록해야 한다.

### 정적 검증으로 확인된 양호한 범위

| Surface | 확인 내용 | 한계 |
|---|---|---|
| FilePane details list | `virtualRange`가 viewport+overscan만 slice하고 `.virtual-viewport`를 transform함 (`FilePane.svelte:355-373,1669-1744`) | 전체 배열 전처리 비용과 실제 55fps는 미검증 |
| Gallery list | `files.slice` visible range, 2-row overscan, logical index keyboard helper, queued thumbnail pruning (`GalleryView.svelte:27-115`) | browser DOM/focus/active request cancellation은 미검증 |
| Search | `spawn_blocking`, max 500 결과, 항목별 cancel check, 150ms progress cadence (`main.rs:243-384`) | start/cancel race와 recursive runtime latency 미검증 |
| Archive | 150ms throttle와 시작/완료 force semantics가 코드와 Rust 테스트에서 통과 (`main.rs:2733-2755,3749-3785`) | 여러 archive job의 aggregate event/backpressure는 미검증 |
| Copy/move | 64KiB chunk, staging rollback, job-specific progress/cancel static path (`main.rs:1325-1401,1599-2117`) | same-pane concurrent jobs/conflict routing/대량 preflight runtime 미검증 |
| Build/unit suite | Node 24 tests, Rust debug/release tests, Vite build 통과 | 이는 제품 성능 acceptance가 아님; Rust 문서 명령은 package mismatch |

## 8. Coder Handoff

`C:\LocalDev\rust\MDI_Cleaner\docs\multi_audit\1\sub_audit_05_performance_concurrency.md`를 먼저 읽고, 각 finding을 `spec.md`·`designs.md` 및 실제 코드에 대조하여 우선순위대로 수정하세요. 계약 변경이 필요하면 관련 문서를 먼저 갱신하고, 수정 후 Rust release benchmark, browser DevTools trace, copy/move/search/scan cancellation concurrency 테스트와 전체 테스트·빌드를 실행해 결과를 기록하세요.
