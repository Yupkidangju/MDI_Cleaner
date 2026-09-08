# Sub Audit Report

## 1. Audit Metadata

- Audit Turn: 2
- Perspective: A05 성능·동시성·상태수명
- User Goal: `$multi-audit 전체 기능 검사`
- Audit Basis: Standard-backed
- Standard Path: `C:\LocalDev\rust\MDI_Cleaner\AI_AUDIT_DOC_STANDARD.md`
- Report Contract: `C:\Users\temp\.codex\skills\multi-audit\references\report-contract.md`
- Revision: `37b2a7d77f82ef49dc970e704d56c5174b7802d7`
- Audit Date: 2026-09-08 (Asia/Seoul)

## 2. Assigned Scope

scanner/hash/cache/similarity의 정확성·자원 예산, 썸네일 semaphore와 메모리 경계, FilePane/Gallery/ScanView 가상화, App·pane·search·job lifetime, 취소·timeout·queued close·new job 경합, bounded state를 정적 코드와 허용된 in-memory Node probe로 감사했다.

## 3. Excluded and Uninspected Scope

- 다른 감사 보고서, 부모 결론, `docs/audit/**`, `docs/multi_audit/**`의 다른 파일은 읽지 않았다.
- `npm test`, `npm run build`, Cargo test/build/clippy, 파일시스템 fixture 생성, GUI launch, WinApp/E2E, 물리 장치 테스트와 runtime 재측정은 실행하지 않았다.
- `dist`, `target`, `node_modules`, generated/vendor 파일은 실행 증거로 사용하지 않았다.
- 따라서 실제 1k/10k/100k scan wall time, peak RSS, p95 frame, long-task, Windows UI convergence는 이 보고서에서 판정하지 않는다.

## 4. Evidence Examined

- 기준 문서: `spec.md`(특히 3, 5, 7, 9.2, 9.3, 13, 15, 최신 멀티 감사 보정 계약 943~1093행), `designs.md`, `BUILD_GUIDE.md`, `IMPLEMENTATION_SUMMARY.md`, `LESSONS_LEARNED.md`, `audit_roadmap.md`.
- 백엔드: `src-tauri/src/engine/scanner.rs`, `cache.rs`, `similarity.rs`, `identity.rs`, `src-tauri/src/main.rs`의 scan/search/job/thumbnail 경로.
- 프론트엔드: `src/App.svelte`, `src/components/TabGroup.svelte`, `FilePane.svelte`, `GalleryView.svelte`, `ScanView.svelte`, `PreviewPane.svelte`, `FileOpProgress.svelte`.
- 순수 lifecycle 모듈: `src/lib/async-semaphore.js`, `pane-job-registry.js`, `pane-job-events.js`, `tab-close-transaction.js`, `tab-close-coordinator.js`, `search-session-store.js`, `request-generation.js`.
- 기존 성능 표면: `tests/performance-budget.test.mjs`, `tests/browser/GalleryHarness.svelte`, `tests/browser/gallery-harness.js`, `scripts/check-bundle-budget.mjs`.
- 허용된 in-memory probe: cancel ack가 영구 pending인 close와 close snapshot 중 late job admission, semaphore queue 1,000개를 파일/GUI 없이 확인했다.

## 5. Coverage Matrix

| Work surface / question | Evidence | Coverage | Follow-up |
| --- | --- | --- | --- |
| Scanner/hash/cache/similarity contracts | `scanner.rs`, `cache.rs`, `similarity.rs`, 최신 `spec.md` | Partially Covered | 실제 1k/10k/100k elapsed·RSS·cache-hit 재측정 필요 |
| Thumbnail decode/cache/eviction | `GalleryView.svelte`, `PreviewPane.svelte`, `main.rs:3045~3236`, semaphore probe | Covered for static queue/admission; runtime image cost Not Covered | mount/unmount churn과 4-way decode/RSS 재측정 필요 |
| FilePane/Gallery/ScanView virtualization | `virtual-gallery.js`, FilePane/ScanView slices, pure budget test, Gallery harness | Partially Covered | harness 미실행; p95 frame/long task 및 실제 ScanView/FilePane DOM 미검증 |
| App close and pane job lifecycle | `tab-close-transaction.js`, `tab-close-coordinator.js`, `pane-job-registry.js`, Node probes | Covered for identified static races | cancel reject/timeout와 late admission UI/E2E 재검증 필요 |
| Search/scan request lifetime | `FilePane.svelte`, `ScanView.svelte`, `main.rs` search/scan handlers | Partially Covered | inactive-tab close, destroy-during-prepare, cancel-before-reset runtime test 필요 |
| Backend concurrent job budget | `spec.md:1048`, `main.rs:184~192,1275~1286,1958~1974,2252~2268,3631~3760` | Covered for missing admission cap | 9+ concurrent IPC invocation 재검증 필요 |

## 6. Findings

### [A05-F001] Cancel ack 대기에는 timeout이 없어 App FIFO close 전체가 영구 정지할 수 있음

- Pass: Debug / Engineering Quality
- Pattern: `DBG-002` — 복잡한 상태·취소 로직의 결정적 종료 경계
- Area: tab close transaction, cancellation timeout, global close queue
- Severity: Major
- Status: Needs Fix
- Summary: `closeTabTransaction`은 `cancelJob`의 Promise들을 `Promise.all`로 먼저 무제한 대기하고, `timeoutMs`를 `waitForTerminal` 단계에서만 사용한다. cancel IPC ack가 pending이면 terminal timeout조차 시작되지 않아 해당 close와 뒤의 FIFO close 요청이 모두 영원히 pending된다.
- Evidence:
  - `src/lib/tab-close-transaction.js:1~8`에서 `await Promise.all(jobs.map((job) => cancelJob(job)))`에 timeout 경계가 없다.
  - 같은 파일 `:9~14`에서만 `waitForTerminal(job.jobId, timeoutMs)`가 호출된다.
  - `src/lib/pane-job-events.js:19~28`의 `cancelJob`은 timeout 없는 `cmd("cancel_file_op"|"cancel_archive_job")`를 그대로 반환한다.
  - Node in-memory probe에서 `cancelJob: () => new Promise(() => {})`, `timeoutMs: 10`으로 실행한 결과: `{"firstState":"pending","secondState":"pending","reserved":["tab-a","tab-b"]}`. 즉 첫 close timeout은 작동하지 않고 두 번째 close도 FIFO 뒤에서 정지한다.
- Expected Basis: 최신 `spec.md:1062,1065,1068`의 fail-closed close 및 bounded lifecycle wait; `BUILD_GUIDE.md:229`의 delayed cancel barrier 검증 계약.
- Expected: cancel ack가 제한 시간 안에 오지 않으면 해당 탭을 유지하고 `cancel_failed`/추적 UI로 전환하며 reservation을 해제해 이후 close가 영구 대기하지 않아야 한다.
- Actual: cancel ack가 영구 pending일 때 close transaction이 반환되지 않고 coordinator queue와 reservation이 해제되지 않는다.
- Impact: 탭 닫기, 후속 탭 닫기, active-tab projection이 모두 멈추며 앱이 close 조작에 반응하지 않는 상태가 된다.
- Suggested Fix: cancel ack에 별도 bounded race/deadline을 적용하고 timeout 시 registry의 `markCancelFailed`와 reservation cleanup을 수행한다. 늦게 도착한 ack/terminal은 해당 transaction generation과 대조해 무시하고, FIFO coordinator가 다음 요청을 막지 않도록 실패를 명시적으로 종결한다.
- Re-audit Method: cancel command를 영구 pending 및 timeout 경계 직전/직후로 주입하고, 첫 close가 bounded failure로 끝나는지, 두 번째 close가 실행되는지, 탭·reservation·job snapshot이 보존되는지 확인한다.
- Owner: Coder / Architect
- Confidence: High
- Notes: runtime/GUI는 실행하지 않았으며 위 probe는 순수 in-memory 재현이다.

### [A05-F002] Close snapshot 이후 빈/terminal 반대 pane의 새 job이 admission되어 detach 때 고아 backend 작업이 됨

- Pass: Debug / Engineering Quality
- Pattern: `DBG-002` — owner 수명과 admission 경계
- Area: tab close, pane job registry, late start/detach race
- Severity: Major
- Status: Needs Fix
- Summary: `requestTabClose`는 그 순간 active인 양쪽 job만 snapshot하고 cancelling으로 바꾼다. 반대 pane이 비어 있거나 terminal이면 아무 reservation도 남기지 않으며, `start`는 terminal owner에도 새 job을 허용한다. close가 다른 pane의 terminal을 기다리는 동안 이 새 job이 시작되면 `detachTab`이 이를 취소하지 않고 registry에서 지워 backend 작업이 추적 불가능해진다.
- Evidence:
  - `src/lib/pane-job-registry.js:102~107`은 `isActive`인 job만 `requestTabClose` 결과에 포함한다.
  - `src/lib/pane-job-registry.js:42~49`의 `start`는 owner의 terminal snapshot을 active로 보지 않고 새 job을 허용한다.
  - `src/lib/pane-job-registry.js:109~118`의 `detachTab`은 tab 양쪽의 현재 map entry를 무조건 삭제하지만 새 job에 cancel을 보내지 않는다.
  - Node in-memory probe에서 left active job의 cancel을 barrier로 멈추고 right가 비어 있는 동안 `start("tab-a:right", "late-right-job", "archive")`를 호출한 결과 `{"newJobAdmitted":true,"pending":"pending","beforeDetach":null,"afterDetach":null}`. close가 완료될 때 registry에서 late job이 사라졌지만 backend cancel은 호출되지 않는 구조다.
- Expected Basis: 최신 `spec.md:1059~1063`의 양쪽 job lifecycle, `start → ... → detachTab` 단일 전이, close 시 해당 탭 양쪽 job 취소 계약.
- Expected: tab이 close reservation된 순간 모든 `tabId:side` owner의 새 job admission이 차단되고, detach 직전 재검증에서 active job이 0이어야 한다.
- Actual: empty/terminal 반대 pane 또는 terminal owner에서 새 job이 허용되고, close commit의 `detachTab`이 해당 job snapshot을 추적만 삭제한다.
- Impact: 복사·이동·archive가 닫힌 탭 뒤에서 계속 실행될 수 있고 cancel/progress/error replay가 사라져 staging과 사용자 작업 결과를 관리할 수 없다.
- Suggested Fix: App/coordinator의 reserved tab set을 registry admission에 연결해 모든 `tabId:side` start를 거부하고, `requestTabClose` 후 detach 직전 양쪽 owner를 다시 snapshot한다. `detachTab`은 active owner가 남아 있으면 실패해야 하며, late start는 `TAB_CLOSING`으로 명시 거부한다.
- Re-audit Method: active/empty/terminal 반대 pane 각각에서 close cancel barrier 동안 copy/move/archive를 시작하고, 시작 요청이 거부되며 close 후 backend 작업·registry entry·staging이 모두 종결되는지 확인한다.
- Owner: Coder / Architect
- Confidence: High
- Notes: parent 요청의 close snapshot/admission 질문을 직접 확인한 결과다.

### [A05-F003] Backend file/archive 종류별 동시 job 상한 8이 구현되지 않음

- Pass: Debug / Engineering Quality
- Pattern: `DBG-002` — resource admission과 blocking worker 경계
- Area: backend concurrency budget, `spawn_blocking`, job state maps
- Severity: Major
- Status: Needs Fix
- Summary: 최신 스펙은 backend 전역에서 file/archive job 종류별 동시 실행을 8개로 제한하지만, Rust admission은 중복 job ID만 검사하고 개수 상한을 검사하지 않는다. Frontend registry의 8개 제한은 backend 계약을 대체하지 않으며 direct IPC 또는 다른 호출 경로에서 blocking worker를 무제한 생성할 수 있다.
- Evidence:
  - `src-tauri/src/main.rs:184~192`의 `begin_archive_job`은 `jobs.contains_key(job_id)`만 검사하고 `ARCHIVE_JOB_STATES`에 삽입한다.
  - `src-tauri/src/main.rs:1275~1286`의 `begin_file_op_job`도 중복 ID만 검사하고 `FILE_OP_JOB_STATES` 길이/permit을 검사하지 않는다.
  - `src-tauri/src/main.rs:1958~1974` 및 `:2252~2268`의 copy/move handler는 admission 후 각 호출을 `spawn_blocking`한다. `:3631~3760`의 compress/extract도 같은 구조이며 종류별 semaphore가 없다.
  - Frontend의 `src/lib/pane-job-registry.js:1,46~49`에만 `maxJobs=8`이 존재한다. 이는 Rust command 호출자가 반드시 통과해야 하는 hard boundary가 아니다.
- Expected Basis: 최신 `spec.md:1048`의 “같은 pane 두 번째 file/archive 거부”와 “backend 전역 동시 job 종류별 8개” 계약.
- Expected: 9번째 동종 backend job은 bounded admission error 또는 명시된 bounded queue로 거부되어 blocking worker와 state map이 상한 안에 있어야 한다.
- Actual: unique job ID인 한 `begin_*_job`이 계속 성공하고 `spawn_blocking`이 계속 예약된다. map은 작업 완료 전까지 호출 수만큼 증가한다.
- Impact: 대량 IPC/탭 호출이 blocking pool과 메모리를 압박해 progress·cancel·close ack까지 지연시키고, F001의 close hang 조건을 만들 수 있다.
- Suggested Fix: 종류별 shared semaphore/permit을 backend에 두고 `begin_*`와 worker spawn을 원자적으로 결합한다. permit 획득 실패를 명시적 bounded error로 반환하고 모든 early-return/panic 경로에서 permit과 job state를 해제한다.
- Re-audit Method: 같은 종류 9~10개를 동시에 invoke하는 headless probe에서 8개 초과가 거부되고, active map/worker 수가 상한을 넘지 않으며 cancel/finish 후 permit이 회수되는지 확인한다.
- Owner: Coder / Architect
- Confidence: High
- Notes: 정상 UI가 frontend registry를 사용하더라도 backend의 독립 계약 부재는 코드상 확정이다.

### [A05-F004] Gallery/Preview가 unmount 시 thumbnail queue를 무효화하지 않아 global queue가 무제한 누적됨

- Pass: Debug / Engineering Quality
- Pattern: `DBG-002` — view lifetime과 bounded async resource
- Area: thumbnail semaphore, stale request pruning, component teardown
- Severity: Major
- Status: Needs Fix
- Summary: 앱 전역 `createAsyncSemaphore`는 active만 제한하고 queue 길이·취소 API가 없다. Gallery는 mounted 상태에서 visible key가 아닌 queued 항목만 지우며 component destroy cleanup이 없고, Preview도 destroy 시 generation을 invalidate하지 않는다. 탭/보기 전환을 반복하면 사라진 view의 file closure가 global queue에 계속 남아 새 view보다 먼저 처리된다.
- Evidence:
  - `src/lib/async-semaphore.js:1~3,6~21,25~29`는 queue를 무제한 `push`하고 `shouldRun`을 dequeue 시점에만 검사한다. queue 상한이나 owner dispose 경로가 없다.
  - `src/components/GalleryView.svelte:36~41`의 `requestQueue/queuedKeys/activeKeys`는 component local이지만 `onDestroy`가 없고, `:117~123`은 mounted effect에서 queued key만 pruning한다.
  - `src/components/GalleryView.svelte:84~98`은 view가 destroy되어도 semaphore task와 callback을 계속 유지한다.
  - `src/components/PreviewPane.svelte:28~45,48~103`에는 component destroy cleanup이 없어 pending `thumbnailDecodeSemaphore.run`을 invalidate하지 않는다.
  - Node in-memory probe에서 semaphore limit 1의 첫 task를 hold한 뒤 1,000개를 enqueue한 즉시 `{"active":1,"queued":1000,"limit":1}`이 관찰됐다.
- Expected Basis: 최신 `spec.md:1082`의 앱 전체 decode 최대 4 및 view 이탈 요청 commit 금지, `designs.md:278~281`의 화면 밖 대기 요청 제거와 bounded thumbnail queue.
- Expected: view가 사라질 때 해당 owner의 queued/active 결과가 무효화되고 global pending work가 bounded 상태로 남아야 한다.
- Actual: active decode는 4로 제한되지만 stale queue는 owner destroy 뒤에도 유지·실행되며 현재 view의 요청을 지연시키고 file/closure 메모리를 보유한다.
- Impact: 빠른 탭/보기 churn에서 queue와 stale decode work가 누적되어 썸네일 지연, worker/IPC 낭비, 메모리 압박이 발생한다. active=4라는 수치만으로 이 backlog를 보호하지 못한다.
- Suggested Fix: semaphore에 owner-scoped cancel/dispose와 bounded queue를 도입하고 Gallery/Preview `onDestroy`에서 queued entry 제거, generation invalidation, stale callback suppression을 수행한다. queue admission 실패는 UI에서 조용히 재시도하지 말고 관측 가능한 상태로 처리한다.
- Re-audit Method: decode barrier를 걸고 Gallery/Preview를 수백 회 mount/unmount한 뒤 global active≤4, queued bounded/0, destroy된 owner의 `get_thumbnail` 호출·state commit 0인지 확인한다.
- Owner: Coder
- Confidence: High
- Notes: probe는 semaphore 모듈의 queue bound 부재를 순수 메모리에서 재현했으며 Svelte runtime은 실행하지 않았다.

### [A05-F005] Scan 취소가 파일 hash/Levenshtein 내부까지 전파되지 않아 대형 입력에서 worker가 장시간 계속 실행됨

- Pass: Debug / Engineering Quality
- Pattern: `DBG-002` — 복잡 상태/CPU 작업의 결정적 취소 표면
- Area: scanner hash loop, similarity DP loop, scan worker lifetime
- Severity: Major
- Status: Needs Fix
- Summary: scanId 취소 확인은 path 수집, 각 파일 처리 시작, 각 candidate pair 시작과 일부 phase 경계에만 있다. 한 파일의 전체 streaming hash와 한 Levenshtein DP 계산은 취소 predicate를 받지 않으므로 NAS/대형 파일 또는 긴 이름 입력에서는 cancel_scan 이후 현재 연산이 끝날 때까지 `spawn_blocking` worker가 계속 CPU/I/O를 사용한다.
- Evidence:
  - `src-tauri/src/engine/scanner.rs:93~117`의 `compute_hashes`는 1MiB read loop에 scan cancellation 인자를 받지 않는다.
  - `scanner.rs:281~321`은 `par_iter` callback 진입 전에만 `is_scan_cancelled_for`를 확인하고, 이후 `build_entry → compute_hashes` 전체를 실행한다.
  - `src-tauri/src/engine/similarity.rs:85~133`의 `levenshtein_bounded` DP row/byte loop에는 `should_cancel` 확인이 없고, `:285~303`의 predicate 확인은 pair 시작 시점이다.
  - `src-tauri/src/main.rs:773~789`은 전체 scan을 `spawn_blocking`으로 기다리지만 cancel 명령은 별도 flag만 세우며 worker 완료를 강제하지 않는다.
- Expected Basis: `spec.md:130~132,140~141`의 Rayon 내부 scanId 확인·조기 반환 및 최신 `spec.md:1083`의 keyboard cancel 관측 목표; `LESSONS_LEARNED.md:30~34`의 hash loop cancellation 교훈.
- Expected: 취소 신호가 streaming chunk/DP row 같은 bounded 간격으로 확인되고 해당 scan worker가 조기에 종료되어 다른 탭 작업을 막지 않아야 한다.
- Actual: 현재 파일 hash/DP 계산이 끝날 때까지 취소가 지연될 수 있으며 view는 먼저 finish되어 backend worker와 분리된다.
- Impact: 큰 파일·느린 NAS에서 취소 지연, CPU/디스크 점유, 후속 scan의 blocking-pool 경쟁이 발생한다. tab switch/close 뒤에도 ghost scan이 남을 수 있다.
- Suggested Fix: `compute_hashes`와 `levenshtein_bounded`에 cancellation closure/token을 전달하고 read chunk/DP row마다 확인한다. ScanView는 cancel ack/worker terminal을 owner lifecycle로 추적해 view teardown 뒤에도 결과 commit을 금지한다.
- Re-audit Method: 대형 파일/느린 reader와 adversarial long-name fixture에서 cancel을 연속 주입하고 cancel signal부터 worker 종료까지 latency, 다른 scan 독립성, late result 폐기를 기록한다.
- Owner: Coder / Architect
- Confidence: High
- Notes: 실제 파일 fixture와 runtime latency는 요청에 따라 측정하지 않았다. defect는 정적 call path에서 확인된다.

### [A05-F006] ScanView의 prepare/cancel 실패 및 destroy-during-prepare 경로가 상태·worker cleanup을 보장하지 않음

- Pass: Debug / Engineering Quality
- Pattern: `DBG-002` — async lifecycle의 모든 await 이후 상태 검증
- Area: ScanView run lifecycle, IPC error handling, teardown
- Severity: Major
- Status: Needs Fix
- Summary: ScanView는 UI state/listener/timer를 먼저 running으로 바꾼 뒤 `prepare_scan`을 try 밖에서 await한다. prepare 또는 cancel IPC가 reject하면 finish/cleanup이 실행되지 않는다. 또한 prepare await 뒤에는 disposed/activeRun 재검사가 없어 component가 destroy된 뒤에도 `scan_path`를 호출할 수 있고, teardown effect에는 소스 내 선언되지 않은 listener 식별자가 남아 있다.
- Evidence:
  - `src/components/ScanView.svelte:438~463`에서 run state와 interval을 설정한다.
  - `ScanView.svelte:501~509`은 pre-await check 후 `await cmd("prepare_scan")`를 try 밖에서 수행하고, prepare 완료 직후 disposed/activeRun check 없이 `scan_path`를 호출한다.
  - `ScanView.svelte:550~555`의 `cancelScan`도 `await cmd("cancel_scan")`가 reject되면 `finishScan`까지 도달하지 않는다.
  - `ScanView.svelte:558~566`의 `onDestroy`는 cancel을 fire-and-forget하지만 run을 invalidate/clear하지 않는다.
  - `ScanView.svelte:970~977` teardown은 `unlistenProgress`와 `unlistenGrouping`을 호출하지만 파일 전체에 해당 변수 선언이 없다(`scanListeners`만 `:408~448`에 존재). teardown 평가 시 ReferenceError가 발생할 수 있다.
- Expected Basis: `spec.md:140~143`의 scan state transition, 최신 `spec.md:1043,1059~1062`의 이전 작업 cancel·late result 폐기 및 lifecycle terminal 계약; `designs.md:67,80~81`의 cancel/close 동작.
- Expected: prepare/cancel reject, component destroy, await race 모두 상태를 terminal/error로 정리하고 backend 호출·listener·timer를 소유 generation에 맞게 폐기해야 한다.
- Actual: prepare/cancel reject 시 `isScanning`, `activeRunId`, listener/timer가 남을 수 있고, destroy 중 prepare resolve는 stale `scan_path`를 실행할 수 있으며 teardown identifier 오류가 cleanup을 중단할 수 있다.
- Impact: 스캔 overlay가 영구 running으로 남거나 unhandled rejection이 발생하고, 닫힌/전환된 pane 뒤에서 scan worker가 계속 실행될 수 있다.
- Suggested Fix: prepare부터 scan까지 하나의 try/catch/finally로 묶고 모든 await 뒤 disposed/run generation을 검사한다. cancel reject는 명시적 error/failed 상태로 마무리하되 close 정책과 조정한다. obsolete `unlisten*` 호출을 제거하고 실제 `scanListeners.dispose()`만 단일 teardown 경로로 사용한다.
- Re-audit Method: prepare reject, cancel reject, prepare 중 destroy, scan_path resolve 후 destroy를 각각 주입하여 state/interval/listener/IPC call을 snapshot하고 unhandled rejection과 stale result가 없는지 확인한다.
- Owner: Coder
- Confidence: High
- Notes: 변수 선언 부재는 정적 소스 사실이며 build는 실행하지 않았다.

### [A05-F007] Search 작업은 inactive-tab close/unmount에서 취소되지 않고, 시작 직후 cancel도 backend reset에 의해 소실될 수 있음

- Pass: Debug / Engineering Quality
- Pattern: `DBG-002` — owner-scoped search cancellation과 결과 수명
- Area: FilePane search lifetime, inactive tab close, backend cancel race
- Severity: Major
- Status: Needs Fix
- Summary: 검색 취소 listener는 mounted active FilePane에만 존재하고 search 작업 자체는 pane job registry에 등록되지 않는다. TabGroup은 active tab만 FilePane을 렌더링하므로 검색 중 Tab A에서 Tab B로 전환하면 A의 component가 destroy되지만 backend search는 계속된다. 이후 inactive Tab A를 닫아도 A listener가 없으므로 cancel_search가 발행되지 않는다. 더구나 backend `search_files`는 worker 시작 직전 취소 집합을 reset해 즉시 cancel 신호를 지울 수 있다.
- Evidence:
  - `src/components/TabGroup.svelte:117~249`는 `activeTab`의 양쪽 pane만 mount한다.
  - `src/components/FilePane.svelte:184~207`의 per-instance `mdi-tab-closing` listener만 `cancel_search`를 호출하며, cleanup은 session 저장뿐이고 unmount cancel이 없다.
  - `src/App.svelte:256~262`에서 `mdi-tab-closing`은 file/archive `cancelTabJobsAndWait` 뒤에 dispatch된다. 닫는 tab이 inactive이면 그 tab FilePane listener는 이미 없다.
  - `src-tauri/src/main.rs:390~446`의 `search_files`는 제한 없는 `spawn_blocking` worker를 시작하며, `:406`에서 `reset_search_cancel(&criteria.search_id)`를 호출한다. cancel이 이 reset보다 먼저 도착하면 취소가 사라진다.
  - `FilePane.svelte:957~964`의 `cancelAdvancedSearch`도 cancel IPC reject 시 `searchRunning=false`까지 도달하지 않는다.
- Expected Basis: `spec.md:1043`의 list/search/scan/properties owner ID 및 close/전환 시 cancel, `spec.md:168~169`의 search ID별 cancel, `BUILD_GUIDE.md:158,213~218`의 inactive/late query 결과 격리 계약.
- Expected: search ID가 tab lifecycle store에서 추적되고 tab close/unmount가 mounted 여부와 무관하게 backend cancel을 발행해야 하며, cancel-before-start도 worker reset에 의해 되살아나지 않아야 한다.
- Actual: inactive/closed tab 검색이 completion까지 계속되고, 즉시 cancel 경합에서는 backend가 취소 flag를 reset한 뒤 worker를 실행할 수 있다. UI는 결과를 버리더라도 backend resource는 회수하지 않는다.
- Impact: 느린/대규모 검색이 닫힌 탭 뒤에서 CPU·filesystem·blocking worker를 점유하고, 반복 tab churn에서 검색 work가 누적된다.
- Suggested Fix: App-level search owner registry를 두고 `tabId → active search IDs`를 lifecycle close coordinator가 직접 cancel하도록 한다. backend는 start/reset/accept-cancel을 하나의 atomic state transition으로 만들고 이미 cancelled인 ID를 reset하지 않거나 generation token을 사용한다. cancel reject도 bounded error state로 정리한다.
- Re-audit Method: active Tab A에서 search를 시작하고 Tab B로 전환한 뒤 A를 닫는 시나리오, cancel이 backend reset 전/후 도착하는 시나리오를 각각 실행해 worker 종료·progress terminal·late result 폐기를 확인한다.
- Owner: Coder / Architect
- Confidence: High
- Notes: backend worker runtime은 실행하지 않았으나 mount topology와 call order가 결함을 직접 증명한다.

### [A05-F008] 검색 session store의 closed-tab tombstone가 무기한 누적됨

- Pass: Debug / Engineering Quality
- Pattern: `DBG-002` — bounded state와 late promise 방지
- Area: search session store memory lifetime
- Severity: Minor
- Status: Needs Fix
- Summary: `createSearchSessionStore`는 닫힌 탭 ID를 `closedTabs` Set에 영구 보존한다. `sessions` 항목은 삭제되지만 tombstone에는 TTL·상한·prune가 없어 앱 수명 동안 닫은 탭 수에 비례해 메모리가 증가한다.
- Evidence:
  - `src/lib/search-session-store.js:3~5`에서 `sessions`와 `closedTabs`를 생성한다.
  - `:15~19`의 `closeTab`은 `closedTabs.add(tabId)` 후 session만 삭제한다.
  - `:10~12`의 `save`는 tombstone을 검사하지만 이를 제거하거나 만료시키는 경로가 파일 어디에도 없다.
- Expected Basis: 최신 `spec.md:1059~1061`의 bounded observable state 원칙과 이번 A05 범위의 no-unbounded-state 요구.
- Expected: late save를 막는 tombstone도 bounded TTL/LRU 또는 tab lifecycle generation으로 유지되어 총량이 제한되어야 한다.
- Actual: 탭을 계속 생성·종료할수록 `closedTabs`가 계속 커진다.
- Impact: 장시간 사용/자동화에서 작은 ID 문자열과 Set 노드가 누적되어 불필요한 메모리 유지가 발생한다.
- Suggested Fix: Set 대신 bounded generation ledger를 사용하거나 최근 N개/TTL tombstone만 유지하고, 재사용 불가능한 tab ID 정책을 lifecycle store와 연결한다.
- Re-audit Method: 10,000회 synthetic tab close 후 store state가 고정 상한을 지키고, 늦은 save가 닫힌 tab에 재삽입되지 않는지 검증한다.
- Owner: Coder
- Confidence: High
- Notes: store의 내부 Set 크기를 노출하는 테스트는 없으므로 runtime probe는 실행하지 않았다.

## 7. Uncertainties and Clarifications Needed

- `tests/performance-budget.test.mjs:7~41`은 `computeVirtualGalleryWindow`/`nextVirtualIndex` 순수 함수와 100k 숫자 계산만 검사한다. 실제 Svelte DOM, `displayFiles` 정렬/복사, ScanView group materialization, browser frame p95/long task는 검사하지 않는다.
- `tests/browser/GalleryHarness.svelte:9~63`은 두 개의 100k GalleryView를 만들고 2초 동안 평균 FPS·heap·전체 DOM 개수 문자열을 출력하지만, 현재 실행하지 않았고 최신 스펙의 p95 frame 18.2ms/long-task 0 조건을 직접 판정하지 않는다. `ScanView`와 `FilePane`는 harness에 없다.
- `scripts/check-bundle-budget.mjs`는 기존 `dist/assets`가 있어야 하는 gzip 산출물 검사이며 scanner/runtime performance 증거가 아니다. 이번 감사에서는 실행하지 않았다.
- `IMPLEMENTATION_SUMMARY.md`와 최신 `spec.md`에는 과거 100k full-content scan 및 UI/E2E 통과 주장이 있으나 해당 artifact와 원본 감사보고서는 지시상 읽지 않았으므로 A05 runtime PASS 근거로 사용하지 않았다.
- scanner의 candidate pair 상한 1,000,000, token 빈도 512, cache compressed/decoded/directory cap, backend thumbnail input/cache cap 및 frontend 4-way decode는 소스상 확인했다. 실제 throughput·peak RSS·NAS 지연은 미측정이다.

## 8. Perspective Decision

`HOLD` — A05 범위에서 close ack/late admission/backend concurrency cap/thumbnail queue/scan-search cancellation에 Major 결함이 확인되었고, 실제 성능·메모리·renderer runtime gate는 재측정하지 않았다. 위 finding을 해소하고 cancel/close churn, 9+ backend job admission, thumbnail unmount, 100k renderer 및 scan benchmark를 재감사해야 A05의 성능·동시성 판단을 갱신할 수 있다.

## 9. Coder Handoff

`C:\LocalDev\rust\MDI_Cleaner\docs\multi_audit\2\sub_audit_05_performance.md`를 먼저 읽고, 각 A05 finding을 현재 `spec.md`·`designs.md`와 실제 코드에 대조하여 검증한 뒤 우선순위대로 수정하세요. 계약 변경이 필요하면 관련 문서를 먼저 갱신하고, 수정 후 cancel/close/search/thumbnail concurrency와 100k performance 재검증 증거를 기록하세요.
