# 1차 멀티 감사 수정 기준

## 1. 기준과 상태

- 기준 리포트: `docs/multi_audit/1/final_audit_report_1.md`
- 구현 기준일: 2026-08-31
- 시작 판정: HOLD
- 범위: FIN-F001~FIN-F014 전체
- 원칙: 계약 변경은 `spec.md`와 관련 설계 문서에 먼저 반영하고, 각 finding은 실패 모드 테스트·실행 로그·재감사 결과로 닫는다.

## 2. 대조 결과와 수정 경로

| Finding | 실제 대조 결과 | 수정 경로 | 필수 증거 |
| --- | --- | --- | --- |
| FIN-F001 | `scanner.rs` edge hash와 초 단위 cache가 `similarity.rs` exact union 및 ScanView 자동 선택으로 연결됨 | 전체 hash, 고해상도 identity cache, verified delete | edge/middle, same-second mutation, path replacement |
| FIN-F002 | `FolderTree.svelte`가 확인 없이 root/child를 `delete_items`에 전달하고 결과를 무시함 | protected-root backend guard, child 공통 확인, item 결과 | cancel 0회, root 거부, child partial result |
| FIN-F003 | 두 ScanView 전역 keydown, stale `__mdi_fileOps`, focusin 누락 확인 | owner+generation command router, active/focus/modal/editable guard | 좌우/view/tab 조합 command log |
| FIN-F004 | 전역 문자열 conflict 응답, 미사용 policy, 모든 rename 오류 fallback 확인 | job/conflict ID, policy enum, cross-device-only fallback, digest 검증 | 동시 conflict, cancel, mutation, delete failure, modifiers |
| FIN-F005 | root 검사는 있으나 nested reader와 metadata 오류가 fail-open이고 grant가 path 문자열임 | no-follow recursive reader, root identity, 공통 long-path I/O | junction/symlink/UNC/disconnect fixture |
| FIN-F006 | ZIP traversal/ratio/staging은 있으나 100GiB와 free-space/restart 복구 공백 확인 | 낮은 환경별 예산, reserve preflight, owner marker/recovery | low-space/boundary/restart recovery |
| FIN-F007 | 파일 activation과 표준 tab/navigation/selection shortcut 누락 확인 | safe OS activation, 중앙 shortcut matrix, APG tree/tab | 실제 WebView shortcut matrix |
| FIN-F008 | selection 불일치, modal trap/restore, Gallery DnD, ARIA live 공백 확인 | 공통 selection·modal focus, Gallery forwarding, APG semantics | keyboard-only + accessibility tree |
| FIN-F009 | Ctrl+Z가 안내만 하고 문서는 즉시 복원을 약속함 | 앱 Undo 제거, 수동 휴지통 복원 계약, partial delete 표시 | UI/문서 Undo 주장 0건 |
| FIN-F010 | 후보쌍 materialize, 빈번 event, ScanView 전체 DOM 확인 | token/pair budget, time throttle, virtualization, global decode/cache budget | adversarial 10k→100k trace |
| FIN-F011 | list/properties stale commit, scan run ID 재사용, 일부 오류 누락 확인 | request/run ID, cancel-and-join, structured incomplete/warning | reverse response, close/restart/fault fixture |
| FIN-F012 | 선택 이식과 Explorer 완료 표현·검색/archive/Share 문구 drift 확인 | Explorer Baseline Matrix와 UI 명칭 동기화 | matrix 행별 doc/UI/backend/test 연결 |
| FIN-F013 | 정적 source test 중심, ignored high-risk test, mutable build script 확인 | 실제 Tauri WebDriver/Windows integration/package smoke, 재현 build | fresh checkout non-zero CI gate |
| FIN-F014 | bincode warning, unbounded caches, PATH explorer lookup 확인 | JSON+zstd cache migration, bounded atomic eviction, trusted Shell API, advisory policy | corrupt cache, eviction, target audit |

## 3. 종료 조건

- Critical 2건은 행동 회귀 테스트와 backend 방어가 모두 통과해야 한다.
- Major는 수정 또는 owner·사유·만료일이 있는 Accepted Risk로만 남길 수 있다.
- 실행하지 못한 OS 권한·장치 시나리오는 통과로 기록하지 않고 HOLD 잔여 항목으로 남긴다.
- 모든 명령, 수치, 산출물 hash와 fixture 정리 결과를 별도 실행 로그에 기록한다.
