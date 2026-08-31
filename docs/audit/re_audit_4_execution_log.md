# 4차 재감사 수정 실행 로그

- 실행일: 2026-08-18
- 환경: Windows 11, Tauri debug WebView, Node/Vite browser harness
- 기준 리포트: `docs/audit/audit_report_4.md`

## 1. Finding별 재검증

| Finding | 판정 | 행동 증거 |
|---|---|---|
| R4-IMP-F001 copy/move job 격리 | **Verified** | 실제 Tauri에서 좌우 각각 100,000개 파일 폴더를 반대 패널로 동시에 복사했다. 두 패널에 독립 진행 UI가 동시에 표시됐고 왼쪽 job만 취소한 뒤 오른쪽 job은 100,000개를 완료했다. 취소 목적 `right/bulk-a2`는 없고 완료 목적 `left/bulk-b2`는 100,000개이며 `.mdi-staging-*`/`.mdi-tmp-*`는 각각 0건이었다. |
| R4-IMP-F002 archive 사전 열거 소비 | **Partially Verified** | `archive-enumeration-progress`가 현재 `archiveJobId`와 일치할 때 `itemsDone`, `bytesDiscovered`, `currentName`을 진행 DOM 상태로 변환하는 경로와 listener 등록을 확인했다. 이번 실행에서 실제 archive Tauri 이벤트의 DOM 변경은 재실행하지 못했다. |
| R4-DBG-F001 키보드 접근성 | **Verified** | 실제 Tauri 접근성 트리에서 `tree/treeitem`, `listbox/option`과 선택 상태를 확인했다. 파일 항목에서 Space 선택, Arrow 이동, Enter 폴더 열기를 수행했다. 브라우저 갤러리에서 Space 후 `aria-selected=true`, Enter 후 열기 상태 변경, ArrowRight 후 다음 option 포커스를 확인했다. |
| R4-DBG-F002 listener 수명주기 | **Verified (자동 행동)** | `createAsyncListenerGroup`의 dispose 이전 미완료 listener가 늦게 resolve될 때 disposer 1회, active count 0을 Node 행동 테스트로 검증했다. `FileOpProgress`는 mount당 세 listener를 한 번만 등록하고 unmount 시 group을 dispose한다. |
| R3-SEC-F001 nested link | **Partially Verified** | 코드 경계와 기존 테스트는 유지된다. Windows 개발 환경의 symlink 권한 제약으로 ignored exact nested symlink 테스트 1건은 이번에도 기본 suite에서 제외했다. |
| R3-SEC-F003 / AR-001 | **Verified by Scope Reduction** | release main WebView는 `%USERPROFILE%` canonical root 아래만 허용하며 drive root를 반환하지 않는다. 실제 Tauri 트리에 Home/Desktop/Documents만 노출되고 Home에서 상위로 이동해도 `C:\Users\temp`에 머물며 내용이 유지됐다. debug workspace 예외는 compile-time 개발 경로에만 적용된다. |

## 2. 실제 Tauri E2E

### 2.1 copy/move 동시 작업과 단일 취소

1. Home 아래 전용 fixture에 좌우 100,000개 파일 폴더를 만들었다.
2. 오른쪽 `bulk-b2`를 왼쪽으로 복사하고, 진행률 20% 상태에서 왼쪽 `bulk-a2`를 오른쪽으로 복사했다.
3. 접근성 문서에서 `File copy in progress` 2개와 두 개의 패널별 Cancel 버튼을 확인했다.
4. 왼쪽 Cancel만 눌렀을 때 왼쪽은 `Cancelling...`, 오른쪽은 78%에서 계속 증가했다.
5. 최종 결과는 완료 100,000개, 취소 목적 없음, staging/temp 0건이다.
6. fixture `C:\Users\temp\mdi-cleaner-r4-e2e`는 결과 확인 뒤 재귀 삭제했고 `Test-Path=False`를 확인했다.

### 2.2 권한 scope와 경로 직렬화

- 실제 Tauri `get_system_paths` 접근성 트리에는 drive root가 없었다.
- Home 상위 이동은 UI 경로를 바꾸지 않았다.
- 테스트 중 발견한 `canonicalize -> \\?\` 재노출 문제를 수정했다. 보안 판정에는 canonical 경로를 쓰고 `validate_path`, `list_directory`, `get_sub_directories`, 검색 결과의 WebView 응답에는 일반 DOS/UNC 경로를 사용한다.

## 3. 성능·접근성

- browser harness 데이터: 좌우 각각 100,000개, 총 200,000개 항목.
- 2초 자동 스크롤: **60.7 FPS**.
- 측정 종료 JS heap: **53.3 MiB**.
- DOM element: **264개**.
- 실제 노출 option: **48개**(패널당 24개 overscan 포함).
- console warning/error: **0건**.
- 키보드 결과: Space 선택 공지 `선택 1개`, `aria-selected=true`; Enter 열기 경로 갱신; ArrowRight 다음 option 포커스.

수치는 이 개발 장비의 단일 실행 관측값이며 최소 성능 보장이 아니다.

## 4. 자동 검증 명령

최종 실행 결과는 아래 품질 게이트와 함께 `audit_report_4.md` 후속 절에 기록한다.

- `npm test`
- `npm run build`
- `cargo test --all-targets`
- `cargo fmt --all -- --check`
- `cargo clippy --all-targets -- -D warnings`
- `npm audit`
- `cargo audit`
- UTF-8 strict decode

## 5. 남은 한계

- 실제 archive Tauri 이벤트의 DOM 인과 경로는 이번 실행에서 재현하지 않아 R4-IMP-F002를 Partially Verified로 유지한다.
- exact nested file symlink ignored 테스트를 별도 실행했으나 OS 오류 1314(`클라이언트가 필요한 권한을 가지고 있지 않습니다`)로 fixture 생성 단계에서 실패했다. Windows symlink 생성 권한이 있는 환경에서 다시 실행해야 한다.

## 6. 최종 품질 게이트 결과

| 게이트 | 결과 |
|---|---|
| `npm test` | PASS — 18/18 |
| `npm run build` | PASS — JS gzip 64.13 kB, CSS gzip 7.19 kB |
| `cargo test --all-targets` | PASS — 24 passed, 2 ignored |
| ignored UNC 통합 fixture | PASS — 1/1 |
| ignored nested symlink fixture | **환경 실패** — OS error 1314 |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy --all-targets -- -D warnings` | PASS |
| `npm audit --audit-level=high` | PASS — 0 vulnerabilities |
| `cargo audit` | PASS(exit 0) — 취약점 오류 0, 허용 경고 21 |
| UTF-8 strict decode | PASS — 73 files |
| `git diff --check` | PASS — whitespace 오류 0; 기존 LF→CRLF 안내만 출력 |
