# 5·6차 감사 수정 계약

- 작성일: 2026-08-18
- 기준: `docs/audit/audit_report_5.md`, `docs/audit/audit_report_6.md`
- 인간 제품 결정: **external-drive session grant**
- 상태: 구현 기준 확정

## 1. 제품·보안 결정

MDI Cleaner는 외장 드라이브, 로컬 마운트 드라이브와 NAS 정리 기능을 유지한다. release WebView에 전체 디스크나 Home 전체 권한을 상시 부여하지 않고, Rust가 연 OS 폴더 선택창에서 사용자가 선택한 폴더만 현재 프로세스 세션의 허용 루트로 등록한다.

- 기본 허용 루트는 Desktop, Documents, Downloads이다.
- Home 전체, AppData, `.ssh`, 브라우저 프로필과 외부 드라이브는 기본 허용하지 않는다.
- WebView는 grant 대상 경로를 인수로 제출할 수 없다.
- grant는 canonical 절대 경로로 메모리에만 저장하며 앱 종료 시 폐기한다.
- 선택 루트와 그 하위만 허용하고 symlink 또는 Windows reparse component는 계속 거부한다.
- debug 빌드의 compile-time workspace 예외는 자동 E2E 전용이며 release에는 존재하지 않는다.
- debug 자동화는 `MDI_E2E_PICKER_DEFAULT`로 picker 시작 위치만 지정할 수 있다. grant 생성에는 실제 OS 선택 버튼 동작이 계속 필요하며 release에서는 이 변수를 읽지 않는다.
- debug 재현 테스트는 `MDI_E2E_SESSION_ROOTS`로 프로세스 시작 시 전용 fixture root를 seed할 수 있다. 이 경로는 release에서 컴파일되지 않고 WebView 입력으로 노출되지 않는다.
- 현재 capability를 가진 단일 main WebView만 grant 명령을 호출할 수 있다.

## 2. IPC 계약

```typescript
interface SystemPath {
  label: string;
  path: string;
  source: 'standard' | 'session' | 'debug';
}

grant_external_root(): Promise<SystemPath | null>
revoke_external_root(path: string): Promise<void>
get_system_paths(): Promise<SystemPath[]>
```

- `grant_external_root`는 입력 경로를 받지 않고 OS picker 결과만 등록한다.
- 사용자가 picker를 닫으면 `null`을 반환하고 scope를 변경하지 않는다.
- 같은 canonical root를 다시 선택하면 중복 없이 기존 grant를 반환한다.
- `revoke_external_root`는 session source만 제거할 수 있으며 standard/debug root는 제거하지 않는다.
- scope 밖 경로는 `PATH_OUTSIDE_SESSION_SCOPE`, 취소된 picker는 정상 `null`로 구분한다.

## 3. WebView 경로 직렬화

WebView로 나가는 모든 절대 경로는 `path_for_webview`를 거친다.

- directory/search entry
- search progress `currentPath`
- validate/rename/create command 반환
- item properties `path`
- system/session root

내부 canonical `\\?\C:\...`와 `\\?\UNC\...` 표기는 각각 일반 DOS와 UNC 표기로 변환하며, WebView가 반환값을 다음 IPC 입력으로 안전하게 재사용할 수 있어야 한다.

## 4. copy/move job UI

- FilePane, ScanView, FolderTree의 모든 copy/move 진입점은 생성한 `jobId`를 상태에 보존한다.
- 각 진입점은 `FileOpProgress`를 렌더링하거나 공통 작업 UI에 등록한다.
- progress listener는 현재 job ID만 소비하며 Cancel은 해당 ID만 전달한다.
- 완료·실패·취소 뒤 job 상태와 overlay를 `finally`에서 정리한다.

## 5. 가상 목록 키보드 계약

- FilePane과 GalleryView는 DOM index가 아니라 전체 데이터의 logical focus index를 관리한다.
- Arrow 이동은 logical index를 먼저 갱신하고 필요한 scroll offset을 적용해 다음 가상 범위를 렌더한다.
- 다음 animation frame에서 해당 option에 focus한다.
- Gallery 좌우 이동은 ±1, 상하 이동은 현재 열 수만큼 이동한다.
- 100,000개 목록에서 1,000회 연속 이동해도 focus, scroll, `aria-selected`가 단절되지 않아야 한다.

## 6. 품질·E2E 완료 기준

- debug와 release clippy 모두 `-D warnings` 통과
- FilePane·ScanView·FolderTree 대량 copy/move 진행·취소·잔여물 0건
- 실제 archive 사전 열거 event → Tauri DOM 상태 변경 및 취소 rollback
- file symlink, directory symlink, junction 차단 행동 테스트
- NSIS와 portable 산출물 생성, 실행 smoke, 파일 존재·해시 기록
- grant 선택 루트 허용, 비선택 외부/Home 경로 거부, 재시작 후 grant 소멸

## 7. 공식 근거

- Tauri dialog `open`: 선택 scope는 재시작 시 유지되지 않으며 보안이 중요하면 전용 command를 권장한다. <https://v2.tauri.app/reference/javascript/dialog/#open>
- Tauri trust boundary: WebView와 Rust core 사이 IPC 경계 및 command 구현의 세부 권한 강제를 설명한다. <https://v2.tauri.app/security/>
- Tauri command scope: deny 우선과 custom command 구현자의 scope 우회 방지 책임을 명시한다. <https://v2.tauri.app/security/scope/>
