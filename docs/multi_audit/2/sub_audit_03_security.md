# Sub Audit Report

## 1. Audit Metadata

- Audit Turn: 2
- Perspective: A03 Security / trust boundary
- User Goal: `$multi-audit 전체 기능 검사`
- Audit Basis: Standard-backed
- Standard Path: `C:\LocalDev\rust\MDI_Cleaner\AI_AUDIT_DOC_STANDARD.md`
- Report Contract: `C:\Users\temp\.codex\skills\multi-audit\references\report-contract.md`
- Audit Date: 2026-09-08 (Asia/Seoul)

## 2. Assigned Scope

- Tauri IPC capability/permission, CSP, WebView origin and shell boundary
- renderer path input, standard root and external session-grant identity validation
- filesystem path scope, symlink/reparse no-follow, TOCTOU, delete and archive operations
- CLI, Windows Shell, preview and cache untrusted-input boundaries
- file/archive/search/property cancellation races and trust isolation
- current accepted-risk scope, expiry and release-gate accuracy

Duplicate detection, exact-hash/data-integrity correctness and grouping semantics are intentionally left to A02.

## 3. Excluded and Uninspected Scope

- No source, test, config or product-document modification was made.
- No build, cargo/npm test, GUI/UI Automation, installer, physical-drive test or runtime smoke was executed.
- No parent conclusion or other audit report was used as evidence.
- Generated/vendor trees (`dist`, `target`, `node_modules`), binaries and test fixtures were not product-audited. Pinned dependency source was read only where needed to answer the Windows trash and Tauri capability questions.
- Therefore CSP enforcement in a running WebView, actual Windows recycle behavior on unsupported volumes, and live reparse/cancellation races remain runtime coverage gaps.

## 4. Evidence Examined

### Product and security documents

- `spec.md:23,47-49,150-180,580-588,905-907,915-941,943-1093`
- `docs/security/accepted_risks.md:1-79`
- `docs/security/dependency_advisories.md:1-35`
- `audit_roadmap.md:16-22,118-148,200-224`
- `BUILD_GUIDE.md:261-265`

### Application source and configuration

- `src-tauri/src/main.rs:126-218,390-447,499-671,676-845,867-900,944-1222,1270-1825,1955-2555,2560-2776,2808-3225,3238-3928,3942-3990`
- `src-tauri/src/engine/identity.rs:19-241`
- `src-tauri/src/engine/scanner.rs:74-405`
- `src-tauri/src/engine/cache.rs:1-207`
- `src-tauri/tauri.conf.json:12-25`
- `src-tauri/capabilities/main.json:1-10`
- `src-tauri/permissions/allow-custom-commands.json:1-41`
- `src-tauri/Cargo.toml:8-30`, `src-tauri/Cargo.lock:3958-3968`
- `src/lib/tauri.js:1-60`, `src/lib/pane-job-events.js:1-28`, `src/lib/tab-close-transaction.js:1-44`, `src/components/FileOpProgress.svelte:23-65`, `src/components/PreviewPane.svelte:48-103`
- `build.ps1:1-127`, `scripts/test-r14-release-chain.ps1:1-50`

### Pinned dependency/API evidence

- Local locked `trash 5.2.5`: `C:\Users\temp\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\trash-5.2.5\src\windows.rs:39-75,203-240`; default feature declaration in its `Cargo.toml`.
- Local locked Tauri `2.10.2`: `...\tauri-2.10.2\build.rs:172-179`, `src/image/plugin.rs:39-55`, `src/image/mod.rs:91-99`, `src/app.rs:1122-1129`.
- Microsoft primary API reference: [IFileOperation::SetOperationFlags](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ifileoperation-setoperationflags), [IFileOperation::GetAnyOperationsAborted](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ifileoperation-getanyoperationsaborted).

### Read-only inspection method

- `rg --files`, targeted `rg -n`, and numbered UTF-8 `Get-Content` reads.
- No command was used to mutate product files or execute a product/build/test runtime.

## 5. Findings

### [A03-F001] protected standard/session root는 `rename_item`에서 scope 밖으로 이동 가능

- Pass: Security
- Pattern: `SEC-004` (path/workspace boundary)
- Area: IPC path scope, protected-root mutation, rename
- Severity: Major
- Status: Confirmed / Needs Fix
- Summary: backend의 protected-root guard는 삭제에만 적용된다. IPC에 허용된 `rename_item`은 root source와 target scope를 검사하지 않아 표준 root 또는 session grant root 자체를 부모 디렉터리의 scope 밖 이름으로 이동할 수 있다.
- Evidence: `src-tauri/permissions/allow-custom-commands.json:17-21`은 `rename_item`을 main WebView에 허용한다. `src-tauri/src/main.rs:2560-2595`는 구분자/공백과 source path만 검사한 뒤 `parent.join(&new_name)` 및 `std::fs::rename`을 수행하며 `is_protected_root` 또는 target scope 검사가 없다. 반면 삭제 경계만 `main.rs:1767-1777,2627-2656`에서 `is_protected_root`로 차단한다. `move_files`도 `main.rs:2280-2435`에서 root source 자체를 차단하지 않는다. 계약상 보호 root 금지는 `spec.md:954,997-998`에 있다.
- Expected Basis: `spec.md`의 Core Required 안전 CRUD는 보호 root를 금지하고, WebView는 허용된 root 아래만 파일 변경을 수행해야 한다. `AI_AUDIT_DOC_STANDARD.md` `SEC-004`는 path/workspace 제어를 독립적으로 강제하도록 요구한다.
- Actual: 예를 들어 `get_system_paths()`가 반환한 `Desktop` 경로를 `rename_item(root, "moved")`로 호출하면 target은 `%USERPROFILE%\\moved`가 된다. source는 허용 root지만 target 부모는 WebView 허용 root가 아니며, 호출은 그대로 `rename`한다. picker root도 같은 방식으로 grant 부모의 sibling으로 이동될 수 있다.
- Impact: 손상된 renderer 또는 직접 IPC 호출이 root 전체와 그 하위 데이터를 허용 scope 밖 위치로 이동시켜 root anchor와 접근 가능성을 훼손한다. 이는 단순 UI 숨김이 아니라 command permission을 가진 WebView에서 재현 가능한 backend 경계 우회다.
- Suggested Fix: 모든 destructive mutation에서 source가 standard/session/debug protected root 자체이면 fail-closed하고, rename target parent/canonical destination이 동일한 허용 root 안인지 다시 확인한다. `move_files`도 root source 정책을 명시적으로 동일 적용한다. `PROTECTED_ROOT_MUTATION_FORBIDDEN` 회귀 테스트와 scope 밖 target 테스트를 command 경로에 추가한다.
- Re-audit Method: release capability로 `get_system_paths → rename_item(root, uniqueName)` 및 session root variant를 호출해 `PROTECTED_ROOT_MUTATION_FORBIDDEN`을 확인하고, child rename은 성공하며 target이 scope 밖이면 거부되는지 확인한다. 실제 runtime은 본 감사에서 실행하지 않았다.
- Confidence: High (정적 호출 경로가 완결됨)
- Notes: UI에서 root rename 항목이 숨겨져 있다는 사실은 backend command 경계를 대신하지 않는다. copy 자체의 허용 여부는 제품 정책으로 별도 확정하되, root를 이동시키는 rename/move 정책은 문서와 backend를 먼저 일치시켜야 한다.

### [A03-F002] path validation 이후 handle 고정이 없어 no-follow/session scope가 TOCTOU 경계에 머묾

- Pass: Security
- Pattern: `SEC-004`, `SEC-007`
- Area: renderer/file root, session grant identity, symlink/reparse, path TOCTOU
- Severity: Major
- Status: Confirmed / Needs Fix
- Summary: `validate_ipc_path`와 identity 검사는 path-based metadata/canonicalize 후 handle을 닫고 경로 문자열을 반환한다. 이후 각 reader/writer가 같은 경로를 다시 열기 때문에 검사와 사용 사이에 파일·부모·child가 symlink/junction/reparse로 교체되면 scope/no-follow 불변조건이 유지되지 않는다.
- Evidence: `src-tauri/src/main.rs:1048-1077`은 `exists → symlink_metadata → canonicalize → ensure_webview_session_scope` 순서로 검사하지만 stable handle을 보존하지 않는다. 재귀 child는 `main.rs:1655-1667`과 `3549-3592`에서 `symlink_metadata` 뒤 `File::open`/재귀 호출을 path로 수행한다. 스캐너도 `src-tauri/src/engine/scanner.rs:125-144,281-320`에서 metadata/identity 이후 `compute_hashes`의 path-based `File::open`을 사용한다. preview는 `main.rs:3016-3034,3111-3190`, delete/move는 `main.rs:1767-1824,2315-2435,2638-2668`에 같은 check-then-use 구조가 있다. session grant의 identity 검사 자체는 `main.rs:1124-1148`에서 수행되지만 grant root handle을 operation에 결합하지 않는다.
- Expected Basis: `spec.md:905,927-941,1052-1055`와 `docs/security/accepted_risks.md:20-32`는 WebView root/session grant, symlink/reparse no-follow, 매 IPC identity 재검증을 hard boundary로 둔다. `AI_AUDIT_DOC_STANDARD.md` `SEC-004`는 path와 workspace 제어군을 별도 강제하도록 요구한다.
- Actual: 허용 root 안의 파일을 검사 직후 다른 process/drive 상태가 symlink 또는 reparse object로 바꾸면 `File::open`과 archive/scan/preview read가 새 target을 따라갈 수 있다. copy/move/delete는 바뀐 object에 작동할 수 있고, `trash::delete`도 preflight handle/object와 recycle 대상의 원자 결합을 제공하지 않는다. `symlink_metadata` 회귀 테스트는 이미 존재하는 link를 검사할 뿐 교체 창을 잠그지 않는다.
- Impact: renderer compromise와 동시 filesystem actor가 결합될 때 선택 root 밖 파일 read/archive, 잘못된 object mutation 또는 grant scope 우회가 가능해진다. 이는 A02의 duplicate/content integrity가 아니라 WebView-to-filesystem trust boundary 문제다. verified-delete의 승인된 final path rebinding은 이 finding의 scan/preview/archive/copy/move/일반 delete 경로를 blanket 승인하지 않는다.
- Suggested Fix: Windows handle-relative/no-follow open을 사용하고 `FILE_ID_INFO`/reparse 상태를 stable handle에 결합한다. recursive reader는 directory handle 기준 child open으로 바꾸고, writer/destination도 parent handle 및 no-replace commit을 사용한다. object pinning이 불가능한 Shell recycle 경로는 명시적 Accepted Risk로 분리하고 일반 path operation에는 적용하지 않는다.
- Re-audit Method: Windows race fixture에서 검증 후 file/parent/child를 junction/reparse 또는 다른 object로 교체하면서 `scan_path`, `read_text_file`, `get_thumbnail`, `compress_files`, `copy_files`, `move_files`, `delete_items`, `delete_verified_items`를 각각 실행한다. 모든 outside-scope/replaced-object 시도가 명시적 error가 되고 정상 child만 처리되는지 확인한다.
- Confidence: High (정적 check/use 호출 경로 확인; 실제 race 실행은 미검증)
- Notes: `register_external_root`와 tombstone-like invalid grant 보존(`main.rs:516-553,1124-1148`)은 pre-existing identity replacement를 잘 거부하는 보상 통제지만, path operation의 마지막 handle 결합을 제공하지 않는다.

### [A03-F003] cancel acknowledgement가 commit barrier가 아니어서 취소 후 mutation 가능

- Pass: Security
- Pattern: `SEC-004` (cancellation trust boundary)
- Area: copy/move/archive commit, cancellation race, tab-close fail-closed contract
- Severity: Major
- Status: Confirmed / Needs Fix
- Summary: 취소 command는 worker의 terminal 상태를 기다리지 않고 bool flag만 설정해 성공을 반환한다. 여러 destructive operation은 마지막 취소 확인과 filesystem commit 사이에 재확인/linearization이 없어 cancel ack 후에도 rename, source delete, ZIP commit이 발생할 수 있다.
- Evidence: `cancel_file_op_for`와 `cancel_archive_job`은 각각 `src-tauri/src/main.rs:1289-1297,201-217`에서 map bool만 바꾼다. 파일 copy는 `main.rs:1562-1569`에서 마지막 `on_chunk(0)` 확인 후 `rename_no_replace`, directory staging은 `main.rs:1721-1726`에서 확인 후 rename, same-volume move는 `main.rs:2431-2435`에서 별도 직전 확인 없이 rename한다. cross-volume move는 `main.rs:2232-2240`에서 취소 확인 후 source delete까지 경쟁 창이 있다. compress는 `main.rs:3695-3717`, extract는 `main.rs:3894-3901`에서 마지막 body check 뒤 marker 제거와 staging/final rename을 수행한다.
- Expected Basis: `spec.md:1059-1064`는 `requestCancel → cancel ack → cancelled terminal → staging cleanup`과 fail-closed tab close를 요구하며, `docs/security/accepted_risks.md:75-79`는 cancel/terminal 확인 실패 시 mutation을 승격하거나 오류를 삼키지 않도록 한다.
- Actual: cancel command가 성공해도 worker는 이후 commit 지점까지 진행할 수 있다. `src/components/FileOpProgress.svelte:49-64`는 cancel 오류를 무시하고, `src/lib/tauri.js:24-33`은 결과에 cancellation/error가 없으면 job을 completed로 기록한다. 따라서 일반 취소 버튼에서는 취소 직후 결과 commit이 성공으로 표시될 수 있다. tab-close transaction은 non-cancelled terminal을 일부 잡지만 이 backend race 자체를 제거하지 않는다.
- Impact: 사용자가 중단한 copy/archive가 target을 확정하고, cross-volume move가 source를 삭제하거나, extract가 결과 폴더를 확정할 수 있다. 취소는 안전 경계가 아니라 advisory signal로 축소된다.
- Suggested Fix: cancellation과 commit을 같은 lifecycle lock/atomic state transition으로 선형화하고, commit 직전 확인을 단순 bool read가 아닌 `requestCancel`과 상호 배타적인 barrier로 만든다. cancel ack는 flag 설정이 아니라 terminal decision을 의미하게 하고, race winner가 명확히 `cancelled` 또는 `completed` 중 하나로 기록되게 한다. cross-volume source delete는 cancel barrier 이후에만 가능하게 한다.
- Re-audit Method: 각 operation의 마지막 chunk, staging rename, same-volume rename, cross-volume source delete, ZIP finish/final rename 직전에 deterministic cancel injection을 넣고, cancel ack 이후 target/source/staging 상태와 terminal status를 검증한다. direct cancel 및 tab close를 각각 3회 이상 재현하고, cancelled 후 commit 0건과 non-cancelled terminal의 명시적 기록을 확인한다.
- Confidence: High (경쟁 창이 코드상 명시됨)
- Notes: pre-commit cancel을 확인하는 `빈_파일_복사는_commit_직전_취소를_확인한다` 테스트(`main.rs:4369-4381`)와 job ID 격리 테스트는 이 interleaving 자체를 검증하지 않는다.

### [A03-F004] Windows trash adapter는 “recycle-only/unsupported volume이면 오류”를 hard boundary로 보장하지 않음

- Pass: Security
- Pattern: `SEC-004`, `SEC-005`
- Area: recycle-bin semantics, destructive delete, platform adapter
- Severity: Major
- Status: Confirmed / Needs Fix
- Summary: 잠금된 `trash 5.2.5` Windows adapter는 Shell flags로 undo/recycle을 요청하지만, 앱은 `Ok`를 곧바로 성공/“휴지통 이동”으로 처리한다. recycle이 실제로 선택됐는지 또는 unsupported volume에서 영구 삭제가 절대 발생하지 않는지를 app-level postcondition으로 확인하지 않는다.
- Evidence: `src-tauri/Cargo.toml:19`의 `trash = "5.2"`는 `Cargo.lock:3959-3962`에서 `trash 5.2.5`로 고정된다. 앱의 `delete_items`와 `delete_verified_items`는 각각 `main.rs:2666-2682` 및 `1821-1824`에서 `trash::delete` 성공을 그대로 성공 처리한다. 로컬 adapter `trash-5.2.5/src/windows.rs:39-67`는 `IFileOperation`에 `FOF_NO_UI | FOF_ALLOWUNDO | FOF_WANTNUKEWARNING`를 설정하고 `GetAnyOperationsAborted`만 확인한다. `FOF_ALLOWUNDO`는 Microsoft 문서상 “if possible”이고, `FOF_WANTNUKEWARNING`는 recycle되지 않고 파괴될 때 warning을 보내는 flag이며 recycle 전용 동작인 `FOFX_RECYCLEONDELETE`는 설정되지 않는다. `FOF_NO_UI`로 사용자 warning 표시 경로도 억제된다.
- Expected Basis: `spec.md:23,40,49,588,954,997-998`와 `docs/security/accepted_risks.md:52-68`은 확인 후 OS 휴지통 이동, unsupported filesystem 오류, 영구 삭제 금지를 요구한다.
- Actual: 정적 코드만으로는 `trash::delete` 성공이 recycle-bin object 생성의 증거가 아니다. adapter와 Shell 문서의 best-effort flag semantics를 그대로 신뢰하며, FAT32/network/Recycle Bin unavailable 조건에서 오류를 강제하는 검사가 없다. 실제 OS가 특정 조건에서 abort하는지는 본 감사에서 runtime을 실행하지 않아 확정하지 않는다.
- Impact: 지원하지 않는 볼륨 또는 Shell 예외에서 사용자가 “휴지통 이동”으로 인식한 동작이 silent abort 또는 파괴적 삭제가 될 가능성을 배제할 수 없다. 이는 verified-delete final path rebinding 승인과 다른 위험이며 그 승인으로 면제되지 않는다.
- Suggested Fix: Windows adapter를 앱이 통제하는 경로로 감싸 `FOFX_RECYCLEONDELETE`/progress result를 사용하고, operation별 recycle 성공 postcondition 또는 명시적 abort/error를 반환한다. recycle 보장이 불가능하면 시도 자체를 거부한다. `FOF_WANTNUKEWARNING + FOF_NO_UI`를 안전 보장으로 취급하지 말고 FAT32, UNC/network, recycle unavailable, partial abort를 명시적으로 매핑한다.
- Re-audit Method: 실제 Windows NTFS와 recycle 미지원/실패 조건에서 delete/delete_verified를 실행하여 원본, Recycle Bin item, returned status를 확인하고, 어떤 조건에서도 `success`와 permanent deletion이 동시에 나오지 않는지 검증한다. runtime 미검증 상태에서는 이 finding을 닫지 않는다.
- Confidence: High for “hard guarantee absent”; actual permanent-deletion occurrence is unverified.
- Notes: local dependency source 확인 결과를 반영한 contract gap이다. “현재 반드시 영구 삭제한다”라고 주장하는 finding은 아니다.

### [A03-F005] verified-delete Accepted Risk의 fixed-artifact/expiry 범위가 일반 build 경로에서 강제되지 않음

- Pass: Security
- Pattern: `SEC-002`, `SEC-005`
- Area: accepted-risk scope, release freshness, approval expiry
- Severity: Major
- Status: Confirmed / Needs Fix
- Summary: 보안 문서는 verified-delete final path rebinding 승인을 2026-08-31 23:59:59(+09:00) 이전 생성된 고정 Portable/NSIS artifact에만 한정하고 이후 rebuild에는 재승인 또는 object pinning을 요구한다. 그러나 일반 `build.ps1` 경로에는 이 조건을 검사하는 코드가 없고, 별도 release wrapper의 expiry도 호출자가 입력으로 바꿀 수 있다.
- Evidence: `docs/security/accepted_risks.md:62-68`은 위험을 verified-delete final path rebinding으로 특정하고, 승인 시각과 `release-20260831-231454-005`의 두 fixed artifact에만 적용하며 이후 재빌드를 별도 판정한다. `spec.md:1088-1089`와 `BUILD_GUIDE.md:261-265`도 만료 후 새 artifact는 재승인 전 release하지 않도록 한다. 하지만 `build.ps1:1-127`에는 approval expiry, approved artifact hash, object-pinning 확인이 없다. `scripts/test-r14-release-chain.ps1:1-50`은 expiry를 검사하지만 `$ApprovalExpiresAt`를 caller가 전달할 수 있고, accepted-risk 문서의 fixed artifact hash allowlist를 읽어 비교하지 않는다.
- Expected Basis: `AI_AUDIT_DOC_STANDARD.md:224-229,253-271`의 Accepted Risk는 owner/사유/만료/재검토가 있어야 하며, 만료된 위험을 침묵의 면제로 사용할 수 없다. 현재 문서상 기존 fixed artifact의 승인 여부와 새 rebuild의 blanket approval은 분리되어야 한다.
- Actual: 2026-09-08에 `build.ps1 -Type all`을 직접 실행해도 위험 승인 확인 없이 새 Portable/NSIS가 생성된다. wrapper도 future `-ApprovalExpiresAt`를 넘기면 시간 조건만 우회할 수 있다. 본 finding은 문서에 명시된 기존 fixed artifact의 승인 효력을 날짜만으로 소급 무효화하지 않으며, 새 build/rebuild의 provenance gate 부재만 지적한다.
- Impact: object pinning 또는 새 인간 승인이 없는 rebuild가 만료된 accepted risk를 가진 채 release 대상으로 오인될 수 있다. 안전성 gate가 운영자의 정확한 사용에 의존한다.
- Suggested Fix: release entry point를 expiry/hash-checked wrapper 하나로 제한하고, 승인 문서에서 machine-readable approved artifact hash와 만료를 읽도록 한다. caller-supplied future expiry를 허용하지 말고 별도 인간 승인 파일/서명 또는 명시적 override evidence 없이는 실패시킨다. direct `build.ps1` 결과를 release artifact로 취급하지 않도록 문서와 CI를 맞춘다.
- Re-audit Method: 현재 fixed artifact hash와 source/worktree evidence를 재검증한 뒤, 만료 후 direct build, mismatched hash, future expiry override 각각이 non-zero로 차단되는지 확인한다. 기존 fixed artifact는 hash가 동일한 경우에만 기존 승인 범위로 기록하고, 새 rebuild는 별도 approval/object pinning 없이는 PASS하지 않는다.
- Confidence: High (script/document path 정적 대조)
- Notes: 이 finding은 기존 `release-20260831-231454-005` artifact를 2026-09-08이라는 이유만으로 무효화하지 않는다. 승인 scope는 verified-delete final path rebinding이며 scan/preview/archive/copy/move/general delete의 blanket 면제가 아니다.

### [A03-F006] `core:default`가 현재 비활성인 `image.from_path` capability를 미래 feature drift에 남김

- Pass: Security
- Pattern: `SEC-002`
- Area: Tauri capability minimization, future feature drift
- Severity: Info
- Status: Confirmed (current bypass not established)
- Summary: main capability가 `core:default`를 포함하므로 Tauri core image permission의 `from_path`가 capability 문서상 함께 열려 있다. 현재 프로젝트의 Tauri feature에는 `image-png`/`image-ico`가 없어 해당 handler가 error-only stub이지만, 향후 image feature를 켜면 `validate_ipc_path`를 거치지 않는 arbitrary path image read가 reachable해진다.
- Evidence: `src-tauri/capabilities/main.json:6-8`은 `core:default`를 허용하고, generated `src-tauri/gen/schemas/acl-manifests.json:1`의 core default에는 `core:image:default`가 포함된다. local Tauri `2.10.2/build.rs:172-179`는 `from_path` command를 ACL에 넣고, `src/image/plugin.rs:39-55`는 feature 활성 시 path를 읽고 비활성 시 error stub을 반환한다. `src-tauri/Cargo.toml:17`에는 Tauri image feature가 없다.
- Expected Basis: main WebView에는 실제 필요한 최소 core/plugin permission만 있어야 하며 file root는 `validate_ipc_path` 하나로 통제되어야 한다.
- Actual: 현재 shipped feature 조합에서는 direct read bypass를 확인할 수 없지만, capability와 feature가 독립적으로 drift하면 Tauri `Image.fromPath`가 app path scope 밖 파일을 읽을 수 있다.
- Impact: 현재 gate를 차단하는 취약점은 아니나, 사소한 dependency feature 변경이 renderer/file trust boundary를 우회하는 회귀로 이어질 수 있다.
- Suggested Fix: `core:default` 대신 필요한 core permission을 명시하고 `core:image:from_path`를 deny/미포함으로 고정하거나, feature activation과 capability diff를 CI에서 함께 차단한다.
- Re-audit Method: capability manifest와 resolved Tauri feature graph를 대조하고, `plugin:image|from_path` direct invoke가 permission denied/error-only인지 확인한다. image feature 추가 시 반드시 A03 scope audit를 재실행한다.
- Confidence: High for capability/feature facts; current runtime reachability unverified.
- Notes: `get_zip_info`는 handler에는 등록되어도 `allow-custom-commands`에는 없어 main WebView shipped permission으로는 노출되지 않는 것으로 정적 확인했다.

## 6. Uncertainties and Clarifications Needed

- `tauri.conf.json:22-25`의 CSP는 `default-src 'self'`, IPC-only `connect-src`, data/blob image와 inline style을 사용하고 원격 URL을 로드하지 않는다. renderer template에는 `{@html}`/`innerHTML` 사용이 없었다. 정적상 XSS/remote-content 경계는 양호하지만, packaged WebView의 실제 CSP violation 및 navigation 차단은 실행하지 않아 `Verified`로 승격하지 않는다.
- `core:default`가 제공하는 core path/event/window/image/resource/menu/tray surface 중 제품이 장기적으로 허용할 최소 집합은 명세상 완전히 열거되지 않았다. F006은 현재 image feature-off 전제의 예방 finding이다.
- `run_cli` (`src-tauri/src/main.rs:847-864`)는 WebView permission을 거치지 않는 별도 trusted surface로 arbitrary CLI path를 scan하고 mutation command를 노출하지 않는다. 현재 `spec.md:965`가 이를 별도 trusted surface로 규정하므로 A03 path-scope finding으로 분류하지 않았지만, untrusted automation이 CLI를 호출할 수 있는 제품 범위라면 별도 approval/output/cache 정책이 필요하다.
- cache는 JSON+zstd size/count/decoded cap과 atomic write를 갖고 `engine/cache.rs:85-207`에서 corruption fallback을 한다. cache payload authenticity 자체는 서명되지 않았지만 destructive delete는 backend에서 live identity+full hash를 재검증하므로 이 감사에서는 A02 데이터 무결성 finding으로 확장하지 않았다.
- session grant의 invalid object는 `session_grants_snapshot`에서 UI에 숨기고 `ensure_webview_session_scope`에서 `SESSION_GRANT_IDENTITY_CHANGED`로 거부하는 정적 경로가 있다. 실제 disconnect/reconnect, overlapping standard root, explicit revoke의 runtime 동작은 미검증이다.
- `trash 5.2.5`의 unsupported filesystem에서 실제 Shell 결과가 abort인지 nuke인지, 그리고 `GetAnyOperationsAborted`가 모든 per-item 조건을 충분히 반영하는지는 Windows runtime evidence가 필요하다.

## 7. Perspective Decision

`HOLD` — A03-F001~F005에 Major 또는 hard-boundary contract gap이 남아 있고, F002~F004는 실제 Windows/runtime 검증 없이 PASS할 수 없다. F006은 Info 예방 조치이며 단독 gate 차단 사유는 아니지만 capability 최소화 회귀를 권장한다. 특히 기존 fixed artifact 승인 범위는 문서대로 verified-delete final path rebinding에 한정해 취급하고, 새 rebuild나 다른 operation에 blanket 적용하지 않는다.

`C:\LocalDev\rust\MDI_Cleaner\docs\multi_audit\2\sub_audit_03_security.md`를 먼저 읽고, 각 A03 finding을 현재 `spec.md`/보안 승인 문서와 실제 코드·capability·잠금 의존성에 대조하여 우선순위대로 수정하세요. 계약 변경은 관련 문서를 먼저 갱신하고, 수정 후 Windows path-race/no-follow, cancel-commit, recycle-only, capability-diff 및 release-approval 재감사 증거를 기록하세요.
