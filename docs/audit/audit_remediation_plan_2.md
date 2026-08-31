# 2차 감사 수정 계획 및 검증 계약

- 작성일: 2026-08-17
- 기준 감사: `docs/audit/audit_report_2.md`
- 대상 버전: `2.1.0-alpha.7`
- 상태: 구현 기준 확정

## 1. 목표와 비목표

목표는 2차 감사 finding 16건을 실제 코드와 다시 대조하고, 재현 가능한 자동 검증으로 Major 차단 요소를 제거하는 것이다. 기존 사용자 파일을 변경하는 테스트, 운영 경로를 대상으로 한 파괴적 실험, 확인되지 않은 55fps 수치 주장은 비목표다.

## 2. 동결된 계약

### 2.1 장시간 작업

- 스캔, 검색, 재귀 속성 조회, 썸네일, 압축, 해제는 Tauri 메인 스레드에서 동기 실행하지 않는다.
- CPU 및 동기 파일 I/O는 `tauri::async_runtime::spawn_blocking` 경계에서 실행한다.
- 검색, 스캔, 압축 작업은 작업 ID로 진행률과 취소 범위를 격리한다.

### 2.2 파일 무결성

- 파일 복사는 대상과 같은 디렉터리의 임시 파일에 쓴 뒤 성공한 경우에만 대상 이름으로 바꾼다.
- 디렉터리 복사는 작업이 새로 만든 최상위 staging 트리에 수행하고 성공한 경우에만 확정한다.
- 실패 또는 취소 후 이번 작업이 만든 임시 파일과 staging 디렉터리는 0건이어야 한다.

### 2.3 압축 작업

```typescript
interface ArchiveRequest {
  jobId: string;
  sources?: string[];
  targetZip?: string;
  zipPath?: string;
  destDir?: string;
}

interface ArchiveProgress {
  jobId: string;
  operation: "compress" | "extract";
  currentName: string;
  bytesDone: number;
  totalBytes: number;
  done: boolean;
}
```

- 이벤트 이름은 `archive-progress`다.
- 바이트 진행률은 단조 증가하고 `bytesDone <= totalBytes`를 지킨다.
- 압축은 64KiB 청크로 읽고 취소 상태를 매 청크 확인한다.
- 해제 제한은 항목 65,000개, 중앙 디렉터리 64MiB, 총 비압축 크기 100GiB, 단일 항목 20GiB, 압축률 1,000배다. ZIP64 입력은 사전 예산 확인이 불가능하므로 거부한다.
- 압축 생성 입력은 항목 65,000개, 단일 파일 20GiB, 총 100GiB로 제한하고 취소 가능한 사전 열거에서 검사한다. 압축 해제 입력 ZIP 컨테이너 자체도 20GiB로 제한한다.
- 해제 결과는 ZIP 파일명과 같은 단일 폴더 아래 staging한 뒤 그 폴더를 한 번의 rename으로 확정한다.

### 2.4 썸네일

- 캐시 버전 키는 `정규 경로 + mtime 나노초 + 파일 크기 + 요청 폭 + 요청 높이 + 인코더 버전`이다.
- 입력 파일은 100MiB, 가로·세로 각 32,768px, 총 100,000,000픽셀을 초과하면 디코딩 전에 거부한다.
- 갤러리는 가시 범위와 overscan만 렌더링하고 동시 썸네일 IPC는 최대 4개다.
- 파일 목록의 크기 또는 수정 시각이 바뀌면 같은 경로라도 새 썸네일을 요청한다.
- 대기열은 가시 범위 요청만 유지하고 메모리 캐시는 최대 256개로 제한한다.
- 유사도 점수 표시가 없는 현재 파일 목록에서는 유사도 연동을 Phase 4E 완료 범위에서 제외하며, 별도 similarity 결과 화면의 기존 기능은 유지한다.

### 2.5 비동기 UI 수명주기

- 검색 세션은 `tabId + side` 저장소에 실행 ID, 실행 여부, 취소 ID, 진행률, 결과를 함께 보존한다.
- 컴포넌트 재생성 후에도 같은 검색 ID의 진행 이벤트와 완료 응답을 소비한다.
- 미리보기는 generation ID가 현재 선택과 일치할 때만 응답을 반영한다.

### 2.6 파일시스템 IPC 신뢰 경계

- 배포 앱은 원격 콘텐츠를 로드하지 않는 단일 패키지 main WebView를 신뢰하는 로컬 데스크톱 파일 관리자다.
- 전체 디스크 탐색은 제품 핵심 기능이므로 사용자 선택 루트로 기능을 축소하지 않는다.
- 모든 경로 인수는 절대 경로여야 하며 Windows 장치 네임스페이스, NUL, 빈 경로를 거부한다. 존재 경로는 canonicalize 후 검사한다.
- capability는 main 창에만 부여하고 정적 호출이 없는 명령은 공개 permission에서 제거한다.
- 이 모델은 renderer 손상 시 사용자 권한 범위 파일 접근이 가능하다는 잔여 위험을 가진다. CSP, 원격 탐색 금지, 최소 command permission, 경계 검증을 보상 통제로 둔다.

### 2.7 배포와 성능

- `Portable`은 설치 프로그램이나 self-extracting archive가 아니라 WebView2 Runtime을 전제로 하는 서명 가능한 raw 실행 파일이다.
- 10만 항목 자동 fixture는 DOM 노드 수와 동시 IPC 상한을 검증한다. 55fps는 대표 환경이 확정될 때까지 수치 PASS를 주장하지 않는다.

## 3. Finding별 수정·재감사 매핑

| Finding | 수정 기준 | 필수 재감사 |
|---|---|---|
| IMP-F001 | archive 작업 ID·진행률·취소·결과 계약 | 동시 작업 격리, 진행률 단조 증가, 취소 잔여물 0건 |
| IMP-F002 | 파일 버전 캐시 키, worker, bounded queue | 동일 경로 변경 시 키 변경, 동시 요청 4개 이하 |
| IMP-F003 | 검색 실행 상태 영속화 | 탭 왕복·닫기·좌우 동시 검색 |
| IMP-F004 | Phase 4 사용자 문자열 5개 사전 동기화 | 누락 키 0건, 5개 로케일 정적 검사 |
| IMP-F005 | 네 버전 파일 동기화 | 자동 버전 일치 검사 |
| IMP-F006 | 24개 command와 실행 가능한 명령 문서화 | handler·permission·문서 목록 diff |
| DBG-F001 | blocking worker 격리 | 정적 worker 경계 검사와 대량 fixture 응답성 |
| DBG-F002 | 파일·디렉터리 staging | 오류·취소 주입 후 잔여물 0건 |
| DBG-F003 | preview generation ID | 느린 A 뒤 빠른 B가 최종 B만 표시 |
| DBG-F004 | 가상 그리드·요청 큐 | 10만 항목 DOM 및 동시 요청 상한 |
| DBG-F005 | Rust·프런트 회귀 테스트와 CI | 로컬 전체 gate와 CI 정의 검사 |
| DBG-F006 | raw exe Portable 정의 통일 | 산출물 이름·형식·실행 전제 확인 |
| DBG-F007 | clippy 경고 수정 | 동일 `-D warnings` 명령 PASS |
| SEC-F001 | ZIP·이미지 자원 예산 | 경계값 및 초과 fixture 안전 실패 |
| SEC-F002 | threat model·경로 경계·최소 permission | 상대/장치/부적합 경로 거부와 permission diff |
| SEC-F003 | RustSec CI·로컬 검사 | 최신 advisory DB 결과 기록 |

## 4. 완료 게이트

다음 명령과 런타임 검증 결과를 `docs/audit/audit_report_2.md`의 재감사 절에 기록한다.

```powershell
npm.cmd test
npm.cmd run build
cargo test --manifest-path src-tauri/Cargo.toml
cargo check --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
npm.cmd audit --json
cargo audit --file src-tauri/Cargo.lock
```

실제 Tauri WebView IPC, 패키징, 대표 환경 55fps를 실행하지 못하면 자동 검증과 구분하여 미검증으로 기록한다.
