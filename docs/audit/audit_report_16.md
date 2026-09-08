# 감사 보고서 16 — 2차 멀티 감사 수정분 재검토

> **HOLD / Request changes. 주요 수정은 유효하게 확인했으나 전체 finding 해소 또는 새 release PASS가 아니다.**
> 기존 FIN-F001의 replace-capable commit 원인은 제거되었다. 그 사실과 filesystem object pinning 잔여 위험은 구분한다.

- 감사일: 2026-09-08 (Asia/Seoul)
- 대상: MDI Cleaner 2.1.0-alpha.7 / Windows x64 / Rust·Svelte·Tauri
- 기준 HEAD: `37b2a7d77f82ef49dc970e704d56c5174b7802d7` + 사용자 수정 worktree
- 원 감사: [docs/multi_audit/2/final_audit_report_2.md](C:/LocalDev/rust/MDI_Cleaner/docs/multi_audit/2/final_audit_report_2.md)
- 수정 주장: [docs/multi_audit/2/remediation_evidence.md](C:/LocalDev/rust/MDI_Cleaner/docs/multi_audit/2/remediation_evidence.md)
- 기준: [AGENTS.md](C:/LocalDev/rust/MDI_Cleaner/AGENTS.md), [AI_AUDIT_DOC_STANDARD.md](C:/LocalDev/rust/MDI_Cleaner/AI_AUDIT_DOC_STANDARD.md) §§3.1, 6–9, 16–17, 현행 [spec.md](C:/LocalDev/rust/MDI_Cleaner/spec.md)·[designs.md](C:/LocalDev/rust/MDI_Cleaner/designs.md)
- 방식: code-review-and-quality의 테스트 우선·실제 결과 검증 원칙을 사용한 단일 재감사. 새 `$multi-audit` 명시 호출은 없어 별도 agent batch/원문/manifest를 생성하지 않았다. 기존 멀티 감사의 IDs와 봉인은 보존한다.
- 변경 권한: **본 보고서만 작성.** 소스·테스트·설정·제품 문서·기존 artifact·캐시를 수정하거나 정리하지 않음. build/installer/physical/GUI 실행 없음. Git commit/push/새 배포 없음.

## 1. Audit Scope

우선순위 수정의 실제 해소와 회귀 여부를 조사했다. 약 30개 tracked 변경 파일과 새 helper/test/gate scripts를 함께 대조했다. 문서·계약(Pass 1), 동작·테스트·증거(Pass 2), 파일·설치 소유권 및 보안 경계(Pass 3)를 적용했다.

조사 파일군:

- Rust: `main.rs`, `engine/scanner.rs`, 새 `audit2_tests.rs`, 기존 identity/copy/move/ZIP 경로.
- UI: App, FilePane, ScanView, GalleryView, PreviewPane, FileOpProgress, FolderTree, ContextMenu, StatusBar.
- 수명/도구: pane-job-registry, tab-close-transaction/coordinator, search-session-store, async-semaphore, path-navigation, command-router, tauri/i18n.
- 검증: Node 새 regression 3개 파일 및 기존 suite 변경, Rust 새 tests, package-smoke/ownership/gates/dependency collector, quality.yml, manifests/lockfiles.
- 문서: spec/design/빌드 가이드·결정/요약 diff, remediation evidence, 기존 최종 보고서·봉인 manifest.
- 제출 artifact: `artifacts/audit2-gates/20260908-113914-231` 및 dependency run `20260908-113141-410`.

최신 수정 기록이 이미 미완료로 표시한 것을 새 “발견”으로 반복 집계하지 않는다. 수정된 원인, 제출 시험 확인, 이번 직접 시험, 미검증을 분리한다. 이전 오탐 기각이나 고정 artifact 승인 범위를 되돌리지 않는다.

## 2. Excluded / Unexecuted Scope

- native Tauri/UIA/AT, 실제 파일관리·ZIP·물리 USB/NAS·Recycle Bin·NSIS 설치/제거는 이번에 재실행하지 않았다.
- Rust build/test/Clippy 및 Vite build도 재실행하지 않았다. 이 단계는 **제출 로그와 해당 source/hash 확인**으로만 분류한다.
- 공개 취약점 DB를 새로 fetch하지 않았다. 제출 DB commit/시각과 현재 lock hash 일치를 확인했으며, 현재 시각의 전체 공급망 안전성을 새로 보증하지 않는다.
- 전체 기능의 무결점/Windows Explorer 완전 동등성은 판정하지 않았다. 기존 비목표·C01–C07도 그대로 구분한다.
- 재귀 삭제·설치·임시 filesystem fixture가 있는 Rust/PowerShell 테스트는 읽었지만 실행하지 않았다. 이전 감사와 달리 읽기 전용 계획을 벗어난 빌드는 없다.

## 3. Pass 1 — 기존 finding별 재검토

### 상태 해석

- **Verified — 원 재현 범위**: 해당 작은 계약을 이번 Node 실행과 소스가 뒷받침한다. 전체 제품 PASS가 아니다.
- **원인 해소/코드 수정 확인**: 이전의 구체적인 코드 결함은 수정된 것으로 확인했다. 명시한 OS/UI matrix는 별도 미검증이다.
- **부분 수정 / Needs Fix / Hold**: 아직 남은 코드 또는 실기·보안 경계를 닫지 않았다.
- 원 감사의 severity는 식별 이력으로 유지하되, 수정된 1 Critical/24 Major를 자동으로 현재 미해결 수치로 재사용하지 않는다.

| 원 Finding | 이번 판정 | 근거와 남은 범위 |
| --- | --- | --- |
| FIN-F001 | 기존 원인 해소 확인 | main.rs의 directory copy/move/rename/compress/extract commit 모두 rename_no_replace. 제출 Rust helper 경합 시험은 성공. 각 IPC별 물리 barrier까지 통과한 것은 아님. |
| FIN-F002 | 기존 원인 해소 확인 | rename/move protected root 거부와 child target validate_ipc_path 확인. 제출 root 거부/child rename 시험 통과. object race는 F003에 남김. |
| FIN-F003 | Hold / 부분 개선 | hash 전후 identity 비교와 확정 target의 path-only rollback 제거 확인. 동일 handle, parent/child pinning, 원본 삭제·staging 정리 race는 미해결. |
| FIN-F004 | 부분 해결 / 신규 회귀 | payload marker 제거, case-fold/중복/file-dir 검사와 create_new로 원래 누락 경로 제거. 새 이름 검사의 O(N²)는 R16-DBG-F001. |
| FIN-F005 | 원인 해소 확인 | file_failures 및 최대 32 diagnostics, complete=false와 scanIncomplete UI 연결. 제출 disappeared-file Rust 시험과 해당 실행 로그 확인. |
| FIN-F006 | 코드 수정 확인 / UI 대기 | showArchiveResult가 skipped/partial/cancelled/errors를 구분. 실제 archive 실패 결과/toast 전체 matrix는 미실행. |
| FIN-F007 | Verified — 원 재현 범위 | closingTabs admission, active detach 거부, App reservation→commit 연결 확인. 현재 Node barrier regression 직접 PASS, 제출 기본 close E2E도 동일 binary. |
| FIN-F008 | Verified — 원 재현 범위 | ACK/terminal 공통 deadline과 실패 admission 복구 확인. 무응답 ACK Node regression 직접 PASS. 실제 IPC deadline 전후/following FIFO matrix는 별도 대기. |
| FIN-F009 | 부분 수정 / 실기 대기 | 미선언 disposer 제거, prepare try/finally, await 이후 disposed/cancel guard, stale scanning 복원 방지 확인. 부모 terminal/prepare reject/destroy/remount 독립 검증은 남음. |
| FIN-F010 | 원인 수정 확인 / IPC 대기 | module store의 inactive search cancel과 start reset 제거 확인. close/late-save Node 직접 PASS. IPC 순서·취소 실패 처리의 실제 worker 종료 미검증. |
| FIN-F011 | 코드 수정 확인 / UI 대기 | path-change invalidation, saved root 및 response root guard 확인. 지연 A→B와 실제 CRUD 대상 matrix 미검증. |
| FIN-F012 | 취소 route 해결 / 표시 일부 잔여 | snapshot.type으로 Cancel IPC 선택 및 reject 상태 보존 확인. enumeration 표시 operation은 아직 archiveJobId prefix를 사용해 ScanView의 extract 표시가 compress로 될 수 있음. 실기 대기. |
| FIN-F013 | 코드 수정 확인 / 입력 대기 | Gallery 이동 callback과 Scan Ctrl+C/X가 연결됨. 실제 모든 view의 clipboard/selection matrix는 아직 없음. |
| FIN-F014 | Verified — helper 범위 | path-navigation의 UNC/extended UNC/share-root/drive-root 행동 시험 직접 PASS. 실제 NAS 접근은 미실행. |
| FIN-F015 | 코드 원인 해소 확인 | 각 Rust map의 같은 lock 안에서 len>=8 거부. direct IPC 9개와 종료 후 회수 전용 시험은 제출되지 않음. |
| FIN-F016 | 원인 수정 확인 / view 대기 | Gallery/Preview dispose 및 global pending64/prune 확인. stale task/overflow Node 시험 직접 PASS. 실제 churn/RSS/queue overflow UI 결과 대기. |
| FIN-F017 | 원인 수정 확인 / 장치 대기 | 1MiB full-hash loop에 cancel predicate. 제출 4MiB fixture 2번째 checkpoint Interrupted 시험 통과. 느린 장치에서 read 자체가 block되는 시간은 미측정. |
| FIN-F018 | 사전 설치 제거 경로 해소 확인 | InstallAttempted와 owned root/new key 조건, pre-existing guard 선행 확인. 제출 production-script mock은 processCalls=0. 실제 기존 설치에는 실행하지 않음. |
| FIN-F019 | Hold / assertion만 개선 | installed hash!=Portable는 실패하도록 수정됨. 과거 payload mismatch 원인/기대 변환은 여전히 미해결. |
| FIN-F020 | Needs Fix / 부분 개선 | unique install root와 unknown/unowned 실패 판정은 개선. uninstall non-zero는 기록만 하고 PASS 조건에 반영하지 않음(§4.3). |
| FIN-F021 | 코드·로컬 증거 확인 / CI 대기 | collector와 CI upload 추가. DB commit/lock hash/reverse tree 자료 확인. 원격 CI 실행 확인 아님. |
| FIN-F022 | 계약 정합성 수정 확인 | Node engines/guide 및 최소20.19.0·22.12.0 matrix 추가. dependencies version 변경은 없음. 최소 환경 CI는 미실행. |
| FIN-F023 | Needs Fix / 부분 수정 | busy mutation guard와 menu suspension, Escape 전파 차단 확인. action/outside close의 focus 복원은 아직 없음. 새 disabled arrow 문제 R16-DBG-F002. |
| FIN-F024 | 부분 수정 / AT 대기 | index clamp 및 FilePane/Gallery scroll repair 확인. Scan collapse scroll/focus fallback·empty tab stop은 미검증. |
| FIN-F025 | 코드 수정 확인 / UI 대기 | Quick Access 첫 항목 tab stop과 Home/End 추가. 실제 bookmark 조합 keyboard/AT는 대기. |
| FIN-F026 | 코드 원인 해소 확인 | rename 이전 count_total_bytes_for로 크기 계산. 모든 bytes/progress/toast 조합 실기는 없음. |
| FIN-F027 | 코드 원인 해소 확인 | App showPreview:false와 boolean normalize. legacy/좌우/탭 persistence full round-trip 대기. |
| FIN-F028 | 부분 수정 | Folder/files 및 errors 배열 locale 처리 확인. 전체 label/5 locale와 raw warnings 결과 검증은 남음. |
| FIN-F029 | 해소 확인 | StatusBar의 무조건 Ready/Cache HIT 출력 삭제 확인. 근거 없는 상태 주장이 제거됨. |
| FIN-F030 | 코드 개선 확인 / AT 대기 | scan progressbar, search status, checkbox name, result group 추가. 실제 accessible tree/live/focus는 미실행. |
| FIN-F031 | 부분 문서 복구 | current schema/Preview 별도 해상도/get_zip_info 의미의 최신 정정 확인. 과거 예시·README/책임표 전수 정합성은 남음. |
| FIN-F032 | Known issue 유지 | candidateHash 미사용 진단 필드임을 명시. Architect/2026-09-15 또는 schema 변경 시 재검토 기록 확인. |
| FIN-F033 | 미수정 known issue | closedTabs Set은 여전히 무기한 누적. Architect/2026-09-15 재검토 기록. 해결로 처리하지 않음. |
| FIN-F034 | 주요 원인 수정 확인 | delete_verified_items full hash/recycle을 spawn_blocking으로 이동. 모든 동기 CRUD/대형 batch 응답성까지 해결됐다는 의미는 아님. |
| FIN-F035 | 코드 원인 해소 확인 | scan target lookup을 files→sourceFiles로 변경. 검색 folder 선택 실제 실행은 대기. |
| FIN-F036 | 부분 수정 / 신규 연동 회귀 | non-ZIP handler guard/CTA disabled 추가. ContextMenu disabled traversal 회귀는 R16-DBG-F002로 별도 처리. |
| FIN-F037 | Info 유지 | toolchain/action pin 미변경. 이번 검토에서 새 Major로 승격하지 않음. |
| FIN-F038 | Info 유지 | core:default 미변경. feature/capability 변경 시 재검토 조건 유지. |

새 경계 검사를 추가한 방향은 개선이다. 이를 제거해서 테스트를 통과시키지 말고 아래 회귀를 고쳐야 한다.

## 4. Pass 2 — 새 회귀와 남은 구체적 결함

### [R16-DBG-F001] ZIP 이름 검사에 제곱 시간 전수 탐색이 추가됨

- 원 finding 연결: **FIN-F004** 수정의 성능 회귀.
- Pass / Pattern / Area: Debug / TEST-001 / ZIP 사전 metadata·namespace 검증.
- Severity / Status: **Major / Needs Fix**.
- Evidence: [main.rs:3786](C:/LocalDev/rust/MDI_Cleaner/src-tauri/src/main.rs:3786)의 매 non-directory entry 처리에서 `names.keys().any(...starts_with(format!(...)))`를 호출한다. [extract_zip call site:3855](C:/LocalDev/rust/MDI_Cleaner/src-tauri/src/main.rs:3855)가 ZIP 모든 entry에 이를 적용한다.
- Trigger: `f0.bin ... f64999.bin`처럼 서로 다른 평면 파일 이름 65,000개. 모든 key에 slash descendant가 없으므로 `any`가 조기 성공하지 않는다.
- Expected: 기존 case-fold·중복·파일/폴더 충돌 거부를 유지하면서 허용 입력 크기의 사전 검증이 불필요한 all-pairs 작업으로 확대되지 않아야 한다.
- Actual: 앞서 처리한 모든 key를 매번 다시 검사한다. 비교 predicate의 누적 수는 `N(N-1)/2`, N=65,000이면 **2,112,467,500회**다. predicate 안에서 같은 prefix도 반복 구성한다.
- Impact: 작은 내용/많은 entry ZIP이 CPU·할당 비용을 크게 늘린다. 항목 수·출력 byte 상한만으로 이 계산량 증가가 없어지지 않는다.
- 직접 검증: 코드 경로와 평면 이름에서 조기 match가 불가능함을 확인하고 비교 수식을 메모리에서 계산했다. **65k ZIP 실시간 benchmark나 실제 소요 초를 측정했다고 주장하지 않는다.**
- Suggested Fix: 정확한 경로 집합과 필요한 부모 디렉터리 집합/인덱스 또는 trie로 ancestor/descendant 충돌을 판정한다. prefix 문자열을 밖으로 옮기는 것만으로 N² 자체는 해결되지 않는다.
- Re-audit: 순서가 다른 file/dir 충돌·marker/case tests를 유지하고, 1k/10k/65k 평면 이름의 비교 작업량·elapsed·취소 응답을 측정한다. 파일 생성 없는 namespace helper 시험부터 가능하다.
- Owner / Confidence: Coder / High(복잡도); Windows wall time 미측정.

### [R16-DBG-F002] 비활성 Extract 버튼에서 메뉴 방향키 이동이 멈춤

- 원 finding 연결: **FIN-F036**의 disabled CTA 추가와 **FIN-F023** 메뉴 조작.
- Pass / Pattern / Area: Debug / TEST-001 / context menu keyboard traversal.
- Severity / Status: **Major / Needs Fix**.
- Evidence: [ContextMenu.svelte:35–46](C:/LocalDev/rust/MDI_Cleaner/src/components/ContextMenu.svelte:35)은 disabled도 포함한 모든 menuitem을 한 칸씩 focus한다. [동일 파일:59](C:/LocalDev/rust/MDI_Cleaner/src/components/ContextMenu.svelte:59)는 이번에 `disabled={item.disabled}`를 추가했다. FilePane은 non-ZIP에서 Extract를 disabled로 전달한다.
- Trigger: non-ZIP 항목의 메뉴에서 Extract 직전 메뉴item에 focus 후 ArrowDown.
- Expected: 비활성 항목을 건너뛰거나, 메뉴용 aria-disabled 정책으로 focus 가능하되 실행은 막는 등 일관된 방향키 순회가 되어야 한다.
- Actual: native disabled button은 focus되지 않는다. 따라서 active item은 이전 위치에 남고 다음 ArrowDown도 같은 disabled button을 선택한다. 반대 방향 wrap으로 우회할 수 있다는 사실은 해당 방향키 이동 실패를 해소하지 않는다.
- 직접 검증: **현재 실제 handler 소스**를 추출해 disabled focus가 no-op인 DOM 대역과 실행. 두 번 ArrowDown 결과는 `["before","before"]`. 실제 브라우저/키보드 장치 실행은 아니다. disabled control의 focus 불가 의미는 [MDN disabled 문서](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/disabled)로 확인했다.
- Impact: 새 CTA guard 때문에 일반 파일 메뉴의 키보드 탐색이 끊긴다. disabled guard 자체를 제거하는 수정은 부적절하다.
- Suggested Fix: 초점 후보에서 disabled 항목을 제외하거나 APG에 맞는 aria-disabled 메뉴 모델로 통일한다. 초기 focus, wrap, 모두 disabled인 경우도 처리한다.
- Re-audit: disabled 첫/중간/끝, 전부 disabled, Up/Down wrap, Enter 차단 및 Escape invoker 복원을 실제 WebView에서 확인.
- Owner / Confidence: Coder / High(코드+focus 규칙); native UI 실기 대기.

### [FIN-F020 — Re-audit #1] uninstall exit code는 여전히 PASS 조건에서 빠짐

- 원 finding 연결: FIN-F020의 package failure 판정 잔여. 새 ID로 중복 집계하지 않는다.
- Pass / Area / Severity / Status: Debug / package smoke / **Major / Needs Fix**.
- Evidence: [test-package-smoke.ps1:130](C:/LocalDev/rust/MDI_Cleaner/scripts/test-package-smoke.ps1:130)은 uninstallExitCode를 기록만 한다. :113의 status는 `$failure`에만 의존하고 [:138–139](C:/LocalDev/rust/MDI_Cleaner/scripts/test-package-smoke.ps1:138)의 최종 실패 조건은 registry/directory 및 기존 exception뿐이다.
- Expected: 실제 uninstall 실행의 non-zero 결과를 명시적으로 실패 처리하고 cleanup 상태와 구분해야 한다.
- Actual/Trigger: uninstaller가 registry/폴더를 제거한 뒤 non-zero로 종료하고 다른 exception이 없으면, cleanup flags=true·status=passed·script 정상 반환이 함께 가능하다.
- Impact: uninstall 실패가 정상 package 증거로 남을 수 있다. 사전 install root 확보와 기존 설치 보존 개선은 이 문제와 별개로 인정한다.
- Suggested Fix: 현재 run의 uninstall이 필요한 경우 process 존재/exit 0을 검증한다. 설치를 시작하지 않은 pre-existing 거부 경로에서 uninstall을 강요하지 않는다. cleanup은 실패 여부와 무관하게 안전하게 수행하고 원인 오류를 보존한다.
- Re-audit: 격리/mock에서 `uninstallExitCode=1 + registryRemoved=true + installDirectoryRemoved=true`를 주입해 non-zero failure를 확인. missing uninstaller/pre-registry partial-copy도 따로 검증.
- 직접 검증/한계: 실제 script 제어 흐름을 대조했다. uninstaller는 실행하지 않았다.

### 증거 수집기 범위 메모

`test-audit2-gates.ps1` source manifest는 src, src-tauri/src, scripts, tests, package/Cargo manifest·lock의 **83개 항목**을 포함한다. tauri.conf/capabilities/permissions, src-tauri/build.rs, Vite/root HTML 등의 전체 빌드 입력을 포함하는 worktree attestation은 아니다. 이번 83개 hash 대조는 성공했지만 이 범위를 “모든 빌드 입력의 동결”로 확대하지 않는다. 새 release chain을 만들 때는 해당 config/asset 및 입력 추가·삭제 감지도 포함해야 한다. 현재 사용자도 새 release PASS를 주장하지 않았으므로 이 메모를 새로운 승인 우회 finding으로 과장하지 않는다.

## 5. Pass 3 — 안전 경계 재검토

- **no-replace/root 보호**: 요청된 payload call sites와 root guard가 수정되었다. 원래 plain rename 취약 경로를 미수정처럼 반복하지 않는다.
- **FIN-F003**: 전후 identity 검사는 완화이며 stable handle 결합이 아니다. 확정 target rollback을 제거한 보존 우선 정책도 개선이다. parent/child reparse·원본 삭제·staging ownership race는 여전히 Hold.
- **FIN-F018**: 기존 설치 guard가 process 시작보다 먼저 실행되고 InstallAttempted/new-key/owned-root로 cleanup이 제한된다. 이전 “기존 설치 감지 후 그것을 uninstall” 제어 흐름은 제거되었다. 실제 기존 설치를 재현 대상으로 사용하지 않았다.
- **FIN-F019/C01/C04**: package hash mismatch 원인, recycle-only 보장, harness reparse ancestor/동적 교체 실증은 미해결. 인간 승인을 새로 부여하지 않는다.
- 기존 두 고정 artifact의 승인 효력은 해당 hash/생성 시점 범위로 유지한다. 현재 수정 source에는 그 승인을 자동 확장할 수 없다.

## 6. Evidence / 실행 결과

### 6.1 이번 직접 실행

| 검사 | 결과 | 해석 |
| --- | --- | --- |
| `node --test tests/*.test.mjs` | **60/60**, fail/cancelled/skipped 0, 468.1441ms | 기본 Node test runner를 직접 실행. npm/build/fixture script는 실행 안 함 |
| 기존 manifest verify | exit 0, 8개 원문 verified, missing 0 | 기존 봉인 원문 보존 |
| 제출 run result hash | `590B8D00AE3A70A442FC132A31727E876E7F01D9EA7F9150535456C955214DC5` | 수정 기록과 일치 |
| source manifest | 83개 현재 source mismatch 0 | manifest hash도 제출값과 일치 |
| gate 로그 | 11개 SHA mismatch 0 | 원 로그 내용·구조와 대응 확인 |
| debug app | 제출 SHA와 현재 파일 일치 | 아래 E2E가 기록한 hash와도 일치 |
| 메뉴 handler 메모리 probe | ArrowDown 두 번 모두 이전 item | DOM 대역 사용, 실제 UIA 아님 |
| ZIP validator 비용 | N=65000, predicate count=2112467500 | 정적 연산 수 확인, elapsed 추정 아님 |
| `git diff --check` | 통과 | 기존 사용자 수정은 보존 |

### 6.2 제출된 실행을 확인한 항목 — 이번 재실행 아님

[제출 gate result](C:/LocalDev/rust/MDI_Cleaner/artifacts/audit2-gates/20260908-113914-231/result.json)의 11개 exitCode는 모두 0이고 releaseDecision=HOLD다. Rust debug/release 로그에는 각각 55 passed, 0 failed/ignored가 있으며 새 no-replace·root rename·scan incomplete·hash cancellation tests가 포함된다. Clippy/rustfmt/Tauri debug build 및 npm audit도 제출 로그 단계로 확인했다.

[제출 lifecycle result](C:/LocalDev/rust/MDI_Cleaner/artifacts/audit2-gates/20260908-113914-231/lifecycle/run-20260908-113946-904-36804/result.json)은:

- `status=passed`, duration 87,302ms, `injectedCancelFailure=false`.
- Icons DnD badge, remount progress/cancel replay 및 완료, concurrent close 3개 input의 accepted/reserved/committed, tab-add convergence 3건, focus convergence 4건.
- keyboardClose targetExists=false, stagingEntries=0.
- appSha256은 현재 debug app 및 부모 gate result와 동일.
- 이 **한 positive run**을 모든 신규 실패 주입/3×3×3/전체 AT·물리 검증으로 취급하지 않는다. lifecycle console log가 비어 있어 JSON 내부 결과를 별도로 읽었다.

package ownership mock의 제출 로그는 processCalls=0이며, 실제 설치/제거 시험이 아니다.

[제출 dependency summary](C:/LocalDev/rust/MDI_Cleaner/artifacts/audit2-dependencies/20260908-113141-410/summary.json)는 auditExit=0, vulnerability 0, unmaintained17/unsound3, DB commit `8a1eb4f933fb5821add5b4e98601ebd90b8b3538`, last-updated `2026-09-08T03:19:30+09:00`를 기록한다. lock SHA는 현재 Cargo.lock과 같다. collector/CI upload가 추가된 것은 확인했지만 원격 CI가 실행된 사실은 아니다.

### 6.3 정체성·보존 hash

| 항목 | SHA-256 |
| --- | --- |
| 기존 최종 감사보고서 2 | E77C23425BDFFBDC54A72C821C621A211385A57935ED4CBC3B1AF4CFB9CC3432 |
| 기존 봉인 manifest | b0b8c7e705fb7a78299e3ff86aee586a0cee7324a29019280af3674de46ff8fa |
| 현재 main.rs | F3C524ACDDCE487826C2C5CDD33281839EF2B0752B3B78DBB58F3C1470D2F3A8 |
| 현재 debug app | EE1B106666F2D4D6107357501B2B971EC681B668762B74C7986A940318346A62 |
| 제출 source-manifest.json | 3E3A92DF90D93FEF32E55A44D853AC39220B93AAD5755CA19E04572095156CE8 |
| 현재 Cargo.lock | 5FD400FA592C9985B941CB474A51642477427426C001824241D7C26C06B24F51 |
| 보존 Portable | 61BD1C54B0F68949180A0B06F0761ECE9D00229BC801542875EBB9F86EF97A04 |
| 보존 NSIS | 13773BA9E38B8E201F697DB59F1800A73BB1A4F3E9C65AEEF08800EF8BB3A91E |

## 7. Cross-pass / 반복 실패 판단

- 표준의 재감사 원칙대로 원인을 재분류했다. “unit PASS이면 전체 기능 PASS”도, “모든 실기를 반복하지 않았으므로 코드 수정 자체를 인정하지 않음”도 채택하지 않는다.
- FIN-F004는 namespace 안전 개선을 인정하되 새 전수 탐색 비용을 **Refactor**로 분리한다.
- FIN-F023/036은 disabled guard를 유지하면서 keyboard 후보 모델을 **Continue(국소 수정)**로 고친다.
- FIN-F020은 기존 설치 보존을 유지한 채 uninstall 결과 판정을 **Continue**한다.
- FIN-F003/C01/C04는 **Human Review Required + 경계 설계/실증**이다. 단순 전후 hash 비교 횟수를 늘려 해결됐다고 하지 않는다.
- FIN-F009/024는 새로 전체 모듈 재작성을 요구하지 않고 알려진 prepare/reject/remount/focus 케이스를 먼저 검증한다.
- 과거 소급 승인 만료·raw Path long-path 단정·ACK=terminal·neutral ARIA wrapper 오탐은 재도입하지 않는다.

## 8. Accepted Risks / 남은 범위

기존 AR-001 session grant 정책과 AR-002 고정 artifact에 한정된 final path rebinding 기록을 유지한다. 새 source/release 승인 없음.

C01 recycle-only, C02 새 release provenance/인간 승인, C03 전체 100k renderer/AT/입력, C04 parent reparse/harness, C05 late cancel/commit barrier는 여전히 미해결이다. C06 조기 self-target reject 개선과 C07 Shift+Delete UX 결정은 이전 분류를 유지한다. FIN-F032/033은 owner와 재검토 시점이 기록된 known issue이지 기술적 해결이 아니다.

## 9. Required Fixes / Re-audit Checklist

- [ ] R16-DBG-F001: namespace 충돌 안전성을 유지하면서 all-pairs 탐색 제거; 1k/10k/65k helper 작업량/elapsed/cancel 확인.
- [ ] R16-DBG-F002: disabled menu item 전후 Up/Down/초기 focus/wrap/Enter/Escape 확인.
- [ ] FIN-F020: non-zero uninstall + 깨끗한 잔여물 조건에서도 명시적 실패, no-install path의 기존 설치 보존 확인.
- [ ] FIN-F003/019 및 C01–C05를 별도 owner·검증 계획으로 유지. 필요한 실제 장치·설치·AT는 승인된 격리 환경에서 수행.
- [ ] FIN-F009 prepare reject/cancel reject/destroy/remount, FIN-F012 archive→Scan cancel/enum label, FIN-F023 action/outside-menu focus, FIN-F024 collapse/empty focus 검증.
- [ ] 새 release용 evidence에는 전체 build inputs와 실제 package payload hash chain을 포함. 기존 승인된 두 바이너리를 덮어쓰지 않음.
- [ ] 기존 테스트·collision guard·owner gate를 제거하거나 계약을 낮춰 결과를 통과시키지 않음.

## 10. Final Decision

**HOLD / Request changes.** 우선순위 수정은 상당 부분 근거가 있고 기존 Critical no-replace 원인 제거도 확인했다. 이번 새 회귀는 2건이며, FIN-F020에는 구체적인 미해결 실패 판정 경로가 남는다. 사용자가 이미 명시한 object pinning·package payload·실기 공백과 함께 전체 HOLD를 유지한다.

검증 수준은 “현재 Node 직접 PASS + 제출 Rust/build/E2E evidence의 hash와 내용 대조 + 변경 코드 review”다. 이번에 Rust·실제 GUI·물리·설치를 새로 실행했다고 하지 않는다. 코드 리뷰 스킬에 따라 외형상 테스트 성공보다 실제 consumer/실패 분기를 대조했고, 유효한 개선과 남은 문제를 구분했다.

## 11. Audit Integrity

기준 수집 시 Git cached+untracked(exclude-standard) 파일 219개의 SHA-256을 저장했다. 기존 dirty worktree를 작업 시작 상태로 간주한다. 최종 재대조에서 219개 변경·삭제 0, 추가 파일은 본 audit_report_16.md 1개뿐이었다. UTF-8 decode, 38개 원 finding 행, trailing whitespace 0을 확인했다. 기존 audit manifest/원문은 이 보고서에 포함하거나 다시 봉인하지 않았다. 이번에 build/GUI/installer/physical script를 실행하지 않았고 기존 산출물·캐시를 정리하지 않았다.

## 12. Coder Handoff

```text
C:\LocalDev\rust\MDI_Cleaner\docs\audit\audit_report_16.md를 먼저 읽고, 원 finding별 해소·잔여 판정과 R16-DBG-F001/F002를 실제 코드·프로젝트 문서에 대조한 뒤 필요한 수정을 수행하세요. 계약 변경이 필요하면 문서를 먼저 갱신하고, 수정 후 해당 실패 모드의 테스트와 재감사 증거를 기록하세요.
```
