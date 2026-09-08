# 변경 이력

## [Unreleased]

### Security
- 사용자 쓰기 가능 archive marker를 복구 삭제 권한으로 신뢰하지 않도록 자동 재귀 삭제를 폐기했다.
- verified delete를 batch 선검증에서 항목별 삭제 직전 이중 identity 검증으로 변경해 batch 사이 path 교체를 거부한다.
- 1차 멀티 감사의 데이터 보호 계약을 확정했다. exact duplicate는 전체 파일 hash와 identity로만 판정하고 보호 루트·stale verified delete를 backend에서 거부한다.
- session grant identity, nested reparse fail-closed, archive free-space/recovery, bounded atomic cache 및 dependency advisory 만료 정책을 추가했다.

### Changed
- Explorer 범위를 Core Required/Product-specific/Explicit Non-goal로 고정하고 앱 내 Undo, 실제 Share, RAR/7z/TAR, Home/This PC 자동 열거, 영구 삭제의 과대 표현을 제거한다.
- 파일 작업 conflict를 `jobId + conflictId`로 격리하고 안전한 overwrite가 구현되기 전 overwrite 선택을 제거한다.
- keyboard·selection·modal·tab·tree·progress 접근성 및 비동기 owner/run 수명 계약을 WAI-ARIA APG 기준으로 보강한다.
- release build와 Windows CI에 immutable install, locked build, 실제 Tauri 행동·성능·package smoke gate를 추가한다.

### Added
- 5·6차 감사의 인간 제품 결정에 따라 Rust OS picker 기반 external-drive session grant와 세션 접근 제거 UI를 추가했다.
- ScanView·FolderTree copy/move에 작업 ID별 진행·취소 overlay를 추가하고, 10만 항목 offscreen keyboard 회귀 테스트를 추가했다.
- CI에 release clippy `-D warnings` gate를 추가했다.
- 4차 감사 대응으로 좌우 패널의 반대 패널 복사·이동, 패널별 동시 진행 UI, 파일·갤러리·트리·스캔·컨텍스트 메뉴 키보드/ARIA 동작을 추가했다.
- 10만 파일 양방향 Tauri E2E와 10만×2 갤러리 브라우저 성능·접근성 하네스를 추가했다.
- 3차 감사 대응으로 scan/archive 취소 가능한 사전 열거, archive 150ms 이벤트 throttle, 압축 입력 예산 행동 테스트를 추가했다.
- 260자 초과 loopback UNC 통합 테스트, 실제 사용자 홈 reparse 거부 테스트, 양쪽 10만 갤러리 브라우저 harness를 추가했다.
- 메뉴바에 접근 가능한 5개 언어 선택기를 추가하고 전체 UI의 한국어 하드코딩 0건 게이트를 추가했다.
- 전체 디스크 WebView 잔여 위험을 인간 승인 대기로 추적하는 `docs/security/accepted_risks.md`를 추가했다.

### Fixed
- 16차 감사: ZIP namespace의 모든 기존 key 전수 순회를 부모 경로 인덱스로 대체하고, 비활성 메뉴 항목의 초기·방향키 focus를 건너뛰며 전체 비활성·닫기 focus 복원을 처리한다.
- package smoke와 release/CI consumer가 uninstall non-zero를 cleanup flags와 별도로 실패 판정한다. archive enumeration에 operation을 전달해 ScanView 재연결 시 extract 표시를 유지한다.
- 2차 통합 감사 대응: 모든 사용자 payload rename 확정에 no-replace를 적용하고 승인 root 이름 변경·이동을 거부한다. cross-volume 대상 소유권이 불명확한 오류에서 path-only rollback 삭제를 제거한다.
- ZIP marker payload 누락·경로 중복, 파일별 scan 실패 누락과 hash 중 취소, close admission/ACK deadline, archive Cancel 라우팅을 보강한다.
- UNC breadcrumb/Up, Icons Shift 이동, Scan Ctrl+C/X, Quick Access 진입, thumbnail dispose/대기열 상한과 일부 focus·locale·접근성 결함을 수정한다.
- package smoke 기존 설치 보존·고유 설치 root·payload hash fail-closed 검사와 dependency reverse-tree 증거 수집을 추가한다. 객체 pinning·새 package provenance·전체 실기 gate는 아직 HOLD이며 `docs/multi_audit/2/remediation_evidence.md`를 따른다.
- 14차 감사 대응으로 concurrent E2E의 각 tab-add 뒤 App lifecycle과 UIA count·ID·selected active의 10초 bounded convergence를 추가하고, 동일 binary 독립 3 batch × 3 session × 3 pass 무재시도 gate를 추가했다.
- physical no-replace 수정이 포함된 current source에서 Portable/NSIS를 재빌드하고 source/worktree·build·package·installed exe 해시, 정상/주입 실패 install/start/uninstall cleanup을 단일 release artifact로 보존한다.
- package smoke가 절대경로 입력을 프로젝트 root에 중복 결합하던 문제를 수정하고 portable/설치본 기동 상태와 크기·독립 해시를 기록한다.
- 13차 감사 대응으로 실제 FAT32 USB 동시 commit에서 두 job이 모두 성공하며 target을 교체하던 race를 `MoveFileExW(flags=0)` no-replace commit으로 수정했다.
- D: USB에서 external grant same-path identity 교체, simultaneous conflict, C:→D: physical cross-volume source-delete failure를 opt-in hardware gate로 검증했다.
- verified-delete final path rebinding 잔여 위험에 대해 방은호 개발책임자의 2026-08-31 명시적 인간 승인을 기록했다.
- 12차 감사 대응으로 tab close commit 후 최신 active tab 버튼에 focus를 복원하고, 연속 close에서는 최신 focus generation만 적용한다.
- mouse close-button, tab Delete, Ctrl+W, UIA Invoke 각각에서 App tab IDs·UIA TabItem IDs·SelectionItem·keyboard focus의 10초 bounded convergence gate를 추가했다.
- internal lifecycle ledger를 screen-reader live `role=status`에서 `aria-live=off` non-live automation group으로 분리했다.
- 11차 감사 대응으로 concurrent close E2E가 입력별 request/focus/accept/reserve/commit을 기록하고 session hydration 및 App commit ledger terminal을 기다리도록 변경했다.
- 동일 Tauri binary의 3 session×3 pass 안정성 gate와 Rust session-grant high-risk subset 100회 병렬 반복 gate를 CI에 추가했다.
- invalid session grant를 비노출 tombstone으로 유지해 unrelated IPC가 `SESSION_GRANT_IDENTITY_CHANGED` 오류 계약을 지우지 않도록 하고, Rust grant 테스트를 RAII global-state isolation과 poison 복구 guard로 격리했다.
- 10차 감사 대응으로 서로 다른 탭의 close transaction을 App-level FIFO와 동기 reservation으로 직렬화하고 최소 한 탭·유효 active tab 불변조건을 보장한다.
- delayed cancel 중 mouse ×, tab Delete, programmatic Invoke를 경쟁시키는 barrier unit/Tauri E2E를 추가하고 lifecycle 탐색을 정확 automation ID 기반으로 안정화했다.
- 9차 감사 대응으로 tab close를 cancel ack와 cancelled terminal 이후에만 detach하는 fail-closed transaction으로 변경했다.
- cancel reject/timeout은 `cancel_failed` snapshot과 탭을 유지하고 사용자 오류를 표시한다.
- lifecycle E2E는 run 시작부터 success/failure artifact를 기록하며 동일 binary 3회 PASS와 cancel failure non-zero를 검증한다.
- package smoke는 중간 실패에도 exact uninstaller cleanup과 failure artifact를 보장한다.
- 8차 감사 대응으로 job replay·cancel·terminal·error와 mouse/Ctrl+W/tab Delete close를 단일 lifecycle store로 통합했다.
- terminal snapshot을 64개/10분 TTL로 제한하고 closed owner·empty subscriber를 정리한다.
- Icons DnD, job remount, keyboard close cancellation을 체크인된 UI Automation E2E와 JSON artifact로 검증한다.
- package smoke가 exact 새 registry/version, 설치 exe version·size·hash, uninstall 후 registry·directory 부재를 assertion한다.
- Icons/Gallery 전체 surface에서 drop을 받으며 검색 결과 drag는 현재 `sourceFiles`에서 원본을 수집한다.
- 빈 파일·디렉터리 staging rename 및 cross-volume 원본 삭제 직전에 취소를 다시 확인한다.
- Preview와 직접 IPC를 포함한 thumbnail decode를 frontend/backend 각각 최대 4개로 제한한다.
- view 재마운트 시 실행 중 pane job을 registry에서 복구해 진행·취소 UI를 다시 연결하고 완료 job의 stale conflict를 제거한다.
- 부분 성공·취소된 move에서 완료된 원본만 cut 클립보드와 ScanView 결과에서 제거하고, 실패·skip·원본 삭제 실패 항목은 재시도할 수 있도록 보존한다.
- 검색 진행 listener가 unmount 전에 등록 promise를 끝내지 못해도 늦게 resolve되는 즉시 해제하도록 수명주기를 통일했다.
- 실제 Share를 암시하던 중복 `share_file_windows` IPC를 제거하고 검증된 포함 폴더를 여는 `open_in_explorer` 하나로 권한을 축소했다.
- README 다섯 언어와 구현 요약의 부분 hash·jwalk·Share·테스트 상태 drift를 전체 스트리밍 hash와 no-follow 순회 계약으로 교정했다.
- 스캔 결과, conflict payload, archive enumeration을 포함한 모든 WebView 절대 경로 응답을 공통 DOS/UNC serializer로 통일했다.
- FilePane·Gallery 가상 목록이 렌더 범위 밖 logical index를 scroll/render한 뒤 focus하도록 수정했다.
- 저장된 탭 경로와 탐색 이력을 현재 session grant로 재검증하고 scope 밖 항목을 복원하지 않도록 수정했다.
- Ctrl 단축키의 대소문자 입력 차이를 정규화했다.
- release 전용 `unused_mut`·`useless_vec` clippy 실패를 제거했다.
- copy/move 취소와 진행 이벤트를 `jobId`별로 격리하고, 사전 용량 열거부터 지정 작업만 취소하도록 수정했다.
- archive 사전 열거 이벤트를 진행 UI가 소비하고 비동기 listener가 unmount 뒤 등록돼도 즉시 해제하도록 수정했다.
- Windows canonical `\\?\` 경로를 WebView에 재노출해 정상 폴더가 빈 폴더로 보이던 문제와 Home 상위 경로가 UI에 먼저 확정되던 문제를 수정했다.
- main WebView 파일 권한을 release `%USERPROFILE%` scope로 축소하고 드라이브 루트 노출을 제거해 AR-001을 기술적으로 완화했다.
- UNC extended path를 Windows 공식 `\\?\UNC\server\share` 형식으로 변환한다.
- 검색·복사·압축 재귀 child의 파일·디렉터리 symlink/reparse를 모두 거부한다.
- backend 텍스트 미리보기가 10MiB 초과 파일을 `FILE_TOO_LARGE`로 거부한다.
- `anyhow`를 RustSec 패치 버전 `1.0.103`으로 갱신했다.
- 전체 Rust 소스에 rustfmt를 적용하고 CI에 fmt 및 npm audit gate를 추가했다.

### Changed
- Phase 4E 완료 범위를 가상 갤러리와 버전 썸네일 캐시로 정렬하고 유사도 갤러리 연동·독립 thumbnail 취소를 Phase 4E.2로 이관했다.

### Added
- 2차 감사 회귀 게이트로 Node 내장 테스트 6건, Rust 테스트 6건, Windows GitHub Actions 품질 워크플로를 추가했다.
- 압축·해제에 `jobId`, `archive-progress`, `cancel_archive_job`, 64KiB 취소 확인, ZIP 자원 예산을 추가했다.
- 10만 항목 아이콘 보기의 가상 범위 계산과 최대 4개 썸네일 요청 대기열을 추가했다.

### Changed
- 스캔, 검색, 재귀 속성, 텍스트 미리보기, 썸네일을 blocking worker 경계로 이동했다.
- 썸네일을 PNG로 통일하고 캐시 키에 정규 경로, 파일 크기, 나노초 수정 시각, dimensions, 인코더 버전을 포함했다.
- npm Tauri API/CLI를 Rust `tauri 2.10.2`와 호환되는 `2.10.1`로 고정하고, advisory 대응으로 프런트 잠금 파일과 Rust transitive 의존성을 갱신했다.
- Portable 산출물을 WebView2 Runtime 전제의 raw 실행 파일로 정의하고 빌드 스크립트의 portable 경로를 `--no-bundle`로 정렬했다.

### Fixed
- 파일 복사가 같은 디렉터리의 staging 파일을 성공 후 확정하도록 바꿔 읽기·쓰기·취소 실패 시 부분 대상을 남기지 않는다.
- 압축 해제 결과를 ZIP 파일명 단일 폴더로 staging하고 한 번의 rename으로 확정해 다중 최상위 항목의 부분 커밋을 제거했다.
- 디렉터리 재귀 작업은 symlink와 Windows reparse point를 따라가지 않도록 변경했다.
- 디렉터리 복사·타 볼륨 이동 fallback을 staging 디렉터리에서 완료한 뒤 확정하도록 변경했다.
- 검색 실행 상태를 탭·패널 세션에 보존하고 탭 닫기 시 검색을 취소·정리한다.
- 미리보기 generation ID로 늦은 파일 A 응답이 현재 파일 B를 덮어쓰는 race를 차단했다.
- Phase 4 리본·검색·미리보기·갤러리의 주요 사용자 문자열을 5개 언어 사전에 동기화하고 아이콘 버튼의 접근 가능한 이름을 보완했다.
- `cargo clippy --all-targets -- -D warnings`의 14개 경고를 해결했다.
- 최신 npm advisory 8건과 RustSec 취약점 3건을 잠금 파일 갱신으로 제거했다.

### Fixed
- 감사 리포트 `IMP-F001` 대응: Tauri `allow-custom-commands` permission에 `validate_path`, 고급 검색, 미리보기, 압축·해제, Windows 공유 관련 누락 명령 8개를 추가하여 main WebView의 IPC 권한 매핑을 보완했다. 실제 WebView smoke/E2E 검증은 별도 하네스 추가 후 수행한다.
- 감사 리포트 대응: 폴더 자기 하위 복사·이동을 차단하고, 기존 대상을 삭제하는 덮어쓰기를 원자적 교체 구현 전 비활성화해 데이터 손실을 방지했다.
- 감사 리포트 대응: 검색 대상 필터, 취소 후 늦은 응답, 결과 탭의 오래된 경로, 탭 간 검색 상태 누수, 썸네일 크기별 캐시를 보정했다. 실제 파일 복원이 없는 삭제 Undo는 비활성화했다.
- 감사 리포트 `SEC-F001` 대응: 전역 Tauri API 대신 모듈 API를 사용하고, CSP를 활성화했으며, 전체 asset protocol scope와 상시 devtools feature를 제거했다.
- 압축은 기존 ZIP을 덮어쓰지 않고 임시 파일에 스트리밍으로 작성한 뒤 성공 시에만 확정하도록 변경해 실패 시 부분 ZIP을 제거한다.
- 압축 해제는 격리 임시 폴더에서 완료한 뒤 충돌 없는 결과만 확정해, 손상 ZIP 또는 쓰기 오류 시 대상 폴더에 부분 결과가 남지 않도록 변경했다.
- 폴더를 선택한 ZIP 압축은 최상위 폴더명을 보존해 재귀적으로 포함하도록 변경했다.
- 전역 취소 플래그가 동시 파일 작업을 교차 중단시키지 않도록, 작업 ID 기반 취소 계약 구현 전에는 파일 작업 취소 UI를 비활성화했다.
- 탭별 고급 검색 세션을 메모리에 보존·복원하고, 실행 경로가 없는 메뉴·Pattern 버튼은 비활성화했다. “Windows 공유”는 실제 효과에 맞춰 “탐색기에서 표시”로 정정했다.
- 자기 하위 복사·이동 차단 회귀 테스트를 추가하고, 미사용 Rust import·매개변수·호환 래퍼를 정리해 빌드 경고를 제거했다.

## [2.1.0-alpha.7] - Phase 4D~4F 구현 완료

### Added
- Phase 4D (Details/Preview Pane) 구현: 우측 미리보기 패널 컴포넌트(`PreviewPane.svelte`) 작성, 이미지/텍스트(최대 10MB 크기 제한) 미리보기 지원 및 다중 선택 시 Details pane 정보 표시.
- Phase 4E (Image Gallery & Thumbnail Cache) 구현: 격자형 큰 아이콘 보기 모드(`GalleryView.svelte`) 구현, Rust 백엔드 이미지 썸네일 생성 및 로컬 캐싱 API(`get_thumbnail`) 구현.
- Phase 4F (Archive & Share) 구현: 비동기 압축/해제 및 Windows Share API (`compress_files`, `extract_zip`, `share_file_windows`) 구현 및 컨텍스트 메뉴에 ZIP 압축/해제/공유 연동.

### Fixed
- 보안 감사 지적 사항 반영: `src/lib/utils.js` 내 `escHtml` 함수에서 innerHTML을 제거하고 안전한 문자열 치환 방식으로 변경하여 잠재적 XSS 위험 차단 및 보안 진단 통과.

### Changed
- 버전 번호를 `2.1.0-alpha.7`로 업데이트.

## [2.1.0-alpha.6] - Phase 4C 고급 검색 및 결과 탭

### Added

Phase 4C 구현으로 패널 현재 경로 기준 고급 검색 패널, 하위 폴더 포함, 대소문자 구분, 파일·폴더 필터, 최대 결과 제한, 진행률 표시, 검색 취소, 검색 결과 탭을 추가했다. Rust 백엔드에는 `search_files`와 `cancel_search` 명령을 추가했고, 검색 취소 상태는 검색 ID별로 격리했다.

### Changed

검색 세션 식별자는 `tabId + side + searchId` 구조로 관리되어 MDI 탭과 좌우 패널 간 결과·진행률·취소 신호가 섞이지 않는다. 버전 파일은 `2.1.0-alpha.6`으로 동기화했다.

<!-- PHASE4C_IMPLEMENTED_V2_1_0_ALPHA_6 -->

## [Unreleased] - Phase 4 문서 우선 로드맵 확정

### Added

Windows 11 파일 탐색기의 핵심 사용자 경험을 `MDI_Cleaner`의 이중 패널, MDI 탭, 유사도 분석 워크플로에 맞게 선별 이식하기 위한 **Phase 4A~4F 문서 우선 로드맵**을 확정했다. 이번 변경은 코드 구현이 아니라 전역 룰에 따른 선행 문서화이며, `spec.md`, `designs.md`, `IMPLEMENTATION_SUMMARY.md`, `DESIGN_DECISIONS.md`, `audit_roadmap.md`, `BUILD_GUIDE.md`, `LESSONS_LEARNED.md`, `README.md`와 동기화되어야 한다.

| 단계 | 확정 범위 | 분류 |
|---|---|---|
| Phase 4A | 보기 모드, 숨김 항목 표시, 확장자 표시, 항목 체크박스 | 최우선 구현 후보 |
| Phase 4B | Breadcrumb 주소바, Quick access/즐겨찾기, 탭 세션 복원 | 탐색 생산성 강화 |
| Phase 4C | 고급 검색, 필터, 결과 탭 | 대량 파일 정리 강화 |
| Phase 4D | Details pane, Preview pane | 선택 판단 속도 개선 |
| Phase 4E | 이미지 갤러리, 썸네일 캐시, 유사도 결과 연동 | 이미지 정리 특화 |
| Phase 4F | 압축/해제, 선택적 Windows Share | 후순위 보관·공유 확장 |

### Changed

Phase 4의 직접 구현 대상에서 OneDrive, Microsoft 365, Entra ID, Android 기기 공유, Windows Shell 컨텍스트 메뉴 완전 호환을 제외하는 비목표를 명시했다. 이 결정은 계정, 권한, Shell 확장, 외부 디바이스 의존성을 낮추고 로컬 파일 정리 도구의 안정성을 우선하기 위한 것이다.

## [Unreleased] - 2026-06-06

### 수정
- **Phase 3A 탭별 유사도 분석 세션 격리 구현**: `App.svelte`의 전역 `scanSide/scanPath` 스캔 상태를 제거하고 각 탭의 `leftScan/rightScan` 세션으로 이전하여, 왼쪽 또는 오른쪽 결과 화면이 열린 상태에서도 새 탭 선택과 탭별 분석 화면이 독립적으로 동작하도록 수정.
- **scanId 기반 진행률·취소 분리**: `ScanView.svelte`, `main.rs`, `scanner.rs`, `similarity.rs`, `model.rs`에 `scanId/tabId/side` 계약을 반영하여 진행률 이벤트와 Stage 2 그룹핑 취소가 다른 탭의 스캔 세션을 오염시키지 않도록 수정.
- **스캔 오버레이 클릭 차단 범위 보정**: `TabGroup.svelte` 패널을 오버레이 기준 컨테이너로 고정하고 `ScanView` 진행률 오버레이가 패널 내부에만 표시되도록 정리하여 탭 바 클릭 차단 재발 가능성을 낮춤.

### 검증
- **프런트엔드 빌드 통과**: `npm.cmd run build`로 Svelte 5/Vite 프로덕션 빌드 성공을 확인.
- **Phase 3A 정적 계약 검증 통과**: 탭별 `leftScan/rightScan`, `scanId` 이벤트 필터, 세션 단위 취소, Rust `ScanResult` 직렬화 계약을 정적 검증 스크립트로 확인.
- **Rust 빌드 검증 제한**: 현재 연결된 Windows 개발 환경에 `cargo`가 없어 `cargo check`는 실행하지 못했으며, Rust 도구체인 설치 후 추가 검증이 필요.

### 문서
- **탭별 유사도 분석 세션 격리 설계 확정**: `spec.md`, `designs.md`, `IMPLEMENTATION_SUMMARY.md`, `DESIGN_DECISIONS.md`, `audit_roadmap.md`, `BUILD_GUIDE.md`, `LESSONS_LEARNED.md`, `README.md`에 Phase 3A 해결책과 검증 기준을 먼저 반영.
- **전역 스캔 상태 폐기 로드맵 명시**: 기존 `scanSide/scanPath` 루트 전역 상태를 제거하고 `TabState.leftScan/rightScan` 및 `scanId` 기반 이벤트 필터링으로 전환하는 구현 순서를 확정.
- **Major Phase Gate 추가**: 새 탭 클릭 불능처럼 보이는 현상을 Phase 3A Major 정합성 게이트로 승격하고, 통과 전 Phase 4로 넘어가지 않도록 감사 로드맵을 갱신.

# 변경 로그

## [2.0.0-alpha.3] - 2026-02-18

### 추가
- **ScanView.svelte**: v1.1.0 유사도 스캔 기능을 Svelte 5 컴포넌트로 완전 이식
  - 그룹핑 뷰: 유사도 점수 배지(고/중/저), 그룹 접기/펼치기, 파일 체크박스 선택
  - 프로그레스 오버레이: 2단계(해싱→그룹핑) 진행률, 속도, ETA, 경과시간 실시간 표시
  - 자동 선택: 최신 날짜 + 최대 크기 파일 보존, 나머지 자동 체크
  - 필터/정렬: 파일 유형(image/video/audio/document/archive), 크기, 유사도순/절약량순/파일수순/이름순
  - Undo: 삭제 작업 되돌리기 스택
  - 절약 용량 표시: 선택된 파일 용량 합산
  - 키보드 단축키: Ctrl+A(전체선택), Delete(삭제), Ctrl+Z(Undo), Escape(선택해제)
- **Ribbon Scan 버튼 연결**: 📊 Scan 클릭 → 활성 패널 경로로 ScanView 실행
- **App.svelte 전역 스캔 상태**: `window.__mdi_startScan` 전역 함수로 어디서든 스캔 실행 가능
- **컨텍스트 메뉴 유사도 스캔**: 폴더 트리 / 파일 패널에서 폴더 우클릭 → "📊 유사도 스캔" 항목으로 스캔 트리거 가능
- **스캔 경로 우선순위**: 1순위 컨텍스트 메뉴 클릭 폴더, 2순위 활성 패널 현재 경로
- **가상 스크롤 (FilePane)**: 10만+ 파일도 버벅임 없이 표시. ROW_H(28px) 기반 계산, ±10행 오버스캔 버퍼, ResizeObserver 뷰포트 추적, 경로 변경 시 스크롤 초기화
- **반대쪽 패널 자동 새로고침**: ScanView에서 복사/이동 완료 후 `mdi-pane-refresh` 이벤트 발행 → 해당 패널 자동 리로드
- **드래그 & 드롭**: 커스텀 마우스 기반 DnD (Tauri WebView2 호환). Ctrl=복사, 기본=이동.
  - FilePane: 파일 행 드래그 → 반대쪽 패널 드롭, 드롭존 하이라이트(파선/색상)
  - FolderTree: 트리 노드에 드롭 지원, 노드 하이라이트
  - 드롭 후 양쪽 패널 자동 새로고침 (50ms 대기 + 대소문자 무관 경로 비교)
  - 프로그레스 오버레이 표시
- **전역 타입 선언 (global.d.ts)**: `__mdi_toast`, `__mdi_clipboard`, `__mdi_dragging` 등 Window 확장 타입 정의로 TypeScript 린트 에러 일괄 해결

### 변경
- `audit_roadmap.md` 10단계 완료 처리, 11단계 유사도 스캔 통합 항목 체크
- **ScanView 닫기 버튼**: `✕` 아이콘 → `📂 파일뷰로 돌아가기` 텍스트 버튼으로 변경 (직관성 향상)

### 수정
- **스캔 취소 후 재시작 버그**: `$effect`에서 `scanPath && files.length === 0 && !isScanning` 조건이 취소 후 재충족되어 스캔이 무한 반복되던 문제 → `scanAttempted` 플래그로 1회만 자동 시작

## [2.0.0-alpha.2] - 2026-02-18

### 추가
- **파일 충돌 해결 다이얼로그 (ConflictDialog)**: 복사/이동 시 동일명 파일 존재 시 사용자에게 선택지 제공 (🔄 덮어쓰기, 📝 이름 변경, ⏭ 건너뛰기, ⛔ 취소)
- **"모두 적용" 체크박스**: 복수 파일 충돌 시 남은 항목에 동일 선택 일괄 적용 (overwrite_all/rename_all/skip_all)
- **이벤트 기반 취소 이중 경로**: `emit("cancel-file-op")` 이벤트 + `cmd("cancel_file_op")` 커맨드 병행 — IPC 큐 대기 문제 해결
- **`ask_conflict_resolution()` Rust 헬퍼**: mpsc 채널로 spawn_blocking thread ↔ 프론트엔드 이벤트 동기화
- **`cancel_file_op` ACL 등록**: Tauri v2 permissions에 누락된 커맨드 추가

### 수정
- **취소 버튼 미작동 버그**: `cancel_file_op`이 ACL 허용 목록에 누락되어 프론트엔드 invoke가 차단되던 문제 해결
- **충돌 시 자동 이름변경 버그**: `auto_rename` 하드코딩 → 사용자 선택 다이얼로그로 교체
- **ConflictDialog 중복 인스턴스**: FilePane당 1개씩 생기던 문제 → App.svelte 싱글턴으로 이전

## [2.0.0-alpha] - 2026-02-18

### 추가
- **Vite + Svelte 5 프론트엔드 전환**: Vanilla JS에서 Svelte 5 Runes 기반 컴포넌트 아키텍처로 전면 재작성
- **Commander 스타일 듀얼 패널 UI**: 좌/우 독립 파일 패널, 리사이징, 탭 관리 (추가/닫기)
- **폴더 트리 사이드바**: 시스템 경로(Home/Desktop/Documents/Downloads) + 드라이브 목록, 비동기 하위 디렉토리 로드
- **파일 목록 패널**: 정렬 가능 컬럼(이름/크기/날짜/종류), Ctrl+클릭 다중 선택, 폴더 더블클릭 진입
- **주소바 네비게이션**: 뒤로/앞으로/위로 히스토리, 경로 직접 편집
- **패널별 검색 필터**: 실시간 파일명 필터링
- **리본 툴바**: File Ops / Analysis / View 그룹 구성 + 실제 파일 작업 함수 연동
- **상단 메뉴바**: File / Edit / View / Tools / Help
- **글로벌 상태바**: 활성 패널, 경로, 캐시 상태 표시
- **토스트 알림 시스템**: 컴포넌트화, 전역 `window.__mdi_toast` 접근
- **우클릭 컨텍스트 메뉴**: 전역 `window.__mdi_ctxmenu` 접근
- **관리자 권한 폴더 접근 시 토스트 알림**: 🔒 아이콘으로 권한 부족 안내
- **`list_directory` Rust 커맨드**: 파일/폴더 메타데이터(이름, 크기, 수정일, 유형) 반환
- **5개 국어 i18n store**: Svelte 5 reactive store, 파일 관리자 관련 신규 키 80+ 추가
- **파일 작업 5개 Rust 커맨드**: copy_files, move_files, rename_item, create_directory, delete_items
- **전역 클립보드 (window.__mdi_clipboard)**: 좌/우 패널 간 복사-붙여넣기 지원
- **인라인 이름변경 (F2)**: 파일 행에서 직접 편집, ESC로 취소 가능
- **새 폴더 생성 (Ctrl+N)**: 인라인 행으로 즉시 생성
- **삭제 확인 다이얼로그 (ConfirmDialog)**: 파괴적 작업 전 사용자 승인 필수
- **마우스 사이드 버튼**: button 3/4로 뒤로/앞으로 탐색
- **트리→패널 실시간 동기화**: 파일 변경 시 트리 캐시 자동 무효화
- **트리 컨텍스트 메뉴**: 복사/붙여넣기/삭제/새폴더/새로고침
- **마우스 드래그 대량 선택**: 파일 행 위에서 마우스 드래그로 범위 선택
- **Shift+클릭 범위 선택**: 앵커 기반 — 시작점 클릭 후 Shift+끝점 클릭으로 범위 갱신
- **파일/폴더 속성 다이얼로그**: 우클릭 → 속성에서 이름, 종류, 크기, 파일/폴더 수, 생성일/수정일/접근일, 읽기전용 표시
- **`get_item_properties` Rust 커맨드**: 디렉토리 재귀 카운팅 (파일 수, 폴더 수, 총 크기), 단일 파일 메타데이터 반환
- **이름변경 자동 포커스**: F2 시 입력창에 즉시 포커스 + 확장자 앞까지 자동 선택 (Windows 탐색기 동일 동작)
- **트리 컨텍스트 메뉴 속성**: FolderTree에서도 폴더 속성 조회 가능
- **속성 조회 실시간 프로그레스**: 대용량 폴더 스캔 시 무한 프로그레스 바 + 파일/폴더/크기 실시간 카운터 표시 (Tauri 이벤트 스트리밍)
- **파일 복사/이동 실시간 프로그레스**: 확정적 프로그레스 바(%) + 현재 파일명 + 누적 바이트 표시 (`FileOpProgress.svelte` + `file-op-progress` Tauri 이벤트)

### 수정
- **붙여넣기 안 됨 버그**: 클립보드를 패널별 $state → window 전역으로 변경하여 패널 간 공유
- **이름변경 ESC 불일치**: renameCancelled 플래그로 blur 이벤트에서 불필요한 커밋 방지
- **원본 이름 동일 시 불필요한 API 호출 방지**: rename 시 원래 이름과 같으면 무시
- **트리뷰 갱신 안 됨 버그**: 파일 작업 후 CustomEvent로 FolderTree 캐시 무효화
- **리본 버튼 패닉(크래시)**: ConfirmDialog 동적 import → 정적 import 전환 + 리본 fileOp에 try-catch 안전가드 추가
- **Shift+클릭 기존 동작 오류**: 앵커 없이 단순 추가만 하던 로직 → 범위 선택 알고리즘으로 교체
- **이름변경 시 포커스 안 됨**: Svelte 액션(use:autoFocusSelect)으로 즉시 포커스 확보

### 변경 (Breaking)
- **프론트엔드 전면 전환**: Vanilla JS → Vite + Svelte 5
- **빌드 시스템**: Tauri가 Vite dev 서버를 자동 실행 (`beforeDevCommand: npm run dev`)
- **프론트엔드 출력**: `dist/` 디렉토리 (기존 `src/ui/` 직접 참조 방식에서 변경)
- **기존 UI 백업**: `src/ui_v1_backup/`에 보존

### 기술 노트
- Svelte 5에서 `$derived` + `bind:` 체인의 반응성 끊김 이슈 발견 → 읽기 전용 prop + `onNavigate` 콜백 패턴으로 해결
- Tauri v2 ACL: 새 커맨드 추가 시 `permissions/allow-custom-commands.json`에 등록 필수
- 마우스 사이드 버튼: `onmouseup` 이벤트의 `button === 3`(뒤로), `button === 4`(앞으로) 사용
- 트리⇔패널 동기화: `window.dispatchEvent(new CustomEvent('mdi-tree-refresh'))` 패턴 채택

## [1.1.0] - 2026-02-13

### 추가
- **zstd + bincode 캐시 시스템**: 스캔 결과를 zstd 압축 + bincode 직렬화로 캐싱. 동일 폴더 재스캔 시 변경된 파일만 해싱하여 **10~30배 속도 향상**
- **캐시 무효화**: 파일 수정 시각 + 크기(modified_time + size_bytes)로 변경 감지, 불일치 시 자동 재해싱
- **캐시 안전 폴백**: 캐시 파일이 없거나 손상 시 자동으로 Full Scan 수행
- **캐시 버전 관리**: 포맷 변경 시 구버전 캐시 자동 무효화

### 고침
- **체크박스 선택 안정성**: 파일 행 클릭, 드래그, 우클릭 시 기존 선택이 풀리는 치명적 버그 수정
  - 드래그 핸들러에서 체크박스/라벨 영역 제외 (마우스 미세 흔들림으로 인한 clear 차단)
  - 드래그 중 `selectedIds.clear()` 제거 — 기존 선택에 추가만
  - 우클릭 시 `selectedIds.clear()` 제거 — 기존 선택 유지
  - 일반 클릭을 토글 방식으로 변경 — clear 없이 개별 토글만
- **명시적 선택 해제만 허용**: `selectedIds.clear()`는 새 스캔 / 자동선택 / 전체선택 해제 / 삭제 완료 / Escape 키에서만 호출

### 변경
- **의존성 추가**: `zstd = "0.13"`, `bincode = "1.3"` (빌드 크기 ~200KB 증가)
- **`FileEntry`에 `Deserialize` 추가**: 캐시 역직렬화 지원
- **캐시 파일 위치**: `%APPDATA%/mdi-cleaner/cache/{경로해시}.mdc.zst`

## [1.0.0] - 2026-02-13

### 변경 (Breaking)
- **프론트엔드 전면 재작성**: index.html, styles.css, app.js를 완전히 새로 작성
- **2패널 레이아웃**: 기존 3패널에서 좌측(폴더 트리) + 우측(스캔 결과) 2패널 구조로 단순화
- **기본 언어 변경**: 시스템 언어 감지 → English 기본값으로 변경

### 추가
- **Settings 모달**: 기어(⚙) 아이콘 클릭 시 설정 모달 오픈, 다국어 선택 지원
- **토스트 노티피케이션**: 삭제/스캔 완료/에러 시 우하단 자동 알림 (성공 3초, 에러 5초)
- **확인 다이얼로그**: 파일 삭제 전 확인 팝업 ("N개 파일을 휴지통으로 이동합니까?")
- **탐색기 스타일 선택**: Click, Ctrl+Click, Shift+Click, 드래그 선택, 체크박스 모두 지원
- **Undo 기능**: 삭제된 파일 목록을 스택에 보관, Undo 시 UI 복원
- **관리자 권한 감지**: 삭제 시 PermissionDenied 에러 감지, 관리자 실행 안내 토스트
- **open_in_explorer 커맨드**: 탐색기에서 폴더/파일 열기 백엔드 커맨드 추가
- **키보드 단축키**: Ctrl+A(전체 선택), Delete(삭제), Ctrl+Z(Undo), Escape(해제), F5(재스캔)
- **가상 스크롤**: 10만 개 이상 파일도 버벅임 없이 렌더링

### 개선
- **CSS 디자인 시스템**: GitHub Dark 스타일 프리미엄 다크 테마, CSS 변수 토큰 기반
- **app.js 모듈화**: 17개 섹션으로 논리적 구분 (기존 2,293줄 단일 파일 → 구조화)
- **파일 행 최적화**: 이름/크기/날짜만 표시하여 가독성 향상

## [0.2.0] - 2026-02-13

### 추가
- **ZIP 파일 내용 보기**: ZIP, JAR, WAR, EAR, APK, AAR 파일 선택 시 우측 패널에 내부 파일 목록 표시 (파일명, 크기, 수정일, 총 파일 수, 압축 해제 시 크기)
- **컨텍스트 메뉴**: 트리 뷰에서 우클릭 시 메뉴 표시 (상세 분석, 탐색기에서 열기, 경로 복사)
- **스캔 취소 기능**: 스캔 진행 중 취소 버튼으로 중단 가능
- **검색 기능**: 파일명 기반 실시간 검색 지원

### 변경
- **스캐너 병렬 처리**: `rayon` 크레이트를 활용한 병렬 스캔으로 성능 대폭 향상 (기존 ~20파일/초 → 수천 파일/초)
- **Progress 배치 업데이트**: 100개 단위 배치로 UI 업데이트 빈도 최적화하여 오버헤드 감소
- **Keep 버튼 동작 개선**: 선택된 파일을 제외한 나머지를 삭제하는 방식으로 명확화

### 고침
- **불필요한 버튼 제거**: Retry Scan, Load Last, Import Scan 등 사용하지 않는 버튼 제거
- **Progress 표시 개선**: 스캔 진행 중 오버레이로 진행률 표시

## [0.1.7] - 2026-02-12

### 고침
- **UI 가시성 및 대비 개선**: `styles.css`의 `--text-soft` 색상을 `#a7b0c0`에서 `#d0d8e6`으로 변경하여 WCAG 2.1 대비율 4.5:1 이상(4.7:1) 확보.
- **액션 버튼 활성화 버그 수정**: 파일 선택, 전체 선택, 드래그 선택 및 삭제/복구 작업 후 `Delete`, `Keep`, `Undo` 버튼의 활성 상태가 즉시 갱신되지 않던 문제 해결.
- **이벤트 핸들러 동기화**: 모든 선택 관련 이벤트(`click`, `change`, `mousedown`, `mousemove`)에 `updateActionButtons()` 호출을 추가하여 상태 일관성 유지.

## [0.1.6] - 2026-02-12

### 고침
- **Tauri v2 권한 시스템 최적화**: 커스텀 명령어 권한 설정을 `allow-custom-commands.json`으로 구조화하고 `capabilities/main.json`과 동기화하여 빌드 오류 완벽 해결.
- **빌드 스크립트 로직 수정**: `build.ps1` 내 변수 정의 순서 오류를 수정하고, 빌드 시작 전 기존 바이너리 삭제 로직을 강화하여 빌드 신뢰성 확보.
- **D3D Protocol 준수**: 모든 문서와 소스코드 간의 정합성을 검증하고 다국어 지원 및 주석 규칙을 재점검함.

## [0.1.5] - 2026-02-12

### 고침
- **트리 렌더링 및 Tauri 인터페이스 복구**: Tauri v2 환경에서 `window.__TAURI__` 인터페이스 접근 방식을 최신 규격으로 수정하여 "Tauri interface not available" 오류 해결
- **명령어 권한(ACL) 수정**: `capabilities/main.json`에 커스텀 명령어 권한(`custom-commands`)을 추가하여 트리 루트 로드 및 하위 디렉토리 탐색 기능 복구
- **트리 및 스캔 로그 강화**: 트리 루트 및 하위 디렉토리 로드 시 상세 로깅과 오류 캡처를 추가하여 문제 진단 능력 향상
- **비동기 예외 처리**: 백엔드 스캔 및 트리 로드 시 발생할 수 있는 예외에 대한 `try-catch` 블록을 강화하여 앱 안정성 확보

## [0.1.4] - 2026-02-11

### 고침
- **빌드 스크립트 안정성 및 호환성 강화**: PowerShell 5 환경에서의 인코딩 문제와 구문 오류를 해결하기 위해 `build.ps1`을 재작성함
- **빌드 스크립트 권한 오류 해결**: `build.ps1` 실행 시 출력 디렉토리의 파일이 사용 중일 경우 발생하는 `PermissionDenied` 오류 수정
- **자동 프로세스 종료**: 빌드 시작 전 실행 중인 앱 인스턴스(`MDI_Cleaner_Portable` 등)를 자동으로 감지하고 종료하여 파일 잠금 해제
- **클린업 로직 강화**: 출력 디렉토리 청소 시 개별 파일 단위로 예외 처리를 추가하여 빌드 중단 방지

## [0.1.3] - 2026-02-11

### 고침
- **하얀 화면(White Screen) 버그 해결**: `app.js` 초기화 시 DOM 요소 미정합으로 인한 런타임 에러 수정
- **초기화 안전성 강화**: 모든 프론트엔드 로직을 `DOMContentLoaded` 이벤트 이후에 실행되도록 구조 개선
- **방어적 코딩 적용**: UI 요소 접근 시 `null` 체크를 강화하여 특정 요소가 누락되어도 전체 앱이 중단되지 않도록 수정
- **ID 정합성 확보**: `index.html`과 `app.js` 간의 누락된 ID(`status-rendered`, `status-cpu` 등) 동기화
- **검은 터미널 창 노출 수정**: Windows 환경에서 앱 실행 시 백그라운드에 콘솔 창이 나타나는 현상 제거 (`windows_subsystem` 속성 추가)

## [0.1.2] - 2026-02-11

### 추가
- **실제 파일 시스템 연동**: Tauri v2 기반의 실제 디렉토리 스캔 및 파일 정보 수집 기능 구현
- **확장 가능한 폴더 트리**: 백엔드와 연동되어 하위 디렉토리를 실시간으로 탐색할 수 있는 트리 UI 구현
- **안전한 삭제**: `trash` 크레이트를 사용하여 파일을 영구 삭제 대신 윈도우 휴지통으로 이동하도록 개선

### 고침
- **빌드 오류 수정**: Tauri v2 ACL(Access Control List) 설정에서 존재하지 않는 권한(`core:dialog:default` 등)을 제거하여 NSIS 빌드 실패 문제 해결
- **비동기 스캔**: `scan_path` 명령어를 `async`로 전환하여 대용량 스캔 시 메인 스레드 블로킹 방지
- **UI 정리**: 개발 및 테스트용 버튼(대용량 생성, CPU 테스트) 및 디버깅 상태 지표 제거
- **Tauri 설정 최적화**: v2 규격에 맞는 권한 설정(Capabilities) 및 윈도우 구성 수정

## [0.1.1] - 2026-02-11

### 추가
- 스캔 속도/ETA 안정화(EMA)와 처리량 스파크라인 표시
- 상태바 성능 지표 확장(렌더 시간, CPU 테스트, 삭제 실패 카운트)
- 스캔 결과 JSON 불러오기와 UI 적용 경로 정리
- Tauri v2 Windows 빌드 최적화 및 NSIS 설치 프로그램 생성 지원
- Rust 정적 CRT 링크(`crt-static`) 설정을 통한 단일 EXE 포터블 빌드 구현

### 변경
- UI 프로토타입과 Tauri 브릿지 진행 상황을 문서에 반영
- `build.ps1` 스크립트 고도화: 설치형(NSIS)과 별도로 단일 EXE 포터블 파일 추출 로직 추가
- 불필요한 NSIS Hooks(`hooks.nsh`) 제거 및 순수 단일 실행 파일 방식으로 전환

## [0.1.0-beta] - 2026-02-10

### 추가
- 초기 문서 세트 생성(README, CHANGELOG, BUILD_GUIDE, IMPLEMENTATION_SUMMARY, DESIGN_DECISIONS, audit_roadmap, LESSONS_LEARNED)


## [2.1.0-alpha.4] - 2026-06-06

### Added

- Phase 4A 보기 옵션 1차 이식을 구현했다. 탭·패널별 `PaneViewSettings`를 도입하고, 리본에서 상세/목록/아이콘 보기, 숨김 항목, 확장자 표시, 항목 체크박스를 제어할 수 있게 했다.
- `list_directory` 명령에 `showHidden` 옵션을 추가하여 Windows 숨김 속성과 도트 파일 규칙 기반 필터링을 지원했다.

### Changed

- 파일 패널 목록 렌더링이 표시용 파일명과 실제 파일 경로를 분리하도록 개선되어, 확장자 숨김 상태에서도 복사·이동·삭제·이름 변경 같은 파일 작업 계약을 유지한다.

<!-- PHASE4B_IMPLEMENTATION_START -->

## [2.1.0-alpha.5] - Phase 4B 구현 완료

### Added

Phase 4B에서는 Breadcrumb 주소바, 패널별 뒤로/앞으로 히스토리, 빠른 실행 고정 경로, 앱 세션 복원, Rust `validate_path` 명령을 추가했다. 모든 탐색 히스토리는 `tabId + side` 기준으로 격리되며, 빠른 실행 경로 이동과 주소 입력 이동은 백엔드 검증을 거친 뒤 확정된다.

### Changed

앱 상태 저장 범위를 Phase 4A의 보기 설정에서 Phase 4B의 탐색 세션까지 확장했다. 버전 파일은 `2.1.0-alpha.5`로 동기화한다.

### Validation

프런트엔드 빌드와 Phase 4B 정적 계약 검증 대상으로 지정한다. Windows 원격 환경에 Rust 도구체인이 없을 경우 Rust 컴파일은 정적 명령 계약 검증으로 대체한다.

<!-- PHASE4B_IMPLEMENTATION_END -->
