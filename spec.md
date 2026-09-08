# MDI Cleaner 시스템 마스터 스펙 (spec.md)

이 문서는 **MDI Cleaner(Massive Data Intelligence Cleaner)**의 시스템 기획, 스펙, 설계, 타입 정의, 그리고 코어 알고리즘 공식을 규정하는 최상위 마스터 명세서(Source of Truth)다.

---

## 1. 문서 운영 규칙
- **문서 수정 규칙**: 코드베이스 변경 시, 본 명세서가 먼저 갱신되어야 한다. 코드와 문서의 정합성은 100% 유지되어야 한다.
- **작성 언어**: `README.md`를 제외한 모든 프로젝트 문서는 **한국어**로만 작성 및 관리한다.
- **인코딩 표준**: 모든 문서 파일 및 소스 코드 파일의 I/O는 **UTF-8** 인코딩을 준수해야 한다.

---

## 2. 프로젝트 정체성
**MDI Cleaner**는 수십만 개의 파일이 적재된 대용량 스토리지(Downloads, NAS, 드라이브 백업 등)에서 단순히 해시가 일치하는 중복 파일뿐만 아니라, 오타나 공백, 수식어가 붙어 **"의미적으로 거의 유사한" 파일들을 초고속으로 탐색, 분류 및 안전하게 정리하는 데스크톱 애플리케이션**이다.

---

## 3. 목표와 성공 기준
### 3.1 프로젝트 목표
- **의미적 중복 탐지**: 해시 기반 완전 중복 탐지에 머무르지 않고 파일명의 토큰 분석과 오타 감지 알고리즘을 결합하여 유사 중복 그룹을 식별한다.
- **극한의 성능 확보**: 100,000개 이상의 대규모 파일 스캔 시 전체 분석을 30초 내에 완수한다.
- **사용자 통제성 및 안전성**: 전체 hash와 identity가 검증된 exact 중복만 자동 선택하며, 최종 삭제는 확인과 backend 재검증 후 휴지통 API를 사용한다. 앱 내 Undo는 제공하지 않는다.
- **MDI 탭 격리성**: 유사도 분석은 탭별·패널별 `ScanSessionState`로 격리되어야 하며, 한 탭의 왼쪽 또는 오른쪽 스캔 결과가 다른 탭의 파일 패널 렌더링, 선택 상태, 진행률, 취소 동작을 변경해서는 안 된다.

### 3.2 성공 기준 (Success Criteria)
- **처리 속도**: Ryzen 7 5800X / NVMe SSD 환경 기준:
  - 1,000개 스캔 및 그룹화: 1.5초 이내
  - 10,000개 스캔 및 그룹화: 5.0초 이내
  - 100,000개 스캔 및 그룹화: 25.0초 이내
- **정확성**: 완전 중복(해시 일치)은 100% 그룹핑되며, 유사 중복은 이름 토큰의 Jaccard 점수 및 Levenshtein 거리를 조합한 임계값 조건에 부합할 시 누락 없이 그룹화된다.
- **안전성**: 보호 루트와 stale identity 삭제를 backend에서 거부하고 휴지통 이동 결과를 item별로 표시한다. 복원은 Windows 휴지통에서 수동으로 수행한다.
- **탭 격리 검증**: Tab A 왼쪽 패널에서 스캔 결과 화면이 열린 상태로 Tab B를 생성·선택하면 Tab B의 왼쪽 패널은 독립 `FilePane` 또는 자체 `ScanView` 상태를 렌더링해야 하며, Tab A의 스캔 결과가 Tab B에 재사용되면 실패로 판정한다.

---

## 4. 비목표 (Non-Goals)
- **실시간 파일 감시**: 디렉토리 변화를 감시하는 Daemon이나 백그라운드 파일 모니터링 기능은 구현하지 않는다.
- **네트워크 및 클라우드 중복 제거**: Google Drive, OneDrive 등 클라우드 스토리지 API와의 직접 연동 및 스캔은 지원하지 않는다. (로컬 마운트된 드라이브만 스캔 대상)
- **자체 휴지통 구현**: OS 자체의 Recycle Bin 인프라를 사용하며, 파일 영구 삭제 및 독자적인 파일 보관함 구현은 배제한다.
- **탭 간 스캔 결과 공유 금지**: 성능 최적화를 이유로 화면 상태(`selectedIds`, `expandedGroups`, `sortMode`, `filterType`, `scanProgress`)를 전역 싱글턴에 저장하거나 여러 탭이 동일 `ScanView` 인스턴스를 공유하는 방식은 구현하지 않는다. 캐시 파일은 백엔드 파일 메타데이터 재사용만 허용하며 UI 세션 공유에는 사용하지 않는다.

---

## 5. 동결된 핵심 결정
- **런타임 구조**: 백엔드는 **Rust (Tauri v2)**, 프론트엔드는 **Svelte 5 (Vanilla JS + CSS)** 기반의 단일 데스크톱 웹 뷰 구조로 동결한다.
- **저장 및 캐싱 방식**: `%APPDATA%/mdi-cleaner/cache/`의 `{hash}.mdc.zst`에 크기 제한 JSON+zstd schema v2를 원자 저장한다. 단일/전체 크기와 파일 수 eviction을 강제하며 cache는 destructive identity 검증을 대신하지 않는다.
- **입력 범위 및 경로 처리**: Windows의 260자 경로 제한을 우회하기 위해 백엔드 파일 입출력 시 모든 로컬 경로를 Windows Long Path 프리픽스 `\\?\`로 변환하여 처리한다.
- **안전 삭제 정책**: Windows OS 휴지통 API(`trash` 크레이트)를 통해 비파괴적으로 삭제한다.
- **탭별 스캔 상태 정책**: `scanSide`, `scanPath`와 같은 루트 전역 단일 스캔 상태는 폐기 대상으로 동결한다. 스캔 화면의 활성 여부, 대상 경로, 결과 파일, 선택 집합, 진행률, 취소 상태는 반드시 `TabState.leftScan` 또는 `TabState.rightScan` 내부에 저장한다.
- **스캔 식별자 정책**: 모든 스캔 실행은 `scanId = scan:{tabId}:{side}:{startedAtMs}` 형식의 문자열 식별자를 가진다. 프론트엔드 이벤트 수신부는 payload의 `scanId`가 현재 패널의 `activeScanId`와 일치할 때만 진행률과 그룹핑 상태를 갱신한다.

---

## 6. 기술 스택과 아키텍처 원칙
- **Tauri v2**: 백엔드 시스템 명령 노출 및 IPC 통신 브리지 역할
- **Rust Core**: CPU 바운드 연산 및 파일 시스템 접근 담당
  - `std::fs::read_dir`: 각 경로 성분의 symlink/reparse를 거부하는 no-follow 디렉터리 순회
  - `rayon`: CPU 멀티 코어를 이용한 멀티스레드 해싱 및 유사도 연산
  - `xxhash-rust`: exact 판정을 위한 전체 파일 스트리밍 해시에 `XXH3_128` 알고리즘 채택
  - `trash`: Windows Recycle Bin 연동
  - `zstd` & `serde_json`: 크기 제한 cache 압축 및 schema 직렬화
- **Svelte 5**: Runes(`$state`, `$derived`, `$effect`)를 이용한 실시간 반응형 데이터 바인딩 및 60fps 대용량 가상 스크롤 렌더링. CSS 프레임워크를 사용하지 않는 Vanilla CSS 명도대비 5:4:1 레이아웃 테마 구현.

---

## 7. 런타임/빌드 파이프라인
```
[Frontend (Svelte 5)] ──(IPC: invoke/event)──> [Tauri Bridge] ──> [Rust Backend]
        │                                                                │
        └──(Virtual Scroll & UI) <── (Status/Progress) ──────────────────┘
```
- **스캐닝 파이프라인**:
  - `Prepare`: 프론트엔드에서 `prepare_scan(scanId)`를 호출하여 해당 스캔 세션의 취소 플래그를 `false`로 리셋한다.
  - `Stage 1 (Scan & Hash)`: no-follow 디렉터리 순회 -> 고해상도 identity cache 확인 -> 변경/신규 파일 전체를 스트리밍 XXH3 해싱 -> 최대 150ms 간격으로 `scan-progress` 이벤트 emit. 이벤트 payload에는 반드시 `scanId`, `tabId`, `side`를 포함한다.
  - `Stage 2 (Similarity Grouping)`: 완전 일치 해시 맵핑 -> 인버티드 인덱싱 -> Rayon 병렬 유사도 비교 -> Union-Find 병합 -> 진행률을 `scan-grouping` 이벤트로 emit. 이벤트 payload에는 반드시 `scanId`, `tabId`, `side`를 포함한다.
  - `Cache Save`: 스캔 완료 후 zstd 캐시를 동기 디스크 스레드로 저장하고 프론트엔드로 최종 `ScanResult` 반환. 반환 payload에는 `scanId`를 포함하여 늦게 도착한 결과가 다른 탭 상태를 덮어쓰지 못하게 한다.

---

## 8. 디렉터리 구조
```
mdi-cleaner/
├── .antigravity/            # AI 아카이브 및 지식 데이터베이스
├── src/                     # Svelte 5 프론트엔드
│   ├── components/          # 공통 및 화면 뷰 컴포넌트
│   ├── lib/                 # i18n, Tauri 브리지, 유틸리티 로직
│   ├── App.svelte           # 루트 레이아웃 (Commander 듀얼 패널 제어)
│   ├── global.css           # 전역 스타일시트
│   └── main.js              # 프론트엔드 엔트리 포인트
├── src-tauri/               # Rust 백엔드
│   ├── src/
│   │   ├── engine/          # 핵심 알고리즘 엔진
│   │   │   ├── cache.rs     # zstd 캐시 로드/저장
│   │   │   ├── mod.rs       # 모듈 내보내기
│   │   │   ├── model.rs     # 공통 데이터 구조체 정의
│   │   │   ├── scanner.rs   # 파일 시스템 수집 및 해싱
│   │   │   └── similarity.rs# Jaccard + Levenshtein 그룹핑
│   │   └── main.rs          # Tauri 커맨드 정의 및 러너
│   └── Cargo.toml           # 백엔드 의존성 설정
├── package.json             # 프론트엔드 의존성 및 빌드 스크립트
└── build.ps1                # 빌드 및 패키징 스크립트
```

---

## 9. 핵심 동작 정의
### 9.1 상태 전이도 (State Transition)
```
          ┌───────────────┐
          │     Ready     │
          └───────┬───────┘
                  │ prepare_scan() / scan_path()
                  ▼
          ┌───────────────┐
          │  Stage 1: Scan│ <── (no-follow read_dir / Rayon) 파일 수집 및 해싱
          └───────┬───────┘
                  │ scan-progress 이벤트 emit
                  ▼
          ┌───────────────┐
          │Stage 2: Group │ <── (Rayon) Jaccard + Levenshtein 연산
          └───────┬───────┘
                  │ scan-grouping 이벤트 emit
                  ▼
          ┌───────────────┐
          │  Cache Save   │ ──> 완료 후 ScanResult 반환 ──> Ready 상태 복귀
          └───────────────┘
```

### 9.2 파일 작업 취소 시나리오
- **스캔 중 취소**: `cancel_scan(scanId)` 명령이 들어오면 해당 `scanId`의 원자적 취소 플래그만 `true`가 되며, 다른 탭 또는 다른 패널에서 진행 중인 스캔은 취소되지 않는다. Rayon 병렬 반복 스레드 내부에서는 현재 작업의 `scanId`를 기준으로 취소 여부를 확인하고, 일치하는 세션만 조기 반환한다.
- **파일 이동/복사 중 취소**: `cancel_file_op(jobId)`가 지정 job 상태만 취소한다. 사전 용량 열거와 64KiB 청크 루프가 같은 ID를 확인하고 staging 산출물을 제거한다.

### 9.3 MDI 탭별 유사도 분석 상태 전이
탭별 스캔은 `Idle -> Scanning -> Grouping -> ReadyWithResults -> Closed` 상태로 전이한다. `Closed`는 해당 패널만 파일 뷰로 복귀하는 상태이며, 탭 자체를 닫는 동작과 동일하지 않다.

| 상태 ID | 생성 조건 | 소유 위치 | 허용 이벤트 | 다음 상태 |
| --- | --- | --- | --- | --- |
| `Idle` | 탭 생성 직후 또는 스캔 뷰 닫기 완료 | `TabState.{side}Scan` | `startScan(tabId, side, path)` | `Scanning` |
| `Scanning` | `prepare_scan(scanId)` 성공 후 `scan_path` 호출 | `TabState.{side}Scan` | `scan-progress`, `cancel_scan(scanId)` | `Grouping` 또는 `Closed` |
| `Grouping` | 파일 수집 완료 후 유사도 그룹화 시작 | `TabState.{side}Scan` | `scan-grouping`, `cancel_scan(scanId)` | `ReadyWithResults` 또는 `Closed` |
| `ReadyWithResults` | `ScanResult.scanId === activeScanId` 검증 통과 | `TabState.{side}Scan` | `autoSelect`, `delete`, `copy`, `move`, `closeScanView` | `ReadyWithResults` 또는 `Closed` |
| `Closed` | 사용자가 `파일뷰로 돌아가기`를 실행 | `TabState.{side}Scan` | `resetScanSession` | `Idle` |

---

## 10. 시스템 명세 (Tauri Command & Event)
백엔드와 프론트엔드가 주고받는 Tauri v2 IPC 사양서다.

### 10.1 등록된 Tauri 커맨드 (Tauri Commands)
1. `prepare_scan(scan_id: String)`: 지정된 스캔 세션의 취소 플래그를 `false`로 리셋한다.
2. `cancel_scan(scan_id: String)`: 지정된 스캔 세션의 취소 플래그를 `true`로 셋한다.
3. `scan_path(scan_id: String, path: String, tab_id: String, side: String) -> Result<ScanResult, String>`: 지정 경로를 비동기적으로 스캔 및 그룹화하고, 결과와 진행률 이벤트에 동일 `scan_id`를 포함한다.
4. `delete_verified_items(items: Vec<VerifiedDeleteItem>) -> Result<VerifiedDeleteResult, String>`: 현재 identity와 전체 hash를 재검증한 exact 파일만 휴지통으로 이동한다.
5. `get_system_paths() -> Vec<SystemPath>`: Desktop/Documents/Downloads와 현재 session grant root를 반환한다.
6. `get_sub_directories(path: String) -> Result<Vec<SystemPath>, String>`: 특정 경로 아래의 하위 폴더 목록을 조회한다.
7. `list_directory(path: String) -> Result<Vec<DirEntry>, String>`: 폴더 내 파일/폴더 상세 리스트를 정렬하여 반환한다.
8. `copy_files(job_id: String, sources: Vec<String>, dest_dir: String, on_conflict: String) -> Result<FileOpResult, String>`: job별 취소·진행 상태로 파일을 staging 복사한다.
9. `move_files(job_id: String, sources: Vec<String>, dest_dir: String, on_conflict: String) -> Result<FileOpResult, String>`: job별 취소·진행 상태로 파일을 이동한다.
10. `rename_item(path: String, new_name: String) -> Result<String, String>`: 단일 파일/폴더명을 변경한다.
11. `create_directory(parent_path: String, name: String) -> Result<String, String>`: 새 폴더를 생성한다.
12. `delete_items(paths: Vec<String>) -> Result<FileOpResult, String>`: 파일 목록을 안전하게 지우고 처리 통계를 응답한다.
13. `get_zip_info(path: String) -> Result<ZipInfo, String>`: ZIP 계열 압축 파일 내부 내용을 파싱하여 보여준다.
14. `open_in_explorer(path: String) -> Result<(), String>`: 검증된 파일의 포함 폴더 또는 검증된 폴더를 Windows 탐색기에서 연다.
15. `get_item_properties(request_id: String, path: String) -> Result<ItemProperties, String>`: request별 상세 속성을 취소 가능한 백그라운드 재귀 분석으로 반환한다.
16. `cancel_file_op(job_id: String) -> Result<(), String>`: 지정 복사/이동 작업을 취소한다.
17. `validate_path(path: String) -> Result<ValidatePathResult, String>`: 절대 경로와 존재·종류를 검증한다.
18. `search_files(criteria: SearchCriteria) -> Result<SearchResponse, String>`: 작업 ID별 검색과 `complete/warnings`를 blocking worker에서 반환한다.
19. `cancel_search(search_id: String)`: 지정 검색만 취소한다.
20. `read_text_file(path: String, max_len: usize) -> Result<String, String>`: 제한된 텍스트를 worker에서 읽는다.
21. `get_thumbnail(path: String, width: u32, height: u32) -> Result<String, String>`: 자원 예산과 버전 캐시를 적용한 PNG 썸네일을 worker에서 생성한다.
22. `compress_files(job_id: String, sources: Vec<String>, target_zip: String) -> Result<FileOpResult, String>`: 작업 ID별 압축·진행률·취소·staging을 제공한다.
23. `extract_zip(job_id: String, zip_path: String, dest_dir: String) -> Result<FileOpResult, String>`: ZIP 자원 한도와 staging을 적용해 해제한다.
24. `cancel_archive_job(job_id: String) -> Result<(), String>`: 지정 압축 작업만 취소한다.
25. `grant_external_root() -> Result<Option<SystemPath>, String>`: Rust OS folder picker 결과를 현재 프로세스 grant로 등록한다. WebView 경로 인수는 받지 않는다.
26. `revoke_external_root(path: String) -> Result<(), String>`: 등록된 session root만 철회한다.
27. `open_item(path: String) -> Result<(), String>`: 사용자의 명시적 activation에서 검증된 파일을 OS 기본 앱으로 연다.
28. `cancel_properties(request_id: String) -> Result<(), String>`: 지정 속성 재귀 작업만 취소한다.

`get_zip_info`는 Rust 내부 등록은 유지하지만 main WebView permission에는 포함하지 않는다. 실제 프런트 호출 집합만 `allow-custom-commands`에 허용하며 테스트는 숫자가 아니라 handler/call/permission 집합을 직접 대조한다. 실제 Share를 암시하던 중복 `share_file_windows` IPC는 제거하고 `open_in_explorer` 하나만 노출한다.

### 10.2 백엔드 발생 이벤트 (Tauri Events)
- `scan-progress`: Stage 1 해싱 진행률 (`ScanProgress` 구조체 전송). `scanId`, `tabId`, `side` 필드는 필수다.
- `scan-grouping`: Stage 2 유사도 분석 진행률 (`GroupingProgress` 구조체 전송). `scanId`, `tabId`, `side` 필드는 필수다.
- `file-op-progress`: `jobId`별 파일 복사/이동 진행 바이트와 대상 파일 통계 (`FileOpProgress` 구조체 전송)
- `file-conflict`: 파일 작업 대상 중복 발생 시 해결 다이얼로그 노출 트리거 (`FileConflict` 구조체 전송)
- `props-progress`: 속성 계산 시 백그라운드 재귀 조회 상태 전송 (`PropsProgress` 구조체 전송)
- `search-progress`: 검색 ID별 처리·매칭·현재 경로 상태 전송
- `archive-progress`: 압축 작업 ID별 단조 증가 바이트 진행률과 완료 상태 전송

---

## 11. 경계 타입과 계약 (Contracts)
프론트엔드와 백엔드의 IPC 데이터 직렬화 명세다.

### 11.1 Rust & TypeScript 타입 매핑
#### `FileEntry`
```rust
pub struct FileEntry {
  pub id: String,
  pub name: String,
  pub path: String,
  pub size_bytes: u64,
  pub date: String,
  pub hash: String, // WebView `contentHash`
  pub candidate_hash: String,
  pub head_hash: String,
  pub tail_hash: String,
  pub modified_ticks: String,
  pub creation_ticks: String,
  pub volume_id: String,
  pub file_id: String,
  pub exact_verified: bool,
  pub score: f32,
  pub group_id: String
}
```
```typescript
interface FileEntry {
  id: string;
  name: string;
  path: string;
  sizeBytes: number;
  date: string;
  contentHash: string;
  candidateHash: string;
  headHash: string;
  tailHash: string;
  modifiedTicks: string;
  creationTicks: string;
  volumeId: string;
  fileId: string;
  exactVerified: boolean;
  score: number;
  groupId: string;
}
```

#### `ScanResult`
```rust
pub struct ScanResult {
  pub scan_id: String,
  pub tab_id: String,
  pub side: String,
  pub files: Vec<FileEntry>,
  pub stats: Stats,
  pub complete: bool,
  pub warnings: Vec<String>
}
```
```typescript
interface ScanResult {
  scanId: string;
  tabId: string;
  side: "left" | "right";
  files: FileEntry[];
  complete: boolean;
  warnings: string[];
  stats: {
    scanned: number;
    groups: number;
    memoryMb: number; // 스캔 중 캐시 히트 수 임시 전달용
    candidatePairs: number;
  };
}
```

#### `FileOpResult`
```rust
pub struct FileOpResult {
    pub success: u32,
    pub skipped: u32,
    pub partial: u32,
    pub cancelled: bool,
    pub errors: Vec<String>,
    pub total_bytes: u64,
    pub completed_paths: Vec<String>,
}
```
```typescript
interface FileOpResult {
  success: number;
  skipped: number;
  partial: number;
  cancelled: boolean;
  errors: string[];
  totalBytes: number;
  completedPaths: string[];
}
```

`completedPaths`는 UI가 후속 상태를 안전하게 갱신하기 위한 커밋 증거다. `move`와 `delete`에서는 실제로 제거된 원본 요청 경로를, `copy`와 archive에서는 확정된 대상 경로를 담는다. 타 볼륨 move에서 복사는 끝났지만 원본 삭제가 실패한 `partial` 항목은 `completedPaths`에 포함하지 않는다.

#### `FileConflict`
```rust
pub struct FileConflict {
    pub job_id: String,
    pub conflict_id: String,
    pub file_name: String,
    pub source_path: String,
    pub target_path: String,
    pub source_size: u64,
    pub target_size: u64,
    pub is_dir: bool,
    pub remaining: u32,
}
```
```typescript
interface FileConflict {
  jobId: string;
  conflictId: string;
  fileName: string;
  sourcePath: string;
  targetPath: string;
  sourceSize: number;
  targetSize: number;
  isDir: boolean;
  remaining: number;
}
```


### 11.2 프론트엔드 MDI 스캔 세션 타입 계약
탭별 스캔 상태는 아래 타입으로 고정한다. 문서와 코드에서 이 타입을 벗어난 `scanSide`, `scanPath`, `scanFiles` 루트 전역 상태를 새로 만들면 정합성 실패로 간주한다.

```typescript
type PaneSide = "left" | "right";
type ScanPhase = "idle" | "scanning" | "grouping" | "ready" | "cancelled" | "error";

interface ScanSessionState {
  active: boolean;
  scanId: string | null;
  phase: ScanPhase;
  rootPath: string;
  files: FileEntry[];
  stats: ScanResult["stats"] | null;
  selectedIds: Set<string>;
  expandedGroups: Set<string>;
  progress: ScanProgress | null;
  grouping: GroupingProgress | null;
  errorMessage: string | null;
  startedAtMs: number;
  completedAtMs: number | null;
}

interface TabState {
  id: string;
  title: string;
  leftPath: string;
  rightPath: string;
  activePane: PaneSide;
  leftScan: ScanSessionState;
  rightScan: ScanSessionState;
}

interface ScanProgress {
  scanId: string;
  tabId: string;
  side: PaneSide;
  current: number;
  total: number;
  currentPath: string;
}

interface GroupingProgress {
  scanId: string;
  tabId: string;
  side: PaneSide;
  phase: string;
  current: number;
  total: number;
}
```

| 필드 | 의미 | 생성 조건 | 소비 위치 |
| --- | --- | --- | --- |
| `active` | 해당 패널이 `ScanView`를 렌더링해야 하는지 여부 | `startScan` 호출 시 `true`, 닫기 시 `false` | `TabGroup.svelte` 렌더링 분기 |
| `scanId` | 진행률·결과·취소를 묶는 세션 키 | `scan:{tabId}:{side}:{Date.now()}` | `ScanView.svelte`, Tauri 이벤트 리스너 |
| `phase` | 스캔 세션의 현재 단계 | 이벤트 또는 결과 수신 시 갱신 | 오버레이 및 버튼 활성화 |
| `selectedIds` | 해당 스캔 결과 안에서만 유효한 선택 집합 | 결과 수신 후 사용자 선택 또는 자동 선택 | 삭제, 복사, 이동 CTA |
| `progress`, `grouping` | Stage 1/2 진행률 payload | `scanId` 일치 이벤트 수신 시에만 갱신 | 진행률 오버레이 |

---

## 12. 저장/설정/진행 정책
- **캐시 자동 버전 무효화**: 캐시 포맷 구조가 바뀌거나 갱신될 시 `CACHE_VERSION = 1` 변수를 변경한다. 파일 헤더의 캐시 버전이 일치하지 않을 경우, 백엔드는 기존 캐시 파일을 휴지통 이동 없이 강제로 디렉토리에서 영구 삭제하고 Full Scan으로 이행한다.
- **다국어 저장 정책**: 사용자가 프론트엔드에서 설정한 언어 정보는 브라우저 `localStorage`의 `mdi-lang` 키로 저장(기본값: `'en'`)되며, UI 렌더링 시 Svelte 5 Reactive Store가 이를 감지하여 번역 함수 `t(key)`를 통해 자동 반영한다.

---

## 13. 동결된 공식
유사 중복 판정을 수행하는 백엔드의 동결된 수학적 및 알고리즘 공식이다.

### 13.1 Jaccard 유사도
$$J(A, B) = \frac{|A \cap B|}{|A \cup B|}$$
- $A$: 파일명 A의 토큰 집합 (확장자 제외, 알파벳 소문자 정규화, 특수문자 공백 치환 후 토큰 추출)
- $B$: 파일명 B의 토큰 집합
- Jaccard 임계값: 기본적으로 아래의 통합 점수 공식의 분기 조건으로 동작한다.

### 13.2 최적화 Levenshtein 거리 (Levenshtein Bounded)
- 연산 복잡도 $O(n \times m)$를 완화하기 위해 상한선 임계값 `max_distance` 설정.
- `max_distance` 임계값 공식:
  $$\text{max\_dist} = \max\left(\lfloor\max(|A|, |B|) \times 0.3\rfloor, 2\right)$$
- 연산 행(Row) 진행 중 행의 최솟값이 `max_dist`를 초과할 시 D-Matrix 연산을 즉시 중단(Early Exit)하고 `max_distance + 1`을 반환한다.
- 편집 거리 비율:
  $$\text{edit\_ratio} = \frac{\text{Levenshtein Bounded}(A, B)}{\max(|A|, |B|)}$$

### 13.3 통합 유사도 점수 결정 케이스 (Similarity Score Cases)
두 파일 $i$와 $j$에 대해:
1. **Case 1 (해시 완전 일치)**: `hash_match`가 `true`이고 파일 크기가 완벽히 일치하는 경우
   $$\text{Score} = 1.0$$
2. **Case 2 (내용 유사 + 이름 유사)**: `head_hash`와 `tail_hash`가 일치하며, $J(i, j) \ge 0.3$ 인 경우
   $$\text{Score} = 0.95$$
3. **Case 3 (매우 높은 이름 유사도)**: $J(i, j) \ge 0.85$ 인 경우
   $$\text{Score} = J(i, j)$$
4. **Case 4 (이름 유사 + 편집 거리 근접)**: $J(i, j) \ge 0.6$ 이고 $\text{edit\_ratio} \le 0.25$ 인 경우
   $$\text{Score} = J(i, j) \times 0.7 + (1.0 - \text{edit\_ratio}) \times 0.3$$ (최대 0.95 제한)
5. **Case 5 (보통 이름 유사 + 동일 확장자 + 편집 거리 수용)**: $J(i, j) \ge 0.5$ 이고 동일 확장자이며 $\text{edit\_ratio} \le 0.3$ 인 경우
   $$\text{Score} = J(i, j) \times 0.6 + (1.0 - \text{edit\_ratio}) \times 0.3 + 0.1$$ (최대 0.9 제한)

- **그룹화 임계값**: 통합 유사도 점수가 `0.5` 이상인 경우에만 Union-Find 자료구조의 병합 대상이 된다.

---

## 14. 실데이터 기준표 (Data Samples)
### 14.1 `ScanResult` 응답 JSON 데이터 샘플
```json
{
  "files": [
    {
      "id": "2d8f99e4b6c3189fa012d45678abcdef",
      "name": "movie_final_v2.mp4",
      "path": "C:\\Downloads\\movie_final_v2.mp4",
      "sizeBytes": 104857600,
      "date": "2026-06-06 22:00",
      "contentHash": "8f8e8d8c8b8a89887766554433221100",
      "candidateHash": "00112233445566778899aabbccddeeff",
      "headHash": "11223344556677889900aabbccddeeff",
      "tailHash": "eeddccbbaa0099887766554433221100",
      "modifiedTicks": "134169000000000000",
      "creationTicks": "134168000000000000",
      "volumeId": "a1b2c3d4",
      "fileId": "0000000000001234",
      "exactVerified": true,
      "score": 0.95,
      "groupId": "g1"
    },
    {
      "id": "3d9f00e4b6c3189fa012d45678abcdef",
      "name": "movie_final_REAL_final.mp4",
      "path": "C:\\Downloads\\movie_final_REAL_final.mp4",
      "sizeBytes": 104857600,
      "date": "2026-06-06 22:05",
      "contentHash": "8f8e8d8c8b8a89887766554433221100",
      "candidateHash": "00112233445566778899aabbccddeeff",
      "headHash": "11223344556677889900aabbccddeeff",
      "tailHash": "eeddccbbaa0099887766554433221100",
      "modifiedTicks": "134169003000000000",
      "creationTicks": "134168003000000000",
      "volumeId": "a1b2c3d4",
      "fileId": "0000000000005678",
      "exactVerified": true,
      "score": 0.95,
      "groupId": "g1"
    }
  ],
  "stats": {
    "scanned": 105,
    "groups": 1,
    "memoryMb": 2,
    "candidatePairs": 14
  },
  "complete": true,
  "warnings": []
}
```

### 14.2 `file-conflict` 브리지 이벤트 데이터 샘플
```json
{
  "jobId": "copy-tab-1-left-42",
  "conflictId": "copy-tab-1-left-42-1",
  "fileName": "document (2).docx",
  "sourcePath": "D:\\Source\\document.docx",
  "targetPath": "E:\\Target\\document (2).docx",
  "sourceSize": 15240,
  "targetSize": 15240,
  "isDir": false,
  "remaining": 4
}
```


### 14.3 탭별 `ScanSessionState` 실데이터 샘플
아래 데이터는 Tab A 왼쪽 패널에서 스캔 결과가 열린 상태에서도 Tab B의 왼쪽 패널이 영향을 받지 않아야 함을 검증하기 위한 최소 샘플이다.

```json
{
  "tabs": [
    {
      "id": "tab-a",
      "title": "Downloads",
      "leftPath": "C:\\Downloads",
      "rightPath": "D:\\Backup",
      "activePane": "left",
      "leftScan": {
        "active": true,
        "scanId": "scan:tab-a:left:1780000000000",
        "phase": "ready",
        "rootPath": "C:\\Downloads",
        "filesLength": 105,
        "selectedCount": 2,
        "progress": null,
        "grouping": null
      },
      "rightScan": { "active": false, "scanId": null, "phase": "idle" }
    },
    {
      "id": "tab-b",
      "title": "Desktop",
      "leftPath": "C:\\Users\\solo\\Desktop",
      "rightPath": "D:\\Backup",
      "activePane": "left",
      "leftScan": { "active": false, "scanId": null, "phase": "idle" },
      "rightScan": { "active": false, "scanId": null, "phase": "idle" }
    }
  ],
  "activeTabId": "tab-b"
}
```

검증자는 `activeTabId`가 `tab-b`인 상태에서 Tab B 왼쪽 패널이 `FilePane`으로 렌더링되는지 확인해야 한다. Tab A의 `leftScan.active === true`가 Tab B의 렌더링 분기에 영향을 주면 실패다.

---

## 15. 단계별 로드맵 (Roadmap Phase)
- **Phase 1: 백엔드 파일 입출력 및 해시/스캐너 검증**
  - no-follow 디렉터리 수집, 전체 스트리밍 hash 및 file identity 성능·안전성 검증
- **Phase 2: Jaccard + Levenshtein 고성능 알고리즘 정립**
  - Rayon 병렬 파이프라인 및 임계값 조건식 정밀 튜닝
- **Phase 3: Svelte 5 기반 듀얼 패널 파일 관리자 개발**
  - 대용량 리스트 바인딩 및 파일 복사/이동 충돌 감지 다이얼로그 연동
- **Phase 3A: 탭별 유사도 분석 세션 격리 리팩터링**
  - `TabState.leftScan/rightScan` 타입을 도입하고 루트 전역 `scanSide/scanPath` 렌더링 분기를 제거한다.
  - `startScan(tabId, side, path)` 호출 경로를 리본, 폴더 트리, 파일 패널 컨텍스트 메뉴에 동일하게 적용한다.
  - `scanId` 기반 진행률 이벤트 필터링과 `cancel_scan(scanId)` 세션별 취소 정책을 도입한다.
  - 수동 검증은 `Tab A 스캔 결과 유지 -> Tab B 생성 -> Tab B 클릭 -> Tab B 독립 FilePane 렌더링 -> Tab A 복귀 시 기존 ScanView 유지` 순서로 통과해야 한다.
- **Phase 4: 전체 통합 테스트 및 OS 예외 복구력 검증**
  - 권한 오류(Admin Prompt), 긴 파일 경로(260자 초과), 한글/일어 Unicode 파일명 지원 검증

---

## 16. 명령어와 검증 기준
### 16.1 CLI 스캔 실행
백엔드 단독 바이너리로 실행하여 JSON 포맷 동작 상태를 검증한다.
```bash
./mdi-backend.exe "C:\Path\To\Scan"
```
- **검증 기준**: 표준 출력(stdout)으로 JSON 데이터가 정상 반환되며, 에러 로깅은 표준 에러(stderr)로 출력되어야 한다.

### 16.2 UI 통합 개발서버 실행
```bash
npm run dev
```
- **검증 기준**: 듀얼 패널 탭 인터페이스가 글래스모피즘 테마로 즉시 로드되고, 임의의 대용량 폴더를 스캔 시 progress가 정상 노출된다. 추가로 Tab A의 왼쪽 스캔 결과가 열린 상태에서 Tab B를 생성·선택했을 때 Tab B 왼쪽 패널이 독립 상태로 렌더링되어야 한다.

### 16.3 탭별 유사도 분석 격리 수동 검증
```text
1. Tab A를 열고 왼쪽 패널에서 C:\Downloads 유사도 스캔을 실행한다.
2. ScanView 결과가 왼쪽 패널에 표시된 상태에서 새 탭 Tab B를 생성한다.
3. Tab B를 클릭하고 왼쪽 패널이 Tab B의 leftPath 기준 FilePane인지 확인한다.
4. Tab B에서 다른 경로를 선택하고 유사도 스캔을 실행한다.
5. Tab A로 돌아가 Tab A의 ScanView 결과와 선택 상태가 유지되는지 확인한다.
6. Tab B의 스캔 취소를 실행해도 Tab A의 ScanView가 닫히거나 취소되지 않는지 확인한다.
```
- **통과 기준**: 위 6단계 중 하나라도 다른 탭의 `ScanSessionState`를 변경하면 실패다.

---

## 17. 보안/구현 경계
- **입력 유효성 검사**: 파일 rename(`rename_item`) 및 새 폴더 생성(`create_directory`) 호출 시, 입력값에 경로 구분자(`/`, `\`)가 포함되어 있으면 상위 디렉토리 탈취 방지를 위해 에러를 즉시 반환한다.
- **스레드 비차단**: 디렉토리 재귀 순회나 파일 복사/이동 등 무거운 파일 I/O는 백엔드 `spawn_blocking` 스레드 풀에서 실행함으로써 메인 런타임 이벤트 루프의 블로킹을 사전에 차단한다.

---

## 18. 잔여 리스크
- **네트워크 드라이브 레이턴시**: NAS나 가상 공유 드라이브의 전체 내용 hash는 로컬 SSD보다 크게 지연될 수 있으며 실제 장치별 benchmark가 필요하다.
- **휴지통 미지원 파일 시스템**: USB FAT32 드라이브나 외부 네트워크 공유 드라이브 내 삭제 요청 시 OS 휴지통이 지원되지 않아 `trash` 크레이트에서 에러를 유발할 수 있다. 이 경우 명시적 알림 문구를 UI에 띄워 예외 처리해야 한다.
- **스캔 세션 마이그레이션 리스크**: 기존 전역 `scan-progress`와 `scan-grouping` 이벤트를 그대로 유지한 상태에서 프론트엔드만 탭별 상태로 바꾸면, 늦게 도착한 이벤트가 잘못된 패널을 갱신할 수 있다. Phase 3A에서는 프론트엔드 상태 이동과 백엔드 `scanId` 이벤트 payload 확장을 하나의 원자적 변경 단위로 처리해야 한다.
---

## Phase 4 — Windows 11 파일 탐색기 핵심 기능 이식 마스터 플랜

Phase 4는 Windows 11 파일 탐색기의 사용자 경험 중 `MDI_Cleaner`의 **이중 패널·MDI 탭·유사도 분석 기반 파일 정리** 목적과 직접 결합되는 기능만 선별하여 이식하는 단계이다. Microsoft는 파일 탐색기를 파일과 폴더를 찾고, 열고, 정리하고, 관리하는 기본 도구로 설명하며, 보기 방식, 표시 옵션, 탐색 창, 주소 표시줄, 검색, 공유와 같은 사용 흐름을 제공한다.[^phase4-spec-1] Windows Insider 및 업데이트 문서에서도 Gallery, Details pane, 탭 복원, 공유 및 압축 관련 개선이 지속적으로 언급된다.[^phase4-spec-2] [^phase4-spec-3]

> Phase 4의 핵심 원칙은 Windows Explorer의 전체 복제가 아니라, `MDI_Cleaner`의 로컬 파일 정리, 대량 선택, 비교, 중복·유사 이미지 판별, 탭별 작업 맥락 보존 능력을 높이는 방향으로 Explorer UX를 선별 이식하는 것이다.

| 단계 | 고정 범위 | 주요 산출물 | 성공 기준 |
|---|---|---|---|
| Phase 4A | 보기 모드, 숨김 항목 표시, 확장자 표시, 항목 체크박스 | 패널별 표시 설정, 보기 전환 UI, Rust 목록 옵션 | 탭·패널별 표시 상태가 서로 오염되지 않고 파일 작업 계약을 유지한다. |
| Phase 4B | Breadcrumb 주소바, Quick access/즐겨찾기, 탭 세션 복원 | 경로 세그먼트 이동, 즐겨찾기 저장소, 탭 상태 영속화 | 앱 재시작 후 이전 작업 맥락과 자주 쓰는 경로가 안전하게 복원된다. |
| Phase 4C | 고급 검색, 필터, 결과 탭 | 검색 조건 타입, 비동기 검색, 결과 전용 탭 | 대량 폴더에서도 UI가 멈추지 않고 검색 취소와 결과 갱신이 가능하다. |
| Phase 4D | Details pane, Preview pane | 선택 항목 메타데이터 패널, 이미지·텍스트 중심 미리보기 | 선택 변경 시 세부 정보와 미리보기가 지연 없이 갱신되며 대용량 파일은 안전하게 제한된다. |
| Phase 4E | 이미지 갤러리, 썸네일 캐시 | 가상 갤러리, 파일 버전 캐시 키, 가시 영역 요청 대기열 | 10만 항목에서도 DOM·IPC 수가 뷰포트에 비례하고 변경된 파일의 썸네일이 무효화된다. |
| Phase 4F | ZIP 압축/해제, 탐색기에서 보기 | 진행률·취소 가능한 ZIP 작업, 검증된 Shell open 어댑터 | ZIP은 staging·용량 reserve를 보장한다. crash 잔여 staging은 사용자 쓰기 marker로 자동 삭제하지 않는다. |

### Phase 4 비목표

OneDrive, Microsoft 365, Entra ID, Android 기기 공유, Windows Shell 컨텍스트 메뉴 완전 호환은 Phase 4의 직접 구현 대상에서 제외한다. 이 기능들은 계정 인증, 조직 권한, Shell 확장, 외부 디바이스 연동, Microsoft 생태계 통합에 강하게 의존하며, 현재 제품 목표인 **로컬 파일 정리와 유사도 분석**에 비해 구현 비용과 안정성 리스크가 크다.

| 제외 항목 | 제외 사유 | 허용 가능한 대안 |
|---|---|---|
| OneDrive/Microsoft 365 | 클라우드 동기화·계정 권한·충돌 상태 관리가 필요하다. | 로컬 동기화 폴더를 일반 디렉터리로 탐색한다. |
| Entra ID/Live Persona | 기업 계정과 조직 그래프 의존성이 크다. | 파일 소유자·권한 같은 로컬 메타데이터만 표시한다. |
| Android 기기 공유 | Windows 기기 연동 API와 모바일 상태 의존성이 크다. | 일반 파일 시스템 또는 사용자가 마운트한 경로만 대상으로 한다. |
| Shell 컨텍스트 메뉴 완전 호환 | Shell 확장 로딩은 안정성·보안·프로세스 경계 문제가 크다. | 앱 내부 명령 팔레트와 제한된 외부 앱 열기를 제공한다. |
| 실제 Windows Share UI | 플랫폼별 API와 Shell extension 검증 범위가 제품 목표를 넘는다. | 검증된 `탐색기에서 보기`와 OS 기본 앱 열기만 제공한다. |

### Phase 4 상태 타입 초안

Phase 4는 Phase 3A에서 확정한 `ScanSessionState { scanId, tabId, side, active, isScanning, ... }` 계약과 동일하게 **탭별·패널별 상태 격리**를 기본 원칙으로 한다. 표시 옵션과 탐색 상태는 전역 단일 상태로 두지 않고, `tabId + side` 또는 명시적인 `paneId` 기준으로 저장해야 한다.

```ts
export type ViewMode = 'details' | 'list' | 'tiles' | 'large-icons';

export interface PaneViewSettings {
  tabId: string;
  side: 'left' | 'right';
  viewMode: ViewMode;
  showHiddenItems: boolean;
  showFileExtensions: boolean;
  enableItemCheckboxes: boolean;
  compactDensity?: boolean;
}

export interface QuickAccessEntry {
  id: string;
  label: string;
  path: string;
  pinned: boolean;
  createdAt: string;
  updatedAt: string;
}

export interface BreadcrumbSegment {
  label: string;
  path: string;
  depth: number;
}

export interface SearchQueryState {
  queryId: string;
  tabId: string;
  side: 'left' | 'right';
  rootPath: string;
  query: string;
  includeSubfolders: boolean;
  matchCase: boolean;
  itemKind: 'all' | 'file' | 'folder';
  maxResults: number;
  showHidden: boolean;
}

export interface PreviewPaneState {
  tabId: string;
  side: 'left' | 'right';
  enabled: boolean;
  selectedPath?: string;
  previewKind?: 'image' | 'text' | 'pdf' | 'unsupported' | 'too-large';
}
```

### Phase 4 이벤트 및 API 계약 초안

Rust/Tauri 명령은 기존 파일 작업 API와 충돌하지 않도록 **옵션 객체 확장 방식**을 우선한다. 특히 `list_directory` 계열은 숨김 항목 표시 여부와 정렬·보기 옵션을 입력으로 받되, 실제 파일 작업의 경로 검증과 오류 처리 정책은 기존 계약을 유지해야 한다.

| 계약 | 방향 | 목적 | 필수 필드 |
|---|---|---|---|
| `list_directory(path, options)` | Frontend → Rust | 숨김 항목과 `modifiedNanos`를 포함한 목록 조회 | `path`, `options.showHidden` |
| `validate_path(path)` | Frontend → Rust | Breadcrumb·Quick access 절대 경로 검증 | `path` |
| `search_files(criteria)` | Frontend → Rust | 작업 ID별 비동기 검색 | `searchId`, `tabId`, `side`, `rootPath`, `query` |
| `cancel_search(searchId)` | Frontend → Rust | 지정 검색 취소 | `searchId` |
| `read_text_file(path, maxLen)` | Frontend → Rust | 10MiB 이하 텍스트 prefix 읽기 | `path`, `maxLen` |
| `get_thumbnail(path, width, height)` | Frontend → Rust | 자원 제한 PNG 썸네일 직접 응답 | `path`, `width`, `height` |
| `compress_files(jobId, sources, targetZip)` | Frontend → Rust | 취소 가능한 사전 열거 후 staging ZIP 생성 | `jobId`, `sources`, `targetZip` |
| `extract_zip(jobId, zipPath, destDir)` | Frontend → Rust | 자원 제한·staging ZIP 해제 | `jobId`, `zipPath`, `destDir` |
| `cancel_archive_job(jobId)` | Frontend → Rust | 지정 archive 작업 취소 | `jobId` |
| `search-progress` | Rust → Frontend | 검색 진행 상태 | `searchId`, `tabId`, `side`, `processed`, `matched`, `done` |
| `archive-enumeration-progress` | Rust → Frontend | 150ms throttle 사전 열거 상태 | `jobId`, `itemsDone`, `bytesDiscovered`, `currentName` |
| `archive-progress` | Rust → Frontend | 150ms throttle 압축·해제 바이트 상태 | `jobId`, `operation`, `currentName`, `bytesDone`, `totalBytes`, `done` |

### Phase 4 검증 기준

Phase 4 구현은 코드 작성 전에 문서 동기화를 완료하고, 이후 각 하위 단계별로 정적 계약 검증과 수동 UI 검증을 병행한다. Phase 3A의 핵심 교훈인 **전역 상태 오염 방지**가 Phase 4의 모든 표시·탐색·검색 상태에도 동일하게 적용되어야 한다.

| 검증 영역 | 필수 확인 사항 |
|---|---|
| 상태 격리 | 동일 앱 내 여러 탭·좌우 패널에서 보기 모드, 숨김 표시, 체크박스 상태가 독립적으로 유지된다. |
| 경로 안전성 | Breadcrumb와 Quick access 이동은 존재하지 않는 경로, 권한 오류, 드라이브 분리 상황을 안전하게 처리한다. |
| 성능 | 대량 폴더에서 보기 전환, 검색, 썸네일 생성이 메인 UI를 장시간 블로킹하지 않는다. |
| 취소 가능성 | 고급 검색과 압축 작업은 세션 또는 작업 ID 기준으로 취소 가능해야 한다. 썸네일은 별도 job 취소 대신 가시 대기열 pruning과 늦은 응답 폐기를 사용한다. |
| 비목표 준수 | 클라우드 계정, Entra ID, Android 공유, Shell 확장 호환을 암묵적으로 구현하지 않는다. |
| 문서 정합성 | README, designs, implementation summary, audit roadmap, changelog가 Phase 4A~4F 순서를 동일하게 설명한다. |

### Phase 4 참고 자료

[^phase4-spec-1]: Microsoft Support, “File Explorer in Windows”, https://support.microsoft.com/en-us/windows/file-explorer-in-windows-ef370130-1cca-9dc5-e0df-2f7416fe1cb1
[^phase4-spec-2]: Windows Insider Blog, “Announcing Windows 11 Insider Preview Build 23471”, https://blogs.windows.com/windows-insider/2023/06/01/announcing-windows-11-insider-preview-build-23471/
[^phase4-spec-3]: Microsoft Support, “Inside this update”, https://support.microsoft.com/en-us/windows/inside-this-update-93c5c27c-f96e-43c2-a08e-5812d92f220d


## Phase 4A 구현 확정: 보기 옵션 1차 이식

**Phase 4A는 문서 우선 로드맵의 첫 구현 단위로 완료되었다.** 구현 범위는 보기 모드(`details`, `list`, `icons`), 숨김 항목 표시(`showHidden`), 확장자 표시(`showExtensions`), 항목 체크박스(`showItemCheckboxes`)이며, 모든 상태는 활성 탭과 좌/우 패널 경계를 기준으로 격리된다. `PaneViewSettings`는 앱 루트가 소유하고 `Ribbon`은 현재 활성 패널에 대한 명령만 발생시키며, `FilePane`은 전달받은 설정에 따라 목록 조회, 이름 표시, 체크박스 선택 UI, CSS 보기 모드를 적용한다.

| 항목 | 구현 계약 | 완료 기준 |
|---|---|---|
| 보기 모드 | `details`, `list`, `icons` 중 하나를 패널별로 보존 | 리본 전환 시 현재 활성 패널만 변경 |
| 숨김 항목 | `list_directory(path, options)`의 `showHidden` 옵션으로 제어 | 옵션 변경 시 동일 경로 재조회 |
| 확장자 표시 | 파일명 렌더링 단계에서 확장자 숨김/표시 | 실제 파일명과 경로는 변경하지 않음 |
| 항목 체크박스 | 선택 상태와 연결된 체크박스 UI 제공 | 체크박스 선택과 기존 클릭 선택 공존 |
| 상태 격리 | `tabId + side` 단위로 `PaneViewSettings` 갱신 | 다른 탭/반대 패널 오염 금지 |

<!-- PHASE4B_IMPLEMENTATION_START -->

## Phase 4B 구현 완료 — Breadcrumb, 빠른 실행, 세션 복원

**버전:** `2.1.0-alpha.5`
**상태:** 구현 완료, 프런트엔드 빌드 및 정적 계약 검증 대상
**구현 기준:** Phase 4A의 탭·패널별 상태 격리 원칙을 유지하면서, Windows 11 파일 탐색기에서 생산성이 높은 탐색 보조 기능만 선별 이식한다.

Phase 4B에서는 파일 탐색기의 탐색 흐름을 개선하기 위해 **Breadcrumb 주소바**, **뒤로/앞으로 패널별 히스토리**, **빠른 실행 고정 경로**, **앱 세션 복원**, **백엔드 경로 검증 명령**을 구현했다. 이 기능들은 전역 단일 상태가 아니라 `tabId + side(left/right)` 범위로 격리되며, 사용자가 여러 탭과 양쪽 패널을 동시에 사용하는 MDI 워크플로에서도 서로의 탐색 상태를 오염시키지 않는다.

| 항목 | 구현 내용 | 상태 격리 기준 | 검증 기준 |
|---|---|---|---|
| Breadcrumb 주소바 | 경로를 조각 단위 버튼으로 표시하고 중간 경로로 즉시 이동한다. | 현재 `FilePane`의 `path`만 사용한다. | 버튼 클릭 시 해당 패널만 이동해야 한다. |
| 주소 입력 검증 | 주소바 직접 입력과 빠른 실행 이동 전에 `validate_path` 명령으로 존재 여부와 디렉터리 여부를 확인한다. | 검증 결과는 탐색 확정 전 로컬 흐름에서만 사용한다. | 존재하지 않는 경로나 파일 경로는 폴더 이동으로 확정하지 않아야 한다. |
| 뒤로/앞으로 히스토리 | `leftNavigation` 및 `rightNavigation`에 `back`, `forward` 스택을 저장한다. | `tabId + side` 단위로 보존한다. | 좌우 패널과 탭 간 히스토리가 섞이지 않아야 한다. |
| 빠른 실행 | 트리 상단에 사용자가 고정한 폴더 목록을 표시하고 로컬 저장소에 보존한다. | 빠른 실행 목록은 앱 단위 사용자 편의 상태이며, 실제 이동은 활성 패널에만 적용한다. | 고정 경로 클릭 시 활성 패널만 이동해야 한다. |
| 세션 복원 | 탭 목록, 활성 탭, 활성 패널, 패널 경로, 보기 설정, 히스토리, 트리 폭을 복원한다. | 저장 키는 `mdi_cleaner_phase4b_session_v1`이다. | 재시작 후 마지막 작업 맥락이 복원되어야 한다. |

> Phase 4B는 Windows 11 파일 탐색기 전체 복제가 아니라, MDI_Cleaner의 중복 정리 워크플로에 직접 기여하는 **경로 이동 생산성**과 **작업 맥락 유지성**만 이식하는 단계다.

### 구현 파일

| 파일 | 변경 요약 |
|---|---|
| `src/App.svelte` | `PHASE4B_SESSION_KEY`, `createPaneNavigationState`, `leftNavigation/rightNavigation`, 세션 저장·복원, `updatePaneNavigationState`를 추가했다. |
| `src/components/TabGroup.svelte` | 좌우 `FilePane`에 `navigationState`와 `onNavigationStateChange`를 패널별로 전달한다. |
| `src/components/FilePane.svelte` | Breadcrumb, 주소 검증 이동, 뒤로/앞으로 히스토리 스택, 빠른 실행 고정 이벤트를 구현했다. |
| `src/components/FolderTree.svelte` | 빠른 실행 목록 저장·렌더링·삭제와 `validate_path` 기반 이동 검증을 구현했다. |
| `src-tauri/src/main.rs` | `ValidatePathResult`와 `validate_path` Tauri 명령을 추가하고 invoke handler에 등록했다. |
| `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` | 기능 추가 버전 `2.1.0-alpha.5`로 동기화한다. |

### 비목표

Phase 4B에서는 라이브러리, OneDrive 통합, Windows 검색 인덱서, 점프 목록, 셸 네임스페이스 확장, 네트워크 위치 자동 검색, 파일 미리보기 창을 구현하지 않는다. 이 항목들은 Phase 4B의 탐색 보조 기능 범위를 벗어나며, 중복 파일 정리 목적의 안정성과 예측 가능성을 해칠 수 있다.

<!-- PHASE4B_IMPLEMENTATION_END -->


<!-- PHASE4C_IMPLEMENTED_V2_1_0_ALPHA_6 -->

## Phase 4C 구현 완료 기록 — 고급 검색 및 결과 탭 (2.1.0-alpha.6)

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

---

## Phase 4D~4F 구현 명세 및 계약 동결 (2.1.0-alpha.7)

본 장은 `AI_IMPLEMENTATION_DOC_STANDARD.md` 규격에 따라 Phase 4D, 4E, 4F의 인터페이스 계약, 동결된 상수, 데이터 구조 및 검증 수치를 명세화한다.

### 1. 동결된 구체적 수치 및 임계값 (Concrete Numbers)

| 환경/기능 변수 | 상수명/설정 필드 | 확정값 | 역할 및 설명 |
| --- | --- | --- | --- |
| 텍스트 미리보기 제한 | `PREVIEW_TEXT_MAX_BYTES` | `10,485,760` (10MB) | 초과 파일은 내용 대신 경고 메시지 노출 |
| 미리보기 패널 너비 | `--preview-pane-width` | `280px` | `FilePane` 내 우측 미리보기 영역 고정 폭 |
| 썸네일 해상도 규격 | `THUMBNAIL_SIZE` | `120px` x `120px` | 갤러리 뷰 및 미리보기 용 썸네일 렌더링 규격 |
| 압축 처리 버퍼 크기 | `ARCHIVE_BUFFER_SIZE` | `65,536` (64KB) | ZIP 파일 생성/해제 시 I/O 청크 버퍼 크기 |
| 썸네일 디스크 경로 | `THUMB_CACHE_DIR` | `%APPDATA%/mdi-cleaner/thumbnails/` | 썸네일 캐시 영속화 타겟 경로 |

### 2. 신규 API 계약 정의 (Tauri Bridge Type Signatures)

#### 2.1 Rust 백엔드 노출 커맨드 시그니처
- `read_text_file(path: String, max_len: usize) -> Result<String, String>`: 10MiB 초과 파일을 `FILE_TOO_LARGE`로 거부하고 요청 길이만큼 UTF-8 prefix를 반환한다.
- `get_thumbnail(path: String, width: u32, height: u32) -> Result<String, String>`: 이미지 파일의 썸네일을 blocking worker에서 생성/조회하여 Base64 PNG 문자열을 반환한다.
- `compress_files(job_id: String, sources: Vec<String>, target_zip: String) -> Result<FileOpResult, String>`: 취소·입력 예산을 적용한 사전 열거 후 ZIP을 staging하며 `archive-progress`를 발행한다.
- `extract_zip(job_id: String, zip_path: String, dest_dir: String) -> Result<FileOpResult, String>`: 자원 제한 ZIP을 단일 staging 폴더에 해제한 뒤 원자적으로 확정한다.
- `cancel_archive_job(job_id: String) -> Result<(), String>`: 지정 archive 작업만 취소한다.
- `open_in_explorer(path: String) -> Result<(), String>`: 검증된 경로의 포함 폴더를 신뢰 가능한 Windows Shell API로 연다. 파일 선택 강조나 Windows Share UI는 계약하지 않는다.

#### 2.2 Svelte 5 프론트엔드 PaneViewSettings 스키마 동결
```typescript
interface PaneViewSettings {
  mode: "details" | "list" | "icons"; // details(상세 목록), list(간결 목록), icons(갤러리 그리드)
  showHidden: boolean;              // 숨김 파일 노출 여부
  showExtensions: boolean;          // 확장자 노출 여부
  showItemCheckboxes: boolean;      // 체크박스 컬럼 노출 여부
  showPreview: boolean;             // 미리보기/상세 패널 노출 여부
}
```

### 3. 실데이터 예시 및 페이로드 스키마 (Real Data Samples)

#### 3.1 썸네일 응답 형식 (Base64 Web Image Wrapper)
```json
"data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAIAAAACACAYAAADDPmHLAAAABmJLR0QA/wD/AP..."
```

#### 3.2 텍스트 파일 읽기 예시 데이터
```json
{
  "path": "C:/LocalDev/rust/MDI_Cleaner/package.json",
  "content": "{\n  \"name\": \"mdi-cleaner\",\n  \"version\": \"2.1.0-alpha.7\",\n  \"type\": \"module\",\n  ...\n}"
}
```

#### 3.3 압축/해제 진행률 이벤트 페이로드 (`archive-progress`)
```typescript
interface ArchiveProgress {
  jobId: string;
  operation: 'compress' | 'extract';
  currentName: string;
  bytesDone: number;
  totalBytes: number;
  done: boolean;
}
```

---

## Phase 4D~4F 구현 및 검증 결과

### 1. 변경된 파일 목록 및 역할

#### [NEW] [PreviewPane.svelte](file:///c:/LocalDev/rust/MDI_Cleaner/src/components/PreviewPane.svelte)
- 선택 파일 단일/다중 여부에 따라 UI 분기를 처리한다.
- 단일 이미지의 경우 `get_thumbnail` Base64 결과물을 이미지 엘리먼트로 노출하고, 텍스트의 경우 `read_text_file`의 텍스트 결과를 `<pre>` 래퍼에 노출한다.
- 다중 선택 시 선택된 아이템의 수량 및 누적 바이트 크기를 표(`<table>`) 형식으로 요약 렌더링한다.

#### [NEW] [GalleryView.svelte](file:///c:/LocalDev/rust/MDI_Cleaner/src/components/GalleryView.svelte)
- 보기 설정의 `mode`가 `icons`로 지정되었을 때 활성화된다.
- 이미지 파일에 대해 `get_thumbnail`을 호출하여 썸네일을 갱신 표시하고, 일반 파일은 고유 확장자 아이콘 리소스를 노출하는 플랙스 그리드 반응형 레이아웃을 취한다.

#### [MODIFY] [FilePane.svelte](file:///c:/LocalDev/rust/MDI_Cleaner/src/components/FilePane.svelte)
- `PaneViewSettings`에서 `showPreview` 상태가 참(`true`)일 경우, 우측에 `PreviewPane.svelte` 컴포넌트를 분할 삽입하여 노출한다.
- `mode === "icons"` 분기 조건을 추가하여 기존 리스트뷰 대신 `GalleryView`가 조건부 렌더링되도록 감싸며, 탐색 네비게이션 시 선택 정보 바인딩을 통일한다.
- 우클릭 컨텍스트 메뉴 이벤트 수신부에 `ZIP 압축(compress_files)`, `ZIP 해제(extract_zip)`, `탐색기에서 표시(open_in_explorer)` JS 핸들러를 정의하고 Rust 바인딩 함수로 연동한다.

#### [MODIFY] [Ribbon.svelte](file:///c:/LocalDev/rust/MDI_Cleaner/src/components/Ribbon.svelte)
- 리본 메뉴 내에 🔍 미리보기 패널을 실시간 키고 끌 수 있는 토글 액션 버튼 및 보기 모드를 `icons`로 즉시 변경할 수 있는 트리거 버튼(Gallery)을 배치하고 바인딩한다.

#### [MODIFY] [main.rs](file:///c:/LocalDev/rust/MDI_Cleaner/src-tauri/src/main.rs)
- `read_text_file`, `get_thumbnail`, `compress_files`, `extract_zip`, `open_in_explorer` 커맨드 로직을 공통 경로 검증·WebView serializer와 Windows Shell API 및 에러 감싸기(Result Wrapper) 형태로 정교화하여 invoke handler에 매핑한다.

---

## Verification Plan

### Automated Tests
- Svelte UI 빌드 및 타입 검증 명령:
  ```powershell
  npm run build
  ```
- Rust 백엔드 정합성 체크:
  ```powershell
  cargo check
  ```

### Manual Verification
1. **텍스트 미리보기 제한 테스트**:
   - `10MB`를 초과하는 대형 테스트 파일(`test_large.txt`, 11.2MB)을 더블 클릭 또는 선택 시, 메인 프레드 블로킹이나 프리징 현상 없이 "파일이 너무 큽니다 (10MB 제한)" 안내 문구가 노출되는지 확인한다.
2. **썸네일 캐싱 테스트**:
   - 이미지 파일을 처음 스캔할 때 썸네일 디스크 디렉터리(`%APPDATA%/mdi-cleaner/thumbnails/`) 하위에 캐시 파일이 생성되는지 확인하고, 동일 파일을 재방문할 때 디스크 캐시 매치를 통해 Base64 응답 속도가 향상되는지 모니터링한다.
3. **ZIP 압축 중단 롤백 검증**:
   - 대규모 폴더를 압축 도중 `cancel_archive_job(jobId)` 호출 시, 사전 열거 또는 본문 기록이 중단되고 `.mdi-tmp`와 불완전 ZIP이 0건인지 검증한다.

---

## 2차 감사 보정 계약 — Phase 4C~4F 완료 조건 (2026-08-17)

앞선 Phase 4D~4F 장의 “구현 완료” 표현은 정적 존재 기준이었으며, `docs/audit/audit_report_2.md`가 확인한 작업 ID, 비동기 수명주기, 자원 한도, 성능 및 회귀 테스트를 충족하지 못했다. 이 절이 충돌하는 이전 완료 표현보다 우선한다. 세부 수치와 finding별 검증 방법은 `docs/audit/audit_remediation_plan_2.md`를 구현 기준으로 사용한다.

- 검색은 `tabId + side + searchId`의 실행 상태까지 보존하고 탭 왕복 후 동일 작업 결과를 소비해야 한다.
- 미리보기는 현재 선택 generation과 일치하는 응답만 반영해야 한다.
- 썸네일은 파일 크기와 나노초 수정 시각을 포함한 버전 키, 백그라운드 디코딩, 최대 4개 동시 요청, 가상 그리드를 사용해야 한다.
- 압축·해제는 `jobId`별 `archive-progress`와 취소, 64KiB 청크, staging 확정, 취소·실패 잔여물 0건을 제공해야 한다.
- 압축 사전 열거는 항목 65,000개, 단일 파일 8GiB, 총 입력 20GiB 예산과 job 취소를 적용하고 첫 진행 이벤트를 즉시 발행한다.
- `archive-progress` 중간 이벤트는 작업별 최대 150ms당 1회로 제한하며 시작·완료 이벤트는 생략하지 않는다.
- 압축 해제는 ZIP 파일명과 같은 단일 결과 폴더를 staging한 뒤 한 번의 rename으로 확정한다.
- ZIP과 이미지에는 문서화된 자원 예산을 적용한다.
- 파일시스템 IPC는 패키지된 단일 main WebView에서 `%USERPROFILE%` scope와 절대·정규 경로 경계를 함께 강제한다. 원격 콘텐츠와 추가 WebView에는 파일 명령 capability를 부여하지 않는다.
- 스캔·검색·재귀 속성·썸네일·압축·해제의 동기 I/O 및 CPU 작업은 blocking worker에 격리한다.
- Phase 4C~4F는 자동 회귀 테스트, clippy, dependency audit, 실제 가능한 런타임 smoke 결과가 기록될 때만 완료로 판정한다.

### Phase 4E.2 후속 범위

유사도 그룹을 갤러리 안에서 직접 비교하는 화면과 독립 `thumbnailJobId` 취소 API는 현재 Phase 4E 완료 범위가 아니다. 기존 `ScanView` 유사도 결과는 유지하며, 두 기능은 실제 사용자 흐름과 성능 예산이 정의된 후 Phase 4E.2에서 별도 계약으로 검토한다.

기존 전체 디스크 main WebView 위험은 `docs/security/accepted_risks.md`에서 추적하며, 4차 감사의 home scope 축소로 완화한다.

## 4차 감사 보정 계약 — job·접근성·scope (2026-08-18)

`docs/audit/audit_remediation_plan_4.md`가 copy/move job, event listener, 키보드 semantics, WebView 파일 scope의 최신 계약이다. 충돌하는 이전 전역 `cancel_file_op()` 및 전체 디스크 신뢰 모델 표현보다 이 절이 우선한다.

- `copy_files`와 `move_files`는 `jobId`를 필수로 받고 `file-op-progress.jobId`를 발행한다.
- `cancel_file_op(jobId)`는 지정 작업만 취소하며 사전 용량 열거부터 적용한다.
- 좌우 패널은 반대 패널 복사·이동을 독립 job으로 시작할 수 있고, 진행 UI는 현재 패널 안에만 표시되어 다른 패널을 차단하지 않는다.
- archive 사전 열거는 `archive-enumeration-progress`로 overlay에 표시한다.
- 핵심 파일·폴더·갤러리·검색 결과 항목은 keyboard와 ARIA semantics를 제공한다.
- main WebView 파일 IPC는 release에서 `%USERPROFILE%` canonical root 아래로 제한한다. debug 빌드는 E2E fixture를 위해 compile-time development workspace만 추가 허용한다. 전체 디스크 기능은 후속 OS folder grant 계약 없이는 제공하지 않는다.
- Windows canonical 경로의 `\\?\` 장치 표기는 신뢰 경계 내부에서만 사용하고 WebView 응답은 일반 DOS/UNC 표기로 직렬화한다.

## 5·6차 감사 보정 계약 — external-drive session grant (2026-08-18)

인간 제품 책임자는 **external-drive session grant** 방향을 확정했다. `docs/audit/audit_remediation_plan_6.md`가 4차의 release Home 전체 scope보다 우선한다.

- 제품은 외장 드라이브, 로컬 마운트 드라이브와 NAS 정리 목표를 유지한다.
- release 기본 루트는 Desktop, Documents, Downloads이며 Home 전체는 기본 허용하지 않는다.
- 사용자가 Rust가 연 OS folder picker에서 선택한 canonical root만 현재 프로세스 세션에 추가한다.
- WebView는 grant할 경로를 인수로 제출할 수 없고 grant는 앱 종료 시 폐기된다.
- `grant_external_root()`는 선택된 `SystemPath` 또는 취소 시 `null`을 반환한다.
- `revoke_external_root(path)`는 session grant만 제거한다.
- 선택하지 않은 Home·외부 경로는 `PATH_OUTSIDE_SESSION_SCOPE`로 거부한다.
- 모든 WebView 절대 경로 응답은 공통 `path_for_webview` serializer를 거친다.
- FilePane, ScanView, FolderTree의 copy/move는 동일한 job 진행·취소 UX를 제공한다.
- FilePane과 GalleryView의 가상 목록은 logical focus index, scroll, render 후 focus 순서로 offscreen Arrow 이동을 지원한다.
- debug·release clippy, symlink·archive·NSIS/portable E2E가 모두 기록돼야 5·6차 감사를 닫는다.

## 1차 멀티 감사 보정 계약 — 데이터 보호·Explorer 기준선·재현 게이트 (2026-08-31)

이 절은 `docs/multi_audit/1/final_audit_report_1.md`의 FIN-F001~FIN-F014를 실제 구현에 대조해 확정한 최신 계약이다. 이 절과 충돌하는 과거의 부분 해시 `exact`, 앱 내 즉시 Undo, Windows Share, Home 전체 scope, 무제한 후보 비교 또는 정적 테스트만으로 된 완료 표현은 더 이상 유효하지 않다.

### Explorer Baseline Matrix

> 2026-08-31 8차 정본: archive crash recovery는 사용자 쓰기 가능 marker를 신뢰해 자동 삭제하지 않는다. 장기 job은 단일 lifecycle store가 progress/cancel/terminal/error를 replay하고 모든 tab close 입력이 App 경로를 사용한다. 실제 디스크 100k full-content scan은 17.266초/peak 445.9MiB로 통과했고 최종 NSIS install/start/uninstall cleanup도 체크인 gate로 통과했다.

| 기능 | 분류 | 제품 계약 | UI·backend·검증 기준 |
| --- | --- | --- | --- |
| 파일/폴더 탐색·활성화 | Core Required | 폴더는 현재 패널로 이동하고 파일은 사용자의 Enter/더블클릭에서만 OS 기본 앱으로 연다. | active pane 1회 실행 E2E |
| 안전한 CRUD·휴지통 | Core Required | rename/create/copy/move와 확인 후 휴지통 이동을 제공한다. 보호 루트와 영구 삭제는 금지한다. | backend root guard·partial result fixture |
| 탭·주소·검색·선택 키보드 | Core Required | `Ctrl+T/W/Tab`, `Alt+D/Left/Right/Up`, `Ctrl+E/F`, `Alt+Enter/P`, `Home/End`, `Shift+Arrow`, `Ctrl+Shift+N`을 활성 owner 하나에 적용한다. | 실제 WebView shortcut matrix |
| 듀얼 패널·유사도 정리 | Product-specific | 탭·좌우 패널별 상태와 exact/heuristic 그룹을 분리한다. | owner/run ID와 exact fixture |
| 외부 드라이브·NAS | Product-specific | OS folder picker로 선택한 canonical root를 프로세스 session 동안만 허용한다. | grant identity·disconnect invalidation |
| 검색 필드 | Product-specific | 이름 substring, 대소문자, 하위 폴더, 파일/폴더 종류, hidden, 최대 결과 수만 지원한다. size/date/extension/regex/content index는 비목표다. | `SearchCriteria`/UI/결과 계약 일치 |
| Preview/Details | Product-specific | 이미지·10MiB 이하 텍스트 미리보기와 로컬 속성 요약만 제공한다. Explorer 전체 Details 필드는 비목표다. | request ID·stale response test |
| 보관 형식 | Product-specific | 생성·해제는 ZIP만 지원한다. RAR/7z/TAR는 아이콘 분류만 가능하며 archive 작업 대상은 아니다. | ZIP resource/recovery fixture |
| 공유 | Explicit Non-goal | 실제 Windows Share UI는 제공하지 않는다. 기존 기능명은 `탐색기에서 보기`로만 표시한다. | UI의 Share 과대 표현 0건 |
| Home/This PC/drive/network 자동 열거 | Explicit Non-goal | 기본 root는 Desktop/Documents/Downloads이고 나머지는 session picker로 추가한다. | release scope test |
| 앱 내 Undo/Restore | Explicit Non-goal | 휴지통 이동 후 앱 내 복원 token/API를 제공하지 않는다. 사용자는 Windows 휴지통에서 수동 복원한다. | Undo/Restore CTA·shortcut 0건 |
| 영구 삭제 | Explicit Non-goal | `Shift+Delete`와 휴지통 우회 삭제는 제공하지 않는다. | command/permission 부재 |
| CLI | 별도 trusted surface | 사용자가 명시적으로 실행하는 로컬 CLI이며 WebView가 CLI나 shell 인수를 조작할 capability는 갖지 않는다. | GUI permission/handler 대조 |

### Exact duplicate·cache·삭제 계약

```ts
interface FileIdentity {
  sizeBytes: number;
  modifiedTicks: string;       // Windows FILETIME 100ns, 기타 플랫폼은 UNIX ns
  creationTicks: string;       // Windows 생성 FILETIME, object 교체 판별용
  volumeId: string;            // 지원 파일시스템의 volume serial, 미지원 시 빈 문자열
  fileId: string;              // 지원 파일시스템의 file index, 미지원 시 빈 문자열
  contentHash: string;         // 전체 파일을 스트리밍한 XXH3-128
}

interface ScanFileEntry extends FileIdentity {
  id: string;
  path: string;
  candidateHash: string;       // 앞/뒤 segment 기반 heuristic 전용 값
  exactVerified: boolean;      // 현재 identity와 전체 hash가 유효한 경우만 true
  score: number;
  groupId: string;
}

interface VerifiedDeleteItem {
  path: string;
  expected: FileIdentity;
}
```

- exact union은 `sizeBytes + contentHash`가 모두 같은 `exactVerified` 항목에만 적용한다. edge/candidate hash는 heuristic 후보 축소에만 사용한다.
- scan cache는 `modifiedTicks + sizeBytes + volumeId + fileId`가 모두 같은 경우만 재사용한다. identity를 얻지 못하거나 metadata가 실패하면 cache miss로 처리한다.
- ScanView 자동 선택은 동일 exact key 안에서 보존본 1개를 제외한 항목만 선택한다. heuristic-only 그룹은 자동 선택하지 않는다.
- `delete_verified_items(items)`는 현재 identity와 전체 hash를 다시 읽어 하나라도 다르면 그 항목을 `STALE_FILE_IDENTITY`로 거부한다. 일반 `delete_items`도 보호 루트 자체를 항상 거부한다.
- Desktop/Documents/Downloads, 현재 session grant root 및 debug root 자체는 `PROTECTED_ROOT_DELETE_FORBIDDEN`으로 거부한다.

### 비동기 owner·작업·결과 계약

```ts
interface OperationOwner {
  tabId: string;
  side: 'left' | 'right';
  view: 'files' | 'scan';
  generation: number;
}

interface FileConflict {
  jobId: string;
  conflictId: string;
  sourcePath: string;
  targetPath: string;
  remaining: number;
}

interface FileConflictResponse {
  jobId: string;
  conflictId: string;
  action: 'rename' | 'skip' | 'cancel' | 'rename_all' | 'skip_all';
}

interface FileOpResult {
  success: number;
  skipped: number;
  partial: number;
  cancelled: boolean;
  errors: string[];
  totalBytes: number;
}

interface AsyncResult<T> {
  requestId: string;
  owner: OperationOwner;
  complete: boolean;
  warnings: string[];
  value: T;
}
```

- command router는 현재 `OperationOwner` 하나만 활성화하며 focusin·탭·view 전환에서 generation을 올린다. editable target과 modal이 focus를 소유하면 파일 shortcut을 중단한다.
- list/search/scan/properties는 immutable request/run ID와 path를 가지고 최신 owner generation만 결과를 commit한다. 닫기·전환·재시작은 이전 작업을 cancel하고 늦은 결과를 폐기한다.
- conflict 응답은 `jobId + conflictId`가 모두 같은 waiter만 깨운다. file job 취소는 conflict 대기를 100ms 이내 종료한다.
- copy/move의 `onConflict` 허용값은 `ask | auto_rename | skip`이다. 안전한 원자 overwrite가 없으므로 overwrite 요청과 버튼은 제공하지 않는다.
- file staging commit은 Windows `MoveFileExW`에 `MOVEFILE_REPLACE_EXISTING`을 주지 않는 no-replace 경로를 사용한다. 동시에 같은 target을 확정하는 두 job 중 하나만 성공하고 다른 job은 conflict/error로 남아 기존 target을 덮어쓰지 않는다.
- 이 no-replace 경계는 파일·디렉터리 복사, 같은 볼륨 이동, 이름 변경, ZIP 압축·해제의 모든 payload 확정에 적용한다. 승인 root 자체의 이동·이름 변경은 거부하고 child rename도 대상 scope를 다시 검증한다.
- move의 copy+delete fallback은 Windows `ERROR_NOT_SAME_DEVICE`에서만 허용한다. copy 전후 source와 destination digest가 일치할 때만 원본을 삭제하며, 원본 삭제 실패는 `partial`로 반환한다.
- 확정된 cross-volume target의 digest 불일치 또는 원본 삭제 전 취소에서는 양쪽 경로를 보존하고 partial/error로 보고한다. path만으로 확정 target을 rollback 삭제하지 않는다. object-bound 원본 삭제·parent 경합 보장은 별도 검증 전 완료로 주장하지 않는다.
- 같은 pane의 두 번째 file/archive job은 `PANE_JOB_ALREADY_ACTIVE`로 거부한다. backend 전역 동시 job 상한은 종류별 8개다.

### 경로·archive·cache hard boundary

- 모든 recursive reader는 `symlink_metadata`를 사용하고 symlink/junction/mount point를 따라가지 않는다. metadata/read_dir 오류는 warning으로 숨기지 않고 `complete: false` 또는 명시적 오류로 반환한다.
- session grant는 canonical path와 root volume/file identity를 함께 보존한다. 매 IPC 전 identity를 재검증하며 drive 재연결 등으로 바뀌면 유효 grant 목록에서 제외하고 `SESSION_GRANT_IDENTITY_CHANGED`를 반환한다.
- identity가 바뀐 session grant는 unrelated IPC가 먼저 발견해도 진단 tombstone을 프로세스 수명 동안 유지한다. 해당 root 또는 후손의 후속 요청은 `SESSION_GRANT_IDENTITY_CHANGED`를 유지하며, 명시적 revoke, 같은 root 재-grant 또는 앱 재시작만 tombstone을 제거한다. 유효한 root snapshot과 시스템 경로 UI에는 tombstone을 노출하지 않는다.
- 일반 WebView 경로와 Windows extended I/O 경로 변환은 각각 `path_for_webview`와 공통 I/O resolver만 사용한다.
- ZIP 입력/출력 기본 상한은 항목 65,000개, 단일 항목 8GiB, 총 20GiB, 압축률 200:1이다. 쓰기 전 사용자가 쓸 수 있는 free space에서 예상 출력과 `max(2GiB, 예상 출력의 10%)` reserve를 확보한다.
- archive marker는 진단 정보일 뿐 삭제 권한이 아니다. 시작 시와 session root grant 시 어떤 사용자 루트 staging도 자동 삭제하지 않는다. crash 잔여물 정리는 향후 앱 전용 보호 journal 또는 사용자 확인 UX가 설계되기 전까지 보존 우선이다.
- verified delete는 각 항목의 마지막 identity+전체 hash preflight 직후 path 기반 Windows 휴지통 API를 호출하는 best-effort 계약이다. 검증 객체와 recycle 객체의 OS 원자적 결합은 현재 미보장이다. 이 잔여 위험은 2026-08-31 방은호 개발책임자가 안정성 테스트 목적, 디스크 내용의 파일 생성·삭제를 포함한 모든 동작 범위로 2026-08-31까지 명시 승인했으며 만료 또는 구현·권한 scope 변경 시 재검토한다.
- verified-delete의 전체 hash/recycle I/O는 blocking worker에서 실행한다. 이는 기존 고정 artifact 승인을 새 source에 확장하거나 object pinning을 보장하는 변경이 아니다.
- copy/move/archive job은 observable app-lifetime store가 owner/type/latest progress/cancelling/terminal/error snapshot을 보존한다. FilePane과 ScanView는 mount 시 즉시 replay를 받으며, tab close는 해당 탭 양쪽 job을 취소한다.
- job lifecycle의 유일한 상태 전이 API는 `start → updateProgress/requestCancel|markCancelFailed → finishSuccess|finishCancelled|finishFailed → detachTab/prune`이다. `waitForTerminal`은 close transaction만 소비한다. UI는 snapshot replay 뒤 임의 초기화를 하지 않는다. mouse ×, `Ctrl+W`, tab `Delete`, programmatic close는 모두 async `App.closeTab()` 하나를 통과한다.
- terminal snapshot은 owner당 최신 1개와 전역 최대 64개/10분 TTL로 제한하고 empty subscriber는 즉시 제거한다.
- tab close는 fail-closed transaction이다. `requestCancel → backend cancel ack → cancelled terminal snapshot → filesystem staging cleanup → close event/owner detach` 순서를 강제한다. cancel reject, timeout, terminal 불일치에서는 탭을 유지하고 job 추적·취소 UI를 보존한다.
- close snapshot부터 App close commit까지 해당 탭의 신규 job admission은 닫는다. 실패 시 admission은 복구하며 기존 job 추적은 유지한다. cancel ACK와 terminal 대기는 전체 15초 deadline을 공유하고 늦은 응답은 detach 권한을 갖지 않는다.
- 서로 다른 탭의 close transaction은 App-level FIFO coordinator 하나가 직렬화한다. close 호출은 backend 취소 전에 `현재 탭 수 - 예약된 서로 다른 close 수 >= 1`을 동기적으로 검사하고 tab ID를 예약한다. 마지막 탭이 되게 하는 요청과 같은 탭의 중복 요청은 cancel event 없이 거부한다. transaction 완료 후 제거 직전에도 최소 한 탭을 재검증하며, `activeTabId`는 반드시 남은 탭 ID 중 하나로 원자적으로 교체한다.
- close UI는 예약된 탭과 추가 예약이 최소 한 탭 불변조건을 위반하는 동안 mouse ×와 tab `Delete`를 비활성화한다. delayed cancel barrier에서 mouse ×, tab `Delete`, programmatic close가 같은 tick에 경쟁해도 정확히 한 탭 이상이 남고 unhandled rejection이나 유효하지 않은 `activeTabId`가 없어야 한다.
- concurrent close E2E는 입력별로 `source`, `tabId`, `requested`, `focusRequired`, `focused`, `accepted`, `reserved`, `committed`, `error`, 관측 lifecycle state와 timestamp를 run artifact에 기록한다. Delete는 대상 tab의 exact keyboard focus를 확인한 뒤 발행하고, 각 입력은 다음 입력 전에 해당 tab ID가 reservation state에 나타날 때까지 bounded wait한다. 동일 source-built binary의 3개 session에서 session당 3 pass, 총 9 positive barrier가 retry 없이 통과해야 한다.
- concurrent close setup의 tab-add는 각 요청 뒤 10초 이내 App lifecycle count·tab ID 집합과 UIA TabItem count·automation ID 집합, SelectionItem active가 같은 상태로 수렴한 뒤 다음 요청을 발행한다. 각 add의 요청 시각, 기대 count, App/UIA IDs, selected/active ID, 수렴 시간과 timeout 오류를 artifact에 보존하며, 동일 binary의 독립 3개 batch × batch당 3 session × session당 3 pass를 retry 없이 통과해야 한다.
- close commit 후 mouse ×, tab Delete, Ctrl+W, UIA Invoke는 모두 결과 `activeTabId`의 실제 `role=tab` 버튼으로 focus를 복원한다. 여러 close가 연속 commit되면 가장 최신 focus generation만 적용하고 제거된 중간 tab으로 focus를 되돌리지 않는다.
- App tab ID 집합·active ID, DOM tab automation ID·`aria-selected`, Windows UIA TabItem ID·SelectionItem·keyboard focus는 close commit 후 10초 이내 같은 한 tab으로 수렴해야 한다. source별 독립 E2E는 수렴 시간과 timeout/error를 기록하며 불일치를 PASS로 허용하지 않는다.
- internal lifecycle ledger는 최대 32개 commit ID만 보존하는 E2E 진단 surface이며 production screen-reader live region이 아니다. `role=status`를 사용하지 않고 `aria-live=off`로 표시하며 사용자 접근성 의미는 번역된 실제 tab semantics만 제공한다.
- lifecycle E2E는 실행 시작 즉시 고유 run artifact를 만들고 성공·실패 모두 stage/error/app SHA를 기록한다. 동일 source-built binary에서 3회 연속 PASS와 cancel reject failure injection의 non-zero 결과가 release 증거다.
- E2E WebView user-data directory는 run별 고유 runtime root 아래에만 만들고 `finally`에서 recursive file/byte 0을 확인한다. 성능 증거에는 전체 wrapper와 concurrent-only barrier의 elapsed time, pass별 duration, executable SHA를 함께 기록한다.
- scan cache는 JSON+zstd version 2로 저장하며 단일 compressed 32MiB, decoded 64MiB, 디렉터리 전체 64개/256MiB를 넘지 않는다. thumbnail cache는 512개/256MiB LRU형 mtime eviction을 적용한다. 모든 cache write는 같은 디렉터리 staging 후 rename으로 확정한다.

### 성능·진행·UI 예산

| 항목 | 상한/목표 |
| --- | --- |
| similarity high-frequency token | 파일 512개를 넘는 token은 heuristic pair 생성에서 제외하고 incomplete warning 기록 |
| candidate pair | scan당 최대 1,000,000쌍, 초과분 materialize 금지 |
| 진행 이벤트 | job별 시작/완료 강제, 중간 최신값 최대 150ms당 1회 |
| ScanView/FilePane/Gallery DOM | 100k fixture에서 파일/그룹 option 합계 300개 이하 |
| global thumbnail decode | 앱 전체 최대 4개, view 이탈 요청은 결과 commit 금지 |
| keyboard cancel | 사용자 입력 후 250ms 이내 cancel 상태 관측 목표 |
| 100k renderer | p95 frame 18.2ms 이하(55fps), long task 50ms 초과 0건 목표 |

### 빌드·테스트·공급망 완료 게이트

2026-09-08 16차 보강: ZIP namespace 충돌 판정은 entry와 필요한 부모 경로 인덱스로 수행하며 모든 기존 entry의 반복 순회를 금지한다. 메뉴 방향키/초기 focus는 native disabled 항목을 제외한다. package smoke는 cleanup 성공과 uninstaller exit 0을 모두 요구하며 설치 미시작은 uninstall 검사 대상에서 제외한다.

2026-09-08 정정: 지원 Node는 잠금 Vite/plugin 교집합 `^20.19.0 || ^22.12.0 || >=24.0.0`이다. Gallery 썸네일은 120×120, 별도 Preview는 400×300이며 최대 동시 decode 4개와 pending 64개를 공유한다. `candidateHash`는 현재 후보 축소 consumer가 없는 진단 필드이며 exact 판정은 full hash를 사용한다. `get_zip_info`는 main WebView에서 호출되지 않는 내부 잔여 command다. 이전 schema 예시의 scalar/optional scan ID보다 실제 owner/run 식별 계약과 현재 model을 우선한다.

- `build.ps1`은 `$PSScriptRoot`, `npm ci`, Cargo `--locked`, 명시적 산출물 목록과 assertion, 이번 실행이 소유한 process/artifact만 정리하는 정책을 사용한다.
- release 증거는 현재 source/worktree hash와 핵심 no-replace source hash를 build 시작 전에 고정하고, 같은 실행 체인에서 Portable/NSIS 생성 시각·크기·SHA-256, 설치본 SHA-256, portable/설치본 기동, silent uninstall, registry·설치 폴더 cleanup을 보존한다. verified-delete Accepted Risk를 사용하는 release artifact는 생성 시각이 승인 만료일 안에 있어야 하며 이후 생성본은 재승인 또는 object pinning 없이는 release할 수 없다.
- CI는 Node/Rust unit·integration, debug/release clippy/build, dependency audit 외에 WinApp CLI 기반 실제 Tauri UI Automation, nested reparse/UNC/archive recovery, 100k renderer budget, portable/NSIS smoke를 non-zero gate로 실행한다.
- 실제 USB 고위험 테스트는 opt-in Cargo `physical-tests` feature와 체크인 harness로만 등록한다. 기본 debug/release suite는 ignored 0을 유지하며, 물리 장치가 없으면 별도 명시적 HOLD inventory를 만든다.
- RustSec warning은 `docs/security/dependency_advisories.md`에 reachability, owner, 검토일, 만료일을 기록한다. direct unmaintained `bincode`는 cache schema version 2에서 제거한다.
- 파일/폴더 기본 열기는 `ShellExecuteW`, 디스크 용량은 `GetDiskFreeSpaceExW`를 사용하며 PATH 검색으로 `explorer` 실행 파일을 찾지 않는다.
