# 2차 통합 감사 수정 계획

- 작성일: 2026-09-08
- 기준: `final_audit_report_2.md`, 현행 `spec.md`, 실제 구현·테스트
- 상태: 진행 중. 감사 원문과 기존 승인 산출물은 불변 보존한다.

## 순서와 검증 기준

1. FIN-F001/F002/F003/F004/F018: payload 확정 no-replace, root mutation scope, 객체·rollback 소유권, ZIP 충돌, 설치 cleanup 소유권을 먼저 검증한다.
2. FIN-F007–F012/F015–F017: close admission/전체 deadline, scan/search run 소유권, 종류별 cancel/admission, thumbnail disposal, hash 취소를 처리한다.
3. FIN-F005/F006/F013/F014/F023–F036: 불완전 결과 소비, 선택·경로·focus·locale·schema 문서 정합성을 처리한다.
4. FIN-F019–F022/F037/F038 및 C01–C07: provenance·도구 버전·권한과 실제 환경 검증의 한계를 별도로 기록한다.

## 이번 구현 계약

- 사용자 payload의 파일·디렉터리 copy/move/rename/ZIP 최종 확정은 동일 no-replace 함수로 수행한다. 캐시의 의도적 replacement는 별개다.
- 승인 root 자체 rename/move는 금지하며 child rename의 목적지에도 IPC scope 검증을 적용한다.
- close snapshot 전에 해당 탭의 신규 job admission을 차단한다. 실패하면 admission을 복구하되 기존 job은 유지한다. 성공 후 실제 App commit까지 차단을 유지한다.
- cancel ACK와 terminal은 전체 transaction deadline 하나를 공유한다. timeout은 추적을 보존하고 FIFO를 해제한다. 늦은 ACK는 detach를 실행할 수 없다.
- 회귀 테스트는 실제 실패 interleaving과 filesystem 보존을 검사한다. source 정규식만으로 행동 검증을 대체하지 않는다.
- 새 QA 빌드는 기존 output을 덮어쓰지 않는다. 새 release 승인은 생성하지 않으며 실제 USB/설치/CI/AT 미실행 항목을 PASS로 표시하지 않는다.

## 증거 관리

## 결과·보기 계약 보강

- ZIP 내부 진단 marker는 payload에서 제거하지 않는다. 해제 경로는 대소문자·구분자를 정규화해 중복·파일/디렉터리 충돌을 사전 거부하고 create-new로 기록한다.
- Gallery는 Shift 이동을 공통 선택 콜백에 전달하고 데이터 축소 시 focus index를 보정한다. Preview/Gallery dispose는 대기 요청을 무효화하며 전역 pending 상한은 64개다.
- UNC breadcrumb는 server/share를 하나의 절대 root로 유지한다. Up은 그 root를 넘어가지 않는다.
- archive 결과는 skipped/partial/errors를 경고로 표시하고 Cancel은 registry의 type을 따른다. ScanView의 Ctrl+C/X도 같은 clipboard 함수를 호출한다.
- showPreview 기본값은 false다. 실제 cache 상태가 없는 global status의 Ready/Cache HIT 표시는 제거한다.

각 finding에 코드 대조, 수정 파일, 실행 명령·결과와 미실행 경계를 `remediation_evidence.md`에 기록한다. 원본 38개 finding과 C01–C07을 누락하거나 임의로 Approved로 바꾸지 않는다.
