# Sub Audit Report

## 1. Audit Metadata

- Audit Turn: Multi-audit turn 2 / A06
- Perspective: 릴리스, 빌드·패키징, CI 품질 게이트, 공급망 증거
- User Goal: `$multi-audit 전체 기능 검사`에서 현재 Windows/Tauri 릴리스의 재현성·설치 안전성·승인 만료·공급망 증거를 독립 점검
- Audit Basis: Standard-backed / Goal-driven
- Standard Path: `C:\LocalDev\rust\MDI_Cleaner\AI_AUDIT_DOC_STANDARD.md`; `C:\Users\temp\.codex\skills\multi-audit\references\report-contract.md`
- Snapshot: HEAD `37b2a7d77f82ef49dc970e704d56c5174b7802d7`, 감사일 `2026-09-08`, 대상은 Windows x64 Tauri 앱
- 판단 범위: 소스·설정·테스트·문서 정합성은 정적 증거로, 실행 산출물은 체크인된 artifact의 시각·해시·상태로 구분했다.

## 2. Assigned Scope

- `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `tauri.conf.json`
- `.github/workflows/quality.yml`, `BUILD_GUIDE.md`, `build.ps1`
- package smoke, lifecycle/concurrency, physical-gate, release-chain, worktree-hash 하네스
- 버전 동기화, CI gate, 설치/제거 실패 안전성, artifact hash/time chain, verified-delete 승인 만료
- RustSec/npm 감사 정책과 Windows target reachability/provenance
- 파일안전성 cleanup 스크립트의 경로·reparse 경계(A02/A03과 독립적인 정적 확인)

## 3. Excluded and Uninspected Scope

- `docs/audit/**`, `docs/multi_audit/1/**` 및 다른 감사 보고서/부모 결론은 읽지 않았다. 허용된 `docs/security/accepted_risks.md`, `docs/security/dependency_advisories.md`와 현재 artifact JSON만 읽었다.
- 소스/config/test/doc 수정 없음. 지정한 보고서 파일만 생성한다.
- `npm test`는 메인 감사자가 담당하므로 재실행하지 않았다.
- 빌드, installer 실행, GUI/WinApp 조작, physical fixture/USB gate 실행은 하지 않았다. 기존 build log와 package/physical artifact는 read-only로 확인했다.
- 네트워크 조회는 하지 않았다. `cargo audit --no-fetch`로 로컬 advisory DB를 사용한 결과만 참고했으며 DB freshness는 증명하지 않는다.
- `node_modules`, `dist`, `src-tauri/target`은 생성물로서 직접 구현 감사에서 제외하되, lock/engine 및 artifact hash 확인에 필요한 메타데이터만 읽었다.

## 4. Evidence Examined

### 통제 문서·매니페스트

- `AGENTS.md`, `AI_AUDIT_DOC_STANDARD.md`, report contract
- `spec.md` 16/빌드·테스트·공급망 게이트(1086–1093), `BUILD_GUIDE.md` 1차 재현 계약 및 R14 release chain(134–142, 261–265)
- `package.json`(version `2.1.0-alpha.7`), `package-lock.json`(lockfile v3/root `2.1.0-alpha.7`), `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `src-tauri/tauri.conf.json`
- `docs/security/accepted_risks.md`의 verified-delete 승인 및 만료 기록, `docs/security/dependency_advisories.md`의 warning/provenance 정책

### CI·하네스·스크립트

- `.github/workflows/quality.yml`
- `build.ps1`, `scripts/test-r14-release-chain.ps1`, `scripts/test-package-smoke.ps1`, `scripts/get-worktree-evidence-hash.ps1`
- `scripts/test-r8-lifecycle-e2e.ps1`, `scripts/test-r11-concurrent-e2e.ps1`, `scripts/test-r11-grant-stability.ps1`, `scripts/test-r13-physical-gates.ps1`, `scripts/test-r14-multibatch-e2e.ps1`, `scripts/test-tauri-e2e.ps1`
- `tests/project-contracts.test.mjs`, `tests/performance-budget.test.mjs`, `scripts/check-bundle-budget.mjs`

### Read-only artifact·명령 증거

- `artifacts/release-r14-final-pass/latest.json` 및 run `release-20260831-231454-005/result.json`, build log: `status=passed`, build 2026-08-31 23:14:54–23:16:15 +09:00, approval 당시 유효, Portable SHA-256 `61BD1C54...97A04`, NSIS SHA-256 `13773BA9...3A91E`.
- 같은 package smoke artifact는 `portableSha256`와 `installedExeSha256`가 각각 `61BD1C54...97A04`와 `B3AAA75A...29149`로 다르지만, 동일 크기라는 이유로 통과했다.
- `artifacts/physical-gates-r13/latest.json`: 실제 USB/Removable D:에서 3개 gate, `testExitCode=0`, `allGatesPassed=true`, USB/local cleanup true. 이는 historical runtime/physical evidence이며 재실행 증거가 아니다. 이전 `inventory.json`의 no-device blocked 상태와 혼동하지 않았다.
- `cargo metadata --manifest-path src-tauri/Cargo.toml --locked --no-deps --format-version 1`: exit 0, root `mdi-cleaner-backend 2.1.0-alpha.7`.
- `cargo tree --manifest-path src-tauri/Cargo.toml --locked --target x86_64-pc-windows-msvc -e normal`: exit 0, 803 lines; 출력의 GTK/GLib/ATK/GDK/WebKit 항목 0건.
- `cargo audit --no-fetch --json --target-arch x86_64 --target-os windows --file src-tauri/Cargo.lock`: `vulnerabilities.count=0`, `unmaintained=17`, `unsound=3`, 합계 warning 20. `database.last-updated=null`이므로 최신 advisory DB라는 증거는 아니다.
- 대상 PowerShell 10개 AST parse: 모두 syntax errors `0`.
- read-only worktree hash 재계산: 현재 `EBABB05D...69083`, 197 entries; historical release artifact `6BD180C7...20D60`, 195 entries, `sameHash=false`. 현재 감사 산출물이 추가된 worktree와 8월 release artifact가 같다고 주장하지 않는다.

## 5. Findings

### [A06-F001] verified-delete 승인 만료 후 historical artifact를 현재 release로 재사용할 수 없음

- Trigger: 현재 시각이 승인 만료일 이후이거나, 만료 전 생성된 output을 현재 worktree의 release로 재사용할 때
- Pattern: `SEC-002`, `BUILD-001`
- Area: 승인 만료, release eligibility, artifact freshness
- Severity: Major
- Status: Confirmed / Needs Fix / Hold
- Summary: verified-delete Accepted Risk는 2026-08-31 23:59:59 +09:00에 만료됐다. R14 artifact의 `approvalValidAtArtifactCreation=true`는 2026-08-31 생성 순간만 증명하며, 2026-09-08 현재 승인 유효성을 연장하지 않는다. 현재 worktree hash도 historical artifact와 다르다.
- Evidence: `docs/security/accepted_risks.md:63-67`; `scripts/test-r14-release-chain.ps1:4,34-45`; `artifacts/release-r14-final-pass/latest.json:2-4,8-10,20-29`; read-only hash 비교 결과 `197/195 entries`, hash 불일치.
- Expected Basis: `spec.md:1088-1089`, `BUILD_GUIDE.md:261-265`, `AI_AUDIT_DOC_STANDARD.md` Section 8–9/`SEC-002`: 만료 후에는 재승인 또는 object pinning 없이는 release할 수 없다.
- Actual: 과거 Portable/NSIS는 승인 창 안에서 만들어졌지만, 현재 재사용 가능한 새 승인·object pinning·현재 worktree에 대한 release artifact는 없다. release wrapper의 기본값은 만료일을 이미 과거로 고정하고 있어 신규 실행은 fail-closed 해야 한다.
- Impact: 현재 배포에 대해 PASS 또는 승인된 destructive-delete risk를 주장할 수 없다. 과거 artifact의 정상 smoke 결과가 현재 release 자격을 대체하지 않는다.
- Suggested Action: 인간 보안 책임자의 새 승인 기록 또는 기술적 object pinning을 먼저 확정하고, 새 승인 범위·만료·worktree/source/package hash를 포함한 release chain을 재생성한다. 만료 artifact는 historical archive로만 표시한다.
- Re-audit Method: 새 ledger의 owner/scope/expiry를 확인하고, 승인 만료 전·후에 R14 wrapper가 각각 통과/비제로 실패하는지 확인한 뒤 current worktree hash와 Portable/NSIS/설치본 hash를 같은 run에서 대조한다.
- Owner: Human / Release owner
- Confidence: High
- False-positive rebuttal: artifact가 만료 전에 생성됐다는 사실과 `approvalValidAtArtifactCreation=true`는 확인했다. 그러나 ledger가 명시한 release 효과의 시간 범위가 끝났으므로 현재 재사용 가능하다는 반증은 아니다.
- Notes: historical packaging/runtime evidence와 현재 release decision을 분리했다.

### [A06-F002] `ApprovalExpiresAt`가 호출자 입력으로 덮어써져 승인 만료 gate를 우회할 수 있음

- Trigger: `scripts/test-r14-release-chain.ps1 -ApprovalExpiresAt <future timestamp>`처럼 ledger와 무관한 미래 만료일을 전달할 때
- Pattern: `SEC-002`
- Area: approval provenance, fail-closed release gate
- Severity: Major
- Status: Confirmed / Needs Fix / Hold
- Summary: release-chain은 승인 만료일의 출처나 서명을 검증하지 않고 public parameter를 그대로 신뢰한다. 기본값은 안전하지만 caller가 미래 값을 주면 만료된 Accepted Risk를 다시 유효한 것으로 계산할 수 있다.
- Evidence: `scripts/test-r14-release-chain.ps1:1-4`에서 `[DateTimeOffset]$ApprovalExpiresAt` 공개; `:34-45`에서 현재 시각 및 artifact `LastWriteTime`을 caller 값과만 비교. `docs/security/accepted_risks.md:63-66`은 만료 후 재승인/object pinning을 요구하지만 parameter를 승인 수단으로 정의하지 않는다.
- Expected Basis: `AI_AUDIT_DOC_STANDARD.md` `SEC-002`, Phase gate rules: 개발/운영 우회는 코드에서 자동 차단되고 hard boundary는 외부 문자열 하나로 완화되지 않아야 한다.
- Actual: expiry parameter와 human-approved ledger의 일치, 승인자·scope·artifact hash binding이 없다.
- Impact: 만료된 filesystem risk를 승인된 상태로 가장해 package/release gate를 통과시킬 수 있다. 이는 승인 hard boundary의 실질적 우회다.
- Suggested Action: parameter override를 제거하거나, 승인 ledger를 기계적으로 읽어 owner/decision/scope/expiry를 검증하고 ledger digest를 artifact에 결합한다. 승인 만료 후에는 future CLI argument만으로 통과하지 않도록 한다.
- Re-audit Method: 만료 ledger + 미래 `ApprovalExpiresAt` 입력을 주어 여전히 비제로 실패하는지 확인하고, 갱신된 승인 record와 일치하는 경우에만 artifact hash chain이 통과하는지 검증한다.
- Owner: Architect / Human security owner
- Confidence: High
- False-positive rebuttal: 기본값이 2026-08-31로 고정되어 정상 호출은 fail-closed다. 하지만 사용자가 바꿀 수 있는 같은 parameter가 그 보호를 제거하므로 기본값만으로는 반증되지 않는다.
- Notes: build/installer를 실행하지 않고 source-level gate만 판정했다.

### [A06-F003] CI package-smoke 경로가 R14 release-chain과 승인/hash gate를 우회함

- Trigger: `.github/workflows/quality.yml`의 `package-smoke` job이 output EXE를 직접 빌드·업로드할 때
- Pattern: `BUILD-001`, `IMP-003`, `SEC-002`
- Area: CI release path, artifact eligibility
- Severity: Major
- Status: Confirmed / Needs Fix / Hold
- Summary: CI는 `build.ps1 -Type all`과 `test-package-smoke.ps1`을 실행하지만 R14 release-chain을 호출하지 않는다. 따라서 worktree hash, main.rs hash, 승인 만료, build-log hash를 함께 보존하는 경로가 없고, output EXE를 CI artifact로 직접 업로드한다.
- Evidence: `.github/workflows/quality.yml:75-105`에는 `build.ps1`, package smoke, `output/*.exe` upload만 있고 `test-r14-release-chain.ps1`/`ApprovalExpiresAt` 호출이 없다. 대응 chain은 `scripts/test-r14-release-chain.ps1:28-77`에 별도로 존재한다. `spec.md:1089-1090`은 current source/hash와 package/install cleanup chain 및 CI package smoke를 요구한다.
- Expected Basis: `BUILD_GUIDE.md:261-265`, `spec.md:1086-1090`: release 산출물은 같은 실행 chain의 source/worktree/package/install 증거와 승인 유효성을 가져야 한다.
- Actual: CI job은 smoke pass와 EXE를 남기지만 release-chain artifact metadata가 없고, job이 release artifact인지 QA-only인지도 명시하지 않는다.
- Impact: 승인 만료 이후에도 CI에서 만들어진 EXE가 release 산출물로 오인될 수 있고, 재현 가능한 source/package provenance가 끊긴다.
- Suggested Action: release 전용 job에서 R14 chain을 호출하고 그 run directory만 publish/업로드하거나, 현재 job 산출물을 명시적으로 non-release QA artifact로 표시·차단한다. 승인 검증과 hash manifest를 CI artifact에 포함한다.
- Re-audit Method: workflow 정적 검토 후 CI에서 job이 chain metadata와 non-zero failure를 보존하는지, 만료 승인 상태에서 package upload가 차단되는지 확인한다.
- Owner: Architect / Release owner
- Confidence: High
- False-positive rebuttal: package-smoke가 QA-only job일 수 있다. 그러나 현재 job은 `output/*.exe`를 업로드하고 non-release 표시나 publish 차단이 없으므로, 그 의도를 문서·workflow에서 분리하지 않는 한 release 경로 우회가 해소되지 않는다.
- Notes: CI source evidence와 historical runtime artifact를 혼합하지 않았다.

### [A06-F004] Portable와 설치된 EXE의 payload hash가 다른데 package gate가 통과함

- Trigger: R14 positive package smoke에서 설치본 hash가 Portable hash와 다를 때
- Pattern: `BUILD-001`, `IMP-003`
- Area: package payload identity, artifact hash chain
- Severity: Major
- Status: Confirmed / Needs Fix (원인 Needs Clarification)
- Summary: historical positive artifact는 같은 `2.1.0-alpha.7`, 같은 12,590,080 bytes인 Portable/installed executable을 기록하지만 SHA-256은 다르다. smoke는 hash가 존재하는지만 확인하고 equality를 검사하지 않아 `status=passed`가 됐다.
- Evidence: `artifacts/release-r14-final-pass/latest.json:39-50`의 `installedExeSize=portableSize`, `portableSha256=61BD1C54...97A04`, `installedExeSha256=B3AAA75A...29149`; `scripts/test-package-smoke.ps1:72-76,99-119`는 installed hash를 계산·기록하지만 size/version만 비교; `scripts/test-r14-release-chain.ps1:56-58`는 installed hash 비어 있지 않은지만 확인. `BUILD_GUIDE.md:109,118-119`는 Portable를 raw `mdi-cleaner-backend.exe` 복사본으로 정의한다.
- Expected Basis: `spec.md:1089`의 설치본 SHA-256 chain과 `BUILD_GUIDE.md:118-119`의 raw payload 정의. byte-level 변환이 의도라면 변환 규칙과 기대 hash가 문서·gate에 있어야 한다.
- Actual: size/version/start/cleanup은 통과했지만 installer가 동일 raw payload를 설치했는지 증명하지 못한다. 왜 hash가 다른지 문서화된 installer transformation도 없다.
- Impact: stale 또는 변형된 실행 파일이 정상 설치된 것으로 기록될 수 있고, source→Portable→NSIS→installed provenance가 끊긴다.
- Suggested Action: raw executable 동일성이 계약이면 installed hash equality를 hard assertion으로 추가한다. NSIS가 의도적으로 파일을 변환한다면 변환 단계·입력/출력 hash·서명 주체를 명시하고 그 기대 hash를 gate에 고정한다.
- Re-audit Method: 새 패키지에서 target raw/Portable/NSIS payload/installed exe를 각각 SHA-256으로 비교하고, mismatch 시 package smoke가 비제로 실패하는지 확인한다.
- Owner: Coder / Release owner
- Confidence: High (mismatch와 missing assertion); Medium (NSIS가 변환하는 정확한 원인)
- False-positive rebuttal: installer metadata 또는 signing 때문에 byte difference가 의도일 가능성은 열어 둔다. 그렇더라도 현재 문서·코드에는 그 예외와 검증 기준이 없으므로 `passed`는 identity 증거가 아니다.
- Notes: 설치본 자체는 현재 workspace에 남아 있지 않아 runtime 원인을 단정하지 않고, historical artifact의 불일치와 gate 공백만 확정했다.

### [A06-F005] registry 생성 전 설치 실패에서 cleanup을 성공으로 오판할 수 있음

- Trigger: NSIS가 파일을 일부 복사한 뒤 registry entry를 쓰기 전에 실패하거나, uninstall entry/path를 만들지 못한 채 종료될 때
- Pattern: `TEST-001`, `BUILD-001`
- Area: install/remove failure safety, package smoke false-negative
- Severity: Major
- Status: Confirmed / Needs Fix
- Summary: package smoke의 finally cleanup은 registry에서 `InstallLocation`을 찾는 경우에만 uninstaller를 실행하고 설치 위치를 검사한다. registry가 없는 부분 설치에서는 위치를 알 수 없는데도 loop 조건이 즉시 끝나 `registryRemoved=true`, `installDirectoryRemoved=true`가 될 수 있다.
- Evidence: `scripts/test-package-smoke.ps1:82-97`에서 `$cleanupEntry`가 없으면 `$installLocation`은 빈 문자열로 남고, `:90-96`의 `($installLocation -and Test-Path ...)`가 false여서 residue를 찾지 않는다. `:99-123`은 그 두 flag만으로 cleanup을 성공으로 보고하고, CI의 failure check도 `.github/workflows/quality.yml:93-96`에서 두 flag만 검사한다.
- Expected Basis: `spec.md:1089`, `BUILD_GUIDE.md:119,127-132`: install/start/uninstall과 failure cleanup은 실제 registry·설치 폴더 잔여물까지 검증해야 한다. `TEST-001`은 과거/구체적 failure mode 회귀를 요구한다.
- Actual: R14가 검증하는 injected failure는 registry가 이미 존재하는 `:78` 이후 경로뿐이다. pre-registry partial install, missing uninstaller, non-zero uninstall exit를 직접 잠그는 검증이 없다.
- Impact: 설치 폴더/실행 파일 잔여물이 남아 후속 smoke 오염, 사용자 디스크 잔여, 잘못된 release PASS를 만들 수 있다.
- Suggested Action: 실행별 고유 install root를 installer에 지정하거나 설치 전후 알려진 후보 root를 보존해 registry가 없어도 검사한다. unknown location은 `true`로 채우지 말고 Hold/fail한다. uninstaller exit code를 요구하고 pre-registry copy failure·uninstaller failure를 별도 주입한다.
- Re-audit Method: pre-registry partial-copy, registry-present uninstall failure, process-lock failure를 각각 주입하고 registry·install root·파일 목록이 0 residue인지 확인한다.
- Owner: Coder / Release owner
- Confidence: High
- False-positive rebuttal: existing R14 artifact의 post-install injected failure는 registry와 install directory cleanup이 true임을 보여 준다. 그러나 그것은 registry 부재 분기를 실행하지 않으므로 이 finding을 반증하지 않는다.
- Notes: 현재 installer를 실행하지 않고 control-flow만 판정했다.

### [A06-F006] RustSec CI에 target reachability·warning provenance를 저장하는 명시적 단계가 없음

- Trigger: lockfile에 Windows 비도달/빌드 전용 warning과 shipped runtime warning이 함께 있을 때, CI가 단일 RustSec action만 실행할 때
- Pattern: `SEC-006`, `DEP-001`
- Area: scanner scope, dependency advisory provenance
- Severity: Major
- Status: Confirmed / Needs Fix
- Summary: 보안 정책은 Windows target tree, reverse dependency path, `cargo audit --json` warning 수를 같은 실행 로그에 남긴다고 선언하지만 workflow에는 `cargo tree --target`, `cargo audit --json`, warning triage 결과 또는 upload 단계가 없다.
- Evidence: `.github/workflows/quality.yml:37-40`은 `rustsec/audit-check@v2`와 working directory만 선언한다. `docs/security/dependency_advisories.md:8-9,20-22,26-34`는 target reachability와 reverse tree/JSON warning 보존을 요구한다. 독립 read-only `cargo tree --locked --target x86_64-pc-windows-msvc -e normal`은 GTK 계열 0건을 보였지만, 같은 lockfile에 대한 `cargo audit --no-fetch --json --target-arch x86_64 --target-os windows`는 0 vulnerability 외에 unmaintained 17, unsound 3 warning을 반환했고 DB `last-updated`는 null이었다.
- Expected Basis: `AI_AUDIT_DOC_STANDARD.md` `SEC-006`: shipped/non-shipped scope와 rule provenance가 모두 재현 가능해야 한다. 프로젝트 security policy line 34의 명시적 CI 계약도 기준이다.
- Actual: action 내부 동작만으로 target graph와 warning provenance를 재현할 수 없고, workflow가 machine-readable evidence를 보존하지 않는다. cargo audit의 target option 자체도 dependency reachability tree를 대체하지 않는다.
- Impact: GTK/GLib/build-time warning을 허용한 이유와 실제 Windows shipped graph를 reviewer가 같은 CI run에서 재검증할 수 없다. target 추가·lock 갱신 시 warning이 조용히 release로 이동할 수 있다.
- Suggested Action: CI에 target-specific `cargo tree`/reverse tree와 `cargo audit --json` 단계를 추가하고 JSON/log를 artifact로 보존한다. warning마다 advisory ID, package path, shipped 여부, owner, expiry/review date를 기계적으로 검증하며 advisory DB freshness도 기록한다. action ref도 고정한다.
- Re-audit Method: clean CI run에서 target graph, audit JSON, triage manifest의 hash/시각이 같은 run ID에 묶이고, vulnerability는 non-zero, 허용 warning은 ledger와 exact path가 일치하는지 확인한다.
- Owner: Architect / Security owner
- Confidence: High
- False-positive rebuttal: `rustsec/audit-check@v2`가 내부적으로 audit를 수행할 가능성은 인정한다. 그러나 현재 workflow source에는 target graph/reverse path/JSON output/보존 경로가 선언되지 않아 정책이 요구하는 독립 재현 증거는 없다.
- Notes: local `--no-fetch` 결과는 현재 warning surface를 보여 주지만 최신 DB라는 주장은 하지 않았다.

### [A06-F007] CI compiler·runner·action ref가 floating 상태여서 release 재현성이 닫히지 않음

- Trigger: 동일 commit을 시간이 지나 다시 CI/build할 때
- Pattern: `BUILD-001`, `DEP-001`
- Area: toolchain provenance, reproducible build
- Severity: Minor
- Status: Confirmed / Needs Fix
- Summary: dependency lockfile은 고정되어도 compiler/SDK/runner/action 입력은 고정되지 않았다.
- Evidence: `.github/workflows/quality.yml:9,11-18,37-40`의 `windows-latest`, `actions/checkout@v4`, `actions/setup-node@v4`, `dtolnay/rust-toolchain@stable`, `rustsec/audit-check@v2`; `BUILD_GUIDE.md:10-13`도 `Rustup 최신 안정판`을 요구한다. repository inventory에서 `rust-toolchain.toml` 또는 exact Rust toolchain declaration은 확인되지 않았다.
- Expected Basis: `BUILD-001`/`DEP-001` 및 `spec.md:1088-1089`의 재현 가능한 locked build·source/package evidence.
- Actual: 같은 lockfile이라도 Rust compiler, Windows image, action implementation, SDK가 바뀌면 산출물·검사 결과가 달라질 수 있다.
- Impact: hash mismatch의 원인 추적과 historical artifact 재현이 어려워지고, mutable action/toolchain 공급망 변경이 release에 유입될 수 있다.
- Suggested Action: action을 commit SHA로 pin하고 Rust toolchain/target 및 Windows image를 명시·기록한다. release artifact에 toolchain/action versions를 함께 저장하고 의도적 업데이트 절차를 문서화한다.
- Re-audit Method: 동일 commit을 고정 toolchain/image에서 재실행해 source/package hash와 gate result가 재현되는지, action digest가 기록되는지 확인한다.
- Owner: Architect / Release owner
- Confidence: High
- False-positive rebuttal: npm/Cargo lockfile과 WinApp CLI ref 일부는 고정되어 있다. 그러나 핵심 compiler, runner, checkout/setup/audit action ref가 여전히 floating이므로 전체 입력이 고정됐다는 반증은 아니다.
- Notes: 즉시 취약점 판정이 아니라 공급망·재현성 finding이므로 Minor로 두었다.

### [A06-F008] destructive test/build cleanup이 lexical prefix만 검사해 reparse escape를 차단하지 않음

- Trigger: cleanup 대상 또는 부모가 junction/symlink/reparse point로 바뀌거나, cleanup 직전에 경로가 교체될 때
- Pattern: `SEC-004`
- Area: test/build filesystem boundary
- Severity: Major
- Status: Confirmed / Needs Fix
- Summary: 여러 하네스가 `GetFullPath`와 문자열 `StartsWith`로만 containment를 검사한다. 이는 최종 filesystem target을 resolve하지 않으며, R8 finally cleanup은 prefix 검사 자체도 없이 `Directory.Delete(..., true)`를 수행한다.
- Evidence: `scripts/test-r8-lifecycle-e2e.ps1:14-15,634-640`; `scripts/test-tauri-e2e.ps1:41-43,109-115`; `scripts/test-r13-physical-gates.ps1:27-31,42-43,77-78`; `build.ps1:65-71,120-124`. 공통적으로 lexical path는 project/runtime/output 하위처럼 보여도 reparse target은 외부일 수 있다.
- Expected Basis: `AGENTS.md` 2.1의 정규화 결과가 허용 범위 밖이면 쓰기/삭제 금지, `AI_AUDIT_DOC_STANDARD.md` `SEC-004`의 path/workspace control군 독립 검증.
- Actual: current directory attribute는 normal Directory였지만, script에는 reparse rejection/final-target containment/handle pinning이 없다.
- Impact: CI 또는 로컬 cleanup 중 fixture/staging을 넘어 workspace 밖의 파일을 재귀 삭제할 가능성이 있다. 테스트 도구라도 release gate에서 실행되므로 supply-chain/worktree safety 위험이다.
- Suggested Action: 삭제 전 parent·target의 reparse attribute를 거부하고, Windows final path/handle 기반 containment를 재확인한다. race가 남으면 handle-based enumeration/deletion 또는 dedicated non-reparse temp를 사용한다. unknown/failed resolution은 성공 flag가 아니라 Hold로 처리한다.
- Re-audit Method: junction/symlink/reparse parent 및 pre-delete replacement fixture를 별도 안전 디렉터리에서 검증해 외부 target이 절대 삭제되지 않고 gate가 비제로 실패하는지 확인한다.
- Owner: Coder / Security owner
- Confidence: High (guard 부재); exploit 실행은 미검증
- False-positive rebuttal: 현재 `output`, `tests\\.runtime`, `artifacts` attributes는 normal Directory이고 기본 CI 경로는 trusted worktree다. 이는 공격/사고 시 reparse target을 차단하는 코드 증거가 아니므로 finding을 제거하지 않는다.
- Notes: destructive cleanup 실행은 사용자 지시로 생략했다.

### [A06-F009] BUILD_GUIDE의 Node 최소 버전이 실제 lock dependency engine보다 낮음

- Trigger: BUILD_GUIDE의 Node `18.16.0 이상` 환경에서 `npm ci`/Vite build를 수행할 때
- Pattern: `BUILD-001`
- Area: build prerequisites, runtime/tool compatibility
- Severity: Major
- Status: Confirmed / Needs Fix
- Summary: 문서는 Node 18.16+을 허용하지만 lockfile의 실제 Vite 7.3.6 및 Svelte Vite plugin 6.2.4는 Node 20.19 또는 22.12 계열 이상을 요구한다.
- Evidence: `BUILD_GUIDE.md:10-12`; `package-lock.json:1596-1615` Vite `7.3.6` engine `^20.19.0 || >=22.12.0`; `package-lock.json:931-946` plugin engine `^20.19 || ^22.12 || >=24`.
- Expected Basis: `BUILD-001`: documented build prerequisite must support the exact locked build path; CI and local guide must share one supported range.
- Actual: Node 18.16 satisfies the guide but not the locked Vite/plugin engine. CI's `node-version: "22"` is also minor-version floating, while current host Node 24.14.1 is only an observed compatible environment.
- Impact: 문서를 따른 fresh Windows setup에서 npm 경고/빌드 실패가 발생해 재현 가능한 release 절차가 깨진다.
- Suggested Action: 최소 버전을 `20.19` 또는 `22.12` 이상으로 갱신하고 CI를 exact supported minor/patch로 고정한다. README의 source-build prerequisite도 같은 기준으로 동기화한다.
- Re-audit Method: 지원 최소 Node와 CI pin 각각에서 `npm ci`, `npm run build`, Tauri beforeBuild 경로의 engine/build 결과를 확인한다.
- Owner: Coder / Release owner
- Confidence: High
- False-positive rebuttal: Svelte 자체와 Tauri CLI가 더 낮은 Node를 허용해도 실제 bundler Vite와 plugin의 stricter engine이 빌드 경로를 결정한다.
- Notes: 빌드는 지시대로 재실행하지 않았으며 lock metadata만 사용했다.

## 6. Uncertainties and Clarifications Needed

- `BUILD_GUIDE.md:176-198`의 `pnpm build`·`2.1.0-alpha.5`는 Phase 4A/4B 기록으로 보이지만, 문서가 source of truth이고 historical snapshot 표기가 일관되지 않아 현재 release checklist인지 과거 기록인지 명확하지 않다. Phase history로 유지할지, global prerequisite/version 문구만 current alpha.7/npm으로 정리할지 문서 책임자의 확인이 필요하다. 이 항목은 finding으로 과대판정하지 않았다.
- NSIS가 installed executable bytes를 의도적으로 변환하는지에 대한 runtime 원인은 installer 실행 금지로 확인하지 않았다. A06-F004는 mismatch 및 gate 부재만 확정하며, 변환이 정당하다면 그 계약을 명시해야 한다.
- `cargo audit --no-fetch`의 local DB `last-updated=null`로 최신 advisory completeness는 판정하지 않았다. A06-F006은 결과 수 자체보다 CI에 target/provenance evidence가 선언·보존되지 않은 사실에 근거한다.
- R13 latest artifact는 실제 USB에서 3개 gate와 cleanup을 통과했지만, 현재 장치를 재확인하거나 새 physical run을 수행하지 않았다. USB gate의 현재성은 별도 재감사 대상이다.
- `test-package-smoke.ps1`의 registry 부재 partial-install 분기와 reparse cleanup escape는 실제 실행하지 않았다. 이는 control-flow/source-level 확정 finding이며, 영향 재현은 승인된 안전 fixture를 사용한 후속 감사에서 수행한다.

## 7. Coverage Map and Perspective Decision

| Work Surface / Audit Question | Evidence | Coverage | A06 Result / Follow-up |
| --- | --- | --- | --- |
| version/manifests/locks | package/Cargo/Tauri files, `cargo metadata --locked`, contract test source | Covered | 네 버전 모두 `2.1.0-alpha.7`; lock metadata 정합성 확인 |
| frontend build prerequisites | BUILD_GUIDE, package-lock engines | Covered | A06-F009; build command 자체는 실행하지 않음 |
| release build script/output assertion | `build.ps1`, historical build log/artifact | Partially Covered | locked build와 explicit artifact assertion은 확인, current build 재실행은 제외 |
| R14 release chain/current eligibility | release-chain source, historical result, current worktree hash | Covered | A06-F001/F002/F003; current release HOLD |
| Portable/NSIS payload identity | historical package result hashes/sizes, smoke source | Partially Covered | A06-F004; installed runtime file는 재실행 없이 원인 미확정 |
| install/remove positive and injected failure | historical positive/injected artifact, smoke source | Partially Covered | historical post-install cleanup은 통과, A06-F005 pre-registry gap |
| CI test/build/package gates | workflow source, script inventory | Covered (static) | package smoke는 있으나 release-chain 우회(A06-F003) |
| Rust/npm supply chain scan | lockfiles, target `cargo tree`, local `cargo audit --no-fetch`, policy/workflow | Partially Covered | 0 vulnerability/20 warning 관찰; CI provenance gap A06-F006, tool float A06-F007 |
| physical USB/recovery gates | `physical-gates-r13/latest.json`, blocked inventory | Partially Covered | historical latest pass와 cleanup 확인; 재실행하지 않음 |
| reparse/UNC/archive test harness coverage | Rust test names/source, R13/R8 scripts, workflow | Partially Covered | source/static presence 확인; physical/GUI execution 제외, cleanup guard A06-F008 |
| file-safe cleanup boundaries | build/R8/R13/Tauri E2E source and current directory attributes | Covered (static) | A06-F008; final-target/reparse safety 미충족 |
| npm test/performance runtime | main-owned execution; test files inspected | Not rerun by A06 | 메인 담당 결과와 A06 static scope를 분리, release package claims에는 사용하지 않음 |

### Perspective Decision

`HOLD` — 현재 배포 적합성 PASS를 지지하지 않는다. 승인 만료·caller override·CI release path bypass·package payload hash mismatch·partial-install cleanup false positive·dependency provenance gap은 Major gate 문제이며, 재승인/구조 수정/재감사가 필요하다. Historical artifact의 positive smoke와 physical USB pass는 각각 과거 runtime/package 및 physical evidence일 뿐 현재 source/runtime release를 자동 PASS시키지 않는다.

## 8. Coder Handoff

`C:\LocalDev\rust\MDI_Cleaner\docs\multi_audit\2\sub_audit_06_release.md`를 먼저 읽고, 각 A06 finding을 프로젝트 문서와 실제 코드에 대조하여 검증한 뒤 우선순위대로 수정하세요. 계약 변경이 필요하면 관련 문서를 먼저 갱신하고, 수정 후 locked dependency 검사·CI gate·package smoke·artifact hash/approval 재감사 증거를 기록하세요.
