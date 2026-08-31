# D3D 감사 리포트 — 구현 추적 감사 1차

- 감사 기준: `AI_AUDIT_DOC_STANDARD.md`
- 감사 일자: 2026-07-10 (Asia/Seoul)
- 프로젝트 경로: `C:\LocalDev\rust\MDI_Cleaner`
- 프로젝트 유형: Tauri 2 데스크톱 애플리케이션, Svelte 5 프런트엔드, Rust 백엔드
- 감사 방식: 3-pass 통합 감사
- 코드·설정 수정: capability 권한 설정 1건 수정, Rust/Svelte 소스 수정은 D3D 쓰기 범위 제한으로 미수행
- 최종 판정: **HOLD**

## 0. 감사 요약

프런트엔드 프로덕션 빌드, Rust 컴파일, Tauri 디버그 애플리케이션 빌드는 성공했다. 그러나 이 결과는 실제 사용자 기능의 실행 가능성을 보장하지 않는다. 프런트엔드에서 호출하는 Tauri 명령 22개 중 Phase 4B~4F에 추가된 8개 명령이 capability 권한 목록에 없어서, Breadcrumb 검증, 빠른 실행 검증, 고급 검색, 검색 취소, 텍스트·이미지 미리보기, ZIP 압축·해제, Windows 공유가 런타임 권한 경계에서 차단될 상태다.

파일 관리자 핵심 경로에는 더 높은 위험이 있다. 복사·이동의 덮어쓰기 처리에서 기존 대상을 먼저 삭제한 후 새 데이터를 복사하며, 복사 실패 시 기존 대상을 복원하지 않는다. 또한 원본 폴더를 자기 하위 폴더로 복사·이동하는 것을 차단하는 경로 관계 검증이 없어 재귀적 자기 복사와 디스크 고갈 또는 불완전 데이터 상태로 이어질 수 있다.

고급 검색은 UI와 Rust 필터 열거값이 불일치하고, 검색 상태가 실제 `TabState`가 아니라 재사용되는 `FilePane` 인스턴스에 남아 탭 격리 계약을 충족하지 못한다. 문서가 완료로 선언한 압축 진행률·취소·롤백과 삭제 Undo도 실제 파일시스템 동작으로 닫혀 있지 않다.

### Finding 집계

| Pass | Critical | Major | Minor | Info |
|---|---:|---:|---:|---:|
| Pass 1: Implementation Compliance | 0 | 7 | 1 | 0 |
| Pass 2: Debug / Engineering Quality | 2 | 2 | 1 | 1 |
| Pass 3: Security | 0 | 1 | 0 | 0 |
| Cross-Pass | 0 | 2 | 0 | 0 |
| **합계** | **2** | **12** | **2** | **1** |

## 1. 감사 범위

### 1.1 확인한 문서

- `AI_AUDIT_DOC_STANDARD.md`
- `spec.md`
- `designs.md`
- `IMPLEMENTATION_SUMMARY.md`
- `DESIGN_DECISIONS.md`
- `BUILD_GUIDE.md`
- `audit_roadmap.md`
- `CHANGELOG.md`
- `README.md`
- `LESSONS_LEARNED.md`
- `AGENTS.md`

### 1.2 확인한 소스·설정

- 프런트엔드 진입 및 상태: `src/App.svelte`, `src/main.js`, `src/lib/tauri.js`
- 파일 관리자·검색: `src/components/FilePane.svelte`, `FolderTree.svelte`, `TabGroup.svelte`, `Ribbon.svelte`, `MenuBar.svelte`
- 미리보기·갤러리: `PreviewPane.svelte`, `GalleryView.svelte`
- 작업·다이얼로그: `ScanView.svelte`, `FileOpProgress.svelte`, `ConflictDialog.svelte`, `PropertiesDialog.svelte`, `ContextMenu.svelte`
- Rust 명령·엔진: `src-tauri/src/main.rs`, `src-tauri/src/engine/*.rs`
- 빌드·권한: `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `src-tauri/tauri.conf.json`, `src-tauri/capabilities/main.json`, `src-tauri/permissions/allow-custom-commands.json`

### 1.3 구현 추적 기준

각 사용자 기능을 다음 순서로 추적했다.

`사용자 입력 → Svelte 이벤트 핸들러 → cmd/listen 브리지 → Tauri invoke handler → capability 권한 → Rust 명령 → 파일시스템 또는 OS 효과 → 결과·오류·취소 UI`

### 1.4 검사한 케이스

- 파일 목록 조회, Breadcrumb, 주소 직접 입력, Quick access
- 뒤로/앞으로/상위 경로 이동과 탭·패널 상태 소유권
- 일반 검색 필터와 Phase 4C 고급 검색 전체 호출 경로
- 검색 대상 종류, 최대 결과, 하위 폴더, 진행률, 취소, 결과 탭
- 복사, 이동, 붙여넣기, 충돌 처리, 삭제, 이름 변경, 새 폴더, 드래그 앤 드롭
- 삭제 Undo의 UI 상태와 실제 파일시스템 효과
- 미리보기, 썸네일 캐시, 갤러리
- ZIP 압축·해제, 취소·롤백, Windows 공유
- 리본과 메뉴바에서 노출한 모든 버튼의 이벤트 연결 여부
- Tauri 명령 등록과 capability 허용 목록의 완전성
- 빌드, 컴파일, 테스트 존재 여부와 경고
- CSP, global Tauri API, asset protocol, devtools 설정

## 2. 제외 범위와 누락 입력

### 2.1 제외 범위

- `.git`: 버전 관리 내부 데이터이므로 제외했다.
- `node_modules`: 공급된 의존성 트리이며 직접 구현 감사에서 제외했다.
- `dist`: 생성 산출물이며 빌드 성공과 파일 존재만 확인했다.
- `src-tauri/target`: Rust 생성 산출물이며 빌드 결과 경로만 확인했다.
- `src-tauri/gen/schemas`: Tauri 생성 스키마이며 제품 로직 감사에서 제외했다.
- 아이콘 바이너리와 모바일 아이콘: 데스크톱 기능 구현 추적과 직접 관련이 없어 제외했다.
- 실제 사용자 파일을 대상으로 한 삭제·덮어쓰기·대용량 재귀 복사: 데이터 손상 위험 때문에 실행하지 않고 코드 경로로 판정했다.
- GUI 자동 클릭 E2E: 저장소에 자동화 하네스가 없고 파괴적 파일 작업을 안전하게 격리할 fixture가 없어 제외했다.

### 2.2 누락 입력

- 테스트 디렉터리 및 기능 회귀 테스트 없음
- CI/CD workflow 없음
- 별도 `SECURITY.md` 없음
- ADR 디렉터리 없음 (`DESIGN_DECISIONS.md`만 존재)
- `kanban_board.md` 없음
- 파일 작업용 격리 fixture 및 E2E 실행 스크립트 없음

## 3. 실행 명령과 결과

| 명령 | 결과 | 판단 |
|---|---|---|
| `npm run build` | PowerShell 실행 정책으로 `npm.ps1` 차단 | 환경 실패, 프로젝트 실패 아님 |
| `npm.cmd run build` (sandbox) | `esbuild spawn EPERM` | sandbox 제한 |
| `npm.cmd run build` (승인된 외부 실행) | 성공, 140 modules transformed | 프런트엔드 번들 생성 가능 |
| `cargo check --manifest-path src-tauri/Cargo.toml` | 성공, 경고 6건 | Rust 컴파일 가능 |
| `cargo test --manifest-path src-tauri/Cargo.toml` | 성공, **0 tests** | 테스트 통과가 아니라 테스트 부재 |
| `npm.cmd run tauri -- build --debug --no-bundle` (sandbox) | cargo metadata 접근 거부 | sandbox 제한 |
| 동일 Tauri 명령 (승인된 외부 실행) | 성공, `src-tauri/target/debug/mdi-cleaner-backend.exe` 생성 | 앱 빌드 가능, 런타임 기능 보장은 아님 |
| 프런트엔드 호출/handler/ACL 정적 대조 | 호출 22개, handler 누락 0개, ACL 누락 8개 | 런타임 IPC 불완전 |

Rust 경고는 사용되지 않는 `on_conflict` 매개변수 2건, 미사용 import 및 함수 4건이다. 특히 `on_conflict` 미사용은 트리의 `auto_rename` 요청과 백엔드 실제 동작이 일치하지 않는 증거다.

## 4. Pass 1 — Implementation Compliance Findings

### [IMP-F001] Phase 4B~4F 신규 Tauri 명령 8개가 capability 권한 목록에서 누락됨

- Pass: Implementation
- Pattern: `IMP-001`, `IMP-003`
- Area: UI → Tauri IPC → capability → Rust
- Severity: **Major**
- Status: `Fixed — 재검증 대기`
- Summary: 프런트엔드 호출과 Rust handler 등록은 존재하지만 권한 허용 목록이 갱신되지 않아 신규 기능이 런타임에서 호출될 수 없다.
- Evidence:
  - `src/components/FilePane.svelte:351`, `728`, `741`, `1044`, `1060`, `1074`
  - `src/components/PreviewPane.svelte:68-73`
  - `src/components/GalleryView.svelte:27`
  - `src/components/FolderTree.svelte:51`
  - `src-tauri/src/main.rs:2009-2034`에는 모든 명령이 handler로 등록됨
  - `src-tauri/permissions/allow-custom-commands.json:8-26`에는 다음 8개가 없음: `validate_path`, `search_files`, `cancel_search`, `read_text_file`, `get_thumbnail`, `compress_files`, `extract_zip`, `share_file_windows`
- Expected: 사용자에게 노출하고 완료로 선언한 모든 invoke 명령이 handler와 capability 양쪽에 존재해야 한다.
- Actual: 감사 시점에는 22개 호출 중 8개가 capability에서 누락됐다. 2026-07-10 재검토에서 `src-tauri/permissions/allow-custom-commands.json`의 단일 애플리케이션 권한 집합에 8개 명령을 추가했다.
- Impact: 설정 재생성·패키징 후 Breadcrumb 직접 입력과 Quick access 검증, 고급 검색 전체, 미리보기·갤러리 썸네일, 압축·해제·공유의 IPC 호출이 capability 경계에서 거부되지 않아야 한다.
- Applied Fix: `validate_path`, `search_files`, `cancel_search`, `read_text_file`, `get_thumbnail`, `compress_files`, `extract_zip`, `share_file_windows`를 기존 `allow-custom-commands` permission에 추가했다. Tauri 공식 문서상 WebView invoke는 runtime authority가 capability·permission을 검사하며, 허용되지 않은 명령은 handler에 도달하지 못한다.
- Remaining Verification: 호출명/handler/permission 집합을 다시 대조하고, 실제 Tauri 앱에서 8개 명령을 정상·오류 입력으로 각각 invoke하는 E2E smoke가 필요하다.
- Owner: Coder
- Notes: Tauri 빌드는 성공했으나 이 누락을 검출하지 않았다.

### [IMP-F002] 검색 대상 종류 필터의 프런트엔드와 Rust 열거값이 불일치함

- Pass: Implementation
- Pattern: `IMP-001`
- Area: Phase 4C 검색 계약
- Severity: **Major**
- Status: `Needs Fix`
- Summary: UI는 `file`/`folder`를 보내지만 Rust는 `files`/`folders`만 인식한다.
- Evidence:
  - `src/components/FilePane.svelte:1338-1342`: `all`, `file`, `folder`
  - `src-tauri/src/main.rs:223-227`: `files`, `folders`, 나머지는 모두 전체로 처리
- Expected: 파일 선택 시 파일만, 폴더 선택 시 폴더만 결과에 포함된다.
- Actual: 두 선택 모두 Rust의 기본 `_ => true` 분기로 들어가 전체 항목을 반환한다.
- Impact: 고급 검색의 핵심 필터가 표시만 존재하고 실제로 동작하지 않는다.
- Suggested Fix: 공유된 단일 열거 계약을 사용하고 세 값에 대한 Rust 단위 테스트와 UI 계약 테스트를 추가한다.
- Re-audit Method: 파일/폴더 혼합 fixture에서 `all`, `file`, `folder` 결과 집합을 각각 비교한다.
- Owner: Coder

### [IMP-F003] 검색 상태가 탭 상태가 아니라 재사용되는 FilePane 인스턴스에 남음

- Pass: Implementation
- Pattern: `IMP-001`, `IMP-002`
- Area: 탭·패널·검색 세션 격리
- Severity: **Major**
- Status: `Needs Fix`
- Summary: 문서는 `tabId + side + searchId` 격리를 선언하지만 검색 결과와 검색 세션은 `TabState`에 저장되지 않는다.
- Evidence:
  - `spec.md:703-716`, `designs.md:246-250`: 탭·패널·검색 ID 격리 완료 주장
  - `src/components/FilePane.svelte:94-107`: 검색 상태가 컴포넌트 로컬 `$state`
  - `src/App.svelte:88-105`: `TabState`에 검색 상태 없음
  - `src/components/TabGroup.svelte:39-45`, `70-149`: 활성 탭 한 개만 찾고 좌우 `FilePane`을 key 없이 재사용
- Expected: 탭 A 검색 결과를 유지한 채 탭 B로 전환하면 탭 B는 독립 검색 상태를 가져야 한다.
- Actual: 동일 좌/우 `FilePane` 인스턴스의 검색 결과·검색 패널·검색 ID가 탭 전환 후에도 남을 수 있다.
- Impact: 다른 탭 경로에서 이전 탭 검색 결과를 표시하거나 그 결과에 파일 작업을 수행할 수 있다.
- Suggested Fix: 검색 상태를 `TabState.{side}Search`로 승격하거나 `FilePane`을 `tabId + side`로 key 처리하고, 비활성 탭 상태를 명시적으로 보존한다.
- Re-audit Method: Tab A 검색 → Tab B 전환·검색 → Tab A 복귀 시 각 결과·진행·취소 상태가 독립인지 확인한다.
- Owner: Architect / Coder

### [IMP-F004] 검색 취소 후 늦게 도착한 결과가 다시 완료 상태를 덮어쓸 수 있음

- Pass: Implementation
- Pattern: `IMP-001`, `DBG-002`
- Area: 비동기 검색 취소
- Severity: **Major**
- Status: `Needs Fix`
- Summary: 취소 함수는 UI 플래그만 내리며, 대기 중인 `search_files` Promise의 결과 적용을 무효화하지 않는다.
- Evidence:
  - `src/components/FilePane.svelte:715-737`: await 완료 후 활성 검색 ID 또는 취소 상태 재검증 없이 결과·성공 토스트 적용
  - `src/components/FilePane.svelte:740-744`: 취소는 `searchRunning=false`만 설정
  - `src-tauri/src/main.rs:272-293`: 취소된 경우에도 부분 결과를 정렬하고 완료 이벤트와 `Ok(results)` 반환
- Expected: 취소된 검색의 부분 결과나 완료 알림은 현재 세션을 덮어쓰지 않아야 한다.
- Actual: 취소 뒤 원래 Promise가 완료되면 부분 결과가 표시되고 “검색 완료”가 노출된다.
- Impact: 사용자는 취소가 성공했다고 믿은 뒤 오래된 결과를 현재 결과로 오인할 수 있다.
- Suggested Fix: 프런트엔드에 generation/token 검증을 추가하고 Rust 응답에 `cancelled` 상태를 명시한다.
- Re-audit Method: 대량 fixture 검색 즉시 취소 후 결과 탭, 토스트, 진행 상태가 취소 상태를 유지하는지 확인한다.
- Owner: Coder

### [IMP-F005] 검색 결과에서 파일 작업 후 결과 탭이 실제 파일시스템과 동기화되지 않음

- Pass: Implementation
- Pattern: `IMP-001`
- Area: 검색 결과와 파일 작업 통합
- Severity: **Major**
- Status: `Needs Fix`
- Summary: 검색 결과에서 삭제·이름 변경·이동이 가능하지만 작업 후 일반 폴더 목록만 재조회하고 `searchResults`는 갱신하지 않는다.
- Evidence:
  - `src/components/FilePane.svelte:208-210`: 결과 탭이 열리면 `searchResults`가 작업 대상
  - `src/components/FilePane.svelte:926-945`, `963-991`: 작업 후 `doLoadFiles(path)`만 호출
  - `src/components/FilePane.svelte:746-751`: 검색 결과 갱신은 전체 닫기뿐
- Expected: 검색 결과에서 변경한 항목은 제거·갱신되거나 검색을 재실행해야 한다.
- Actual: 삭제·이름 변경 후 존재하지 않는 이전 경로가 결과 탭에 남는다.
- Impact: 연속 파일 작업이 실패하거나 잘못된 대상 상태를 보여준다.
- Suggested Fix: 성공 결과를 `searchResults`에 원자적으로 반영하거나 검색 재실행 정책을 명시한다.
- Re-audit Method: 결과 탭에서 rename/delete/move 후 행과 실제 경로가 일치하는지 확인한다.
- Owner: Coder

### [IMP-F006] Phase 4F 완료 문서와 압축·해제 구현 계약이 일치하지 않음

- Pass: Implementation
- Pattern: `IMP-001`, `IMP-004`
- Area: 압축·해제, 진행률, 취소, 롤백
- Severity: **Major**
- Status: `Needs Fix`
- Summary: 문서는 진행률·취소·64KB 버퍼·부분 ZIP 롤백·폴더 압축·`FileOpResult`를 완료로 선언하지만 실제 코드는 이를 구현하지 않는다.
- Evidence:
  - `spec.md:731`, `738-740`, `769-775`, `824-825`
  - `IMPLEMENTATION_SUMMARY.md:206-227`
  - `src-tauri/src/main.rs:1928-1957`: 파일 전체를 `read_to_end`로 메모리에 읽고, 디렉터리는 조용히 건너뛰며, 진행 이벤트·취소 확인·롤백 없음, 반환형 `Result<(), String>`
  - `src-tauri/src/main.rs:1960-1995`: 해제에도 진행 이벤트·취소 확인·부분 결과 롤백 없음
  - `src/components/FilePane.svelte:1041`: 대상 이름이 항상 `archive.zip`이며 기존 파일 정책 없음
- Expected: 문서화된 취소·진행·롤백·폴더 처리 계약이 실제 코드와 테스트로 닫혀야 한다.
- Actual: 기본 압축·해제 루프만 있고 안전·진행 계약이 없다.
- Impact: 대용량 파일에서 과도한 메모리 사용, 취소 불가, 오류 시 불완전 ZIP 또는 부분 해제 결과, 폴더 선택의 거짓 성공이 발생할 수 있다.
- Suggested Fix: 임시 파일 기반 스트리밍 압축, 작업 ID별 취소, 진행 이벤트, 오류·취소 시 임시 산출물 제거, 디렉터리 재귀 및 명시적 충돌 정책을 구현한다. 구현 전 문서의 현재 상태를 완료에서 미완료로 정정한다.
- Re-audit Method: 파일·폴더 혼합, 대용량 파일, 동일 대상명, 중간 취소, 손상 ZIP fixture를 사용한다.
- Owner: Architect / Coder

### [IMP-F007] 문서의 삭제 Undo는 실제 파일 복원이 아니라 삭제 행 재삽입임

- Pass: Implementation
- Pattern: `IMP-001`, `IMP-004`
- Area: 안전 삭제와 실행 취소
- Severity: **Major**
- Status: `Needs Fix`
- Summary: 삭제는 OS 휴지통으로 이동하지만 Undo는 파일을 복원하지 않고 메모리 배열에 항목만 다시 넣는다.
- Evidence:
  - `spec.md:23`, `32`: 삭제된 파일 복원이 정상 작동해야 함
  - `IMPLEMENTATION_SUMMARY.md:24`: Undo 복원 처리 완료 주장
  - `src/components/ScanView.svelte:613-617`: 휴지통 이동 후 메모리에서 제거
  - `src/components/ScanView.svelte:641-646`: Undo는 `files = [...files, ...restored]`만 수행
  - Rust에 휴지통 복원 명령 없음
- Expected: Undo 후 원래 경로에 파일이 실제로 존재하고 후속 작업이 가능해야 한다.
- Actual: UI에 존재하지 않는 경로의 유령 행만 다시 나타난다.
- Impact: 핵심 안전성 약속이 깨지고 사용자가 복구됐다고 오인할 수 있다.
- Suggested Fix: OS 휴지통 복원 기능을 신뢰성 있게 구현하기 전에는 앱 내 Undo를 제거하거나 “목록 되돌리기 아님/휴지통에서 수동 복원”으로 명확히 바꾼다.
- Re-audit Method: 임시 파일 삭제 → Undo → 원 경로 존재·내용 해시·후속 스캔 가능 여부를 확인한다.
- Owner: Architect / Coder

### [IMP-F008] 사용자에게 노출된 일부 버튼과 문서 기능에 실행 경로가 없음

- Pass: Implementation
- Pattern: `IMP-002`, `DOC-BACKFILL-001`
- Area: UI 가시 기능과 orphan 명령
- Severity: **Minor**
- Status: `Needs Fix`
- Summary: 상단 메뉴 5개와 Pattern 버튼은 이벤트가 없고, 문서에 기재된 ZIP 내용 보기·탐색기 열기 명령은 프런트엔드 호출자가 없다.
- Evidence:
  - `src/components/MenuBar.svelte:8-12`: 클릭 핸들러 없는 버튼 5개
  - `src/components/Ribbon.svelte:65`: Pattern 버튼에 핸들러 없음
  - `src-tauri/src/main.rs:1634`, `530`: `get_zip_info`, `open_in_explorer` 구현
  - 프런트엔드 `cmd()` 호출 집합에는 두 명령이 없음
  - `CHANGELOG.md:121`, `213-214`에는 사용자 기능처럼 기록됨
- Expected: 클릭 가능한 기능은 실행되거나 명시적으로 disabled/예정 상태여야 한다.
- Actual: 무반응 버튼과 호출되지 않는 완료 기능이 혼재한다.
- Impact: “모든 기능 실행 가능” 기준을 충족하지 못하고 사용자 신뢰를 떨어뜨린다.
- Suggested Fix: 미구현 UI를 disabled 및 단계 표시로 바꾸거나 실제 호출 경로를 완성하고 문서를 정렬한다.
- Re-audit Method: 모든 가시 버튼의 이벤트 핸들러와 최종 효과를 표로 재추적한다.
- Owner: Product / Coder

## 5. Pass 2 — Debug / Engineering Quality Findings

### [DBG-F001] 덮어쓰기에서 기존 대상을 먼저 삭제해 복사 실패 시 데이터가 손실됨

- Pass: Debug
- Pattern: `DBG-001`, `TEST-001`
- Area: 파일 복사·이동 충돌 처리
- Severity: **Critical**
- Status: `Hold`
- Summary: 덮어쓰기를 선택하면 기존 대상 파일 또는 디렉터리를 즉시 삭제하고 이후에 새 데이터를 복사한다. 복사 실패 시 기존 대상 복구가 없다.
- Evidence:
  - `src-tauri/src/main.rs:1158-1165`: 복사 덮어쓰기 대상 선삭제
  - `src-tauri/src/main.rs:1187-1231`: 삭제 후 실제 복사, 실패는 오류 누적만 수행
  - `src-tauri/src/main.rs:1395-1401`: 이동 덮어쓰기 대상 선삭제
  - `src-tauri/src/main.rs:1425-1496`: rename 실패 시 copy+delete fallback, 기존 대상 롤백 없음
- Expected: 새 데이터를 임시 경로에 완전히 쓰고 검증한 뒤 원자적으로 교체하거나, 실패 시 기존 대상이 보존되어야 한다.
- Actual: 원본 읽기 오류, 디스크 부족, 권한 오류, 취소 등에서 기존 대상이 이미 삭제된 상태가 될 수 있다.
- Impact: 사용자 데이터 손실. 디렉터리 충돌에서는 기존 대상 트리 전체가 사라질 수 있다.
- Suggested Fix: same-directory 임시 대상에 완전 복사·flush·검증 후 원자적 교체하고, 교체 실패 시 백업을 복구한다. 디렉터리는 병합/교체 정책을 별도 설계한다.
- Re-audit Method: 기존 대상이 있는 상태에서 원본 중간 읽기 실패, 대상 디스크 부족, 취소를 주입하고 기존 대상 해시와 트리가 보존되는지 확인한다.
- Owner: Architect / Coder

### [DBG-F002] 원본 폴더를 자기 하위로 복사·이동하는 경로 관계를 차단하지 않음

- Pass: Debug
- Pattern: `DBG-001`, `SEC-004`, `TEST-001`
- Area: 재귀 복사·이동 경계
- Severity: **Critical**
- Status: `Hold`
- Summary: `src == target`만 검사하며 대상이 원본의 하위 경로인지 검사하지 않는다.
- Evidence:
  - `src-tauri/src/main.rs:1105-1111`, `1346-1352`: 동일 경로만 차단
  - `src-tauri/src/main.rs:899-904`: 대상 디렉터리를 만든 뒤 원본을 열거
  - `src-tauri/src/main.rs:921-932`: 발견한 하위 디렉터리를 계속 재귀 복사
- Expected: 정규화·canonicalize한 대상이 원본과 같거나 원본 하위이면 시작 전에 거부해야 한다.
- Actual: 예를 들어 `A`를 `A\child`로 복사하면 생성된 `A\child\A`가 다시 원본 열거에 포함되어 자기 복사가 반복될 수 있다.
- Impact: 디스크 고갈, 경로 길이 폭증, 긴 중단 시간, 불완전 데이터, 이동 fallback 시 원본 삭제 위험.
- Suggested Fix: source/destination canonical path 관계 검사, junction/symlink 정책, 재귀 중 동적 대상 제외를 추가한다.
- Re-audit Method: 자기 자신, 직접 하위, 다단계 하위, junction을 통한 하위 경로 fixture를 모두 거부하는지 확인한다.
- Owner: Architect / Coder

### [DBG-F003] 핵심 파일 관리자·검색 로직에 자동화 테스트가 0건임

- Pass: Debug
- Pattern: `TEST-001`, `DBG-002`
- Area: 결정적 회귀 검증
- Severity: **Major**
- Status: `Needs Fix`
- Summary: `cargo test`는 성공했지만 실행한 테스트가 0개이고 프런트엔드 테스트 스크립트도 없다.
- Evidence:
  - 실행 결과: `running 0 tests`, `0 passed`
  - `package.json:6-13`: build/dev/preview/tauri만 있고 test/check 스크립트 없음
  - 저장소에 테스트 디렉터리와 fixture 없음
- Expected: 복사·이동·덮어쓰기·취소·검색 필터·탭 격리·권한 매핑을 실패 모드별로 검증해야 한다.
- Actual: 컴파일과 번들링만 자동 검증한다.
- Impact: 현재 확인된 ACL 누락, 열거값 불일치, 데이터 손실 경로가 빌드 성공 상태로 남는다.
- Suggested Fix: Rust 파일 작업 단위 테스트, 임시 디렉터리 통합 테스트, Svelte 상태 테스트, Tauri invoke E2E를 추가한다.
- Re-audit Method: 각 Critical/Major finding의 재현 테스트가 수정 전 실패·수정 후 통과하는지 확인한다.
- Owner: Coder / Auditor

### [DBG-F004] 파일 작업 취소가 전역 AtomicBool 하나로 공유됨

- Pass: Debug
- Pattern: `DBG-002`
- Area: 동시 파일 작업 상태
- Severity: **Major**
- Status: `Needs Fix`
- Summary: 좌우 패널에서 동시에 시작한 복사·이동은 같은 취소 플래그를 공유하며 새 작업 시작이 이전 취소 상태를 초기화한다.
- Evidence:
  - `src-tauri/src/main.rs:767-785`: 전역 `FILE_OP_CANCELLED`
  - `src-tauri/src/main.rs:1049-1055`, `1282-1288`: 각 작업 시작 시 같은 플래그 reset
- Expected: 작업 ID별로 취소 상태가 격리되어야 한다.
- Actual: 한 패널의 취소가 다른 작업도 취소하거나 새 작업이 기존 작업의 취소를 해제할 수 있다.
- Impact: 동시 작업에서 취소 대상이 불확정하며 데이터 작업 예측 가능성이 낮다.
- Suggested Fix: `operationId` 기반 취소 레지스트리와 진행 이벤트 필터를 사용한다.
- Re-audit Method: 좌우 패널에서 두 작업을 동시에 시작하고 한 ID만 취소한다.
- Owner: Architect / Coder

### [DBG-F005] 썸네일 캐시 키가 요청 크기를 포함하지 않음

- Pass: Debug
- Pattern: `DBG-002`
- Area: 미리보기·갤러리 캐시 일관성
- Severity: **Minor**
- Status: `Needs Fix`
- Summary: 갤러리는 120×120, 미리보기는 400×300을 요청하지만 캐시 키는 경로와 수정 시각만 포함한다.
- Evidence:
  - `src/components/GalleryView.svelte:27`: 120×120
  - `src/components/PreviewPane.svelte:68`: 400×300
  - `src-tauri/src/main.rs:1895-1896`: 키에 `width`, `height` 없음
- Expected: 크기별 캐시 또는 하나의 원본 캐시에서 요청 크기로 파생해야 한다.
- Actual: 먼저 생성된 크기가 이후 모든 요청에 재사용된다.
- Impact: 미리보기가 저해상도이거나 갤러리가 불필요하게 큰 데이터를 로드한다.
- Suggested Fix: 캐시 키에 크기와 인코더 버전을 포함한다.
- Re-audit Method: 동일 이미지를 두 순서로 요청하고 반환 이미지 크기를 확인한다.
- Owner: Coder

### [DBG-F006] 빌드 체인은 성공하지만 경고와 런타임 검증 공백이 남음

- Pass: Debug
- Pattern: `BUILD-001`, `IMP-003`
- Area: 빌드 재현성
- Severity: **Info**
- Status: `Verified`
- Summary: 승인된 외부 실행에서 프런트엔드, Rust, Tauri no-bundle 빌드는 성공했다. 다만 경고 6건과 런타임 smoke 부재가 있다.
- Evidence: 본 리포트 3장 실행 명령 결과
- Expected: 빌드 성공 여부와 기능 실행 검증을 분리해 기록한다.
- Actual: 빌드는 성공했으나 기능 실행 가능성은 별도 finding에서 실패했다.
- Impact: 빌드 성공을 릴리스 가능 판정으로 오해하면 안 된다.
- Suggested Fix: 경고를 정리하고 package smoke에 capability 호출 검증을 포함한다.
- Re-audit Method: clean build와 패키지 실행 smoke를 함께 수행한다.
- Owner: Coder / Auditor

## 6. Pass 3 — Security Findings

### [SEC-F001] WebView 보안 경계가 광범위한 파일 권한에 비해 과도하게 개방됨

- Pass: Security
- Pattern: `SEC-002`, `SEC-008`
- Area: Tauri renderer trust boundary
- Severity: **Major**
- Status: `Needs Fix`
- Summary: CSP가 비활성화되고 global Tauri API, devtools, 전체 asset protocol scope가 함께 활성화돼 있다. 현재 코드에서 직접 XSS가 확인된 것은 아니지만, 렌더러 침해 시 강력한 파일 명령으로 이어지는 방어 심층성이 부족하다.
- Evidence:
  - `src-tauri/tauri.conf.json:23`: `csp: null`
  - `src-tauri/tauri.conf.json:24-31`: asset protocol `allow: ["**"]`
  - `src-tauri/tauri.conf.json:33`: `withGlobalTauri: true`
  - `src-tauri/Cargo.toml:15`: `devtools` feature 상시 활성
  - `src-tauri/permissions/allow-custom-commands.json`: 복사·이동·삭제·이름변경 등 광범위 파일 변경 명령 허용
- Expected: 파일 관리자처럼 강한 로컬 권한을 가진 앱은 CSP, 최소 API 노출, release devtools fence, 최소 asset scope를 적용해야 한다.
- Actual: 렌더러 쪽 1차 방어가 약하고 명령은 사용자 제공 절대 경로를 직접 처리한다.
- Impact: 향후 DOM 주입 또는 외부 콘텐츠 유입 취약점이 생기면 로컬 파일 읽기·변경 피해가 확대될 수 있다.
- Suggested Fix: release CSP 정의, `withGlobalTauri` 필요성 제거 검토, devtools 개발 전용 feature gate, asset scope 최소화, 명령별 경로·행위 정책을 설계한다.
- Re-audit Method: release 설정을 기준으로 CSP/devtools/global API/asset scope를 확인하고 renderer 주입 회귀 테스트를 수행한다.
- Owner: Architect / Security
- Notes: 실제 exploit을 입증한 finding이 아니라 현재 권한 조합의 방어 심층성 finding이다.

## 7. Cross-Pass Conflicts

### [XPF-F001] 빌드 성공과 런타임 기능 실행 가능성이 충돌함

- Related Findings: `IMP-F001`, `DBG-F003`, `DBG-F006`
- Conflict: 프런트엔드·Rust·Tauri 빌드는 모두 성공하지만 8개 신규 명령은 capability에 없어 실제 WebView에서 실행되지 않는다.
- Resolution: 빌드 성공은 구현 존재 증거로만 인정하고, 사용자 기능 완료 증거로 인정하지 않는다.
- Gate Impact: Phase 4B~4F 완료 판정 불가.
- Required Fix Before PASS: capability 매핑과 실제 invoke E2E 통과.

### [XPF-F002] 문서의 안전·완료 주장과 파일시스템 실제 효과가 충돌함

- Related Findings: `IMP-F006`, `IMP-F007`, `DBG-F001`, `DBG-F002`
- Conflict: 문서는 안전 삭제, Undo 복원, 압축 취소·롤백, 안정적 파일 관리를 완료로 선언하지만 구현은 UI 상태 복원, 부분 압축, 선삭제 덮어쓰기, 자기 하위 재귀를 포함한다.
- Resolution: 보안·데이터 무결성 경계를 우선하여 완료 주장을 기각하고 `Hold`로 판정한다.
- Gate Impact: 파일 관리자 핵심 기능 릴리스 불가.
- Required Fix Before PASS: 데이터 무결성 알고리즘 재설계와 실패 주입 테스트.

## 8. PASS 전 필수 수정 순서

1. `DBG-F001`: 덮어쓰기 선삭제를 제거하고 원자적 교체·롤백을 구현한다.
2. `DBG-F002`: 원본/대상 canonical 경로와 ancestry 검증을 추가한다.
3. `IMP-F001`: 신규 8개 명령의 capability를 최소 권한으로 연결한다.
4. `IMP-F007`: Undo를 실제 복원으로 구현하거나 거짓 안전 UI를 제거한다.
5. `IMP-F006`: 압축·해제 진행률, 취소, 롤백, 디렉터리, 충돌 계약을 구현한다.
6. `IMP-F002`~`IMP-F005`: 검색 열거값, 탭 격리, 취소, 결과 동기화를 수정한다.
7. `DBG-F003`: 위 실패 모드를 자동 테스트로 잠근다.
8. `SEC-F001`: release renderer 보안 경계를 강화한다.
9. 문서의 “구현 완료” 문구를 실제 검증 상태와 동기화한다.

## 9. Accepted Risks

없음. 본 감사에서 식별한 Critical/Major finding에 대해 책임자, 사유, 만료 조건이 포함된 명시적 위험 수용 기록이 제공되지 않았다.

## 10. Needs Spec Clarification

### [NSC-001] “Windows Share”의 제품 의미

- Evidence: UI는 “공유 (Windows)”로 표시하지만 `share_file_windows`는 `open_in_explorer`를 호출해 탐색기에서 항목을 선택할 뿐 OS 공유 창을 열지 않는다 (`src-tauri/src/main.rs:1997-2005`).
- Clarification Needed: Phase 4F의 목표가 Windows 공유 UI 호출인지, 탐색기에서 위치 표시인지 명확히 정해야 한다.
- Gate Impact: 명세 확정 전 현재 기능을 “공유” 완료로 판정할 수 없다.

### [NSC-002] 검색 결과에서 허용할 파일 변경 작업 범위

- Evidence: 결과 탭이 일반 파일 목록의 전체 컨텍스트 메뉴를 재사용한다.
- Clarification Needed: 검색 결과에서 rename/delete/move/compress를 모두 허용할지, 허용한다면 결과 갱신·재검색 정책을 정의해야 한다.
- Gate Impact: `IMP-F005` 수정 설계에 필요하다.

## 11. 남은 리스크

- 실제 GUI에서 capability 거부 오류 메시지가 사용자에게 어떻게 표시되는지는 E2E 부재로 검증하지 못했다.
- Windows 휴지통, 네트워크 드라이브, junction, 권한 제한 폴더, 260자 초과 경로의 실제 동작은 안전 fixture 없이 실행하지 않았다.
- `trash` 크레이트의 플랫폼별 복원 지원 여부와 제품 요구가 확정되지 않았다.
- 압축 해제는 `enclosed_name()`으로 Zip Slip 경로를 제한하지만, 압축 폭탄의 크기·파일 수 제한은 없다.
- 미리보기 비동기 요청은 빠른 선택 변경 시 이전 응답이 최신 선택을 덮을 가능성이 있으나, 본 감사에서는 별도 finding으로 승격하지 않았다.
- `to_long_path`는 Windows 중심 구현이며 비-Windows 빌드 동작은 검증하지 않았다.

## 12. 재감사 체크리스트

- [ ] `IMP-F001`: 호출 22개가 handler와 capability에 모두 존재함
- [ ] `IMP-F002`: 파일/폴더/전체 검색 fixture 통과
- [ ] `IMP-F003`: Tab A/B 좌우 검색 상태 격리 E2E 통과
- [ ] `IMP-F004`: 검색 취소 후 늦은 결과 무시
- [ ] `IMP-F005`: 검색 결과 파일 작업 후 실제 경로와 UI 일치
- [ ] `IMP-F006`: 압축 스트리밍·진행·취소·롤백·폴더·충돌 테스트 통과
- [ ] `IMP-F007`: Undo 후 원 경로와 파일 해시 복원
- [ ] `DBG-F001`: 덮어쓰기 실패 주입 시 기존 대상 보존
- [ ] `DBG-F002`: 자기 하위 및 junction 우회 복사·이동 거부
- [ ] `DBG-F004`: 동시 작업 중 지정 ID만 취소
- [ ] `DBG-F005`: 크기별 썸네일 캐시 일치
- [ ] `SEC-F001`: release CSP/devtools/global API/asset scope 검증
- [ ] Rust와 프런트엔드 기능 테스트가 0건이 아님
- [ ] `npm.cmd run build`, `cargo test`, `cargo check`, Tauri package smoke 모두 통과
- [ ] README, CHANGELOG, spec, designs, implementation summary의 완료 주장이 실행 증거와 일치

## 13. 최종 결정

**HOLD**

판단 근거는 다음과 같다.

- Critical 2건이 남아 있어 `AI_AUDIT_DOC_STANDARD.md`의 Phase gate상 PASS가 불가능하다.
- Major finding이 명시적 Accepted Risk 없이 12건 남아 있다.

## 14. 재검토 및 수정 반영 — 2026-07-10

### 적용 완료

- `IMP-F001`의 8개 누락 IPC 명령을 `allow-custom-commands` permission에 추가했다.
- 수정은 capability 설정에만 한정했다. Tauri 공식 보안 문서에 따라 해당 permission은 `main` capability가 참조하므로, main WebView의 invoke 권한에 반영된다.

### 이번 작업에서 보류한 소스 수정

제공된 D3D Protocol의 Permissions 항목은 쓰기를 `documentation`, `config`, `version_files`로 제한한다. 따라서 다음 Rust/Svelte 소스 수정은 사용자 요청 범위에는 포함되지만 현재 프로젝트 작업 권한에는 포함되지 않아 수행하지 않았다.

- Critical: `DBG-F001` 덮어쓰기 선삭제, `DBG-F002` 자기 하위 복사·이동
- Major: `IMP-F002`~`IMP-F007`, `DBG-F003`~`DBG-F005`, `SEC-F001`

위 항목은 특히 데이터 손실과 관련되어 임의로 부분 수정하지 않았다. 소스 쓰기 권한이 명시되면 각 finding에 대해 재현 테스트를 먼저 추가한 뒤 수정·빌드·E2E smoke 순서로 처리해야 한다.

### 재검토 결과

- `IMP-F001`: 설정상 **수정 완료, 런타임 재검증 대기**
- `IMP-F002`: **수정 완료** — Rust가 UI 계약의 `file`/`folder`를 인식하며 이전 `files`/`folders`도 호환 처리한다.
- `IMP-F003`: **수정 완료** — 탭 ID와 패널 방향으로 `FilePane`을 key 처리해 다른 탭의 검색 상태가 재사용 인스턴스에 누수되지 않게 했고, 모듈 세션 저장소로 비활성 탭의 검색 조건·결과·진행 상태를 복원한다.
- `IMP-F004`: **수정 완료** — 취소 또는 대체된 검색 ID의 늦은 성공·실패 응답은 현재 화면 상태를 변경하지 않는다.
- `IMP-F005`: **수정 완료** — 검색 결과에서 복사·삭제·이름 변경 후 결과 탭을 닫아 오래된 경로에 대한 후속 작업을 막는다.
- `IMP-F007`: **수정 완료(안전 축소)** — 실제 파일 복원 명령이 없으므로 유령 행 재삽입을 제거하고 앱 내 Undo를 비활성화했다. 사용자는 Windows 휴지통에서 복원해야 한다.
- `DBG-F001`: **수정 완료(안전 축소)** — 원자적 교체·백업 복구 구현 전 덮어쓰기 요청을 거부해 기존 대상을 보존한다.
- `DBG-F002`: **수정 완료** — canonical 경로 기준으로 원본과 같거나 원본 하위인 대상의 폴더 복사·이동을 차단한다.
- `DBG-F005`: **수정 완료** — 썸네일 캐시 키에 요청 가로·세로 크기와 인코더 버전을 포함한다.
- `SEC-F001`: **부분 수정** — CSP를 활성화하고 IPC·로컬 자산만 허용하도록 제한했으며, 전체 asset protocol scope·전역 Tauri API·상시 devtools feature를 제거했다. 릴리스 WebView에서 CSP 위반이 없는지의 수동 smoke는 남아 있다.
- `IMP-F006`: **부분 수정** — ZIP은 폴더를 재귀적으로 포함하고 대상 파일을 덮어쓰지 않으며, 임시 파일에 스트리밍으로 작성한 뒤 성공 시에만 확정한다. 압축 해제는 격리 임시 폴더에서 완성한 후 충돌 없는 최상위 항목만 확정하고 실패 시 임시 폴더를 제거한다. 작업별 취소·진행률은 남아 있다.
- `DBG-F004`: **수정 완료(안전 축소)** — 전역 취소 플래그가 동시 작업을 교차 중단시키는 것을 막기 위해 작업별 취소 ID 계약이 구현되기 전까지 파일 작업 취소 UI를 비활성화하고 준비 상태를 표시한다.
- `IMP-F008`: **수정 완료(안전 축소)** — 실행 경로가 없는 상단 메뉴와 Pattern 버튼을 비활성화했으며, 실제 동작이 탐색기 선택 표시인 기능은 “Windows 공유” 대신 “탐색기에서 표시”로 정정했다.
- `DBG-F003`: **부분 수정** — 원본 폴더의 자기 하위 복사·이동을 재현하는 Rust 단위 테스트를 추가해 `cargo test`에서 통과했다. 복사 실패 주입, 검색, ZIP, Tauri IPC smoke fixture는 추가로 필요하다.
- `DBG-F006`: **수정 완료** — 미사용 import·매개변수와 호환 래퍼 3개를 정리해 Rust 경고 없이 `cargo test`와 `cargo check`를 통과했다.
- JSON 구문과 신규 8개 명령의 permission 포함 여부를 확인했으며, `cargo check --manifest-path src-tauri/Cargo.toml` 및 `npm.cmd run tauri -- build --debug --no-bundle`가 성공했다. Rust 경고 6건은 기존 finding `DBG-F006`과 동일하며 이번 설정 변경으로 새로 발생하지 않았다.
- 실제 WebView에서 8개 명령을 호출하는 smoke/E2E는 저장소에 하네스가 없어 수행하지 못했다. 따라서 capability 설정의 정적·빌드 검증은 완료했지만 사용자 런타임 효과는 재검증 대기 상태다.
- 2026-07-10 실제 디버그 실행 파일을 기동해 `MDI Cleaner` 창과 WebView 컨테이너가 생성되는 것은 확인했다. 그러나 연결된 Windows 자동화 환경이 캡처한 창 활성화를 반복적으로 거부해 클릭 기반 IPC·CSP smoke는 실행할 수 없었다. 이는 앱 빌드 실패가 아닌 검증 환경 제약이며, 사용자 데스크톱 또는 별도 E2E 하네스에서 재검증해야 한다.
- 전체 판정: **HOLD 유지** — 정적·빌드 검증은 완료했지만 실제 WebView invoke smoke와 충분한 파일시스템 실패 주입 테스트가 아직 없다.
- 파일 관리자 핵심 동작에 데이터 손실 및 재귀 자기 복사 가능성이 있다.
- 검색과 Phase 4B~4F 기능은 UI·문서·Rust 구현이 존재해도 capability와 상태 계약이 닫히지 않았다.
- 테스트가 0건이어서 수정 후 회귀 방지 근거가 없다.

빌드 가능한 상태는 확인했지만, 실제 모든 기능이 실행 가능하고 데이터 안전성이 보장되는 상태는 확인되지 않았다. 재감사는 Critical 2건과 IPC 권한 누락을 먼저 해소한 후, 격리된 파일 fixture와 실제 Tauri WebView E2E를 사용해 수행해야 한다.
