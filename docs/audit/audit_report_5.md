# D3D 통합 재감사 리포트 — 5차

- 감사일: 2026-08-18
- 프로젝트: MDI Cleaner `2.1.0-alpha.7`
- 기준 리포트: `docs/audit/audit_report_4.md`
- 실행 로그 대조: `docs/audit/re_audit_4_execution_log.md`
- 최종 판정: **HOLD — Human Review Required**

## 0. 재감사 요약

4차 감사의 기술 finding은 상당 부분 실제로 개선됐다. copy/move는 backend job registry, `jobId` 진행 이벤트, 작업별 취소, 취소 가능한 사전 용량 계산을 사용한다. FilePane의 진행 overlay는 패널 안에 격리되고 archive 열거 이벤트를 소비한다. listener group은 늦은 비동기 등록을 정리하며 파일·트리·갤러리·ScanView에 기본 ARIA/keyboard 경계가 추가됐다. Home scope는 release 빌드에서 실제로 강제된다.

자동 게이트도 양호하다. Node 18건, Rust 24건이 통과했고 build/check/fmt/debug clippy, npm audit, cargo-audit가 통과했다. 이전 실행 로그의 100k × 2 갤러리 관측치는 60.7 FPS, heap 53.3 MiB, DOM 264개였다.

그러나 이번 수정은 새로운 제품·보안 충돌을 만들었다. release Home scope는 전체 디스크 위험을 줄이지만 MDI Cleaner의 핵심 목표인 백업 드라이브·NAS·로컬 마운트 드라이브 탐색을 제거한다. 이 Breaking scope 축소는 사용자의 명시적 제품 결정 없이 감사 remediation으로 도입됐고 README·초기 spec·designs·implementation summary의 드라이브 약속과도 충돌한다. 동시에 Home 아래에는 `.ssh`, 브라우저 프로필, AppData 등 민감 데이터가 존재하므로 renderer compromise 위험 자체가 제거됐다고 볼 수 없다.

또한 ScanView와 FolderTree가 시작하는 copy/move는 `jobId`를 전달하지만 진행 overlay와 취소 UI를 소유하지 않는다. 가상 FilePane/Gallery의 keyboard 이동은 현재 렌더된 범위를 벗어날 때 다음 항목을 렌더·스크롤하지 못한다. exact nested symlink 행동 테스트도 여전히 권한 1314로 실행되지 못했다.

### 열린 Finding 집계

| Pass | Major | Minor |
|---|---:|---:|
| Implementation Compliance | 2 | 1 |
| Debug / Engineering Quality | 1 | 1 |
| Security | 2 | 0 |
| 합계 | 5 | 2 |

Critical finding은 확인되지 않았다.

## 1. 감사 범위

### 1.1 확인한 산출물

- `docs/audit/audit_report_4.md`
- `docs/audit/audit_remediation_plan_4.md`
- `docs/audit/re_audit_4_execution_log.md`
- `docs/security/accepted_risks.md`
- `spec.md`, `designs.md`, `DESIGN_DECISIONS.md`, `IMPLEMENTATION_SUMMARY.md`
- `README.md`, `CHANGELOG.md`, `BUILD_GUIDE.md`, `audit_roadmap.md`
- Rust/Tauri source, Svelte UI, JavaScript helpers, tests, CI

### 1.2 재감사 영역

- copy/move job registry·취소·진행 UI의 모든 호출자
- archive enumeration event 소비와 listener 수명주기
- FilePane/Gallery/FolderTree/ScanView/ContextMenu 접근성
- release/debug WebView path scope와 경로 직렬화
- Home scope의 제품 범위·보안 영향
- exact symlink·UNC·100k 성능 증거
- debug/release 품질·공급망 gate

## 2. 실행 결과

| 명령/검증 | 결과 |
|---|---|
| `npm.cmd test` | PASS, 18 passed |
| `npm.cmd run build` | PASS, JS gzip 64.13 kB, CSS gzip 7.19 kB |
| `cargo test --manifest-path src-tauri/Cargo.toml --all-targets` | PASS, 24 passed / 2 ignored |
| `cargo check --manifest-path src-tauri/Cargo.toml` | PASS |
| `cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check` | PASS |
| debug `cargo clippy --all-targets -D warnings` | PASS |
| release Home scope 단위 테스트 | PASS |
| release `cargo clippy --all-targets -D warnings` | FAIL, `unused_mut`, `useless_vec` |
| `npm audit --audit-level=high` | PASS, 취약점 0건 |
| `cargo audit` | PASS, 취약점 0건 / warning 21건 |
| 브라우저 gallery 마지막 가시 option → `ArrowRight` | FAIL, 같은 option에 focus 잔류 |
| 감사용 브라우저·서버 정리 | PASS |

## 3. 4차 Finding 재감사 매핑

| 원 Finding | 상태 | 근거와 남은 위험 |
|---|---|---|
| R4-IMP-F001 copy/move job | Partially Verified | FilePane/backend E2E는 통과. ScanView·FolderTree 호출에는 진행/cancel UI가 없음. |
| R4-IMP-F002 archive enumeration | Partially Verified | listener와 DOM 변환 구현. 실제 archive Tauri event→DOM E2E 없음. |
| R4-DBG-F001 접근성 | Partially Verified | 기본 role/Space/Enter/Arrow 동작 추가. virtual viewport 경계 이동 실패. |
| R4-DBG-F002 listener lifecycle | Verified | mount 1회 listener group과 늦은 resolve cleanup 행동 테스트 통과. |
| R3-SEC-F001 nested link | Partially Verified | 코드·reparse 경계 통과. exact file symlink fixture는 권한 1314로 미검증. |
| R3-SEC-F003 / AR-001 | Reopened | 전체 디스크는 축소됐지만 Home 민감 데이터 위험과 제품 scope Breaking change가 남음. |

## 4. Pass 1 — Implementation Compliance Findings

### [R5-IMP-F001] Home scope 축소가 핵심 제품 범위와 충돌함

- Pass: Implementation
- Pattern: `IMP-001`, `IMP-004`, Unauthorized Scope Reduction
- Area: 제품 범위 / 경로 scope / 문서
- Severity: Major
- Status: Needs Spec Clarification / Human Review Required
- Summary: release 파일 IPC를 `%USERPROFILE%`로 제한하면서 백업 드라이브, NAS, 로컬 마운트 드라이브와 드라이브 간 이중 패널 작업이 제거됐다.
- Evidence:
  - 구현: `src-tauri/src/main.rs:425-465`, `847-899`
  - 최신 축소 결정: `spec.md:870-880`, `DESIGN_DECISIONS.md:195-205`
  - 기존 핵심 범위: `spec.md:15`, `39`, `155`, `540-541`
  - 사용자 문서: `README.md:30`, `158`; `designs.md:54`; `IMPLEMENTATION_SUMMARY.md:48`, `137`
- Expected: 보안 경계를 강화해도 프로젝트의 핵심 드라이브/NAS 정리 목표는 사용자 승인 없이 제거하지 않는다. Breaking 범위 변경 시 마스터 스펙과 모든 사용자 문서를 일관되게 갱신하고 인간 결정을 받는다.
- Actual: 최신 spec 하단은 Home scope를 우선시하지만 상위 목표와 공개 문서는 드라이브/NAS를 계속 지원한다고 설명한다. 사용자는 감사만 요청했으며 제품 범위 축소를 명시적으로 승인하지 않았다.
- Impact: release 앱은 제품이 해결하려는 핵심 사용 사례에 접근할 수 없다.
- Suggested Fix: 인간 제품 결정을 받는다. 선택지는 (1) OS folder picker 기반 비위조 session grant로 외부 드라이브를 안전하게 복원하거나, (2) Home-only 제품으로 공식 재정의하고 README/설계/요약/빌드 문서를 전부 갱신하는 것이다.
- Re-audit Method: 승인된 제품 결정, 문서 전수 동기화, release Tauri에서 선택한 외부 루트 허용과 미선택 루트 거부를 검증한다.
- Owner: Human / Architect

### [R5-IMP-F002] ScanView와 FolderTree copy/move에는 진행·취소 소비자가 없음

- Pass: Implementation
- Pattern: orphan job consumer
- Area: copy/move UI contract
- Severity: Major
- Status: Needs Fix
- Summary: 두 컴포넌트는 `jobId`를 생성해 backend 작업을 시작하지만 해당 ID를 상태에 보존하거나 `FileOpProgress`에 전달하지 않는다.
- Evidence:
  - `src/components/ScanView.svelte:687-693`, `731-737`
  - `src/components/FolderTree.svelte:248-263`, `398-417`
  - `FileOpProgress` 사용은 `src/components/FilePane.svelte:1757`에만 존재
- Expected: 모든 장시간 copy/move 진입점이 같은 job progress/cancel UX를 제공하거나 한 중앙 작업 관리자가 job을 소비한다.
- Actual: FilePane 경로만 패널 overlay와 cancel을 제공한다. ScanView/FolderTree 작업은 완료까지 await하며 사용자가 중간 취소하거나 진행 상태를 확인할 수 없다.
- Impact: 동일 backend 계약이 호출 위치에 따라 다른 사용자 안전성을 제공한다.
- Suggested Fix: 작업 상태를 App 단위 manager로 승격하거나 각 진입점에 job overlay를 연결한다.
- Re-audit Method: FilePane, ScanView, FolderTree 각각에서 대량 copy/move 진행·단일 취소·잔여물 0건을 Tauri E2E로 검증한다.
- Owner: Architect / Coder

### [R5-IMP-F003] WebView 경로 직렬화가 일부 응답에서 불완전함

- Pass: Implementation
- Pattern: `IMP-001`
- Area: IPC path contract
- Severity: Minor
- Status: Needs Fix
- Summary: canonical Windows 경로를 일반 DOS/UNC 표기로 돌리는 `path_for_webview`가 일부 응답에만 적용된다.
- Evidence:
  - 적용: directory/search entry 및 `validate_path`
  - 미적용: `rename_item` 반환 `src-tauri/src/main.rs:2029`, `2042`; `create_directory` 반환 `2068`; `ItemProperties.path` `2338`; search progress current path `301`
- Expected: WebView로 나가는 모든 절대 경로는 동일 serializer를 통과한다.
- Actual: 일부 응답은 canonicalize 결과의 `\\?\` 장치 표기를 노출할 수 있다.
- Impact: 속성 UI에 내부 namespace가 표시되고, 반환 경로를 재사용하는 향후 호출은 IPC 입력 검증에서 거부될 수 있다.
- Suggested Fix: 모든 boundary DTO와 command 반환에 `path_for_webview`를 적용하고 계약 테스트를 추가한다.
- Re-audit Method: rename/create/properties/search progress의 DOS·UNC 출력 테스트.
- Owner: Coder

## 5. Pass 2 — Debug / Engineering Quality Findings

### [R5-DBG-F001] 가상 목록 keyboard 이동이 렌더 범위를 넘지 못함

- Pass: Debug
- Pattern: UI accessibility / virtualization
- Area: FilePane / GalleryView
- Severity: Major
- Status: Needs Fix
- Summary: keyboard 이동이 현재 렌더된 option DOM만 대상으로 하거나 다음 index를 렌더하도록 scroll하지 않는다.
- Evidence:
  - Gallery: `src/components/GalleryView.svelte:127-147`
  - FilePane: `src/components/FilePane.svelte:204-220`
  - 브라우저 재현: 왼쪽 gallery의 마지막 렌더 option `fixture-000023.txt`에서 `ArrowRight` 후 active option이 그대로 `fixture-000023.txt`에 남음
- Expected: 100k 가상 목록에서도 Arrow 키가 논리 index를 갱신하고 필요한 scroll/render 후 대상에 focus한다.
- Actual: Gallery는 현재 DOM option 배열에서 clamp한다. FilePane은 offscreen index를 설정하지만 scroll하지 않아 querySelector 대상이 존재하지 않을 수 있다.
- Impact: 기본 접근성은 개선됐지만 긴 목록을 keyboard만으로 끝까지 탐색할 수 없다.
- Suggested Fix: focused logical index를 상태로 관리하고 `scrollTo` 후 다음 render tick에서 focus한다. Gallery는 전체 index와 column count를 사용한다.
- Re-audit Method: 첫 항목에서 1,000회 Arrow 이동, viewport 경계 전후 focus/scroll/aria-selected 연속성을 검증한다.
- Owner: Coder

### [R5-DBG-F002] release 전용 clippy gate가 실패함

- Pass: Debug
- Pattern: `BUILD-001`
- Area: release CI
- Severity: Minor
- Status: Needs Fix
- Evidence: `cargo clippy --release --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`가 `main.rs:887`의 `unused_mut`, `useless_vec`로 실패한다.
- Expected: release-only `cfg` 경로도 무경고 품질 gate를 통과한다.
- Actual: 현재 CI는 debug clippy만 실행해 release 전용 경고를 놓친다.
- Suggested Fix: cfg별 roots 구성을 경고 없이 작성하고 CI에 release clippy 또는 release check를 추가한다.
- Re-audit Method: 동일 release clippy 명령 통과.
- Owner: Coder

## 6. Pass 3 — Security Findings

### [R5-SEC-F001] Home scope는 renderer compromise 위험을 제거하지 않음

- Pass: Security
- Pattern: `SEC-004`, `SEC-005`
- Area: Tauri WebView path scope
- Severity: Major
- Status: Needs Human Risk Acceptance or Stronger Scope
- Summary: `AR-001`은 전체 디스크 위험을 기술적으로 제거했다고 닫았지만 Home 아래의 민감 파일은 여전히 모든 허용 command로 접근 가능하다.
- Evidence:
  - `docs/security/accepted_risks.md:8-40`
  - `src-tauri/src/main.rs:882-899`
  - Home에는 일반적으로 `.ssh`, AppData, 브라우저/개발 도구 프로필, 토큰·설정 파일이 존재할 수 있다.
- Expected: 잔여 renderer 위험을 owner·재검토일과 함께 수용하거나 user-selected session grant 및 민감 하위 경로 deny 정책을 적용한다.
- Actual: scope는 축소됐지만 위험 owner를 “해당 없음”으로 두고 완화 완료로 처리한다.
- Impact: renderer가 손상되면 사용자 Home 범위의 중요한 파일을 읽기·변경·삭제할 수 있다.
- Suggested Fix: 최소한 WebView/브라우저 프로필, 키·토큰 경로 deny를 검토하고, 장기적으로 OS picker 기반 session grant를 사용한다. 남는 위험은 정식 Accepted Risk로 기록한다.
- Re-audit Method: 민감 경로 deny fixture, 선택 루트 grant, 비선택 Home 경로 거부, 승인 기록을 확인한다.
- Owner: Human / Security

### [R3-SEC-F001 Re-audit #3] exact nested symlink 행동 증거가 여전히 없음

- Pass: Security
- Pattern: `SEC-004`
- Area: recursive path boundary
- Severity: Major
- Status: Partially Verified
- Evidence: child `symlink_metadata`·reparse 판정과 실제 reparse 테스트는 통과했으나 exact nested file symlink ignored 테스트는 OS 권한 1314로 실행되지 못했다.
- Expected: file symlink, directory symlink, junction의 copy/search/archive 차단을 실제 fixture로 증명한다.
- Actual: 구현 논리는 정렬됐지만 필수 행동 fixture 한 종류가 계속 제외된다.
- Suggested Fix: Developer Mode 또는 symlink 권한이 사전 제공된 격리 CI에서 해당 ignored 테스트를 필수 실행한다. 보안 설정을 감사 중 임의 변경하지 않는다.
- Re-audit Method: 세 link 유형의 외부 파일 미포함과 명시적 오류를 확인한다.
- Owner: Coder / Auditor

### 공급망 참고

- npm/RustSec 취약점 0건.
- cargo-audit warning 21건은 별도 의존성 정책에서 추적해야 한다.

## 7. Cross-Pass Conflicts

### [R5-XPF-F001] 보안 scope 축소와 제품 정체성이 충돌함

- Related Findings: `R5-IMP-F001`, `R5-SEC-F001`
- Conflict: Home-only는 공격 범위를 줄이지만 핵심 외부 드라이브 기능을 제거하며 Home 민감 데이터 위험도 남긴다.
- Resolution: 감사자가 임의로 선택할 문제가 아니다. OS picker/session grant 또는 Home-only 제품 재정의 중 인간 결정을 요구한다.
- Gate Impact: HOLD — Human Review Required

### [R5-XPF-F002] 자동 접근성 테스트 PASS와 실제 virtual boundary 실패가 충돌함

- Related Findings: `R5-DBG-F001`
- Conflict: 정적/가시 범위 keyboard 테스트는 통과하지만 offscreen 이동은 실제 브라우저에서 실패한다.
- Resolution: 현재 테스트를 PASS 증거로 확장하지 않고 viewport boundary 행동 테스트를 추가한다.
- Gate Impact: Major Needs Fix

## 8. 확인된 해소 항목

- FilePane copy/move job별 진행·취소·staging 격리
- archive enumeration listener와 DOM 상태 변환 코드
- FileOpProgress async listener cleanup
- 기본 role/name/tabindex/Space/Enter/Arrow semantics
- UNC extended path와 260자 초과 loopback fixture
- 5개 로케일 UI 경계
- debug 품질·보안 gate
- 현재 개발 장비의 100k × 2 gallery 60.7 FPS 단일 관측

## 9. 제외 범위와 미검증

- archive event→Tauri DOM 실제 E2E
- ScanView/FolderTree 장시간 copy/move cancel UX
- exact nested symlink fixture
- NSIS/Portable 최종 패키징
- 성능 수치의 반복 측정·최소 보장
- Home-only scope 또는 외부 drive grant에 대한 인간 제품 결정

## 10. 4단계 로드맵 판정

| 단계 | 판정 | 근거 |
|---|---|---|
| Step 1 정합성 | FAIL | Home scope와 핵심/공개 문서 충돌, 일부 job consumer·path serialization 불완전 |
| Step 2 위험요소 | HOLD | Home 민감 경로 잔여 위험, exact symlink 미검증 |
| Step 3 아키텍처 | FAIL | virtual keyboard 경계 실패, release clippy 미포함 |
| Step 4 로드맵 | HOLD | 인간 제품 결정과 미완료 E2E/패키징 필요 |

## 11. PASS 전 필수 조치

1. Home-only 제품과 external-drive session grant 중 인간 제품 결정을 확정한다.
2. 잔여 Home renderer 위험을 정식 수용하거나 민감 경로 deny/session grant로 축소한다.
3. ScanView·FolderTree copy/move에 진행·취소 UI를 연결한다.
4. 가상 FilePane/Gallery의 offscreen keyboard navigation을 구현한다.
5. exact symlink fixture를 권한 있는 CI에서 필수 실행한다.
6. 모든 WebView 경로 응답에 공통 serializer를 적용한다.
7. release clippy를 수정하고 CI에 추가한다.
8. archive DOM E2E, 패키징, 반복 성능 검증을 완료한다.

## 12. 최종 결정

**HOLD — Human Review Required**

기술적 품질은 이전 감사보다 크게 개선됐지만, 제품 핵심 범위를 바꾸는 Home scope 결정과 잔여 보안 위험은 감사 AI가 단독으로 승인할 수 없다. 또한 job 소비자 누락과 virtual keyboard 경계 실패가 실제 기능 결함으로 남아 있다. 따라서 PASS 또는 PASS WITH KNOWN RISKS로 승격하지 않는다.

## 13. Coder Handoff

`C:/LocalDev/rust/MDI_Cleaner/docs/audit/audit_report_5.md`의 5차 재감사 finding을 `spec.md`와 실제 코드에 대조한다. 먼저 인간 제품 책임자가 Home-only 또는 OS picker 기반 external-drive grant를 결정해야 한다. 이후 모든 copy/move consumer, virtual keyboard navigation, WebView path serializer, release clippy를 수정하고 exact symlink·archive·패키징 E2E 증거를 기록한다.

---

## 14. 수정 후 결과 — 2026-08-18

인간 제품 책임자는 **external-drive session grant**를 선택했다. 상세 구현·행동·패키징 증거는 `docs/audit/re_audit_6_execution_log.md`에 기록했다.

- R5-IMP-F001: Verified
- R5-IMP-F002: Verified
- R5-IMP-F003: Verified
- R5-DBG-F001: Verified
- R5-DBG-F002: Verified
- R5-SEC-F001: Mitigated by Session Grant
- R3-SEC-F001: Partially Verified — exact file/directory symlink fixture는 OS error 1314

제품 결정과 Major 구현 finding은 닫혔다. exact symlink 권한 fixture와 NSIS 실제 설치·제거 smoke는 환경·운영 검증 항목으로 남는다.
