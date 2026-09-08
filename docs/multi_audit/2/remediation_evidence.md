# 2차 통합 감사 수정·검증 기록

> 16차 후속 수정·최신 실행 근거는 `docs/audit/remediation_16.md`를 따른다. 아래 수치와 개별 상태는 16차 이전 실행 이력이며 새 source에 그대로 전이하지 않는다.

- 작성일: 2026-09-08
- 기준: `final_audit_report_2.md`, HEAD `37b2a7d`
- 판정: **HOLD 유지 / 부분 수정 및 재검토 준비. 전 finding 해결 또는 전체 기능 PASS가 아님.**
- 기존 감사 원문·manifest·승인된 Portable/NSIS는 보존한다. 새 source는 기존 exact-artifact 승인의 대상이 아니다.

## 검증 방법

`scripts/test-audit2-gates.ps1`은 run별 source manifest를 먼저 저장하고 Node, Rust debug/release, 두 Clippy, rustfmt, Tauri debug build, performance, npm audit, package ownership mock, 실제 lifecycle E2E의 명령 출력·exit·소요 시간·SHA-256을 보존한다. release package를 생성하지 않는다. 단위 테스트 통과를 Windows 전체 기능·물리 장치·AT 검증으로 치환하지 않는다.

## 현재 소스 정본 실행

- 실행: `artifacts/audit2-gates/20260908-113914-231/result.json`, 2026-09-08 11:39:14–11:41:14 KST
- 수집 gate 상태 PASS, releaseDecision HOLD
- source manifest SHA-256: `3E3A92DF90D93FEF32E55A44D853AC39220B93AAD5755CA19E04572095156CE8`
- result SHA-256: `590B8D00AE3A70A442FC132A31727E876E7F01D9EA7F9150535456C955214DC5`
- main.rs SHA-256: `F3C524ACDDCE487826C2C5CDD33281839EF2B0752B3B78DBB58F3C1470D2F3A8`
- debug app SHA-256: `EE1B106666F2D4D6107357501B2B971EC681B668762B74C7986A940318346A62`
- Node 60/60, Rust debug/release 각각 55/55, ignored 0
- debug/release Clippy `-D warnings`, rustfmt PASS
- Tauri debug build: Vite 164 modules, JS gzip 75,369B, CSS gzip 7,392B. 순수 keyboard budget 3.4479ms. 실제 100k renderer FPS 측정이 아님.
- 실제 Tauri lifecycle: `run-20260908-113946-904-36804`, 87,302ms. Icons DnD/badge, job remount progress/cancel replay+완료, concurrent 3입력 acceptance/reservation/commit, tab-add 3/3, focus 4/4, keyboard close+target/staging 0 PASS. 최신 모든 신규 실패 모드의 full matrix를 통과했다는 뜻은 아니다.
- package ownership mock: 기존 설치 진입에서 installer/uninstaller 포함 process 호출 0. 실제 설치/제거는 하지 않음.
- npm 취약점 0. RustSec 수집: `artifacts/audit2-dependencies/20260908-113141-410`, vulnerability 0, unmaintained 17, unsound 3. DB commit `8a1eb4f933fb5821add5b4e98601ebd90b8b3538`, last-updated `2026-09-08T03:19:30+09:00`; 같은 폴더에 rand 0.7/0.8, fxhash, unic reverse tree 보존. 원격 CI가 실행됐다는 증거는 아니다.
- 기존 Portable `61BD1C54B0F68949180A0B06F0761ECE9D00229BC801542875EBB9F86EF97A04`, NSIS `13773BA9E38B8E201F697DB59F1800A73BB1A4F3E9C65AEEF08800EF8BB3A91E` 불변 확인.
- 실패 이력: lifecycle 두 Node 재현은 최초 RED, child rename serializer 회귀는 최초 Rust FAIL 후 수정 GREEN. 통합 수집기 첫 실행은 출력 없는 rustfmt 로그 파일 부재로 실패했고 로그 선생성 후 새 run PASS. 실패 artifact는 삭제하지 않음.
- 실패 Rust 테스트가 남긴 정확한 `mdi-audit2-rename-27300/child` 4B를 확인 후 제거했다. 기존 사용자 파일·빌드 캐시는 정리하지 않았다.
- 최종 무결성: 봉인 원문 8개와 manifest hash 불일치 0, UTF-8 162개 오류 0, scripts PowerShell AST 13개 오류 0, git diff 내용 오류 0(기존 line-ending 경고만 존재). tests runtime file 0, 앱 process 0. Git commit/push 및 새 release 생성은 하지 않았다.

## Finding별 코드 대조와 현재 상태

| ID | 확인·수정 | 검증 및 남은 경계 |
| --- | --- | --- |
| FIN-F001 | directory copy, same-volume move, rename, compress/extract 최종 확정을 `rename_no_replace`로 연결. cache replacement 별도 유지 | 파일/디렉터리 source와 경합 target bytes 보존 Rust 테스트. 각 command별 barrier/물리 FS matrix는 미완료 |
| FIN-F002 | protected root rename/move 차단, child rename target IPC scope 검증 | root 거부/child 성공 Rust debug·release. serializer 누락으로 child가 거부되던 최초 회귀를 수정 후 통과 |
| FIN-F003 | hash 전후 identity 불일치 거부, cross-volume target의 path-only rollback 삭제 제거 | **미해결**: 동일 열린 handle의 fingerprint 결합, parent/child pinning, 원본 삭제 및 staging cleanup 경합은 아직 보장하지 못함 |
| FIN-F004 | extract 내부 marker 생성/삭제 제거, case-fold·중복·file/dir 충돌 사전 검증, create-new 파일 기록 | 경로 충돌/marker 이름 허용 Rust 테스트. 전체 ZIP tree/hash fixture matrix는 미완료 |
| FIN-F005 | 파일별 hash/open 오류 수와 최대 32개 진단 수집, complete=false 전달, UI 경고 완료 표시 | 열거 후 파일 제거에서 files=0, incomplete, 실패 수 1 Rust 테스트. 실제 toast/AT 검증 미완료 |
| FIN-F006 | archive result의 skipped/partial/cancelled/errors에 경고 분기 추가 | 빌드/코드 대조. 전체 archive result UI E2E 미완료 |
| FIN-F007 | App 예약부터 admission 차단, close snapshot 전 차단, active job detach 거부 | 기존 코드에서 late admission RED, 수정 후 GREEN. 기본 lifecycle E2E 외 신규 admission IPC matrix 미완료 |
| FIN-F008 | ACK와 terminal에 공통 deadline, 실패 시 추적 유지·admission 복구 | 영구 pending ACK RED→GREEN. deadline 양측·후속 FIFO 특수 E2E 미완료 |
| FIN-F009 | 미선언 cleanup 호출 제거, prepare를 try/finally에 포함, dispose/cancel 재검사, 실행 없는 scanning snapshot 복원 방지 | **부분 수정**: prepare/reject/destroy/remount 독립 실기 matrix와 부모 session terminal 정합성 추가 검증 필요 |
| FIN-F010 | module 수명 store가 inactive search ID 취소, backend 시작 시 취소 reset 제거 | inactive close·late save 거부 Node 테스트. backend cancel-before-start interleaving 실기 미완료 |
| FIN-F011 | path 변경 시 이전 search 무효화/취소, root 저장/복원 대조, 응답 root guard | 코드/빌드 대조. 지연 A→B 결과·CRUD 실기 미완료 |
| FIN-F012 | FileOpProgress가 registry type으로 archive/file cancel 라우팅, reject를 오류 상태로 보존 | 코드/빌드 대조. archive→ScanView Cancel 실기 미완료 |
| FIN-F013 | Gallery Shift 이동을 selection 콜백에 전달, Scan Ctrl+C/X clipboard 연결 | 기존 selection 테스트/빌드. 전체 보기별 clipboard·selection 실기 미완료 |
| FIN-F014 | 공통 UNC/extended UNC breadcrumb와 Up helper 도입 | drive/UNC/share-root Node 행동 테스트. 실제 NAS 미실행 |
| FIN-F015 | Rust file/archive map insert의 같은 lock 안에서 종류별 8개 상한 적용 | 코드/전체 Rust 테스트. 9개 direct IPC admission/permit 회수 전용 실기 미완료 |
| FIN-F016 | thumbnail dispose generation 무효화, stale queue pruning, pending 64개 상한 | Node barrier에서 stale calls=0, pending 제거·overflow 거부. 실제 view churn RSS 미실행 |
| FIN-F017 | 1MiB streaming hash chunk마다 취소 predicate 확인 | 4MiB fixture의 두 번째 checkpoint에서 Interrupted Rust 테스트. 실제 느린 장치 종료 시간 미측정 |
| FIN-F018 | pre-existing guard를 시작 전 이동, run 고유 설치 root와 새 registry entry만 cleanup | production script+mock registry에서 process 호출 0, 기존 entry 보존 |
| FIN-F019 | 설치본/Portable 불일치를 명시적 실패로 변경 | **미해결**: 과거 mismatch 원인·NSIS payload 기대 hash 변환은 증명되지 않음. 기존 metadata 추정은 근거로 사용하지 않음 |
| FIN-F020 | 고유 설치 root를 사전 결정, 미확인/외부 root를 cleanup 성공으로 간주하지 않음 | **부분 수정**: pre-registry partial-copy/missing uninstaller/uninstall failure 실기 미완료 |
| FIN-F021 | fresh audit JSON·Windows reverse tree 수집 스크립트와 CI upload 추가 | 로컬 수집 실행. 원격 CI 실행 미확인 |
| FIN-F022 | Node engine을 잠금 교집합으로 수정, 20.19.0/22.12.0 CI matrix 추가 | host 빌드 통과. 최소 Node CI 실제 실행 결과 대기 |
| FIN-F023 | 현재 pane busy 시 Delete/rename/new-folder 차단, menu Escape 전파 차단·focus 복원 | **부분 수정**: 모든 dispatch/DnD/반대 pane 조합·실제 IPC 수 matrix 미완료 |
| FIN-F024 | Gallery/FilePane/Scan focus index clamp, Gallery/FilePane scroll repair | **부분 수정**: Scan 접기 뒤 scroll/실제 focus fallback·empty 진입점 AT 검증 필요 |
| FIN-F025 | Quick Access 독립 Tab 진입점과 Home/End 추가 | 코드/빌드. bookmark 0/1/여러 개 실기 미완료 |
| FIN-F026 | same-volume rename 전 bytes 계산 | 코드/Rust 테스트. result/progress byte 전용 matrix 미완료 |
| FIN-F027 | showPreview=false 기본값과 boolean normalize 추가 | 빌드/코드. legacy/탭별 persistence round-trip 미완료 |
| FIN-F028 | Folder·Scan files label 번역, 반환 errors 배열 locale 처리 | **부분 수정**: 전체 5 locale 사용자 표면 실기/남은 type label 점검 필요 |
| FIN-F029 | 근거 없는 global Ready/Cache HIT 표시 제거 | 빌드/코드 확인 |
| FIN-F030 | scan progressbar, search polite status, checkbox 이름, 결과 group 의미 보강 | 코드/빌드. 실제 AT tree 미완료 |
| FIN-F031 | spec에 current schema 우선·Preview 해상도·미호출 ZIP command 의미 정정 | **부분 문서 복구**: 모든 과거 예시/책임표 교정은 추가 필요. owner Coder, 다음 감사 전 재검토 |
| FIN-F032 | candidateHash의 미사용 진단 필드 상태를 명시하고 full hash exact와 구분 | known issue 유지. owner Architect, 다음 scan schema 변경 또는 2026-09-15 재검토. 제거/후보 축소 구현을 완료로 주장하지 않음 |
| FIN-F033 | closedTabs tombstone 누적 경계는 아직 변경하지 않음 | **미수정 known issue**. owner Architect, 2026-09-15 또는 장기 탭 churn 검증 전 재검토. late save 거부를 약화하지 않음 |
| FIN-F034 | verified-delete I/O를 blocking worker로 격리 | Rust compile/테스트. 대형 batch 응답성 실측 미완료 |
| FIN-F035 | 검색 결과 폴더 찾기를 sourceFiles 기준으로 수정 | 코드/빌드 확인, 선택 폴더 scan 실기 미완료 |
| FIN-F036 | 비ZIP extract 실행 거부와 context CTA disabled 추가 | 코드/빌드. 메뉴·리본 전체 활성 조건 matrix 미완료 |
| FIN-F037 | toolchain/action pin은 변경하지 않음 | Info 유지, owner Release, 다음 QA/release 시 실제 환경 식별자 검토 |
| FIN-F038 | core default 권한은 변경하지 않음 | Info 유지, owner Security, feature/capability 변경 시 재검토 |

## 미확정 조건

- C01: recycle permanent fallback 부재 검증은 미완료. 이 위험을 승인하지 않음.
- C02: 새 release 승인/배포는 하지 않음. CLI expiry 인수는 인간 승인이 아님.
- C03: 실제 100k renderer/전체 AT 및 입력 matrix는 미완료.
- C04: harness의 reparse ancestor/동적 parent replacement 소유권 경계는 미완료. 실제 기존 설치를 테스트 대상으로 쓰지 않음.
- C05: ZIP commit 직전 취소 확인을 추가했으나 이미 commit된 뒤 취소의 결과 의미·barrier 실증은 미완료.
- C06: compress source 내부 target 조기 거부 개선은 미적용, 기존 자원 한도 유지.
- C07: Shift+Delete는 기존 확인 후 recycle 동작 유지. 별도 UX 확정으로 표시하지 않음.

## 재감사 요청 범위

수정된 코드와 위 개별 증거를 재검토할 수 있으나 전체 HOLD 해제 요청은 아니다. 특히 FIN-F003, FIN-F009/019/020/023/024와 C01–C05를 닫기 전에는 새 source/release에 PASS를 부여할 수 없다. 이전 감사와 달리 미실행된 검증을 과거 수치로 대체하지 않는다.
