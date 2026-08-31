import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { computeVirtualGalleryWindow } from "../src/lib/virtual-gallery.js";
import { createRequestGeneration } from "../src/lib/request-generation.js";
import { createSearchSessionStore } from "../src/lib/search-session-store.js";
import { createAsyncListenerGroup } from "../src/lib/async-listener-group.js";

const root = new URL("../", import.meta.url);
const read = (path) => readFile(new URL(path, root), "utf8");

test("다섯 로케일은 같은 번역 키 집합을 제공한다", async () => {
  const source = await read("src/lib/i18n.svelte.js");
  const start = source.indexOf("const TR =") + "const TR =".length;
  const end = source.indexOf("const BACKEND_ERROR_CODES");
  const dictionarySource = source.slice(start, end).trim().replace(/;$/, "");
  const dictionary = Function(`"use strict"; return (${dictionarySource})`)();
  const locales = ["ko", "en", "ja", "zh-TW", "zh-CN"];
  const expected = Object.keys(dictionary.en).sort();
  for (const locale of locales) {
    assert.deepEqual(Object.keys(dictionary[locale]).sort(), expected, `${locale} 번역 키 불일치`);
  }
});

test("사용자 UI 소스에는 번역 사전 밖의 한국어 하드코딩이 없다", async () => {
  const componentPaths = [
    "src/App.svelte",
    "src/components/ConfirmDialog.svelte",
    "src/components/ConflictDialog.svelte",
    "src/components/FileOpProgress.svelte",
    "src/components/FilePane.svelte",
    "src/components/FolderTree.svelte",
    "src/components/GalleryView.svelte",
    "src/components/MenuBar.svelte",
    "src/components/PreviewPane.svelte",
    "src/components/PropertiesDialog.svelte",
    "src/components/Ribbon.svelte",
    "src/components/ScanView.svelte",
    "src/components/StatusBar.svelte",
    "src/components/TabGroup.svelte",
  ];
  for (const path of componentPaths) {
    const source = await read(path);
    const withoutComments = source
      .replace(/<!--[\s\S]*?-->/g, "")
      .replace(/\/\*[\s\S]*?\*\//g, "")
      .replace(/\/\/.*$/gm, "");
    const userStrings = withoutComments.match(/(["'`][^"'`\r\n]*[가-힣][^"'`\r\n]*["'`])|(>[^<\r\n]*[가-힣][^<\r\n]*<)/g) || [];
    assert.deepEqual(userStrings, [], `${path} 한국어 하드코딩: ${userStrings.join(" | ")}`);
  }
});

test("Phase 4 navigation·empty state와 backend 오류는 i18n 경계를 사용한다", async () => {
  const [pane, bridge, i18n] = await Promise.all([
    read("src/components/FilePane.svelte"),
    read("src/lib/tauri.js"),
    read("src/lib/i18n.svelte.js"),
  ]);
  assert.doesNotMatch(pane, /title="(?:Back|Forward|Up)"|>Loading\.\.\.<|>Empty folder<|>Folder</);
  for (const key of ["back", "forward", "up", "loading", "emptyFolder", "folder"]) {
    assert.match(pane, new RegExp(`t\\("${key}"\\)`));
  }
  assert.match(bridge, /const error = localizeBackendError\(e\)/);
  assert.match(bridge, /throw error/);
  assert.match(i18n, /BACKEND_ERROR_CODES/);
  assert.match(i18n, /find\(\(value\) => BACKEND_ERROR_CODES\.has\(value\)\)/);
});

test("Phase 4F 압축과 진행 UI는 번역 사전을 사용한다", async () => {
  const [pane, progress] = await Promise.all([
    read("src/components/FilePane.svelte"),
    read("src/components/FileOpProgress.svelte"),
  ]);
  assert.doesNotMatch(pane, /"📦 압축 진행 중\.\.\."|label: "ZIP 압축"|label: "ZIP 압축 해제"/);
  assert.doesNotMatch(progress, /return "이동"|취소 중\.\.\.|크기 계산 중\.\.\./);
  assert.match(pane, /t\("compressing"\)/);
  assert.match(progress, /t\("fileOperationProgress"/);
});

test("릴리스 식별 파일의 버전이 일치한다", async () => {
  const [packageJson, lockJson, cargo, tauri] = await Promise.all([
    read("package.json").then(JSON.parse),
    read("package-lock.json").then(JSON.parse),
    read("src-tauri/Cargo.toml"),
    read("src-tauri/tauri.conf.json").then(JSON.parse),
  ]);
  const cargoVersion = cargo.match(/^version\s*=\s*"([^"]+)"/m)?.[1];
  assert.equal(lockJson.version, packageJson.version);
  assert.equal(lockJson.packages[""].version, packageJson.version);
  assert.equal(cargoVersion, packageJson.version);
  assert.equal(tauri.version, packageJson.version);
});

test("Tauri handler와 main WebView permission이 실제 프런트 호출을 닫는다", async () => {
  const [main, permission, frontend] = await Promise.all([
    read("src-tauri/src/main.rs"),
    read("src-tauri/permissions/allow-custom-commands.json").then(JSON.parse),
    Promise.all([
      read("src/App.svelte"),
      read("src/components/FilePane.svelte"),
      read("src/components/FileOpProgress.svelte"),
      read("src/components/FolderTree.svelte"),
      read("src/components/PreviewPane.svelte"),
      read("src/components/PropertiesDialog.svelte"),
      read("src/components/ScanView.svelte"),
    ]).then((parts) => parts.join("\n")),
  ]);
  const handlerBody = main.match(/generate_handler!\(\s*\[([\s\S]*?)\]\s*\)/)?.[1]
    ?? main.match(/generate_handler!\s*\[([\s\S]*?)\]/)?.[1]
    ?? "";
  const handlers = new Set(handlerBody.split(",").map((value) => value.trim()).filter(Boolean));
  const allowed = new Set(permission.permission[0].commands.allow);
  const calls = new Set([...frontend.matchAll(/cmd\("([a-z0-9_]+)"/g)].map((match) => match[1]));
  assert.ok(handlers.size >= allowed.size, "permission보다 handler가 적습니다");
  assert.equal(allowed.size, calls.size, "프런트 호출과 permission 집합 크기 불일치");
  for (const command of calls) {
    assert.ok(handlers.has(command), `${command} handler 누락`);
    assert.ok(allowed.has(command), `${command} permission 누락`);
  }
  assert.ok(allowed.has("open_in_explorer"));
  assert.ok(!allowed.has("share_file_windows"));
  assert.ok(!allowed.has("get_zip_info"));
});

test("아이콘 보기는 가상 범위와 최대 4개 썸네일 요청을 사용한다", async () => {
  const gallery = await read("src/components/GalleryView.svelte");
  assert.match(gallery, /MAX_THUMBNAIL_CONCURRENCY\s*=\s*4/);
  assert.match(gallery, /MAX_THUMBNAIL_CACHE_ENTRIES\s*=\s*256/);
  assert.match(gallery, /requestQueue\.splice\(index, 1\)/);
  assert.match(gallery, /visibleVersionKeys\.has\(queued\.key\)/);
  assert.match(gallery, /visibleFiles\s*=\s*\$derived\(files\.slice/);
  assert.match(gallery, /\{#each visibleFiles/);
  assert.doesNotMatch(gallery, /\{#each files as file/);
});

test("디렉터리 IPC는 나노초 수정시각을 썸네일 버전 재료로 제공한다", async () => {
  const [main, gallery] = await Promise.all([
    read("src-tauri/src/main.rs"),
    read("src/components/GalleryView.svelte"),
  ]);
  assert.match(main, /rename = "modifiedNanos"/);
  assert.match(main, /duration\.as_nanos\(\)\.to_string\(\)/);
  assert.match(gallery, /file\.modifiedNanos/);
});

test("10만 항목 가상 그리드는 뷰포트 근처 100개 이하만 선택한다", () => {
  const window = computeVirtualGalleryWindow({
    itemCount: 100_000,
    columnCount: 8,
    rowHeight: 174,
    viewportHeight: 900,
    scrollTop: 1_000_000,
    overscanRows: 2,
  });
  assert.equal(window.totalRows, 12_500);
  assert.ok(window.endIndex - window.startIndex <= 80);
  assert.ok(window.startIndex > 0);
  assert.ok(window.endIndex <= 100_000);
});

test("검색과 미리보기는 비동기 수명주기 식별자를 보존한다", async () => {
  const [pane, preview] = await Promise.all([
    read("src/components/FilePane.svelte"),
    read("src/components/PreviewPane.svelte"),
  ]);
  for (const field of ["activeSearchId", "searchRunning", "cancelledSearchIds", "completion"]) {
    assert.match(pane, new RegExp(field));
  }
  assert.match(preview, /previewRequests\.isCurrent/);
  assert.match(pane, /cancelledSearchIds = new Set\(\)/);
  assert.match(pane, /filter\(\(id\) => id !== searchId\)/);
});

test("느린 A 미리보기 응답은 빠른 B 선택 결과를 덮어쓰지 않는다", async () => {
  const guard = createRequestGeneration();
  let selectedPath = "A.txt";
  let rendered = "";
  const request = async (path, delay) => {
    const generation = guard.begin();
    await new Promise((resolve) => setTimeout(resolve, delay));
    if (guard.isCurrent(generation, path, selectedPath)) rendered = path;
  };
  const slowA = request("A.txt", 20);
  selectedPath = "B.txt";
  const fastB = request("B.txt", 1);
  await Promise.all([slowA, fastB]);
  assert.equal(rendered, "B.txt");
});

test("검색 세션은 Tab A/B와 좌우 패널을 격리하고 닫힌 탭을 제거한다", () => {
  const store = createSearchSessionStore();
  store.save("tab-a", "left", { searchId: "a-left", results: [1] });
  store.save("tab-a", "right", { searchId: "a-right", results: [2] });
  store.save("tab-b", "left", { searchId: "b-left", results: [3] });
  assert.equal(store.get("tab-a", "left").searchId, "a-left");
  assert.equal(store.get("tab-a", "right").searchId, "a-right");
  assert.equal(store.get("tab-b", "left").searchId, "b-left");
  store.closeTab("tab-a");
  assert.equal(store.has("tab-a", "left"), false);
  assert.equal(store.has("tab-a", "right"), false);
  assert.equal(store.has("tab-b", "left"), true);
  assert.equal(store.save("tab-a", "left", { searchId: "late" }), false);
});

test("dispose 전에 늦게 등록된 listener도 orphan으로 남지 않는다", async () => {
  const group = createAsyncListenerGroup();
  let disposed = 0;
  let resolveListener;
  const delayed = new Promise((resolve) => { resolveListener = resolve; });
  const registration = group.add(delayed);
  group.dispose();
  resolveListener(() => { disposed += 1; });
  await registration;
  assert.equal(disposed, 1);
  assert.equal(group.activeCount(), 0);
});

test("핵심 파일 UI는 keyboard와 ARIA semantics를 제공한다", async () => {
  const [pane, gallery, tree, scan, menu] = await Promise.all([
    read("src/components/FilePane.svelte"),
    read("src/components/GalleryView.svelte"),
    read("src/components/FolderTree.svelte"),
    read("src/components/ScanView.svelte"),
    read("src/components/ContextMenu.svelte"),
  ]);
  assert.match(pane, /role="listbox"/);
  assert.match(pane, /role="option"/);
  assert.match(pane, /aria-selected=/);
  assert.match(pane, /handleFileKeydown/);
  assert.match(gallery, /role="listbox"/);
  assert.match(gallery, /role="option"/);
  assert.match(gallery, /handleGalleryKeydown/);
  assert.match(tree, /role="tree"/);
  assert.match(tree, /role="treeitem"/);
  assert.match(tree, /handleTreeKeydown/);
  assert.match(scan, /role="option"/);
  assert.match(scan, /handleScanFileKeydown/);
  assert.match(menu, /role="menu"/);
  assert.match(menu, /role="menuitem"/);
  assert.match(pane, /e\.key\.toLowerCase\(\)/);
  assert.match(scan, /e\.key\.toLowerCase\(\)/);
});

test("mouse·Ctrl+W·tab Delete·programmatic close는 App coordinator 단일 lifecycle을 사용한다", async () => {
  const app = await read("src/App.svelte");
  const tabs = await read("src/components/TabGroup.svelte");
  const coordinator = await read("src/lib/tab-close-coordinator.js");
  const lifecycleE2e = await read("scripts/test-r8-lifecycle-e2e.ps1");
  const multiSessionE2e = await read("scripts/test-r11-concurrent-e2e.ps1");
  assert.match(app, /createTabCloseCoordinator\([\s\S]*mdi-tab-closing/);
  assert.match(app, /function closeTab\(id, context = \{ source: "programmatic" \}\)[\s\S]*requestClose\(id, context\)/);
  assert.doesNotMatch(tabs, /dispatchEvent\(new CustomEvent\("mdi-tab-closing"/);
  assert.match(tabs, /onTabClose\(tabs\[index\]\.id, \{ source: "tab-delete" \}\)/);
  assert.match(tabs, /onTabClose\(tab\.id, \{ source: "mouse-x" \}\)/);
  assert.match(tabs, /disabled=\{isTabCloseDisabled\(tab\.id\)\}/);
  assert.match(tabs, /id="mdi-tab-add"/);
  assert.match(coordinator, /tabs\.length - reservations\.size > 1/);
  assert.match(coordinator, /queue\.then\(async \(\) =>/);
  assert.match(app, /id="mdi-tab-lifecycle-state"[\s\S]*valid=\$\{tabs\.some/);
  assert.match(app, /reservedIds=\$\{\[\.\.\.closingTabs\]\.sort\(\)\.join\(","\)\}/);
  assert.match(app, /hydrated=\$\{sessionHydrated && sessionPathsValidated\}/);
  assert.match(app, /committedCloseIds = \$state\(\[\]\)/);
  assert.match(app, /committedIds=\$\{\[\.\.\.committedCloseIds\]\.sort\(\)\.join\(","\)\}/);
  assert.match(app, /import \{ tick \} from "svelte"/);
  assert.match(app, /focusRestoreGeneration/);
  assert.match(app, /async function restoreTabFocus/);
  assert.match(app, /await tick\(\)/);
  assert.match(app, /target\.focus\(\{ preventScroll: true \}\)/);
  assert.doesNotMatch(app, /id="mdi-tab-lifecycle-state"[\s\S]{0,180}role="status"/);
  assert.match(app, /id="mdi-tab-lifecycle-state"[\s\S]{0,220}role="group"[\s\S]{0,120}aria-live="off"/);
  assert.match(lifecycleE2e, /requested[\s\S]*focusRequired[\s\S]*focused[\s\S]*accepted[\s\S]*reserved[\s\S]*committed[\s\S]*error/);
  assert.match(lifecycleE2e, /Current\.HasKeyboardFocus/);
  assert.match(lifecycleE2e, /mouse-x[\s\S]*tab-delete[\s\S]*ctrl-w[\s\S]*uia-programmatic-invoke/);
  assert.match(lifecycleE2e, /Get-SelectedTabIdStrict/);
  assert.match(lifecycleE2e, /convergenceMs/);
  assert.match(lifecycleE2e, /AddSeconds\(10\)/);
  assert.match(multiSessionE2e, /\[int\]\$SessionCount = 3/);
  assert.match(multiSessionE2e, /\[int\]\$PassCount = 3/);
  assert.match(multiSessionE2e, /for \(\$sessionIndex = 1; \$sessionIndex -le \$SessionCount;/);
  assert.match(multiSessionE2e, /for \(\$passIndex = 1; \$passIndex -le \$PassCount;/);
});

test("Gallery drop과 검색 결과 drag는 현재 렌더 표면과 sourceFiles를 사용한다", async () => {
  const pane = await read("src/components/FilePane.svelte");
  assert.match(pane, /bind:this=\{dropSurfaceEl\}/);
  assert.match(pane, /const paths = sourceFiles/);
  assert.match(pane, /if \(!dropSurfaceEl\) return/);
});

test("Preview thumbnail도 앱 전역 decode semaphore를 통과한다", async () => {
  const preview = await read("src/components/PreviewPane.svelte");
  assert.match(preview, /thumbnailDecodeSemaphore\.run/);
});

test("모든 copy/move invoke는 jobId 계약을 전달한다", async () => {
  const sources = await Promise.all([
    read("src/components/FilePane.svelte"),
    read("src/components/FolderTree.svelte"),
    read("src/components/ScanView.svelte"),
  ]);
  for (const source of sources) {
    for (const match of source.matchAll(/cmd\("(?:copy_files|move_files)",\s*\{([\s\S]*?)\}\)/g)) {
      assert.match(match[1], /jobId/);
    }
  }
});

test("copy/move 진행 UI는 현재 패널에만 머물러 반대 패널 작업을 허용한다", async () => {
  const [pane, progress] = await Promise.all([
    read("src/components/FilePane.svelte"),
    read("src/components/FileOpProgress.svelte"),
  ]);
  const paneClose = pane.indexOf("</div>\n\n<!-- 전역 키보드 이벤트 수신 -->");
  const progressMount = pane.indexOf("<FileOpProgress");
  assert.ok(progressMount >= 0 && progressMount < paneClose);
  assert.match(pane, /\.file-pane \{\s*position: relative;/);
  assert.match(progress, /\.fileop-overlay \{\s*position: absolute;/);
  assert.doesNotMatch(progress, /\.fileop-overlay \{\s*position: fixed;/);
});

test("ScanView와 FolderTree는 시작한 copy/move job의 진행·취소 UI를 소유한다", async () => {
  const [scan, tree] = await Promise.all([
    read("src/components/ScanView.svelte"),
    read("src/components/FolderTree.svelte"),
  ]);
  for (const source of [scan, tree]) {
    assert.match(source, /import FileOpProgress/);
    assert.match(source, /fileOpJobId/);
    assert.match(source, /fileOpVisible/);
    assert.match(source, /<FileOpProgress/);
  }
});

test("모든 WebView 절대 경로 응답은 공통 serializer를 사용한다", async () => {
  const main = await read("src-tauri/src/main.rs");
  assert.match(main, /current_path: path_for_webview\(&entry_path\)/);
  assert.match(main, /Ok\(path_for_webview\(&target\)\)/);
  assert.match(main, /Ok\(path_for_webview\(&new_dir\)\)/);
  assert.match(main, /path: path_for_webview\(&p\)/);
  assert.match(main, /for file in &mut result\.files[\s\S]*file\.path = path_for_webview/);
  assert.match(main, /target_path: path_for_webview\(&target\)/);
  assert.match(main, /current_name: path_for_webview\(current_name\)/);
});

test("external root grant command는 WebView 경로 인수를 받지 않는다", async () => {
  const main = await read("src-tauri/src/main.rs");
  assert.match(main, /async fn grant_external_root\(app: tauri::AppHandle\)/);
  assert.doesNotMatch(main, /fn grant_external_root\([^)]*path\s*:/);
  const permission = JSON.parse(await read("src-tauri/permissions/allow-custom-commands.json"));
  assert.ok(permission.permission[0].commands.allow.includes("grant_external_root"));
  assert.ok(permission.permission[0].commands.allow.includes("revoke_external_root"));
});

test("저장된 탭 경로는 현재 session grant로 재검증한 뒤 복원한다", async () => {
  const app = await read("src/App.svelte");
  assert.match(app, /validateRestoredPath/);
  assert.match(app, /sanitizeRestoredNavigation/);
  assert.match(app, /await Promise\.all\(session\.tabs\.map/);
  assert.match(app, /sessionPathsValidated/);
  assert.match(app, /mdi-grant-revoked/);
  assert.match(app, /invalidateRevokedRoot/);
});

test("ZIP 자원 한도는 대규모 metadata 할당보다 먼저 적용되고 단일 폴더로 확정된다", async () => {
  const main = await read("src-tauri/src/main.rs");
  const countGuard = main.indexOf("archive.len() > ARCHIVE_LIMITS.max_entries");
  const metadataAllocation = main.indexOf("Vec::with_capacity(archive.len().min(ARCHIVE_LIMITS.max_entries))");
  assert.ok(countGuard >= 0 && metadataAllocation > countGuard);
  assert.match(main, /MAX_ARCHIVE_INPUT_BYTES/);
  assert.match(main, /rename\(to_long_path\(&staging\), to_long_path\(&final_root\)\)/);
});

test("10만 항목 디렉터리 조회는 blocking worker에서 실행된다", async () => {
  const main = await read("src-tauri/src/main.rs");
  assert.match(main, /async fn list_directory[\s\S]*spawn_blocking\(move \|\| list_directory_sync/);
});

test("R13 물리 USB gate는 identity race·동시 conflict·cross-volume delete failure를 보존한다", async () => {
  const rust = await read("src-tauri/src/main.rs");
  const harness = await read("scripts/test-r13-physical-gates.ps1");
  assert.match(rust, /r13_physical_external_identity_race/);
  assert.match(rust, /r13_physical_simultaneous_conflict/);
  assert.match(rust, /r13_physical_cross_volume_source_delete_failure/);
  assert.match(rust, /MDI_R13_USB_ROOT/);
  assert.match(rust, /MDI_R13_LOCAL_ROOT/);
  assert.match(rust, /R13_JSON:/);
  assert.match(rust, /fn rename_no_replace/);
  assert.match(rust, /MoveFileExW\(source_wide\.as_ptr\(\), target_wide\.as_ptr\(\), 0\)/);
  assert.match(harness, /BusType/);
  assert.match(harness, /DriveType/);
  assert.match(harness, /--features physical-tests/);
  assert.match(harness, /--test-threads=1/);
});

test("R14 tab-add setup은 App/UIA 수렴을 기다리고 독립 3×3×3 batch gate를 제공한다", async () => {
  const lifecycle = await read("scripts/test-r8-lifecycle-e2e.ps1");
  const concurrent = await read("scripts/test-r11-concurrent-e2e.ps1");
  const multiBatch = await read("scripts/test-r14-multibatch-e2e.ps1");
  assert.match(lifecycle, /function Wait-TabAddConvergence/);
  assert.match(lifecycle, /tabAddConvergence/);
  assert.match(lifecycle, /TAB_ADD_PROJECTION_CONVERGENCE_TIMEOUT/);
  assert.match(concurrent, /tabAddConvergence/);
  assert.match(multiBatch, /\[int\]\$BatchCount = 3/);
  assert.match(multiBatch, /\[int\]\$SessionCount = 3/);
  assert.match(multiBatch, /\[int\]\$PassCount = 3/);
  assert.match(multiBatch, /for \(\$batchIndex = 1; \$batchIndex -le \$BatchCount;/);
  assert.match(multiBatch, /test-r11-concurrent-e2e\.ps1/);
});

test("R14 release chain은 current worktree와 패키지·설치·정리 해시를 같은 실행에 묶는다", async () => {
  const release = await read("scripts/test-r14-release-chain.ps1");
  const smoke = await read("scripts/test-package-smoke.ps1");
  assert.match(release, /get-worktree-evidence-hash\.ps1/);
  assert.match(release, /mainRsSha256/);
  assert.match(release, /build\.ps1'\) -Type all/);
  assert.match(release, /approvalValidAtArtifactCreation/);
  assert.match(release, /package-smoke-positive/);
  assert.match(release, /package-smoke-injected-failure/);
  assert.match(smoke, /portableStarted/);
  assert.match(smoke, /installedStarted/);
  assert.match(smoke, /IsPathRooted/);
  assert.match(smoke, /registryRemoved/);
  assert.match(smoke, /installDirectoryRemoved/);
});
