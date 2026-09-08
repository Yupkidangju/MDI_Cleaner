# 16차 감사 수정 계약 및 증거

- 작성일: 2026-09-08
- 기준: `audit_report_16.md`, 기존 dirty worktree
- 범위: 새 회귀 R16-DBG-F001/F002, FIN-F020 실패 판정, FIN-F012 enumeration 표시, FIN-F023 메뉴 종료 focus.
- 기존 FIN-F003/019 및 C01–C05의 미해결 경계는 새 승인이나 PASS로 바꾸지 않는다.

## 구현 전 계약

1. ZIP namespace는 정확 entry 집합과 필요한 부모 directory 집합을 유지한다. 각 entry는 자신의 ancestor만 조회하며 기존 전체 key 순회를 하지 않는다. 중복·case-fold·file/dir 충돌을 순서와 무관하게 거부한다. 취소 predicate는 entry 처리 전과 ancestor 처리 중 확인한다. 1k/10k/65k 평면 입력의 hash lookup 수와 elapsed를 기록한다.
2. 메뉴 초기 focus와 Arrow/Home/End 후보는 활성 버튼만 포함한다. 모든 버튼이 disabled이면 메뉴 자체에 focus한다. disabled 실행 guard를 유지하고 Escape/action/outside close가 invoker focus를 복원한다. action은 focus 복원 후 실행해 새 dialog focus를 덮지 않는다.
3. 설치를 시도한 run은 uninstaller process 존재 및 exit 0을 검사한다. cleanup flags와 uninstall 결과를 구분해 기록하며 기존 오류가 있으면 보존한다. 설치 미시작 경로에는 uninstaller를 요구하지 않는다.
4. archive enumeration의 operation은 backend event에 명시된 compress/extract를 우선한다.

## 검증 계획

Rust namespace 충돌·작업량·취소 테스트, 실제 메뉴 handler와 DOM/WebView 검증, production package script의 mock installer exit/cleanup 실패 주입을 실행한다. source·build·test 로그와 hash는 새 run으로 보존하고 기존 승인 바이너리는 덮어쓰지 않는다.

## 수정 결과와 증거

| 지적 | 변경 | 검증 판정 |
| --- | --- | --- |
| R16-DBG-F001 | `ArchiveNamespace.entries/parents`로 all-pairs 제거. 실패·취소는 entry/parent index를 변경하지 않음 | 순서 반대 file/dir, case/marker 기존 guard와 1k/10k/65k 작업량·취소 Rust 테스트 PASS |
| R16-DBG-F002 | `menu-focus.js`로 초기/방향키/Home/End 활성 후보 통일, 전부 비활성 container focus, disabled action guard 유지 | Node 및 실제 Edge의 Svelte 컴포넌트 DOM/키보드 PASS. Tauri WebView의 동일 특수 메뉴 matrix까지 실행한 것은 아님 |
| FIN-F020 구체 잔여 | uninstall process 부재·non-zero를 별도 `uninstallError`로 기록. primary error 보존. release-chain/CI consumer도 exit/error 확인 | production package script+mock의 정상, nonzero+깨끗한 잔여물, missing uninstaller, pre-registry partial failure 4종 PASS. 기존 설치 process 0 보호 PASS |
| FIN-F012 표시 | backend enumeration payload에 operation 추가, UI가 extract/compress 명시값 소비 | compile/코드 대조 PASS. archive→ScanView 실제 view 전환 특수 E2E는 잔여 |
| FIN-F023 메뉴 닫기 | Escape/action/outside의 invoker 복원을 같은 함수로 통일. action보다 먼저 복원 | 실제 Edge DOM action/outside 및 trusted Enter/Escape PASS |

### Namespace release 측정

`artifacts/r16-namespace/release.log`는 실제 release test binary에서 `r16_namespace --nocapture`로 실행했다. 평면 항목의 조회 수는 정확 entry/parent membership 조회만 센 것이며 문자열 처리 전체 instruction 수를 뜻하지 않는다.

| 항목 수 | 조회 수 | elapsed |
| ---: | ---: | ---: |
| 1,000 | 2,000 | 507μs |
| 10,000 | 20,000 | 3,889μs |
| 65,000 | 130,000 | 43,721μs |

취소 판정은 세 경우 모두 μs 측정 해상도 미만이며 상태 불변 assertion을 통과했다. 파일을 생성한 65k ZIP benchmark가 아니라 요청된 namespace helper의 실측이다.

- test binary SHA-256: `8987BCA95A2D2F3D726D5CE0C389A18EC1BB06D7DDE3D61530B434438A546A42`
- log SHA-256: `231932C06CA6105F712C22B895C670DEE6D3B9AA34F9282DE74753BB91C9E21C`
- result SHA-256: `050B09C3F58FF1089735FE9B35832829DBFE9154DCABCDB70EFC5C0F1629125A`

### 실제 메뉴·설치 실패 주입

- 메뉴: `scripts/test-r16-menu.mjs` 및 `tests/browser/menu-harness.*`가 실제 ContextMenu를 렌더한다. Edge `152.0.4191.66`의 격리 headless 세션, DOM 14개 assertion과 trusted keyboard 등을 포함한 outer 10개 assertion PASS, page exception 0. 새 의존성 설치 없이 제공된 Playwright runtime을 사용했다.
- 메뉴 artifact: `artifacts/r16-menu/2026-09-08T03-36-58-687Z/result.json`, SHA-256 `AC66293D95DAE83318B8802C3EE1E5D3EF9F9E4903B7758F51985157C1B54764`. 같은 폴더에 screenshot 보존.
- package: `scripts/test-r16-package-results.ps1 -Scenario success|nonzero|missing|pre-registry`. 실제 registry/installer가 아닌 mock 경계에서 production script를 실행했다.
- 정상 result: `success-ef9cb012f26d434f851a5e0df87a7aaf`, SHA `05BFC9A5AAD3837974047E43AEE323A26174AB2F83BCACC6BD416797C0AB126A`
- nonzero result: `nonzero-84f2d9eaa00b40caa7b3d9daf894be05`, SHA `2F101B61671183D5853AA78C8D4480C80507479053A02D8F7944F6BE7A288543`. uninstall 1회/exit 1, 두 cleanup flag true임에도 status failed 및 exception 확인.
- missing result: `missing-1d1002b6f16f46c8be98212495cf6bca`, SHA `ADA1156EB2EA2B23666018550CD00CBE9E7C544B3F998B286781F178B86C4ADC`
- pre-registry result: `pre-registry-25473bd5456a4885b39c8340b063586f`, SHA `31063A282D26D78CFE0D2C97CF6F85B40964EA2D81D5C6A62EECF6AB88D45DAD`
- 위 package result 경로의 공통 부모는 `artifacts/r16-package`, 파일명은 `result.json`이다. 첫 mock의 process 호출 계수 scope 오류는 수정 후 nonzero를 다시 실행했고 앞선 결과도 보존했다.

### 전체 gate 및 실제 Tauri 회귀

- run: `artifacts/r16-gates/20260908-123921-493/result.json`, 12:39:21–12:41:42 KST, 11 gate PASS, releaseDecision HOLD
- Node 61/61, Rust debug/release 각각 57/57, ignored 0, 두 Clippy `-D warnings`, rustfmt PASS
- Tauri debug build: 165 modules, JS/CSS gzip 75,460/7,392B. keyboard helper 3.5344ms. 100k 실제 renderer 측정으로 해석하지 않는다.
- 실제 Tauri lifecycle: Icons DnD/remount/concurrent close/focus/keyboard close PASS, 84,425ms. 이는 기본 positive 회귀이며 16차의 모든 신규 실패 모드 matrix와 다르다.
- debug app SHA: `23F04D5BF1E309E3CC4902F5FC9F88F5D42999CF36C46B199C914203AEB65D0A`
- source manifest SHA: `E6E25E5BBB338447824C5E107842C151778424BD5DC40ECCA13CD70C16857EFE` — 수집기 정의의 src/scripts/tests/package/Cargo 범위이며 전체 빌드 입력 attestation이 아님.
- gate result SHA: `95F2842EC221B5F9769A9DBCDE3BA703882B5D93C97F2535F48A443DEF53B30F`
- lifecycle latest SHA: `DF56B17EB9E1F5822A715F5DD02CA702DB603D2C436A018A2B2EEE5A855150A4`
- 기존 승인 Portable/NSIS 두 hash는 gate에서 불변 확인했다. 새 release/commit/push 없음.

### 실패·정리 제한

첫 gate `20260908-123749-264`는 UNC 읽기/복사/열거 후 cleanup에서 DirectoryNotEmpty로 실패했다. 당시 메뉴 테스트 Vite watcher가 켜져 있었고, 종료 후 새 run에서는 UNC 포함 전체 suite가 통과했다. watcher를 확정 원인으로 단정하지 않는다. 실패 log를 보존한다.

실패 fixture `src-tauri/.unc-fixture-25712`의 명시적 재귀 정리는 자동 승인 검토가 `blocked by policy`로 거절했다. 우회 정리하지 않았으며 이 fixture의 잔여물 0을 주장하지 않는다. Vite 서버와 브라우저 검증 세션은 종료했다.

## 재감사 요청 및 남은 범위

16차의 새 회귀 2건과 FIN-F020의 구체 uninstall 판정, FIN-F012 표시·FIN-F023 종료 focus 수정분에 대해 재감사를 요청한다. **전체 HOLD 유지**. FIN-F003/019, C01–C05와 FIN-F009/024 등의 개별 native 실패 matrix는 기존 owner·검증 계획을 유지한다. 인간 보안 승인 또는 전체 실기 PASS를 대신 발급하지 않는다.
