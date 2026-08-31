# 의존성·캐시 보안 검토 정책

## 정책

- 책임자: MDI Cleaner 제품/보안 책임자
- 최초 검토일: 2026-08-31
- 다음 정기 검토일: 2026-10-31
- 긴급 재검토: RustSec 또는 npm에서 reachable Critical/High가 발표되거나 Windows 외 target을 배포 범위에 추가할 때
- CI는 npm high 이상과 RustSec vulnerability를 실패 처리한다. warning은 reachability, owner, 만료일이 없는 상태로 허용하지 않는다.

## 현재 triage

| 항목 | reachability | 결정 | 만료/재검토 |
| --- | --- | --- | --- |
| `bincode 1.3.3` unmaintained | 제거됨(Windows target tree와 lockfile에 없음) | JSON+zstd cache schema v2로 교체 완료했다. | 종료, 회귀 시 즉시 재개 |
| Windows target에 없는 GUI/build transitive warning | 현재 Windows release에 도달하지 않음 | Windows target tree를 CI에 기록하고 target 추가 시 재평가한다. | 2026-10-31 |
| scan/thumbnail cache 자원 소비·경로 privacy | 로컬 사용자 입력으로 도달 | 단일/전체 크기, 개수, atomic write, corruption fallback, eviction을 강제한다. 원본 경로는 cache payload에 필요 최소 범위로만 보존한다. | 매 release |
| PATH 기반 `explorer` lookup | 파일 표시 runtime | PATH 검색을 제거하고 검증된 Windows Shell API를 사용한다. | 이번 FIN-F014 수정 완료 시 종료 |

`cargo audit`의 “0 vulnerabilities”는 warning 해소나 장래 안전성을 의미하지 않는다. 실행 로그에는 vulnerability 수와 warning triage를 분리해서 기록한다.

2026-08-31 재검증에서 vulnerability 오류는 0건, allowed warning은 20건이었다. Windows target tree에는 `gtk`, `glib`, `atk`, `gdk`, `bincode`가 없었고 `unic-*` 계열은 Tauri의 `urlpattern` 경로로 남아 있으므로 2026-10-31에 upstream 갱신 가능성을 다시 검토한다.

## 7차 Windows target reachability 보강

| Advisory/패키지 | Windows target 경로 | 판단 | 재검토 |
| --- | --- | --- | --- |
| RUSTSEC-2026-0097 / `rand 0.7.3` | `phf_generator 0.8 → phf_codegen → selectors → kuchikiki → tauri-utils` | PHF build/codegen 의존성, 앱 런타임에서 `rand::rng()` 직접 호출 없음 | Tauri/tauri-utils 갱신 시, 2026-10-31 |
| RUSTSEC-2026-0097 / `rand 0.8.5` | PHF 0.10/0.11 generator·macro·codegen → `tauri-utils` | 생성/매크로 경로이며 프로젝트 직접 호출 없음. build-time 실행 가능성은 존재 | upstream PHF/Tauri 패치 추적, 2026-10-31 |
| RUSTSEC-2025-0057 / `fxhash 0.2.1` | `selectors → kuchikiki → tauri-utils` | Windows tree에 존재하는 transitive utility. 프로젝트 직접 API 호출 없음; Tauri 자산 처리 경로에 제한 | tauri-utils에서 selectors 제거/교체 여부, 2026-10-31 |
| `unic-*` unmaintained | `urlpattern → tauri-utils` | Windows runtime utility tree에 존재하나 프로젝트 직접 호출 없음 | Tauri 갱신 또는 새 advisory 즉시 |
| GTK/GLib 계열 | Windows target tree 없음 | 현재 Windows release 비도달 | 비-Windows target 추가 시 즉시 |

CI는 위 reverse tree 요약과 `cargo audit --json` warning 수를 같은 실행 로그에 보존한다. generic “Windows target 비도달” 예외로 `rand`, `fxhash`, `unic-*`를 묶지 않는다.
