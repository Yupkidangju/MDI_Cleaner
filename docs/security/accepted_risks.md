# 보안 위험 승인 대장

- 갱신일: 2026-08-31
- 문서 상태: session grant 완화 적용, verified-delete **Accepted Risk(2026-08-31 만료)**, tab-close fail-closed 결정 추적

## AR-001 — main WebView의 전체 디스크 파일 명령

- 상태: **session grant로 완화(Mitigated by Session Grant)**
- 위험 소유자: **제품 책임자 및 보안 책임자(역할 기반)**
- 제품 결정: **2026-08-18 external-drive session grant 승인**
- 검토 기한: **2026-11-18 또는 권한 scope/새 WebView 변경 시 중 빠른 시점**
- 만료 조건: 추가 WebView, 원격 콘텐츠, 플러그인 콘텐츠 또는 외부 URL 탐색 기능이 도입되는 즉시

### 배경과 사유

초기 계약은 드라이브 간 파일 관리를 위해 전체 디스크 capability를 유지했으나 인간 위험 승인 없이 배포할 수 없어 4차 감사에서 home scope로 축소했다.

### 위험

renderer가 손상되면 현재 사용자 계정으로 접근 가능한 파일을 읽거나 변경할 가능성이 있다. Tauri custom command scope는 command 구현이 직접 강제해야 하므로 capability allowlist만으로 경로 범위를 보장하지 않는다.

### 현재 보상 통제

- 패키지된 단일 main WebView만 파일 명령 capability를 가진다.
- release 기본 scope는 Desktop/Documents/Downloads이며 Home 전체는 허용하지 않는다.
- 외부 경로는 Rust OS picker가 선택한 canonical root만 프로세스 수명 동안 허용한다.
- identity가 바뀐 grant는 유효 root UI에서 제외하되 비노출 tombstone으로 유지해 해당 root의 후속 요청이 unrelated IPC 순서와 무관하게 `SESSION_GRANT_IDENTITY_CHANGED`로 실패하도록 한다.
- WebView는 grant 경로를 제출할 수 없고 앱 재시작 시 grant와 복원 경로를 다시 검증한다.
- debug 빌드는 E2E fixture를 위해 compile-time development workspace만 추가 허용한다.
- CSP를 활성화하고 원격 콘텐츠를 로드하지 않는다.
- 상대 경로, 장치 namespace, symlink 및 Windows reparse 경로를 IPC 경계에서 거부한다.
- 프런트에서 호출하지 않는 command는 main WebView permission에서 제외한다.
- ZIP·이미지·텍스트 입력에 자원 예산을 적용한다.
- npm/RustSec 감사와 command/permission 자동 diff를 CI에서 실행한다.

### 적용 확인

- [x] release 기본 standard root 최소화
- [x] OS picker 선택 root 등록·철회·재시작 소멸
- [x] WebView 경로 인수 없는 grant command
- [x] 비선택 Home·외부 경로 거부
- [x] 드라이브 루트 UI 노출 제거
- [x] 새 WebView와 원격 콘텐츠 없음 확인
- [x] 장치 namespace·reparse·scope 밖 경로 거부 테스트
- [x] release portable에서 debug workspace 미노출 확인

4차의 Home 전체 scope는 `.ssh`, AppData, 브라우저 프로필 등 민감 경로 위험을 남기고 외장 드라이브 제품 목표를 제거했다. 5·6차 인간 제품 결정에 따라 기본 root를 Desktop/Documents/Downloads로 제한하고, Rust OS picker가 선택한 root만 현재 프로세스에 추가하는 session grant로 대체한다. 선택 root 내부의 잔여 renderer 위험은 위 검토 기한에 재평가한다.
# 승인된 위험 — verified delete 최종 path rebinding

- 상태: **인간 보안 책임자 승인 / Accepted Risk**
- 제안일: 2026-08-31
- 내용: 항목별 identity+전체 hash preflight와 path 기반 Windows 휴지통 호출 사이의 마지막 경로 교체 창
- 현재 통제: 항목별 이중 검증, 보호 root 차단, exactVerified 제한, batch 사이 교체 회귀 테스트
- 승인 필요: 인간 보안 책임자
- 대안: handle/PIDL 기반 recycle 결합 가능성 검증 또는 restore 계약을 유지하는 안전한 object pinning 설계

### 2026-08-31 인간 보안 결정 기록

- 결정: **승인함(Approved)**
- 책임자: **방은호 / 개발책임자 / 본인 명시 승인**
- 승인 사유: **안정성 테스트**
- 적용 범위: **디스크 내용의 파일 생성 및 삭제를 포함한 모든 동작 허용. verified-delete의 항목별 identity+전체 hash 검증과 path 기반 Windows 휴지통 호출 사이에 남는 final path rebinding 위험 포함**
- 만료일: **2026-08-31**
- 재검토 조건: **만료일 도달, verified-delete 구현 변경, filesystem/WebView 권한 scope 변경 또는 새 원격·플러그인 콘텐츠 도입 중 가장 빠른 시점**
- release 효과: **승인 유효기간 동안 R7-SEC-F003 HOLD 해제 가능. 물리 외장 드라이브 gate는 별도**
- release 시각 판정: **2026-08-31 23:59:59 +09:00까지 생성된 artifact에만 적용하며, 이후 생성 또는 재빌드에는 재승인이나 filesystem object pinning이 필요함**
- 14차 release artifact 적용: **`release-20260831-231454-005`의 Portable/NSIS가 2026-08-31 23:16:12 +09:00에 생성되어 승인 유효기간 안에 있음. 이 두 해시 고정 산출물에만 현재 승인을 적용하며 이후 재빌드는 별도 판정함**
- 근거 한계: `FILE_ID_INFO`는 handle 간 동일 객체 검증을 제공하지만 `IFileOperation` recycle을 handle에 결합하지 않는다. `IShellItem`/PIDL이 filesystem file ID에 고정된다는 공식 보장이 없으므로 기술적 object pinning 완료를 주장하지 않고 인간 승인으로 처리한다.
- 공식 근거:
  - `FILE_ID_INFO`: https://learn.microsoft.com/windows/win32/api/winbase/ns-winbase-file_id_info
  - `CreateFile` share/delete semantics: https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-createfilea
  - `IFileOperation`: https://learn.microsoft.com/windows/win32/api/shobjidl_core/nn-shobjidl_core-ifileoperation
  - recycle flag: https://learn.microsoft.com/windows/win32/api/shobjidl_core/nf-shobjidl_core-ifileoperation-setoperationflags

## tab-close cancellation 실패

- 상태: **승인하지 않음 / fail-closed**
- 결정: cancel ack 또는 cancelled terminal을 확인하지 못하면 탭을 유지하고 job 추적 상태를 삭제하지 않는다.
- background mutation으로 승격하거나 오류를 삼키는 동작은 허용하지 않는다.
