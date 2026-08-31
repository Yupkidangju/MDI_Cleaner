# Final Multi-Audit Report — MDI Cleaner 파일 관리자 기본 체급 감사

## 1. Audit Metadata

- 감사 순번: `1`
- 감사일: `2026-08-31` (Asia/Seoul)
- 프로젝트: `MDI Cleaner 2.1.0-alpha.7`
- 프로젝트 루트: `C:\LocalDev\rust\MDI_Cleaner`
- 감사 모드: `AI_AUDIT_DOC_STANDARD.md` 기반 멀티 감사
- 사용자 목표: Windows 11 파일 탐색기 수준의 기본 기능, 키보드·선택 단축키, 파일 작업 신뢰성·안전성, 마우스·키보드 조작 완성도를 검증하고 파일 관리자의 기본 체급을 높일 개선 기준을 확정
- 최종 판정: **HOLD**
- 집계: **Critical 2건, Major 11건, Minor 1건**
- 소스·제품 문서 수정: 없음. 감사 산출물만 `docs/multi_audit/1/`에 추가함.

## 2. User Goal and Decision Basis

### 2.1 네 가지 질문에 대한 직접 답변

| 사용자 질문 | 판정 | 핵심 근거 |
| --- | --- | --- |
| Windows 11 파일 탐색기 수준의 기능 동등성 | **아니오** | 목록·Breadcrumb·Quick access·검색·보기·미리보기·ZIP·복사/이동의 뼈대는 있으나 파일 열기, 표준 탭·탐색 단축키, 깊은 트리, 실제 Undo, 신뢰 가능한 충돌/덮어쓰기 등 기본 흐름이 빠져 있다. 프로젝트 `spec.md`도 전체 복제가 아니라 선별 이식을 선언한다. |
| 키보드 및 파일 선택 단축키 정상 동작 | **부분 통과** | 실제 release smoke에서 `Ctrl+A`, `F2`, `Escape`, FilePane의 `Shift+F10`은 동작했다. 그러나 `Shift+Arrow`, `Alt+D`, `Alt+Up`, `Alt+Enter`, `Ctrl+T`는 기대 동작을 만들지 않았고 `Ctrl+N`은 Windows 표준과 다른 새 폴더로 연결된다. |
| 파일 관리 자체의 신뢰성과 안전성 | **통과 불가** | staging·job별 progress/cancel·휴지통·경로 scope·ZIP slip 방어는 양호하다. 반면 부분 해시 오분류→자동 선택→삭제와 트리 보호 루트 무확인 삭제라는 Critical 경로가 존재한다. |
| 마우스 드래그·클릭과 키보드 완전 지원 | **아니오** | 마우스 선택·우클릭 메뉴·F2 편집은 기본 동작한다. Gallery/동일 패널 DnD, modifier 의미, 활성 패널 라우팅, 모달 포커스, 탭·분할기·정렬 헤더·동적 상태 접근성이 불완전하다. |

### 2.2 외부 기준

- Microsoft는 File Explorer를 파일과 폴더를 찾고, 열고, 정리하고, 관리하는 도구로 설명하며 Quick access, 공유, Cut/Paste, 여러 보기, Compact view, 검색, 드라이브·네트워크 위치를 제공한다: [File Explorer in Windows](https://support.microsoft.com/en-us/windows/experience/fileexplorer/file-explorer-in-windows).
- 공식 File Explorer 단축키에는 `Alt+D`, `Ctrl+E/F`, `Ctrl+Shift+N`, `Ctrl+T/W/Tab`, `Alt+P`, `Alt+Enter`, `Alt+Left/Right/Up`, `Home/End`, `Shift+Arrow`, `Shift+F10`과 drag modifier가 포함된다: [Keyboard shortcuts in Windows](https://support.microsoft.com/en-us/windows/keyboard-shortcuts-in-apps-139014e7-177b-d1f3-eb2e-7298b2599a34).
- 보조 기술 기준은 `F6`, 콘텐츠 창 Enter 열기, Alt 탐색, Ctrl/Shift 다중 선택과 탐색 창의 tree semantics를 설명한다: [Use a screen reader to explore and navigate File Explorer](https://support.microsoft.com/en-US/accessibility/windows/use-a-screen-reader-to-explore-and-navigate-file-explorer-in-windows).
- Windows 11 24H2의 기본 보관 파일 범위는 ZIP 외 RAR, 7z, TAR를 포함한다: [Zip and unzip files](https://support.microsoft.com/en-us/windows/zip-and-unzip-files-f6dde0a7-0fec-8294-e1d3-703ed85e7ebc).
- junction·mount point를 포함한 Windows reparse point는 별도 hard boundary로 취급했다: [Microsoft Learn — Reparse points](https://learn.microsoft.com/en-us/windows/win32/fileio/reparse-points).

### 2.3 프로젝트 기준과 사용자 목표의 관계

`spec.md:547-572`는 Explorer 전체 복제가 아니라 MDI Cleaner의 로컬 정리 목적에 필요한 기능을 선별 이식한다고 선언한다. 따라서 OneDrive, Microsoft 365, Shell 확장 전체 호환은 결함으로 단정하지 않았다. 다만 이번 사용자가 “Windows 11 수준의 기본 기능 동등성”을 새 비교 기준으로 요청했으므로, 파일 열기·표준 키보드·선택·탭·안전한 삭제·복사/이동처럼 기본 체급에 속하는 항목은 현재 계약의 비목표로 면제하지 않았다.

## 3. Scope and Exclusions

### 포함 범위

- 제품·설계·빌드·감사 기준 문서와 변경 이력
- Svelte UI 전체 주요 컴포넌트와 전역 상태·입력·가상화 유틸리티
- Rust/Tauri IPC, 경로 scope, 스캔·해시·캐시·유사도, 복사·이동·삭제, 검색·속성·썸네일·ZIP
- capability, permission, CSP, package/Cargo dependency, CI와 build script
- Node/Rust 테스트, debug/release 빌드 게이트, dependency audit
- 패키지된 release 앱의 비파괴 UI smoke

### 제외·미실행 범위

- `node_modules`, `target`, `dist`, `.git`, 생성 schema·아이콘 내부
- 실제 사용자 데이터의 삭제·이동·덮어쓰기, 실제 휴지통 복원
- 관리자 권한이 필요한 exact Windows file/directory symlink 생성
- 관리 공유가 필요한 260자 초과 UNC 행동 테스트의 이번 직접 재실행
- NSIS 실제 설치·제거 및 외장 드라이브 unplug/replug 공격 시나리오
- 100k 실제 파일 스캔의 이번 신규 DevTools trace. 기존 실행 로그는 보조 증거로만 사용했다.

파괴적 E2E를 실행하지 않은 범위는 정상으로 간주하지 않았다. 코드·두 개 이상의 독립 보고서·기존 테스트·현재 런타임 smoke로 판정하고, OS 권한이 필요한 행동은 잔여 불확실성으로 유지했다.

## 4. Work-Surface Inventory

| 작업면 | 주요 파일·경로 | 조사 결과 |
| --- | --- | --- |
| 제품 계약 | `spec.md`, `designs.md`, `README.md`, `BUILD_GUIDE.md`, `IMPLEMENTATION_SUMMARY.md`, `DESIGN_DECISIONS.md` | 선별 Explorer 이식과 완료 주장이 혼재하며 Undo·검색·Share·성능 수치에 drift가 있음 |
| 앱 상태·탭 | `src/App.svelte`, `TabGroup.svelte`, `Ribbon.svelte`, `MenuBar.svelte` | 탭/패널 상태와 세션 복원은 있으나 keyboard/active-command ownership이 불완전 |
| 파일 패널 | `FilePane.svelte` 약 2,195행, `FolderTree.svelte`, `GalleryView.svelte`, `PreviewPane.svelte` | 핵심 CRUD·보기·검색 뼈대 존재, stale request·DnD·선택·트리 깊이·파일 열기 간극 |
| 스캔 결과 | `ScanView.svelte` 약 1,501행 | 자동 선택·삭제·전역 키·전체 DOM 렌더가 핵심 위험 |
| 모달·진행 | `ConfirmDialog`, `ConflictDialog`, `PropertiesDialog`, `FileOpProgress`, `ContextMenu` | 최소 role 일부 존재, focus trap·job correlation·live status 부족 |
| Rust 파일 작업 | `src-tauri/src/main.rs` 약 3,814행 | job별 staging/cancel과 일부 자원 한도는 양호, 경로·동시성·삭제·move·archive gap 존재 |
| 중복 분석 | `engine/scanner.rs`, `similarity.rs`, `cache.rs`, `model.rs` | 부분 해시를 exact로 사용하고 초 단위 cache를 destructive flow에 재사용 |
| 테스트·CI | `tests/*.test.mjs`, Rust inline tests, `.github/workflows/quality.yml` | 현재 gate는 green이나 UI 행동·동시 conflict·destructive identity·패키지 runtime을 검증하지 않음 |
| 공급망·패키징 | `package*.json`, `Cargo.*`, `build.ps1`, Tauri config/permissions | npm 취약점 0, Rust 취약점 0이나 allowed warning 21; release script 정책과 artifact assertion 보강 필요 |

## 5. Agent Allocation and Rationale

사용자 질문을 서로 독립적인 다섯 축으로 분리했다.

| Agent | Perspective | 배정 이유 |
| --- | --- | --- |
| A01 | Windows 11 Explorer 동등성 | 공식 Windows 기능과 프로젝트 계약·구현을 직접 매핑 |
| A02 | 입력·단축키·선택·접근성 | 마우스/키보드 완전 지원 여부와 focus/ARIA를 독립 검증 |
| A03 | 엔지니어링 신뢰성·데이터 무결성 | 실제 호출자→IPC→파일 시스템→후속 상태를 추적 |
| A04 | 보안·경로·파괴적 작업 | renderer/path/reparse/grant/resource/delete trust boundary를 독립 검증 |
| A05 | 성능·동시성 | 100k, 가상화, worker, event backpressure, job lifetime을 독립 검증 |

파일·경로·데이터 무결성은 A03과 A04에 중복 배정했다. 부분 해시 Critical은 A03에서 처음 발견된 뒤 Coverage Gap 규칙에 따라 A04 보완 감사를 추가해 두 독립 증거로 닫았다.

## 6. Immutable Source Report Manifest

- Final manifest: `C:\LocalDev\rust\MDI_Cleaner\docs\multi_audit\1\source_report_manifest.json`
- Manifest SHA-256: `dfa5b49ebd0715a8648f73988163f208195fa156b063e583ec8546408b9c6d82`
- Hash sidecar: `C:\LocalDev\rust\MDI_Cleaner\docs\multi_audit\1\source_report_manifest.sha256.json`
- Missing source reports: `[]`

| Report | Perspective | SHA-256 | Completion | Supplement Of |
| --- | --- | --- | --- | --- |
| `sub_audit_01_explorer_parity.md` | Explorer parity | `7b87f6e592ab7e48df140617f1a445ff7793bfe94e697b0ddf5cfbbd3ea25261` | Complete/Sealed | None |
| `sub_audit_02_interaction_shortcuts.md` | Interaction/shortcuts | `751ace21a8c36cc27e0b6f427b6f10cc28efee26c131198a94a25d7b5ac5732f` | Complete/Sealed | None |
| `sub_audit_03_engineering_reliability.md` | Engineering/reliability | `6428e8ff3e77fcb9937ccc15093acdbc1cfbf8edea7ce84fbd2eb3ed56f6f7fd` | Complete/Sealed | None |
| `sub_audit_04_security_safety.md` | Security/safety | `c1b68d115d7ccdfd1ed2abb804689738c9b837fb1636db985acf00fa5a7cb653` | Complete/Sealed | None |
| `sub_audit_04_security_safety_supplement_1.md` | Exact-hash/delete gap | `b8148cc2ff1e9ace40a6da9182315214afd0b94592149ea35f00e78fb07525cd` | Complete/Sealed | `sub_audit_04_security_safety.md` |
| `sub_audit_05_performance_concurrency.md` | Performance/concurrency | `c62b4a7849df354c4e3ecb538547307f299619a8d6d4603fc125087a93fb4f8c` | Complete/Sealed | None |

## 7. Evidence and Commands

### 7.1 메인 직접 실행 결과

| 검증 | 결과 |
| --- | --- |
| `npm.cmd test` | PASS — 24/24 |
| `npm.cmd run build` | PASS — Vite 150 modules, JS gzip 65.49 kB, CSS gzip 7.24 kB |
| `cargo test --all-targets` | PASS — 25 passed, 2 ignored |
| `cargo test --release --all-targets` | PASS — 25 passed, 2 ignored |
| `cargo check --all-targets` | PASS |
| `cargo fmt --all -- --check` | PASS |
| debug Clippy `-D warnings` | PASS |
| release Clippy `-D warnings` | PASS |
| `npm audit --audit-level=high --json` | PASS — 0 vulnerabilities |
| `cargo audit --file src-tauri/Cargo.lock` | 취약점 오류 0, allowed warning 21 |
| Windows target dependency reachability | `glib`은 Windows target tree에서 없음; `rand 0.7/0.8`은 build dependency, `bincode 1.3.3`은 direct runtime dependency |
| `git diff --check` | PASS — 내용 오류 없음, 향후 CRLF 변환 warning만 존재 |
| strict UTF-8 decode | PASS — 조사 텍스트 86개 |

### 7.2 비파괴 release UI smoke

패키지된 `src-tauri/target/release/mdi-cleaner-backend.exe`를 실행하고 Desktop을 읽기 전용으로 탐색했다. 사용자 파일을 삭제·이동·덮어쓰지 않았다.

| 동작 | 관측 결과 |
| --- | --- |
| Desktop tree click, row click | 목록 로드와 1개 선택 정상 |
| `Ctrl+A` | 4/4 선택 정상 |
| `Escape` | 선택 해제 정상 |
| `F2` 후 `Escape` | 인라인 이름 편집 진입 후 실제 이름 변경 없이 취소 정상 |
| `Shift+F10` | FilePane 컨텍스트 메뉴 열림. A01의 “전면 미지원” 주장은 이 범위에서 반증됨 |
| `Shift+ArrowDown` | 선택 수가 1로 유지되어 범위 선택 미동작 |
| `Alt+D` | 주소창 포커스 이동 없음 |
| `Ctrl+T` | 새 탭 생성 없음 |
| `Alt+Up` | 상위 폴더 이동 없음 |
| 선택 후 `Alt+Enter` | 속성 다이얼로그 열림 없음 |

### 7.3 작업 트리 무결성

- 감사 시작 시 `git status --porcelain=v1`의 LF-joined SHA-256: `2a7dfebf12e2783b025630246c893d16e3468457e7233bfdab272f1e7c28e92b`
- 최종 보고서 작성 직전 감사 출력 경로를 제외한 동일 상태 SHA-256: `2a7dfebf12e2783b025630246c893d16e3468457e7233bfdab272f1e7c28e92b`
- 기존 dirty worktree는 사용자 소유 상태로 보존했다. 예상하지 않은 source/config/product-doc 변경은 발견되지 않았다.

## 8. Coverage Gap Check

| Work Surface / Audit Question | Assigned Agents | Evidence | Coverage | Follow-up |
| --- | --- | --- | --- | --- |
| Windows 11 기본 기능 동등성 | A01, A02 | Microsoft 공식 기준, 문서·소스, release smoke | Covered | FIN-F007/F012 |
| 키보드·선택 단축키 | A01, A02, A03, A04 | handler/DOM wiring, 실제 shortcut smoke | Covered | FIN-F003/F007/F008 |
| 마우스 click/context menu/DnD | A01, A02, A04 | 소스와 실제 click/Shift+F10; 파괴적 DnD는 미실행 | Covered, destructive runtime residual | FIN-F004/F008 |
| 삭제·Undo·데이터 무결성 | A01, A03, A04 + supplement | scanner→group→auto-select→delete, tree→delete_items | Covered by 2+ independent reports | FIN-F001/F002/F009 |
| copy/move 충돌·취소·rollback | A03, A04, A05 | job/event/copy/delete 호출 경로, 단위 gate | Covered | FIN-F004/F011 |
| 경로·grant·reparse·UNC | A03, A04 | path/canonical/reparse source, unit tests와 ignored status | Covered; privileged exact behavior partially covered | FIN-F005 |
| 성능·100k·동시성 | A03, A05 | 알고리즘 상한, DOM/source, 기존 로그, 현재 unit/build | Covered; current 100k trace unavailable | FIN-F010/F011/F013 |
| archive·resource safety | A01, A04, A05 | ZIP staging/enclosed_name/limits/free-space gap | Covered | FIN-F006/F012 |
| 빌드·의존성·패키징 | A03, A04, 메인 | debug/release gates, audits, CI/build script | Covered; installer install/uninstall excluded | FIN-F013/F014 |
| 문서·구현 정합성 | A01, A03, A04, A05 | spec/design/README/build-guide/source | Covered | FIN-F009/F012/F014 |

핵심 질문의 `Not Covered` 항목은 없다. 권한이 필요한 exact symlink·UNC 장경로와 실제 파괴적 작업은 잔여 불확실성으로 남지만, 이미 Critical/Major source 증거가 확인되어 PASS 계열 판정에는 영향을 주지 않는다.

## 9. Canonical Findings

### [FIN-F001] 부분 해시·초 단위 캐시가 고유 파일을 exact duplicate로 만들고 자동 삭제 후보로 전달함

- Sources: A03 `A03-F002`; A04 supplement `A04-SUP1-F001~F005`
- Areas: 중복 분석, cache, 자동 선택, 삭제
- Severity: **Critical**
- Status: **Needs Fix**
- Summary: `hash`는 전체 파일이 아니라 앞·뒤 각 4KiB를 합친 signature다. 같은 edge를 가진 파일은 중간 내용이 달라도 Phase 1에서 size 확인 없이 union되고 score 1.0이 된다. cache는 초 단위 mtime+size만 비교하며 ScanView는 full-content/file-identity 재검증 없이 그룹당 하나를 제외한 나머지를 선택해 `delete_files`로 전달한다.
- Verified Evidence: `scanner.rs:91-102`, `similarity.rs:146-167`, `cache.rs:119-135`, `ScanView.svelte:550-641`, `main.rs:705-723`을 메인이 직접 재확인했다.
- Expected Basis: exact duplicate와 heuristic candidate를 분리하고 destructive action 직전에 현재 파일 identity/content를 검증해야 한다.
- Actual: `P(4KiB)+M1+S(4KiB)`와 `P+M2+S`가 결정적으로 같은 hash 입력을 가지며 exact group이 된다.
- Impact: 고유 파일이 중복으로 오인되어 대량 삭제 후보가 될 수 있다.
- Required Action: edge hash를 candidate-only로 변경하고 exact group에는 전체 streaming hash/byte verification을 사용한다. cache에 고해상도 FILETIME·volume/file ID를 포함하고 delete API가 expected identity/full verification을 재검증하도록 한다. `exactVerified` 상태가 없는 그룹은 auto-select 대상에서 제외한다.
- Re-audit Method: same-edge/different-middle 동일·상이 size, same-second same-size mutation, scan 후 path 교체 fixture를 모두 실행해 exact group·auto-select·delete가 거부되는지 확인한다.
- Synthesis Rationale: 독립적인 엔지니어링 보고서와 보안 보완 보고서가 같은 호출 경로를 확인했고 메인 재검증에서도 반증되지 않았다.

### [FIN-F002] FolderTree가 보호 루트까지 확인 없이 삭제하고 실패 결과를 성공으로 표시함

- Sources: A01 `A01-F005`; A02 `A02-F006`; A04 `A04-F010`
- Areas: Tree context menu, destructive confirmation, root protection
- Severity: **Critical**
- Status: **Needs Fix**
- Summary: root와 child가 같은 context menu를 사용하며 Delete는 ConfirmDialog 없이 `delete_items([nodePath])`를 즉시 호출한다. backend는 standard/session root 자체를 금지하지 않고 FolderTree는 `FileOpResult.errors`를 읽지 않은 채 성공 toast를 표시한다.
- Verified Evidence: `FolderTree.svelte:363-380`과 `main.rs:2190-2240`을 메인이 직접 재확인했다. FilePane의 확인 경로와도 대조했다.
- Expected Basis: 모든 destructive entrypoint는 공통 확인·대상 요약·protected-root backend guard·정확한 결과 표시를 가져야 한다.
- Actual: Desktop/Documents/Downloads 또는 session root 자체도 한 번의 메뉴 선택으로 휴지통 호출 경로에 들어간다.
- Impact: 오클릭 한 번으로 대규모 사용자 폴더가 이동될 수 있고 실제 실패도 성공으로 오인된다. 앱 내 Undo도 없다.
- Required Action: backend에서 standard/session root 자체 삭제를 기본 거부하고, 모든 tree delete를 공통 confirm/delete service로 통합한다. item별 success/error를 표시하고 실제 restore 정책을 연결한다.
- Re-audit Method: mock protected roots와 temp child fixture에서 cancel 시 command 0회, root confirm 시 backend 거부, child confirm 시 정확한 item 결과를 검증한다.
- Synthesis Rationale: 세 보고서가 독립적으로 확인했다. 휴지통이라는 이유만으로 데이터 손상 위험을 낮추지 않았고, root 범위·무확인·Undo 부재의 결합을 Critical로 상향했다.

### [FIN-F003] 활성 패널·focus·view 수명과 파일 명령 대상이 일치하지 않음

- Sources: A02 `A02-F003,F005`; A03 `A03-F012,F013`; A04 `A04-F008,F009`
- Areas: global keyboard, active pane, Ribbon command dispatch
- Severity: **Major**
- Status: **Needs Fix**
- Summary: 양쪽 ScanView는 active guard 없이 window keydown을 모두 수신한다. 검색 input에서도 FilePane/ScanView 파일 단축키가 실행될 수 있다. checkbox/contextmenu/keyboard focus가 activePane을 갱신하지 않으며 `window.__mdi_fileOps`는 unmount/ScanView 전환 후 stale closure로 남는다.
- Verified Evidence: `ScanView.svelte:784-854`, `TabGroup.svelte`의 양쪽 ScanView 렌더, `FilePane.svelte:1299-1332,1438-1455`, `Ribbon.svelte:9-17`을 직접 대조했다.
- Expected Basis: destructive command는 현재 focused active tab/pane/view의 최신 selection에 정확히 한 번만 적용되어야 한다.
- Actual: 한 key가 두 ScanView에 적용되거나 Ribbon이 보이지 않는 이전 FilePane path/selection을 호출할 수 있다.
- Impact: 사용자가 보고 있지 않은 파일을 선택·복사·이동·삭제할 위험이 있다.
- Required Action: App-level command router에 `{tabId, side, view, generation}`을 필수화하고 `focusin`으로 active pane을 갱신한다. editable target guard, modal shortcut suspension, unmount cleanup을 추가한다.
- Re-audit Method: 좌우 ScanView/FilePane, 검색 input, checkbox, context menu, 탭·view 전환을 조합해 command log가 active owner 하나만 가리키는지 검증한다.
- Synthesis Rationale: UX, 엔지니어링, 보안 보고서가 같은 전역 상태 root cause를 독립 확인했다.

### [FIN-F004] copy/move·DnD·충돌 처리가 job·사용자 의도·원본 identity를 보존하지 못함

- Sources: A01 `A01-F014`; A02 `A02-F004`; A03 `A03-F005~F008`; A04 `A04-F006,F007`; A05 `A05-F012`
- Areas: conflict correlation, overwrite, cross-volume move, drag/drop
- Severity: **Major**
- Status: **Needs Fix**
- Summary: conflict payload/response에 jobId/conflictId가 없고 singleton dialog가 전역 action 문자열을 broadcast한다. `on_conflict`는 무시되며 Overwrite 버튼은 항상 backend 오류다. 모든 rename 실패가 copy+delete fallback으로 확대되고 source identity/content 재검증 없이 원본을 삭제한다. DnD는 mouseup Ctrl만 보고 기본 move하며 같은 패널/Gallery/Shift/Alt 의미를 지원하지 않고 일부 경로는 실패 결과도 성공으로 표시한다.
- Verified Evidence: `main.rs:1551-1593,1619-1773,1864-2100`, `ConflictDialog.svelte:26-50`, `FilePane.svelte:586-769`을 직접 재확인했다.
- Expected Basis: 각 job·conflict 응답의 정확한 상관관계, Windows의 same-volume move/cross-volume copy 기본 의미, copy 검증 후 source 삭제, 구조화된 partial result가 필요하다.
- Actual: 한 conflict 응답이 여러 job을 깨우고, cross-volume 또는 일반 rename 오류에서 원본·대상 정합성이 보장되지 않는다.
- Impact: 잘못된 skip/rename/cancel, move가 copy로 남는 상태, 원본 변경 중 데이터 손실, drag 의도와 다른 이동이 발생할 수 있다.
- Required Action: per-job FIFO conflict state machine, jobId+conflictId 응답, 명시적 policy enum, transactional overwrite 또는 버튼 제거를 구현한다. `ERROR_NOT_SAME_DEVICE`만 fallback하고 source handle identity/full verification 후 삭제한다. DnD operation badge와 Windows modifier/default semantics를 공통 pointer controller로 구현한다.
- Re-audit Method: 두 동시 conflict, cancel during wait, source mutation, source-delete failure, same/cross-volume Ctrl/Shift drag를 deterministic fixture로 검증한다.
- Synthesis Rationale: 다섯 관점에서 공통 finding으로 확인됐다.

### [FIN-F005] 경로·reparse·grant identity·long-path hard boundary가 호출 체인 전체에서 닫히지 않음

- Sources: A03 `A03-F001`; A04 `A04-F002~F004,F012`
- Areas: IPC path, nested junction/mount, TOCTOU, external drive identity, UNC
- Severity: **Major**
- Status: **Hold**
- Summary: root IPC는 상대/장치 경로와 현재 reparse를 거부하지만 scanner/listing은 nested junction/mount에 같은 project helper를 적용하지 않는다. 검사→사용 사이 identity가 고정되지 않고 metadata 오류가 fail-open이다. external grant는 path string만 저장하며 long-path 변환도 validate/list/scanner 전체에 일관되지 않다.
- Verified Evidence: `main.rs:954-1056`, `scanner.rs:72-163`, `main.rs:846-915`, grant registry와 ignored UNC/symlink tests를 직접 확인했다. exact OS race/junction 행동은 안전상 실행하지 않았다.
- Expected Basis: 실제 operation handle이 허용 root와 같은 volume/file identity를 유지하고 모든 recursive reader가 no-follow/fail-closed여야 한다.
- Actual: 소스 수준의 hard-boundary 누락과 privileged behavior evidence 공백이 남는다.
- Impact: scope 밖 metadata/partial hash 노출, 잘못된 volume 재사용, long UNC에서 partial failure, race 시 잘못된 I/O 가능성이 있다.
- Required Action: handle-relative no-follow resolver, reparse tag/volume serial/file ID 검증, fail-closed metadata, grant disconnect/identity invalidation, 공통 extended-path resolver를 도입한다.
- Re-audit Method: junction, mount point, symlink, mapped/UNC long path, unplug/replug identity, race harness를 Windows integration gate에서 실행한다.
- Synthesis Rationale: 실제 exploit 성공을 주장하지 않고, 보안 hard boundary가 코드·행동 증거로 닫히지 않은 상태 자체를 Hold로 판정했다.

### [FIN-F006] ZIP 해제는 traversal을 막지만 disk-space·crash recovery 예산이 부족함

- Sources: A04 `A04-F011,F016`; A01 `A01-F006,F008`; A05 archive observations
- Areas: archive resource safety
- Severity: **Major**
- Status: **Needs Fix**
- Summary: `enclosed_name`, staging, entry/size/ratio limit은 양호하다. 그러나 허용 총량이 100GiB이고 destination free-space preflight가 없으며 crash 후 stale staging을 복구하는 journal/startup cleanup이 없다. dormant `get_zip_info`는 현재 permission 비노출이지만 자체 budget이 없다.
- Verified Evidence: `main.rs:2641-2725,3033-3194`를 직접 재확인했다.
- Expected Basis: archive output은 available disk와 낮은 per-job budget 안에서만 기록되고 강제 종료 뒤에도 정확한 staging만 복구되어야 한다.
- Actual: 허용 범위 안의 ZIP도 host disk를 채우고 crash 시 수십 GiB staging을 남길 수 있다.
- Impact: disk exhaustion과 이후 작업 거부가 가능하다.
- Required Action: free-space reserve, 환경별 낮은 absolute budget, per-write budget, durable owner marker/journal과 startup recovery를 추가한다. 노출 여부와 무관하게 metadata parser에도 공통 limit을 적용한다.
- Re-audit Method: low-free-space volume, ratio/size 경계, forced termination 후 restart recovery를 검증한다.
- Synthesis Rationale: traversal 방어는 Verified control로 보존하고 별도 resource finding만 유지했다.

### [FIN-F007] 기본 파일 열기·탭·탐색·선택 단축키가 Windows 11 기본 체급에 미달함

- Sources: A01 `A01-F001,F002,F007`; A02 `A02-F001,F006,F011`
- Areas: file activation, keyboard shortcuts, navigation, tabs, tree depth
- Severity: **Major**
- Status: **Needs Fix**
- Summary: 파일 Enter/더블클릭은 아무 동작도 하지 않는다. `Ctrl+T/W/Tab`, `Alt+D/Left/Right/Up`, `Ctrl+E/F`, `Alt+Enter/P`, `Home/End`, `Shift+Arrow`가 없고 `Ctrl+N`은 새 폴더다. Tree는 depth 2까지만 렌더하고 Arrow parent/child semantics가 없다.
- Verified Evidence: source handler를 공식 Microsoft shortcut 표와 대조하고 release smoke에서 일부 positive/negative 동작을 직접 확인했다.
- Expected Basis: 기본 파일 관리자에서 파일 활성화, 주소/검색/탐색/탭/선택은 키보드와 마우스 모두 가능해야 한다.
- Actual: 일부 CRUD shortcut만 존재한다.
- Impact: 키보드-only 탐색과 기본 파일 열기 흐름이 끊긴다.
- Required Action: 파일은 사용자 명시 activation에서만 OS 기본 앱으로 안전하게 열고, `Ctrl+Shift+N` 새 폴더를 포함한 중앙 shortcut matrix를 구현한다. 탭·Tree를 APG/Windows 의미에 맞게 연결한다. 영구 삭제는 안전 비목표로 유지할 수 있으나 명시해야 한다.
- Re-audit Method: Microsoft shortcut matrix를 view/pane/tab별 실제 WebView에서 순회하고 정확히 한 action만 발생하는지 기록한다.
- Synthesis Rationale: 전체 Shell 복제가 아닌 기본 체급만 요구해도 현재 gap이 남는다.

### [FIN-F008] 선택·Gallery DnD·모달·탭·동적 상태의 mouse/keyboard 접근성이 불완전함

- Sources: A01 `A01-F009,F012`; A02 `A02-F002,F007~F009`
- Areas: selection semantics, modal focus, ARIA, virtual focus
- Severity: **Major**
- Status: **Needs Fix**
- Summary: FilePane/ScanView의 plain/Shift 선택 의미가 다르고 wheel/path 변화 후 visible `tabindex=0`이 사라질 수 있다. Gallery에는 checkbox/DnD/view toggle 전달이 없다. ConfirmDialog는 Cancel focus에서도 Enter를 confirm으로 처리할 수 있고 ConflictDialog/FileOpProgress에는 modal/focus/Escape semantics가 부족하다. tabs/toggles/tree/progress/live state도 불완전하다.
- Verified Evidence: source ARIA/focus wiring과 release UIA tree를 직접 확인했다. FilePane의 `Shift+F10`은 runtime에서 동작했으므로 “전면 미지원”은 기각하고 ScanView·focus restore gap만 유지했다.
- Expected Basis: 같은 selection model, roving logical focus, focus trap/restore, localized live status, keyboard-adjustable tab/resizer/sort가 필요하다.
- Actual: mouse 중심 경로와 최소 role만 존재한다.
- Impact: keyboard/screen-reader 사용자가 작업 대상·진행·오류를 안정적으로 확인할 수 없다.
- Required Action: 공통 selection controller, virtual active descendant/position semantics, shared Modal primitive, APG tab/tree/toggle/progress/live region, keyboard resizer/sort를 구현한다.
- Re-audit Method: 접근성 tree snapshot과 keyboard-only scenario를 100k virtual fixture까지 실행한다.
- Synthesis Rationale: 실제 동작한 Shift+F10은 positive control로 보존하고 나머지 evidence-backed gap만 통합했다.

### [FIN-F009] Undo·부분 삭제·문서 주장이 실제 복원 계약과 불일치함

- Sources: A01 `A01-F003`; A02 `A02-F010`; A03 `A03-F009`; A04 `A04-F010`
- Areas: Recycle Bin, undo, delete result, documentation
- Severity: **Major**
- Status: **Needs Documentation Recovery / Needs Fix**
- Summary: ScanView `Ctrl+Z`는 안내 toast만 표시하고 Restore 버튼은 disabled다. FilePane/Tree에는 Undo가 없으며 legacy `delete_files`는 item별 partial result/restore token을 반환하지 않는다. 반면 spec, README, designs, implementation summary는 즉시 복원을 약속한다.
- Verified Evidence: `ScanView.svelte:625-668,943-949`, FilePane/Tree delete, Rust command와 문서 문구를 직접 대조했다.
- Expected Basis: 실제 restore를 구현하거나 모든 사용자 계약을 수동 Recycle Bin 복원으로 낮춰야 한다.
- Actual: UI·문서상 Undo 의미가 소비 경로 없이 남아 있다.
- Impact: 사용자가 존재하지 않는 안전망을 신뢰하고 대량 삭제할 수 있다.
- Required Action: item별 trash identity/original path/collision policy를 가진 restore API를 구현하고 공통 delete service에 연결한다. 구현하지 않을 경우 Undo UI·shortcut·완료 주장을 모두 제거·수정한다.
- Re-audit Method: delete→restore bytes/path/collision/partial failure를 temp fixture에서 검증하거나 문서·UI의 Undo 주장이 0건인지 확인한다.
- Synthesis Rationale: 네 독립 보고서가 동일한 orphaned contract를 확인했다.

### [FIN-F010] 100k 스캔·그룹·UI 성능 계약이 무제한 후보·이벤트·DOM·decode에 의해 깨질 수 있음

- Sources: A03 `A03-F010`; A05 `A05-F001~F004,F007`
- Areas: similarity complexity, event backpressure, virtual UI, thumbnail memory
- Severity: **Major**
- Status: **Needs Fix**
- Summary: 공통 토큰 N개가 최대 N(N-1)/2 candidate pair를 Vec+HashSet으로 materialize한다. 100k worst-case는 약 49.9995억 쌍이며 pair payload 하한만 약 74.5GiB다. 1,000쌍마다 grouping event를 발행하고 ScanView는 결과 전체를 DOM으로 렌더한다. FilePane도 전체 정렬/선택 계산을 main thread에서 수행하며 thumbnail concurrency는 view-local이다.
- Verified Evidence: `similarity.rs:180-260`, `ScanView.svelte:248-329,1031-1107`, FilePane derived/selection, thumbnail limits를 직접 재확인했다.
- Expected Basis: candidate/memory/event/DOM/decode가 명시적 budget 안에서 bounded여야 한다.
- Actual: 입력 분포에 따라 OOM, event backlog, WebView hang이 구조적으로 가능하다.
- Impact: 100k/25초/55fps 목표와 취소 응답성을 보장할 수 없다.
- Required Action: token-frequency/pair budget과 streaming batches, latest-only 100~150ms progress, ScanView virtualization, indexed selection/sort, global decode semaphore/cancellation/cache eviction을 구현한다.
- Re-audit Method: adversarial common-token 10k→100k release benchmark와 browser trace에서 peak RSS, event/sec, DOM, p95 frame, cancel latency를 측정한다.
- Synthesis Rationale: 기존 59.7fps 한 번의 Gallery 로그는 일반 분포의 일부 positive evidence지만 worst-case grouping과 ScanView를 반증하지 않는다.

### [FIN-F011] 목록·스캔·속성·검색·작업의 비동기 수명과 incomplete 결과가 최신 상태에 묶이지 않음

- Sources: A01 `A01-F007`; A03 `A03-F003,F004,F008,F011,F016,F017`; A05 `A05-F005,F006,F008~F014`
- Areas: stale results, job lifetime, partial I/O, cancellation, worker ownership
- Severity: **Major**
- Status: **Needs Fix**
- Summary: `list_directory(A)`의 늦은 응답이 B path의 files를 덮을 수 있다. scan cancel→restart가 같은 ID를 재사용하고 unmount가 worker를 취소하지 않는다. Properties progress/result에는 job/path correlation이 없고 I/O 오류는 partial success로 사라진다. 동일 pane의 여러 file job은 단일 overlay ID를 덮으며 delete/properties/tree/ZIP info 일부는 명시적 worker/cancel boundary가 없다.
- Verified Evidence: FilePane `doLoadFiles`, ScanView lifecycle, Properties payload/listener, scanner/search error handling, component-local job state를 직접 재확인했다.
- Expected Basis: 모든 async result/progress/action은 immutable request ID·path·tab·side·generation과 complete/incomplete 상태를 가져야 한다.
- Actual: stale 표시가 destructive action source가 되거나 보이지 않는 backend job이 계속된다.
- Impact: 잘못된 파일 표시·작업, partial 결과 오인, worker contention과 취소 불능이 발생한다.
- Required Action: App-level bounded job registry, unique run IDs, cancel-and-join/unmount policy, latest-generation commit, progress correlation, structured warnings/incomplete/partial state를 구현한다.
- Re-audit Method: 역순 응답, tab close, cancel→restart, 두 properties, permission/UNC fault, same-pane double invoke를 deterministic test로 검증한다.
- Synthesis Rationale: 여러 개별 finding을 “결과·작업 수명이 owner identity에 묶이지 않음”이라는 공통 원인으로 병합했다.

### [FIN-F012] Explorer 동등성의 제품 범위와 검색·Home·archive·Share·Details 계약이 닫히지 않음

- Sources: A01 `A01-F006,F008,F010,F011,F013`; A04 `A04-F001`; A04 supplement `A04-SUP1-F004`
- Areas: product scope, Home/drive/network, search, archive formats, Share, details, CLI
- Severity: **Major**
- Status: **Needs Spec Clarification**
- Summary: spec은 selective Explorer 이식을 선언하지만 designs에는 drive 영역, BUILD_GUIDE에는 size/date/extension 검색, 일부 문서에는 Windows Share/Undo/exact hash가 남아 있다. 구현은 Desktop/Documents/Downloads+picker root, 이름 중심 검색, ZIP-only, Explorer `/select`, lightweight preview+Properties modal이다. CLI는 문서화된 별도 surface이므로 “renderer scope bypass 취약점”으로 단정하지 않고 GUI/CLI trust model 문서 공백으로 낮췄다.
- Verified Evidence: 권위 문서·구현·공식 Windows 기능표를 직접 대조했다.
- Expected Basis: 지원/비목표/다른 UX로 대체하는 항목을 하나의 parity matrix로 고정해야 한다.
- Actual: “Windows 11급”의 합격선을 문서만으로 판정할 수 없다.
- Impact: 완료 과대주장, 반복 재감사, 잘못된 우선순위가 발생한다.
- Required Action: `spec.md`에 Explorer Baseline Matrix를 추가해 Core Required / Product-specific / Explicit Non-goal을 확정한다. search fields, Home/drive/network, RAR/7z/TAR, real Share, Details/Preview, CLI, permanent delete, exact hash/Undo를 명시한다.
- Re-audit Method: matrix 각 행에 문서·UI·backend·test evidence를 연결하고 미지원 항목이 사용자 UI에서 과대 노출되지 않는지 확인한다.
- Synthesis Rationale: 누락 자체와 의도적 비목표를 구분하기 위해 명세 clarification으로 통합했다.

### [FIN-F013] green 테스트·빌드가 실제 파일/입력/성능/패키지 동작을 증명하지 못함

- Sources: A01 `A01-F004`; A02 `A02-F012`; A03 `A03-F014,F015`; A04 `A04-F014`; A04 supplement `A04-SUP1-F005`; A05 `A05-F015`
- Areas: behavior E2E, CI, packaging, benchmark, build script
- Severity: **Major**
- Status: **Needs Fix**
- Summary: 현재 24개 Node 테스트의 UI 항목은 주로 source regex/순수 함수다. Rust 25개도 helper 중심이고 UNC/symlink 2개가 ignored다. CI는 Tauri runtime, concurrent conflict, actual trash/restore, source mutation, package install/portable smoke, browser accessibility/performance를 실행하지 않는다. `build.ps1`은 mutable `npm install`, cwd 의존, 광범위 process stop/output cleanup, artifact 누락 warning 후 성공 가능성이 있다.
- Verified Evidence: 메인이 모든 기본 gate를 재실행하고 `tests/project-contracts.test.mjs:217-241`, CI, build script를 직접 확인했다.
- Expected Basis: 실패 모드를 이름 붙인 deterministic behavior test와 패키지 runtime gate가 필요하다.
- Actual: 이번 Critical/Major 대부분이 green 상태로 남는다.
- Impact: 수정 후 회귀와 release 차이를 자동 차단할 수 없다.
- Required Action: isolated Tauri/WebView E2E, shortcut/selection/modal/active-pane/DnD, exact-hash/delete identity, conflict/move rollback, reparse/UNC, archive free-space/recovery, 100k trace, NSIS/portable smoke를 Windows CI에 추가한다. release build는 `$PSScriptRoot`, `npm ci`, `--locked`, exact artifact assertion과 safe cleanup을 사용한다.
- Re-audit Method: fresh checkout CI가 위 failure fixtures와 package smoke를 non-zero gate로 실행하는지 확인한다.
- Synthesis Rationale: 과거 실행 로그의 일부 positive evidence는 인정하지만 재현 가능한 gate 부재는 유지했다.

### [FIN-F014] dependency·cache·supply-chain warning이 owner와 만료 조건 없이 남음

- Sources: A03 dependency observation; A04 `A04-F013,F015,F017`; A05 `A05-F008,F009`
- Areas: Rust advisory, bincode cache, cache retention, process launch hardening
- Severity: **Minor**
- Status: **Needs Documentation Recovery / Needs Fix**
- Summary: npm 취약점은 0이고 RustSec 취약점 오류도 0이다. 다만 direct `bincode 1.3.3` unmaintained warning, Windows에 도달하지 않는 GUI/build transitive warnings, unbounded/nonatomic scan·thumbnail cache, `explorer` PATH lookup이 triage 문서 없이 남아 있다.
- Verified Evidence: `cargo audit`, Windows target `cargo tree`, cache source, `Command::new("explorer").arg(...)`를 직접 확인했다. shell interpolation은 없으므로 command injection으로 판정하지 않았다.
- Expected Basis: reachability·owner·review date·replacement/retention policy가 필요하다.
- Actual: 21 warning을 “0 vulnerabilities”와 함께 성공으로만 소비할 수 있다.
- Impact: 장기 유지보수·cache DoS/privacy·future target drift 위험이 남는다.
- Required Action: advisory allow/deny policy와 review date, bincode/cache schema migration, bounded atomic cache, retention/vacuum, trusted Shell API를 계획한다.
- Re-audit Method: advisory policy gate, corrupted/high-compression cache limit, cache eviction, Windows target reachability를 검증한다.
- Synthesis Rationale: 확인된 CVE나 현재 command injection이 아니므로 Minor로 제한했다.

## 10. Critical/Major Direct Re-verification

| Canonical Finding | Directly Checked By Main | Evidence Re-opened or Command Re-run | Result | Gate Impact |
| --- | --- | --- | --- | --- |
| FIN-F001 | Yes | scanner/similarity/cache/ScanView/delete 호출 체인 | Confirmed Critical | PASS 차단 |
| FIN-F002 | Yes | FolderTree delete + backend root/result path | Confirmed Critical | PASS 차단 |
| FIN-F003 | Yes | ScanView/FilePane window handlers, TabGroup, Ribbon global ops | Confirmed Major | PASS 차단 |
| FIN-F004 | Yes | conflict payload/listener, move fallback, DnD modifier/result code | Confirmed Major | PASS 차단 |
| FIN-F005 | Yes | path/reparse/grant/long caller와 ignored tests | Confirmed hard-boundary gap; exact OS exploit unexecuted | PASS 차단 |
| FIN-F006 | Yes | archive limits/extract/staging source와 Rust tests | Confirmed Major | PASS 차단 |
| FIN-F007 | Yes | source handlers + release shortcut smoke + Microsoft 표 | Confirmed Major | PASS 차단 |
| FIN-F008 | Yes | ARIA/focus source + UIA tree/runtime | Confirmed Major, Shift+F10 범위 조정 | PASS 차단 |
| FIN-F009 | Yes | Undo/delete source + spec/README/designs | Confirmed Major | PASS 차단 |
| FIN-F010 | Yes | candidate materialization/event/DOM/thumbnail source | Confirmed Major | PASS 차단 |
| FIN-F011 | Yes | list/scan/properties/job/error lifecycle source | Confirmed Major | PASS 차단 |
| FIN-F012 | Yes | project authority docs + source + Microsoft 기준 | Confirmed specification gap | PASS 차단 |
| FIN-F013 | Yes | tests/CI/build script + debug/release gates | Confirmed Major | PASS 차단 |

모든 Critical/Major canonical finding을 메인이 직접 재검증했다. `Unverified` 상태로 해소·기각한 Critical/Major는 없다.

## 11. Cross-Report Conflicts

| Conflict | Adjudication |
| --- | --- |
| 전체 Explorer 복제 요구 vs `spec.md`의 선별 이식 | 전체 Shell/클라우드 복제는 강제하지 않았다. 파일 열기·안전한 CRUD·표준 탐색/선택처럼 기본 체급만 Major로 유지하고 나머지는 FIN-F012 clarification으로 분리했다. |
| A01의 Shift+F10 미지원 vs WebView runtime | FilePane에서는 실제로 메뉴가 열렸다. 전면 미지원 주장은 부분 기각했다. ScanView binding, focus restore, disabled state는 여전히 미해결이다. |
| A05의 100k 실측 부재 vs 기존 `re_audit_6_execution_log.md` | 기존 59.7fps/DOM/heap 관측은 positive evidence로 인정했다. 그러나 현재 CI에서 재현되지 않고 ScanView/O(n²) worst case를 다루지 않으므로 FIN-F010/F013은 유지했다. |
| A04의 CLI scope bypass | CLI는 `spec.md`에 명시된 사용자-invoked 별도 surface이고 renderer가 실행할 shell capability는 없다. 즉시 취약점 주장은 낮추고 GUI/CLI trust model clarification으로 FIN-F012에 병합했다. |
| long path/UNC 실패 확정 여부 | 이전 로그의 UNC 단일 통과를 인정했지만 현재 전체 호출 체인·ignored test 상태와 resolver 불일치는 남는다. “항상 실패”가 아니라 hard-boundary/evidence gap으로 FIN-F005를 유지했다. |
| `cargo audit` 성공 vs warning | 현재 취약점 0은 Verified control이다. unmaintained/unsound warning은 target/reachability를 구분해 FIN-F014 Minor로 유지했다. |

## 12. Finding Adjudication Ledger

| Source Finding | Decision | Canonical Finding | Rationale |
| --- | --- | --- | --- |
| A01-F001,F002,F007 | Merged | FIN-F007 | 파일 activation·표준 shortcut·navigation 기본 체급 |
| A01-F003 | Merged | FIN-F009 | 실제 복원 없는 Undo |
| A01-F004 | Merged | FIN-F013 | 행동 E2E 부재 |
| A01-F005 | Accepted, severity raised | FIN-F002 | root 무확인 삭제+오류 무시 결합을 Critical로 상향 |
| A01-F006,F008,F010,F011,F013 | Merged | FIN-F012 | 선택 구현 범위와 문서 authority clarification |
| A01-F009 | Merged | FIN-F008 | Gallery/view/input parity |
| A01-F012 | Partially rejected/merged | FIN-F008 | Shift+F10 전면 부재는 runtime 반증; 메뉴 placeholder/focus gap 유지 |
| A01-F014 | Merged | FIN-F004 | overwrite/onConflict mismatch |
| A02-F001,F006,F011 | Merged | FIN-F007 | shortcut/tree/file activation |
| A02-F002,F007,F008,F009 | Merged | FIN-F008 | selection/modal/ARIA/virtual focus |
| A02-F003,F005 | Merged | FIN-F003 | editable focus와 active command ownership |
| A02-F004 | Merged | FIN-F004 | DnD coverage/modifier safety |
| A02-F010 | Merged | FIN-F009 | Undo와 Shift+Delete policy |
| A02-F012 | Merged | FIN-F013 | interaction regression gap |
| A03-F001 | Merged | FIN-F005 | long-path resolver 불일치 |
| A03-F002 | Accepted | FIN-F001 | 메인+보안 supplement로 Critical 재확인 |
| A03-F003,F004,F008,F011,F016,F017 | Merged | FIN-F011 | incomplete/stale/job/worker lifecycle |
| A03-F005,F006,F007 | Merged | FIN-F004 | conflict/cancel/move rollback |
| A03-F009 | Merged | FIN-F009 | Undo 문서 drift |
| A03-F010 | Merged | FIN-F010 | O(n²) candidate |
| A03-F012,F013 | Merged | FIN-F003 | global keyboard/stale fileOps |
| A03-F014,F015 | Merged | FIN-F013 | CI/package/build script gate |
| A04-F001 | Reduced/Merged | FIN-F012 | renderer exploit로는 기각, CLI trust model 문서 gap 유지 |
| A04-F002,F003,F004,F012 | Merged | FIN-F005 | nested reparse/TOCTOU/grant identity/long path |
| A04-F005 | Merged | FIN-F011 | IPC/job resource quota와 lifecycle |
| A04-F006,F007 | Merged | FIN-F004 | cross-volume identity와 conflict correlation |
| A04-F008,F009 | Merged | FIN-F003 | focus/active-pane destructive routing |
| A04-F010 | Split/Merged | FIN-F002, FIN-F009 | root confirm과 restore/partial result를 분리 |
| A04-F011 | Accepted | FIN-F006 | archive disk/recovery budget |
| A04-F013 | Merged | FIN-F014 | cache privacy/integrity/retention |
| A04-F014 | Merged | FIN-F013 | immutable release install/build gate |
| A04-F015 | Merged | FIN-F014 | advisory triage |
| A04-F016 | Rejected as current reachability defect; retained defense-in-depth | FIN-F006 | current main permission 비노출, parser limit 권고 유지 |
| A04-F017 | Accepted as Info | FIN-F014 | injection 아님; PATH lookup hardening만 유지 |
| A04-SUP1-F001,F002,F003 | Accepted | FIN-F001 | independent hash/cache/delete confirmation |
| A04-SUP1-F004 | Merged | FIN-F012 | exact-vs-partial authority conflict |
| A04-SUP1-F005 | Merged | FIN-F013 | destructive regression gap |
| A05-F001,F002,F003,F004,F007 | Merged | FIN-F010 | candidate/event/DOM/main-thread/decode bounds |
| A05-F005,F006,F008,F009,F010,F011,F013,F014 | Merged | FIN-F011 | stale job/cache/property/delete/search lifecycle |
| A05-F012 | Split/Merged | FIN-F004, FIN-F011 | conflict correlation과 job UI lifetime 분리 |
| A05-F015 | Accepted with existing-log qualification | FIN-F013 | 과거 관측은 인정, 재현 가능한 gate 부재 유지 |

## 13. Required Actions Before Passing

### P0 — 데이터 보호 즉시 조치

1. 수정 완료 전 `Auto Select → Delete`를 release에서 비활성화하거나 exact full verification 뒤에만 활성화한다.
2. FolderTree의 root/child Delete를 비활성화하고 backend protected-root guard를 먼저 추가한다.
3. exact/partial hash, cache identity, pre-delete identity 계약을 `spec.md`에 먼저 확정한 뒤 FIN-F001을 수정한다.
4. Tree/FilePane/ScanView의 delete·partial result·실제 Undo를 공통 service로 통합한다.
5. active command router와 editable/modal focus guard로 FIN-F003의 wrong-target 가능성을 차단한다.

### P1 — 파일 작업·입력 신뢰성

6. conflict job correlation, transaction-safe move/overwrite, DnD Windows semantics를 구현한다.
7. nested reparse/volume identity/long-path resolver와 archive free-space/recovery를 구현한다.
8. 파일 activation과 Windows 기본 shortcut/selection/tab/tree matrix를 구현한다.
9. 공통 Modal/selection/virtual-focus/APG semantics와 live status를 도입한다.

### P2 — 대량 데이터·검증 체급

10. candidate pair/event/DOM/decode/job/cache를 정량 budget으로 제한하고 100k release benchmark를 만든다.
11. list/scan/search/properties/file-op에 immutable request/job ownership, cancel-and-join, partial/incomplete state를 적용한다.
12. isolated Windows Tauri E2E, accessibility trace, destructive identity fixture, NSIS/portable smoke를 CI gate로 추가한다.
13. Explorer Baseline Matrix와 dependency/cache/build risk owner·review date를 문서화한다.

## 14. Accepted and Remaining Risks

### 기존 Accepted Risk

`docs/security/accepted_risks.md`의 AR-001은 release main WebView가 Desktop/Documents/Downloads와 사용자가 picker로 고른 session root를 현재 사용자 권한으로 읽고 변경할 수 있는 renderer-compromise 위험을 `2026-11-18`까지 승인한다. 기본 scope 최소화, native picker, 메모리 grant, CSP, 단일 WebView는 코드와 일치한다.

AR-001은 FIN-F001~F006의 exact-hash, root deletion, stale command, move identity, nested reparse, archive disk 문제를 승인하지 않는다.

### Remaining Risks

- exact file/directory symlink와 privileged UNC 행동은 현재 환경 제한으로 재실행하지 못했다.
- external drive identity unplug/replug와 filesystem race는 non-destructive source audit만 수행했다.
- 실제 100k scan/group worst-case와 NSIS 설치/제거는 이번 turn에서 실행하지 않았다.
- `bincode 1.3.3`과 transitive warning은 현재 CVE가 아니라 lifecycle risk이며 owner/review date가 필요하다.

## 15. Clarifications and Inconclusive Areas

다음 결정은 구현 전에 제품 책임자가 `spec.md`에 닫아야 한다.

1. Explorer parity를 Core Required / Product-specific / Explicit Non-goal 중 어디까지 약속할지
2. ZIP-only인지 Windows 11의 RAR/7z/TAR와 실제 Share까지 포함할지
3. Home/This PC/drive/network 자동 탐색과 session picker-only 정책 중 무엇을 채택할지
4. 검색의 extension/size/date/regex와 Details/Preview field 범위
5. 앱 내 실제 Undo 또는 Windows Recycle Bin 수동 복원만 지원할지
6. permanent `Shift+Delete`를 안전 비목표로 유지할지
7. CLI를 별도 trusted surface로 유지할지 GUI release에서 분리할지
8. same-pane 동시 file job을 queue/reject/background 관리 중 어떻게 처리할지

## 16. Re-audit Checklist

- [ ] same-edge/different-middle 파일과 stale cache가 exact group/auto-select/delete로 가지 않는다.
- [ ] protected root delete는 backend에서 거부되고 모든 child delete가 공통 confirm/result/restore를 사용한다.
- [ ] active pane/focus/view 전환 뒤 wrong-target file operation이 0건이다.
- [ ] concurrent conflicts가 jobId+conflictId로 격리되고 cancel이 즉시 waiter를 종료한다.
- [ ] cross-volume move가 source identity/content를 검증하고 partial state를 정확히 보고한다.
- [ ] nested junction/mount/symlink/TOCTOU/drive identity/long UNC가 Windows integration test로 닫힌다.
- [ ] archive는 free-space와 crash recovery를 검증한다.
- [ ] 파일 열기와 승인된 Microsoft shortcut matrix가 모든 view/pane/tab에서 동작한다.
- [ ] selection, Gallery DnD, modal, tab, tree, resizer, sort, progress/live ARIA가 keyboard-only로 통과한다.
- [ ] 100k adversarial grouping/ScanView/FilePane/gallery trace가 시간·메모리·event·DOM·frame·cancel threshold를 통과한다.
- [ ] stale list/search/scan/properties/job 응답이 최신 owner만 commit한다.
- [ ] 실제 Tauri E2E와 package smoke가 CI에서 재현되고 ignored high-risk test가 없거나 명시적 HOLD를 만든다.
- [ ] spec/README/designs/BUILD_GUIDE/CHANGELOG/implementation summary가 동일한 기능·위험 계약을 가진다.
- [ ] `npm audit`, target-aware Rust advisory policy, debug/release build/test/clippy가 통과한다.

## 17. Final Decision

**HOLD**

현재 구현은 “선별된 듀얼 패널 파일 정리 도구”의 유의미한 기반을 갖췄다. 패널별 보기, Breadcrumb, Quick access, 검색·취소, preview/gallery, job별 copy/move/archive 진행, 휴지통, native session grant, ZIP staging/resource limit, 5개 locale, debug/release 품질 게이트는 확인됐다.

그러나 다음 두 Critical이 즉시 PASS를 차단한다.

1. 부분 해시와 stale cache가 고유 파일을 exact duplicate로 만들고 자동 선택·삭제로 전달할 수 있다.
2. FolderTree가 Desktop/Documents/Downloads/session root 자체까지 확인 없이 삭제 경로에 넣고 실패 결과도 성공으로 표시한다.

따라서 현재 release에서 자동 선택 기반 삭제와 트리 root 삭제를 안전하다고 간주해서는 안 된다. P0를 완료하고 모든 Critical/Major를 수정하거나 명시적·기한 있는 Accepted Risk로 처리한 뒤 재감사해야 한다. 현재 상태는 `PASS`, `PASS WITH KNOWN RISKS`, Windows 11 기본 기능 동등성 어느 쪽에도 해당하지 않는다.

## 18. Coder Handoff

```text
`C:\LocalDev\rust\MDI_Cleaner\docs\multi_audit\1\final_audit_report_1.md`를 먼저 읽고, 각 finding을 프로젝트 문서와 실제 코드에 대조하여 검증한 뒤 우선순위대로 수정하세요. 계약 변경이 필요하면 관련 문서를 먼저 갱신하고, 수정 후 테스트·빌드·재감사 증거를 기록하세요.
```
