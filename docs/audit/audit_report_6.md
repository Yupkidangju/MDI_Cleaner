# D3D 통합 재감사 리포트 — 6차

- 감사일: 2026-08-18
- 기준 리포트: `docs/audit/audit_report_5.md`
- 감사 유형: 변경 없음 재감사
- 최종 판정: **HOLD — Human Review Required**

## 0. 요약

5차 감사 이후 관련 구현 파일이 변경되지 않았다. `src-tauri/src/main.rs`, GalleryView, ScanView, FolderTree의 수정 시각이 `audit_report_5.md` 작성 시각보다 이전이며 새 remediation 문서나 실행 로그도 없다. 따라서 5차 finding을 해소할 새 증거가 없다.

현재 품질 게이트는 다시 통과했다. Node 테스트 18건, Rust 테스트 24건, 프런트 빌드, cargo check/fmt/debug clippy, npm audit, cargo-audit가 성공했다. 다만 Rust 테스트 2건은 계속 ignored 상태이고, release clippy는 이전과 동일하게 실패한다.

5차의 열린 finding은 그대로 유지한다.

| Pass | Major | Minor |
|---|---:|---:|
| Implementation Compliance | 2 | 1 |
| Debug / Engineering Quality | 1 | 1 |
| Security | 2 | 0 |
| 합계 | 5 | 2 |

## 1. 재실행 결과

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

## 2. 변경 없음 Finding 매핑

### [R5-IMP-F001] Home scope 축소와 핵심 제품 범위 충돌

- Severity: Major
- Status: Needs Spec Clarification / Human Review Required
- Re-audit Result: **Unchanged**
- Evidence: release는 Home scope를 강제하지만 `spec.md` 상위 목표, README, designs, implementation summary는 드라이브/NAS/백업 스토리지 지원을 계속 약속한다.
- Required Decision: Home-only 제품으로 공식 축소할지, OS picker 기반 external-drive session grant를 구현할지 인간 제품 결정이 필요하다.

### [R5-IMP-F002] ScanView·FolderTree copy/move 진행·취소 소비자 누락

- Severity: Major
- Status: Needs Fix
- Re-audit Result: **Unchanged**
- Evidence: 두 컴포넌트는 `jobId`를 backend에 전달하지만 job 상태를 보존하거나 `FileOpProgress`를 렌더링하지 않는다.
- Required Fix: 중앙 작업 manager 또는 각 진입점의 진행·취소 UI가 필요하다.

### [R5-IMP-F003] 일부 WebView 경로 응답 serializer 누락

- Severity: Minor
- Status: Needs Fix
- Re-audit Result: **Unchanged**
- Evidence: rename/create/properties/search-progress의 일부 반환 경로가 `path_for_webview`를 거치지 않는다.

### [R5-DBG-F001] 가상 목록 offscreen keyboard 이동 실패

- Severity: Major
- Status: Needs Fix
- Re-audit Result: **Unchanged**
- Evidence: Gallery는 현재 DOM option 배열에서 이동을 clamp하고 FilePane은 다음 논리 index를 scroll/render하지 않는다. 5차 브라우저 재현에서 마지막 가시 option 이후 포커스가 같은 항목에 남았다.

### [R5-DBG-F002] release clippy 실패

- Severity: Minor
- Status: Needs Fix
- Re-audit Result: **Reproduced**
- Evidence: `main.rs:887`의 release-only `unused_mut`, `useless_vec`가 `-D warnings`를 차단한다.

### [R5-SEC-F001] Home scope의 renderer 잔여 위험

- Severity: Major
- Status: Needs Human Risk Acceptance or Stronger Scope
- Re-audit Result: **Unchanged**
- Evidence: Home scope는 전체 디스크보다 좁지만 `.ssh`, AppData, 브라우저·개발 도구 프로필과 같은 민감 파일 접근 가능성을 남긴다. `AR-001`은 위험 owner를 두지 않고 제거 완료로 처리한다.

### [R3-SEC-F001 Re-audit #4] exact nested symlink 행동 미검증

- Severity: Major
- Status: Partially Verified
- Re-audit Result: **Unchanged**
- Evidence: exact symlink 테스트는 계속 ignored이며 실행 환경의 권한 1314 때문에 행동 증거가 없다.

## 3. Cross-Pass Conflict

### [R6-XPF-F001] 반복 재감사와 무변경 작업 트리

- Conflict: 동일 finding에 대한 수정 없이 재감사만 반복됐다.
- Diagnosis: 구현 난이도보다 인간 제품 결정과 후속 코드 변경 부재가 원인이다.
- Resolution: 추가 재감사 전에 `R5-IMP-F001`의 제품 결정을 확정하고 실제 remediation을 수행한다.
- Gate Impact: HOLD

## 4. 제외 범위

- 변경이 없어 5차에서 이미 확인한 browser harness와 Tauri E2E를 반복하지 않았다.
- archive event DOM E2E, ScanView/FolderTree cancel UX, exact symlink, 패키징은 여전히 미검증이다.
- 성능 60.7 FPS는 기존 단일 장비 관측값이며 최소 보장이 아니다.

## 5. 최종 결정

**HOLD — Human Review Required**

자동 품질 게이트 통과는 유지되지만 제품 범위·보안 결정을 포함한 Major 5건이 남아 있다. 관련 변경 없이 재감사를 반복해도 판정은 바뀌지 않는다.

## 6. Coder Handoff

`C:/LocalDev/rust/MDI_Cleaner/docs/audit/audit_report_6.md`와 `audit_report_5.md`를 함께 확인한다. 먼저 인간 제품 책임자가 Home-only 또는 external-drive session grant 방향을 확정해야 한다. 그 후 ScanView/FolderTree job UI, virtual keyboard navigation, WebView path serializer, release clippy를 수정하고 exact symlink·archive·패키징 증거를 추가한 뒤 재감사를 요청한다.

---

## 7. 수정 후 결과 — 2026-08-18

무변경 반복 상태를 종료했다. 제품 책임자가 **external-drive session grant**를 확정했고 실제 remediation과 실행 로그를 추가했다.

| 항목 | 수정 후 상태 |
|---|---|
| 제품 scope/session grant | Verified |
| ScanView·FolderTree job UI | Verified |
| WebView path serializer | Verified |
| virtual offscreen keyboard | Verified |
| release clippy/CI | Verified |
| archive event→DOM·cancel rollback | Verified |
| release raw/NSIS 패키징 | Built, raw smoke Verified |
| exact file/directory symlink | Environment Blocked — OS error 1314 |

상세 수치·해시·fixture 정리는 `docs/audit/re_audit_6_execution_log.md`를 따른다. 관리자 또는 Developer Mode가 필요한 exact symlink 테스트와 NSIS 실제 설치·제거는 잔여 검증 항목이다.
