# 3차 감사 수정 실행 로그

- 실행일: 2026-08-18
- 대상: MDI Cleaner `2.1.0-alpha.7`
- 기준: `docs/audit/audit_report_3.md`

## 1. 자동 행동 테스트

| 명령 | 결과 | 행동 증거 |
|---|---|---|
| `cargo test --manifest-path src-tauri/Cargo.toml` | PASS, 20 passed / 2 ignored | archive·scan 사전 열거 취소, 150ms throttle, 20GiB 청크 이벤트 상한·단조 payload, 단일/항목수/총량 예산, 실제 홈 reparse 거부, 텍스트 10MiB 경계 |
| `cargo test ... 길이_260자_초과_unc_경로를_생성하고_읽는다 -- --ignored --nocapture` | PASS, 1 passed | `\\localhost\C$` 아래 프로젝트 fixture에서 260자 초과 UNC 생성·쓰기·읽기·원자적 복사·압축 사전 열거·정리, 존재 시 G: mapped drive 조회 |
| nested symlink ignored test | 미실행 | Windows symlink 생성 권한 1314 때문에 기본 suite에서 명시적으로 ignored. 실제 사용자 홈 reparse fixture 테스트로 보완 |
| `npm.cmd test` | PASS, 14 passed | 5개 사전 키 동등성, UI 한국어·navigation hardcode gate, backend 오류 현지화 경계, 느린 A/빠른 B preview, 탭·패널 검색 격리, 10만 가상 범위 |

## 2. 브라우저 행동 검증

- 로컬 URL: `http://127.0.0.1:1420/`
- 언어 선택기를 통해 영어, 한국어, 일본어, 중국어 번체, 중국어 간체의 리본·검색·상태바·접근성 이름이 각 로케일로 갱신됨을 확인했다.
- 앱 출처 console error/warning: 0건
- `tests/browser/gallery-harness.html`에서 좌우 패널 각각 100,000개 항목을 실제 `GalleryView`에 전달했다.
- 초기 실제 gallery item DOM: 좌 36 + 우 36 = 72개
- 전체 DOM 노드: 382개
- 왼쪽 패널을 `scrollTop 2400`까지 스크롤한 뒤 gallery item DOM: 72개 유지
- 스크롤 후 첫 항목: 왼쪽 `fixture-000044.txt`, 오른쪽 `fixture-000000.txt`
- 브라우저 연결이 performance trace와 `requestAnimationFrame`을 제공하지 않아 55fps 수치는 미측정이다.

## 3. 실제 Tauri WebView smoke

- `npm.cmd run tauri:dev`로 현재 debug 실행 파일을 재빌드했다.
- main WebView에서 `get_system_paths` 결과로 Home, Desktop, Documents, C:, G:를 확인했다.
- `list_directory` 결과로 `C:\Users\temp`의 16개 항목이 실제 렌더링됐다.
- 언어 native select가 접근성 트리에 `Language` combobox로 노출됐다.
- Windows UI Automation `set_value`는 combobox value 속성을 지원하지 않아 Tauri 창 안에서의 언어 전환 자동화는 미실행이다.

## 4. 품질·보안 명령

| 명령 | 결과 |
|---|---|
| `npm.cmd run build` | PASS, JS gzip 62.11 kB, CSS gzip 7.10 kB |
| `cargo check --manifest-path src-tauri/Cargo.toml` | PASS |
| `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` | PASS |
| `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` | PASS |
| `npm.cmd audit --json` | PASS, 취약점 0건 |
| `cargo audit --file src-tauri/Cargo.lock` | PASS, 취약점 0건, warning 21건 |
| `cargo tree --manifest-path src-tauri/Cargo.toml -i anyhow@1.0.103` | PASS, Tauri runtime/build 경로가 패치 버전 사용 |

## 5. 잔여 미검증

- 실제 symlink 생성은 로컬 권한 1314로 불가능했다.
- archive command 전체 Tauri IPC 취소·잔여물 E2E와 오류 주입은 자동화하지 못했다.
- 10만 항목 실제 fps와 JS heap은 브라우저 성능 trace 미지원으로 측정하지 못했다.
- 전체 디스크 main WebView 위험 `AR-001`은 인간 승인 대기다.
