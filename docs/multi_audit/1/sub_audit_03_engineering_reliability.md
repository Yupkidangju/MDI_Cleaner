# Sub Audit Report

## 1. Audit Metadata

- Audit Turn: 1
- Perspective: 빌드·테스트·런타임·아키텍처·파일 데이터 무결성
- User Goal: Windows 11급 기본 파일 관리 기능, 단축키/선택 동작, 파일 작업 신뢰성과 안전성, 완전한 마우스·키보드 UX 감사
- Audit Basis: Standard-backed / Goal-driven
- Standard Path: `C:\LocalDev\rust\MDI_Cleaner\AI_AUDIT_DOC_STANDARD.md`
- Report Contract: `C:\Users\temp\.codex\skills\multi-audit\references\report-contract.md`
- Audit Date: 2026-08-30 (Asia/Seoul)

## 2. Assigned Scope

호출자부터 Rust/Tauri backend 및 파일 시스템 경계까지 다음 흐름을 추적했다.

| 작업 표면 | 프런트 호출자 | Tauri/Rust 경로 | 감사 초점 |
| --- | --- | --- | --- |
| 목록·탐색 | `FilePane`, `FolderTree`, `Ribbon` | `list_directory`, `get_sub_directories`, `validate_path` | stale 결과, 경로·UNC, worker 격리 |
| 스캔·그룹핑 | `ScanView`, `App` | `prepare_scan` → `scan_path` → `scanner` → `similarity` | scan ID, 취소, 해시 정확성, 캐시, 100k 성능 |
| 복사·이동 | `FilePane`, `FolderTree`, `ScanView`, drag/drop | `copy_files`/`move_files` → staging/chunk/rename/delete | job 격리, 충돌, 취소, 부분 산출물, rollback |
| 삭제·휴지통 | `FilePane`, `ScanView`, `FolderTree` | `delete_items`/`delete_files` → `trash` | 부분 성공, Undo, blocking, 권한/볼륨 실패 |
| 이름·폴더 | `FilePane`, `FolderTree` | `rename_item`, `create_directory` | 경로 재검증, 동시 변경 |
| 검색·속성 | `FilePane`, `PropertiesDialog` | `search_files`, `get_item_properties` | 결과 수명, 진행 이벤트, 오류 누락, 취소 |
| 미리보기·갤러리 | `PreviewPane`, `GalleryView` | `read_text_file`, `get_thumbnail` | generation, 크기·캐시 예산, worker |
| 압축·해제 | `FilePane`, `FileOpProgress` | `compress_files`, `extract_zip` | 열거·취소, ZIP 예산, staging 확정 |
| 충돌·진행 UI | `ConflictDialog`, `FileOpProgress` | `file-conflict`, `file-op-progress`, `archive-progress` | 이벤트 라우팅과 동시 작업 |

## 3. Excluded and Uninspected Scope

- `node_modules`, `src-tauri/target`, `dist`, `.git` 및 생성 빌드 산출물의 내부 내용은 제외했다.
- 다른 감사보고서와 실행 로그는 지시대로 읽지 않았다. 특히 `docs/audit/audit_report_*.md`, `docs/audit/*execution_log*`는 참조하지 않았다.
- 실제 사용자 파일·외부 디스크·NAS를 조작하는 행동 테스트, 휴지통 이동, 실사용 삭제/복사/이동은 실행하지 않았다.
- `build.ps1`은 다른 프로세스를 강제 종료하고 `output`을 정리하므로 실행하지 않았다.
- GUI 수동 조작, WebView2 설치/실행, 브라우저 하네스의 실제 FPS 측정, NSIS 설치 후 런타임 smoke는 실행하지 않았다.
- 대용량 파일을 만들거나 권한을 변경하는 별도 fixture는 만들지 않았다. 기존 Rust 단위 테스트가 생성하는 임시 fixture만 기존 명령으로 실행했다.
- Tauri generated schema의 전체 내용은 기능 코드와 permission manifest 확인에 필요한 범위를 넘어 읽지 않았다.

## 4. Evidence Examined

### 문서·설정

- `spec.md`, `designs.md`, `BUILD_GUIDE.md`, `IMPLEMENTATION_SUMMARY.md`, `DESIGN_DECISIONS.md`, `audit_roadmap.md`, `README.md`, `CHANGELOG.md`, `LESSONS_LEARNED.md`
- `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`
- `src-tauri/tauri.conf.json`, `src-tauri/capabilities/main.json`, `src-tauri/permissions/allow-custom-commands.json`, `.github/workflows/quality.yml`, `build.ps1`

### 소스·테스트

- `src-tauri/src/main.rs`
- `src-tauri/src/engine/{scanner.rs,similarity.rs,cache.rs,model.rs}`
- `src/App.svelte`, `src/components/{FilePane,FolderTree,ScanView,TabGroup,ConflictDialog,FileOpProgress,PropertiesDialog,PreviewPane,GalleryView}.svelte`
- `src/lib/{tauri,file-operation-job,request-generation,search-session-store,async-listener-group,virtual-gallery,virtual-keyboard}.js`
- `tests/project-contracts.test.mjs`, `tests/virtual-keyboard.test.mjs`, `tests/browser/*`

### 실행 명령과 결과

| 명령 | 결과 |
| --- | --- |
| `npm test` | PASS, 24/24 |
| `npm run build` | PASS, Vite 150 modules |
| `cargo fmt --all -- --check` | PASS |
| `cargo test --all-targets` | PASS, 25 passed / 2 ignored (총 27) |
| `cargo test --release --all-targets` | PASS, 25 passed / 2 ignored (총 27) |
| `cargo check --release` | PASS |
| `cargo clippy --all-targets -- -D warnings` | PASS |
| `npm audit --audit-level=high` | PASS, 0 vulnerabilities |
| `cargo audit` | 종료 코드 0, 21개 allowed warning(비유지보수/unsound 포함) |
| `npm run tauri:build -- --no-bundle` | PASS, release raw executable 생성 |
| `npm run tauri:build` | PASS, NSIS x64 installer 생성 |

## 5. Findings

### [A03-F001] WebView 경로가 `\\?\` 변환 전에 검증되어 260자/UNC 계약이 끊긴다

- Pass: Implementation Compliance / Debug
- Pattern: BUILD-001, ARCH-001
- Area: Windows Long Path, UNC, `validate_ipc_path`, scanner/listing 호출 체인
- Severity: Major
- Status: Confirmed
- Summary: `to_long_path` helper는 존재하지만 사용자에게서 다시 받은 일반 DOS/UNC 경로를 검증·열거하는 핵심 선행 단계가 raw `Path` API를 사용한다. 따라서 명세가 요구한 long-path 경계가 실제 호출 체인 전체에 적용되지 않는다.
- Evidence:
  - `src-tauri/src/main.rs:931-940`은 `to_long_path`를 정의한다.
  - `src-tauri/src/main.rs:963-985`의 `validate_ipc_path`는 `candidate.exists()`, `candidate.canonicalize()`, `parent.canonicalize()`를 `to_long_path` 없이 수행한다. 백엔드는 `path_for_webview`로 `\\?\`를 제거해 일반 DOS/UNC 문자열을 WebView에 돌려준다(`main.rs:944-950`).
  - `src-tauri/src/main.rs:412`, `773-802`, `846-905`의 `validate_path`, `get_sub_directories`, `list_directory_sync`도 raw `metadata`/`read_dir`를 사용한다.
  - `src-tauri/src/engine/scanner.rs:72-103`, `110-123`, `148-164`는 `File::open`, `metadata`, `WalkDir::new`를 raw 경로로 수행한다. `src-tauri/src/engine/cache.rs:120-128`의 캐시 mtime도 raw `metadata`다.
  - 기대 기준은 `spec.md:48`, `BUILD_GUIDE.md:131`, `audit_roadmap.md:214,221`의 모든 파일 I/O long-path 및 260자/UNC 검증이다. Windows 행동 테스트는 `main.rs:3504-3506`에서 `#[ignore]`이며 사용자 호출 체인을 검증하지 않는다.
- Expected Basis: 제품 명세의 `\\?\` 강제 경로 처리, Windows 260자/UNC 성공 기준, 파일 목록·스캔·검색·작업의 공통 경로 불변조건
- Actual: 일부 copy/archive helper만 long path를 붙이고, 검증·목록·스캔·해시·속성 진입점은 일반 경로로 존재 확인/정규화한다. OS long-path manifest/설정에 우연히 의존할 뿐 프로젝트 계약으로 보장되지 않는다.
- Impact: 외장/NAS UNC 또는 260자 초과 경로가 `PATH_NOT_FOUND`로 거부되거나 목록·스캔에서 누락될 수 있다. 같은 경로를 backend가 응답한 뒤 다시 작업에 넘겨도 다른 명령에서 실패할 수 있다.
- Suggested Action: IPC 경로를 한 곳에서 `to_long_path`로 변환해 존재 확인·canonicalize하고, 내부에는 canonical extended path만 전달한다. 모든 `read_dir`, metadata, scanner, thumbnail, properties, trash 호출을 그 resolver를 거치게 한다. Windows local/UNC 260자 초과 fixture로 validate/list/scan/search/copy/move/delete/archive/props/thumbnail을 실제 실행한다.
- Re-audit Method: Windows `\\localhost\share` 또는 로컬 extended path fixture를 사용해 WebView 표기 → 각 command → 결과/재호출 전 과정을 확인하고, `cargo test`에서 ignored 행동 테스트를 해소한다. release manifest의 LongPathAware 여부도 함께 확인한다.
- Confidence: 0.96
- Notes: 실제 Windows API의 raw 경로 동작은 시스템 LongPathsEnabled와 실행 파일 manifest에 따라 달라질 수 있으나, 명세상 공통 resolver 누락은 코드에서 확정된다.

### [A03-F002] Head/Tail 부분 해시와 초 단위 캐시가 서로 다른 파일을 “완전 중복”으로 만든다

- Pass: Implementation Compliance / Debug
- Pattern: DATA-INTEGRITY, TEST-001
- Area: scanner hash, similarity grouping, auto-select, delete, cache invalidation
- Severity: Critical
- Status: Confirmed
- Summary: 스캐너의 `hash`는 전체 파일 해시가 아니라 앞·뒤 4KiB를 합친 8KiB 샘플 해시다. 동일 크기이고 샘플이 같은 파일은 내용 중간이 달라도 similarity 단계에서 score 1.0 완전 중복으로 처리된다. 여기에 캐시 mtime이 초 단위라 같은 초의 동일 크기 수정은 이전 샘플 해시를 재사용할 수 있다.
- Evidence:
  - `src-tauri/src/engine/scanner.rs:72-102`의 `compute_hashes`는 head/tail segment만 읽고 `xxh3_128(head || tail)`을 `hash`로 저장한다.
  - `src-tauri/src/engine/similarity.rs:278-310`은 head/tail hash가 같고 크기가 같으면 `final_score = 1.0`으로 그룹핑한다.
  - `src/components/ScanView.svelte:550-596`은 그룹당 하나를 보존하고 나머지를 자동 선택하며, `625-647`은 선택 파일을 `delete_files`로 휴지통에 보낸다.
  - `src-tauri/src/engine/cache.rs:120-135`는 `duration.as_secs()` 기반 수정 시각과 크기만 비교한다. `scanner.rs:249-270`은 이 조건에서 hash 계산을 건너뛴다.
  - `DESIGN_DECISIONS.md:52-54`는 8KiB 샘플을 “확실성” 있는 내용 일치처럼 설명하지만, `spec.md:23,32`는 완전 중복 100%와 안전한 자동 선택을 요구한다.
- Expected Basis: 완전 중복만 자동 삭제 대상으로 삼고, 부분 유사도는 보수적으로 표시해야 한다는 `spec.md` 안전성·정확성 기준
- Actual: 중간 바이트가 다른 동일 크기 파일도 동일 `hash`/score 1.0로 묶인다. 같은 초에 동일 크기로 변경된 파일은 stale cache entry를 사용할 수 있다. 삭제 직전 전체 내용 재검증도 없다.
- Impact: 자동 선택과 휴지통 삭제가 고유 파일을 중복 파일로 오인한다. 휴지통은 완전한 데이터 무결성 보장이 아니며, 사용자가 휴지통을 비우거나 복원 정보를 잃으면 데이터 손실로 이어진다.
- Suggested Action: 부분 hash는 후보 필터로만 명시하고, 완전 중복 판정에는 전체 내용 hash/크기 검증 또는 삭제 직전 byte-level 검증을 사용한다. 캐시에는 고해상도 mtime·file identity를 쓰고, cache hit도 파괴적 작업 전 재검증한다. README와 설계 문서의 “확실성/완전 중복” 표현을 실제 보장으로 맞춘다.
- Re-audit Method: 동일 크기 fixture 두 개의 앞·뒤 4096바이트를 같게 하고 중간만 다르게 만든 뒤 scan → autoSelect → delete 후보를 확인한다. 같은 파일을 1초 이내 동일 크기로 수정한 뒤 재스캔해 cache hit가 stale result를 만들지 않는지 확인한다.
- Confidence: 0.99
- Notes: 의도적으로 부분 hash를 성능 최적화에 쓰는 결정 자체는 문서에 있으나, 자동 삭제와 “완전 중복 100%” 계약을 동시에 충족하지 못한다.

### [A03-F003] 스캔·검색·목록·속성의 I/O 실패가 성공한 부분 결과로 조용히 사라진다

- Pass: Debug / Engineering Quality
- Pattern: TEST-001, DBG-002
- Area: permission denied, disk/network failure, incomplete result reporting
- Severity: Major
- Status: Confirmed
- Summary: 파일 열거/metadata/hash가 실패해도 대부분 `continue`, `flatten`, `ok()`로 버려지고 성공 결과와 구분되지 않는다. 네트워크 분리나 권한 오류에서 사용자는 결과가 완전한지 알 수 없다.
- Evidence:
  - `src-tauri/src/engine/scanner.rs:152-155`는 `WalkDir` 오류를 모두 건너뛰고, `261`, `265`, `269`는 `build_entry(path).ok()`로 hash/metadata 오류 파일을 삭제한 결과에서 제외한다. `Stats`에는 누락/오류 수 필드가 없다.
  - `src-tauri/src/main.rs:256-260`은 검색 root의 `PermissionDenied`를 `Ok(())`로 처리하고, `262`, `276-279`는 entry 오류를 건너뛴다. `313-323`은 재귀 검색 오류를 무시하며 `366-377`에서 완료 이벤트를 발행한다.
  - `src-tauri/src/main.rs:859-863`의 directory listing은 entry metadata 실패를 조용히 건너뛴다.
  - `src-tauri/src/main.rs:2367-2398`의 properties 재귀도 `read_dir`/entry/metadata 실패를 반환하지 않고 partial counter를 정상처럼 반환한다.
- Expected Basis: 사용자 목표의 권한·디스크·네트워크 오류 처리와 “완전한 스캔/검색” 판단 불변조건. 적어도 incomplete/error 상태를 결과와 함께 노출해야 한다.
- Actual: `scan_path`, `search_files`, `list_directory`, `get_item_properties`가 일부 항목을 생략한 채 정상 완료/빈 결과를 반환할 수 있다.
- Impact: 누락된 중복 파일이 자동 정리 대상에서 빠지거나, 검색 결과가 불완전한데 사용자가 전체 검색으로 오인한다. 속성의 크기·개수도 실제보다 작게 표시된다.
- Suggested Action: 오류를 `Result`/완료 payload의 warnings와 omitted count로 수집하고, permission/disk/network 오류를 UI에 partial 상태로 표시한다. scan 결과에는 최소 `errors`, `incomplete` 또는 동등한 상태를 추가하고, 검색·속성에도 동일한 계약을 적용한다.
- Re-audit Method: 권한 없는 하위 폴더, 읽는 중 연결이 끊기는 UNC/NAS, 열린 파일/metadata 실패를 fixture 또는 fault injection으로 재현해 결과가 `complete`로 표시되지 않는지 확인한다.
- Confidence: 0.97
- Notes: 목록에서 접근 불가 항목을 건너뛰는 UX를 허용하더라도, 스캔·검색·속성의 완전성은 별도로 표시해야 한다.

### [A03-F004] FilePane의 늦은 directory 응답이 현재 경로의 목록을 덮어쓴다

- Pass: Debug / Engineering Quality
- Pattern: DBG-002, STALE-RESULT
- Area: navigation, list_directory async lifecycle, destructive actions after stale render
- Severity: Major
- Status: Confirmed
- Summary: 경로가 A에서 B로 빠르게 바뀌면 A 요청이 늦게 resolve되어 B 화면에 A의 `files`를 대입할 수 있다. Preview와 search에는 generation/ID 방어가 있지만 일반 목록에는 없다.
- Evidence:
  - `src/components/FilePane.svelte:257-270`은 path/showHidden 변경마다 `doLoadFiles`를 호출한다.
  - `src/components/FilePane.svelte:273-299`의 `doLoadFiles`는 요청 세대나 요청 경로를 캡처하지 않고 항상 `files = result || []`를 수행한다.
  - `src/components/FilePane.svelte:454-504`는 더블클릭/뒤로/앞으로 이동으로 요청을 연속 발생시킬 수 있다.
  - 같은 파일의 Preview는 `request-generation`을 사용하지만(`PreviewPane.svelte:47-99`), directory list에는 대응 검사가 없다.
- Expected Basis: Windows 탐색기의 최신 경로가 유일한 표시·작업 컨텍스트가 되어야 하며, stale result는 현재 path/selection을 오염시키지 않아야 한다.
- Actual: `path` prop은 B인데 `files` 배열이 A일 수 있다. `doDeleteRequest`, copy/move 등은 현재 `sourceFiles`에서 A 경로를 읽어 backend에 제출할 수 있다.
- Impact: 잘못된 파일이 현재 폴더에 표시되고, 사용자가 B에서 선택했다고 생각한 항목과 다른 A 파일을 삭제/복사/이동할 위험이 있다.
- Suggested Action: list request마다 generation/request key를 만들고 resolve 시 `requestPath === path`와 최신 generation일 때만 files/loading/selection을 커밋한다. 경로 변경 시 이전 요청을 취소하거나 무시하고, 작업 command에도 현재 목록 generation을 확인한다.
- Re-audit Method: `list_directory(A)`를 지연시키고 `list_directory(B)`를 먼저 resolve하는 deterministic mock을 추가해 최종 DOM path와 `files`가 B로만 유지되는지 검증한다. 그 상태에서 Delete/Copy 대상 경로도 B만 포함하는지 확인한다.
- Confidence: 0.98

### [A03-F005] 충돌 다이얼로그 응답이 jobId 없이 전역 broadcast되어 동시 작업이 서로 답을 훔친다

- Pass: Debug / Engineering Quality
- Pattern: ARCH-002, JOB-ISOLATION
- Area: copy/move conflict routing, left/right concurrent jobs, conflict queue
- Severity: Major
- Status: Confirmed
- Summary: 진행 이벤트에는 jobId가 있지만 충돌 이벤트와 응답에는 jobId가 없다. 두 copy/move가 동시에 충돌하면 두 Rust listener가 같은 `file-conflict-response`를 받을 수 있고, singleton dialog는 마지막 충돌을 덮어쓴다.
- Evidence:
  - `src-tauri/src/main.rs:1551-1562`의 `FileConflict`에는 `job_id`가 없다.
  - `src-tauri/src/main.rs:1573-1593`의 `ask_conflict_resolution`은 모든 작업이 같은 `file-conflict-response` 이벤트를 listen하고, 응답 payload에 작업 구분을 요구하지 않는다.
  - `src/components/ConflictDialog.svelte:26-31`은 전역 `file-conflict`를 하나의 `conflict` 상태에 대입하며, `47-50`은 action 문자열만 전역 emit한다.
  - copy/move는 각각 `main.rs:1701-1725`, `1956-1977`에서 이 helper를 호출한다.
  - 반면 `FileOpProgress.svelte:25-38`은 jobId를 payload에서 비교한다. 충돌 경계만 동일한 수준의 격리가 없다.
- Expected Basis: `spec.md:876-879`의 job별 copy/move와 좌우 패널 독립 작업, 동시에 다른 작업을 중단하지 않는 계약
- Actual: A/B job이 각각 충돌을 기다리는 동안 한 사용자의 응답이 A와 B 모두에 전달될 수 있다. singleton UI는 어느 작업의 충돌인지 표시하지 않는다.
- Impact: 한 패널은 이름 변경, 다른 패널은 건너뛰기/취소처럼 사용자가 의도하지 않은 결정을 적용할 수 있다. 여러 작업이 5분 timeout까지 대기할 수도 있다.
- Suggested Action: `FileConflict`와 response에 필수 `jobId`를 추가하고, backend가 job별 one-shot responder/queue를 유지하게 한다. Dialog는 한 번에 한 conflict를 표시하되 queued job/conflict를 순서대로 보여주고, 취소는 해당 job에만 전달한다.
- Re-audit Method: 서로 다른 대상 파일을 준비해 좌우 copy/move job 두 개를 동시에 conflict 상태로 만든다. A에는 rename, B에는 skip을 선택하고 각 대상/원본과 result 통계가 독립적으로 맞는지 확인한다.
- Confidence: 0.99

### [A03-F006] `on_conflict` 인수가 무시되고 “덮어쓰기” 버튼은 항상 오류를 반환한다

- Pass: Implementation Compliance / Debug
- Pattern: IMP-001, API-CONTRACT
- Area: conflict policy, auto_rename/skip/overwrite behavior
- Severity: Major
- Status: Confirmed
- Summary: public command signature가 `on_conflict`를 받지만 두 동기 구현은 `_on_conflict`로 이름을 바꾸어 사용하지 않는다. 호출자가 `auto_rename`을 요청해도 dialog를 기다리고, UI의 overwrite 선택은 backend에서 “지원하지 않음” 오류가 된다.
- Evidence:
  - `src-tauri/src/main.rs:1619-1625`, `1864-1870`에서 인수가 `_on_conflict`로 선언되고 참조되지 않는다.
  - `main.rs:1701-1773`, `1956-2023`은 target 존재 시 항상 dialog를 열고, `rename`/`skip`/`cancel`만 실제 분기한다. `overwrite`는 `1745-1753`, `1996-2004`에서 오류로 종료한다.
  - `FolderTree.svelte:300-318`은 `onConflict: "auto_rename"`을 전달하지만 backend에서 소비되지 않는다. 명세 및 주석은 `spec.md:158-159`, `main.rs:1526-1530`에서 정책 인수를 계약으로 선언한다.
  - `ConflictDialog.svelte:113-138`은 overwrite 버튼을 사용자에게 정상 선택지로 표시한다.
- Expected Basis: `copy_files`/`move_files`의 `on_conflict` contract와 ConflictDialog의 사용자 선택지가 실제 파일 결과와 일치해야 한다.
- Actual: auto_rename/skip/overwrite 호출 policy가 backend 동작을 결정하지 않는다. 사용자가 overwrite를 선택해도 기존 target은 보존되며 error가 누적된다.
- Impact: drag/drop·tree paste 같은 호출자는 예상치 못한 modal 대기와 실패를 겪고, 사용자는 버튼 의미와 실제 결과를 신뢰할 수 없다. “모두 적용”도 실제 정책 계약이 아니다.
- Suggested Action: 허용 enum을 검증하고 `auto_rename`, `skip`, `ask`를 명시적으로 구현한다. 원자적 백업 교체가 준비되기 전에는 overwrite 버튼을 제거/비활성화하고 문서·i18n에서 “지원 안 함”을 명확히 표시한다. 결과에 applied policy를 기록한다.
- Re-audit Method: target 충돌에 대해 각 policy를 직접 command와 UI에서 실행하여 dialog 유무, target/source 보존, result.success/skipped/errors를 모두 대조한다.
- Confidence: 0.99

### [A03-F007] copy/move 취소의 checkpoint race와 타 볼륨 이동의 post-copy rollback 공백

- Pass: Debug / Engineering Quality
- Pattern: DBG-002, DATA-INTEGRITY
- Area: staging, cancellation, rename/copy/delete fallback, rollback
- Severity: Major
- Status: Confirmed
- Summary: staging copy는 대부분 실패 시 임시 파일을 정리하지만, 취소 신호와 최종 rename 사이에 commit race가 있고 0바이트 파일은 취소 callback을 한 번도 호출하지 않는다. 타 볼륨 move에서 copy 성공 후 원본 삭제가 실패하면 destination과 source가 함께 남는데 rollback이나 명시적 duplicate 상태가 없다.
- Evidence:
  - `src-tauri/src/main.rs:1329-1369`에서 `on_chunk`는 write 이후 호출된다. read가 즉시 0인 빈 파일은 `1354` callback을 거치지 않고 `1362`에서 rename된다. callback이 true를 반환한 뒤 rename 전에 취소돼도 재검사가 없다.
  - `main.rs:2037-2091`은 rename 실패 시 copy 후 `remove_file`/`remove_dir_all`을 실행한다. 원본 삭제 실패 시 destination을 제거하지 않고 error만 추가한다.
  - directory staging 자체의 오류 정리는 `main.rs:1501-1523`에 있지만, 이는 move의 post-copy source-delete 실패까지 rollback하지 않는다.
  - `spec.md:132`, `857`, `876-878`은 지정 job 취소, staging 잔여물 제거, 파일 작업 안전성을 요구한다.
- Expected Basis: 취소 시 작업이 새로운 대상 commit을 남기지 않거나, 불가피한 partial move를 사용자에게 명시하고 복구 가능한 상태로 남겨야 한다.
- Actual: 취소 직후 빈 파일/마지막 파일이 확정될 수 있고, cross-volume move의 delete 실패는 두 사본을 남긴다. result는 error를 담지만 transaction/rollback 상태를 구조적으로 표현하지 않는다.
- Impact: 사용자가 취소했다고 믿은 대상이 생성되거나, move가 사실상 copy로 변해 중복/원본 정리 판단을 오염시킨다.
- Suggested Action: open/write/rename 전후에 cancellation checkpoint와 job state transition을 두고, empty file도 commit 전 검사를 수행한다. cross-volume move는 source delete 실패 시 destination rollback을 안전하게 시도하거나 `CopiedSourceRetained` 같은 명시 상태와 재개/정리 경로를 제공한다. power-loss durability가 필요하면 flush만이 아니라 파일/디렉터리 commit 정책도 정의한다.
- Re-audit Method: 빈 파일 취소, 마지막 chunk 직전 취소, rename 직전 취소를 deterministic hook으로 실행한다. source delete 권한 실패를 주입해 destination/source/temporary residue와 result state를 검사한다.
- Confidence: 0.96

### [A03-F008] 탭 전환·동일 패널 중복 실행 시 backend job은 남지만 진행/취소 제어가 사라진다

- Pass: Debug / Engineering Quality
- Pattern: ARCH-002, JOB-LIFECYCLE
- Area: FileOpProgress lifecycle, tab unmount, concurrent same-pane jobs
- Severity: Major
- Status: Confirmed
- Summary: file operation state가 각 컴포넌트 local state에만 있고 앱 수준 job registry가 없다. 현재 탭을 바꾸면 `FilePane`/`ScanView`가 unmount되어 backend 작업은 계속되지만 job ID와 취소 UI를 잃는다. 같은 패널에서 두 작업을 시작하면 local `fileOpJobId`가 마지막 job으로 덮인다.
- Evidence:
  - `src/components/TabGroup.svelte:69-177`은 활성 탭만 렌더링하고 `#key`로 pane component를 교체한다.
  - `src/components/FilePane.svelte:946-949`의 `fileOpJobId/fileOpVisible`은 component local state다. `983-1024`, `1027-1089`, `1223-1265`에는 in-flight job 중복 방지나 앱 전역 registry가 없다.
  - `src/components/ScanView.svelte:46-48`, `673-778`도 local progress/job state만 사용한다. `FolderTree.svelte:92-107`도 동일하다.
  - backend `main.rs:1122-1157`의 job map은 취소 상태만 보존하며, 프런트 탭 lifecycle과 연결되지 않는다.
- Expected Basis: `spec.md:876-879,896`의 모든 entry point job별 진행·취소와 동시 좌우 작업 격리. 작업이 화면 수명보다 길어져도 사용자가 상태를 잃지 않아야 한다.
- Actual: 탭을 전환하거나 닫으면 copy/move/archive가 파일을 계속 변경할 수 있지만, 사용자는 진행률을 보거나 취소할 수 없다. 동일 패널의 두 실행은 UI가 하나의 job만 추적한다.
- Impact: 백그라운드 파일 변경이 사용자 통제 밖에서 계속되고, 취소 버튼이 없어졌는데 작업이 성공했다고 오인할 수 있다. 충돌 dialog 전역 문제(F005)와 결합하면 회복이 더 어렵다.
- Suggested Action: App-level job store를 도입해 `jobId → owner(tabId, side, operation, state)`를 보존하고, 탭 전환 시에도 진행/취소를 표시하거나 명시적으로 “백그라운드 작업” 목록을 제공한다. 동일 pane 동시 실행은 직렬화/차단하거나 각 job을 독립 UI로 표시한다. 탭 닫기 정책도 cancel-and-wait 또는 background confirmation으로 정의한다.
- Re-audit Method: 대용량 copy를 시작한 뒤 탭 전환/닫기, 반대 패널 작업 동시 실행, 동일 pane double invoke를 순서대로 수행해 모든 job의 진행·취소·완료 결과가 관찰되는지 확인한다.
- Confidence: 0.99

### [A03-F009] 삭제 Undo가 복원 없이 toast만 표시되고 모든 사용자 문서는 복원을 약속한다

- Pass: Implementation Compliance
- Pattern: IMP-001, DOC-BACKFILL-001
- Area: Recycle Bin, Undo stack, safety UX
- Severity: Major
- Status: Confirmed
- Summary: ScanView는 삭제된 파일을 `deleteStack`에 넣지만 `doUndo`가 복원 API를 호출하지 않고 안내 toast만 표시한다. 복원 버튼은 disabled이며 FilePane/FolderTree에는 Undo 경로가 없다.
- Evidence:
  - `spec.md:23,32`는 휴지통 이동과 삭제 파일 복원(Undo)을 성공 기준으로 명시한다.
  - `designs.md:48-49`, `README.md:57,106,224`도 Undo가 즉시 복원된다고 설명한다.
  - `src/components/ScanView.svelte:625-647`은 삭제 성공 뒤 `deleteStack`에 저장하지만, `665-668`의 `doUndo`는 `restoreRecycleNotice` toast만 표시한다.
  - `src/components/ScanView.svelte:943-949`의 Restore 버튼은 `disabled={true}`이고 `restoreUnsupportedTitle`을 표시한다. Rust command 목록에는 휴지통 항목 식별/복원 command가 없다.
  - `CHANGELOG.md:60`은 실제 복원 없는 Undo를 비활성화했다고 기록하지만 README/spec/designs/구현 요약의 완료 주장과 동기화되지 않았다.
- Expected Basis: 사용자가 삭제 전후에 실제 파일을 원래 위치로 복원할 수 있거나, 복원이 지원되지 않는다면 모든 사용자 문서가 그 사실을 명시해야 한다.
- Actual: Ctrl+Z/Undo를 눌러도 파일이 복원되지 않는다. 삭제된 행을 재삽입하지 않는 것은 stale UI를 막지만, 안전성 기능 자체가 없다.
- Impact: 핵심 안전장치가 없는 상태에서 사용자는 복원이 된다고 믿고 대량 삭제할 수 있다. 휴지통 수동 복원은 앱의 선택·원래 경로·충돌 정책과 연결되지 않는다.
- Suggested Action: 원래 path, trash item identity, collision policy를 보존하는 실제 restore command와 실패/부분 복원 결과를 구현하거나, 기능을 제거하고 모든 문서·버튼·단축키·README를 “휴지통 수동 복원만 지원”으로 정렬한다. 구현 전 자동 선택 삭제의 추가 confirmation을 강화한다.
- Re-audit Method: 파일/폴더 삭제 후 Ctrl+Z, toolbar, 탭 전환, 원래 경로 충돌 상황에서 실제 bytes와 휴지통 상태를 확인한다. 지원하지 않는다면 문서 grep 및 UI에서 Undo 약속이 0건인지 확인한다.
- Confidence: 1.0

### [A03-F010] 공통 토큰에서 유사도 후보 쌍이 O(n²)로 폭발해 100k 스캔 목표를 깨뜨린다

- Pass: Debug / Engineering Quality
- Pattern: ARCH-001, TEST-001
- Area: similarity candidate generation, memory bound, large-folder performance
- Severity: Major
- Status: Confirmed
- Summary: inverted index를 사용하지만 각 토큰의 모든 파일 조합을 `candidate_pairs`와 `seen_pairs`에 전부 materialize한다. 100,000개 파일이 공통 토큰 하나를 공유하면 약 5,000,000,000쌍이 생성된다.
- Evidence:
  - `src-tauri/src/engine/similarity.rs:201-240`은 토큰별 list의 모든 `i < other` 조합을 HashSet과 Vec에 저장한다. 후보 상한, token frequency cap, backpressure가 없다.
  - `similarity.rs:243-316`은 materialized pair 전체를 Rayon으로 처리한다. `size` prefilter도 같은 크기의 adversarial 파일에는 효과가 없다.
  - `spec.md:17-24`의 100,000개 25초 성공 기준과 `audit_roadmap.md:30`의 55fps/25초 게이트가 있다.
  - 현재 `tests/project-contracts.test.mjs`와 Rust tests에는 similarity adversarial benchmark/메모리 상한 테스트가 없다.
- Expected Basis: 100k 스캔 시간이 제한되고, 입력 이름 분포가 adversarial이어도 OOM/무한 대기 없이 결과 또는 명시적 제한 상태를 반환해야 한다.
- Actual: “공통 이름 토큰” 디렉터리에서 후보 pair vector/hashset이 수십 GB 이상으로 증가해 process OOM 또는 장시간 정지가 예상된다.
- Impact: 파일 관리자 전체가 응답하지 않거나 scan worker가 실패한다. 사용자는 부분 결과를 받을 수도 없고 취소도 allocation 폭발 후에는 제때 처리되지 않을 수 있다.
- Suggested Action: 토큰 빈도 상한·결정적 후보 샘플링·크기/내용 hash bucket 우선순위·pair budget을 설계한다. 예산 초과는 `incomplete` 결과와 UI 경고로 반환하고 adversarial benchmark를 CI에 추가한다. exact hash grouping은 pair materialization과 분리한다.
- Re-audit Method: 동일 토큰·동일 크기인 10k/100k 이름 fixture로 peak RSS, elapsed time, cancellation latency를 측정하고 pair budget 초과 시 명시적인 bounded result인지 확인한다.
- Confidence: 0.99

### [A03-F011] 속성 조회의 progress와 result 수명이 item/job 단위로 격리되지 않는다

- Pass: Debug / Engineering Quality
- Pattern: DBG-002, JOB-ISOLATION
- Area: PropertiesDialog, recursive metadata, stale result
- Severity: Major
- Status: Confirmed
- Summary: `get_item_properties`에는 item/job ID가 없고 `PropsProgress`도 path/ID가 없다. FolderTree와 양쪽 FilePane의 여러 PropertiesDialog가 동일 progress를 모두 소비한다. 빠르게 A→B를 조회하면 완료 순서에 따라 stale props가 표시될 수 있다.
- Evidence:
  - `src-tauri/src/main.rs:2350-2357`의 `PropsProgress`는 file/dir/size만 포함하고, `2401-2475`의 command는 path만 받으며 취소 계약이 없다.
  - `src/components/PropertiesDialog.svelte:19-59`는 `visible/itemPath` 변경마다 `loadProperties`를 시작하지만 generation/request path 검사가 없고 `unlisten`을 공유한다.
  - `PropertiesDialog.svelte:42-49`는 전역 `props-progress`를 path 비교 없이 반영한다. App은 `FolderTree`와 좌우 `FilePane`에 여러 dialog를 렌더링한다.
  - 재귀 오류를 조용히 누락하는 backend 경로는 `main.rs:2367-2398`에도 존재한다.
- Expected Basis: 속성·progress는 현재 선택 item과 동일한 수명/식별자를 가져야 하고, 큰 폴더 조회가 다른 dialog의 진행률을 덮어쓰지 않아야 한다.
- Actual: 다른 폴더의 counter가 dialog에 보이고, A 응답이 B 선택 뒤 `props`를 덮어쓸 수 있다. 사용자가 닫아도 worker는 취소되지 않는다.
- Impact: 크기/개수/날짜를 잘못 보고 삭제·이동 결정을 내릴 수 있고, 대형/NAS 폴더를 닫은 뒤에도 worker와 이벤트가 계속 남는다.
- Suggested Action: `propertiesJobId`와 path를 payload에 넣고 request generation을 사용한다. recursive count에 cancel token, max depth/entry budget, incomplete/error 상태를 추가하고 dialog unmount/close에서 취소한다.
- Re-audit Method: 두 dialog/패널에서 서로 다른 대형 폴더를 동시에 조회하고 A/B resolve 순서를 뒤집어 최종 path·counter·listener 수명을 확인한다.
- Confidence: 0.96

### [A03-F012] ScanView의 전역 키보드 listener가 좌우 패널·입력 컨텍스트를 구분하지 않는다

- Pass: Implementation Compliance / Debug
- Pattern: IMP-003, JOB-ISOLATION
- Area: keyboard selection/delete/undo, dual scan panes, form controls
- Severity: Major
- Status: Confirmed
- Summary: FilePane은 `isActive`를 검사하지만 ScanView는 active side/target 검사가 없는 `<svelte:window>` keydown을 각 인스턴스가 등록한다. 좌우 scan 결과가 동시에 열리면 한 번의 Ctrl+A/Delete/Escape/Ctrl+Z가 두 패널에 모두 적용된다. FilePane의 global handler도 search input에 포커스가 있어도 파일 작업 단축키를 가로챈다.
- Evidence:
  - `src/components/TabGroup.svelte:78-91`, `143-156`은 좌우 `ScanView`를 동시에 렌더링할 수 있다.
  - `src/components/ScanView.svelte:784-807`, `854`는 active side 또는 `event.target` 검사 없이 전역 keydown을 처리한다.
  - `src/components/FilePane.svelte:1299-1332`는 `isActive`만 검사하고 input/select/textarea 컨텍스트는 제외하지 않는다. search input에서 Ctrl+A/C/V/Delete가 file selection/operation으로 해석될 수 있다.
  - 정적 테스트 `tests/project-contracts.test.mjs:217-241`은 role/handler 존재만 확인하고 패널 간 dispatch 및 form-control 회귀를 확인하지 않는다.
- Expected Basis: Windows 파일 관리자 단축키는 현재 focus/active pane에만 적용되고, destructive shortcut은 명시적 파일 컨텍스트에서만 실행되어야 한다.
- Actual: 양쪽 ScanView가 모두 전역 이벤트를 처리하며, 검색/숫자 입력 중에도 파일 작업 handler가 실행된다. ConfirmDialog/ConflictDialog focus trap도 없어 keyboard 사용자가 modal을 안정적으로 제어하기 어렵다.
- Impact: 선택 집합이 양쪽에서 함께 바뀌고 Delete 확인창이 중복 표시되거나, 검색어 입력 중 Ctrl+A/삭제가 파일 작업으로 바뀐다. 이는 완전한 keyboard UX와 안전한 선택 동작을 모두 깨뜨린다.
- Suggested Action: pane/scan instance에 명시적 focus ownership을 두고 전역 handler에서 `event.target`이 입력 컨트롤이면 반환한다. ScanView는 active pane 또는 해당 element 내부 event만 처리하게 한다. modal open 시 focus 이동, Escape/Enter, focus trap을 정의한다.
- Re-audit Method: 좌우 scan 결과를 동시에 열어 각 패널에서 Ctrl+A/Delete/Escape/Ctrl+Z를 순차 입력하고, search/rename/create input에 포커스한 상태에서 Ctrl+A/C/V/Delete를 확인한다. modal keyboard traversal도 기록한다.
- Confidence: 0.98

### [A03-F013] `window.__mdi_fileOps`가 stale closure로 남아 ScanView/탭 전환 후 숨은 파일 작업을 실행할 수 있다

- Pass: Debug / Engineering Quality
- Pattern: DBG-002, STALE-RESULT
- Area: Ribbon dispatch, component unmount, stale selection/path
- Severity: Major
- Status: Confirmed
- Summary: 활성 FilePane이 `window.__mdi_fileOps`를 등록하지만 비활성화/unmount 시 지우는 cleanup이 없다. 그 FilePane이 ScanView로 교체되거나 tab이 바뀌어도 Ribbon은 이전 component closure를 호출할 수 있다.
- Evidence:
  - `src/components/FilePane.svelte:1438-1455`는 `isActive`일 때만 `window.__mdi_fileOps`를 대입하고 cleanup/owner check가 없다.
  - `src/components/TabGroup.svelte:78-108`은 scan 활성 시 FilePane을 unmount하고 ScanView를 표시한다.
  - `src/components/Ribbon.svelte:9-19`는 현재 tab/side identity를 확인하지 않고 global `window.__mdi_fileOps[action]()`를 호출한다.
  - FilePane operation closures는 local `path`, `sourceFiles`, `selectedIds`를 캡처한다(`FilePane.svelte:961-1024,1092-1135`).
- Expected Basis: Ribbon action은 현재 표시 중인 활성 pane의 최신 상태만 대상으로 해야 하며, unmounted component closure를 통해 파일을 변경하면 안 된다.
- Actual: ScanView가 열린 뒤 Ribbon Delete/Copy/Paste를 누르면 이전 FilePane의 stale selection/path closure가 실행될 수 있다. 새 탭이 scan 상태이면 더 이상 해당 FilePane가 없는데도 global command가 남는다.
- Impact: 화면에 보이지 않는 이전 목록의 파일을 삭제·복사·이동할 수 있다. 사용자는 ScanView의 선택과 Ribbon action이 연결되어 있다고 오인한다.
- Suggested Action: global object 대신 App-level command bus를 사용해 `{tabId, side, view, generation}`을 검증한다. FilePane effect cleanup에서 owner가 자신일 때만 global entry를 제거하고, ScanView/탭 전환 시 Ribbon을 명시적으로 disable 또는 ScanView action으로 연결한다.
- Re-audit Method: FilePane에서 파일을 선택한 뒤 scan을 시작하고, Ribbon 각 file-op을 클릭한다. 탭 전환/닫기 후 같은 클릭을 반복해 command가 실행되지 않거나 현재 view의 대상만 사용되는지 확인한다.
- Confidence: 0.98

### [A03-F014] CI와 실제 테스트가 파일 작업/NSIS/Portable 런타임 gate를 검증하지 않는다

- Pass: Debug / Engineering Quality
- Pattern: TEST-001, BUILD-001
- Area: CI/CD, integration/E2E, packaging, release gate
- Severity: Major
- Status: Confirmed
- Summary: 로컬 정적/단위 테스트와 build는 통과했지만 실제 copy/move/delete/trash/search/properties/archive/thumbnail command와 Windows WebView runtime을 호출하는 테스트가 없다. CI도 Node 계약 테스트와 Rust helper 테스트만 수행하며 Tauri packaging 또는 browser harness를 실행하지 않는다.
- Evidence:
  - `.github/workflows/quality.yml:19-29`는 `npm ci`, fmt, `npm test`, `npm run build`, npm audit, debug cargo test, clippy, RustSec만 실행한다. `tauri build`, NSIS/portable artifact smoke, `tests/browser/*` 실행, 실제 Tauri IPC E2E가 없다.
  - `tests/project-contracts.test.mjs`는 소스 정규식·번역·virtual window·순수 store만 검사한다. `tests/browser/GalleryHarness.svelte`는 100k gallery 표면을 제공하지만 package script/CI에서 실행되지 않는다.
  - `cargo test --all-targets`와 `--release`는 25 passed/2 ignored다. `main.rs`의 동작 테스트는 helper/staging/limit 중심이며 `copy_files_sync`, `move_files_sync`, `delete_files`, `search_files`, `get_item_properties`, `compress_files`, `extract_zip`, conflict dialog/trash를 실제 호출하지 않는다.
  - `spec.md:898`은 debug/release clippy와 symlink/archive/NSIS/portable E2E 기록을 5·6차 감사 종료 조건으로 요구한다. `IMPLEMENTATION_SUMMARY.md:251`도 실제 100k FPS, archive Tauri E2E, NSIS/Portable 검증이 남았다고 명시한다.
  - 이번 감사에서 `npm run tauri:build -- --no-bundle`과 `npm run tauri:build`은 각각 raw executable/NSIS 생성까지 통과했지만 실행·설치·WebView2·파일 fixture 검증은 하지 않았다.
- Expected Basis: Phase gate의 결정적 failure-mode regression과 packaging/runtime evidence. build 성공만으로 파일 데이터 무결성이나 사용자 UX를 PASS로 볼 수 없다.
- Actual: CI green은 소스 존재와 helper 계약을 증명할 뿐, 사용자가 Windows 11 앱에서 실제 작업을 수행할 수 있는지, cancel/conflict/trash/rollback이 맞는지 증명하지 않는다.
- Impact: F001~F013과 같은 결함이 merge/release gate를 통과할 수 있다. 특히 NSIS 설치 후 permission/capability/WebView2 차이와 raw portable 실행 차이를 조기에 발견하지 못한다.
- Suggested Action: Windows CI에 non-destructive temp fixture 기반 Tauri IPC E2E를 추가한다. long path/UNC, permission/incomplete scan, stale navigation, two-job conflict, cancel at staging, cross-volume fallback, recycle-bin result, archive residue, install/portable launch, browser harness를 분리된 job으로 기록한다. ignored test는 이유·대체 검증·만료 조건을 명시한다.
- Re-audit Method: CI가 fresh checkout에서 `npm ci`, `npm test`, `cargo test`와 Tauri E2E/NSIS/portable smoke를 실행하고, 각 실패 fixture의 결과·artifact·잔여 파일을 보존하는지 확인한다.
- Confidence: 1.0

### [A03-F015] build script가 artifact 누락을 성공으로 끝내고 재현성·안전성 문서와 어긋난다

- Pass: Debug / Engineering Quality
- Pattern: BUILD-001, DEP-001
- Area: `build.ps1`, output packaging, reproducible build
- Severity: Major
- Status: Confirmed
- Summary: `build.ps1`은 현재 working directory를 script root로 취급하고, 이름만 같은 프로세스를 강제 종료하고, output을 정리한다. Tauri build 성공 뒤 NSIS/portable artifact가 없어도 warning만 출력하고 exit 0으로 끝난다. 또한 release dependency 설치에 `npm install`을 사용한다.
- Evidence:
  - `build.ps1:15-19`는 `$PSScriptRoot`가 아니라 `Get-Location`을 사용해 다른 cwd에서 실행하면 output/target 경로가 달라진다.
  - `build.ps1:60-84`는 `MDI_Cleaner_Portable`, `mdi-cleaner-backend`, `MDI Cleaner`라는 프로세스 이름을 찾아 `Stop-Process -Force`하고 output을 재귀 정리한다.
  - `build.ps1:87-90`은 lockfile 재현 설치인 `npm ci`가 아니라 `npm install`을 호출한다.
  - `build.ps1:124-142`는 NSIS exe가 없을 때 아무 오류도 내지 않고, portable binary가 없을 때도 warning만 낸다. `145-146`에서 성공을 출력한다.
  - `BUILD_GUIDE.md:117-121`은 output에 portable/installer가 강제 생성된다고 설명하지만, `172`는 현재 package script와 다른 `pnpm build`, `188`은 이미 `2.1.0-alpha.7`인 파일에 `2.1.0-alpha.5` 버전을 요구한다. `audit_roadmap.md:12,51,62`에도 이전 command 수와 `mdi-backend` package명이 남아 있다.
- Expected Basis: BUILD-001의 문서 명령·artifact tree 일치, deterministic install, artifact 누락 시 non-zero gate, 정상 파일 보존 원칙
- Actual: script를 잘못된 cwd에서 실행하거나 output/installer가 누락되어도 잘못된 위치의 결과 또는 성공 exit가 나올 수 있다. packaging 문서와 버전/명령 기준도 현재 코드와 불일치한다.
- Impact: 배포 자동화가 오래된/없는 exe를 성공으로 보고할 수 있고, 개발자의 동일 이름 프로세스 또는 output 데이터를 예고 없이 종료·삭제할 수 있다. 재현 가능한 release audit가 어렵다.
- Suggested Action: `$PSScriptRoot` 기반 경로를 사용하고, process 종료/output cleanup은 명시적 opt-in과 정확한 PID/출력 경계 검증을 둔다. `npm ci`를 사용하며 NSIS/portable 예상 파일을 exact assertion하고 누락 시 실패시킨다. BUILD_GUIDE/audit_roadmap의 명령·버전·package명을 실제 manifest와 동기화한다.
- Re-audit Method: 다른 cwd에서 script를 dry-run/fixture로 실행하고, artifact를 의도적으로 누락하거나 copy를 실패시켜 non-zero인지 확인한다. fresh checkout과 lockfile 변경 없는 두 실행의 artifact 경로·hash를 비교한다.
- Confidence: 0.99
- Notes: 이 감사에서는 `build.ps1`의 강제 종료/정리 부작용을 피하기 위해 실행하지 않았다. 독립 `npm run tauri:build`와 NSIS/raw 생성 자체는 통과했다.

### [A03-F016] scan ID 형식·필수성·이벤트 필터가 명세보다 느슨해 legacy 호출이 격리를 우회한다

- Pass: Implementation Compliance / Debug
- Pattern: IMP-001, ARCH-002
- Area: scan session identity, stale event/result, legacy fallback
- Severity: Minor
- Status: Confirmed
- Summary: 명세의 `scan:{tabId}:{side}:{startedAtMs}`와 달리 frontend는 하이픈 형식 ID를 생성한다. Rust command는 `Option<String>`을 받아 ID가 없으면 전역 취소 플래그로 fallback하고, ScanView는 payload의 scanId가 비어 있으면 현재 session에 적용한다.
- Evidence:
  - `spec.md:350`은 `scan:{tabId}:{side}:{Date.now()}` 형식과 scanId 기반 소비를 규정한다.
  - `src/App.svelte:367-372`는 `${tabId}-${side}-${Date.now()}`를 생성한다.
  - `src-tauri/src/main.rs:573-589`, `691-697`은 `Option<String>`을 받고 누락 시 `reset_scan_cancel`/`set_scan_cancelled` 전역 경로를 사용한다.
  - `src/components/ScanView.svelte:397-427`은 `if (scanId && d.scanId && d.scanId !== scanId) return` 조건이라 payload scanId가 없으면 통과한다. 결과도 `434`에서 result scanId가 없으면 reject하지 않는다.
- Expected Basis: 탭·패널별 `scanId/tabId/side` 필수 계약과 늦은 이벤트 차단
- Actual: 현재 정상 frontend는 ID를 보내지만, 누락/이전 caller/악성 fixture가 전역 취소와 느슨한 event acceptance를 사용할 수 있다. 형식 drift도 문서·테스트에서 감지되지 않는다.
- Impact: legacy/malformed invocation이 동시 스캔을 교차 취소하거나 진행률을 잘못된 패널에 반영할 수 있다. 현재 UI의 직접 실패보다 contract 회귀 위험이 크다.
- Suggested Action: scanId/tabId/side를 non-optional로 검증하고 잘못된 형식·side를 즉시 reject한다. frontend event/result는 세 필드 모두 현재 session과 일치할 때만 반영하고, legacy fallback은 제거하거나 별도 command로 격리한다.
- Re-audit Method: ID 누락·형식 오류·tab/side 불일치 event/result를 주입하고 두 scan이 서로 취소/갱신되지 않는지 확인한다. exact ID format contract test를 추가한다.
- Confidence: 0.95

### [A03-F017] 대량 삭제·ZIP 정보 조회·트리 열거가 main command에서 동기 실행되어 UI 취소/응답성을 보장하지 못한다

- Pass: Debug / Engineering Quality
- Pattern: DBG-001, ARCH-001
- Area: blocking worker boundary, delete/trash, get_zip_info, tree listing
- Severity: Minor
- Status: Confirmed
- Summary: scan/search/list/properties/thumbnail/archive/copy/move는 worker로 이동했지만 `delete_files`, `delete_items`, `get_sub_directories`, `get_zip_info`는 sync Tauri command다. 네트워크 휴지통·대량 삭제·큰 ZIP central directory가 command thread를 점유할 수 있고, delete에는 job 취소/progress가 없다.
- Evidence:
  - `src-tauri/src/main.rs:705-723`의 `delete_files`는 `trash::delete_all`을 직접 실행한다.
  - `main.rs:2190-2239`의 `delete_items`는 여러 항목을 loop하며 `trash::delete`를 직접 호출한다.
  - `main.rs:772-802`의 `get_sub_directories`와 `2244-2329`의 `get_zip_info`도 `spawn_blocking` wrapper가 없다. `get_zip_info`에는 archive resource limit도 적용되지 않는다.
  - 정적 테스트는 `list_directory` worker만 확인한다(`tests/project-contracts.test.mjs:321-324`).
- Expected Basis: `spec.md:863`의 동기 I/O/CPU worker 격리와 Windows UI 응답성, 사용자 목표의 취소·진행 가능성
- Actual: delete/tree/ZIP-info operation은 backend command 실행 중 UI event 처리·취소가 지연될 수 있다. 대량 삭제의 중간 상태는 사용자에게 전달되지 않는다.
- Impact: NAS/FAT32/Recycle Bin 지연에서 앱이 멈춘 것처럼 보이고, 사용자가 중복 실행하거나 강제 종료할 수 있다. ZIP 정보 조회는 큰/악성 central directory에서 응답성을 잃는다.
- Suggested Action: delete/tree/ZIP-info를 bounded `spawn_blocking` job으로 옮기고, delete에는 per-job progress/cancel 및 partial result를 도입한다. ZIP info에도 container entry/size limit을 공통 적용한다.
- Re-audit Method: 많은 항목의 trash mock, 느린 UNC/NAS provider, 큰 ZIP fixture로 UI frame/event latency와 cancel latency를 측정한다. partial delete result와 residue를 확인한다.
- Confidence: 0.91
- Notes: Tauri command 실행 스케줄러가 일부 sync command를 별도 thread에서 호출할 수 있는지는 runtime 세부사항이므로 실제 GUI trace가 필요하다. 현재 코드에는 명시적 worker 경계가 없다.

## 6. Uncertainties and Clarifications Needed

1. **Long-path runtime 조건:** Windows LongPathsEnabled와 Tauri executable manifest가 raw `Path::exists`/canonicalize를 어느 범위까지 보완하는지는 이 환경의 GUI 실행으로 확인하지 못했다. 그래도 명세가 요구한 공통 `to_long_path` 선행 경계는 코드상 미충족이다.
2. **Overwrite 정책:** `spec.md` command 계약은 `on_conflict` 값을 받지만 overwrite를 실제로 원자 교체할지, 안전상 영구 비활성화할지 최신 제품 결정이 필요하다. 현재 버튼과 backend 동작은 서로 충돌하므로 PASS로 판정할 수 없다.
3. **Cross-volume move semantics:** 원본 삭제 실패 시 destination을 rollback할지 source+destination을 보존할지 제품이 정해야 한다. 어떤 선택이든 `FileOpResult`와 UI에 명시적인 상태가 필요하다.
4. **Undo 범위:** OS 휴지통 복원 command를 제품 범위에 다시 포함할지, README/spec/designs에서 안전성 성공 기준을 “수동 Recycle Bin 복원”으로 낮출지 인간 결정이 필요하다.
5. **Dependency lifecycle:** `cargo audit`는 종료 코드 0이지만 21개 allowed warning을 냈고 `bincode 1.3.3`은 unmaintained, 일부 Tauri GUI transitive crate에는 unmaintained/unsound advisory가 있다. 현재 owner·대체 시점·허용 범위가 문서화되지 않았다.

## 7. Perspective Decision

- Decision: **HOLD / REWORK REQUIRED**
- Rationale:
  - A03-F002는 자동 선택→삭제 경로의 Critical 데이터 무결성 위험이다.
  - A03-F001, F003~F009, F010, F012~F015는 파일 작업·동시성·문서화·release gate에 Major 결함 또는 검증 공백을 남긴다.
  - 로컬 정적 빌드/테스트는 통과했지만 실제 파일 command와 NSIS/Portable runtime E2E가 없으므로 전체 PASS 계열 판정을 할 수 없다.

### Verified Positive Controls

- `cargo fmt`, debug/release compile/test/clippy, npm build/test, npm audit는 현재 재현 실행에서 통과했다.
- copy/move/archive job 상태 map과 progress payload에는 jobId가 있고, archive에는 input/ZIP 예산과 staging cleanup 경로가 있다.
- reparse/symlink 차단 helper와 archive `enclosed_name`/단일 staging folder가 존재한다.
- preview generation과 gallery thumbnail queue에는 stale response 방어가 있으나, 일반 directory list/properties/conflict/scan event 전체로 확장되지는 않았다.

### Required Fixes Before Passing This Perspective

1. F002의 exact duplicate 판정·cache invalidation을 먼저 수정하고 삭제 직전 검증을 추가한다.
2. F001, F003, F004를 해결해 경로와 결과의 완전성·최신성을 보장한다.
3. F005~F009, F012~F013으로 job/conflict/undo/keyboard/Ribbon 수명 경계를 닫는다.
4. F010 성능 budget과 adversarial benchmark를 추가한다.
5. F014~F015의 실제 Windows runtime/packaging gate와 문서를 정렬한다.
6. F011/F017의 progress·cancel·worker 경계를 확인하고, 미해소 위험을 보존하려면 owner·만료 조건을 명시한 Accepted Risk로 기록한다.

## 8. Coder Handoff

`C:\LocalDev\rust\MDI_Cleaner\docs\multi_audit\1\sub_audit_03_engineering_reliability.md`를 먼저 읽고, 각 finding을 현재 `spec.md`·설계 문서·실제 코드와 대조하여 우선순위대로 수정하세요. 계약 변경이 필요하면 관련 문서를 먼저 갱신하고, 수정 후 debug/release 테스트·빌드·Windows 파일 작업 E2E·재감사 증거를 기록하세요.
