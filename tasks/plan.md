# 구현 계획: 1차 멀티 감사 HOLD 해소

## 개요

`docs/multi_audit/1/final_audit_report_1.md`의 FIN-F001~FIN-F014를 실제 코드와 문서에 대조했다. 부분 해시 기반 exact 판정, 보호 루트 삭제, 명령 소유권, 충돌 응답 상관관계, 재귀 경로 경계, archive 디스크 예산, 키보드·접근성, 비동기 수명, 성능 예산, CI·패키징 및 캐시 수명 문제를 위험 우선순위대로 수정한다.

## 동결 결정

- exact duplicate는 전체 파일 스트리밍 해시와 크기가 모두 같은 경우만 의미한다.
- 스캔 결과에서 파괴적 자동 선택은 exact 검증 항목으로 제한하고, 삭제 직전에 현재 파일 identity와 전체 해시를 다시 검증한다.
- Desktop/Documents/Downloads와 session grant root 자체는 backend에서 삭제를 거부한다.
- 앱 내 Undo는 이번 범위에서 제공하지 않으며 Windows 휴지통 수동 복원만 안내한다.
- conflict 응답은 `jobId + conflictId`로 격리하고 overwrite UI는 안전한 원자 교체가 구현되기 전 노출하지 않는다.
- 같은 패널의 두 번째 file/archive job은 첫 작업이 끝날 때까지 거부한다.
- ZIP-only, session picker 기반 외부 경로, 이름·종류 중심 검색, 별도 trusted CLI를 유지한다.
- RAR/7z/TAR, 실제 Windows Share, Home/This PC/네트워크 자동 열거, 영구 삭제는 명시적 비목표다.

## 작업 순서

### Phase 1: 데이터 보호

- [x] FIN-F001 exact hash/cache/delete identity 회귀 테스트와 구현
- [x] FIN-F002 protected-root backend guard와 공통 확인/결과 UI
- [x] FIN-F003 active owner command router와 editable/modal guard

### Checkpoint: P0

- [x] same-edge/different-middle, same-second mutation, path replacement가 destructive path에서 거부됨
- [x] 보호 루트 삭제가 backend에서 거부됨
- [x] 활성 패널 하나만 명령을 소비함

### Phase 2: 파일 작업·경로·입력

- [x] FIN-F004 job별 conflict, policy, cross-volume move 검증, DnD 의미
- [x] FIN-F005 nested reparse fail-closed, grant identity, 공통 long-path 경계
- [x] FIN-F006 archive free-space, 낮은 예산, owner marker와 복구
- [x] FIN-F007 파일 열기와 승인된 shortcut matrix
- [x] FIN-F008 modal/tab/tree/list/progress 접근성
- [x] FIN-F009 가짜 Undo 계약 제거와 partial delete 결과 정합성

### Checkpoint: P1

- [x] Rust/Node focused tests와 프런트 빌드 통과
- [x] keyboard-only 핵심 흐름과 접근성 트리 확인

### Phase 3: 성능·수명·배포

- [x] FIN-F010 candidate/event/DOM/decode/cache 정량 budget
- [x] FIN-F011 request/job generation, cancel-and-join, incomplete state
- [x] FIN-F012 Explorer Baseline Matrix 전 문서 동기화
- [x] FIN-F013 실제 Tauri E2E, 성능/패키지 smoke, 재현 가능한 build script와 CI
- [x] FIN-F014 bincode 제거, bounded atomic cache, advisory policy와 trusted shell 호출

### Checkpoint: 완료

- [x] 전체 Node/Rust test, debug/release build·clippy, dependency audit 통과
- [ ] Tauri/WebView 행동·접근성·100k 성능·package smoke 증거 기록 — portable까지 완료, NSIS CI 실행 증거 대기
- [x] FIN-F001~FIN-F014 재감사 표에 상태와 잔여 위험 기록

## 위험과 완화

| 위험 | 영향 | 완화 |
| --- | --- | --- |
| dirty worktree의 기존 사용자 변경과 충돌 | 사용자 작업 손상 | 관련 파일의 현재 내용을 기준으로 최소 patch만 적용하고 reset/checkout을 사용하지 않는다. |
| Windows 전용 identity·disk·shell API | 플랫폼별 컴파일 실패 | `cfg(windows)` 경계와 순수 helper 테스트를 두고 debug/release Windows 빌드로 검증한다. |
| 10만 fixture가 디스크를 과도하게 사용 | 개발 환경 용량 증가 | sparse/메모리 fixture와 renderer harness를 우선 사용하고 생성 fixture는 검증 후 정확한 경로만 정리한다. |
| 신규 E2E 도구의 공급망·유지비 | lockfile 및 CI 증가 | Tauri 공식 WebDriver 경로만 사용하고 버전을 고정하며 lockfile/audit를 검증한다. |
