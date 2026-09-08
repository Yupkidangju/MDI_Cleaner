# Sub Audit Report

## 1. Audit Metadata

- Audit Turn: 2
- Perspective: A01 Contract / Function (현재 UI → IPC → Rust backend 소비 경로)
- User Goal: $multi-audit 전체 기능 검사
- Audit Basis: Standard-backed
- Standard Path: C:\LocalDev\rust\MDI_Cleaner\AI_AUDIT_DOC_STANDARD.md
- Report Contract: C:\Users\temp\.codex\skills\multi-audit\references\report-contract.md
- 기준 시각/소스: 2026-09-08, HEAD 37b2a7d77f82ef49dc970e704d56c5174b7802d7
- 기준 명세: 최신 spec.md 전체. 특히 2026-08-31 보정 계약(§943 이후)을 이전 표현보다 우선했다.
- 실행 제한: 이번 A01 turn에서는 npm test, build, GUI, E2E, destructive filesystem test를 실행하지 않았다. 소스·문서·테스트·설정·기존 artifact의 read-only/metadata 대조만 수행했다.

## 2. Assigned Scope

다음 표면을 제품 계약, 실제 UI 호출, Tauri handler/permission, Rust 구현, 소비자 상태 갱신, 테스트 증거까지 양방향으로 대조했다.

- 파일/폴더 탐색, 탭·듀얼 패널, 주소바·breadcrumb, 뒤로/앞으로, Quick access와 세션 복원
- 검색 세션, 검색 결과 탭, 검색 취소와 progress
- exact 전체 hash 및 heuristic(Jaccard/Levenshtein) 스캔, cache, ScanView 자동 선택
- Preview/Details, 텍스트 제한, 이미지 thumbnail
- Gallery/icons 보기, 가상화, thumbnail 요청·캐시
- ZIP 압축/해제와 open_in_explorer/OS activation
- 보기 설정(mode, hidden, extension, checkbox, preview)과 다국어
- OS folder-picker session grant, 외부 드라이브/NAS 경로 도달성
- rename/create/copy/move/delete/recycle UI 및 verified delete의 호출·결과 소비
- handler/permission/model 필드 및 제품 문서의 완료 주장과 테스트 coverage

Explorer 전체 복제, cloud/OneDrive/Windows Share UI, 앱 내 Undo/복원, 영구 삭제를 새 요구사항으로 만들지 않았다. 이는 spec.md의 명시적 비목표/최신 Explorer Baseline에 따라 검사 대상에서 제외했다.

## 3. Excluded and Uninspected Scope

- 다른 감사자의 보고서와 docs/multi_audit 기존 보고서는 읽지 않았다.
- 빌드, Rust/Node 테스트 실행, Tauri GUI, WinApp/E2E, 실제 파일 생성·삭제·휴지통 이동, 물리 USB/NAS runtime은 실행하지 않았다.
- copy/move의 no-replace, cross-volume rollback, identity race 자체의 전문 안전성 판정은 별도 축에 남겼다. 단, 해당 결과가 현재 UI에 도달하는지와 반환 필드 소비는 범위에 포함했다.
- node_modules, dist, src-tauri/target, .git는 생성/벤더 산출물로 기능 근거에서 제외했다. 기존 artifacts는 내용으로 PASS를 만들지 않고 일부 JSON metadata만 확인했다.
- 네트워크 접근은 하지 않았다. 이 보고서는 로컬 소스/문서/설정만 근거로 한다.

## 4. Evidence Examined

### 통제 문서

- AGENTS.md
- AI_AUDIT_DOC_STANDARD.md
- spec.md — 핵심 목표/비목표(§3–5), Tauri 계약(§10–11), 탐색 Phase 4(§592–777), 4D–4F 계약(§781–907), 외부 root 계약(§927–941), 최신 보정 계약(§943–1093)
- README.md, IMPLEMENTATION_SUMMARY.md, DESIGN_DECISIONS.md, designs.md, BUILD_GUIDE.md, audit_roadmap.md, LESSONS_LEARNED.md, CHANGELOG.md

### 구현/설정

- Frontend: src/App.svelte, src/components/{TabGroup,FilePane,ScanView,PreviewPane,PropertiesDialog,GalleryView,FolderTree,Ribbon,MenuBar,FileOpProgress,ConflictDialog}.svelte
- Frontend libraries: src/lib/{tauri,i18n.svelte,search-session-store,request-generation,exact-selection,command-router,shortcut-policy,pane-job-registry,pane-job-events,virtual-gallery,virtual-keyboard}.js
- Rust: src-tauri/src/main.rs, src-tauri/src/engine/{model,scanner,identity,cache,similarity}.rs
- Tauri: src-tauri/permissions/allow-custom-commands.json, src-tauri/capabilities/main.json, src-tauri/tauri.conf.json, src-tauri/Cargo.toml
- Test/CI: tests/*.test.mjs, Rust #[cfg(test)] blocks, .github/workflows/quality.yml, scripts/*.ps1

### 실행/metadata 증거

- git status --short, git rev-parse HEAD, git log -1 --oneline
- rg --files src src-tauri/src tests scripts, targeted rg symbol/consumer searches, line-numbered Get-Content
- Get-FileHash -Algorithm SHA256 src-tauri/src/main.rs 결과 3B214A029D07760CD37796EEB1761108CD643B65DCA376A0F97E3FFAD4FAFDE3
- 기존 artifact metadata: artifacts/release-r14-final-pass/latest.json(2026-08-31 package/lifecycle chain), artifacts/tauri-e2e-r10-independent-retry/latest.json(tab-close lifecycle), artifacts/physical-gates-r13/latest.json(USB safety gates). 이들은 A01 기능 재실행 증거로 승격하지 않았다.

## 5. Work-Surface / Execution Matrix

실행 여부는 이번 A01 turn에서의 실제 실행을 뜻한다. 명시 제한 때문에 모두 미실행이며, 정적 테스트 파일의 존재와 runtime 실행을 혼동하지 않았다.

| 기능 | Spec 계약 | UI → IPC → backend consumer | 확인한 테스트/기존 artifact | 이번 실행 | 계약 관찰 |
| --- | --- | --- | --- | --- | --- |
| 탐색·탭·듀얼 패널 | spec.md:592-605,726-757,943-963 | App.svelte:31-385가 탭/경로/세션을 소유하고 TabGroup.svelte:136-246가 active tab의 FilePane/ScanView를 렌더링; FilePane.svelte:503-547가 validate_path, FolderTree.svelte:171-230가 get_system_paths/get_sub_directories 사용 | tests/project-contracts.test.mjs:354-362는 복원 코드 정적 검사 | 미실행 | 정상 경로는 연결되나 active scan remount와 UNC navigation은 F001/F005 |\n+| Quick access/bookmark | spec.md:726-742,927-939 | FolderTree.svelte:16-67 localStorage 저장, click 시 validate_path; FilePane.svelte:881-889 event로 add | 같은 정적 복원 검사; runtime bookmark artifact 없음 | 미실행 | 저장/검증은 있으나 revoke/disconnect 오류 소비는 직접 runtime 미검증 |\n+| 고급 검색/결과 탭 | spec.md:651-690,764-777,893-907,958 | FilePane.svelte:895-987가 criteria/searchId를 만들고 search_files/cancel_search; main.rs:275-446가 blocking walk/progress/response; sourceFiles는 FilePane.svelte:363-365에서 결과 탭으로 전환 | tests/project-contracts.test.mjs:161-203는 ID/store/guard 정적·in-memory 검사 | 미실행 | path 변경 시 결과 scope가 무효화되지 않음(F006) |\n+| exact/heuristic 스캔 | spec.md:19-33,391-421,967-997 | ScanView.svelte:438-566가 runId를 prepare_scan/scan_path/cancel_scan에 전달; scanner.rs:93-398, similarity.rs:139-406이 hash/group/score; ScanView :714-767가 verified delete payload 생성 | tests/exact-selection.test.mjs는 exact 자동 선택만 in-memory; Rust scanner/similarity unit 선언은 존재하나 실행 안 함 | 미실행 | scan lifecycle/schema/FULL-read 실패/long path와 dead candidate field는 F001–F004/F011 |\n+| Preview/Details | spec.md:789-803,959,1042-1044 | PreviewPane.svelte:48-103가 read_text_file/get_thumbnail, PropertiesDialog.svelte:47-99가 get_item_properties/cancel_properties; main.rs:2783-3236가 결과/worker | tests/project-contracts.test.mjs:161-188,290-293 정적/in-memory stale guard | 미실행 | stale guard 존재, preview size/default drift는 F008/F009 |\n+| Gallery/icons/thumbnail | spec.md:603-605,789-793,899,959,1072-1084 | FilePane.svelte:1732-1745 → GalleryView.svelte:43-127; backend main.rs:3045-3236가 4-concurrency worker/512 cache | tests/project-contracts.test.mjs:125-159, virtual-keyboard.test.mjs, performance budget은 소스/함수 검사 | 미실행 | 가상화는 있으나 icons Shift+Arrow 선택 소비가 없음(F007) |\n+| ZIP/archive | spec.md:605,797-803,959-961,1056-1057 | FilePane.svelte:1326-1384,1493-1509 → compress_files/extract_zip/cancel_archive_job/open_in_explorer; main.rs:3238-3927가 limits/staging/progress | tests/project-contracts.test.mjs:364-371 정적 ZIP guard; archive runtime artifact 없음 | 미실행 | ZIP 생성/해제는 도달, legacy get_zip_info 문서/consumer drift(F013) |\n+| 보기 설정 | spec.md:712-722,805-813 | App.svelte:36-63 → Ribbon.svelte:27-126 → FilePane.svelte:78-84; list_directory showHidden은 main.rs:917-1017 | i18n/permission static tests만 존재; pane isolation runtime 없음 | 미실행 | showPreview canonical default 누락(F008) |\n+| 다국어 | AGENTS.md §6.4, §8.1, spec.md:385-389 | MenuBar.svelte:3-25, 전체 UI t()와 i18n.svelte.js:5-513; backend bridge tauri.js:16-43 | tests/project-contracts.test.mjs:12-78가 5 locale key set/일부 문자열 static 검사 | 미실행 | 영어 고정 user labels가 static 검사 밖에 남음(F010) |\n+| OS activation/Explorer | spec.md:953,961,1093 | FilePane.svelte:549-560,1375-1384, ScanView.svelte:596-606 → open_item; main.rs:792-845의 ShellExecuteW; open_in_explorer는 포함 폴더를 연다 | Rust shell return helper unit 선언; 실제 OS activation 없음 | 미실행 | 계약상 Share가 아닌 open 경로는 연결됨 |\n+| CRUD/recycle | spec.md:953-955,967-999 | FilePane/FolderTree/ScanView 각 CTA → rename_item/create_directory/delete_items/delete_verified_items/copy_files/move_files; main.rs:1740-2687 | destructive-ui.test.mjs, exact-selection.test.mjs, JS policy static/in-memory; destructive runtime 금지 | 미실행 | verified delete consumer는 존재; same-volume result bytes drift(F012) |\n+| external root/NAS | spec.md:927-940,957,1052-1055 | FolderTree.svelte:178-213 → picker grant_external_root/revoke_external_root; main.rs:531-650,1100-1148 scope/identity | tests/project-contracts.test.mjs:345-362 정적; prior USB artifact metadata만 확인 | 미실행 | root grant 도달 가능, UNC breadcrumb/up은 F005 |\n+| handler/permission/model | spec.md:147-191,193-320 | main.rs:3950-3978 handlers와 allow-custom-commands.json allow를 frontend cmd() 호출에 연결; Rust FileEntry/ScanResult/FileOpResult와 TS 소비자 대조 | tests/project-contracts.test.mjs:94-123는 이름/집합 정적 검사 | 미실행 | happy-path 집합은 닫히나 optional ID/legacy fields drift(F004/F013/F011) |\n+
## 6. Findings

### [A01-F001] 활성 스캔 중 탭 전환 후 ScanView가 취소된 작업을 isScanning=true로 복원해 멈춤

- Pass: Implementation
- Pattern: IMP-001, IMP-002
- Area: MDI scan lifecycle, tab remount, owner/result consumer
- Severity: Major
- Status: Needs Fix
- Summary: TabGroup는 active tab만 렌더링한다. 실행 중 ScanView는 run ID/listener를 component local에 두고, unmount에서 backend를 취소한다. 그러나 부모 세션에는 terminal/cancelled 상태를 확정하지 않고 isScanning=true가 저장될 수 있다. 재마운트는 그 boolean만 복원하고 active run ID/listener를 복원하지 않아 결과를 소비하지 못한다.
- Evidence:
  - src/components/TabGroup.svelte:136-168,214-246 — active tab의 ScanView만 mount.
  - src/components/ScanView.svelte:408-457 — activeRunId, listener, isScanning이 component local이며 시작 시 부모에 running snapshot을 확정하지 않음.
  - src/components/ScanView.svelte:501-566 — result/finish 경로만 persistSession하고 onDestroy는 cancel_scan 후 disposed=true만 설정.
  - src/components/ScanView.svelte:961-977 — cleanup에서 stale local state를 저장할 수 있음.
  - src/components/ScanView.svelte:98-123 — remount는 isScanning을 복원하지만 activeRunId/listener는 새로 연결하지 않음.
  - src/App.svelte:430-449 — 부모가 보존하는 scanId는 base ID이고 실제 backend run ID는 ScanView가 별도로 생성.
- Expected: spec.md:24,33,50-51,134-143,897,1042-1044에 따라 tab 왕복 시 동일 작업의 owner/run ID·progress/result를 소비하거나, 의도적 취소라면 세션을 명시적으로 cancelled/idle로 닫아야 한다. 늦은 결과는 폐기하되 영구 loading 상태는 없어야 한다.
- Actual: Tab A에서 스캔 중 Tab B로 전환하면 A의 onDestroy가 backend를 취소하고, 돌아왔을 때 세션의 isScanning이 true인 동안 새 컴포넌트의 activeRunId는 빈 문자열이다. 자동 재시작 조건(!scanAttempted && !isScanning)도 충족하지 않는다.
- Impact: 탭 왕복만으로 스캔 결과가 사라지고 취소/결과 완료 없이 overlay가 남는다. 최신 스캔 세션 격리·탭 왕복 계약을 충족하지 못한다.
- Suggested Fix: scan lifecycle을 App-level/session store로 올려 {tabId, side, scanId, runId, phase, rootPath, progress, grouping, terminal}을 저장하고 mount 시 listener를 reattach한다. 탭 전환은 작업을 취소하지 않거나, 취소할 경우 부모 상태를 atomically cancelled/idle로 기록한다. ScanView local cleanup은 결과를 running으로 되돌리지 않게 한다.
- Re-audit Method: 실제/가상 Tauri fixture에서 Scan A를 실행 중 Tab B 생성·선택 → A 복귀를 수행하고, A의 run ID/terminal/result가 replay되는지 확인한다. Tab B 취소가 A의 result/progress를 바꾸지 않는지 함께 확인한다.
- Owner: Coder / Architect
- Confidence: High
- Notes: tab-close lifecycle artifact는 이 scan remount 경로를 검증하지 않으므로 본 finding을 닫지 않는다.

### [A01-F002] 파일 hash/identity read 실패가 경고 없이 스캔 결과에서 탈락한다

- Pass: Implementation
- Pattern: IMP-001, IMP-003
- Area: scanner completeness, error/result contract
- Severity: Major
- Status: Needs Fix
- Summary: scanner 병렬 단계가 build_entry(path).ok()를 filter_map으로 감싸므로 파일 metadata/hash/identity 오류가 발생한 항목을 조용히 버린다. 반환 ScanResult.complete와 warnings에는 해당 실패가 반영되지 않는다.
- Evidence:
  - src-tauri/src/engine/scanner.rs:281-335 — cache miss/new path 모두 build_entry(path).ok()를 filter_map에 넣어 Err를 삭제.
  - src-tauri/src/engine/scanner.rs:125-158 — build_entry는 metadata, full hash, identity read에서 오류를 반환할 수 있음.
  - src-tauri/src/engine/scanner.rs:385-397 — complete와 warnings는 grouping outcome만 사용하고 dropped file 수/오류를 추가하지 않음.
  - src-tauri/src/main.rs:753-769 — frontend로 반환 전 path만 serialize하고 누락 이유를 보강하지 않음.
- Expected: spec.md:31-32,967-997,1052와 AI_AUDIT_DOC_STANDARD.md §10에 따라 수집/metadata/read 오류는 complete:false와 명시 warning/error로 표시되어 사용자가 전체 스캔 완료로 오인하지 않아야 한다.
- Actual: 파일 하나가 open/hash/identity에 실패해도 결과에서 없어지고 나머지 파일로 grouping이 계속된다. UI는 scanComplete toast를 표시할 수 있으며 실패 파일 또는 incomplete 원인이 없다.
- Impact: 접근 불가·잠금·지원 불가 파일이 silently missed 된다. exact/heuristic 결과의 completeness와 삭제 판단의 신뢰성이 깨진다.
- Suggested Fix: 병렬 worker에서 Result<FileEntry, ScanFileError>를 수집하고 성공/실패를 분리한다. 실패 수·경로·분류를 bounded warnings에 넣고 complete=false를 반환한다. cache hit도 identity/hash 검증 실패를 동일하게 표면화한다.
- Re-audit Method: 읽기 권한/잠금/metadata 실패 fixture를 포함해 scan 결과의 files, complete, warnings, UI warning 수가 일치하는지 확인한다.
- Owner: Coder
- Confidence: High
- Notes: 이 finding은 특정 OS 오류 재현 없이도 현재 control flow만으로 확정된다.

### [A01-F003] long-path 스캔이 열거 단계의 to_long_path를 hash/metadata 단계에서 잃는다

- Pass: Implementation
- Pattern: IMP-001, BUILD-001
- Area: Windows long path scan reachability
- Severity: Major
- Status: Needs Fix
- Summary: 열거와 일부 작업은 \\?\ resolver를 사용하지만 scanner의 실제 파일 metadata와 full/edge hash open은 plain Path를 사용한다. 따라서 spec이 요구한 260자 초과 스캔이 backend pipeline 전체로 닫히지 않는다.
- Evidence:
  - spec.md:45-51, BUILD_GUIDE.md:130-132 — 모든 backend file I/O와 260자 초과 스캔에 long-path 처리를 요구.
  - src-tauri/src/engine/scanner.rs:74-117 — read_segment의 File::open(path), compute_hashes의 File::open(path)가 to_io_path를 거치지 않음.
  - src-tauri/src/engine/scanner.rs:125-139 — build_entry의 std::fs::metadata(path)도 plain path.
  - src-tauri/src/engine/scanner.rs:170-205 — 수집 단계만 to_io_path를 사용.
  - src-tauri/src/main.rs:4810-4863 — 기존 unit은 low-level UNC create/read/copy/enumerate만 검사하고 scan_path full pipeline은 검사하지 않음.
- Expected: long drive/UNC path의 collect → metadata → edge/full hash → model 반환까지 to_io_path/공통 resolver로 처리되어야 하며, 실패 시 F002처럼 incomplete warning이어야 한다.
- Actual: 260자 초과 파일을 수집한 뒤 hash/metadata open이 plain path에서 실패할 수 있고, 현재 filter_map(...ok())로 그 파일이 경고 없이 빠진다.
- Impact: NAS/백업 드라이브의 깊은 경로가 exact/heuristic 결과에서 누락된다. 문서의 long-path 완료 주장과 실제 scanner consumer가 불일치한다.
- Suggested Fix: scanner의 모든 File::open, metadata, segment read를 to_io_path 또는 공통 I/O resolver로 바꾸고, long-path full scan 회귀 fixture를 추가한다. 실패는 dropped entry가 아니라 incomplete warning으로 반환한다.
- Re-audit Method: 260자 초과 drive/UNC fixture를 실제 scan_path에 넣어 파일 수·full hash·group 결과가 짧은 path와 동일한지 확인한다.
- Owner: Coder / Architect
- Confidence: High
- Notes: 기존 long UNC unit 통과는 scanner full-content 경로의 증거가 아니다.

### [A01-F004] ScanSessionState와 scan IPC의 실제 타입/ID가 최신 고정 계약과 다르다

- Pass: Implementation
- Pattern: IMP-001, IMP-002, IMP-004
- Area: scan model, IPC signature, session persistence
- Severity: Major
- Status: Needs Fix
- Summary: 명세의 ScanSessionState/ScanResult/scanId 계약은 required field와 고정 format을 요구하지만 구현은 legacy scalar/optional 형태를 유지한다. 현재 happy path의 local run guard는 동작하더라도 저장/다른 consumer가 읽을 canonical 계약이 없다.
- Evidence:
  - spec.md:323-381 — rootPath, phase, progress, grouping, errorMessage, completedAtMs, activeScanId 의미와 scan:{tabId}:{side}:{startedAtMs} format.
  - spec.md:239-265 — ScanResult.scanId/tabId/side required string 계약.
  - src/App.svelte:73-117 — createScanSession은 path, isScanning, scanPercent, scanPhase, scanDone 등 legacy scalar를 만들고 phase/progress/grouping/rootPath를 만들지 않음.
  - src/App.svelte:444-449 — base ID가 tabId-side-timestamp이며 scan: prefix가 없음.
  - src/components/ScanView.svelte:444-445,506-510 — 실제 backend run ID를 base ID에 -run-...로 덧붙임.
  - src-tauri/src/main.rs:653-682,772-790 — prepare_scan, cancel_scan, scan_path 인수가 모두 Option<String>이고 engine/model.rs:45-55의 response IDs도 Option.
  - IMPLEMENTATION_SUMMARY.md:57-59는 required string signature를 문서화하지만 구현은 Optional이다.
- Expected: 명세와 구현·consumer가 같은 required session object/ID를 사용하고, 모든 progress/result/cancel이 같은 immutable owner/run key를 사용해야 한다.
- Actual: App persistence와 ScanView local state가 서로 다른 스키마이며 backend가 ID 누락을 허용한다. leftView/rightView도 App.svelte:105-106에서 저장되지만 TabGroup이 실제 view 결정에 소비하지 않는다.
- Impact: remount/replay·향후 consumer·상태 검증이 legacy field에 의존하며 F001과 같은 lifecycle 결함이 재발하기 쉽다. 직접 IPC 호출/누락 인수는 tab isolation 없이 global fallback으로 갈 수 있다.
- Suggested Fix: ScanSessionState를 single source로 정의하고 App/ScanView/Rust/TS 모델을 required field로 맞춘다. scanId를 한 번 생성해 backend run과 결과·이벤트에 그대로 사용하고 Optional/global fallback handler는 제거하거나 별도 legacy surface로 격리한다. 사용하지 않는 leftView/rightView는 제거하거나 실제 consumer를 연결한다.
- Re-audit Method: schema/serialization snapshot과 scan:tab:side:startedAt fixture를 만들어 prepare→progress→grouping→result→cancel/replay 전 단계의 ID와 required fields를 대조한다.
- Owner: Architect / Coder
- Confidence: High
- Notes: 최신 §943 이후 보정 계약이 앞선 legacy completion 표현보다 우선한다.

### [A01-F005] UNC/NAS breadcrumb와 Up이 절대 경로가 아닌 상대 경로를 생성한다

- Pass: Implementation
- Pattern: IMP-001
- Area: UNC path navigation, external-drive/NAS reachability
- Severity: Major
- Status: Needs Fix
- Summary: backend와 tree는 UNC를 \\server\share로 정상 반환하지만 FilePane의 breadcrumb/up reconstruction은 첫 UNC components를 server로 시작한다. validate_path가 절대 경로만 허용하므로 NAS root의 breadcrumb segment와 Up 이동이 항상 거부된다.
- Evidence:
  - spec.md:927-940,957,1038-1055 — external/NAS root와 WebView 일반 UNC serializer를 제품 계약으로 고정.
  - src-tauri/src/main.rs:1038-1044 — \\?\UNC\...를 \\server\share...로 반환.
  - src/components/FilePane.svelte:475-498 — displayPath 후 parts = ...filter(Boolean); drive letter만 특수 처리하고 UNC prefix를 acc에 복원하지 않음.
  - src/components/FilePane.svelte:538-547 — Up도 동일하게 server\share 형태를 만든다.
  - src/components/FilePane.svelte:510-521 → src-tauri/src/main.rs:1048-1060 — validate_path가 생성된 상대 경로를 거부.
  - src-tauri/src/main.rs:4786-4807 — UNC serializer 자체는 unit으로 검사되지만 breadcrumb consumer는 검사하지 않음.
- Expected: UNC breadcrumb segments와 Up이 \\server\share\... 절대 경계를 보존하고, 존재/권한 오류 때 기존 path를 유지하며 localized error를 표시해야 한다.
- Actual: \\server\share\root\child에서 segment path가 server, server\share로 생성되어 절대 경로만 허용됩니다에 도달한다. Tree에서 root를 선택하는 것과 목록을 읽는 것만 가능하고 주소바 생산성 기능이 끊긴다.
- Impact: 명시된 NAS/UNC 정리 목표에서 핵심 탐색 경로가 도달 불능이다. 깊은 경로·상위 이동·breadcrumb 사용자가 기존 folder context를 잃는다.
- Suggested Fix: path parser가 drive/UNC를 별도 root prefix로 보존하도록 구현하고, 모든 reconstructed path는 validate_path 전에 절대성/정규화 검사를 한다. UNC breadcrumb/up regression fixture를 추가한다.
- Re-audit Method: \\server\share\root\child session grant fixture에서 각 breadcrumb segment와 Up을 클릭하고 backend path/active pane path가 정확히 유지되는지 확인한다.
- Owner: Coder
- Confidence: High

### [A01-F006] 검색 중 경로를 바꾸면 이전 root 결과가 새 폴더의 결과 탭으로 소비된다

- Pass: Implementation
- Pattern: IMP-001
- Area: search owner/path generation, result-tab consumer
- Severity: Major
- Status: Needs Fix
- Summary: search response guard는 activeSearchId와 cancelled set만 검사한다. 사용자가 검색 중 또는 결과 탭을 연 채 path를 바꿔도 rootPath/path generation을 검사하거나 검색을 invalidate하지 않아 이전 폴더 결과가 새 path scope 아래 표시된다.
- Evidence:
  - spec.md:651-662,673-690,764-777, 최신 spec.md:1042-1044 — 검색은 tabId+side+searchId와 immutable path/owner를 보존하고 stale 결과를 폐기해야 함.
  - src/components/FilePane.svelte:895-931 — criteria에 rootPath를 넣지만 local activeSearchId만 저장.
  - src/components/FilePane.svelte:934-953 — response 적용 조건은 activeSearchId 또는 cancelled 여부뿐이며 current path/owner generation을 확인하지 않음.
  - src/components/FilePane.svelte:503-508 — navigateTo는 path를 바꾸면서 search를 cancel/clear/invalidate하지 않음.
  - src/components/FilePane.svelte:363-365,891-893 — result tab이 열리면 sourceFiles=searchResults이고 scope label은 현재 path를 반환.
- Expected: 검색 root/path와 current pane owner generation이 일치할 때만 progress/result를 commit한다. 경로 전환은 검색을 취소·invalidate하거나 결과 탭에 원본 root를 고정해 새 folder 결과와 섞이지 않게 해야 한다.
- Actual: A에서 검색을 시작한 뒤 B로 이동해도 searchId가 같으면 A 결과가 sourceFiles로 남고, UI scope는 B로 계산된다. 완료 toast/result 소비도 A/B를 구별하지 않는다.
- Impact: 사용자가 현재 폴더의 검색 결과로 오인하여 잘못된 파일을 copy/delete할 수 있다. 검색의 가장 중요한 범위 계약과 result-tab 의미가 깨진다.
- Suggested Fix: {tabId, side, generation, rootPath, searchId} owner를 저장하고 navigation/path change에서 invalidate + cancel_search를 수행한다. response/progress는 owner와 current path를 모두 일치시킬 때만 commit하며 결과 탭에는 source root를 표시한다.
- Re-audit Method: A/B 두 folder fixture에서 A 검색을 지연시킨 뒤 B로 이동, A 완료, 결과 탭/selection/CRUD CTA를 관찰해 A 결과가 B에 나타나지 않는지 확인한다.
- Owner: Coder / Architect
- Confidence: High

### [A01-F007] icons/Gallery 보기에서 Arrow 및 Shift+Arrow가 선택 모델을 소비하지 않는다

- Pass: Implementation
- Pattern: IMP-001
- Area: Gallery keyboard selection, view-mode parity
- Severity: Major
- Status: Needs Fix
- Summary: list와 ScanView는 Arrow/Shift+Arrow에서 공통 updateSelection을 호출하지만 GalleryView의 Arrow handler는 focus/scroll만 바꾼다. 최신 Explorer baseline의 핵심 Shift+Arrow selection 계약이 icons mode에서 끊긴다.
- Evidence:
  - spec.md:947-955,927-941 — Home/End, Shift+Arrow를 active owner keyboard contract로 고정하고 FilePane/Gallery virtual list에서 offscreen navigation을 요구.
  - src/components/FilePane.svelte:235-277 — list mode는 Arrow와 Shift 상태로 updateSelection을 실행.
  - src/components/GalleryView.svelte:139-173 — Arrow/Home/End는 focusedIndex, scroll, DOM focus만 갱신하고 onItemClick/selection anchor/Shift 처리가 없음.
  - src/components/FilePane.svelte:1732-1744 — icons mode가 위 Gallery consumer를 사용.
  - tests/project-contracts.test.mjs:218-242, tests/virtual-keyboard.test.mjs — handler/logical index 존재만 검사하며 icons selection semantics는 검사하지 않음.
- Expected: icons와 list가 같은 selection model/anchor semantics를 제공하고, offscreen target을 먼저 render한 뒤 focus와 selection을 일관되게 갱신해야 한다.
- Actual: icons mode에서 Arrow 이동은 focus만 이동하며 현재 selectedIds가 유지된다. Shift+Arrow 범위 선택이 생성되지 않는다.
- Impact: 대규모 이미지/파일 정리 시 키보드 사용자가 다중 선택을 만들 수 없고, view mode에 따라 CRUD/scan 후보가 달라진다.
- Suggested Fix: Gallery에 onSelectionMove/anchor를 전달해 FilePane의 updateSelection을 공용으로 호출하고, Shift/Control semantics와 logical index를 함께 처리한다. icons/list 동일 keyboard matrix를 추가한다.
- Re-audit Method: 100k logical gallery fixture에서 Home→Arrow→Shift+Arrow→End를 수행해 selectedIds, anchor, focused index, rendered DOM이 기대 범위를 갖는지 확인한다.
- Owner: Coder
- Confidence: High

### [A01-F008] PaneViewSettings.showPreview가 canonical App/session schema의 기본값에 없다

- Pass: Implementation
- Pattern: IMP-001
- Area: view settings contract, session serialization
- Severity: Minor
- Status: Needs Fix
- Summary: 최신 PaneViewSettings는 showPreview:boolean을 required로 고정했지만 App의 생성/정규화 기본값과 Ribbon fallback은 이 필드를 만들지 않는다. FilePane이 local derived에서 false로 보정하므로 화면은 우연히 동작하지만 session payload가 schema-complete하지 않다.
- Evidence:
  - spec.md:805-813 — mode/showHidden/showExtensions/showItemCheckboxes/showPreview required schema.
  - src/App.svelte:36-43,54-63 — createPaneViewSettings와 normalizePaneViewSettings base에 showPreview 없음.
  - src/components/Ribbon.svelte:27-34 — fallback settings에도 showPreview 없음.
  - src/components/FilePane.svelte:64-84 — FilePane만 Boolean(viewSettings?.showPreview)로 local 보정.
  - src/App.svelte:135-146 — session serialize는 normalize 결과를 그대로 저장.
- Expected: 생성·normalize·serialize·Ribbon fallback·FilePane consumer 모두 동일 required boolean을 갖고 round-trip해야 한다.
- Actual: 첫 생성/복원 payload에서 showPreview key가 빠질 수 있고, component local default에 의존한다. 이후 toggle된 값만 patch로 생긴다.
- Impact: 설정 snapshot/schema validator 및 향후 다른 pane consumer에서 undefined를 false인지 누락인지 구별할 수 없다. session migration drift가 생긴다.
- Suggested Fix: canonical create/normalize에 showPreview:false를 추가하고 settings round-trip test를 만든다.
- Re-audit Method: 빈 session, legacy session, preview on/off session을 serialize→restore하여 다섯 key가 항상 존재하고 좌우 pane/tab 간 격리되는지 확인한다.
- Owner: Coder
- Confidence: High

### [A01-F009] Preview thumbnail 요청 크기가 동결된 120×120 계약과 다르다

- Pass: Implementation
- Pattern: IMP-001, IMP-003
- Area: Preview/Gallery API contract
- Severity: Minor
- Status: Needs Fix
- Summary: spec은 120×120을 gallery와 preview thumbnail 규격으로 고정했지만 Gallery는 120×120, PreviewPane은 400×300을 요청한다. backend는 caller width/height를 그대로 cache key에 포함하므로 서로 다른 규격이 실제 payload/cache로 분기된다.
- Evidence:
  - spec.md:785-793,797-803 — THUMBNAIL_SIZE=120px x 120px 및 get_thumbnail 계약.
  - src/components/GalleryView.svelte:84-86 — get_thumbnail width:120,height:120.
  - src/components/PreviewPane.svelte:75-87 — get_thumbnail width:400,height:300.
  - src-tauri/src/main.rs:3159-3167 — width/height가 thumbnail cache key에 포함되어 두 규격을 별도 생성.
  - tests/project-contracts.test.mjs:125-144,290-293 — concurrency/semaphore만 검사하고 preview dimensions는 검사하지 않음.
- Expected: 문서의 120×120 규격을 모든 preview/gallery consumer가 사용하거나, Preview의 별도 해상도 요구를 명시적으로 spec에 동결하고 테스트해야 한다.
- Actual: 구현은 400×300 결과를 요청하여 동결 수치와 consumer가 어긋난다.
- Impact: payload/cache 비용과 화면 비율이 계약과 다르며, completion claim을 재현할 때 어떤 thumbnail 규격을 검증해야 하는지 모호하다.
- Suggested Fix: 120×120으로 통일하거나 Preview 전용 규격을 문서/타입/예산에 추가하고 dimensions regression test를 고정한다.
- Re-audit Method: Preview/Gallery 호출 payload, backend cache key, rendered bitmap dimensions를 같은 fixture에서 대조한다.
- Owner: Architect / Coder
- Confidence: High

### [A01-F010] 다국어 UI에 Folder와 files 고정 문자열이 남아 있다

- Pass: Implementation
- Pattern: IMP-001
- Area: i18n consumer completeness
- Severity: Minor
- Status: Needs Fix
- Summary: 5개 locale dictionary와 key-set 검사는 존재하지만 실제 user-facing label 일부가 dictionary를 우회한다. 한국어/일본어/중국어 선택 후에도 해당 labels가 영어로 남는다.
- Evidence:
  - AGENTS.md §6.4, §8.1, spec.md:385-389 — UI 문자열 외부화/i18n 원칙.
  - src/components/FilePane.svelte:443-447 — displayType가 directory type에 Folder를 직접 반환.
  - src/components/ScanView.svelte:1195-1200 — group metadata에 item.fileCount files를 직접 렌더링.
  - src/lib/i18n.svelte.js:5-513 — locale dictionary는 folder/items key를 제공.
  - tests/project-contracts.test.mjs:12-23,25-51 — locale key equality와 한국어 hardcode만 검사하여 영어 고정 label을 놓침.
- Expected: 모든 user-facing label이 t() 또는 locale-aware formatter를 통해 현재 언어로 렌더링되어야 한다.
- Actual: Folder type과 group count가 영어로 표시된다.
- Impact: 다국어 기능의 실제 소비 정합성이 깨지고, static key-set PASS가 UI locale completeness를 보장하지 않는다.
- Suggested Fix: displayType에서 t("folder")를 사용하고 group count용 items/plural key를 추가한다. 모든 locale에서 실제 rendered labels를 검사하는 test를 추가한다.
- Re-audit Method: 5개 locale에서 FilePane directory type과 ScanView group header를 실제 render snapshot/GUI로 대조한다.
- Owner: Coder
- Confidence: High

### [A01-F011] candidateHash가 생성·직렬화되지만 candidate 축소/어떤 UI consumer에도 사용되지 않는다

- Pass: Implementation
- Pattern: IMP-001, DOC-BACKFILL-001
- Area: heuristic data field consumer chain
- Severity: Minor
- Status: Needs Fix
- Summary: candidateHash는 model/cache/ScanResult에 실어 보내지만 similarity candidate generation은 token index만 사용하고 frontend도 이 필드를 읽지 않는다. 최신 계약이 candidate hash를 heuristic 후보 축소 전용으로 명시하므로, 현재는 의미 없는 IPC/cache payload가 된다.
- Evidence:
  - spec.md:967-995 — candidateHash는 앞/뒤 segment heuristic 전용이며 edge/candidate hash는 후보 축소에만 사용한다고 규정.
  - src-tauri/src/engine/scanner.rs:93-117,141-158 — candidate/head/tail hash를 계산·FileEntry에 저장.
  - src-tauri/src/engine/model.rs:4-31 — candidate_hash를 candidateHash로 직렬화.
  - src-tauri/src/engine/similarity.rs:206-280 — candidate pair는 token index/list와 size ratio만 사용; candidate_hash 참조 없음.
  - rg candidateHash 결과 — spec.md/fixtures와 model 외 frontend consumer 없음.
- Expected: field를 실제 candidate pruning에 사용하고 비용/완전성 warning을 검증하거나, 사용하지 않는다면 model/cache/문서에서 제거해 contract를 단순화해야 한다.
- Actual: 파일마다 값을 계산하고 전송하지만 소비되지 않는다. head/tail은 score heuristic에서 사용되나 candidateHash는 dead field다.
- Impact: 대용량 scan payload/cache와 유지보수 비용이 증가하며, field가 heuristic completeness를 보장한다는 오해를 만든다.
- Suggested Fix: 의도된 후보 축소 알고리즘으로 연결하고 pair budget/incomplete 기준을 테스트하거나, field 제거와 spec fixture 정리를 결정한다. 새 요구사항을 임의로 추가하지 말고 architect가 선택을 기록한다.
- Re-audit Method: candidateHash의 producer→consumer 참조를 재검색하고, 동일 fixture에서 candidate pair 수·warning·group 결과가 계약과 일치하는지 검증한다.
- Owner: Architect / Coder
- Confidence: High
- Notes: 이는 dead field/drift finding이며 Explorer non-goal을 결함으로 만들지 않는다.

### [A01-F012] 동일 볼륨 move 성공 후 FileOpResult.totalBytes가 0으로 반환된다

- Pass: Implementation
- Pattern: IMP-001
- Area: CRUD result contract / progress consumer
- Severity: Minor
- Status: Needs Fix
- Summary: same-volume rename 성공 branch가 rename 이후 원본 경로 metadata를 읽어 size를 계산한다. 원본은 이미 없어 unwrap_or(0)가 되고, total_bytes/final progress와 paste toast가 0 B를 표시한다.
- Evidence:
  - spec.md:1024-1039 — FileOpResult.totalBytes와 completed path를 UI 후속 상태의 contract로 정의.
  - src-tauri/src/main.rs:2431-2443 — rename 후 src.metadata().map(...).unwrap_or(0)로 size/bytes_done/total_bytes를 기록.
  - src/components/FilePane.svelte:1169-1174 — paste 완료 toast가 result.totalBytes를 표시.
  - src-tauri/src/main.rs:2542-2554 — move 완료 event도 갱신된 bytes_done를 전송.
- Expected: rename 전 측정한 source size 또는 metadata snapshot을 사용해 successful move의 totalBytes/bytesDone을 실제 처리량으로 반환한다.
- Actual: same-volume file move는 success/completed path는 맞아도 0 B 결과가 될 수 있다. copy+delete fallback과 branch별 result 의미가 다르다.
- Impact: 사용자 progress/완료 요약과 telemetry가 잘못되고, caller가 totalBytes를 후속 판단에 사용하면 branch-dependent behavior가 생긴다.
- Suggested Fix: rename 전에 source size를 보존하고 success branch에서 그 값을 사용한다. same-volume directory size semantics도 contract에 명시한다.
- Re-audit Method: 동일 volume single file/dir move에서 result success, completedPaths, totalBytes, final progress와 UI toast를 대조한다.
- Owner: Coder
- Confidence: High
- Notes: copy/move의 충돌·rollback 안전성 자체가 아니라 반환 계약/consumer만 기록했다.

### [A01-F013] legacy archive-info 문서와 실제 도달 가능한 ZIP 기능이 서로 다르다

- Pass: Implementation
- Pattern: IMP-004, DOC-BACKFILL-001
- Area: archive scope/documentation/permission consumer
- Severity: Minor
- Status: Needs Fix
- Summary: 최신 제품 계약은 ZIP 생성/해제만 지원하고 RAR/7z/TAR는 아이콘 분류, Share UI는 비목표다. 그러나 README는 ZIP/JAR/APK 내용 표시를 사용자 기능으로 주장하고, get_zip_info는 handler에만 남고 main WebView permission/frontend consumer에는 없다. 구현 요약도 존재하지 않는 SearchPanel.svelte, DetailsPane.svelte, cancel_advanced_search를 책임표로 남겼다.
- Evidence:
  - spec.md:943-961 — 최신 archive/Share baseline: ZIP create/extract only, actual Windows Share 없음.
  - README.md:123-124,241-242 — ZIP/JAR/APK content display를 Archives 기능으로 노출.
  - src-tauri/src/main.rs:2690-2776 — get_zip_info는 ZIP 계열 확장자를 파싱하지만 sync handler로만 존재.
  - src-tauri/src/main.rs:3950-3978, src-tauri/permissions/allow-custom-commands.json — handler 등록과 permission allow 집합에서 get_zip_info가 제외됨.
  - frontend rg cmd("get_zip_info") — 호출 consumer 없음.
  - IMPLEMENTATION_SUMMARY.md:136-139 — 존재하지 않는 SearchPanel.svelte, DetailsPane.svelte, cancel_advanced_search를 Phase 4 책임/산출물로 기재.
- Expected: user docs, source-of-truth responsibility table, handler, permission, frontend consumer가 최신 ZIP-only contract를 같은 범위로 표현해야 한다. 코드에만 남은 legacy는 intentional-but-undocumented 또는 orphan으로 분류해야 한다.
- Actual: 사용자는 archive-info/JAR/APK 내용 표시를 기대할 수 있지만 UI에서는 호출되지 않고 permission도 없다. summary의 file/API map도 현재 source tree와 맞지 않는다.
- Impact: 기능 도달성/지원 형식/검증 대상을 잘못 안내하고, 완료 주장과 실제 consumer coverage를 추적하기 어렵다.
- Suggested Fix: ZIP-only scope로 README/summary/design docs를 갱신하고 get_zip_info를 제거할지 별도 trusted surface로 문서화할지 결정한다. 존재하지 않는 파일/API 책임표를 실제 FilePane/PreviewPane/PropertiesDialog/search 구현으로 보정한다. Share/비목표를 다시 노출하지 않는다.
- Re-audit Method: docs→handler→permission→frontend call graph를 재검색하고, ZIP 생성/해제만 사용자 문서와 UI에 남는지 확인한다.
- Owner: Architect / Coder
- Confidence: High
- Notes: 이 finding은 Explorer 전체 parity 요구가 아니라 현재 문서가 주장하는 기능과 실제 도달 가능한 consumer의 불일치다.

## 7. Uncertainties and Clarifications Needed

- spec.md의 §10/§11 초기 타입과 §943 이후 보정 계약 사이에 legacy field 표현이 남아 있다. 본 보고서는 최신 보정이 명시적으로 우선한다고 보고 F004를 기록했다. Architect가 compatibility policy를 유지하려면 required/legacy 경계를 별도 문서화해야 한다.
- candidateHash를 실제 heuristic candidate pruning에 연결할지 제거할지는 설계 결정이 필요하다. 단일 코드 조각만으로 새 알고리즘 요구를 창작하지 않고 F011을 contract gap으로 남겼다.
- PreviewPane의 400×300은 UX 의도일 수 있으나 현재 문서의 120×120 동결 수치와 충돌한다. 별도 Preview 해상도 정책을 승인하지 않는 한 F009가 유효하다.
- get_zip_info는 spec §10에 내부 Rust command로 남아 있고 최신 Explorer matrix는 ZIP 작업만 사용자 계약으로 둔다. 내부 trusted/CLI-only surface인지, 코드 잔재인지 확정이 필요하다.
- 기존 artifacts에는 package/tab-close/physical gate 결과가 있으나 A01이 확인해야 할 scan remount, search path invalidation, UNC breadcrumb, Gallery Shift+Arrow, locale rendered labels의 runtime artifact는 확인하지 못했다. 해당 영역은 Not Covered/re-audit 대상이다.
- npm test는 package.json상 Node tests/*.test.mjs만 실행하고 Rust #[cfg(test)]는 실행하지 않는다. CI가 Rust suite를 선언하지만 이번 A01은 실행하지 않았고, 정적 test presence를 실행 PASS로 사용하지 않았다.

## 8. Perspective Decision

**A01 Implementation Contract Decision: HOLD / Needs Fix**

Major 기능 계약이 남아 있다(F001–F007). 특히 스캔 결과 completeness, 탭 왕복 lifecycle, UNC/NAS navigation, 검색 scope, icons keyboard selection은 현재 UI→IPC→backend consumer 경로에서 요구 상태와 실제 상태가 다르다. 따라서 A01 관점에서 PASS, PASS WITH KNOWN RISKS 또는 완료 주장을 할 수 없다. F008–F013은 schema/i18n/document/result contract의 추가 수정 항목이다.

Coverage가 없는 runtime 영역은 기각하지 않았으며, parent 통합 보고서에서 Not Covered 또는 직접 재검증 대상으로 유지해야 한다. Explorer 비목표는 본 결정의 차단 사유로 사용하지 않았다.

### Coder Handoff

C:\LocalDev\rust\MDI_Cleaner\docs\multi_audit\2\sub_audit_01_contract.md를 먼저 읽고, 각 finding을 최신 spec.md와 실제 코드/consumer에 대조하여 우선순위대로 수정하세요. 계약 변경이 필요하면 관련 문서를 먼저 갱신하고, 수정 후 Node/Rust 테스트·build·runtime/E2E와 A01 finding ID별 재감사 증거를 기록하세요.
