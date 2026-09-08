# Sub Audit Report

## 1. Audit Metadata

- Audit Turn: `2`
- Perspective: `A04 Interaction / UI·UX / keyboard / accessibility`
- User Goal: `$multi-audit 전체 기능 검사`; 모든 화면과 파일 선택·단축키·포커스·DnD·검색·탭·다국어·접근성의 상호작용 계약을 독립 점검
- Audit Basis: `Standard-backed`
- Standard Path: `C:\LocalDev\rust\MDI_Cleaner\AI_AUDIT_DOC_STANDARD.md`
- Additional Contract: `C:\Users\temp\.codex\skills\multi-audit\references\report-contract.md`
- Project Revision: `37b2a7d77f82ef49dc970e704d56c5174b7802d7`
- Audit Date: `2026-09-08` (Asia/Seoul)

판정은 이 보고서의 상호작용 관점과 아래에 적은 정적·헤드리스 증거에만 유효하다. 구현자를 평가하지 않고, 문서에 없는 제품 요구를 새로 만들지 않았다. 실제 Tauri WebView, Windows UIA, 마우스/키보드 장치, 스크린리더를 실행할 수 없으므로 해당 부분은 완료로 처리하지 않았다.

## 2. Assigned Scope

- `App.svelte`: active pane, tab lifecycle, session restore, view settings, resizer, global shortcuts
- `TabGroup.svelte`: tablist/tab/tabpanel, close/add/navigation, dual-pane focus and resizer
- `FilePane.svelte`: list, breadcrumb, selection, checkbox, inline edit, CRUD, search, DnD, preview mount, command routing
- `ScanView.svelte`: scan overlay, result/group list, exact auto-selection, delete/copy/move, filters, virtual focus, command routing
- `GalleryView.svelte`: icon/grid virtualization, thumbnail queue, click/keyboard selection, checkbox, DnD hand-off
- `FolderTree.svelte`: standard/session roots, Quick access, tree keyboard/focus, context menu, DnD, grant/revoke
- `MenuBar.svelte`, `Ribbon.svelte`, `ContextMenu.svelte`, `StatusBar.svelte`, `ToastContainer.svelte`
- `ConfirmDialog.svelte`, `ConflictDialog.svelte`, `PropertiesDialog.svelte`, `PreviewPane.svelte`, `FileOpProgress.svelte`, `modal-focus.js`
- Interaction libraries: `selection-model.js`, `virtual-keyboard.js`, `shortcut-policy.js`, `command-router.js`, `drop-operation.js`, `tab-close-coordinator.js`, `tab-close-transaction.js`, `search-session-store.js`, `request-generation.js`, `i18n.svelte.js`
- Related product contracts: `spec.md`, `designs.md`, `IMPLEMENTATION_SUMMARY.md`, `DESIGN_DECISIONS.md`, `BUILD_GUIDE.md`, `package.json`
- Tests: `tests/*.test.mjs` and source-level test assertions relevant to interaction, virtual lists, locale, lifecycle, and request generations

## 3. Excluded and Uninspected Scope

- 네이티브 UI 실행, Tauri 창, Windows UIA, 실제 파일/드라이브/NAS, 실제 마우스·키보드 입력, 스크린리더 및 브라우저 DevTools E2E: 사용자 지시로 실행 금지
- `src-tauri`의 파일/경로/보안 구현 자체: UI에서 호출되는 계약과 오류·진행 payload가 상호작용에 미치는 부분만 확인
- `node_modules`, `dist`, `target`, 생성·벤더 파일: 제품 UI 소유 코드가 아니므로 제외
- 다른 감사 보고서, 부모 결론, `docs/multi_audit/2`의 다른 `sub_audit_*` 파일: 독립성 유지를 위해 읽지 않음
- 실제 runtime에서의 CSS 픽셀 배치, 색상 대비 측정, hover hit-test, focus convergence, screen-reader announcement: 정적 evidence만 확보되어 `Not Covered`로 남김

## 4. Evidence Examined

### 문서 및 코드

- `AGENTS.md`의 D3D 문서·감사·쓰기 경계
- `AI_AUDIT_DOC_STANDARD.md` Sections 2–21 및 `multi-audit` report contract
- `spec.md`의 Explorer Baseline Matrix(953–965), PaneViewSettings(805–813), 접근성·lifecycle 계약(1042–1069)
- `designs.md`의 UI 구조(1–7), 접근성 보정(280–336, 412–440)
- 위 Assigned Scope의 모든 UI 컴포넌트와 interaction library

### 실행 및 probe

- `npm.cmd test`: 샌드박스에서 Node test worker `spawn EPERM`으로 8개 파일이 시작되지 않음. 동일한 메인 명령을 승인된 실행 환경에서 재실행하여 `55/55 pass, 0 fail`.
- `npm.cmd run build`: Vite production build 성공 (`163 modules transformed`).
- Node in-memory probe: 선언되지 않은 `unlistenProgress?.()`가 `ReferenceError`를 내는지 확인.
- Node in-memory breadcrumb probe: `\\server\\share\\folder`가 현재 알고리즘에서 `server`, `server\\share`, `server\\share\\folder`로 변환되는지 확인.
- 기존 순수 테스트 evidence: selection model, shortcut guard, command router, DnD modifier, exact-selection, request generation, search isolation, tab-close coordinator, virtual keyboard, five locale key parity, 100k virtualization.

## 5. Functional Coverage Matrix

`Covered`는 코드와 관련 테스트/순수 probe가 있다는 뜻이며 실제 GUI 성공을 뜻하지 않는다.

| 기능·화면 / 핵심 질문 | Evidence | Coverage | 남은 확인 |
| --- | --- | --- | --- |
| FilePane click/Ctrl/Shift/checkbox/keyboard 선택 | `FilePane.svelte:565–580, 1770–1860`; `selection-model.js`; `interaction-policy.test.mjs` | Covered (정적·순수) | 실제 WebView checkbox/포커스 이벤트 |
| FilePane breadcrumb/history/search source | `FilePane.svelte:480–546, 1520–1523, 1699–1717`; `project-contracts.test.mjs` | Partially Covered | 실제 invalid/UNC/NAS 경로와 결과 탭 조작 |
| ScanView 그룹·exact 자동 선택·삭제·반대 패널 작업 | `ScanView.svelte:580–635, 680–884, 1150–1238`; `exact-selection.test.mjs` | Covered (정적·순수) | 실제 스캔 overlay와 작업 중 입력 |
| Gallery/icon view/thumbnail/virtual keyboard | `GalleryView.svelte:118–224`; `virtual-gallery.js`; `performance-budget.test.mjs` | Covered (정적·순수) | 실제 grid column/focus/Shift 입력 |
| FolderTree/Quick access/grant/revoke/tree DnD | `FolderTree.svelte:266–335, 609–662`; `destructive-ui.test.mjs` | Partially Covered | 실제 tree roving focus와 picker/NAS |
| Preview/Properties/Confirm/Conflict modal | `PreviewPane.svelte`, `PropertiesDialog.svelte`, `ConfirmDialog.svelte`, `ConflictDialog.svelte`, `modal-focus.js` | Partially Covered | 실제 focus trap/복원·동시 모달 |
| FileOpProgress/scan progress/live status | `FileOpProgress.svelte:97–171`; `ScanView.svelte:983–1037`; `StatusBar.svelte:11–20` | Partially Covered | 실제 assistive-tech announcement 및 overlay 입력 차단 |
| Tab/Ribbon/Menu/command router | `App.svelte:229–297`; `TabGroup.svelte:48–113`; `Ribbon.svelte`; `ContextMenu.svelte`; `command-router.test.mjs` | Partially Covered | 실제 click/keyboard owner generation/UIA tab semantics |
| DnD modifier/source/hover | `drop-operation.js`; `FilePane.svelte:630–859`; `FolderTree.svelte:490–590`; `file-operation-policy.test.mjs`, `project-contracts.test.mjs` | Covered (정적·순수) | 실제 cross-pane pointer hit-test 및 modifier timing |
| tab close/reopen/session/view-setting isolation | `App.svelte:36–165, 256–274, 370–465`; `tab-close-coordinator.js`; `interaction-policy.test.mjs` | Partially Covered | 실제 WebView remount/focus convergence; scan/archive remount cases |
| 5 locale dictionary and UI strings | `i18n.svelte.js`; `project-contracts.test.mjs` | Covered (키 집합) | 실제 5개 locale 화면과 backend/result error 문구 |

## 6. Findings

### [A04-F001] ScanView 언마운트 cleanup이 선언되지 않은 식별자를 호출함

- Pass: `Debug / Engineering Quality`
- Pattern: `DBG-001` startup/lifecycle chain; component teardown integrity
- Area: ScanView 수명주기, tab/view 전환, listener cleanup
- Severity: `Major`
- Status: `Confirmed — Needs Fix`
- Summary: ScanView cleanup effect가 어디에도 선언·할당되지 않은 `unlistenProgress`와 `unlistenGrouping`을 optional call한다.
- Evidence (line + trigger): `src/components/ScanView.svelte:408`에는 `scanListeners`만 선언되어 있고 `unlistenProgress`/`unlistenGrouping` 선언은 파일 전체에 없다(`rg -n` 결과). `src/components/ScanView.svelte:970–977`의 effect cleanup은 `unlistenProgress?.()`와 `unlistenGrouping?.()`을 실행한다. 탭 전환, 파일 뷰 복귀, 탭 닫기처럼 ScanView가 unmount되는 입력이 trigger다. Node probe에서 같은 표현식은 `ReferenceError: unlistenProgress is not defined`를 재현했다.
- Expected Basis: `designs.md:419,421`, `spec.md:1059–1063`, `AI_AUDIT_DOC_STANDARD.md:11`의 lifecycle/async 결과 cleanup 불변조건. 선언된 `scanListeners` 그룹 하나로 등록·해제를 완료하고 unmount에서 예외가 없어야 한다.
- Actual: unmount cleanup 중 ReferenceError가 발생한다. 별도의 `onDestroy`가 일부 취소를 수행하더라도 cleanup 자체가 예외를 내므로 실행 순서·후속 cleanup·콘솔 오류가 보장되지 않는다.
- Impact: 탭 왕복·스캔 뷰 종료 시 listener/상태 정리가 실패할 수 있고, focus restore와 늦은 scan 결과 폐기 증거를 신뢰할 수 없다. 이 오류는 실제 화면에서만 재현되는 문제가 아니라 정적 호출 경로상 unconditional이다.
- Suggested Fix: 선언되지 않은 두 호출을 제거하고 `scanListeners?.dispose()`를 단일 cleanup API로 사용하거나, 실제 listener disposer를 `createAsyncListenerGroup`에만 등록해 teardown을 한 곳으로 통합한다. cleanup 예외를 실패시키는 회귀 테스트를 추가한다.
- Re-audit Method: ScanView mount→auto scan→Tab B 전환→A 복귀→close를 실제/헤드리스 harness에서 반복하고 console error, active listener 수, `activeRunId`, parent session을 기록한다. `rg`로 미선언 disposer가 남지 않았는지 확인한다.
- Owner: Coder
- Confidence: High
- Notes: GUI를 실행하지 않았으므로 WebView가 이 오류를 어떤 순서로 표면화하는지는 미검증이나 JS 식별자 해석 자체는 probe로 확인했다.

### [A04-F002] archive job이 ScanView 재마운트 시 file cancel 경로로 오인됨

- Pass: `Debug / Engineering Quality`
- Pattern: `DBG-001` async job lifecycle; `TEST-001` missing remount regression
- Area: FileOpProgress, tab/view remount, archive cancel routing
- Severity: `Major`
- Status: `Confirmed — Needs Fix`
- Summary: ScanView는 활성 job의 종류를 판별하지 않고 모든 job ID를 `fileOpJobId`로 전달한다. archive job 중 ScanView가 mount되면 Cancel이 `cancel_file_op`를 호출한다.
- Evidence (line + trigger): `src/components/ScanView.svelte:74–79`는 `paneJobRegistry.active(${tabId}:${side})` 결과를 `fileOpJobId`에만 넣고 `fileOpVisible=true`로 만든다. 반면 FilePane은 `src/components/FilePane.svelte:143–146`에서 `archive-`/`extract-` prefix를 구분한다. `src/components/FileOpProgress.svelte:25–45`는 받은 ID를 subscribe하고 `:52–63`에서 `archiveJobId`가 비어 있으면 `cmd("cancel_file_op", { jobId: fileOpJobId })`를 호출한다. Trigger는 FilePane에서 `doCompress`/`doExtract`가 실행 중일 때 overlay를 우회해 scan view를 열거나 view를 재마운트한 뒤 ScanView의 취소 버튼을 누르는 경우다(`FilePane.svelte:1327–1372`, `TabGroup.svelte:136–150`).
- Expected Basis: `spec.md:681–688, 831–846, 1059–1062`, `designs.md:270–284,421`의 archive `jobId → archive-progress → cancel_archive_job(jobId)`와 type-preserving lifecycle 계약.
- Actual: ScanView에서 archive job을 file job으로 소비하여 `cancel_file_op`가 전송된다. archive backend의 취소 API는 `cancel_archive_job`이어야 하므로 취소가 실패하거나 archive 작업이 계속될 수 있다.
- Impact: 사용자가 취소했다고 믿는 archive가 계속 실행되고, 진행 UI와 실제 작업 상태가 분리된다. 탭/view 전환 뒤 재시도·탭 닫기에서 job ownership과 리소스가 꼬일 수 있다.
- Suggested Fix: lifecycle snapshot의 `type`을 ScanView와 FileOpProgress에 전달하고 `archive`/`file` ID를 별도 prop으로 유지한다. prefix 추론 대신 registry snapshot type을 canonical로 삼고, archive→ScanView remount 중 취소 회귀 테스트를 추가한다.
- Re-audit Method: 동일 owner에서 `compress_files` 또는 `extract_zip`를 시작한 뒤 scan view를 mount하고 Cancel을 누른다. 호출 command가 정확히 `cancel_archive_job(jobId)`인지, registry terminal이 `cancelled`인지, archive progress가 멎는지 확인한다. file job도 같은 matrix로 대조한다.
- Owner: Coder
- Confidence: High
- Notes: 실제 archive→ScanView 입력은 GUI 금지로 실행하지 않았지만 두 컴포넌트의 prop/command 분기만으로 재현 경로가 닫힌다.

### [A04-F003] 탭 전환 중 스캔이 stale `isScanning` 상태로 복귀함

- Pass: `Debug / Engineering Quality`
- Pattern: `DBG-001` lifecycle chain; async run ownership
- Area: ScanView session hydration, tab isolation, scan cancel/restart
- Severity: `Major`
- Status: `Confirmed — Needs Fix`
- Summary: 진행 중 ScanView를 다른 탭으로 떠났다가 돌아오면 backend run은 unmount에서 취소되지만 parent session은 `isScanning=true`/`scanAttempted=true`로 저장되어 새 ScanView가 실행 없는 진행 overlay를 복원한다.
- Evidence (line + trigger): `src/components/ScanView.svelte:414–435`의 `persistSession`은 `isScanning`과 `scanAttempted`를 저장한다. unmount cleanup `:970–977`가 다시 `persistSession()`을 호출하고 `:558–565`의 `onDestroy`는 현재 `activeRunId`를 fire-and-forget cancel한다. 새 mount의 hydration `:100–124`는 이 두 상태를 복원하지만 `activeRunId`는 `:410`의 초기값 `""`이다. 자동 시작 조건 `:961–967`는 `scanPath && !scanAttempted && !isScanning`일 때만 실행되므로 재시작하지 않는다. 결과적으로 `:983–1037` overlay가 stale progress로 남으며, 새 instance의 Cancel은 `activeRunId`가 비어 있어 backend run과 연결되지 않는다.
- Expected Basis: `spec.md:24–50, 134–143, 897`, `designs.md:74–84,118–120,421`의 tab/side/run 격리와 view remount 시 snapshot replay 계약. 진행 중 run은 재개할 수 없으면 명시적으로 Idle/Cancelled로 복원해야 한다.
- Actual: 탭 왕복은 실행 중인 scan의 결과·run owner를 재연결하지 못하고 stale scanning UI를 보여준다. Cancel 버튼은 local state만 종료할 수 있고 완료 결과는 새 view로 전달되지 않는다.
- Impact: 사용자에게 스캔이 진행 중이라는 오해를 주며, ScanView가 멈춘 것처럼 보인다. 다른 탭의 독립성은 유지되지만 해당 탭 작업의 취소/재시작/결과 보장이 깨진다.
- Suggested Fix: scan도 app-lifetime registry에 run snapshot/terminal을 등록하고 remount 시 재연결하거나, onDestroy/parent snapshot에서 진행 중 상태를 `cancelled`/`idle`로 원자 전환한 뒤 재진입 시 새 run을 시작한다. `scanAttempted`만으로 재시작을 금지하지 않는다.
- Re-audit Method: A left scan을 `isScanning=true`로 만든 뒤 B로 전환, A로 복귀하고 10초 bounded wait 동안 run ID·progress·overlay·Cancel command를 기록한다. 결과/취소/재스캔 세 경로에서 stale overlay와 늦은 result가 없어야 한다.
- Owner: Coder
- Confidence: High (control-flow); runtime timing not executed
- Notes: 새 instance의 Cancel이 `finishScan("")`로 local state를 끌 수는 있으나 backend run과 연결되지 않으므로 정상 복원으로 보지 않았다.

### [A04-F004] Scan cancel/prepare 실패가 진행 overlay를 fail-closed하지 않음

- Pass: `Debug / Engineering Quality`
- Pattern: `DBG-001` failure path; `TEST-001` missing cancel rejection regression
- Area: scan start/cancel error handling
- Severity: `Major`
- Status: `Confirmed — Needs Fix`
- Summary: `cancel_scan` 또는 그 앞의 `prepare_scan` invoke가 reject되면 예외가 사용자 경로에서 처리되지 않아 `isScanning`과 `activeRunId`가 남는다.
- Evidence (line + trigger): `src/components/ScanView.svelte:506–507`의 `await cmd("prepare_scan")`는 try 밖이다. `:550–555`의 `cancelScan`도 `await cmd("cancel_scan", ...)`가 `try/catch` 없이 `finishScan`보다 먼저 실행된다. Trigger는 backend cancel reject/IPC 오류/timeout injection이다. 이때 `startScan()`은 자동 effect `:961–967`에서 await 없이 호출되고, `cancelScan`은 DOM onclick에서 반환 promise가 소비되지 않는다.
- Expected Basis: `spec.md:131–143, 1059–1063`, `designs.md:299–301`의 ID-scoped cancel과 명시적 오류/취소 상태 표시. cancel reject는 작업 상태를 숨기지 않고 actionable error와 재시도/유지 정책을 제공해야 한다.
- Actual: `prepare_scan` 실패는 이미 `isScanning=true`인 상태에서 finish 없이 reject한다. cancel 실패는 `finishScan`/toast에 도달하지 않아 overlay가 계속 scanning이며 unhandled rejection 경로가 생긴다.
- Impact: 사용자가 취소를 눌러도 진행 UI가 잠기고 실제 run 상태를 알 수 없다. 이후 tab close/remount가 stale run을 남길 수 있다.
- Suggested Fix: start/cancel 전체를 bounded error handler로 감싸고 `cancel_failed` 또는 `error` terminal을 parent session과 UI live message에 기록한다. 실패 시 operation을 유지하면서 재시도할지, backend cancel을 재확인할지 명시하고 promise rejection을 삼킨 채 성공 toast를 내지 않는다.
- Re-audit Method: `cancel_scan` reject와 `prepare_scan` reject를 deterministic stub으로 주입해 overlay, toast/live status, `activeRunId`, parent session이 1회 내 수렴하는지 확인한다. 동일 케이스를 정상 cancel과 비교한다.
- Owner: Coder
- Confidence: High

### [A04-F005] 파일 작업 overlay가 keyboard mutation을 차단하지 않아 작업 중 삭제·편집이 가능함

- Pass: `Debug / Engineering Quality` (interaction safety cross-check)
- Pattern: `UI-SAFETY-001` overlay/shortcut gating; `DBG-001` job lifecycle
- Area: FileOpProgress, FilePane/ScanView global keydown, destructive CRUD
- Severity: `Major`
- Status: `Confirmed — Needs Fix`
- Summary: copy/move/archive 진행 overlay는 시각적으로 현재 패널을 덮지만 `aria-modal`이 아니고 shortcut guard가 이를 인식하지 않는다. 특히 Delete는 pane job registry를 거치지 않아 같은 pane에서 concurrent mutation이 가능하다.
- Evidence (line + trigger): `src/components/FileOpProgress.svelte:97–171`의 overlay는 `aria-busy`와 `role=status`만 있고 `aria-modal="true"`, focus trap, keydown guard가 없다. `src/lib/command-router.js:40–42`의 `isModalShortcutSuspended`는 `[aria-modal="true"]`만 검색한다. 따라서 진행 중 row/Ribbon button에 focus한 뒤 `src/components/FilePane.svelte:1407–1447`의 global handler가 `Delete`, `F2`, `F5`, `Ctrl+V` 등을 그대로 실행한다. `doDeleteRequest`/`doDeleteConfirmed`(`FilePane.svelte:1195–1237`)는 `beginPaneJob`를 사용하지 않는다. 같은 현상이 ScanView `:891–912`에도 적용된다.
- Expected Basis: `spec.md:1059–1062`, `designs.md:289–301,421`의 owner/job lifecycle, current-pane progress/cancel UX 및 same-owner concurrent operation 제한. 반대 패널만 계속 조작 가능해야 하며 진행 중 current owner의 파괴적 mutation은 별도 정책 없이 실행되면 안 된다.
- Actual: overlay가 보이는 동안 keyboard event target이 editable/modal이 아니면 FilePane/ScanView handler가 실행되고, Delete는 확인 dialog 후 별도 IPC를 보낸다. progress job과 delete/rename의 상호 배타성·identity ordering이 없다.
- Impact: 진행 중인 copy/move/archive와 삭제·이름 변경·새로고침이 경합해 원본/대상 목록과 작업 결과가 어긋날 수 있다. 사용자가 overlay가 작업을 막는다고 오해할 수 있어 파괴적 상호작용 safety gate가 약하다.
- Suggested Fix: current-pane progress를 명시적 operation state로 shortcut/mutation guard에 포함하고 Cancel만 허용한다. 또는 모든 file mutation을 `paneJobRegistry` owner/job contract에 넣어 concurrent deletion도 거부한다. overlay focus semantics와 반대 패널 예외를 문서화한다.
- Re-audit Method: copy/move/archive를 지연시키고 current pane에서 Delete/F2/Ctrl+V/F5/Alt+Enter를 각각 발행한다. command invocation 수, dialog 노출, registry owner 수, 반대 패널 동작을 기록해 current pane mutation이 0인지 확인한다.
- Owner: Coder / Architect
- Confidence: High
- Notes: 실제 pointer overlay hit-test는 실행하지 않았지만 keyboard handler는 window-level이고 `aria-modal` selector 부재는 정적 사실이다.

### [A04-F006] 명세상 금지된 `Shift+Delete`가 일반 휴지통 삭제로 실행됨

- Pass: `Implementation Compliance`
- Pattern: `IMP-001` contract/UI action alignment; `UI-SAFETY-002` destructive modifier guard
- Area: FilePane/ScanView Delete shortcut, explicit non-goal
- Severity: `Major`
- Status: `Confirmed — Needs Fix`
- Summary: 제품 계약은 `Shift+Delete`를 제공하지 않는다고 명시하지만 두 UI의 handler가 modifier를 검사하지 않고 모든 `Delete`를 삭제 confirmation으로 보낸다.
- Evidence (line + trigger): `spec.md:953–964`에서 `Shift+Delete`와 휴지통 우회 삭제는 Explicit Non-goal이다. `src/components/FilePane.svelte:1430–1442`는 `e.key === "Delete"`만 검사하여 `doDeleteRequest()`를 호출한다. `src/components/ScanView.svelte:905–912`도 동일하게 `Delete`를 처리한다. Trigger는 선택 항목이 있는 상태의 `Shift+Delete` 또는 `Ctrl+Shift+Delete`다.
- Expected Basis: `spec.md:954,964`의 영구 삭제/수식어 command 부재 계약; 안전한 삭제는 명시적 확인과 지원된 Delete만 제공해야 한다.
- Actual: FilePane은 `delete_items`, ScanView는 `delete_verified_items` 확인 dialog로 진입하여 항목을 휴지통으로 이동한다. Shift가 명시적으로 거부되거나 안내되지 않는다.
- Impact: 사용자는 unsupported permanent-delete 조작이 무시되거나 차단될 것으로 기대할 수 있으나 실제로 다른 삭제 동작이 실행된다. 최소한 modifier 의미가 계약과 달라지고, 다른 modifier 조합도 동일 파괴 경로를 공유한다.
- Suggested Fix: `Delete` 처리 전에 `e.shiftKey || e.ctrlKey || e.altKey || e.metaKey`를 명시적으로 거부하고 localized non-goal 안내를 제공한다. FilePane·ScanView 공통 shortcut policy와 regression test를 추가한다.
- Re-audit Method: 각 view에서 plain Delete, Shift+Delete, Ctrl+Shift+Delete, Alt+Delete를 선택 항목/비선택 항목으로 matrix 실행하고 IPC 호출·dialog·toast를 기록한다. plain Delete만 계약된 경로여야 한다.
- Owner: Coder / Architect
- Confidence: High

### [A04-F007] Gallery icon view의 Shift+Arrow가 selection model을 갱신하지 않음

- Pass: `Implementation Compliance`
- Pattern: `IMP-001` UI contract; `UI-SELECT-001` anchor/focus selection
- Area: GalleryView keyboard selection, icons mode
- Severity: `Major`
- Status: `Confirmed — Needs Fix`
- Summary: Gallery는 Arrow/Home/End로 focus만 이동하고 `Shift+Arrow`의 anchor~focus selection을 호출하지 않는다.
- Evidence (line + trigger): `src/components/GalleryView.svelte:130–170`의 `handleGalleryKeydown`은 방향키에 대해 `focusedIndex`, scroll, DOM focus만 갱신한다. `onItemClick`은 Space/click에서만 호출된다. `src/components/FilePane.svelte:1778–1790`은 icons mode에서 이 Gallery를 사용하므로 FilePane의 `handleFileKeydown` selection logic을 우회한다. Trigger는 아이콘 카드에 focus한 뒤 Shift+Arrow를 누르는 경우다.
- Expected Basis: `designs.md:424–426,437`, `spec.md:955`의 File/Gallery/Scan 공통 logical focus 및 `Shift+Arrow` anchor~focus 범위 선택 계약. `selection-model.js`가 공통 구현으로 이미 존재한다.
- Actual: focus는 다음 card로 이동하지만 `selectedIds`는 그대로다. Ctrl/Shift modifier가 selection callback에 전달되지 않아 icons view만 목록 view와 의미가 달라진다.
- Impact: 대량 아이콘 정리에서 keyboard-only 범위 선택이 불가능하고, 이어서 Delete/복사하면 사용자가 의도한 범위와 실제 선택 집합이 다르다.
- Suggested Fix: Gallery가 `onItemKeyMove` 또는 공통 selection callback을 받아 Arrow 이동 시 modifier와 anchor를 적용하도록 한다. parent가 selection state를 단일 소유하고 Gallery internal focus는 logical index만 담당하게 분리한다.
- Re-audit Method: 100k fixture에서 click anchor 후 Shift+Arrow/Home/End를 실행해 선택 IDs가 기대 범위인지, offscreen render 후 focus가 유지되는지 확인한다. Details/List/Scan과 같은 matrix를 실행한다.
- Owner: Coder
- Confidence: High

### [A04-F008] filter/sort/collapse 뒤 logical focus index가 무효화되어 재진입 focus가 사라짐

- Pass: `Implementation Compliance`
- Pattern: `IMP-001` logical focus contract; `UI-FOCUS-002` virtual list focus repair
- Area: FilePane/Gallery/ScanView offscreen focus, search/filter/group collapse
- Severity: `Major`
- Status: `Confirmed — Needs Fix`
- Summary: 세 가상 목록 모두 데이터 집합이 바뀔 때 focus index를 유효 범위로 clamp하거나 surviving ID로 재매핑하지 않는다.
- Evidence (line + trigger): FilePane은 `focusedIndex`를 row index로만 저장(`src/components/FilePane.svelte:92–94`)하고 `displayFiles`가 `search`/sort로 바뀌어도 보정 effect가 없다(`:364–424`). 각 row의 `tabindex`는 `idx === focusedIndex`일 때만 0이다(`:1820–1828`). Gallery도 `focusedIndex`를 별도 index로 두고(`src/components/GalleryView.svelte:36`) `files` 변경 후 clamp가 없다(`:59–78,204–224`). ScanView는 `focusedScanFileIndex`를 selectable index로 저장(`src/components/ScanView.svelte:596–635`)하지만 filter/collapse 후 repair가 없다(`:300–367,1203–1212`). Trigger 예: index 100을 focus한 뒤 search/filter로 2개만 남기거나, focus한 ScanView 파일의 group을 collapse.
- Expected Basis: `designs.md:424–426`, `spec.md:1059`의 logical focus/virtual render 계약. 데이터가 바뀌면 focus는 surviving item 또는 bounded first/last item으로 복구되고 listbox에 유효한 tab stop이 있어야 한다.
- Actual: `focusedIndex`가 display length 밖에 남아 모든 file/card option이 `tabindex=-1`이 될 수 있다. FilePane listbox 자체는 `tabindex`가 없어 Tab으로 다시 들어갈 수 있는 row가 없다. ScanView는 file row focus를 잃고 group header만 남을 수 있다.
- Impact: 검색·정렬·접기 후 keyboard selection/delete 흐름이 끊기고, offscreen/virtual list가 접근성상 포커스 없는 상태가 된다. 선택 Set 자체는 남아도 사용자가 현재 focus/selection을 예측하기 어렵다.
- Suggested Fix: displayed ID를 기준으로 focus anchor를 저장하거나 display 변경 effect에서 index를 clamp하고, 0개면 listbox 자체 focus 또는 명시적 empty-state focus를 제공한다. group collapse는 제거된 row 다음 header/첫 surviving option으로 focus를 옮긴다.
- Re-audit Method: filter/sort/search/collapse/clear 결과 각각에서 exactly one valid tab stop, `document.activeElement`, `aria-selected`, selection anchor를 확인한다. 100k logical index와 실제 visible slice를 함께 기록한다.
- Owner: Coder
- Confidence: High (static); browser focus loss timing not executed

### [A04-F009] Quick Access treeitem이 keyboard roving 범위에서 제외됨

- Pass: `Implementation Compliance`
- Pattern: `IMP-001` accessibility contract; `UI-TREE-001` tree roving focus
- Area: FolderTree Quick access, tree keyboard navigation
- Severity: `Major`
- Status: `Confirmed — Needs Fix`
- Summary: Quick Access 항목은 `role=treeitem`이지만 visible tree keyboard index와 초기 roving tab stop에 포함되지 않아 keyboard-only 사용자가 도달할 수 없다.
- Evidence (line + trigger): `src/components/FolderTree.svelte:297–300`의 `focusVisibleTreeIndex`는 `.tree-list [data-tree-path]`만 검색하고 Quick Access item(`:613–627`)에는 `data-tree-path`가 없다. Quick item은 `selectedPath === item.path`일 때만 tabindex 0이고(`:616–618`), 초기 `selectedPath`는 빈 문자열이다. 일반 root의 Arrow/Home/End handler `:302–325`는 `visibleTreeNodes`만 계산한다. Trigger는 Quick Access가 하나 이상 저장된 fresh session에서 Tab으로 tree에 진입한 뒤 Arrow/Home/End를 사용하는 경우다.
- Expected Basis: `designs.md:307–320,424–427`, `spec.md:732–740`의 Quick access 사용자 기능과 FolderTree 임의 깊이/roving keyboard 계약. 모든 visible treeitem은 동일한 keyboard navigation surface에 있어야 한다.
- Actual: 초기 Tab stop은 첫 standard root이고 Quick Access는 모두 `tabindex=-1`; root의 Arrow/Home/End도 Quick Access를 건너뛴다. Quick Access는 mouse로 먼저 선택했을 때만 다음에 keyboard focus가 생긴다.
- Impact: 빠른 실행 기능이 keyboard-only 및 일부 보조기술 사용자에게 사실상 숨겨진다. 접근 가능한 탐색 표면과 마우스 표면이 다르다.
- Suggested Fix: Quick Access와 standard/session roots를 하나의 ordered visible tree model로 만들고 각 treeitem의 `aria-level/posinset/setsize`를 같은 model에서 산출한다. Home/End/Arrow 및 initial roving tab stop이 Quick Access를 포함하게 한다.
- Re-audit Method: 저장된 Quick Access 0/1/여러 개, 선택/비선택, expanded roots 조합에서 Tab 진입 후 모든 treeitem을 Arrow/Home/End로 순회하고 `document.activeElement`, `aria-selected`, `data-tree-path`를 기록한다.
- Owner: Coder
- Confidence: High

### [A04-F010] UNC/NAS breadcrumb가 `\\server\\share` 접두사를 잃음

- Pass: `Implementation Compliance`
- Pattern: `IMP-001` path navigation contract; `UI-NAV-001` canonical breadcrumb
- Area: FilePane breadcrumb, external-drive/NAS navigation
- Severity: `Major`
- Status: `Confirmed — Needs Fix`
- Summary: UNC 경로를 breadcrumb segment로 만들 때 leading `\\`가 보존되지 않아 NAS/session root의 중간 경로 버튼이 상대 경로가 된다.
- Evidence (line + trigger): `src/components/FilePane.svelte:480–499`의 `breadcrumbItems`는 `replace(/\\/g, "/")` 후 `split("/").filter(Boolean)`을 실행하고, drive letter일 때만 root를 특별 처리한다. 따라서 probe 입력 `\\server\\share\\folder`는 `[server, server\\share, server\\share\\folder]` path를 생성했다. UI는 이 path를 `:1618–1630`에서 `navigateToValidated(crumb.path)`에 전달한다. Trigger는 session grant 또는 NAS에서 UNC path를 열고 `server`/`share` breadcrumb를 클릭하는 경우다.
- Expected Basis: `spec.md:957,1052–1054`, `designs.md:54,159,304–320,346`의 external/NAS canonical root와 breadcrumb invalid-path safety. WebView 표시용 UNC는 클릭 시에도 canonical UNC root를 유지해야 한다.
- Actual: 첫 segment path가 `server`가 되고 이후에도 `server\\share`가 되어 `validate_path`에 절대 UNC가 아닌 값이 전달된다. 이동 실패 시 현재 경로를 유지하는 것이 아니라 해당 validation 오류만 보여 중간 breadcrumb navigation이 작동하지 않는다.
- Impact: 지원 대상인 NAS/UNC 세션에서 상위 경로 이동과 생산성 탐색이 깨진다. 사용자는 경로가 표시되므로 클릭이 동작할 것으로 기대하지만 실제로는 다른 경계로 제출된다.
- Suggested Fix: breadcrumb parser에 UNC root 상태를 별도 처리해 첫 segment를 `\\server\\share\\` canonical root로 묶고, display label과 submit path를 분리한다. extended `\\?\\UNC\\` 및 일반 UNC, drive root를 같은 helper/test로 잠근다.
- Re-audit Method: `C:\\`, `\\server\\share\\folder`, `\\?\\UNC\\server\\share\\folder`, trailing slash/대소문자 입력을 pure helper와 실제 `validate_path` UI에서 확인한다. 각 crumb click의 exact command path를 기록한다.
- Owner: Coder
- Confidence: High (in-memory probe)

### [A04-F011] Scan/search 동적 진행 상태가 assistive technology live surface를 제공하지 않음

- Pass: `Implementation Compliance`
- Pattern: `IMP-001` accessibility/live status contract; `UI-LIVE-001`
- Area: ScanView progress, FilePane advanced search, dynamic status
- Severity: `Minor`
- Status: `Confirmed — Needs Fix`
- Summary: Scan progress와 search progress는 시각 텍스트만 갱신하고 `role=progressbar`, `aria-valuenow`, `aria-live` 또는 accessible status name을 제공하지 않는다.
- Evidence (line + trigger): `src/components/ScanView.svelte:983–1037`의 scan overlay는 plain `div`/`span`으로 percent/count/phase를 렌더링하며 progress role/live 속성이 없다. `src/components/FilePane.svelte:1699–1708`의 `.search-status`도 plain div다. `FileOpProgress.svelte:98–129`는 file job에만 role/live를 제공한다. Trigger는 scan-progress, scan-grouping, search-progress 이벤트가 반복 갱신될 때다.
- Expected Basis: `designs.md:280–284,299–301,429`, `spec.md:1059–1069`의 progress/live message 접근성 계약; dynamic result/status는 보조기술에 전달되어야 한다.
- Actual: screen reader가 scan percent, processed count, grouping phase, search processed/matched 변화를 안정적으로 받을 수 있는 live region/valued progress가 없다. `aria-busy`만 있는 listbox는 상세 진행 announcement를 대체하지 못한다.
- Impact: 시각장애·키보드 사용자에게 장시간 scan/search가 멈췄는지, 완료됐는지, 취소됐는지 불명확하다. 오류/취소 안내도 별도 live channel이 아니다.
- Suggested Fix: scan/search별 bounded `role=progressbar`와 localized label/value를 추가하고, 고빈도 숫자는 throttled `role=status`/`aria-live=polite` summary로 분리한다. 완료·취소·오류 terminal을 한 번만 발표한다.
- Re-audit Method: 각 locale에서 progress event sequence를 주입하고 accessibility tree snapshot/live announcement를 확인한다. 100k scan/search에서 announcement 폭주 없이 terminal announcement가 정확히 1회인지 확인한다.
- Owner: Coder / UX
- Confidence: High (static); AT announcement not executed

### [A04-F012] global StatusBar가 실제 상태와 무관하게 `Ready / Cache HIT`를 표시함

- Pass: `Implementation Compliance`
- Pattern: `IMP-001` status contract; `UI-LIVE-002`
- Area: StatusBar, scan/job/error state communication
- Severity: `Minor`
- Status: `Confirmed — Needs Fix`
- Summary: StatusBar는 active tab/pane 경로만 props로 받고 실제 scan/job/error/selection 상태를 읽지 않으면서 항상 Ready와 Cache HIT를 표시한다.
- Evidence (line + trigger): `src/components/StatusBar.svelte:5–19`은 `activeTab`, `activePane`만 받고 `<span>{t('ready')}</span>` 및 `<span>{t('cacheHit')}</span>`를 unconditional render한다. ScanView/FilePane의 progress/error/selection state는 전달되지 않는다. Trigger는 앱 시작, scan 중, scan error/cancel, cache miss, file operation 중 모든 상태다.
- Expected Basis: `designs.md:86,280–284`, `spec.md:951–959`의 상태바 요약과 빈 상태/취소/IPC 오류 구분. 화면 상태를 실제 상태와 다르게 표시하지 않아야 한다.
- Actual: scan 중에도 Ready, cache miss/error에도 Cache HIT가 남고, global bar가 scanned/groups/selected summary를 제공하지 않는다. 별도 pane status는 있어도 global status claim은 stale/false다.
- Impact: 사용자가 작업이 완료됐다고 오해하거나 cache 결과를 신뢰할 수 있다. 보조기술 사용자는 동적 상태를 더 적게 받는다.
- Suggested Fix: StatusBar에 canonical app/job/scan snapshot을 전달하고 상태별 localized label을 계산한다. 실제 cache metadata가 없으면 `Cache HIT`를 제거하거나 `Unknown`으로 표시한다. live frequency를 문서화한다.
- Re-audit Method: idle/cache hit/cache miss/scan/grouping/error/job terminal 각 fixture에서 rendered text와 accessible tree를 비교한다.
- Owner: Coder / Architect
- Confidence: High

### [A04-F013] listbox/tree 역할 구조와 ScanView checkbox accessible name이 불완전함

- Pass: `Implementation Compliance`
- Pattern: `IMP-001` ARIA role contract; `UI-A11Y-001`
- Area: FilePane/Gallery/ScanView listbox topology, checkbox naming
- Severity: `Minor`
- Status: `Probable — Needs Fix`
- Summary: virtual listbox의 직접 자식이 option이 아닌 spacer/grid wrapper이고, ScanView duplicate file checkbox에는 label text나 aria-label이 없다.
- Evidence (line + trigger): FilePane `src/components/FilePane.svelte:1769–1777` listbox 아래에 `virtual-spacer` wrapper가 있고 option은 `:1820` 안쪽이다. Gallery `src/components/GalleryView.svelte:178–188` listbox 아래 direct child는 `gallery-grid`다. ScanView `src/components/ScanView.svelte:1151–1159` listbox에는 spacer, `role=button` group header, `role=option` file가 혼합되고, checkbox `:1220–1228`은 빈 label 안에 input만 있어 file name 기반 accessible name이 없다. Trigger는 screen reader로 listbox를 탐색하거나 ScanView checkbox를 focus하는 경우다.
- Expected Basis: `designs.md:293–301,424–429`, `spec.md:915–923`의 listbox→option, tree→treeitem, 핵심 항목 keyboard/ARIA semantics. option/checkbox는 role tree와 accessible name을 명확히 제공해야 한다.
- Actual: 일부 AT는 wrapper를 listbox child로 해석하거나 mixed group/button/option을 예상과 다르게 노출할 수 있다. ScanView checkbox는 어느 파일을 선택하는지 이름을 제공하지 않는다.
- Impact: row count/position/selection announcement가 흔들리고 checkbox-only 사용자는 duplicate 파일을 구분하기 어렵다. 이는 순수 `role` 문자열 존재 테스트만으로 검출되지 않는다.
- Suggested Fix: spacer/grid/viewport를 `role="presentation"` 또는 적절한 `role=group`으로 명시하고 APG에 맞는 owned option topology를 사용한다. ScanView/FilePane/Gallery checkbox에 `${file.name} ${t('selectItem')}` 형태의 aria-label을 부여한다.
- Re-audit Method: accessibility tree snapshot에서 각 listbox의 owned options와 `aria-posinset/setsize`를 확인하고, 각 checkbox의 computed accessible name을 5개 locale에서 검사한다.
- Owner: Coder / UX
- Confidence: Medium-High; AT parser differences not executed

### [A04-F014] ContextMenu가 Escape/삭제 단축키를 가로채지 않고 호출자 focus도 복원하지 않음

- Pass: `Debug / Engineering Quality` (interaction safety)
- Pattern: `UI-SAFETY-003` menu focus boundary; `UI-FOCUS-001`
- Area: ContextMenu, global shortcut routing, selection preservation
- Severity: `Major`
- Status: `Confirmed — Needs Fix`
- Summary: custom menu는 첫 menuitem으로 focus하지만 close 시 invoker를 저장·복원하지 않고, Escape에서 prevent/stop하지 않아 underlying FilePane handler가 selection을 지운다. Delete 등 menu가 처리하지 않는 key도 underlying shortcut으로 흐른다.
- Evidence (line + trigger): `src/components/ContextMenu.svelte:11–20`은 위치·items·first focus만 설정하고 invoker reference를 저장하지 않는다. `:33–43`의 Escape 분기는 `visible=false`만 하며 `preventDefault/stopPropagation`이 없다. `src/lib/command-router.js:40–42`는 menu를 modal suspension으로 인식하지 않는다. 따라서 메뉴 item에 focus한 상태에서 Escape가 window로 bubble되어 `FilePane.svelte:1448–1452`의 selection clear를 실행할 수 있고, Delete는 `:1439–1442`의 delete request로 흐른다. `ContextMenu.svelte:28–31`의 outside click close도 focus restore가 없다.
- Expected Basis: `designs.md:293–301,419,428`, `spec.md:1042`의 menu Arrow/Enter/Escape semantics와 modal/invoker focus safety. 메뉴가 활성인 동안 underlying destructive shortcut은 실행되지 않아야 한다.
- Actual: Escape로 menu를 닫는 동시에 선택이 사라질 수 있고, click/outside/Escape 후 focus가 body 또는 제거된 menu button으로 남는다. Delete/F2/Ctrl+C 등은 menu action이 아닌 underlying active owner에 전달된다.
- Impact: 선택 보존이 깨지고 context menu에서 의도하지 않은 삭제 confirmation을 열 수 있다. keyboard-only 사용자는 메뉴를 닫은 뒤 작업 위치를 잃는다.
- Suggested Fix: menu open 시 invoker와 active owner를 저장하고 Escape/outside/action 후 connected invoker 또는 nearest surviving item으로 focus를 복원한다. Escape/Delete/shortcut을 menu keydown에서 consume하고 command-router가 menu visibility를 suspension 조건으로 포함하게 한다.
- Re-audit Method: row/tree/quick item 각각에서 context menu를 열고 Arrow/Enter/Escape/Delete/outside click을 수행한다. menu action, selection IDs, underlying IPC, restored focus를 입력별로 기록한다.
- Owner: Coder
- Confidence: High

### [A04-F015] 검색 결과의 폴더를 `Scan this folder`로 실행해도 현재 root를 스캔함

- Pass: `Implementation Compliance`
- Pattern: `IMP-001` search-result source contract
- Area: FilePane search result tab, context menu scan source
- Severity: `Minor`
- Status: `Confirmed — Needs Fix`
- Summary: context menu는 선택 경로를 `getSelectedPaths()`에서 얻지만 선택 폴더 객체를 `files` 원본 목록에서만 찾는다. 검색 결과 탭에서는 해당 folder가 `sourceFiles`에만 있어 선택 대상이 무시된다.
- Evidence (line + trigger): `src/components/FilePane.svelte:364`에서 `sourceFiles`는 `searchResultTabOpen ? searchResults : files`다. 그러나 `src/components/FilePane.svelte:1517–1523`은 `paths`를 얻은 뒤 `files.find((f) => f.path === paths[0])`만 검사한다. Trigger는 advanced search에서 `itemKind=folder` 결과를 열고 그 결과를 선택해 context menu의 `scanThis`를 누르는 경우다.
- Expected Basis: `designs.md:73–84,248–252`, `spec.md:681–688,766–777`의 search 결과 원본 경로 보존과 folder-targeted scan CTA. 선택된 search result folder가 명시되면 그 path가 scan target이어야 한다.
- Actual: `selFile`가 null이 되어 `scanTarget`이 현재 `path`로 fallback한다. 사용자는 결과 폴더를 스캔했다고 생각하지만 검색 root 전체가 다시 스캔된다.
- Impact: 검색→특정 폴더 분석 workflow가 조용히 다른 대상을 실행하고 시간·리소스를 낭비한다. destructive action은 아니지만 scan owner/path의 UI 계약이 어긋난다.
- Suggested Fix: `files.find`를 `sourceFiles.find`로 바꾸고 결과 항목의 `isDir`/canonical path를 그대로 사용한다. search result folder target 회귀 테스트를 추가한다.
- Re-audit Method: folder result와 file result를 각각 선택해 context scan command payload의 `path`, `tabId`, `side`, `scanId`를 비교한다.
- Owner: Coder
- Confidence: High

### [A04-F016] ZIP 해제 CTA가 비-ZIP 선택에도 항상 노출됨

- Pass: `Implementation Compliance`
- Pattern: `IMP-001` CTA activation contract
- Area: FilePane context menu, archive interaction
- Severity: `Minor`
- Status: `Confirmed — Needs Fix`
- Summary: 설계는 선택된 단일 `.zip`에만 Extract CTA를 허용하지만 context menu는 항상 항목을 만들고 handler도 확장자를 검사하지 않는다.
- Evidence (line + trigger): `designs.md:405–407`의 Phase 4F CTA table는 ZIP 파일 단일 선택 조건을 요구한다. `src/components/FilePane.svelte:1499–1503`은 선택 상태와 무관하게 `zipExtract` menu item을 만든다. `:1351–1363`의 `doExtract`는 `paths.length !== 1`만 검사하고 `.zip` 확장자/파일 종류를 검사하지 않는다. Trigger는 txt/image/folder 등 non-ZIP 단일 항목에서 menu를 여는 경우다.
- Expected Basis: ZIP-only contract and CTA policy in `designs.md`; `spec.md:960`의 생성·해제 ZIP-only 범위.
- Actual: non-ZIP item도 `extract_zip` IPC로 전달되고 backend 오류 toast를 기다린다. folder도 동일하다.
- Impact: 지원되지 않는 동작이 활성처럼 보이고 사용자에게 불필요한 오류를 만든다. 실제 data mutation 전 backend가 reject하더라도 UI contract가 잘못된 상태다.
- Suggested Fix: menu item을 `paths.length === 1 && !file.isDir && /.zip$/i.test(file.name)`일 때만 노출하거나 disabled reason을 제공하고 backend와 동일한 case-insensitive predicate를 사용한다.
- Re-audit Method: zip/non-zip/folder/multi-select 4-way matrix에서 menu item visibility, IPC count, localized error를 확인한다.
- Owner: Coder / UX
- Confidence: High

### [A04-F017] 5개 locale에서 일부 타입·진행·오류 문자열이 번역 경계를 우회함

- Pass: `Implementation Compliance`
- Pattern: `IMP-001` i18n forward sync; `DOC-BACKFILL-001` runtime string inventory
- Area: FilePane/ScanView runtime labels and backend result errors
- Severity: `Minor`
- Status: `Probable — Needs Fix`
- Summary: 번역 dictionary key parity는 통과하지만 실제 UI에 hardcoded English와 raw backend result/errors가 남아 있어 non-ko locale의 사용자-facing 문자열이 일관되지 않다.
- Evidence (line + trigger): `src/components/FilePane.svelte:443–446`은 directory type을 `"Folder"`로 반환한다. `src/components/ScanView.svelte:940–948`의 `fmtTime`은 `s/m/h`, `:1195–1200`의 group meta는 `files`를 hardcode한다. FilePane/ScanView/FolderTree는 `result.errors`를 직접 toast한다(`FilePane.svelte:1218–1221`, `ScanView.svelte:521–523,747–758`, `FolderTree.svelte:148–161,563–570`). `src/lib/i18n.svelte.js:481–486`의 `localizeBackendError`는 제한된 uppercase code만 매핑하고 unknown/Korean/English result strings는 일반 backend error 또는 raw로 남긴다. Trigger는 en/ja/zh-TW/zh-CN에서 폴더 행, scan progress/group, permission/conflict/partial result 오류를 보는 경우다.
- Expected Basis: `designs.md:50,283–284,322–336`, `spec.md:387`의 5 locale 즉시 갱신 및 사용자 언어 오류/취소 구분. dictionary key parity만으로 runtime UI parity가 닫히지 않는다.
- Actual: UI 일부가 영어로 남고 backend result array의 Korean/English/error code가 그대로 표시될 수 있다. 특히 Scan cancel의 backend 문자열 `Scan cancelled`는 non-ko에서 `localizeBackendError`의 unknown fallback으로 일반 `backendError`가 되어 cancellation distinction을 잃는다.
- Impact: locale 전환 후 화면·오류 의미가 혼합되고 취소/권한/partial 상태의 affordance가 약해진다. 오류 자체는 보일 수 있지만 사용자의 선택 언어와 계약이 맞지 않는다.
- Suggested Fix: UI 타입/단위/group count를 `t()`로 외부화하고 backend result를 stable error code+vars 계약으로 바꿔 `localizeBackendError`/result mapper를 통과시킨다. scan cancellation에는 명시적 `SCAN_CANCELLED` code를 사용한다.
- Re-audit Method: dictionary key test를 유지하면서 5 locale에서 every visible state(loading, scan phase, group count, permission, partial, cancelled)를 snapshot하고 raw backend error token이 없는지 확인한다.
- Owner: Coder / UX
- Confidence: High (static + locale key test)

### [A04-F018] MDI tablist와 search-result tablist의 ARIA 구조가 role 계약과 어긋남

- Pass: `Implementation Compliance`
- Pattern: `IMP-001` tab contract; `UI-A11Y-002`
- Area: TabGroup and FilePane result tabs
- Severity: `Minor`
- Status: `Probable — Needs Fix`
- Summary: MDI tablist의 직접 자식은 `tab-item` wrapper이고 search result tablist의 button에는 `role=tab`/`aria-selected`가 없다. 모든 tab이 동일 active panel을 `aria-controls`로 가리킨다.
- Evidence (line + trigger): `src/components/TabGroup.svelte:79–113`에서 `role=tablist`의 direct children은 `div.tab-item`이며 role tab은 nested button `:84–93`, close button도 같은 wrapper `:98–108`에 있다. 각 tab이 `aria-controls="mdi-active-tabpanel"`를 공유한다. `src/components/FilePane.svelte:1713–1717`의 result `role=tablist`에는 첫 button이 role/aria-selected 없이 있고 close button이 같은 tablist 안에 있다. Trigger는 screen reader tab navigation, Tab/Arrow traversal, search result tab focus다.
- Expected Basis: `designs.md:412–419,424,428`, `spec.md:1042–1043`의 `tablist → tab → tabpanel`, roving focus 및 result view semantics.
- Actual: AT가 wrapper/close control을 tablist item으로 노출하거나 inactive MDI tab의 동일 panel association을 해석하지 못할 수 있다. Search result surface는 실제 tab switcher가 아닌데 tablist role을 사용하며 tab state가 표현되지 않는다.
- Impact: tab count, selected tab, panel association, keyboard traversal이 구현 의도와 다르게 보일 수 있다. 정적 `role="tab"` 존재 테스트는 direct ownership 오류를 잡지 못한다.
- Suggested Fix: presentation wrapper와 close control의 ownership을 APG 방식으로 명시하거나 tab+close composite semantics를 문서화한다. search result는 실제 tab이면 complete tab contract를, 단일 result indicator면 tablist role을 제거한다. inactive tab association은 rendered panel model과 일치시킨다.
- Re-audit Method: accessibility tree에서 tablist owned children, selected tab, `aria-controls`/`aria-labelledby`, keyboard Arrow/Home/End/Delete를 실제 browser/AT에서 검사한다.
- Owner: Coder / UX
- Confidence: Medium; exact AT interpretation not executed

## 7. Positive Evidence / Verified Behaviors

다음은 A04 범위에서 코드와 순수/정적 테스트가 같은 결론을 지지한 항목이다. 실제 GUI 성공으로 확대하지 않는다.

- `selection-model.js`의 plain/Shift/Ctrl selection은 FilePane·ScanView 공통 테스트(`interaction-policy.test.mjs`)를 통과했다.
- `resolveDropOperation`은 Ctrl=copy, Shift=move, same-volume 기본 move, cross-volume 기본 copy, Alt/Ctrl+Shift link unsupported를 순수 테스트로 통과했다. FilePane과 FolderTree는 `dropSurfaceEl`/tree hover 및 `sourceFiles` 경로를 사용한다.
- `selectVerifiedDuplicates`는 `exactVerified + sizeBytes + contentHash` 동일 key만 선택하고 heuristic-only group을 선택하지 않는 테스트를 통과했다.
- editable target 및 `aria-modal=true` modal에 대한 shortcut guard와 command-router의 최신 owner 단일 등록은 순수 테스트를 통과했다. 다만 ContextMenu/FileOpProgress는 해당 modal selector 밖이므로 F005/F014의 대상이다.
- Preview request generation과 search session store의 tab/side 격리 및 closed-tab 제거는 순수 테스트를 통과했다. stale same-path/version 및 실제 component remount는 이 보고서에서 runtime 검증하지 않았다.
- tab close coordinator는 delayed barrier에서 FIFO/최소 한 탭/유효 active ID를 유지하는 테스트를 통과했다. 실제 UIA focus convergence와 scan/archive job 통합은 Partially Covered다.
- 5개 locale dictionary key set은 `project-contracts.test.mjs`에서 동일함을 통과했다. F017은 key parity 밖의 runtime hardcode/result error 경계다.
- 100k FilePane/Gallery와 200k ScanView logical virtualization/budget 순수 테스트 및 production build는 통과했다. F007/F008은 렌더 수가 아니라 focus/selection semantics 문제다.

## 8. Uncertainties and Clarifications Needed

- `spec.md:955`의 `Shift+Arrow`는 Gallery/FilePane/ScanView 모두에 적용되는 것으로 읽히며 `designs.md:425–426,437`도 공통 계약으로 적고 있다. 만약 단일 열 목록의 Left/Right를 no-op으로 의도했다면 이를 문서에 명시해야 한다. F007의 Gallery Shift+Arrow 누락은 여전히 공통 계약과 직접 충돌한다.
- 진행 overlay가 current pane의 모든 입력을 막아야 하는지, Cancel과 비파괴 탐색만 허용해야 하는지는 문서에 세부 정의가 없다. 다만 Delete가 job registry를 우회하는 현재 경로는 안전한 상호 배타 정책이 없어 `Needs Spec Clarification`만으로 통과 처리하지 않았다(F005).
- Scan run을 tab switch에서 재개할지 취소 후 재시작할지 명세가 선택하지 않는다. 어느 정책이든 stale `isScanning=true`와 backend run 미연결 상태는 허용되지 않는다(F003).
- TabGroup의 close button을 tablist keyboard surface에 포함할지 별도 presentation/control로 둘지는 APG 설계 결정이 필요하다(F018).
- `FileOpProgress`/ContextMenu/modal이 실제 OS accessibility tree에서 어떻게 flatten되는지는 native runtime을 금지하여 직접 확인하지 못했다. 해당 항목은 정적 finding이며 AT 해석은 re-audit에서 증거화해야 한다.

## 9. Excluded Runtime Cases Requiring Follow-up

- Tauri WebView에서 실제 `Shift+Delete`, `Shift+Arrow`, checkbox Space, ContextMenu Escape/Delete, progress overlay 중 Delete를 입력하는 matrix
- Scan active 중 Tab B 전환 후 A 복귀, archive active 중 ScanView remount, tab close 중 scan cancel의 실제 run/terminal/focus convergence
- Windows UIA의 `TabItem`/`SelectionItem`/keyboard focus와 DOM `aria-selected` 수렴, screen-reader live announcement
- UNC/NAS picker root에서 breadcrumb/Quick access/history 이동 및 drive disconnect/revoke 이후 focus/path state
- 5 locale에서 dynamic error/result arrays, scan phase, status bar, accessible names의 visual/AT snapshot

## 10. Perspective Decision

`HOLD (A04 관점)`.

현재 소스만으로도 F001–F010 및 F014의 Major 상호작용/수명주기 위험을 확인했으며, 그중 F005/F006은 파괴적 입력 safety와 직접 연결된다. `npm test` 55/55와 production build 성공은 순수 로직·정적 계약의 증거일 뿐, 위 Major finding을 해소하지 않는다. 실제 WebView/UIA/AT 증거가 금지된 환경이므로 A04 전체 상호작용을 PASS 또는 PASS WITH KNOWN RISKS로 처리하지 않는다.

## 11. Coder Handoff

`C:\LocalDev\rust\MDI_Cleaner\docs\multi_audit\2\sub_audit_04_interaction.md`의 A04 finding을 먼저 읽고, 각 항목을 `spec.md`/`designs.md`와 실제 코드에 대조해 수정하세요. 특히 ScanView cleanup·archive cancel type·scan remount·overlay shortcut guard·Shift+Delete·Gallery/Tree focus·UNC breadcrumb를 우선 처리한 뒤, 5 locale live/focus 및 실제 WebView/UIA 재감사 증거를 기록하세요.
