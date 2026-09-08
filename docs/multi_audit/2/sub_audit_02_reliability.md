# Sub Audit Report

## 1. Audit Metadata

- Audit Turn: 2
- Perspective: A02 파일관리 신뢰성·데이터 무결성
- User Goal: `$multi-audit 전체 기능 검사` 중 Rust 파일 CRUD, copy/move/rename/new/delete/verified-delete, ZIP compress/extract, staging commit/rollback, path/identity/source-target race, error/partial/cancel semantics와 실제 frontend result 소비를 독립 검증
- Audit Basis: Standard-backed
- Standard Path: `C:\LocalDev\rust\MDI_Cleaner\AI_AUDIT_DOC_STANDARD.md`; `C:\Users\temp\.codex\skills\multi-audit\references\report-contract.md`
- Repository Snapshot: `37b2a7d77f82ef49dc970e704d56c5174b7802d7` (`feature/v2-svelte-file-manager`)
- Audit Date: 2026-09-08 (Asia/Seoul)

## 2. Assigned Scope

- Rust/Tauri public file commands: `copy_files`, `move_files`, `rename_item`, `create_directory`, `delete_items`, `delete_verified_items`, `list_directory`, `get_sub_directories`, `validate_path`, `open_item`, `open_in_explorer`, `get_item_properties`, `read_text_file`, `get_thumbnail`, `compress_files`, `extract_zip`, archive/file-op cancellation, and scan/hash paths that feed file cleanup.
- Rust internals: `src-tauri/src/main.rs`, `src-tauri/src/engine/{identity,scanner,cache,similarity,model}.rs`.
- Frontend consumers: `src/lib/{tauri,file-operation-result,file-operation-job,pane-job-registry,pane-job-events}.js`, `FileOpProgress.svelte`, `FilePane.svelte`, `FolderTree.svelte`, `ScanView.svelte`, `PropertiesDialog.svelte`, and relevant App tab-close wiring.
- Failure modes: empty files/directories, permissions and missing paths, same/cross-volume move, conflict/target races, reparse/symlink boundaries, long paths, staging ownership/rollback, ZIP path/entry collisions, partial and cancelled results, and whether the UI commits only backend-proven paths.

## 3. Excluded and Uninspected Scope

- No `cargo build`, `cargo check`, `cargo test`, `clippy`, `npm test`, frontend build, GUI/Tauri run, installer/portable script, WinApp/UIA, physical USB/NAS, Recycle Bin, permission-injection, reparse/junction, or crafted ZIP runtime execution was performed. The user explicitly prohibited these operations.
- No user data, fixture, external drive, or existing project artifact was created, modified, or deleted. Only this report is written.
- Prior audit reports and other agents' conclusions were not read. Files under `docs/audit/` and other `docs/multi_audit` reports were not used as evidence.
- `get_zip_info` is registered in Rust but is absent from `src-tauri/permissions/allow-custom-commands.json` and from the current frontend command set; it was statically inspected as an internal/unshipped surface, not treated as a shipped UI path.
- The CLI entry point is a separately trusted, read-only scan surface per `spec.md`; it was inspected but not runtime-executed.

## 4. Evidence Examined

- Control documents read: `AGENTS.md`, `AI_AUDIT_DOC_STANDARD.md`, `spec.md`, `designs.md`, `IMPLEMENTATION_SUMMARY.md`, `BUILD_GUIDE.md`, `README.md`, and targeted `audit_roadmap.md` sections. The multi-audit report contract was read directly from the specified skill reference.
- Rust source: `src-tauri/src/main.rs` (command handlers, path/scope helpers, staging, copy/move, delete, archive, inline tests), `src-tauri/src/engine/identity.rs`, `scanner.rs`, `cache.rs`, `similarity.rs`, `model.rs`.
- Frontend source: `src/App.svelte`, `src/components/{FilePane,FolderTree,ScanView,FileOpProgress,ConflictDialog,PropertiesDialog}.svelte`, `src/lib/{tauri,file-operation-result,pane-job-registry,pane-job-events,tab-close-transaction}.js`.
- Static tests: `tests/file-operation-policy.test.mjs`, `tests/project-contracts.test.mjs`, `tests/destructive-ui.test.mjs`, `tests/interaction-policy.test.mjs`, plus Rust inline tests in `main.rs`, `scanner.rs`, `cache.rs`, and `similarity.rs`.
- Read-only inspection commands included `rg --files`, targeted `rg -n`/`Get-Content`, `git status --short`, `git rev-parse HEAD`, `git log -1`, and local Rust 1.96 standard-library documentation lookup for `std::fs::rename` replacement semantics. No mutation command was used.

## 5. Findings

### [A02-F001] verified-delete의 최종 path rebinding은 여전히 임의 대상을 휴지통으로 보낼 수 있고 승인 시점도 만료됨

- Pass: Security
- Pattern: `SEC-004`, `SEC-005`
- Area: `delete_verified_items` identity preflight와 Windows 휴지통 호출 사이의 object/path binding
- Severity: Critical
- Status: Confirmed
- Summary: 항목별 identity+전체 hash를 두 번 검사하지만 마지막 검사가 끝난 뒤 `trash::delete(path)`까지는 path만 전달된다. 같은 경로의 원본이 교체되면 검증하지 않은 객체를 휴지통으로 보낼 수 있다.
- Evidence:
  - `src-tauri/src/main.rs:1767-1778`의 `validate_verified_delete_identity`는 `validate_ipc_path`와 `read_file_identity`를 호출한다.
  - `src-tauri/src/main.rs:1780-1818`의 `delete_verified_items_with`는 같은 항목을 다시 검증한 뒤 `delete(&path)`를 호출한다.
  - `src-tauri/src/main.rs:1821-1825`의 public command는 `trash::delete(path)`를 주입한다. 휴지통 API에는 검증한 file ID와 삭제 객체를 원자적으로 결합하는 인자가 없다.
  - 최신 `spec.md`의 Exact duplicate·cache·삭제 계약은 이 창을 best-effort 잔여 위험으로 명시했지만, 명시 승인 만료일은 2026-08-31이고 감사일은 2026-09-08이다.
- Expected: 마지막 검증의 대상 객체만 휴지통으로 이동해야 한다. OS 원자 결합이 불가능하면 해당 기능은 유효한 human risk acceptance 없이는 PASS/배포 대상이 아니어야 한다.
- Expected Basis: `spec.md` 최신 `Exact duplicate·cache·삭제 계약`, `경로·archive·cache hard boundary`; AI 표준 `SEC-004`/`SEC-005`; Critical 데이터 손상 gate.
- Actual: `read_file_identity` 성공 후 `trash::delete(path)` 직전에 다른 프로세스가 `old -> backup`, `replacement -> old`를 수행할 수 있다. 두 preflight는 이 마지막 창을 덮지 못한다.
- Impact: 사용자가 선택·검증한 원본이 아닌 교체 파일이 휴지통으로 이동되며, 원본 보존과 exact 자동 선택의 데이터 무결성 보장이 깨진다. 승인 만료로 이 위험을 Accepted Risk로 처리할 근거도 현재 시점에는 없다.
- Fix: handle/PIDL 또는 OS가 보장하는 object-bound recycle 경로를 설계해 검증 객체와 recycle 객체를 결합한다. 결합이 보장되지 않는 동안 exact 자동 삭제를 차단하거나, 최소한 만료되지 않은 human 승인과 명시적 HOLD 정책을 배포 gate에 연결한다. 검증 API 자체는 재검증/handle lifetime/오류 시 보존 정책을 문서화한다.
- Re-audit: 교체 프로세스가 두 번째 preflight 직후 path를 바꾸는 race injection에서 replacement가 휴지통으로 가지 않고 원본/대체본 보존되는지 확인한다. 승인 문서의 owner·범위·만료 시각도 다시 검증한다.
- Owner: Architect / Coder / Human security owner
- Confidence: High
- Notes: 두 번의 preflight와 stale identity 거부는 batch 사이 교체를 막는 유효한 완화다. 그러나 마지막 path-only 호출 창의 존재 자체는 코드로 확인되며, 이를 false positive로 볼 수 없다. runtime race는 사용자 금지로 실행하지 않았다.

### [A02-F002] ZIP 해제 pre-existing staging 폴더를 소유권 확인 없이 무조건 삭제함

- Pass: Security
- Pattern: `SEC-004`, `IMP-001`
- Area: `extract_zip` staging ownership, precondition failure cleanup, rollback
- Severity: Critical
- Status: Confirmed
- Summary: staging 경로가 이미 존재하면 “이전 임시 폴더” 오류를 반환하지만, 바깥 cleanup이 그 동일 경로에 항상 `remove_dir_all`을 수행한다. 사용자 폴더나 다른 작업의 staging이 삭제될 수 있다.
- Evidence:
  - `src-tauri/src/main.rs:3778-3793`에서 `staging = dest/.mdi-extract-{xxh3(job_id)}`를 만들고, `staging.exists()`이면 즉시 `Err`를 반환한다.
  - `src-tauri/src/main.rs:3830-3833`은 작업 중 marker를 쓰지만, pre-existing 경로를 소유한 작업인지 검증하지 않는다.
  - `src-tauri/src/main.rs:3920-3922`는 inner closure의 성공/실패와 무관하게 `remove_dir_all(to_long_path(&staging))`를 실행한다. 따라서 3791-3793의 early return도 cleanup을 피하지 못한다.
  - 최신 `spec.md`는 archive marker를 진단 정보일 뿐 삭제 권한으로 신뢰하지 말고 crash residual을 보존하도록 한다.
- Expected: 현재 작업이 이 프로세스에서 새로 만들고 identity를 보유한 staging만 rollback해야 한다. 기존/불명확한 marker와 사용자 쓰기 가능 경로는 보존해야 한다.
- Expected Basis: `spec.md` Phase 4F 및 최신 `경로·archive·cache hard boundary`; AI 표준 `SEC-004`.
- Actual: `staging.exists()` 자체가 실패했을 때도 cleanup이 실행된다. 또한 존재 확인 후 `create_dir_all` 전에 다른 프로세스가 같은 경로를 만들면 foreign subtree에 marker/write/cleanup이 섞인다.
- Impact: valid destination 아래의 사용자 데이터 디렉터리 전체가 삭제될 수 있다. 이는 ZIP 내용과 무관한 직접적인 데이터 손실이며, crash residue 보존 계약도 우회한다.
- Fix: `create_dir`/`create_new`로 소유권을 원자적으로 확보하고 생성 성공 여부와 staging object identity를 scope 변수로 보존한다. 사전 존재 또는 ownership 불명확 시 cleanup하지 말고 오류만 반환한다. rollback은 own staging identity와 no-follow delete를 함께 검사하며, deterministic job hash만으로 소유권을 판단하지 않는다.
- Re-audit: destination에 unowned `.mdi-extract-{hash}` 폴더를 미리 둔 경우 command가 이를 보존하는지 확인한다. existence check와 create 사이에 foreign directory를 삽입해도 foreign content가 삭제되지 않는지, cancel/error/permission preflight 각각을 확인한다.
- Owner: Coder / Architect
- Confidence: High
- Notes: `recover_archive_staging`가 no-op인 것은 이 문제를 완화하지 않는다. 문제는 startup recovery가 아니라 command 종료 시 unconditional cleanup이다.

### [A02-F003] ZIP marker와 같은 이름의 archive entry가 marker 삭제 단계에서 유실됨

- Pass: Implementation
- Pattern: `IMP-001`, `TEST-001`
- Area: extraction payload namespace와 owner marker namespace 충돌
- Severity: Major
- Status: Confirmed
- Summary: marker를 staging 루트의 `.mdi-archive-owner.json`으로 만든 뒤 ZIP entry도 같은 상대 경로이면 `File::create`가 marker를 덮어쓰고, 확정 직전 marker 제거가 그 entry를 삭제한다.
- Evidence:
  - `src-tauri/src/main.rs:3830-3833`은 staging 폴더 안에 `.mdi-archive-owner.json` marker를 기록한다.
  - `src-tauri/src/main.rs:3847-3858`은 `entry.enclosed_name()` 결과를 그대로 `staging.join(relative)`에 쓰고 `File::create(to_long_path(&outpath))`로 기존 파일을 truncate한다.
  - `src-tauri/src/main.rs:3897-3901`은 같은 marker 경로를 `remove_file`한 뒤 staging을 final root로 rename한다.
  - ZIP은 entry 이름을 허용하지만 marker 전용 이름 예약 또는 충돌 검사는 없다. case-insensitive Windows 경로와 duplicate entry도 같은 `File::create` overwrite 경로를 공유한다.
- Expected: ZIP의 모든 안전한 entry가 보존되거나, marker/duplicate/case-collision을 사전에 명시적으로 거부하고 결과를 incomplete/error로 보고해야 한다.
- Expected Basis: `spec.md` Phase 4F ZIP staging·확정 계약, 최신 `보관 형식` 및 `경로·archive·cache hard boundary`; AI 표준 `IMP-001`/`TEST-001`.
- Actual: 루트 파일명이 marker와 정확히 같으면 entry 내용이 marker로 대체되고 바로 삭제된다. 같은 Windows 이름으로 접히는 `A.txt`/`a.txt` 또는 중복 entry도 마지막 내용이 앞선 내용을 조용히 덮는다. `success`는 파일 entry 수만 증가한다.
- Impact: 압축 해제 결과가 원본 archive와 다르고, 사용자에게 누락/덮어쓰기 오류가 보고되지 않는다. 백업·보관 복원에서 조용한 데이터 손실이 발생한다.
- Fix: marker를 payload 외부의 private staging metadata 위치에 두거나 marker 이름을 payload namespace에서 예약한다. extraction 전 normalized, case-folded, duplicate path map을 만들어 충돌을 reject하고, output file은 `create_new`/명시적 collision policy를 사용한다.
- Re-audit: root `.mdi-archive-owner.json`, duplicate exact name, Windows case-fold collision, file-vs-directory collision을 각각 포함한 ZIP fixture에서 최종 tree/hash와 `success/errors/partial`가 일치하는지 확인한다.
- Owner: Coder / Architect
- Confidence: High
- Notes: `enclosed_name()`은 traversal 방어이지 marker namespace 예약이나 duplicate collision 방어가 아니다.

### [A02-F004] no-replace helper가 일반 파일 복사 한 경로에만 적용되고 나머지 commit은 replace-capable `rename`임

- Pass: Security
- Pattern: `SEC-004`, `IMP-001`
- Area: target conflict TOCTOU와 staging commit atomicity
- Severity: Major
- Status: Confirmed
- Summary: `rename_no_replace`는 `copy_file_atomically`의 regular-file commit에서만 사용된다. 디렉터리 복사, same-volume move, rename, ZIP compress/extract commit은 point-in-time `exists()` 뒤 plain `std::fs::rename`을 사용하여 충돌 정책의 no-overwrite 계약을 닫지 않는다.
- Evidence:
  - `src-tauri/src/main.rs:1498-1513`은 Windows `MoveFileExW(..., 0)` no-replace helper를 정의하고, `1517-1519`는 non-Windows hard-link fallback을 정의한다.
  - 실제 helper caller는 `src-tauri/src/main.rs:1569`의 `copy_file_atomically` 한 곳이다.
  - directory copy commit은 `src-tauri/src/main.rs:1707-1725`의 `dst.exists()` 후 `std::fs::rename(staging, dst)`이다.
  - same-volume move는 `src-tauri/src/main.rs:2369` conflict check 후 `2435`에서 `std::fs::rename(src, target)`이다.
  - rename command는 `src-tauri/src/main.rs:2586-2593`에서 target check 후 plain rename을 한다.
  - archive commits는 `src-tauri/src/main.rs:3645-3649, 3716-3717` 및 `3785-3792, 3900-3901`에서 precheck 후 plain rename을 한다.
  - 로컬 Rust 1.96 `std::fs::rename` 문서는 destination이 존재하면 원래 파일을 replace할 수 있다고 설명한다. 코드에는 target absence를 commit 시점에 원자적으로 보장하는 호출이 없다.
- Expected: `spec.md` 최신 계약의 `MOVEFILE_REPLACE_EXISTING` 미사용 no-replace가 모든 user-data commit 경로에서 적용되어 concurrent target winner 하나만 남아야 한다. `ask/auto_rename/skip`에는 overwrite가 없어야 한다.
- Expected Basis: `spec.md` 최신 `비동기 owner·작업·결과 계약`의 file staging commit, `designs.md` no-replace 결정; AI 표준 `SEC-004`.
- Actual: target가 check 뒤 생성되면 directory copy/move/rename/archive commit이 replace-capable rename semantics에 노출된다. 기존 regular-file copy만 helper가 있어도 나머지 caller의 overwrite가 막히지 않는다.
- Impact: 다른 job 또는 사용자가 만든 target을 덮어써 사용자 데이터가 손실되거나, archive 결과가 사용자 파일을 교체할 수 있다. conflict UI가 정상 입력만 처리해도 TOCTOU가 우회한다.
- Fix: 파일과 디렉터리 모두에 Windows no-replace commit helper를 적용하고 target parent/reparse identity를 commit 직전 확인한다. cache/thumbnail처럼 의도적으로 replace하는 내부 cache 경로는 별도 `replace` helper로 이름과 계약을 분리한다. 모든 commit 실패는 own staging만 rollback한다.
- Re-audit: copy file, copy directory, same-volume move, rename, compress, extract 각각에서 target absent check 뒤 target creation을 주입하고 winner 1/loser error, 기존 target byte-preservation, staging 0을 확인한다. 기존 R13 helper 전용 test만으로는 충분하지 않다.
- Owner: Coder / Architect
- Confidence: High
- Notes: `cache.rs`의 atomic replace와 thumbnail cache rename은 사용자 payload가 아닌 cache replacement로 별도 분류했다. 이 finding은 user-data commit call-site만 대상으로 한다.

### [A02-F005] scanner와 identity helper가 stable handle/no-follow 없이 경로를 여러 번 열어 혼합 hash와 reparse 대상 읽기를 허용함

- Pass: Security
- Pattern: `SEC-004`, `DBG-002`
- Area: scan identity/content hash consistency, source path/reparse race
- Severity: Major
- Status: Confirmed
- Summary: scanner는 열거 시점의 `symlink_metadata`만 확인하고, 이후 `metadata`·head·tail·full hash·identity를 여러 path open으로 수행한다. Windows identity open에도 `FILE_FLAG_OPEN_REPARSE_POINT`가 없으며, path 교체/내용 변경 중에도 `exact_verified=true` entry가 만들어질 수 있다.
- Evidence:
  - `src-tauri/src/engine/scanner.rs:93-116`의 `compute_hashes`는 head, tail, full hash를 각각 별도 path open으로 읽는다.
  - `src-tauri/src/engine/scanner.rs:125-139`의 `build_entry`는 초기 `metadata`와 hash 이후 `read_path_metadata_identity`를 별도 시점에 수행한다.
  - `src-tauri/src/engine/scanner.rs:181-201`의 열거는 `symlink_metadata`로 link/reparse를 한 번 검사한 뒤 path를 보관한다. `283-321`에서 `build_entry(path).ok()` 또는 cache hit로 나중에 path를 다시 연다.
  - `src-tauri/src/engine/identity.rs:38-49, 133-148`의 `hash_file`/`read_path_identity`/`read_file_identity`는 path 기반 `File::open`과 `metadata`를 사용한다.
  - `src-tauri/src/engine/identity.rs:44-79` Windows `CreateFileW`에는 `FILE_FLAG_OPEN_REPARSE_POINT`가 없고 `FILE_FLAG_BACKUP_SEMANTICS`만 있다.
- Expected: 동일 object의 stable handle 또는 no-follow open에서 identity와 전체 content hash를 함께 취득하고, read 중 identity/size drift 또는 reparse race는 cache miss/incomplete/error로 처리해야 한다.
- Expected Basis: `spec.md` `FileIdentity`, exactVerified, scan cache 및 최신 `경로·archive·cache hard boundary`의 no-follow/identity 불변조건; AI 표준 `SEC-004`/`DBG-002`.
- Actual: 파일이 head read와 full read 사이에 변경되면 서로 다른 snapshot이 합쳐질 수 있다. 열거 후 path가 symlink/junction 또는 다른 file로 교체되면 후속 open이 새 대상/외부 대상을 읽을 수 있는데, 성공 entry는 `exact_verified: true`로 표시된다.
- Impact: exact group이 잘못 묶이거나 cache가 실제 현재 object를 대표하지 않으며, 이후 verified-delete preflight에 잘못된 fingerprint가 전달될 수 있다. reparse swap은 WebView 허용 root 밖의 내용을 hash하는 경로가 될 수 있다.
- Fix: Windows `OPEN_REPARSE_POINT`/handle-based metadata와 same-handle streaming hash를 사용하고, 시작·종료 identity/length 비교가 일치하지 않으면 entry를 버리고 incomplete warning을 남긴다. scanner와 verified identity 모두 path-only fallback을 hard boundary 밖으로 두지 않는다.
- Re-audit: 해시 중 파일 replace/rename/reparse 삽입과 동시 content mutation을 주입해 `exactVerified=false` 또는 명시적 incomplete/error가 되는지, 외부 target 내용이 scan/cache에 들어가지 않는지 확인한다.
- Owner: Coder / Architect
- Confidence: High
- Notes: 초기 `symlink_metadata` 검사와 recursive link rejection은 정상 경로를 방어하지만, 검사 후 open까지의 race와 handle follow를 제거하지 않는다. runtime injection은 실행하지 않았다.

### [A02-F006] 파일별 hash/identity 오류를 `filter_map(... .ok())`로 묵살하여 불완전 scan을 성공처럼 반환함

- Pass: Implementation
- Pattern: `IMP-001`, `IMP-003`, `TEST-001`
- Area: scan stage error propagation, complete/warnings contract, frontend result consumption
- Severity: Major
- Status: Confirmed
- Summary: directory enumeration 오류는 반환되지만 개별 파일의 open/hash/identity 오류는 결과에서 조용히 제거된다. `ScanResult.complete`와 warnings에는 이 stage 오류가 반영되지 않고, frontend는 성공 toast를 표시할 수 있다.
- Evidence:
  - `src-tauri/src/engine/scanner.rs:281-321`의 `par_iter().filter_map`은 모든 `build_entry(path)` 결과를 `.ok()`로 바꾸며 `None`을 diagnostic으로 보존하지 않는다.
  - `src-tauri/src/engine/scanner.rs:323-335`는 `processed`를 증가시키고 `entry`만 collect하므로 누락 파일 수가 result에 나타나지 않는다.
  - `src-tauri/src/engine/scanner.rs:349-377`의 `complete`는 grouping outcome만 사용하며 build failure를 false로 내리지 않는다.
  - `src/components/ScanView.svelte:509-525`는 `files/stats/warnings`를 저장하고 warnings만 toast한다. stage error가 warnings에 없으면 success toast로 끝난다.
- Expected: per-file metadata/hash failure는 `complete:false`와 경고/오류 목록으로 보존하거나 scan 자체를 실패시켜야 한다. 불완전 scan에서는 exact 자동 선택과 destructive follow-up을 fail-closed해야 한다.
- Expected Basis: 최신 `spec.md`의 recursive reader error 계약(`complete:false` 또는 명시적 오류), `ScanResult`/`exactVerified` 계약, AI 표준 `IMP-001`/`IMP-003`/`TEST-001`.
- Actual: 파일이 scan 이후 사라지거나 권한이 바뀌거나 read/hash가 실패해도 해당 파일만 누락되고 다른 파일로 grouping이 계속된다. result에는 누락 사실이 없다.
- Impact: 중복 파일이 발견되지 않거나 사용자가 결과가 전체 디렉터리를 대표한다고 오인한다. 데이터 정리 completeness와 성능/정확성 판단이 모두 왜곡된다.
- Fix: parallel stage에서 파일별 error를 bounded diagnostic collector에 저장하고, 하나라도 누락되면 `complete:false`와 stable warning code를 반환한다. ScanView는 incomplete 상태를 눈에 띄게 표시하고 exact auto-select/delete CTA를 차단하거나 재검증을 요구한다.
- Re-audit: 열거 후 파일 삭제, permission deny, file replacement, cache read failure를 각각 주입해 결과의 `files`, `complete`, warnings, UI action gating이 일관되는지 확인한다.
- Owner: Coder / Architect
- Confidence: High
- Notes: `collect_paths_cancelable`의 directory/read_dir 오류는 명시적 `Err`로 처리된다. 이 finding은 그와 달리 per-file `build_entry` 실패만 묵살하는 경로에 한정된다.

### [A02-F007] archive `FileOpResult`를 frontend가 버려 skip/partial을 성공으로 표시함

- Pass: Implementation
- Pattern: `IMP-001`, `IMP-003`, `TEST-001`
- Area: compress/extract result consumption and user-visible completion semantics
- Severity: Major
- Status: Confirmed
- Summary: FilePane의 압축/해제 handlers는 backend `FileOpResult`를 await하지만 반환값을 변수에 담지 않는다. backend가 `skipped`를 포함한 Ok result를 반환하는 경우에도 항상 완료 toast를 표시한다.
- Evidence:
  - `src/components/FilePane.svelte:1327-1343`의 `doCompress`는 `await cmd("compress_files", ...)` 뒤 무조건 `compressComplete` toast를 표시한다.
  - `src/components/FilePane.svelte:1355-1367`의 `doExtract`도 `FileOpResult`를 무시하고 무조건 `extractComplete` toast를 표시한다.
  - `src-tauri/src/main.rs:3689-3694`는 enumeration 뒤 source가 사라지면 `skipped += 1` 후 계속 ZIP을 확정할 수 있다. 이 경우 command는 error가 아닌 `Ok(FileOpResult)`다.
  - File/move paste 경로(`FilePane.svelte:1164-1179`)는 errors/skipped를 읽는 반면 archive 경로에는 동등한 소비가 없다.
- Expected: `success`, `skipped`, `partial`, `cancelled`, `errors`, `completedPaths`를 읽어 실제 commit 결과와 사용자 메시지를 일치시켜야 한다. 일부 입력만 archive에 포함되면 명시적 incomplete/warn 또는 실패여야 한다.
- Expected Basis: `spec.md` `FileOpResult` 및 Phase 4F archive progress/staging 계약; AI 표준 `IMP-001`/`IMP-003`.
- Actual: 입력이 enumeration 이후 사라져 archive가 일부만 생성되어도 UI는 성공으로 알리고, 사용자는 누락을 알 수 없다. 다른 archive 오류는 Err로 catch되지만, 정상 Ok+skip/partial contract가 blind spot이다.
- Impact: 보관본이 선택한 입력의 완전한 사본이라고 잘못 믿게 되며 원본 삭제/정리 후 누락을 발견하지 못할 수 있다.
- Fix: result를 변수로 받아 `errors/skipped/partial/cancelled`를 표시하고, `completedPaths`가 실제 output commit과 일치하는지 확인한다. backend도 source disappearance를 warning/partial로 명시하고 UI는 zero-error success를 조건부로 표시한다.
- Re-audit: enumeration 중 source 삭제/권한 변경/drive disconnect를 주입해 archive output, result fields, toast, refresh가 서로 같은 결론을 내리는지 확인한다.
- Owner: Coder / Architect
- Confidence: High
- Notes: cancellation이나 대부분의 I/O 실패가 Err로 올라오는 것은 완화지만, Ok result의 skip/partial을 무시하는 구체적 소비 결함은 남는다.

### [A02-F008] backend file/archive job의 전역 8개 상한과 pane ownership이 강제되지 않음

- Pass: Debug
- Pattern: `DBG-001`, `ARCH-001`, `TEST-001`
- Area: worker admission control, same-pane exclusivity, job lifecycle boundary
- Severity: Major
- Status: Confirmed
- Summary: frontend `paneJobRegistry`는 8개를 제한하지만 Rust `begin_file_op_job`/`begin_archive_job`은 중복 ID만 거부한다. public IPC에서 서로 다른 ID로 무제한 `spawn_blocking` 작업을 만들 수 있고, backend command는 tab/side owner를 받지 않는다.
- Evidence:
  - `src-tauri/src/main.rs:129-130, 184-192`의 `ARCHIVE_JOB_STATES`/`begin_archive_job`은 map duplicate만 검사한다.
  - `src-tauri/src/main.rs:1270-1286`의 `FILE_OP_JOB_STATES`/`begin_file_op_job`도 count/semaphore를 검사하지 않는다.
  - `src-tauri/src/main.rs:1958-1973` 및 `2251-2267`은 accepted job마다 `spawn_blocking`을 생성한다. archive commands도 `3641-3644`, `3761-3764`에서 같은 흐름이다.
  - frontend의 8개 제한은 `src/lib/pane-job-registry.js:1-7, 47-58`에만 있고, Tauri command 자체의 caller는 `jobId`만 전달하며 `tabId/side` owner는 전달하지 않는다.
- Expected: 최신 `spec.md`의 backend 종류별 동시 job 최대 8개와 동일 pane 두 번째 job `PANE_JOB_ALREADY_ACTIVE`를 backend 또는 명시적으로 신뢰 가능한 owner gate에서 강제해야 한다.
- Expected Basis: `spec.md` 최신 `비동기 owner·작업·결과 계약`; AI 표준 `DBG-001`/`ARCH-001`.
- Actual: main WebView의 정상 component 호출은 client registry를 통과하지만, 서로 다른 job ID를 가진 직접 IPC/경쟁 component가 Rust map과 worker pool을 무제한 늘릴 수 있다. backend는 어느 pane의 job인지 판정할 입력도 없다.
- Impact: thread/IO/memory pressure, same target staging 경쟁, 취소/terminal ordering의 재현 불능 상태가 발생한다. client-only guard를 hard reliability boundary로 사용할 수 없다.
- Fix: Rust에 kind별 semaphore/admission counter를 두고 초과 시 stable error를 반환한다. pane exclusivity가 backend 책임이면 `OperationOwner(tabId,side,view,generation)`를 계약에 추가하고 backend registry에서 enforce한다. 그렇지 않으면 client-only 범위를 명세에 명시하고 direct IPC를 비공개 capability로 줄인다.
- Re-audit: 9개 이상의 distinct file/archive job과 동일 pane에서 서로 다른 ID의 동시 job을 호출해 8개 초과/`PANE_JOB_ALREADY_ACTIVE`가 거부되고 terminal snapshot·staging이 정리되는지 확인한다.
- Owner: Architect / Coder
- Confidence: High
- Notes: frontend registry test가 client admission을 증명하지만 backend admission의 증거는 아니다.

### [A02-F009] scan cancellation은 대형 파일 hash 내부에서 관측되지 않고 tab close가 이를 기다리지 않음

- Pass: Debug
- Pattern: `DBG-001`, `DBG-002`
- Area: cancel-before-start/during-hash, scan worker lifetime, tab close
- Severity: Major
- Status: Confirmed
- Summary: scan ID는 파일/그룹 경계에서만 검사한다. `compute_hashes`와 `read_segment`의 read loop에는 cancel callback이 없고, frontend cancel은 backend scan terminal을 기다리지 않고 즉시 overlay/state를 종료한다.
- Evidence:
  - `src-tauri/src/engine/scanner.rs:93-116`의 head/tail/full read loop에는 `is_scan_cancelled_for` 확인이 없다.
  - `src-tauri/src/engine/scanner.rs:283-288`은 각 path 작업 시작 전에만 cancel을 확인하고, `338-341`에서 전체 stage가 끝난 뒤에야 다시 확인한다.
  - `src/components/ScanView.svelte:550-555`는 `cancel_scan` ack 직후 `finishScan`을 호출하며 아직 실행 중인 `scan_path` promise를 기다리지 않는다.
  - `src/App.svelte:256-262`의 tab close transaction은 pane file/archive jobs만 기다린다. `ScanView.svelte:558-561`의 onDestroy cancel은 fire-and-forget이다.
- Expected: cancel-before-start는 즉시 reject하고, 대형 파일 hash 중 cancel도 bounded chunk 안에서 관측되어 worker terminal과 UI 상태가 수렴해야 한다. tab close는 scan owner도 취소·대기한 뒤 detach해야 한다.
- Expected Basis: `spec.md` §9.2 scan 취소 시나리오, 최신 비동기 owner 계약의 scan cancel/late-result 폐기, AI 표준 `DBG-001`/`DBG-002`.
- Actual: multi-GB 파일을 읽는 동안 cancel flag가 설정되어도 read loop가 끝날 때까지 worker가 계속 실행된다. UI는 먼저 scan view를 종료할 수 있어 작업이 끝날 때까지 CPU/IO와 stale worker가 남는다.
- Impact: 사용자가 취소가 완료됐다고 믿고 새 scan/job을 시작하면 중복 작업과 resource contention이 생긴다. tab close 후에도 이전 scan이 계속 실행되어 lifecycle evidence와 실제 worker 수명이 어긋난다.
- Fix: `compute_hashes/read_segment`에 cancel closure를 전달해 고정 chunk마다 확인하고, ScanView에 run terminal promise를 보존해 cancel/close가 terminal까지 기다리거나 명시적으로 detached 상태를 기록한다. tab close coordinator에 scan owner를 포함하고 late result/cache write를 fail-closed로 제한한다.
- Re-audit: cancel-before-start, 1개 대형 파일의 hash 중간 cancel, grouping 중 cancel, active ScanView tab close를 각각 수행해 bounded terminal, cache 미저장, UI/worker ID 수렴을 확인한다.
- Owner: Coder / Architect
- Confidence: High
- Notes: collect/grouping cancel check는 존재한다. finding은 그 사이의 full hash loop와 tab lifecycle wait 부재에 한정된다.

### [A02-F010] same-volume move 성공 결과가 항상 0 bytes로 보고됨

- Pass: Debug
- Pattern: `IMP-003`, `TEST-001`
- Area: `FileOpResult.totalBytes`, progress terminal payload, frontend status
- Severity: Minor
- Status: Confirmed
- Summary: same-volume `rename` 성공 직후 원래 source path에서 metadata를 다시 읽으므로 source가 사라진 상태에서 size가 0으로 fallback된다.
- Evidence:
  - `src-tauri/src/main.rs:2435-2442`는 `std::fs::rename` 성공 후 `src.metadata().map(|m| m.len()).unwrap_or(0)`을 호출하고 그 값을 `result.total_bytes`/`bytes_done`에 더한다.
  - `src-tauri/src/main.rs:2312-2318`에서 `grand_total`은 rename 전 stat pass로 이미 계산되어 있어 non-empty file의 실제 total은 0보다 크다.
  - `src/components/FilePane.svelte:1169-1174`는 paste 성공 toast에서 `result.totalBytes`를 사용자에게 표시한다.
- Expected: successful move result/progress는 실제 처리 bytes와 일치해야 한다. rename은 source가 사라져도 pre-rename size 또는 target stat을 사용해야 한다.
- Expected Basis: `spec.md` `FileOpResult`/`file-op-progress` contract; AI 표준 `IMP-003`/`TEST-001`.
- Actual: 일반 non-empty same-volume file move는 `success=1`이면서 `totalBytes=0`이고 final progress `bytesDone`도 0이다. directory가 0인 것은 별도 의미지만 file move도 같은 fallback을 사용한다.
- Impact: 작업이 성공했는데 0 B로 보이고 진행률/성능 evidence가 거짓이 된다. 데이터 자체를 덮어쓰지는 않지만 사용자 신뢰와 downstream accounting이 깨진다.
- Fix: rename 전에 source file size를 저장하거나 rename 후 target metadata를 읽어 result/progress에 사용한다. overflow checked arithmetic도 일관되게 적용한다.
- Re-audit: 빈 file, 1 byte, 큰 file, directory의 same-volume move에서 result bytes, final event, FilePane toast가 각각 기대값을 갖는지 확인한다.
- Owner: Coder
- Confidence: High
- Notes: empty directory/file에서 0이 맞는 경우와 non-empty regular file의 잘못된 0을 구분해야 한다.

### [A02-F011] Windows long-path 계약이 core list/validate/CRUD 호출 전체에 일관되게 적용되지 않음

- Pass: Debug
- Pattern: `BUILD-001`, `DBG-001`
- Area: `\\?\` I/O resolver coverage, >260-character directory/list/CRUD behavior
- Severity: Major
- Status: Confirmed
- Summary: `to_long_path`/`to_io_path`가 일부 recursive/streaming 경로에는 적용되지만, IPC path validation과 directory listing, 일부 metadata/rename/delete/ZIP info 경로는 raw `Path` API를 호출한다.
- Evidence:
  - `src-tauri/src/main.rs:1032-1037`은 공통 `to_long_path`를 정의하지만 `src-tauri/src/main.rs:1062-1075`의 `validate_ipc_path`는 `candidate.exists()`와 `candidate.canonicalize()`/parent `canonicalize()`를 raw path로 호출한다.
  - `src-tauri/src/main.rs:473-480`의 `validate_path`는 `std::fs::metadata(&p)`를 사용한다.
  - `src-tauri/src/main.rs:947-960`의 `list_directory_sync`는 `std::fs::read_dir(&p)`를 사용하고 child metadata만 `to_long_path`로 감싼다.
  - `src-tauri/src/main.rs:2586-2593` rename target check, `2613-2617` create-directory existence check, `2646-2661` delete path/size checks, `2695-2705` get_zip_info existence/open도 raw path 호출을 포함한다.
  - 기존 Rust long UNC inline test는 `copy_file_atomically`와 archive enumeration을 확인하지만 `list_directory`, validate, rename/create/delete UI path를 닫지 않는다.
- Expected: 최신 `spec.md`의 Windows long-path 결정대로 WebView→validation→metadata→directory listing→commit의 모든 local I/O가 common extended resolver를 사용해야 한다.
- Expected Basis: `spec.md` §5 동결 결정 및 최신 `경로·archive·cache hard boundary`; AI 표준 `BUILD-001`/`DBG-001`.
- Actual: >260 path에서 raw API가 OS/Rust version의 implicit handling에 의존한다. 일부 command만 explicit prefix를 사용하므로 core FilePane이 같은 경로를 validate/list하지 못하거나, check와 commit의 path semantics가 달라질 수 있다.
- Impact: 긴 경로의 파일이 보이지 않거나 CRUD/ZIP info가 실패해 사용자가 작업 결과를 오인할 수 있다. path check와 actual operation의 불일치는 boundary/race 진단도 어렵게 한다.
- Fix: input canonicalization/validation, metadata, list, existence, open, rename, delete에 common resolver를 적용하고 WebView serialization은 별도 유지한다. raw Path 호출을 정적 금지 lint/contract test로 고정한다.
- Re-audit: 260자 초과 file/empty dir/nested dir/UNC에서 validate→list→rename/create→copy/move/delete→archive 각 chain을 확인한다. raw vs extended path가 같은 object를 가리키는지와 error code를 기록한다.
- Owner: Coder / Architect
- Confidence: Medium
- Notes: Rust std의 현재 Windows 내부 verbatim 처리 여부에 따라 일부 호출은 우연히 동작할 수 있다. 그러나 explicit project contract 위반과 미검증 call-site coverage는 확정이며, 실제 OS failure는 런타임 재검증이 필요하다.

### [A02-F012] verified-delete와 일부 CRUD/ZIP 정보 command가 Tauri worker 밖에서 무거운 I/O를 수행함

- Pass: Debug
- Pattern: `DBG-001`, `TEST-001`
- Area: blocking command path, delete responsiveness, cancellation/progress
- Severity: Minor
- Status: Confirmed
- Summary: copy/move/list/search/properties/thumbnail/archive는 worker로 이동했지만, `delete_verified_items`는 항목별 전체 hash를 두 번 계산하고 휴지통 이동을 동기 command body에서 수행한다. batch `delete_items`, `get_sub_directories`, `get_zip_info`도 동기 경로다.
- Evidence:
  - `src-tauri/src/main.rs:1821-1825`의 `delete_verified_items`는 `async`/`spawn_blocking` 없이 동기 호출이다.
  - `src-tauri/src/main.rs:1771-1773, 1788-1797`에서 한 항목마다 `read_file_identity`를 검증 전후로 호출하므로 full hash I/O가 반복된다.
  - `src-tauri/src/main.rs:2627-2687` `delete_items`, `866-904` `get_sub_directories`, `2691-2775` `get_zip_info`도 동기 command body에서 파일 I/O/ZIP iteration을 수행한다.
  - `spec.md` §7/§10 및 최신 completion gate는 heavy filesystem/CPU work를 blocking worker에 격리하는 방향을 요구한다.
- Expected: 큰 batch/large file 작업은 main IPC/event loop를 막지 않고, 명시된 progress/cancel 또는 bounded worker semantics를 가져야 한다.
- Expected Basis: `spec.md` §7 런타임/빌드 파이프라인, Phase 4D~4F worker isolation 계약; AI 표준 `DBG-001`.
- Actual: verified-delete를 대량/대형 파일에 호출하면 full hash와 trash 호출이 synchronous command에서 연속 실행되어 UI event handling/다른 cancel에 지연이 생긴다. delete 자체에는 job ID/progress/cancel도 없다.
- Impact: UI freeze, 취소/탭 close 지연, 사용자가 작업이 멈춘 것으로 판단해 중복 요청을 보낼 위험이 있다. 데이터 손실을 직접 만들지는 않지만 safety confirmation과 실제 terminal 시점이 분리된다.
- Fix: verified delete를 job-scoped blocking worker로 옮기고 item-level progress/terminal result를 추가하거나, 의도적으로 synchronous인 작은 batch 상한을 명세화해 초과를 거부한다. ZIP info도 unshipped라면 handler를 제거하거나 resource-bound worker로 격리한다.
- Re-audit: 대형 파일/대량 delete, 권한 오류, tab close 및 cancel 경쟁에서 event loop responsiveness, terminal result, no duplicate delete를 확인한다.
- Owner: Architect / Coder
- Confidence: High
- Notes: user 요청이 runtime 실행을 금지했으므로 실제 freeze 시간은 측정하지 않았다. 이 finding은 synchronous call graph와 repeated full-hash 증거에 기반한다.

### [A02-F013] public `compress_files`는 target이 source directory 내부인지 거부하지 않아 self-inclusion/corrupt archive가 가능함

- Pass: Implementation
- Pattern: `IMP-001`, `SEC-004`
- Area: archive source-target relationship, staging input exclusion
- Severity: Major
- Status: Needs Clarification
- Summary: copy/move에는 source directory 내부 target guard가 있지만 `compress_files`에는 동등한 guard가 없다. target ZIP과 archive staging이 source directory 안에 있으면 recursive input walk가 작업 중인 staging을 다시 입력으로 볼 수 있다.
- Evidence:
  - `src-tauri/src/main.rs:2056-2062` 및 `2359-2365`에는 copy/move source-descendant guard가 있다.
  - `src-tauri/src/main.rs:3645-3653`의 `compress_files`는 target/source를 validate하지만 source가 target의 ancestor인지 검사하지 않는다.
  - `src-tauri/src/main.rs:3649`에서 target sibling인 archive staging을 만든 뒤, `3678-3681`에서 staging file을 생성하고 `3561-3607`의 `append_path_to_zip`가 source directory를 recursive read한다. source가 target parent/ancestor인 public call이면 `.mdi-tmp`를 input으로 만날 수 있다.
  - 현재 FilePane UI(`src/components/FilePane.svelte:1327-1332`)는 보통 현재 폴더의 selected child를 현재 폴더 sibling ZIP으로 만들지만, public command 계약은 임의 sources/target을 받는다.
- Expected: target ZIP과 staging은 모든 source tree 밖이어야 하며, 불가능하면 command를 시작 전에 거부해야 한다. UI 우연한 제약이 backend public command의 hard boundary를 대신하면 안 된다.
- Expected Basis: 최신 `spec.md` Phase 4F staging·source/target safety 의도 및 copy/move descendant guard; AI 표준 `IMP-001`/`SEC-004`.
- Actual: source가 target parent를 포함하면 archive writer가 자기 temp 파일을 읽거나 target이 source enumeration에 들어가 partial/corrupt archive를 만들 수 있다. 명시적 `complete:false`/reject가 없다.
- Impact: 생성 ZIP이 재현 불가능하게 커지거나 손상되고, input file이 archive에 중복 포함될 수 있다. 현재 UI에서 직접 도달하는지와 Rust `std::fs` read visibility는 runtime 확인이 필요하다.
- Fix: canonical source/target 관계를 사전 검사해 `target`과 staging이 어느 source directory의 descendant도 아니게 reject한다. 방어적으로 append walker에서 own staging/target identity를 skip하고 archive output path를 private staging root로 분리한다.
- Re-audit: direct IPC로 source ancestor/target child, source file=target, multiple source overlap을 호출해 시작 전 reject와 no self-entry를 확인한다. 정상 FilePane path도 regression으로 확인한다.
- Owner: Architect / Coder
- Confidence: Medium
- Notes: UI의 현재 target 선택이 전형적인 self-inclusion을 피할 수 있으므로 `Needs Clarification`으로 분류했다. 그러나 public command와 staging 관계를 명세에 닫지 않은 상태는 해결 전 통과시키지 않는다.

### [A02-F014] cross-volume move rollback이 target path의 새 객체를 own staging으로 오인해 삭제할 수 있음

- Pass: Security
- Pattern: `SEC-004`
- Area: cross-volume copy+delete fallback, target cleanup identity
- Severity: Major
- Status: Probable
- Summary: source/target digest mismatch 또는 cancel 시 `remove_copied_target(target, is_dir)`가 path만으로 target을 삭제한다. copy commit 후 target path가 다른 객체로 교체되면 cleanup이 그 replacement를 지울 수 있다.
- Evidence:
  - `src-tauri/src/main.rs:2211-2217`의 `remove_copied_target`는 `remove_file`/`remove_dir_all`에 path만 전달한다.
  - `src-tauri/src/main.rs:2226-2234`는 source/target digest mismatch와 cancel 직전에 이 함수를 호출한다.
  - `src-tauri/src/main.rs:2454-2523`의 cross-volume move는 `copy_file_chunked`/`copy_dir_staged_with_progress` 성공 후 `finalize_cross_volume_move`를 호출한다. finalize 이후 target identity를 보존하는 handle/creation identity가 없다.
  - `src-tauri/src/main.rs:1707-1731` directory staging rollback도 실패 시 path-based `remove_dir_all(staging)`을 사용한다.
- Expected: rollback은 현재 job이 만든 target object에만 적용되어야 하며, target path replacement/foreign reparse가 발견되면 보존하고 error를 반환해야 한다.
- Expected Basis: 최신 `spec.md` cross-volume digest contract, staging commit/rollback 및 no-replace hard boundary; AI 표준 `SEC-004`.
- Actual: digest 검사 직후 또는 cancel check 직후 다른 프로세스가 target을 rename/recreate하면 cleanup path가 replacement를 가리킨다. directory variant는 recursive removal 범위가 더 크다.
- Impact: move 실패를 정리하는 과정에서 다른 job/사용자의 target이 삭제될 수 있고, 원본도 남아 있어 결과가 partial/error인데 추가 data loss가 발생한다.
- Fix: commit 후 target object identity를 보존하고 rollback은 identity-bound handle/no-follow removal만 허용한다. path가 rebinding되었거나 identity를 확인할 수 없으면 cleanup을 생략하고 사용자 확인 가능한 residue로 남긴다. directory staging에도 동일한 owner journal/identity 정책을 적용한다.
- Re-audit: cross-volume copy 후 target replacement, source mutation, cancel-before-source-delete, source-delete permission failure를 각각 주입해 replacement 보존, original/target digest 및 `partial/errors/completedPaths`가 일치하는지 확인한다.
- Owner: Coder / Architect
- Confidence: Medium
- Notes: 정상 단일 프로세스 경로에서는 target digest가 own copy와 일치한다. finding은 명시된 source-target race 범위의 path-only rollback 한계이며, physical failure injection은 금지되어 실행하지 않았다.

## 6. Uncertainties and Clarifications Needed

- `delete_items`(일반 확인 삭제)와 `rename_item`/same-volume move가 선택 시점의 file identity를 다시 검증해야 하는지 최신 명세가 명확히 분리하지 않는다. 현재 구현은 path-only `delete_items`와 path-only rename이다. verified-delete만 identity contract를 적용할지, 모든 destructive/rename command에 identity precondition을 확장할지 Architect/Human 결정이 필요하다.
- `FolderTree`는 App 전역 component이고 `runTreeFileJob` owner가 `tree:${activePane}`(`src/components/FolderTree.svelte:125-140`)인 반면 App close는 `${tabId}:left/right` job만 취소한다(`src/lib/pane-job-registry.js:102-107`). Tree job을 active tab/pane job으로 해석하면 tab close 시 취소·대기 누락이 된다. Tree operation을 app-global로 허용할지 owner 계약을 보강할지 명세 clarification이 필요하다.
- `FileOpProgress.svelte:50-64`는 manual cancel command 오류를 모두 swallow한다. backend cancel reject 시 spec의 `markCancelFailed`/사용자 추적 보존을 UI 수동 취소에도 적용해야 하는지 명확히 해야 한다.
- `get_zip_info`는 current permission set에서 unshipped지만 handler는 등록되어 있다. 향후 permission에 다시 포함할 경우 `validate_zip_container_limits`와 별도 resource/entry cap 및 blocking-worker 정책을 먼저 확정해야 한다.
- Windows Rust std의 일부 raw `Path` call 내부 verbatim 보정 동작은 runtime 확인이 필요하다. 이는 explicit common resolver 계약의 누락을 제거하지 않으며, F011의 runtime severity/coverage는 재검증 대상이다.

## 7. Perspective Decision

### Coverage Summary

- Covered statically: Rust CRUD dispatch and per-command error paths; copy/move file and directory staging; same/cross-volume move branch; no-replace helper callers; verified/general delete; scanner hash/cache identity chain; ZIP enumeration, resource limits, marker, staging and final rename; frontend archive/file result consumption; job cancel and selected tab-close wiring.
- Partially covered: permissions failures, empty file/directory behavior, UNC/long path, target conflicts, reparse boundaries, archive duplicate/case collisions, cross-volume source-delete failure, and cancel-before-start. Code/tests were inspected, but required runtime injection was prohibited.
- Not covered at runtime: actual Windows Recycle Bin behavior, physical volume identity/cross-volume failure injection, simultaneous target races, junction/symlink swaps during open, archive marker collision fixture, large-file cancellation latency, and UI toast/refresh behavior in a running WebView.

### Decision

`HOLD` (A02 perspective). F001 and F002 are Critical data-loss paths. F003, F004, F005, F006, F007, F008, F009, F011 and F014 are Major or Major-potential integrity/lifecycle gaps. No PASS or PASS-with-known-risks conclusion is offered: the verified-delete acceptance referenced by the current contract is expired, and the prohibited runtime gates leave the race/rollback behaviors unverified.

`C:\LocalDev\rust\MDI_Cleaner\docs\multi_audit\2\sub_audit_02_reliability.md`를 먼저 읽고, 각 finding을 현재 `spec.md`와 실제 코드에 대조하여 검증한 뒤 우선순위대로 수정하세요. 계약 변경이 필요하면 관련 문서를 먼저 갱신하고, 수정 후 Rust/Node 테스트·clippy·Windows runtime race/permission/long-path/archive/physical gates와 frontend result-consumption 재감사 증거를 기록하세요.
