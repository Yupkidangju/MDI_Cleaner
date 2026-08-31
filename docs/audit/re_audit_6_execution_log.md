# 5·6차 감사 수정 실행 로그

- 실행일: 2026-08-18
- 제품 결정: **external-drive session grant**
- 기준: `docs/audit/audit_report_5.md`, `docs/audit/audit_report_6.md`
- 환경: Windows 11, Tauri 2.10.2, WebView2

## 1. Finding별 결과

| Finding | 결과 | 증거 |
|---|---|---|
| R5-IMP-F001 제품 scope | **Verified** | 인간 제품 결정과 `spec.md` 계약을 external-drive session grant로 확정했다. release 기본 root는 Desktop/Documents/Downloads이고 외부·NAS는 OS picker 선택 root만 허용한다. |
| R5-SEC-F001 Home 잔여 위험 | **Mitigated** | Home 전체 기본 허용을 제거했다. 실제 release portable 트리에는 Desktop/Documents만 표시됐고 debug workspace 및 Home root는 없었다. |
| R5-IMP-F002 job consumer | **Verified** | FolderTree 20,001개 붙여넣기에서 트리 내부 진행·Cancel UI를 확인하고 취소했다. 목적 파일·staging·temp는 0건이었다. ScanView 3,999개 복사에서도 패널 진행 overlay가 표시되고 정상 완료됐다. |
| R5-DBG-F001 virtual keyboard | **Verified** | 실제 브라우저 100,000개 갤러리에서 ArrowRight 1,000회 후 logical index 1000, 렌더 범위 984~1007, option 24개, DOM 264개를 확인했다. |
| R5-IMP-F003 path serializer | **Verified** | rename/create/properties/search progress, ScanResult, conflict payload, archive enumeration에 공통 serializer를 적용했다. 실제 ScanView 경로에서 `\\?\`는 0건이고 일반 `C:\Users\Public\...` 경로가 표시됐다. |
| R5-DBG-F002 release clippy | **Verified** | debug와 release `cargo clippy --all-targets -- -D warnings`가 모두 통과하고 CI에 release gate를 추가했다. |
| R3-SEC-F001 nested link | **Partially Verified** | 실제 junction 포함 archive는 ZIP·임시 파일 없이 거부되고 외부 파일이 유지됐다. file/directory symlink 생성은 OS 권한 1314로 실패해 exact fixture는 계속 환경 제한이다. |

## 2. Session grant E2E

1. Rust command가 연 실제 Windows 폴더 선택창에서 `source-bulk`, `destination`, `scan-source`를 선택했다.
2. picker 결과는 `source: session` root로 트리에 나타났고 선택 root 내용을 읽을 수 있었다.
3. WebView는 `grant_external_root()`에 경로 인수를 전달하지 않는다.
4. 앱 재시작 후 이전 session root는 사라졌고 저장된 좌우 패널 경로도 `—`로 정리됐다.
5. release raw 실행 파일에서는 Desktop/Documents와 `Add folder access…`만 노출되고 debug workspace는 표시되지 않았다.
6. debug E2E 변수는 picker 시작 위치 또는 fixture seed만 제공하며 release에서는 컴파일되지 않는다.

Tauri 공식 dialog 문서는 선택 경로 scope가 앱 재시작 시 유지되지 않으며 보안이 중요하면 전용 command를 권장한다. 본 구현은 전용 Rust command를 사용한다.

## 3. Job UI E2E

### FolderTree

- 원본: 20,000개 파일 + junction 1개
- 진입점: destination tree context menu `Paste here`
- 관측: FolderTree 영역 내부 `File copy in progress`, `Calculating size`, Cancel 버튼
- 취소 후: 목적 파일 0, staging 0, temp 0, 외부 secret 복사 0

### ScanView

- scan-source: 4,000개 유사 파일, 1개 그룹
- Auto Select: 3,999개
- serializer 수정 전: `\\?\` path가 IPC에서 거부되는 문제 재현
- 수정 후: device prefix 0, DOS path 확인, Copy 진행 overlay 표시, 3,999개 완료
- 큰 파일 취소 fixture는 준비했으나 재스캔 UI 종료 동작 문제로 별도 취소 결과까지는 고정하지 못했다. 지정 job Cancel UI와 FolderTree 실제 취소는 검증했다.

## 4. Archive·symlink E2E

- 100,000개 파일 디렉터리를 단일 선택해 압축했다.
- 실제 `archive-enumeration-progress`가 DOM에 `4,989 items enumerated`로 나타났고 화면 캡처 시 10,111개까지 증가했다.
- enumeration 중 Cancel 후 `archive.zip` 없음, staging 0, temp 0.
- junction 포함 입력은 ZIP을 만들지 않았고 외부 secret 파일은 유지됐다.
- PowerShell file/directory symbolic link 생성은 `Administrator privilege required`였고 Rust ignored 테스트도 OS error 1314로 실패했다.
- loopback UNC 장경로 ignored 테스트는 별도 실행해 1/1 통과했다.

## 5. 브라우저 성능·접근성

- 데이터: 좌우 각각 100,000개, 총 200,000개
- 1,000회 ArrowRight 후 focus: `fixture-001000.txt`
- logical index: 1000
- scrollTop: 57,513.6px
- 렌더 option: 24개
- DOM: 264개
- 별도 새 탭 자동 스크롤: 59.7 FPS, JS heap 22.7 MiB
- console warning/error: 0

## 6. 패키징

`npx tauri build --bundles nsis`가 통과했다.

| 산출물 | 크기 | FileVersion | SHA-256 |
|---|---:|---|---|
| `src-tauri/target/release/mdi-cleaner-backend.exe` | 12,544,512 bytes | 2.1.0-alpha.7 | `CE2086FD7DB65B78F05989BE61C4230A9EE455917F641F8D47AE9C54AAAD0531` |
| `src-tauri/target/release/bundle/nsis/MDI Cleaner_2.1.0-alpha.7_x64-setup.exe` | 2,886,171 bytes | 2.1.0-alpha.7 | `964DD6A2A103FBE24DFD8E1225C8D8FC1663C31559030ED9BEB32C609EB41CE0` |

- raw release 실행 파일을 직접 시작해 embedded frontend와 접근성 트리를 확인했다.
- release smoke 종료 후 프로세스를 정리했다.
- NSIS installer 생성은 검증했지만 시스템 설치·제거는 수행하지 않았다.

## 7. 자동 품질 게이트

| 게이트 | 결과 |
|---|---|
| `npm test` | PASS — 24/24 |
| `npm run build` | PASS — JS gzip 65.49 kB, CSS gzip 7.24 kB |
| `cargo test --all-targets` | PASS — 25 passed, 2 ignored |
| debug clippy `-D warnings` | PASS |
| release clippy `-D warnings` | PASS |
| `cargo fmt --check` | PASS |
| `npm audit --audit-level=high` | PASS — 0 vulnerabilities |
| `cargo audit` | PASS — 취약점 오류 0, 허용 warning 21 |
| UNC ignored integration | PASS — 1/1 |
| exact file symlink ignored integration | 환경 실패 — OS error 1314 |

## 8. 정리

검증을 위해 만든 `C:\Users\Public\mdi-cleaner-grant-e2e`와 `C:\Users\Public\mdi-cleaner-grant-outside`는 결과 확인 뒤 정확한 경로를 검증해 재귀 삭제했고 두 경로 모두 존재하지 않음을 확인했다.

남은 제한은 관리자 또는 Developer Mode가 필요한 exact file/directory symlink fixture와 NSIS 실제 설치·제거 smoke다.
