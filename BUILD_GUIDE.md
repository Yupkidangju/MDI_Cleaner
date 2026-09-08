# MDI Cleaner 시스템 빌드 가이드 (BUILD_GUIDE.md)

이 문서는 **MDI Cleaner**의 로컬 개발 환경 스캐폴딩, 통합 빌드, 런타임 출력 경로 및 배포 전 최종 검증 절차를 기술한 빌드 참조 명세서(Source of Truth)다.

---

## 1. 사전 준비 (Prerequisites)
로컬 빌드를 구동하기 위해 아래 환경 도구들이 사전에 설치 및 설정되어야 한다.

- **OS**: Windows 10/11 x64
- **Node.js**: `^20.19.0 || ^22.12.0 || >=24.0.0` (잠금 Vite/plugin engine 교집합). CI 기본은 Node 22이며 최소 버전 실증은 별도로 기록한다.
- **Rust**: Rustup 최신 안정판 (Stable Channel 1.70.0 이상, target: `x86_64-pc-windows-msvc`)
- **C++ Build Tools**: Visual Studio Build Tools 2022 (C++를 사용한 데스크톱 개발 컴포넌트 필수 설치)

---

## 2. 필수 설치 항목 및 패키지
프로젝트 루트에서 최초 아래 명령을 실행하여 프론트엔드 빌드 도구 및 라이브러리를 동기화한다.
```bash
npm install
```
주요 Node 패키지:
- `vite`: 프론트엔드 번들러 및 HMR 개발 서버
- `svelte`: Svelte 5 프레임워크 코어
- `@tauri-apps/cli`: Tauri v2 커맨드라인 도구

---

## 3. 엔트리 파일 연결 및 런타임 출력 경로

### 3.1 프론트엔드 번들 출력 설정 (`vite.config.js`)
프론트엔드 정적 파일은 빌드 완료 시 루트의 `dist/` 경로로 덤프되며, Tauri 백엔드가 이를 리소스로 적재한다.
```javascript
import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

export default defineConfig({
  plugins: [svelte()],
  build: {
    outDir: 'dist',
    emptyOutDir: true
  },
  server: {
    port: 1420,
    strictPort: true,
  }
});
```

### 3.2 백엔드 리소스 설정 (`src-tauri/tauri.conf.json`)
```json
{
  "build": {
    "beforeDevCommand": "npm run dev",
    "beforeBuildCommand": "npm run build",
    "devUrl": "http://localhost:1420",
    "frontendDist": "../dist"
  },
  "bundle": {
    "active": true,
    "targets": ["nsis"],
    "identifier": "com.mdi.cleaner",
    "icon": ["icons/32x32.png", "icons/128x128.png", "icons/128x128@2x.png", "icons/icon.icns", "icons/icon.ico"]
  }
}
```

---

## 4. 루트 `package.json` 필수 스크립트 명세
개발 및 컴파일을 제어하는 핵심 명령어 셋이다.
```json
"scripts": {
  "dev": "vite",
  "build": "vite build",
  "tauri": "tauri"
}
```

---

## 5. 전역 타입 선언 및 JSDoc 연동 (`jsconfig.json`)
프론트엔드 JS 파일 내 JSDoc 타입 추론 및 전역 `window` 속성 충돌 경고를 해제하기 위한 설정이다.
```json
{
  "compilerOptions": {
    "moduleResolution": "node",
    "target": "es2022",
    "module": "es2022",
    "allowJs": true,
    "checkJs": true,
    "lib": ["es2022", "dom"]
  },
  "include": ["src/**/*"]
}
```

---

## 6. 빌드 실행 절차 (Execution Steps)

### 6.1 개발 환경 실행 (Vite HMR + Tauri Backend)
Vite 개발 서버와 Rust 백엔드를 통합 기동하여 파일 스캔, 복사, 삭제 기능의 실시간 조작 디버깅을 지원한다.
```bash
npx tauri dev
```

### 6.2 배포 패키지 빌드 (PowerShell 스크립트 실행)
루트의 `build.ps1`은 NSIS 설치본과 raw 실행 파일을 생성한다. 이 프로젝트에서 `Portable`은 self-extracting archive나 Tauri bundle target이 아니라, 설치 과정 없이 실행하는 raw `mdi-cleaner-backend.exe`의 배포용 복사본을 뜻한다.
```powershell
.\build.ps1 -Type all
```

---

## 7. 빌드 결과물 및 검증 경로
컴파일 완료 후 산출물은 루트 아래의 `output/` 폴더에 강제 출력된다.
- `MDI_Cleaner_Portable.exe`: `tauri build --no-bundle`로 생성한 raw 실행 파일의 이름 변경 복사본이다. 임시 폴더를 사용하지 않으며 대상 PC에 Microsoft Edge WebView2 Runtime이 필요하다.
- `MDI_Cleaner_x64-setup.exe`: NSIS 기반의 Windows 인스톨러. 설치 마법사 진행 후 바탕화면 단축 아이콘 및 프로그램 추가/제거 등록 상태를 검증한다.

release 품질 검증에는 `cargo clippy --release --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`를 포함한다. debug 전용 `MDI_E2E_PICKER_DEFAULT`와 `MDI_E2E_SESSION_ROOTS`는 자동화 fixture용이며 release 바이너리에는 해당 분기가 컴파일되지 않는다.

---

## 8. 배포 전 체크리스트 (Pre-release Checklist)
배포본을 릴리즈하기 전 다음 항목들을 반드시 수동 및 자동 검증해야 한다.
- [ ] `Cargo.toml` 및 `package.json` 버전 번호가 일관되게 일치하는지 확인.
- [ ] `build.ps1` 스크립트를 실행하여 빌드가 오류 없이 통과하는지 확인.
- [ ] 포터블 실행 파일 실행 시 백엔드 `list_directory` API가 정상 구동되는지 확인.
- [ ] `npm test`, `npm run build`, `cargo test`, `cargo clippy -D warnings`, `npm audit`, `cargo audit`가 통과하는지 확인.
- [ ] 260자 초과 파일이 포함된 디렉토리 스캔 시 크래시 없이 `cancel_scan(scanId)` 혹은 `ScanResult.scanId`가 유효하게 제어되는지 확인.
- [ ] 파일 삭제 시 확인 후 휴지통으로 이동하고 item별 성공/오류를 표시하며, 앱 내 Undo 대신 Windows 휴지통 수동 복원 안내가 정확한지 검증.

## 1차 멀티 감사 이후 재현 빌드·검증 계약 (2026-08-31)

- `build.ps1`은 호출 위치와 무관하게 `$PSScriptRoot`를 프로젝트 root로 사용한다.
- 의존성 설치는 lockfile을 변경하지 않는 `npm ci`, Rust build는 `--locked`를 사용한다.
- script는 이번 실행이 소유한 출력 파일만 명시적으로 교체하며 다른 실행 중 process를 이름만으로 강제 종료하지 않는다.
- `portable`은 raw release 실행 파일, `install`은 NSIS 1개, `all`은 두 산출물이 모두 존재해야 성공한다. 기대 산출물이 없으면 warning이 아니라 non-zero 실패다.
- 기본 품질 gate는 `npm test`, `npm run build`, `cargo test --all-targets --locked`, debug/release clippy `-D warnings`, `npm audit`, target-aware `cargo audit`이다.
- Windows 행동 gate는 WinApp CLI로 실제 Tauri 창을 조작하는 shortcut/selection/modal/active-pane 시나리오, symlink/junction/UNC/archive crash-residue 보존 integration, 100k virtual performance, portable/NSIS smoke를 포함한다.
- 테스트 fixture는 workspace 또는 OS temp 아래의 실행별 고유 경로만 사용하며 종료 시 해당 경로의 잔여물 0건을 확인한다. `src-tauri/target` build cache는 정리 대상이 아니다.
- [ ] **Phase 3A 탭별 스캔 격리**: Tab A 왼쪽 패널에서 유사도 분석 결과를 띄운 뒤 Tab B를 생성·클릭했을 때 Tab B 왼쪽 패널이 독립 FilePane 또는 자체 ScanView로 렌더링되는지 검증.
- [ ] Tab B에서 진행 중인 유사도 분석을 취소해도 Tab A의 `ScanSessionState`, 선택 파일, 진행률, 결과 화면이 변경되지 않는지 검증.
---

## Phase 4 구현 후 수동 검증 체크리스트

Phase 4 구현 후에는 기존 프런트엔드 빌드 검증과 함께 Windows 파일 탐색기형 UX가 `MDI_Cleaner`의 탭·패널 격리 정책을 깨지 않는지 수동으로 확인해야 한다. 현재 로컬 환경에서 Rust `cargo check`가 불가능한 경우, 프런트엔드 빌드와 정적 계약 검증을 먼저 수행하고 Rust 검증은 cargo가 설치된 Windows 개발 환경에서 별도로 수행한다.

| 단계 | 시나리오 | 기대 결과 |
|---|---|---|
| Phase 4A | Tab A 왼쪽 패널은 Details, 오른쪽 패널은 Large Icons로 설정한 뒤 Tab B를 생성한다. | Tab B는 독립 기본 보기 설정을 사용하고 Tab A 설정을 덮어쓰지 않는다. |
| Phase 4A | 숨김 항목 표시와 확장자 표시를 한 패널에서만 토글한다. | 해당 패널의 목록 표시만 변경되고 다른 패널과 다른 탭은 유지된다. |
| Phase 4A | 체크박스 선택 모드에서 다중 선택 후 복사·삭제 명령을 실행한다. | 선택 집합이 명확히 표시되고 기존 파일 작업 진행률과 충돌하지 않는다. |
| Phase 4B | Breadcrumb의 중간 세그먼트를 클릭한다. | 해당 경로로 이동하고 실패 시 기존 경로가 보존된다. |
| Phase 4B | Quick access 항목을 추가·삭제한 뒤 앱을 재시작한다. | 즐겨찾기 목록과 탭 세션이 의도한 범위 안에서 복원된다. |
| Phase 4C | 대량 폴더에서 확장자·크기·날짜 조건 검색을 실행하고 중간에 취소한다. | UI가 멈추지 않고 취소된 `queryId`의 늦은 결과가 표시되지 않는다. |
| Phase 4D | 이미지, 텍스트, 대용량 파일을 차례로 선택한다. | Details/Preview pane이 현재 선택에 맞게 갱신되고 대용량 파일은 제한 상태를 표시한다. |
| Phase 4E | 유사 이미지 분석 결과를 갤러리 보기로 전환한다. | 썸네일, 파일 크기, 수정일, 유사도 점수가 비교 가능한 형태로 표시된다. |
| Phase 4F | 여러 파일을 압축하다가 취소한다. | 진행률이 중단되고 불완전한 산출물 처리 정책이 적용된다. |

### 권장 명령

```powershell
# 프런트엔드 빌드
npm.cmd run build

# Rust가 설치된 Windows 개발 환경에서만 수행
cargo check --manifest-path src-tauri/Cargo.toml
```

빌드 검증이 통과하더라도 Phase 4의 핵심 통과 기준은 UI 조작 시 **탭별·패널별 상태가 오염되지 않는 것**이다. 따라서 모든 수동 검증은 최소 두 개 이상의 탭과 좌우 패널을 동시에 열어 수행해야 한다.


## Phase 4A 빌드 확인 항목

Phase 4A 이후 빌드 검증은 프런트엔드 번들링과 Rust 컴파일을 모두 포함해야 한다. 특히 `list_directory` 명령의 인자가 `path` 단일 값에서 `path + options` 형태로 확장되었으므로, Tauri 명령 바인딩과 Svelte 호출부가 함께 검증되어야 한다.

| 확인 항목 | 기준 |
|---|---|
| 프런트엔드 번들 | `pnpm build` 성공 |
| Rust 컴파일 | `cargo check` 또는 Tauri 빌드 성공 |
| IPC 계약 | `list_directory(path, { showHidden })` 호출이 오류 없이 매핑 |
| 수동 확인 | 숨김 항목 토글 시 현재 패널만 재조회 |

<!-- PHASE4B_IMPLEMENTATION_START -->

## Phase 4B 빌드 및 검증 기준

Phase 4B 검증은 `npm.cmd run build` 또는 동등한 프런트엔드 번들 빌드를 필수로 수행한다. Rust 도구체인이 설치된 환경에서는 `cargo check`를 `src-tauri`에서 실행해 `validate_path` 명령과 `ValidatePathResult` 직렬화 계약을 확인한다. Rust 도구체인이 없는 Windows 원격 환경에서는 정적 계약 검증으로 `validate_path` 정의, invoke handler 등록, 프런트엔드 `cmd("validate_path")` 호출을 확인한다.

| 검증 항목 | 기준 |
|---|---|
| Svelte 빌드 | Breadcrumb/Quick access(빠른 실행)/세션 복원 코드가 번들링 오류 없이 통과해야 한다. |
| 명령 계약 | `validate_path(path: String)`이 `path`, `exists`, `isDir`, `isFile`을 camelCase로 반환해야 한다. |
| 상태 격리 | `leftNavigation/rightNavigation`이 탭별·패널별로 저장되어야 한다. |
| 버전 동기화 | `package.json`, `package-lock.json`, `Cargo.toml`, `tauri.conf.json`이 `2.1.0-alpha.5`과 일치해야 한다. |

<!-- PHASE4B_IMPLEMENTATION_END -->


<!-- PHASE4C_IMPLEMENTED_V2_1_0_ALPHA_6 -->

## Phase 4C 빌드 기준 — 고급 검색 및 결과 탭 (2.1.0-alpha.6)

Phase 4C에서는 Windows 11 파일 탐색기의 검색 경험 중 MDI_Cleaner의 이중 패널 구조에 직접 필요한 기능만 선별하여 구현했다. 구현 범위는 현재 패널 경로를 기준으로 한 **고급 검색 패널**, 하위 폴더 포함 여부, 대소문자 구분, 파일·폴더·전체 대상 필터, 최대 결과 수 제한, 진행률 표시, 검색 취소, 그리고 검색 결과를 기존 파일 목록과 별도 상태로 유지하는 **결과 탭**이다. 이 기능은 Phase 4A의 패널별 보기 설정 및 Phase 4B의 탭·패널별 네비게이션 상태와 충돌하지 않도록 `tabId + side + searchId` 기반으로 격리된다.

| 항목 | 확정 구현 내용 | 검증 관점 |
|---|---|---|
| 검색 조건 | `SearchCriteria` 계약에 따라 `searchId`, `tabId`, `side`, `rootPath`, `query`, `includeSubfolders`, `matchCase`, `itemKind`, `maxResults`, `showHidden`을 전달한다. | 프런트엔드 호출과 Rust 명령의 필드명이 일치해야 한다. |
| 검색 실행 | `search_files` Tauri 명령이 파일 시스템을 순회하고 조건에 맞는 항목을 `FileInfo` 호환 구조로 반환한다. | 기존 파일 행 렌더링과 선택 로직을 재사용할 수 있어야 한다. |
| 검색 취소 | `cancel_search` Tauri 명령이 검색 ID별 취소 집합을 갱신하여 다른 탭·패널 검색을 중단하지 않는다. | 동시에 다른 검색 세션이 존재해도 취소 범위가 searchId로 제한되어야 한다. |
| 진행률 | `search-progress` 이벤트가 처리 수, 매칭 수, 현재 경로, 완료 여부를 전달한다. | UI는 활성 검색 ID와 일치하는 이벤트만 반영해야 한다. |
| 결과 탭 | 검색 결과는 일반 폴더 목록과 분리된 `searchResults` 및 `searchResultTabOpen` 상태로 관리한다. | 결과 지우기 후 기존 폴더 목록과 네비게이션 상태가 보존되어야 한다. |
| 비목표 | Windows Search 인덱서, 내용 전문 검색, OCR, 네트워크 검색 최적화, 영구 검색 인덱스는 제외한다. | Phase 4C 범위를 넘어서는 백그라운드 인덱싱 의존성이 없어야 한다. |

> Phase 4C의 핵심 원칙은 **검색을 파일 목록의 확장이 아니라 탭·패널에 종속된 독립 세션으로 취급하는 것**이다. 따라서 검색 결과는 현재 디렉터리 목록을 파괴하지 않으며, 취소 명령도 전역 플래그가 아니라 검색 ID별 상태를 통해 적용된다.

## 10차 감사 lifecycle barrier 검증

현재 소스의 Tauri debug binary는 다음 순서로 빌드하고 검증한다.

```powershell
npm.cmd run tauri -- build --debug --no-bundle
.\scripts\test-r9-lifecycle-e2e.ps1 -EvidenceDir artifacts\tauri-e2e-r10
```

wrapper는 동일 executable SHA에서 positive lifecycle을 3회 실행한 뒤 cancel reject 음수 주입을 실행한다. 각 positive run은 4개 탭과 delayed cancel ack를 준비하고 mouse ×, tab Delete, UI Automation Invoke를 같은 barrier 안에서 발행한다. 결과 JSON의 `concurrentClose.lifecycleState`가 `count=1`, `valid=true`, `reserved=0`이어야 하며 target 파일과 staging entry가 없어야 한다.

### 11차 반복 안정성 gate

```powershell
.\scripts\test-r11-concurrent-e2e.ps1 -EvidenceDir artifacts\tauri-e2e-r11
.\scripts\test-r11-grant-stability.ps1 -Iterations 100 -Parallelism 4
```

- concurrent gate는 동일 Tauri binary에서 3 session×3 pass를 실행하고 입력별 focus/accept/reserve/commit artifact와 pass/session/batch duration을 보존한다.
- Rust gate는 `grant_high_risk` subset 8개를 `--test-threads=8`로 실행하는 test binary를 100회 반복한다. first attempt, test executable SHA, iteration min/max/mean, failure output을 JSON으로 기록한다.
- 두 gate 모두 고정 retry로 실패를 숨기지 않으며 첫 실행 실패를 그대로 non-zero로 반환한다.

### 12차 tab projection convergence gate

R11 concurrent wrapper는 각 pass에서 다음 source별 2탭→1탭 수렴도 함께 검사한다.

- 실제 mouse close-button
- tab Delete
- Ctrl+W
- UI Automation Invoke

각 source는 10초 안에 App tab ID 집합, UIA TabItem ID 집합, SelectionItem selected tab, keyboard focused automation ID가 같은 active tab으로 수렴해야 한다. lifecycle ledger는 `ControlType.Group`이며 LiveSetting이 `Off` 또는 provider `NotSupported`여야 한다. 결과는 `focusConvergence.sources[].convergenceMs`와 비교 필드에 보존한다.

### 13차 실제 USB physical gate

```powershell
.\scripts\test-r13-physical-gates.ps1 -ExternalDrive D: -EvidenceDir artifacts\physical-gates-r13
```

이 명령은 `Get-Disk/Get-Volume`에서 non-system USB·Removable을 확인한 뒤 `D:\MDI_Cleaner_R13_<runId>`와 `tests\.runtime\r13-physical-*`에만 fixture를 만든다. Cargo `physical-tests` feature로 identity race, simultaneous target conflict, C:→D: source-delete failure를 실행하고 성공·실패 모두 두 fixture root를 정리한다. USB drive letter와 기존 사용자 파일은 변경하지 않는다.

### 14차 tab-add 및 release artifact freshness gate

2026-09-08 정정: `test-package-smoke.ps1`은 기존 설치가 있으면 실행하지 않으며, 새 테스트는 실행별 고유 설치 root와 새 registry entry만 소유한다. 설치본/Portable hash 불일치는 `PACKAGE_PAYLOAD_HASH_MISMATCH`로 실패한다. 과거 NSIS metadata 변환 추정은 증명되지 않았으므로 예외 승인으로 사용하지 않는다. 최소 Node 버전 실증, 새 package payload chain 및 실제 CI 결과는 2차 통합 감사 실행 기록에서 별도로 판정한다.

concurrent setup은 tab-add 요청마다 App lifecycle과 Windows UIA가 10초 안에 같은 count·tab ID 집합·active selection으로 수렴한 뒤 다음 요청을 수행한다. `scripts/test-r14-multibatch-e2e.ps1`은 동일 debug binary로 독립 3 batch, 각 3 session × 3 pass를 retry 없이 실행하고 pass별 `tabAddConvergence` artifact와 binary SHA-256을 검증한다.

최종 패키징은 current worktree에서 `./build.ps1 -Type all`을 실행한다. 같은 release 실행 디렉터리에 build 시작/완료 시각, worktree evidence hash, `main.rs` hash, Portable/NSIS 크기·SHA-256, 정상 install/start/uninstall과 설치 후 주입 실패 cleanup 결과를 보존한다. verified-delete Accepted Risk에 의존하는 artifact는 승인 만료 시각 안에 생성됐는지 별도로 기록하며, 만료 후 생성본은 재승인 전 release 대상으로 보지 않는다.
