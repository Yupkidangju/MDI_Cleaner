# 1차 멀티 감사 수정 재검토 보고서

> **현재 정본 상태:** 14차 R14-DBG-F001/F002 및 R14-IMP-F001 처리 완료·재감사 요청. 아래 과거 상태 표는 실행 이력이며 최신 판정은 문서 마지막 재감사 요청 절을 따른다.

## 1. 판정

- 기준: `docs/multi_audit/1/final_audit_report_1.md`
- 코드·문서 수정 결과: **14차 tab-add determinism·release artifact freshness·승인 metadata 증거 확보**
- release 판정: **재감사 판정 대기 — coder 기준 R14 HOLD 조건 처리 완료**

추가 재감사에서 archive marker 위조 삭제와 verified delete batch TOCTOU Critical, Gallery DnD·장기 job 수명·commit 직전 취소·thumbnail 전역 제한 Major가 확인됐다. 이 보고서의 기존 “11건 해결, 3건 증거 대기” 결론은 폐기하며, 실제 디스크 100k/25초가 미실행인 FIN-F010도 환경 증거 대기로 되돌린다.

## 2. Finding별 재검토

| Finding | 대조·수정 결과 | Re-audit 증거 | 상태 |
| --- | --- | --- | --- |
| FIN-F001 | edge hash를 파괴적 exact에서 제거하고 전체 스트리밍 XXH3, 고해상도 FILETIME/volume/file ID cache, 삭제 직전 identity+hash 재검증, `exactVerified` 자동 선택을 적용 | same-edge/different-middle, same-size mutation/path replacement, verified delete Rust + exact-selection Node | **해결** |
| FIN-F002 | standard/session/debug root backend 삭제 거부, tree root 삭제 CTA 제거, child ConfirmDialog와 item 결과 적용 | destructive-ui Node, protected-root Rust, 실제 Tauri Delete→Escape와 fixture 보존 | **해결** |
| FIN-F003 | `{tabId, side, view, generation}` command router, focusin owner, editable/modal guard, cleanup 적용 | command-router Node, 실제 Ctrl+T/W·Alt+D/Ctrl+E·modal 단일 동작 | **해결** |
| FIN-F004 | `jobId+conflictId` FIFO, no-replace physical commit, cross-device 오류만 fallback, source/target digest, `partial`, Windows DnD 의미, 완료 원본 경로를 구현 | D: USB simultaneous conflict 단일 winner·staging 0, C:→D: source-delete failure partial 보존 | **검증 완료** |
| FIN-F005 | session root object identity, fail-closed no-follow recursion, 공통 extended path/WebView serializer 적용 | D: USB same-path root object 교체에서 `SESSION_GRANT_IDENTITY_CHANGED`, nested junction/UNC Rust | **검증 완료** |
| FIN-F006 | 20GiB total/8GiB entry/65k/ratio 200, free-space reserve, per-write budget 적용. marker 자동 recovery는 폐기하고 crash residue를 보존 | capacity·metadata·residue-preservation·event throttle Rust | **해결** |
| FIN-F007 | `ShellExecuteW` 기본 앱 열기, 중앙 shortcut matrix, 탭/탐색/선택/tree depth 구현 | shortcut Node, 실제 release Ctrl+T/W·Alt+D/Ctrl+E, debug Shift+Down·Alt+Enter | **해결** |
| FIN-F008 | 공통 selection/virtual focus, modal trap/restore, APG tab/tree/toggle/progress, keyboard resizer/sort 적용 | ARIA Node, release UIA tree, debug modal, browser Home/End | **해결** |
| FIN-F009 | 가짜 Undo/Restore UI·shortcut 제거, 수동 Windows 휴지통 복원으로 문서 통일 | destructive-ui Node, 5개 언어 README/spec/design 대조 | **해결** |
| FIN-F010 | token 512/pair 1M, virtual UI, global decode 4와 실제 디스크 100k scan 적용 | 17.266초, peak 445.9 MiB, renderer budget 통과 | **검증 완료** |
| FIN-F011 | list/search/scan/properties generation/run ID, listener group, unmount cancel, pane job registry, complete/warnings/partial 적용 | reverse response/session/listener/job Node, properties/cancel Rust | **해결** |
| FIN-F012 | Explorer Baseline Matrix로 ZIP-only, picker-only, 이름 검색, 경량 preview, trusted CLI, 명시적 비목표를 확정 | spec/README/designs/BUILD_GUIDE/summary 대조, Share 중복 IPC 제거 | **해결** |
| FIN-F013 | 재현 build, 체크인 Tauri lifecycle E2E, package smoke와 artifact upload 적용 | Icons DnD/remount result JSON, final NSIS install/start/uninstall cleanup | **검증 완료** |
| FIN-F014 | bincode 제거, JSON+zstd bounded atomic cache, Shell API, advisory owner/review date, install-script allowlist 적용 | npm audit 0, RustSec vuln 0/warning 20 triage, target tree, cache tests | **해결** |

## 3. 문서 정합성

- `spec.md`의 Explorer Baseline Matrix와 exact/delete/job/path/archive/cache/CI 계약을 최상위 기준으로 확정했다.
- `README.md` 다섯 언어의 부분 hash·Undo·Share·Explorer 동등성 표현을 실제 구현에 맞췄다.
- `DESIGN_DECISIONS.md`의 과거 Head/Tail 결정은 폐기된 역사 기록으로 표시했다.
- `designs.md`, `IMPLEMENTATION_SUMMARY.md`, `BUILD_GUIDE.md`, `CHANGELOG.md`, dependency/accepted-risk 문서를 동기화했다.
- 실제 Share를 암시하던 `share_file_windows` IPC를 제거하고 `open_in_explorer`만 최소 권한으로 노출했다.

## 4. 근거 기준

- Windows file identity는 Rust의 Windows metadata와 Win32 handle 정보를 사용하고, 디스크 용량은 `GetDiskFreeSpaceExW`, 파일 activation은 `ShellExecuteW`를 사용한다.
- modal/tree/tab keyboard 의미는 WAI-ARIA APG의 dialog, treeview, tabs 패턴을 기준으로 구현·검토했다.
- Tauri event listener는 등록 해제 함수를 수명주기에 묶고, 늦게 resolve된 listener도 즉시 해제한다.

## 5. 잔여 HOLD 해제 증거

1. verified-delete final path rebinding: 방은호 개발책임자 명시 승인. 목적은 안정성 테스트, 범위는 디스크 내용의 파일 생성·삭제를 포함한 모든 동작, 만료일은 2026-08-31이다. 만료 또는 구현·권한 scope 변경 시 재검토한다.
2. 실제 외장 드라이브 identity race: D: SanDisk Ultra USB/FAT32의 grant root를 같은 경로의 다른 object로 교체해 `SESSION_GRANT_IDENTITY_CHANGED`를 확인했다.
3. 실제 동시 conflict/physical cross-volume failure: D: 동일 target 동시 commit은 no-replace 적용 후 단일 winner·staging 0, C:→D: copy/digest 후 source delete sharing failure는 source/target 보존과 `MOVE_SOURCE_DELETE_FAILED`를 확인했다.

## 6. 추가 Request changes 처리

- archive marker는 더 이상 startup/grant 복구 삭제를 유발하지 않는다. crash 잔여 staging은 자동 삭제보다 사용자 데이터 보존을 우선한다.
- verified delete는 항목별 삭제 직전 identity를 두 번 확인하며 batch 사이 path 교체 fixture를 거부한다.
- Icons/Gallery drop surface와 검색 결과 drag source를 실제 렌더 데이터에 연결했다.
- pane registry의 활성 job을 view 재마운트 시 복구하고 완료 job conflict를 폐기한다.
- 파일·디렉터리 commit 및 cross-volume 원본 삭제 직전 취소 checkpoint를 추가했다.
- Preview와 backend 직접 IPC를 포함한 thumbnail decode 동시성은 각각 4개로 제한한다.

## 7. 7차 감사 수정 후 재감사 요청

- R7-IMP-F001: no-auto-delete로 권위 문서 동기화 완료
- R7-IMP-F002: Icons 공통 highlight/badge 적용, 실제 Icons↔Icons DnD PASS
- R7-DBG-F001: observable app-level store에 progress/terminal/cancel/error snapshot과 즉시 replay를 구현하고 FilePane/ScanView 재마운트 E2E PASS
- R7-DBG-F002: 동일 run 수치·worktree 식별값·artifact hash를 실행 로그 11절에 append
- R7-SEC-F003: 보장 수준을 path 기반 best-effort로 정확히 제한하고 미승인 위험으로 등록. 인간 보안 책임자 승인 전 HOLD
- R7-SEC-F004: rand 0.7/0.8, fxhash, unic, GTK/GLib를 Windows reverse tree별로 triage
- 실제 디스크 100k scan과 최종 NSIS install/start/uninstall PASS

위 증거로 **7차 재감사를 요청한다.** 물리 외장 드라이브와 verified-delete object 원자성 승인 전에는 PASS를 주장하지 않는다.

## 8. 8차 감사 수정 후 재감사 요청

- job replay/reset/terminal/error/cancel은 단일 lifecycle store와 `cmd()` terminal normalization으로 통합했다.
- mouse ×, Ctrl+W, tab Delete는 `App.closeTab()` 하나로 통합했고 마지막 탭은 event 없이 거부한다.
- terminal snapshot은 전역 64개/10분 TTL, closed owner와 empty subscriber cleanup을 적용했다.
- Icons DnD와 job remount는 체크인된 PowerShell E2E에서 non-zero assertion하고 JSON/UIA artifact를 보존한다.
- package smoke는 pre-existing entry를 거부하고 exact version·registry·installed exe size/version/hash를 기록하며 post-uninstall cleanup을 assertion한다.
- 인간 보안 결정은 verified-delete 위험 **미승인/HOLD**로 기록했다.
- 체크인 `test-r8-lifecycle-e2e.ps1`이 Icons DnD, remount replay, job-owning tab Ctrl+W cancel/cleanup을 PASS하고 artifact를 남겼다.
- 강화된 package smoke가 final artifact의 install/start/uninstall cleanup을 PASS하고 exact registry/version/hash를 보존했다.

실행 로그 12절의 증거로 **8차 재감사를 요청한다.** 최신 HOLD 조건은 verified-delete 미승인 위험, 외장 드라이브 identity race, 실제 동시 conflict/physical cross-volume failure injection이다.

명령·수치·artifact hash와 미실행 범위는 `re_audit_execution_log_1.md`에 기록했다.

## 9. 9차 감사 수정 후 재감사 요청

- tab close는 cancel IPC ack와 `cancelled` backend terminal을 기다리는 fail-closed transaction으로 변경했다.
- cancel reject/timeout에서는 tab과 owner/job snapshot을 유지하며 오류를 숨기지 않는다.
- lifecycle E2E는 안정된 pane/tree/badge/progress/cancel/tab selector와 readiness gate를 사용하고, 모든 run의 status/stage/error/app SHA를 시작부터 보존한다.
- 동일 source-built debug binary에서 positive 3회 연속 PASS와 cancel reject injection non-zero를 기록했다.
- package smoke positive와 injected mid-failure 모두 registry·directory cleanup 및 fresh artifact를 기록했다.
- terminal TTL은 read/subscribe/stats에서도 prune한다.

실행 로그 13절의 증거로 **9차 재감사를 요청한다.** verified-delete 위험은 인간 보안 책임자 미승인 상태로 계속 HOLD다.

## 10. 10차 감사 수정 후 재감사 요청

- R10-DBG-F001: App-level FIFO coordinator와 첫 await 전 atomic reservation으로 서로 다른 tab close를 직렬화했다.
- 최소 한 탭을 제거 전후 재검증하고 active tab이 제거되면 남은 인접 탭 ID를 같은 commit에서 선택한다.
- 예약된 탭과 추가 예약 가능 수가 0인 close UI는 비활성화하며 마지막 탭 요청은 backend cancel 전에 거부한다.
- barrier unit은 delayed first transaction 중 mouse ×, tab Delete, programmatic close를 요청해 peak transaction 1, 최종 tab 1개, 유효 active ID를 검증한다.
- 실제 Tauri E2E는 4탭·100MB delayed cancel 상태에서 mouse click, tab Delete, UIA Invoke를 같은 1.5초 ack barrier에 실행한다.
- lifecycle E2E의 전역 이름 검색과 setup용 SendKeys를 제거하고 exact automation ID, logical index, expected accessible name 조합으로 전환했다.
- 동일 source-built debug binary SHA `28AD7D0B394EA892B92B3E8A74BA2BFC7B185A9A82F3C08A3F95D4219F6B9096`에서 positive 3회와 barrier 3회가 PASS했고 cancel reject 음수 주입은 의도한 non-zero로 끝났다.
- R10-IMP-F001: formal HOLD 목록을 verified-delete/외장 identity/동시 conflict+physical cross-volume 세 항목으로 정리하고 accepted-risk 갱신일을 최신화했다.

실행 로그 14절의 증거로 **10차 재감사를 요청한다.** R10-DBG-F001은 해소를 요청하지만 verified-delete 인간 미승인과 두 물리 환경 gate 때문에 release HOLD는 유지한다.

## 11. 11차 감사 수정 후 재감사 요청

- R11-DBG-F001: concurrent E2E에 입력별 `source/tabId/requested/focusRequired/focused/accepted/reserved/committed/error/timestamp/lifecycleState` artifact를 추가했다.
- Delete는 exact tab keyboard focus를 확인하며 세 입력 각각의 reservation ID를 bounded wait한 뒤 다음 입력을 발행한다.
- session hydration terminal 이후에만 E2E를 시작하고, commit은 UIA tree 부재가 아니라 App coordinator의 최대 32개 `committedIds` ledger로 판정한다. 늦은 UIA snapshot은 별도 관측값으로 보존한다.
- 동일 debug binary SHA `6906489C31883D0326D20A64D469E1476D57C0AFC3F02B73DCDB32A278919843`에서 3 session×3 pass, 총 9/9와 입력 27/27 acceptance/commit, Delete focus 9/9를 첫 batch에서 통과했다.
- R11-DBG-F002: invalid grant를 유효 snapshot에서 필터링하되 tombstone으로 유지해 unrelated validation 순서와 무관하게 `SESSION_GRANT_IDENTITY_CHANGED`를 보존한다.
- grant 관련 high-risk 테스트 8개는 RAII isolation guard로 global grant state를 비우고 복원한다. poisoned serial lock은 다음 획득에서 복구한다.
- high-risk subset을 8 test threads·외부 병렬도 4로 100회 반복해 첫 iteration부터 800/800 PASS했다.
- R11-DBG-F003: `r10-readiness-diagnose` WebView profile 141개/9,994,891 bytes를 Windows 휴지통으로 이동했고 project runtime recursive file/byte는 0이다.
- R10-IMP-F001: 현재 실제 파일의 formal HOLD 5절과 최신 절을 다시 대조했으며 두 곳 모두 verified-delete/외장 identity/동시 conflict+physical cross-volume 세 항목으로 일치한다.

실행 로그 15절의 증거로 **11차 재감사를 요청한다.** R11-DBG-F001/F002/F003과 formal HOLD drift 해소를 요청하지만 verified-delete 인간 미승인 및 두 물리 환경 gate 때문에 release HOLD는 유지한다.

## 12. 12차 감사 수정 후 재감사 요청

- R12-IMP-F001: close commit 후 Svelte render를 기다리고 결과 active tab 버튼에 focus를 복원한다. 연속 close는 generation으로 늦은 중간 focus를 폐기한다.
- 실제 mouse close-button, tab Delete, Ctrl+W, UIA Invoke를 각각 독립 실행해 App tab IDs·UIA TabItem IDs·SelectionItem·keyboard focus가 10초 안에 같은 active tab으로 수렴하도록 gate를 강화했다.
- WebView2 UIA Invoke는 DOM button activation으로 투영되므로 App focus source는 `mouse-x`로 정규화하고 artifact의 input transport는 `uia-programmatic-invoke`로 별도 보존한다.
- R12-IMP-F002: internal lifecycle ledger에서 `role=status`를 제거하고 `role=group`, `aria-live=off`로 분리했다. provider가 LiveSetting을 지원하지 않는 경우도 non-live `NotSupported`로 기록한다.
- 동일 debug binary SHA `818561F42D6E7A48E8AF2AD0630F2B3CDD104E3C6E444F3FCAC6C49F622F6B07`에서 3 session×3 pass를 통과했고 source별 convergence 36/36, SelectionItem 일치 36/36, keyboard focus 일치 36/36, non-live ledger 36/36을 기록했다.
- 수렴 시간은 최소 102ms, 최대 155ms, 평균 127.5ms로 10초 budget 안이었다.
- Rust grant high-risk subset도 현재 worktree에서 첫 iteration부터 800/800 PASS를 유지했다.

실행 로그 16절의 증거로 **12차 재감사를 요청한다.** R12-IMP-F001/F002와 cross-pass accessibility drift 해소를 요청하지만 verified-delete 인간 미승인과 두 물리 환경 gate 때문에 release HOLD는 유지한다.

## 13. 13차 잔여 HOLD 조건 처리 후 재감사 요청

- verified-delete 잔여 path-rebinding 위험은 방은호 개발책임자가 2026-08-31 명시 승인했다. 기술적 object pinning 완료를 주장하지 않으며 승인 만료 후 release에는 갱신이 필요하다.
- D:는 SanDisk Ultra, BusType USB, DriveType Removable, FAT32 physical volume으로 확인했다.
- external identity race는 D: grant root same-path object replacement에서 원본/교체 file ID가 달라지고 `SESSION_GRANT_IDENTITY_CHANGED`가 반환됐다.
- physical cross-volume은 C: source→D: target 실제 copy/digest 후 delete-sharing 차단으로 source 삭제를 실패시켜 `MOVE_SOURCE_DELETE_FAILED`, source/target 모두 보존을 확인했다.
- 최초 simultaneous conflict 물리 실행에서 FAT32 staging commit 두 개가 모두 success가 되는 overwrite race를 발견했다. Windows `MoveFileExW` flags 0 no-replace commit으로 수정한 후 winner 1, loser conflict, target hash 무결성, staging 0으로 재통과했다.
- 물리 테스트는 opt-in `physical-tests` feature로 기본 Rust suite와 격리했고 D:/local fixture cleanup 및 USB free-space delta 0을 확인했다.
- 변경 후 동일 Tauri binary에서 R12 UIA 3 session×3 pass·focus 36/36, Rust grant 800/800을 유지했다.

실행 로그 17절의 증거로 **13차 재감사를 요청한다.** coder 기준 감사 리포트 13의 잔여 세 HOLD 조건은 모두 처리됐다. 최종 PASS 여부와 2026-08-31 이후 승인 갱신 필요성은 재감사자가 판정한다.

## 14차 재감사 요청 — R14 tab-add 수렴·current release package

- concurrent setup은 tab-add를 한 번씩 발행하고 각 요청 뒤 App lifecycle count·tab ID 집합과 UIA TabItem count·ID 집합·SelectionItem active가 10초 안에 일치해야 다음 add로 진행한다. timeout은 `TAB_ADD_PROJECTION_CONVERGENCE_TIMEOUT`과 마지막 App/UIA snapshot으로 보존한다.
- `scripts/test-r14-multibatch-e2e.ps1`은 current source-built debug binary SHA-256 하나를 고정하고 독립 3 batch × 각 3 session × 각 3 pass를 외부 retry 없이 실행한다.
- 정본 run `multibatch-20260831-225446-007`은 27/27, tab-add 81/81, focus source 108/108을 통과했다. 세 batch summary와 outer summary SHA-256을 보존했다.
- `scripts/test-r14-release-chain.ps1`은 build 전 worktree evidence와 `main.rs` 해시를 고정한 뒤 `build.ps1 -Type all`, Portable/NSIS hash, 정상 package smoke, 설치 후 주입 실패 cleanup을 한 run에 연결한다.
- 정본 release run `release-20260831-231454-005`는 Portable/NSIS를 2026-08-31 23:16:12 +09:00에 생성해 인간 승인 만료 전임을 확인했다. 정상 install/start/uninstall과 주입 실패 uninstall 모두 registry·설치 폴더를 제거했다.
- 승인 대장 상단을 verified-delete `Accepted Risk(2026-08-31 만료)`로 하단 결정과 일치시키고, 현재 승인이 정본 두 package hash에만 적용됨을 기록했다.

실행 로그 18절의 증거로 **14차 재감사를 요청한다.** coder 기준 R14-DBG-F001, R14-DBG-F002, R14-IMP-F001은 처리됐으며 최종 PASS 판정은 재감사자가 수행한다. 2026-09-01 이후 새로 생성하거나 재빌드하는 release artifact에는 재승인 또는 filesystem object pinning이 필요하다.
