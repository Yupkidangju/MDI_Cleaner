# Sub Audit Supplement

## 1. Audit Metadata

- Audit Turn: 2 / Supplement 1
- Perspective: A03 Security / test cleanup ownership boundary
- User Goal: `$multi-audit 전체 기능 검사`
- Audit Basis: Standard-backed
- Standard Path: `C:\LocalDev\rust\MDI_Cleaner\AI_AUDIT_DOC_STANDARD.md`
- Supplement Of: `C:\LocalDev\rust\MDI_Cleaner\docs\multi_audit\2\sub_audit_03_security.md`
- Audit Date: 2026-09-08 (Asia/Seoul)

## 2. Assigned Scope

`scripts/test-package-smoke.ps1:62-96`의 pre-existing MDI Cleaner 설치 감지, 예외 전파 및 `finally` cleanup ownership만 독립 보완 감사했다.

## 3. Excluded and Uninspected Scope

- Original report와 다른 감사 문서는 읽거나 수정하지 않았다.
- Installer, executable, registry, GUI, fixture 및 cleanup command는 실행하지 않았다.
- 실제 사용자 설치가 제거되었다고 주장하지 않는다. 아래 finding은 소스 제어 흐름만으로 판정한다.

## 4. Evidence Examined

- `scripts/test-package-smoke.ps1:48-89`: `$installerProcess`, `$installLocation`, `$uninstallKey` 초기화·설치·예외 처리·cleanup
- `scripts/test-package-smoke.ps1:90-123`: cleanup 결과 판정과 artifact 기록

Read-only inspection: numbered UTF-8 `Get-Content`로 해당 스크립트만 읽었다.

## 5. Findings

### [A03-F007] pre-existing 설치 감지 실패 뒤에도 소유권 없는 UninstallString을 실행함

- Pass: Security
- Pattern: `SEC-002`, `SEC-004`
- Area: installer/test cleanup, destructive process invocation, resource ownership
- Severity: Major
- Status: Confirmed / Needs Fix
- Summary: 스크립트는 기존 `MDI Cleaner` uninstall entry가 있으면 line 63에서 실패하도록 설계되어 있지만, `finally`는 이번 실행에서 설치했는지 확인하지 않고 동일 DisplayName의 첫 entry를 골라 silent uninstaller를 실행한다. 사전 설치가 존재한 실패 실행이 사용자 기존 설치를 제거할 수 있다.
- Evidence: `scripts/test-package-smoke.ps1:48-57`에서 `$installerProcess = $null`, `$installLocation = ""`, `$uninstallKey = $null`로 시작한다. `:59-65`에서 portable smoke 후 `beforeEntries`를 조회하고, 기존 `DisplayName -eq 'MDI Cleaner'`가 하나라도 있으면 `throw`한다. `catch`는 `:82`에서 오류만 저장한 뒤 계속 `finally`로 진입한다. `:83-89`의 cleanup은 `$installerProcess` 성공 여부나 `$uninstallKey` 소유권을 검사하지 않고 다시 모든 MDI Cleaner entry를 조회해 `Select-Object -First 1`, `UninstallString`을 `Start-Process -ArgumentList "/S"`로 실행한다. 이후 `:90-96`은 해당 registry entry/install directory가 사라질 때까지 cleanup 성공 여부를 판정한다.
- Expected Basis: 스모크 테스트 cleanup은 이 invocation이 성공적으로 설치해 소유한 artifact와 uninstall entry만 제거해야 한다. pre-existing 설치를 발견한 경우 안전한 동작은 실패 후 기존 설치와 registry를 보존하는 것이다. `AI_AUDIT_DOC_STANDARD.md`의 destructive boundary/SEC-002 원칙상 개발·검증 스크립트도 소유하지 않은 process·artifact를 삭제하거나 uninstall해서는 안 된다.
- Actual: 기존 HKCU uninstall entry가 존재하고 그 `UninstallString`이 유효하면, line 63의 의도된 사전조건 실패가 line 84-88의 uninstaller 실행을 막지 못한다. 설치를 시작하지 않았고 `$installerProcess`가 `$null`이어도 기존 설치가 제거된다. 여러 entry가 있으면 어느 entry가 선택되는지 소유권 검증 없이 첫 항목에 의존한다.
- Impact: 사용자가 보유한 기존 MDI Cleaner 설치가 테스트 시작 전에 발견되었다는 이유만으로 silent uninstall되고 registry/install directory가 제거될 수 있다. 실패한 테스트가 사용자 환경을 파괴하는 cleanup side effect를 갖게 된다.
- Suggested Fix: `$ownedInstall = $false`를 두고 현재 invocation의 NSIS install 성공 후 기대 버전·install location·uninstall key identity가 확인된 경우에만 `true`로 설정한다. `finally`는 `$ownedInstall -and $installerProcess -and $installerProcess.ExitCode -eq 0 -and $uninstallKey`일 때만 cleanup하고, pre-existing 감지/설치 미시작 경로에서는 절대 `UninstallString`을 실행하지 않는다. cleanup 전후에 captured registry key path, version, install location, uninstaller path를 exact-match하고, 여러 entry는 자동 선택하지 않는다. 가능하면 disposable isolated registry/install root를 사용한다.
- Re-audit Method: 실제 사용자 설치가 없는 격리 VM 또는 mock registry harness에서 (a) pre-existing entry + valid uninstaller, (b) pre-existing entry + missing uninstaller, (c) no entry 후 installer failure, (d) current install success를 각각 검증한다. (a)/(b)는 installer를 실행하지 않고 기존 entry·폴더를 보존해야 하며, (c)/(d)만 현재 run이 소유한 entry에 한해 cleanup해야 한다. 본 보완 감사에서는 어떤 실행도 하지 않았다.
- Confidence: High (catch/finally control flow가 직접 확인됨)
- Notes: 이 finding은 실제 기존 설치 제거를 관측한 것이 아니라, 해당 입력 조건에서 실행 가능한 소유권 없는 uninstall 경로를 정적으로 확인한 것이다. 원문 감사의 다른 finding과 병합하지 않는 단일 cleanup ownership finding이다.

## 6. Uncertainties and Clarifications Needed

- `DisplayName` 중복 entry가 실제 운영 환경에서 가능한지와 NSIS uninstaller가 user data까지 제거하는지는 runtime/installer 동작 확인이 필요하다. registry entry 및 uninstaller 실행 자체의 소유권 결함은 이 불확실성과 무관하게 확인된다.
- 테스트 스크립트가 “사전 설치가 있으면 operator가 먼저 정리해야 한다”는 정책을 의도했다면, 그 정책은 기존 설치를 자동 제거하지 않는 fail-closed cleanup 규칙과 함께 명시되어야 한다.

## 7. Perspective Decision

`HOLD` for this cleanup surface until ownership-gated cleanup is implemented and an isolated pre-existing-installation regression check proves that the script cannot invoke an uninstaller it did not start. No installer, registry, fixture or physical operation was executed during this supplement.

`C:\LocalDev\rust\MDI_Cleaner\docs\multi_audit\2\sub_audit_03_security.md`와 이 supplement를 함께 확인하고, A03-F007을 먼저 수정한 뒤 격리 환경에서 pre-existing installation 보존 및 current-run-only cleanup 증거를 기록하세요. 원문 보고서는 수정하지 마세요.
