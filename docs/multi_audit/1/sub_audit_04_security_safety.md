# Sub Audit Report

## 1. Audit Metadata

- Audit Turn: 1
- Perspective: 보안·신뢰 경계·파일 작업 안전성·오류 복원력
- User Goal: Windows 11급 파일 관리자 동등성, 단축키·선택 조작, 파일 작업의 동작 신뢰성과 안전성, 마우스·키보드 UX 완전 지원
- Audit Basis: Standard-backed / Goal-driven
- Standard Path: `C:\LocalDev\rust\MDI_Cleaner\AI_AUDIT_DOC_STANDARD.md`
- Report Contract: `C:\Users\temp\.codex\skills\multi-audit\references\report-contract.md`
- Audit Date: 2026-08-31 (Asia/Seoul)
- Safety Boundary: 실제 사용자 데이터 삭제·이동·덮어쓰기, OS 보안 설정 변경, 재현을 위한 운영 경로 조작은 수행하지 않음

## 2. Assigned Scope

- Tauri v2 capability/permission과 등록 command의 실제 호출 경로
- IPC 절대 경로, canonicalization, Windows 장치·UNC·long path, symlink/junction/reparse 처리
- release/debug renderer trust boundary, Home 및 external-drive session grant
- trash/delete, rename, copy, move, archive/extract, share/open-in-explorer의 traversal·shell 인자·overwrite·rollback·race·cancellation
- ZIP/image/text resource limit과 AppData/cache 보호
- CSP, remote content, debug/release scope, dependency advisory와 보안 테스트 공백
- 파일 작업과 관련된 마우스·키보드 입력이 잘못된 패널 또는 입력 컨트롤에 destructive action을 전달하는지

## 3. Excluded and Uninspected Scope

- 다른 감사 보고서 및 실행 로그: `docs/audit/**`, `docs/multi_audit/**`의 기존 보고서·로그 내용은 읽지 않음
- 생성·벤더·빌드 산출물: `node_modules/`, `src-tauri/target/`, `dist/`, `output/`, `.git/`
- 운영 파일 삭제·복원, 실제 Recycle Bin 조작, 실제 외장 드라이브 분리/재연결, 네트워크 공유 변경
- OS 관리 공유를 필요로 하는 UNC 행동 테스트와 Windows symlink 생성 테스트는 안전상 실행하지 않음
- Tauri GUI/WebView 런타임에서의 capability enforcement와 실제 Explorer 프로세스 실행은 정적 검토만 수행
- 실제 junction/mount point를 이용한 adversarial race는 데이터 보존 정책상 실행하지 않음

## 4. Evidence Examined

### 문서·설정

- `spec.md`, `designs.md`, `README.md`, `BUILD_GUIDE.md`
- `IMPLEMENTATION_SUMMARY.md`, `DESIGN_DECISIONS.md`, `LESSONS_LEARNED.md`
- `docs/security/accepted_risks.md`
- `src-tauri/tauri.conf.json`
- `src-tauri/capabilities/main.json`
- `src-tauri/permissions/allow-custom-commands.json`
- `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`
- `.github/workflows/quality.yml`, `build.ps1`

### 소스·테스트

- `src-tauri/src/main.rs`
- `src-tauri/src/engine/scanner.rs`, `src-tauri/src/engine/cache.rs`, `src-tauri/src/engine/model.rs`
- `src/lib/tauri.js`
- `src/components/FilePane.svelte`, `FolderTree.svelte`, `ScanView.svelte`, `ConflictDialog.svelte`, `FileOpProgress.svelte`, `TabGroup.svelte`, `Ribbon.svelte`
- `tests/project-contracts.test.mjs`, `tests/virtual-keyboard.test.mjs`
- 인라인 Rust unit test 27개

### 실행 명령 및 결과

- `cargo test --manifest-path src-tauri/Cargo.toml`: 25 passed, 0 failed, 2 ignored
  - ignored: `길이_260자_초과_unc_경로를_생성하고_읽는다`, `압축_사전_열거는_nested_파일_symlink를_거부한다`
- `npm.cmd test`: 24 passed, 0 failed
- `npm.cmd run build`: Vite 7.3.6 production build 성공
- `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check`: 성공
- `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`: 성공
- `cargo clippy --release --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`: 성공
- `npm.cmd audit --audit-level=high`: `found 0 vulnerabilities`
- `cargo audit` (`src-tauri`): exit 0, 취약점 0건이나 unmaintained 18건·unsound 3건 경고
- `cargo tree --manifest-path src-tauri/Cargo.toml --depth 1`: `tauri 2.10.2`, `tauri-plugin-dialog 2.7.2`, `jwalk 0.8.1`, `trash 5.2.5`, `zip 0.6.6`, `bincode 1.3.3` 등 확인

## 5. Findings

### [A04-F001] 릴리스 CLI가 WebView 파일 scope를 완전히 우회함

- Pass: Security
- Area: release CLI trust boundary / arbitrary path scan
- Severity: Major
- Status: Needs Clarification
- Summary: 패키징되는 동일 실행 파일이 인수를 받으면 Tauri WebView와 별도의 unrestricted scanner로 전환된다. 이 CLI가 제품 지원 표면인지, 개발 진단 전용인지 명세와 보안 대장에 분리된 trust model이 없다.
- Evidence:
  - `src-tauri/src/main.rs:3256-3261`은 첫 번째 인수가 `--`로 시작하지 않으면 `run_tauri()` 대신 `run_cli()`를 실행한다.
  - `src-tauri/src/main.rs:753-766`의 `run_cli()`는 `PathBuf::from(&args[1])` 후 `engine::scanner::scan_path(&path)`를 직접 호출한다.
  - 이 경로에는 `validate_ipc_path`, `ensure_webview_session_scope`, `contains_symlink_or_reparse_component`, renderer capability 검사 또는 scan resource budget이 없다.
  - `spec.md:16.1`은 단독 바이너리 CLI 스캔을 명령·검증 경로로 문서화하지만 `docs/security/accepted_risks.md`는 main WebView scope만 설명한다.
- Expected Basis: 사용자·문서가 명시한 Windows 파일 관리자 scope와 `docs/security/accepted_risks.md`의 main WebView 경계가 CLI에도 적용되는지 명확히 닫혀야 한다. CLI가 unrestricted 진단 도구라면 별도 trust boundary와 데이터 출력·cache 정책이 필요하다.
- Actual: 릴리스 portable 실행 파일에 임의 경로를 넘기면 Desktop/Documents/Downloads 또는 사용자가 선택한 session root 밖의 파일도 스캔하고 파일명·크기·부분 해시를 stdout으로 반환하며 scanner cache를 AppData에 저장할 수 있다.
- Impact: WebView session grant를 우회한 정보 수집과 지속 cache 생성이 가능하다. 사용자가 파일을 선택하는 UI의 승인 경계와 CLI 실행 경계가 달라 renderer/외부 호출자에 대한 보안 주장이 일관되지 않는다.
- Suggested Action: GUI와 CLI를 별도 바이너리로 분리하거나 release GUI 실행 파일에서는 인수 기반 CLI 모드를 제거한다. CLI를 유지할 경우 명시적 `--allow-path`/사용자 승인 정책, reparse-safe traversal, 입력·출력·cache 제한을 별도 구현하고 보안 문서에서 GUI와 CLI를 분리한다.
- Re-audit Method: release 실행 파일에 표준 root 밖의 임시 경로를 전달해 거부되는지 확인하고, CLI가 의도된 별도 표면이면 그 범위·출력·cache·symlink 정책과 테스트를 문서/코드/패키지에서 대조한다.
- Confidence: High (scope 검사가 없는 호출 경로는 직접 확인; CLI 제품 의도만 명세 보완 필요)
- Notes: 데이터 삭제는 하지 않았다. 이 finding은 실제 CLI 실행 대신 정적 호출 경로로 판정했다.

### [A04-F002] 스캐너와 목록 조회가 nested junction/mount reparse를 동일하게 차단하지 않음

- Pass: Security
- Pattern: SEC-004
- Area: Windows reparse point / junction / mount traversal
- Severity: Major
- Status: Probable
- Summary: IPC root 자체는 reparse 검사로 거부하지만 root 아래 항목을 순회하는 scanner와 directory listing은 project의 `FILE_ATTRIBUTE_REPARSE_POINT` guard를 호출하지 않는다. Windows junction·mount point는 symbolic link와 별개의 reparse directory이므로 nested 대상이 grant 밖으로 이어질 수 있다.
- Evidence:
  - `src-tauri/src/engine/scanner.rs:138-163`의 `collect_paths_cancelable()`은 `WalkDir::new(root).into_iter()` 후 `entry.file_type().is_file()`만 검사한다. `metadata_is_symlink_or_reparse()` 또는 Windows file attributes 검사가 없다.
  - 의존성 `jwalk 0.8.1`의 기본 `follow_links(false)`는 symbolic link 추적만 제어하며 project가 정의한 `FILE_ATTRIBUTE_REPARSE_POINT`(0x400) 판정을 자동으로 적용하지 않는다.
  - `src-tauri/src/main.rs:269-275`의 검색 경로는 reparse 검사를 수행하지만 scanner와 동일한 보호가 아니다.
  - `src-tauri/src/main.rs:846-895`의 `list_directory_sync()`는 `entry.metadata()`를 사용하고 `metadata_is_symlink_or_reparse()`를 검사하지 않는다. junction이 directory로 표시되거나 target metadata가 노출될 수 있다.
  - `src-tauri/src/main.rs:1046-1049`에는 reparse flag helper가 있으나 scanner 호출 경로에는 연결되어 있지 않다.
  - Rust의 `symlink_metadata`는 symbolic link 자체를 확인하는 API이고, Microsoft는 junction/mount point를 `FILE_ATTRIBUTE_REPARSE_POINT`를 사용하는 별도 reparse 형태로 설명한다: [Windows reparse points](https://learn.microsoft.com/en-us/windows/win32/fileio/reparse-points), [reparse point operations](https://learn.microsoft.com/en-us/windows/win32/fileio/reparse-point-operations).
- Expected Basis: `spec.md` 및 `docs/security/accepted_risks.md`가 선언한 reparse·symlink 경계는 root 내부의 모든 recursive read/list/scan에도 같은 강도로 적용되어야 한다.
- Actual: root 경로 검증만 통과한 뒤 nested junction/mount를 scanner가 일반 디렉터리로 취급할 가능성이 있다. `ScanResult`에 target 파일의 이름·크기·해시가 들어갈 수 있고, 대규모 target/loop는 scope 밖 순회 또는 DoS가 된다. 이후 destructive command는 link path를 재검증해 거부할 수 있지만 정보 노출과 scanner resource 사용은 이미 발생한다.
- Impact: external-drive grant를 다른 볼륨·Home·민감 경로로 확장하는 scope leak, 순회 루프, 파일 metadata/partial hash disclosure가 가능하다.
- Suggested Action: scanner와 listing에 Windows `symlink_metadata` + `MetadataExt::file_attributes` 기반 reparse rejection을 연결하고, reparse entry는 children traversal 전에 `read_children_path = None` 또는 명시적 skip으로 처리한다. 가능하면 handle 기반 no-follow traversal과 volume/file identity 검사를 사용한다.
- Re-audit Method: 안전한 임시 fixture에서 일반 junction, volume mount point, symbolic link를 root 아래에 만들고 scan/list/search/properties/archive 입력이 모두 skip 또는 명시적 `FILE_OP_LINK_FORBIDDEN`으로 끝나는지 확인한다. 현재 ignored symlink 행동 테스트를 해제하고 junction/mount 테스트를 추가한다.
- Confidence: Medium-High (code path omission은 확정; 현재 환경에서 실제 junction traversal은 실행하지 않아 동작은 Probable)
- Notes: [Rust FileType](https://doc.rust-lang.org/stable/std/fs/struct.FileType.html)의 `is_symlink`가 모든 reparse 형태를 대표한다는 가정은 안전한 경계로 사용할 수 없다.

### [A04-F003] canonicalization 검사가 TOCTOU이며 reparse metadata 오류를 fail-open 처리함

- Pass: Security
- Pattern: SEC-004
- Area: path validation / canonicalization / race
- Severity: Major
- Status: Confirmed
- Summary: `validate_ipc_path()`는 경로를 검사·canonicalize한 뒤 오래된 `PathBuf`를 후속 파일 작업에 전달한다. 검사와 사용 사이에 parent가 junction/reparse로 교체되거나 대상이 바뀌면 scope 검사를 우회할 수 있고, component metadata 조회 오류는 안전으로 간주된다.
- Evidence:
  - `src-tauri/src/main.rs:954-986`은 `contains_symlink_or_reparse_component(&candidate)`와 `candidate.exists()/canonicalize()`를 한 시점에 수행한 뒤 일반 `PathBuf`를 반환한다.
  - `src-tauri/src/main.rs:1051-1056`은 각 component의 `symlink_metadata()` 오류를 `.unwrap_or(false)`로 바꿔 reparse 여부를 모르는 경우에도 통과시킨다.
  - 반환된 경로는 `src-tauri/src/main.rs:1334-1363`, `1449-1458`, `2029-2053`, `2156`, `3137-3169` 등에서 handle identity 재확인 없이 `File::open`, `rename`, `remove_*`, `create_dir_all`에 사용된다.
  - Windows reparse point는 파일 시스템 open 시 target/filter 동작을 변경할 수 있으며, no-follow가 필요하면 `FILE_FLAG_OPEN_REPARSE_POINT`를 사용해야 한다는 Microsoft 설명과 맞지 않는다.
- Expected Basis: scope 판정은 각 destructive/read operation의 실제 handle 대상과 일치해야 하며, component 상태를 확인할 수 없으면 fail-closed 해야 한다.
- Actual: path 검사와 사용 사이에 동시 프로세스가 directory/junction/reparse를 교체하는 경우 검사한 canonical root와 실제 I/O 대상이 달라질 수 있다. metadata 오류는 허용 경로로 취급된다.
- Impact: 동일 사용자 권한을 가진 로컬 프로세스가 허용 root 내부 path를 race해 외부 파일 읽기·쓰기·이동·삭제 또는 archive 입력 오염을 유도할 수 있다. renderer compromise가 이미 허용 root를 제어할 수 있는 경우에도 grant 경계의 hard guarantee가 약해진다.
- Suggested Action: Windows handle-relative traversal과 `FILE_FLAG_OPEN_REPARSE_POINT`/`FILE_FLAG_BACKUP_SEMANTICS`를 사용해 각 component와 최종 object의 volume serial/file ID/reparse tag를 고정·검증한다. 검사 불능/identity mismatch는 즉시 실패시키고, operations별로 canonical path 재검증에 의존하지 않는다.
- Re-audit Method: 허용 root 아래 parent를 junction으로 반복 교체하는 비파괴 race harness를 read/list/copy/move/archive/delete에 연결하고, 모든 실제 target이 scope 밖으로 전환되지 않는지와 metadata error가 거부되는지 확인한다.
- Confidence: High (검사→사용 구조 및 fail-open 분기 직접 확인; 실제 race 실행은 제외)
- Notes: 단순 string prefix와 한 번의 canonicalize는 Windows filesystem hard boundary가 아니다.

### [A04-F004] external-drive session grant가 경로 문자열만 저장해 drive/UNC 재사용을 식별하지 못함

- Pass: Security
- Area: Home/external-drive grant / volume identity / revoke
- Severity: Major
- Status: Probable
- Summary: picker가 선택한 root는 canonical `PathBuf` 문자열로만 프로세스 전역에 보관된다. 드라이브 분리 후 동일 drive letter/path가 다른 볼륨으로 재사용되거나 UNC endpoint가 바뀌어도 grant를 무효화할 volume/share identity가 없다.
- Evidence:
  - `src-tauri/src/main.rs:111-118`의 `EXTERNAL_ROOT_GRANTS`는 `Vec<PathBuf>`만 저장한다.
  - `src-tauri/src/main.rs:461-472`의 `register_external_root()`는 canonical path와 현재 reparse 상태만 검사하고 volume serial, file ID, share server identity를 저장하지 않는다.
  - `src-tauri/src/main.rs:1008-1015`, `1018-1028`의 scope 판정은 lower-case path string prefix 비교다.
  - `src-tauri/src/main.rs:526-540`의 revoke는 현재 경로를 다시 `canonicalize()`해야 하므로 매체가 분리된 동안에는 stale grant를 제거하지 못한다.
  - `spec.md`와 `docs/security/accepted_risks.md`는 선택 root를 프로세스 수명 동안 허용한다고 기록하지만, 매체 교체 시 identity 재검증 정책은 정의하지 않는다.
- Expected Basis: session grant는 사용자가 선택한 동일 directory/volume/share에만 유효하고, 분리·재연결·매핑 변경 시 자동 폐기되어야 한다.
- Actual: `E:\Granted\Folder`가 분리된 뒤 다른 디스크가 같은 문자와 경로를 제공하면 문자열 scope가 다시 일치할 수 있다. UNC 이름이 다른 share를 가리키는 경우도 path string만으로 구별하지 못한다.
- Impact: 사용자가 선택하지 않은 매체를 session grant가 승인하는 scope confusion 및 예상하지 못한 파일 작업이 발생할 수 있다. stale grant는 revoke도 지연된다.
- Suggested Action: grant에 volume serial + root file ID + share/server identity(UNC)를 저장하고 각 operation 전에 재확인한다. drive disconnect/canonicalize 실패 시 grant를 제거하고, identity mismatch를 `PATH_GRANT_REVOKED`로 fail-closed 처리한다.
- Re-audit Method: 테스트 double 또는 Windows volume identity fixture로 동일 path의 volume serial/file ID 변경을 모의해 grant가 폐기되는지, disconnected root가 `get_system_paths`와 모든 IPC에서 제거되는지 검증한다.
- Confidence: Medium (identity 저장 부재는 확정; 실제 drive 재사용은 환경 의존)
- Notes: Home 전체를 사용자가 직접 선택할 수 있는지 여부도 별도 명세 확인이 필요하다. 선택 시 `.ssh`, AppData, 브라우저 profile까지 grant되는 현재 동작은 문서의 잔여 위험과 일치한다.

### [A04-F005] 검색·속성·파일 작업과 job 취소 상태에 입력/동시성 상한이 없음

- Pass: Security
- Pattern: SEC-004 / unbounded consumption
- Area: resource limits / worker pool / cancellation
- Severity: Major
- Status: Confirmed
- Summary: 일부 archive/image/text API에는 예산이 있지만 일반 검색·속성·copy/move/delete와 job registry에는 backend 경계 상한이 없다. renderer는 Tauri capability가 허용한 command를 직접 호출할 수 있으므로 UI 입력의 `max=5000`만으로 DoS 경계를 닫을 수 없다.
- Evidence:
  - `SearchCriteria.max_results`는 `src-tauri/src/main.rs:64-90`에서 deserialize되고, `search_walk()`는 `criteria.max_results.max(1)`만 사용한다(`243-264`). backend upper bound, query length, depth, processed item/byte budget이 없다.
  - 검색 결과는 `Vec<SearchResultEntry>`로 누적되고(`248`, `293-295`), frontend의 `max-results max="5000"`(`src/components/FilePane.svelte:1555-1563`)는 IPC 경계가 아니다.
  - `src-tauri/src/main.rs:2361-2399`의 `count_dir_contents_with_progress()`는 cancellation, depth, item, size, elapsed-time budget 없이 재귀한다.
  - `count_total_bytes_for()/count_dir_bytes_for()`(`1181-1216`)와 copy/move `sources: Vec<String>`(`1619-1636`, `1864-1880`)에는 source count/depth/entry budget이 없다.
  - `CANCELLED_SEARCH_IDS`, `ARCHIVE_JOB_STATES`, `FILE_OP_JOB_STATES`는 임의 길이 ID와 동시 작업 수를 제한하지 않는다. 특히 `cancel_search`는 아직 실행되지 않은 random ID도 HashSet에 계속 넣을 수 있다.
  - conflict 대기는 `src-tauri/src/main.rs:1587-1590`에서 worker를 최대 300초 점유한다.
- Expected Basis: user-controlled IPC에는 개수·길이·깊이·시간·메모리·동시 작업 예산이 있어야 하며 cancellation은 각 blocking phase에서 관찰 가능해야 한다.
- Actual: 거대한 `maxResults`, 매우 긴/많은 source list, 수백만 항목 folder, random cancellation ID, conflict 대기 작업을 반복해 rayon/spawn_blocking worker·메모리·이벤트 큐를 고갈시킬 수 있다. 속성 계산 중에는 cancel API도 없다.
- Impact: UI가 멈추거나 worker starvation, memory/CPU exhaustion, stale progress, cancellation 지연이 발생한다. renderer compromise가 local file contents를 읽지 않고도 앱을 장시간 unusable 상태로 만들 수 있다.
- Suggested Action: serde boundary에서 ID/path/query/source/result 상한을 검증하고, search/property/file-op별 depth·entry·byte·elapsed budget과 window당 in-flight job quota를 둔다. orphan cancellation ID를 저장하지 말고 TTL/registry 기반으로 관리한다. conflict 대기를 worker blocking이 아닌 job state machine으로 바꾸고 cancellation channel을 `select`에 연결한다.
- Re-audit Method: 최대/초과 JSON payload와 동시 command 호출을 fixture로 보내 memory·worker·latency 상한을 관측하고, property/search/file-op 중 cancel이 bounded time 안에 반환되는지 확인한다.
- Confidence: High (상한 부재와 호출 경로 직접 확인)
- Notes: archive 고정 상한 및 disk-space 문제는 A04-F009에서 별도 판정한다.

### [A04-F006] 교차 볼륨 move가 원본 삭제 전에 내용/원본 identity를 검증하지 않음

- Pass: Security
- Area: move fallback / data integrity / rollback
- Severity: Major
- Status: Confirmed
- Summary: `rename()`의 모든 오류를 cross-volume으로 간주해 copy+delete fallback으로 전환한다. 복사 중 원본이 변경되어도 destination을 검증하지 않고 원본을 삭제한다.
- Evidence:
  - `src-tauri/src/main.rs:2029-2038`은 `std::fs::rename()`의 원인을 구분하지 않고 모든 `Err(_)`에서 copy+delete로 간다.
  - directory fallback은 `copy_dir_staged_with_progress()` 성공 후 `remove_dir_all(&src_long)`을 호출한다(`2039-2060`).
  - file fallback은 `copy_file_chunked()` 성공 후 `remove_file(&src_long)`을 호출한다(`2069-2091`).
  - `copy_file_atomically()`(`1325-1364`)는 destination absent와 read/write 성공만 확인하며 원본의 size/mtime/file ID/hash 또는 source handle snapshot을 비교하지 않는다.
  - 사전 `count_total_bytes_for()`는 progress용 총량일 뿐 copy 완료 후 source가 동일했는지 검증하지 않는다(`1876-1880`).
- Expected Basis: Windows 파일 관리자 수준의 move는 source content/identity가 destination에 보존되었음을 확인한 뒤에만 source를 제거해야 하며, cross-device가 아닌 rename 오류는 destructive fallback으로 확대하지 않아야 한다.
- Actual: 다른 프로세스가 원본 파일을 수정·truncate·append하거나 directory entry를 바꾸는 동안 copy가 진행되면 destination이 일관되지 않을 수 있는데도 source가 삭제된다. 권한·공유 위반 등 cross-device 이외의 rename 오류도 fallback 대상이다.
- Impact: 동시 편집 또는 네트워크/외장 드라이브 변동에서 silent data loss, partial copy, source/destination divergence가 발생한다. cancel은 chunk 경계 이전에는 source 보존을 보장하지만 copy 완료 후 source 삭제 직전의 identity race는 막지 못한다.
- Suggested Action: `ERROR_NOT_SAME_DEVICE`일 때만 fallback하고, source handle/file ID·size·mtime 또는 강한 hash를 copy 전후 비교한다. mismatch면 source를 유지하고 staged destination을 폐기한다. copy/delete journaling과 per-item result를 추가해 partial move를 명확히 보고한다.
- Re-audit Method: 대형 임시 파일을 copy하는 동안 별도 writer가 source를 변경하는 fixture, 권한 오류로 rename을 실패시키는 fixture, cancel 직전/직후 fixture를 실행해 source 보존·destination 검증·rollback을 확인한다.
- Confidence: High (삭제 전 검증 부재를 직접 확인)
- Notes: 동일 볼륨의 성공한 rename 자체는 원자적이지만, broad `Err(_)` fallback이 그 보장을 약화한다.

### [A04-F007] 동시 copy/move conflict 응답이 job 또는 요청과 상관관계가 없음

- Pass: Security
- Area: conflict dialog / concurrent operation isolation / cancellation
- Severity: Major
- Status: Confirmed
- Summary: backend conflict listener와 frontend dialog가 `jobId`·conflict nonce를 전달하지 않는다. 두 패널 작업이 동시에 충돌하면 하나의 사용자 응답이 모든 대기 listener에 전달되고, global dialog의 마지막 payload가 다른 작업을 덮어쓴다.
- Evidence:
  - `src-tauri/src/main.rs:1566-1593`의 `ask_conflict_resolution()`은 `file-conflict-response` 이벤트에서 action 문자열만 읽어 첫 sender에 전달한다. `FileConflict` payload에도 job ID가 없다.
  - `src/components/ConflictDialog.svelte:26-50`은 모든 `file-conflict` 이벤트를 단일 `conflict` state에 저장하고 `emit("file-conflict-response", finalAction)`만 보낸다.
  - `src-tauri/src/main.rs:1587-1590`은 응답이 없으면 300초 후 `skip`을 반환한다. `cancel_file_op(jobId)`는 `recv_timeout`을 깨우지 못한다.
  - `spec.md`/`FileOpProgress` 계약은 좌우 패널이 독립 job을 실행할 수 있도록 정의하지만 conflict channel은 독립되지 않았다.
- Expected Basis: 충돌 응답은 정확히 하나의 `(window, jobId, conflictId, source, target)`에만 적용되어야 하고 cancel은 대기 중인 conflict도 즉시 종료해야 한다.
- Actual: 두 작업이 동시에 dialog를 열면 second conflict가 화면 state를 덮을 수 있고, 한 번의 `rename`, `skip`, `cancel` 응답이 모든 backend waiter에 전달될 수 있다. progress cancel 버튼은 conflict 대기 중 최대 5분 무응답일 수 있다.
- Impact: 사용자가 의도하지 않은 panel의 파일을 skip/rename/cancel하고, cancel 후에도 작업이 계속 진행될 수 있다. path escape는 아니더라도 파일 작업 동작 신뢰성과 데이터 보존을 깨뜨린다.
- Suggested Action: conflict 이벤트와 response에 opaque `jobId`와 `conflictId`를 포함하고 backend registry에서 exact waiter 하나만 consume하게 한다. frontend는 FIFO dialog queue 또는 job별 dialog를 사용한다. timeout/cancel은 shared cancellation channel로 `recv`와 함께 종료한다.
- Re-audit Method: 좌우 패널에서 각각 충돌을 유도하는 두 copy/move job을 동시에 실행하고, 각 dialog 응답이 해당 job에만 적용되는지, cancel이 1초 이내 worker와 staging을 정리하는지 검증한다.
- Confidence: High (payload·listener 구조 직접 확인)
- Notes: 현재 overwrite는 backend에서 지원하지 않아 기존 대상을 선삭제하지 않지만, cross-job action 오염 자체는 남아 있다.

### [A04-F008] 키보드 단축키가 검색 입력과 비활성 ScanView에서 destructive action을 실행할 수 있음

- Pass: Security
- Area: keyboard focus / panel selection isolation / accidental deletion
- Severity: Major
- Status: Confirmed
- Summary: global keyboard listener가 input/select/contenteditable focus를 구분하지 않고 Delete/Ctrl+C/X/V/Ctrl+A/Ctrl+Z를 파일 작업 단축키로 처리한다. ScanView는 `isActive` prop 없이 global listener를 설치하므로 activePane과 무관하게 선택 파일 삭제를 예약할 수 있다.
- Evidence:
  - `src/components/FilePane.svelte:1300-1332`는 `isActive`와 inline edit state만 확인하고 event target이 input인지 검사하지 않는다. search input은 `src/components/FilePane.svelte:1530-1535`, advanced search input은 `1541-1549`에 별도 존재한다.
  - 같은 handler는 Delete에서 `doDeleteRequest()`를, Ctrl+V에서 `doPaste()`, Ctrl+X에서 `doCut()`을 호출한다(`1306-1317`). 검색창에서 일반 편집 키가 파일 작업으로 해석된다.
  - `src/components/ScanView.svelte:784-807`, `854`의 global listener는 active guard가 없다. `src/components/TabGroup.svelte:78-91`, `143-157`에서 ScanView에는 `isActive`/activePane 정보가 전달되지 않는다.
  - ScanView search input은 `src/components/ScanView.svelte:995-1000`이고 Delete handler는 selectedIds가 있으면 confirm delete를 연다(`800-803`).
- Expected Basis: Windows 파일 관리자 단축키는 텍스트 입력 컨트롤이 포커스를 보유하면 native edit semantics를 유지해야 하며, active pane의 selection만 destructive shortcut 대상이어야 한다.
- Actual: FilePane 검색어 입력 중 Delete/Ctrl+V 등을 누르면 선택 파일 삭제/붙여넣기/잘라내기가 실행될 수 있다. 오른쪽 FilePane가 active인데 왼쪽 ScanView가 mounted 상태면 오른쪽 키 입력이 왼쪽 ScanView의 selectedIds를 대상으로 삭제 확인을 열 수 있다.
- Impact: 오입력 한 번으로 선택 파일을 휴지통으로 이동하거나 다른 패널 selection을 조작한다. 사용자가 현재 보고 있는 pane과 confirmation 대상이 일치하지 않아 안전한 승인 UX가 무너진다.
- Suggested Action: 공통 `isEditableTarget(event.target)` guard를 모든 global shortcut에 적용하고 input/textarea/select/contenteditable에서는 return한다. ScanView에 `isActive`와 tab/pane identity를 전달하고 handler에서 검증한다. destructive key는 실제 focused panel selection과 target path를 재확인한다.
- Re-audit Method: 파일을 선택한 뒤 각 search/address/name input에서 Delete/Ctrl+C/X/V/A/Z를 입력하고 파일계가 변하지 않는지 확인한다. 한 pane을 ScanView로 전환한 상태에서 반대 pane 키 입력이 어떠한 ScanView state도 바꾸지 않는지 확인한다.
- Confidence: High (focus guard와 component wiring 직접 확인)
- Notes: FilePane address/rename/create input은 별도 state guard가 있지만 검색 input에는 적용되지 않는다.

### [A04-F009] 전역 `window.__mdi_fileOps`가 비활성 또는 ScanView 패널의 작업 함수를 보존함

- Pass: Security
- Area: ribbon dispatch / stale renderer callback / pane isolation
- Severity: Major
- Status: Confirmed
- Summary: FilePane은 `isActive`일 때만 global ops를 등록하고 inactive/destroy 시 지우지 않는다. Ribbon은 active pane identity를 ops에 전달하지 않고 global function을 호출한다.
- Evidence:
  - `src/components/FilePane.svelte:1438-1455`의 effect는 `if (isActive)` branch에서만 `window.__mdi_fileOps`를 할당하며 `else` 또는 cleanup이 없다.
  - `src/components/Ribbon.svelte:9-17`의 `fileOp()`은 `window.__mdi_fileOps[action]()`만 호출한다. `activeTab.id`/`activePane`를 callback에 검증하지 않는다.
  - `src/components/TabGroup.svelte:78-91`, `143-159`는 한 panel이 ScanView일 때 반대 FilePane를 유지할 수 있고, ScanView에는 FilePane ops 등록이 없다.
- Expected Basis: ribbon/menu destructive action은 현재 active tab/pane의 live component와 selection만 사용해야 한다.
- Actual: FilePane가 inactive가 되거나 ScanView로 교체되어도 이전 panel의 ops가 남는다. activePane이 ScanView인 상태에서 Ribbon Delete/Move/Copy를 누르면 stale FilePane selection과 path를 대상으로 실행할 수 있다.
- Impact: 현재 화면과 무관한 다른 pane 또는 닫힌/교체된 view의 파일을 휴지통·copy·move 대상으로 삼는 cross-pane data loss 위험이 있다.
- Suggested Action: global mutable callback을 제거하고 App/TabGroup이 `(tabId, side)`를 명시한 action callback을 Ribbon에 전달한다. 부득이하게 global registry를 유지하면 inactive/destroy cleanup과 owner identity 검사를 추가하고 selection snapshot을 호출 시점에 다시 얻는다.
- Re-audit Method: left/right FilePane에 서로 다른 선택을 만든 뒤 activePane을 교차 전환하고, 한쪽을 ScanView로 만든 상태에서 Ribbon 각 file-op을 눌러 실제 대상이 active pane으로만 제한되는지 확인한다.
- Confidence: High (등록/호출/렌더링 wiring 직접 확인)
- Notes: `window.__mdi_startScan`은 App 루트 callback이므로 이 finding의 stale FileOps 문제와 구분한다.

### [A04-F010] delete/Undo 계약이 부분 성공·복원·확인 경계를 닫지 못함

- Pass: Security
- Area: trash/delete / confirmation / undo / partial failure
- Severity: Major
- Status: Confirmed
- Summary: FilePane와 ScanView는 delete 경로가 다르고, FolderTree context menu는 확인 없이 즉시 삭제한다. ScanView의 Undo는 실제 restore를 수행하지 않으며, legacy `delete_files`는 부분 성공을 호출자에게 item별로 알려주지 않는다.
- Evidence:
  - `src/components/FolderTree.svelte:363-380`의 context menu delete action은 `cmd("delete_items", { paths: [nodePath] })`를 바로 호출하며 `ConfirmDialog`가 없다.
  - FilePane은 확인 다이얼로그를 거치지만 `src/components/FilePane.svelte:1111-1134`에서 `delete_items` 결과만 toast/refresh한다.
  - ScanView는 `src/components/ScanView.svelte:625-663`에서 `delete_files`가 성공한 경우에만 화면에서 제거하고, `src/components/ScanView.svelte:665-668`의 `doUndo()`는 restore command 없이 안내 toast만 출력한다.
  - backend `src-tauri/src/main.rs:705-722`의 `delete_files`는 `trash::delete_all` 뒤 `Result<(), String>`만 반환한다. item별 trash ID, partial success, restore token이 없다.
  - `spec.md:23`, `31-32`, `154`, `162`는 안전한 휴지통 이동과 Undo/복원을 성공 기준으로 기술한다.
- Expected Basis: 모든 destructive entrypoint는 동일한 명시적 확인 정책을 사용해야 하고, 성공·부분 실패한 item을 정확히 추적해 실제 restore 가능한 Undo를 제공해야 한다.
- Actual: 트리 우클릭은 단 한 번의 클릭으로 휴지통 이동을 시작한다. ScanView Ctrl+Z는 파일을 복원하지 않는다. `trash::delete_all`이 일부 작업 후 오류를 반환하면 `delete_files` 호출자는 어느 item이 이동됐는지 알 수 없어 stale selection/retry 상태가 된다.
- Impact: accidental deletion, 복원 불능, partial result 오표시와 재시도에 따른 혼란이 발생한다. 휴지통은 일반적으로 회복 가능하지만 product가 약속한 안전한 Undo gate는 충족되지 않는다.
- Suggested Action: tree/FilePane/ScanView를 하나의 confirm+delete service로 통합한다. item별 trash identifier와 원래 경로를 저장하고 `trash::os_limited::restore_all` 또는 동등한 명시 API로 실제 Undo를 구현한다. partial result를 구조화해 화면·stack에 정확히 반영하고 restore collision 정책을 명시한다.
- Re-audit Method: 임시 fixture에서 tree/right-click, FilePane Delete, ScanView Delete를 각각 실행해 모두 confirmation을 거치는지 확인하고, 일부 실패/휴지통 collision fixture에서 moved/skipped/error가 item별로 표시되며 Undo가 실제 파일을 복원하는지 확인한다.
- Confidence: High (UI와 backend 계약 직접 확인)
- Notes: 감사 중 실제 사용자 파일 삭제나 Recycle Bin 조작은 수행하지 않았다.

### [A04-F011] ZIP extract의 고정 한도가 disk exhaustion과 crash 잔여물을 막지 못함

- Pass: Security
- Area: archive bomb / free space / staging cleanup
- Severity: Major
- Status: Confirmed
- Summary: ZIP slip 경로 검사는 존재하지만 extract가 허용하는 총 해제량이 100 GiB이고 destination free-space preflight가 없다. 정상 오류에서만 staging을 지우며 프로세스 종료·전원 장애 후 stale staging을 자동 정리하지 않는다.
- Evidence:
  - `src-tauri/src/main.rs:2649-2656`은 `max_entries=65,000`, `max_total_bytes=100 GiB`, `max_entry_bytes=20 GiB`, `max_ratio=1000`을 고정한다.
  - `src-tauri/src/main.rs:3111-3166`은 staging 파일에 계속 `write_all`하며 available disk/free-space 확인이나 per-write destination budget 검사를 하지 않는다.
  - cleanup은 `src-tauri/src/main.rs:3187-3188`의 closure 반환 후 `remove_dir_all(staging)`에만 의존한다. 강제 종료·전원 장애·panic 이후 cleanup journal/startup recovery가 없다.
  - 다음 작업은 `src-tauri/src/main.rs:3073-3075`에서 기존 staging이 있으면 거부된다. stale 수십 GiB가 남으면 사용자가 수동으로 알아서 정리해야 한다.
  - `enclosed_name()`을 사용하는 `src-tauri/src/main.rs:3124-3127`와 staging 단일 root rename(`3169`)은 traversal 관점에서는 유효한 보호로 확인했다.
- Expected Basis: 명세의 archive budget은 available disk보다 작아야 하며, archive bomb/forced termination에서도 사용 가능한 disk와 작업 복구 상태를 보존해야 한다.
- Actual: 압축률·entry metadata가 한도 안에 있어도 100 GiB까지 디스크를 채울 수 있다. 작업 중 프로세스가 죽으면 partial staging이 남고 재시작 후 자동 정리되지 않는다.
- Impact: malicious/accidental archive로 host disk exhaustion, 다른 앱 장애, subsequent extraction denial이 발생한다. renderer compromise가 allowed archive를 자동 호출할 수 있는 경우 user confirmation 없이 위험이 커진다.
- Suggested Action: `GetDiskFreeSpaceEx` 기반 free-space preflight와 낮은 absolute per-job/output budget을 함께 적용하고 매 write 후 budget을 재확인한다. durable job journal/owner marker와 startup recovery를 두고 exact generated staging만 정리한다. cancel/failure/kill 후 recovery 정책을 문서화한다.
- Re-audit Method: 총량·압축률 경계 ZIP 및 free-space가 부족한 임시 volume fixture를 사용해 preflight 거부를 확인하고, extraction process termination simulation 후 재시작 시 stale staging이 안전하게 정리/격리되는지 확인한다.
- Confidence: High (free-space/forced-recovery 코드 부재 직접 확인)
- Notes: 100 GiB는 `spec.md`에 동결된 수치이므로 수치 변경은 제품·명세 결정과 함께 재감사해야 한다.

### [A04-F012] long path/UNC 변환이 모든 파일 IPC·scanner 경로에 일관되게 적용되지 않음

- Pass: Security
- Area: Windows long path / UNC / device namespace
- Severity: Major
- Status: Confirmed
- Summary: `to_long_path()` helper와 unit string test는 있지만 validation, scanner, search, list, child directory enumeration은 일반 path API를 사용한다. 260자 초과 UNC 행동 테스트도 ignored 상태라 실제 hard boundary가 닫히지 않았다.
- Evidence:
  - `src-tauri/src/main.rs:931-940`의 `to_long_path()`는 일반 drive/UNC를 extended path로 변환하지만 모든 caller가 사용하지 않는다.
  - `validate_ipc_path()`는 `candidate.exists()`와 `candidate.canonicalize()`를 long path 변환 전에 호출한다(`970-985`). 장치 namespace `\\?\`/`\\.\`는 거부하지만, 일반 260자 초과 경로의 validation 가능성은 별도 보장되지 않는다.
  - `src-tauri/src/engine/scanner.rs:76-103`, `138-163`의 scanner는 `File::open(path)`, `fs::metadata(path)`, `WalkDir::new(root)`를 사용하며 `to_long_path()`가 없다.
  - `src-tauri/src/main.rs:256`, `781`, `857`, `2370`의 search/get-sub-directories/list/properties 일부도 일반 `read_dir`/metadata path를 사용한다.
  - `src-tauri/src/main.rs:3500-3558`의 `길이_260자_초과_unc_경로를_생성하고_읽는다`는 `#[ignore = "로컬 Windows 관리 공유가 필요한 행동 테스트"]`다. `cargo test` 결과에서도 ignored로 남았다.
  - 정상 경로·UNC string 변환 unit test는 `src-tauri/src/main.rs:3481-3498`에 있지만 실제 IPC validation과 recursive scan을 검증하지 않는다.
- Expected Basis: `spec.md:48` 및 Phase 4 보정 계약의 “모든 backend I/O long path” 주장은 validation부터 scanner/list/archive까지 같은 변환·거부 정책과 실행 증거를 가져야 한다.
- Actual: file-op helper 일부는 extended path를 사용하지만, long UNC/drive path는 앞단 validation 또는 scanner/list에서 실패·부분 처리될 수 있다. 실패가 안전하게 일관되게 거부되는지조차 ignored 행동 테스트로 남아 있다.
- Impact: 사용자는 Windows Explorer 동등성을 기대하지만 긴 경로를 읽거나 이동할 수 없고, preflight와 actual I/O가 다르게 동작해 partial operation/rollback 오류가 날 수 있다. UNC scope와 reparse 테스트 증거도 부족하다.
- Suggested Action: Windows path canonicalization/long conversion을 하나의 boundary helper로 통합해 모든 read/write/read_dir/metadata/canonicalize caller가 사용하게 한다. 일반 DOS/UNC 입력→내부 extended path→WebView serializer를 명시하고, local long path·UNC·mapped drive를 권한 요구 없이 실행 가능한 fixture로 추가한다.
- Re-audit Method: 260자 초과 local NTFS path, UNC path, mapped drive, Unicode path에 대해 validate/list/search/scan/copy/move/archive/preview를 각각 실행하고, 지원 또는 명시적 fail-closed 결과를 확인한다. ignored 테스트 해제 사유와 통과 로그를 기록한다.
- Confidence: High (caller mismatch와 ignored coverage 직접 확인)
- Notes: 장치 namespace 자체는 `validate_ipc_path`에서 거부되고 관련 unit test는 통과했다. 이는 long path 전체 지원 증거가 아니다.

### [A04-F013] AppData scan/thumbnail cache가 개인정보·무결성·deserialize 예산을 명시하지 않음

- Pass: Security
- Pattern: SEC-001
- Area: AppData/cache privacy and integrity
- Severity: Minor
- Status: Confirmed
- Summary: cache에는 root path, 파일 path/name, metadata, partial hash가 평문에 가까운 zstd+bincode 형태로 저장되지만 encryption/ACL/retention/size bound가 없다. cache read는 압축 해제·bincode deserialize 상한 없이 실행되고 save는 atomic staging 없이 기존 파일을 직접 truncate한다.
- Evidence:
  - `src-tauri/src/engine/cache.rs:50-65`는 `%APPDATA%/mdi-cleaner/cache`를 생성하고 root path hash 파일을 사용한다.
  - `src-tauri/src/engine/cache.rs:70-94`는 `zstd::stream::Decoder`와 `bincode::deserialize_from`을 size limit 없이 수행한다.
  - `src-tauri/src/engine/cache.rs:97-117`은 `fs::File::create(&path)` 후 serialize하며 atomic temp/replace, cache file ACL, retention/deletion policy가 없다.
  - cache model은 `root_path`와 `entries`의 file path/name/hash/metadata를 포함한다(`35-43`, `100-104`).
  - thumbnail cache도 `src-tauri/src/main.rs:2544-2605`에서 AppData에 생성하며 cache hit read에는 source image limit과 같은 cache file byte limit이 없다.
- Expected Basis: secret인지 비밀이 아닌지 분류하고, sensitive path metadata를 보존한다면 접근·보존 기간·무결성 정책을 명시해야 한다. untrusted cache input은 bounded parse를 가져야 한다.
- Actual: Home를 session grant한 뒤 스캔하면 민감한 filename/path와 partial hash가 session 수명보다 오래 AppData에 남는다. 손상·악성 cache가 큰 압축 해제/deserialize 메모리를 소비할 수 있고, cache write가 crash 중 truncate될 수 있다.
- Impact: local profile을 읽을 수 있는 다른 process에 path metadata가 노출되고, cache poisoning/DoS 및 stale result가 생긴다. 현재 cache에 credential 값 자체가 저장된다는 증거는 없으므로 secret disclosure로 과대판정하지 않는다.
- Suggested Action: cache를 non-secret metadata로 분류하거나 필요한 경우 OS ACL/encryption을 적용하고 retention·grant revoke 정책을 문서화한다. compressed/uncompressed byte·entry limit, schema/version/hash/integrity check, atomic temp replace를 추가하고 thumbnail cache read도 byte bound를 둔다. `bincode 1.3` 유지 사유와 대체 계획을 기록한다.
- Re-audit Method: 변조·고압축 cache fixture와 큰 thumbnail cache fixture를 읽을 때 bounded failure가 나는지, process crash 후 partial cache가 원자적으로 무시되는지, grant 종료 후 retention 정책이 작동하는지 확인한다.
- Confidence: High (저장 형식·상한·atomic write 부재 직접 확인)
- Notes: Windows profile 기본 ACL에 기대하는 것은 코드 수준 hard boundary가 아니다.

### [A04-F014] release dependency install이 lockfile·script 정책 없이 실행됨

- Pass: Security
- Pattern: SEC-006
- Area: supply chain / release build
- Severity: Major
- Status: Confirmed
- Summary: CI는 `npm ci`를 사용하지만 사용자-facing release `build.ps1`와 BUILD_GUIDE는 `npm install`을 실행한다. lockfile frozen 정책, package manager version pin, dependency install script 정책이 없다.
- Evidence:
  - `build.ps1:87-89`는 release/portable 빌드 전에 `npm install`을 실행한다.
  - `package.json:1-23`에는 `packageManager` pin이 없고 dev dependency 일부는 `^` range다. package-lock은 존재하지만 `npm install`은 lockfile을 갱신할 수 있다.
  - `.github/workflows/quality.yml:19`는 CI에서 `npm ci`를 사용하지만 release script와 동일한 install path가 아니다.
  - `npm.cmd audit --audit-level=high`는 0 vulnerabilities였으나, audit은 registry/package script의 악성 또는 typosquat을 보장하지 않는다.
  - `build.ps1`와 CI에 `npm audit signatures` 또는 dependency script allowlist/`--ignore-scripts` 단계가 없다.
- Expected Basis: release build는 authoritative lockfile과 고정 manager를 사용하고, 설치 lifecycle script는 검토된 최소 목록만 허용해야 한다.
- Actual: release 빌드가 registry resolution과 lifecycle script 실행을 포함한 mutable `npm install`에 의존한다. CI와 로컬/배포 빌드의 dependency behavior가 다르다.
- Impact: compromise된 registry/package, lockfile drift, install script가 빌드 머신 또는 배포 산출물을 변조할 수 있다. 이는 runtime path bug보다 release integrity 문제다.
- Suggested Action: `packageManager`를 pin하고 release/CI를 `npm ci --ignore-scripts` 또는 검토된 script allowlist로 통일한다. lockfile diff를 fail하는 검증과 provenance/signature 확인을 추가한다. Cargo 명령도 release gate에서 `--locked`를 사용한다.
- Re-audit Method: clean checkout에서 script-disabled immutable install과 release build를 수행하고, lockfile mutation·install script 실행·산출물 hash가 CI와 일치하는지 확인한다.
- Confidence: High (build script 직접 확인)
- Notes: 실제 package install script는 현재 lock에서 확인되지 않았지만, 정책 부재 자체가 supply-chain gap이다.

### [A04-F015] Cargo advisory 경고와 보안 회귀 테스트가 배포 gate로 triage되지 않음

- Pass: Security
- Pattern: SEC-006 / TEST-001
- Area: dependency advisory / security verification coverage
- Severity: Minor
- Status: Confirmed
- Summary: native audit는 취약점 0건으로 종료하지만 21 advisory warning을 report/allowlist/review date 없이 통과시킨다. 핵심 adversarial tests는 static contract 또는 ignored 행동 테스트에 머물러 hard boundary의 실행 증거가 부족하다.
- Evidence:
  - `cargo audit` 실행 결과: vulnerability 0, unmaintained 18 (`bincode 1.3.3`, GTK3/Unicode 계열 포함), unsound 3 (`glib 0.18.5`, `rand 0.7.3`, `rand 0.8.5`)이며 exit 0.
  - `src-tauri/Cargo.toml:19-21`의 `zip 0.6`, `zstd 0.13`, `bincode 1.3`가 직접 runtime dependency이고, Cargo.lock은 502개 dependency를 포함한다.
  - Windows target reverse tree에서는 GTK/glib/rand가 runtime dependency로 나타나지 않았지만 all-target lock scan warning triage가 문서화되어 있지 않다. direct `bincode`는 cache runtime path에 도달한다.
  - `cargo test`는 27개 중 25개만 실행하고 UNC long-path와 nested symlink 행동 테스트 2개를 ignore했다.
  - `tests/project-contracts.test.mjs`는 command count/regex/문서 계약을 검증하지만 실제 Tauri capability enforcement, concurrent conflict, move mutation, grant identity, scanner junction traversal을 실행하지 않는다.
- Expected Basis: advisory는 reachability·target·owner·review date를 기록하고, path/reparse/ZIP/cancellation/rollback 같은 고위험 경계는 회귀 테스트로 닫혀야 한다.
- Actual: warning을 0 vulnerability와 동일한 성공으로 소비할 위험이 있고, 보안 hard boundary의 중요한 Windows 행동이 실행되지 않는다.
- Impact: 새 target/toolchain/dependency 변경 시 unsound/unmaintained surface가 조용히 남고, 구조적 회귀가 static test를 통과할 수 있다. 직접 Critical CVE가 확인된 것은 아니다.
- Suggested Action: Cargo audit 결과를 `cargo audit --deny`/정책 파일로 triage하고, non-Windows-only advisory와 direct runtime advisory를 분리한 owner/review date를 기록한다. capability runtime, reparse/junction, long UNC, conflict concurrency/cancel, move source mutation, archive bomb/free-space를 Windows integration test로 추가하고 ignored 이유를 release gate로 관리한다.
- Re-audit Method: clean Windows CI에서 advisory triage gate와 위 행동 테스트를 실행하고, ignored test가 남아 있으면 PASS 대신 HOLD로 보고하는지 확인한다.
- Confidence: High (명령 결과와 ignored coverage 직접 확인)
- Notes: `cargo fmt`, debug/release clippy, npm test/build는 통과했다. 이는 security behavior 증거를 대체하지 않는다.

### [A04-F016] `get_zip_info`가 permission에서는 비노출이지만 command 자체에는 archive budget이 없음

- Pass: Security
- Area: dormant Tauri command / ZIP metadata DoS
- Severity: Minor
- Status: Confirmed
- Summary: `get_zip_info`와 `open_in_explorer`는 handler에 등록되어 있으나 현재 main capability allowlist에는 없다. 다만 `get_zip_info`를 향후 capability에 추가하면 `ZipArchive::new`·unbounded `entries`·unchecked total arithmetic가 archive budget을 우회한다.
- Evidence:
  - `src-tauri/src/main.rs:3223-3250`의 handler에는 `get_zip_info`, `open_in_explorer`가 등록되어 있다.
  - `src-tauri/permissions/allow-custom-commands.json:8-35`의 allow 목록에는 25개 command만 있고 `get_zip_info`와 `open_in_explorer`가 없다. `tests/project-contracts.test.mjs`도 이 부재를 정적으로 확인한다.
  - `src-tauri/src/main.rs:2243-2329`의 `get_zip_info`는 `validate_zip_container_limits` 호출 없이 `ZipArchive::new` 후 `archive.len()`만큼 `entries`를 만들고 `total_size += size`, `compressed_size += comp_size`를 수행한다.
- Expected Basis: unexposed command는 제거하거나 동일한 shared archive metadata limit을 사용해야 한다. capability가 변경되어도 안전한 defense-in-depth가 필요하다.
- Actual: 현재 main WebView에서 command가 허용되지 않는 점은 양호하지만, 새로운 capability/WebView가 생기면 crafted ZIP metadata로 memory/CPU/overflow risk가 생긴다.
- Impact: 현재 제품 경계에서는 직접 도달하지 않는 dormant attack surface지만, 향후 capability drift 시 archive DoS로 전환된다.
- Suggested Action: 사용하지 않는 handler/command를 제거하거나 `validate_zip_container_limits`와 metadata entry/total limit을 공유한다. capability diff test를 실제 generated capability와 비교하고 새 WebView에는 최소 command set만 부여한다.
- Re-audit Method: capability runtime에서 direct invoke가 거부되는지 확인하고, command를 의도적으로 노출하는 테스트 profile에서 malformed/large ZIP가 공통 limit으로 거부되는지 확인한다.
- Confidence: High (permission 비노출과 code path 직접 확인)
- Notes: 현재 `open_in_explorer`도 직접 permission에는 없고 allowed `share_file_windows`의 내부 helper로만 호출된다.

### [A04-F017] `open_in_explorer`는 shell interpolation은 아니지만 executable resolution을 PATH에 의존함

- Pass: Security
- Area: shell argument / Explorer launch
- Severity: Info
- Status: Probable
- Summary: `.arg()` 사용으로 path 문자열이 shell command injection으로 이어지는 증거는 없지만 `Command::new("explorer")`가 절대 경로가 아니어서 process search/path hijacking defense-in-depth가 약하다.
- Evidence:
  - `src-tauri/src/main.rs:728-750`은 path를 validate한 뒤 `std::process::Command::new("explorer").arg("/select,").arg(&path).spawn()` 또는 `.arg(&path)`를 호출한다.
  - path는 `validate_ipc_path`를 통과하고 `arg()`로 별도 인자가 되므로 quote/newline을 합친 shell injection은 확인되지 않았다.
  - `share_file_windows`는 `src-tauri/src/main.rs:3196-3205`에서 이 helper를 사용하고 main permission에는 허용되어 있다.
- Expected Basis: external process는 OS API 또는 trusted system binary absolute path로 실행하고, untrusted path는 data argument로만 전달해야 한다.
- Actual: argument boundary는 안전하지만 executable lookup은 current environment/PATH/search order에 의존한다.
- Impact: 매우 제한된 local binary planting/environment tampering 상황에서 의도하지 않은 executable이 실행될 가능성이 있다. 현재 `explorer` 문자열 자체로 command injection이 발생한다는 증거는 없다.
- Suggested Action: Windows Shell API(`SHOpenFolderAndSelectItems`)를 사용하거나 trusted `%WINDIR%\\explorer.exe`를 확인해 실행하고 inherited environment를 최소화한다. 기존 safe argument test를 유지한다.
- Re-audit Method: controlled PATH/current-directory fixture에서 실제 launch target을 확인하되 malicious process는 실행하지 않고 resolver/API 호출을 spy한다.
- Confidence: Medium (lookup hardening 필요성은 확인; Windows resolver 환경 영향은 실행 미검증)
- Notes: 이 finding은 command injection으로 과대판정하지 않았다.

## 6. Verified Controls and Positive Evidence

- `src-tauri/capabilities/main.json:1-9`은 `main` 단일 window와 `core:default`, custom command permission만 연결하며 remote URL capability가 없다.
- `src-tauri/tauri.conf.json:22-25`는 `withGlobalTauri=false`이고 CSP가 `default-src 'self'`, `connect-src ipc: http://ipc.localhost`로 제한되어 remote network content를 허용하지 않는다. 별도 `remote` capability 설정도 발견되지 않았다.
- `src-tauri/permissions/allow-custom-commands.json:8-35`는 실제 frontend 호출 25개만 허용하고 `get_zip_info`, `open_in_explorer`를 직접 허용하지 않는다. 다만 이 allowlist가 argument/path scope를 대체하지 않는다는 점은 `docs/security/accepted_risks.md`도 인정한다.
- `validate_ipc_path()`는 빈/NUL/상대/`\\?\`/`\\.\` 입력을 거부하고 canonical scope를 검사한다(`954-986`). `rename_item`·`create_directory`는 slash가 포함된 name을 거부한다(`2122-2182`).
- `register_external_root()`는 OS picker 결과를 canonicalize하고 root/ancestor reparse를 거부하며 grant는 메모리 `Vec<PathBuf>`에만 저장한다(`461-523`). WebView가 grant path를 command argument로 제출하지 않는 구조는 확인했다.
- `search_walk`, file-op preflight, archive enumeration/append는 symbolic link/reparse를 검사하는 별도 경로가 있다. 다만 scanner/listing과 race coverage는 A04-F002/F003에서 차단했다.
- ZIP extract는 `entry.enclosed_name()`을 사용하고 staging→single final root rename으로 확정한다(`3124-3178`). Rust `zip 0.6.6`의 `enclosed_name()`은 absolute/parent escape를 거부하는 API이므로 현재 코드에서 raw `file.name()`을 output path로 사용하지 않는다.
- `validate_archive_metadata()`는 entry count/total size/single entry/compression ratio를 검사하고(`2807-2831`), image source는 100 MiB/32,768 dimension/100M pixel 예산을 적용하며 text read는 10 MiB를 거부한다(`2477-2510`, `2544-2632`).
- renderer에서 `{@html}`, `innerHTML`, `outerHTML`, `insertAdjacentHTML`, `eval` 사용은 찾지 못했고 preview text/path/name은 Svelte escaped interpolation을 사용한다.
- `cargo test`, npm test/build, fmt, debug/release clippy는 이번 감사 환경에서 통과했다. 이는 위의 unexecuted Windows behavior와 destructive safety finding을 해소하지 않는다.

## 7. Uncertainties and Clarifications Needed

- CLI 모드가 최종 사용자에게 unrestricted path scanner로 지원되는지, 아니면 개발 진단 전용인지 확정 필요: A04-F001.
- 사용자가 folder picker에서 `%USERPROFILE%` 또는 민감 하위 경로를 선택할 수 있게 할지, 선택 전 warning/denylist/2차 확인을 둘지 확정 필요: A04-F004 및 `docs/security/accepted_risks.md` AR-001.
- `ARCHIVE_LIMITS.max_total_bytes=100 GiB`가 제품 계약상 절대값인지, available disk·사용자 profile·배포 환경에 따른 추가 상한을 허용하는지 확정 필요: A04-F011.
- Windows junction/mount point를 파일 목록에 표시하되 진입을 막을지, 목록부터 숨길지 UX 계약이 필요하다. 보안적으로는 traversal을 항상 금지해야 한다: A04-F002.
- partial trash operation과 Undo가 어느 수준의 원자성/복원을 약속하는지 spec에 명시되어야 한다: A04-F010.
- 동일 volume rename 오류의 fallback 허용 조건과 copy/move 중 source mutation 처리 정책이 필요하다: A04-F006.

## 8. Perspective Decision

- Decision: **HOLD**
- Rationale:
  - A04-F001, F002, F003, F004, F005, F006, F007, F008, F009, F010, F011, F012가 Major 또는 hard-boundary 불확정 상태다.
  - 특히 renderer/WebView capability만으로는 path scope가 보장되지 않으며, release CLI와 nested reparse traversal이 문서화된 main WebView 경계를 벗어난다.
  - 파일 작업의 안전성도 cross-volume move source deletion, concurrent conflict response, inactive-panel keyboard/global callback, tree deletion confirmation, nonfunctional Undo 때문에 Windows Explorer 동등 수준의 신뢰성을 입증하지 못한다.
  - `cargo test`의 ignored UNC/symlink 행동 테스트와 Tauri runtime capability smoke 부재로 핵심 hard boundary를 직접 검증할 수 없다.

## 9. Required Follow-up Before Security PASS

1. CLI surface를 제거/분리하거나 명시적 보안 계약과 scope·reparse·resource test를 추가한다(A04-F001).
2. scanner/list/search/properties/archive 전 경로에 nested junction/mount/reparse no-follow 정책을 연결하고 handle/identity 기반 race 방어를 설계한다(A04-F002, F003).
3. external grant에 volume/share identity를 묶고 disconnect/reconnect 시 폐기한다(A04-F004).
4. 모든 blocking/file operation 입력과 동시 job에 bounded quota/cancellation을 적용한다(A04-F005, F007, F011).
5. cross-volume move는 `ERROR_NOT_SAME_DEVICE`만 fallback하고 copy 전후 identity/content를 검증한 뒤 source를 삭제한다(A04-F006).
6. conflict response에 job/conflict correlation을 추가하고 tree/FilePane/ScanView delete·Undo semantics를 통합한다(A04-F007, F010).
7. global keyboard/Ribbon dispatch를 active pane/focus-aware 구조로 교체한다(A04-F008, F009).
8. long local/UNC/mapped path를 validation부터 scanner/list/archive까지 통일하고 ignored behavior tests를 release gate로 관리한다(A04-F012, F015).
9. AppData cache의 privacy/retention/integrity와 dependency advisory/install script 정책을 문서화하고 bounded/atomic cache를 구현한다(A04-F013, F014, F015).

## 10. Re-audit Checklist

- [ ] release GUI에서 non-root CLI invocation이 제거되거나 별도 trust boundary로 문서·테스트됨
- [ ] 일반 symbolic link, directory junction, volume mount point, cloud/reparse entry가 scan/list/search/properties/archive/copy/move/delete에서 no-follow됨
- [ ] path race 및 metadata error가 fail-closed이고 실제 operation handle identity가 grant root와 일치함
- [ ] external root에 volume serial/file ID/UNC identity가 저장되고 unplug/replug 시 grant가 폐기됨
- [ ] search/property/file-op/archive의 count/depth/bytes/time/concurrency quota와 bounded cancellation이 있음
- [ ] cross-volume move mutation/rename error/cancel/partial failure에 source 보존과 rollback 증거가 있음
- [ ] concurrent conflict dialog가 jobId+conflictId로 격리되고 cancel이 conflict wait를 즉시 종료함
- [ ] input/select/contenteditable 포커스에서 파일 shortcut이 실행되지 않으며 ScanView/Ribbon이 active pane selection만 사용함
- [ ] tree/FilePane/ScanView delete 확인과 실제 Undo/restore·partial trash outcome이 통합됨
- [ ] long local/UNC/mapped drive/Unicode path의 validation·list·scan·copy·move·archive·preview가 Windows CI에서 실행됨
- [ ] AppData cache privacy/ACL/retention/integrity/size bounds가 문서·코드·테스트에 있음
- [ ] release install이 immutable lockfile + pinned manager + reviewed script policy를 사용하고 Cargo advisories에 owner/review date가 있음
- [ ] Tauri runtime capability deny/allow 및 remote-content/CSP smoke가 packaged release에서 확인됨

## 11. Accepted Risks

### AR-001 (문서화된 잔여 위험 확인)

- `docs/security/accepted_risks.md`의 AR-001은 main WebView custom command가 현재 사용자 권한으로 standard root와 사용자가 picker에서 선택한 session root를 읽고 변경할 수 있다는 renderer-compromise 위험을 기록한다.
- owner는 제품 책임자 및 보안 책임자, review deadline은 2026-11-18 또는 scope/WebView 변경 시 빠른 시점으로 적혀 있다.
- release 기본 root가 Desktop/Documents/Downloads이고 grant가 메모리 수명이라는 보상 통제는 코드와 일치한다.
- 다만 사용자가 Home 전체를 선택하면 `.ssh`, AppData, browser profile까지 grant될 수 있고, A04-F003/F004의 race·identity 문제는 AR-001의 의도된 잔여 위험보다 강한 미해결 위험이다. AR-001을 근거로 이 finding들을 면제할 수 없다.

### Verified non-findings

- 현재 config에서 remote URL capability, shell plugin, HTTP server/CORS, additional WebView는 확인되지 않았다.
- renderer DOM injection 패턴은 확인되지 않았다.
- `share_file_windows`의 path는 backend validation을 거치며 command argument는 `.arg()`로 분리된다.
- ZIP traversal path는 `enclosed_name()`과 staging single-root 설계로 현재 정적 검토상 차단된다. resource/free-space/recovery는 A04-F011에서 별도 차단한다.

## 12. Coder Handoff

```text
`C:\LocalDev\rust\MDI_Cleaner\docs\multi_audit\1\sub_audit_04_security_safety.md`를 먼저 읽고, 각 finding을 현재 spec/design/accepted-risk 문서와 실제 source/config/test에 대조하여 수정하세요. 특히 A04-F001~F012의 Major 또는 hard-boundary 불확정 항목을 우선 처리하고, 계약이 바뀌면 문서를 먼저 갱신한 뒤 Windows integration test·build·dependency audit·재감사 증거를 기록하세요.
```
