<!-- [v2.0.0] App.svelte — 루트 레이아웃 (Commander 스타일 듀얼 패널) -->
<script>
  import { paneJobRegistry } from "./lib/pane-job-registry.js";
  import { tick } from "svelte";
  import "./global.css";
  import MenuBar from "./components/MenuBar.svelte";
  import Ribbon from "./components/Ribbon.svelte";
  import FolderTree from "./components/FolderTree.svelte";
  import TabGroup from "./components/TabGroup.svelte";
  import StatusBar from "./components/StatusBar.svelte";
  import ToastContainer from "./components/ToastContainer.svelte";
  import ContextMenu from "./components/ContextMenu.svelte";
  import ConflictDialog from "./components/ConflictDialog.svelte";
  import { t } from "./lib/i18n.svelte.js";
  import { cmd } from "./lib/tauri.js";
  import { resolveAppShortcut } from "./lib/shortcut-policy.js";
  import { cancelTabJobsAndWait } from "./lib/pane-job-events.js";
  import { createTabCloseCoordinator } from "./lib/tab-close-coordinator.js";
  import {
    isEditableShortcutTarget,
    isModalShortcutSuspended,
  } from "./lib/command-router.js";

  // [v2.0.0] 전역 앱 상태 — Svelte 5 Runes
  // 활성 패널: 트리 클릭 시 어느 패널에 반영할지 결정
  let activePane = $state("left");
  let closingTabs = $state(new Set());
  let committedCloseIds = $state([]);
  let focusRestoreGeneration = 0;
  let focusRestore = $state({ source: "", targetId: "", restored: false, generation: 0 });

  const PHASE4B_SESSION_KEY = "mdi_cleaner_phase4b_session_v1";

  // [v2.1.0-alpha.4] Phase 4A 탭·패널별 보기 설정 기본값
  // Windows 파일 탐색기 UX를 선별 이식하되, 전역 상태 오염을 막기 위해
  // 각 탭의 좌/우 패널이 독립적인 PaneViewSettings를 가진다.
  function createPaneViewSettings() {
    return {
      mode: "details", // 'details' | 'list' | 'icons'
      showHidden: false,
      showExtensions: true,
      showItemCheckboxes: false,
      showPreview: false,
    };
  }

  // [v2.1.0-alpha.5] Phase 4B 탭·패널별 탐색 히스토리 기본값
  // 뒤로/앞으로 스택은 전역이 아니라 각 탭의 좌/우 패널에 격리한다.
  function createPaneNavigationState() {
    return {
      back: [],
      forward: [],
    };
  }

  function normalizePaneViewSettings(raw) {
    const base = createPaneViewSettings();
    return {
      ...base,
      ...(raw || {}),
      mode: ["details", "list", "icons"].includes(raw?.mode) ? raw.mode : base.mode,
      showHidden: Boolean(raw?.showHidden),
      showExtensions: raw?.showExtensions !== false,
      showItemCheckboxes: Boolean(raw?.showItemCheckboxes),
      showPreview: Boolean(raw?.showPreview),
    };
  }

  function normalizePaneNavigationState(raw) {
    return {
      back: Array.isArray(raw?.back) ? raw.back.filter(Boolean) : [],
      forward: Array.isArray(raw?.forward) ? raw.forward.filter(Boolean) : [],
    };
  }

  // [Phase 3A] 탭별·패널별 유사도 분석 세션 기본값
  function createScanSession() {
    return {
      active: false,
      path: "",
      scanId: "",
      files: [],
      selectedIds: [],
      collapsedGroups: [],
      searchQuery: "",
      sortMode: "score",
      filterExt: "all",
      filterSize: "all",
      stats: { scanned: 0, groups: 0 },
      isScanning: false,
      scanPercent: 0,
      scanPhase: "",
      scanInfo: "",
      scanTotal: 0,
      scanDone: 0,
      scanSpeed: 0,
      scanElapsed: 0,
      scanStartTime: 0,
      scanAttempted: false,
    };
  }

  function createTab(id) {
    return {
      id,
      leftPath: "",
      rightPath: "",
      leftView: "files", // 'files' | 'grouping'
      rightView: "files",
      leftFiles: [],
      rightFiles: [],
      leftSelected: new Set(),
      rightSelected: new Set(),
      leftScan: createScanSession(),
      rightScan: createScanSession(),
      leftViewSettings: createPaneViewSettings(),
      rightViewSettings: createPaneViewSettings(),
      leftNavigation: createPaneNavigationState(),
      rightNavigation: createPaneNavigationState(),
    };
  }

  function restoreTab(raw, fallbackId) {
    const tab = createTab(raw?.id || fallbackId);
    return {
      ...tab,
      leftPath: raw?.leftPath || "",
      rightPath: raw?.rightPath || "",
      leftView: raw?.leftView || "files",
      rightView: raw?.rightView || "files",
      leftViewSettings: normalizePaneViewSettings(raw?.leftViewSettings),
      rightViewSettings: normalizePaneViewSettings(raw?.rightViewSettings),
      leftNavigation: normalizePaneNavigationState(raw?.leftNavigation),
      rightNavigation: normalizePaneNavigationState(raw?.rightNavigation),
    };
  }

  function serializeTab(tab) {
    return {
      id: tab.id,
      leftPath: tab.leftPath || "",
      rightPath: tab.rightPath || "",
      leftView: tab.leftView || "files",
      rightView: tab.rightView || "files",
      leftViewSettings: normalizePaneViewSettings(tab.leftViewSettings),
      rightViewSettings: normalizePaneViewSettings(tab.rightViewSettings),
      leftNavigation: normalizePaneNavigationState(tab.leftNavigation),
      rightNavigation: normalizePaneNavigationState(tab.rightNavigation),
    };
  }

  function loadPhase4BSession() {
    try {
      const raw = JSON.parse(localStorage.getItem(PHASE4B_SESSION_KEY) || "{}");
      const restoredTabs = Array.isArray(raw.tabs) && raw.tabs.length
        ? raw.tabs.map((tab, idx) => restoreTab(tab, `tab-${idx + 1}`))
        : [createTab("tab-1")];
      const activeId = restoredTabs.some((tab) => tab.id === raw.activeTabId)
        ? raw.activeTabId
        : restoredTabs[0].id;
      return {
        tabs: restoredTabs,
        activeTabId: activeId,
        activePane: raw.activePane === "right" ? "right" : "left",
        treeWidth: Number.isFinite(raw.treeWidth) ? raw.treeWidth : 220,
      };
    } catch {
      return { tabs: [createTab("tab-1")], activeTabId: "tab-1", activePane: "left", treeWidth: 220 };
    }
  }

  // 탭 목록: 각 탭은 독립적인 좌/우 패널 경로와 유사도 분석 세션을 가짐
  let tabs = $state([createTab("tab-1")]);
  let activeTabId = $state("tab-1");
  let sessionHydrated = $state(false);
  let sessionHydrationStarted = false;
  let sessionPathsValidated = $state(false);

  // 현재 활성 탭 데이터
  let activeTab = $derived(tabs.find((t) => t.id === activeTabId) || tabs[0]);

  // 트리에서 폴더를 선택했을 때 활성 패널에 반영
  // [v2.0.0] 불변 업데이트: $derived → bind: 체인의 반응성 보장
  function onTreeSelect(newPath) {
    tabs = tabs.map((tab) => {
      if (tab.id !== activeTabId) return tab;
      if (activePane === "left") {
        return { ...tab, leftPath: newPath };
      } else {
        return { ...tab, rightPath: newPath };
      }
    });
  }

  // 패널 클릭 시 활성 패널 변경
  function onPaneActivate(side) {
    activePane = side;
  }

  function pathIsInsideRoot(path, root) {
    if (!path || !root) return false;
    const candidate = path.replace(/\//g, "\\").replace(/\\+$/, "").toLowerCase();
    const base = root.replace(/\//g, "\\").replace(/\\+$/, "").toLowerCase();
    return candidate === base || candidate.startsWith(`${base}\\`);
  }

  function invalidateRevokedRoot(root) {
    tabs = tabs.map((tab) => {
      const sanitizeNavigation = (navigation) => {
        const normalized = normalizePaneNavigationState(navigation);
        return {
          back: normalized.back.filter((path) => !pathIsInsideRoot(path, root)),
          forward: normalized.forward.filter((path) => !pathIsInsideRoot(path, root)),
        };
      };
      return {
        ...tab,
        leftPath: pathIsInsideRoot(tab.leftPath, root) ? "" : tab.leftPath,
        rightPath: pathIsInsideRoot(tab.rightPath, root) ? "" : tab.rightPath,
        leftNavigation: sanitizeNavigation(tab.leftNavigation),
        rightNavigation: sanitizeNavigation(tab.rightNavigation),
      };
    });
  }

  $effect(() => {
    const onGrantRevoked = (event) => invalidateRevokedRoot(event.detail?.root || "");
    window.addEventListener("mdi-grant-revoked", onGrantRevoked);
    return () => window.removeEventListener("mdi-grant-revoked", onGrantRevoked);
  });

  // 새 탭 추가
  function addTab() {
    const id = "tab-" + Date.now();
    tabs = [...tabs, createTab(id)];
    activeTabId = id;
  }

  async function restoreTabFocus(tabId, source) {
    const generation = ++focusRestoreGeneration;
    focusRestore = { source, targetId: tabId, restored: false, generation };
    await tick();
    for (let attempt = 0; attempt < 20; attempt += 1) {
      if (generation !== focusRestoreGeneration) return;
      const target = document.getElementById(`mdi-tab-${tabId}`);
      if (target) {
        target.focus({ preventScroll: true });
        await new Promise((resolve) => requestAnimationFrame(resolve));
        if (document.activeElement === target) {
          focusRestore = { source, targetId: tabId, restored: true, generation };
          return;
        }
      } else {
        await new Promise((resolve) => requestAnimationFrame(resolve));
      }
    }
  }

  const tabCloseCoordinator = createTabCloseCoordinator({
    readTabs: () => tabs,
    readActiveTabId: () => activeTabId,
    runTransaction: async (tabId) => {
      await cancelTabJobsAndWait(tabId);
      window.dispatchEvent(new CustomEvent("mdi-tab-closing", { detail: { tabId } }));
    },
    commitClose: ({ tabId, remainingTabs, nextActiveTabId, context }) => {
      tabs = remainingTabs;
      activeTabId = nextActiveTabId;
      paneJobRegistry.releaseTabClose(tabId);
      committedCloseIds = [...committedCloseIds.filter((id) => id !== tabId), tabId].slice(-32);
      void restoreTabFocus(nextActiveTabId, context?.source || "programmatic");
    },
    onReservationsChanged: (reserved) => {
      for (const tabId of closingTabs) {
        if (!reserved.has(tabId)) paneJobRegistry.releaseTabClose(tabId);
      }
      for (const tabId of reserved) paneJobRegistry.blockTabAdmission(tabId);
      closingTabs = reserved;
    },
    onError: (error) => {
      window.__mdi_toast?.(t("tabCloseJobFailed", { msg: String(error) }), "error", 5000);
    },
  });

  // 모든 입력 경로는 동기 예약과 전역 FIFO를 제공하는 coordinator 하나만 통과한다.
  function closeTab(id, context = { source: "programmatic" }) {
    return tabCloseCoordinator.requestClose(id, context);
  }

  function cycleTab(delta) {
    if (tabs.length < 2) return;
    const current = Math.max(0, tabs.findIndex((tab) => tab.id === activeTabId));
    const next = (current + delta + tabs.length) % tabs.length;
    activeTabId = tabs[next].id;
  }

  function handleAppKeydown(event) {
    if (isEditableShortcutTarget(event.target) || isModalShortcutSuspended()) return;
    const shortcut = resolveAppShortcut(event);
    if (!shortcut) return;
    event.preventDefault();
    if (shortcut === "new-tab") addTab();
    else if (shortcut === "close-tab") closeTab(activeTabId, { source: "ctrl-w" });
    else if (shortcut === "next-tab") cycleTab(1);
    else if (shortcut === "previous-tab") cycleTab(-1);
  }

  // [v2.0.0] 패널 내부 네비게이션 콜백 (폴더 더블클릭, 주소바 이동, 뒤로/앞으로)
  function onNavigate(side, newPath) {
    tabs = tabs.map((tab) => {
      if (tab.id !== activeTabId) return tab;
      if (side === "left") {
        return { ...tab, leftPath: newPath };
      } else {
        return { ...tab, rightPath: newPath };
      }
    });
  }

  // 리본 리사이저용 트리 너비
  let treeWidth = $state(220);

  function resizeTreeByKeyboard(event) {
    let next = treeWidth;
    if (event.key === "ArrowLeft") next -= 10;
    else if (event.key === "ArrowRight") next += 10;
    else if (event.key === "Home") next = 150;
    else if (event.key === "End") next = 400;
    else return;
    event.preventDefault();
    treeWidth = Math.max(150, Math.min(400, next));
  }

  // [v2.1.0-alpha.5] Phase 4B 앱 세션 복원
  // 탭 경로, 패널별 보기 설정, 패널별 뒤로/앞으로 스택, 활성 탭/패널을 복원한다.
  async function validateRestoredPath(path) {
    if (!path) return "";
    try {
      const result = await cmd("validate_path", { path });
      return result?.exists && result?.isDir ? result.path || path : "";
    } catch {
      return "";
    }
  }

  async function sanitizeRestoredNavigation(navigation) {
    const normalized = normalizePaneNavigationState(navigation);
    const [back, forward] = await Promise.all([
      Promise.all(normalized.back.map(validateRestoredPath)),
      Promise.all(normalized.forward.map(validateRestoredPath)),
    ]);
    return {
      back: back.filter(Boolean),
      forward: forward.filter(Boolean),
    };
  }

  async function hydratePhase4BSession() {
    const session = loadPhase4BSession();
    const validatedTabs = await Promise.all(session.tabs.map(async (tab) => ({
      ...tab,
      leftPath: await validateRestoredPath(tab.leftPath),
      rightPath: await validateRestoredPath(tab.rightPath),
      leftNavigation: await sanitizeRestoredNavigation(tab.leftNavigation),
      rightNavigation: await sanitizeRestoredNavigation(tab.rightNavigation),
    })));
    tabs = validatedTabs;
    activeTabId = session.activeTabId;
    activePane = session.activePane;
    treeWidth = Math.max(150, Math.min(400, session.treeWidth));
    sessionPathsValidated = true;
    sessionHydrated = true;
  }

  $effect(() => {
    if (sessionHydrationStarted) return;
    sessionHydrationStarted = true;
    void hydratePhase4BSession();
  });

  $effect(() => {
    if (!sessionHydrated || !sessionPathsValidated) return;
    localStorage.setItem(
      PHASE4B_SESSION_KEY,
      JSON.stringify({
        tabs: tabs.map(serializeTab),
        activeTabId,
        activePane,
        treeWidth,
        savedAt: new Date().toISOString(),
      }),
    );
  });

  // [Phase 3A] 탭별·패널별 스캔 세션 갱신
  function scanKey(side) {
    return side === "left" ? "leftScan" : "rightScan";
  }

  function updateScanSession(tabId, side, patch) {
    const key = scanKey(side);
    tabs = tabs.map((tab) => {
      if (tab.id !== tabId) return tab;
      const current = tab[key] || createScanSession();
      return { ...tab, [key]: { ...current, ...patch } };
    });
  }

  function viewSettingsKey(side) {
    return side === "left" ? "leftViewSettings" : "rightViewSettings";
  }

  function navigationKey(side) {
    return side === "left" ? "leftNavigation" : "rightNavigation";
  }

  // [v2.1.0-alpha.5] Phase 4B 탐색 히스토리 갱신
  function updatePaneNavigationState(tabId, side, patch) {
    const key = navigationKey(side);
    tabs = tabs.map((tab) => {
      if (tab.id !== tabId) return tab;
      const current = normalizePaneNavigationState(tab[key]);
      return { ...tab, [key]: normalizePaneNavigationState({ ...current, ...patch }) };
    });
  }

  // [v2.1.0-alpha.4] Phase 4A 보기 설정 갱신
  // 리본과 패널에서 들어오는 변경은 항상 tabId + side 범위로만 반영한다.
  function updatePaneViewSettings(tabId, side, patch) {
    const key = viewSettingsKey(side);
    tabs = tabs.map((tab) => {
      if (tab.id !== tabId) return tab;
      const current = tab[key] || createPaneViewSettings();
      return { ...tab, [key]: { ...current, ...patch } };
    });
  }

  // [Phase 3A] 스캔 시작
  // 1순위: 컨텍스트 메뉴에서 targetPath가 명시된 경우
  // 2순위: 활성 패널의 현재 경로
  function startScan(targetPath, targetSide, targetTabId) {
    const tabId = targetTabId || activeTabId;
    const tab = tabs.find((t) => t.id === tabId) || activeTab;
    const side = targetSide || activePane;
    const p = targetPath || (side === "left" ? tab.leftPath : tab.rightPath);

    if (!p) {
      window.__mdi_toast?.(t("selectFolder"), "warn", 2000);
      return;
    }

    updateScanSession(tabId, side, {
      ...createScanSession(),
      active: true,
      path: p,
      scanId: `${tabId}-${side}-${Date.now()}`,
    });
  }

  // 스캔 뷰 닫기 — 지정 탭·패널만 파일 뷰로 복귀
  function closeScan(tabId = activeTabId, side = activePane) {
    updateScanSession(tabId, side, {
      active: false,
      isScanning: false,
      scanPhase: "",
      scanInfo: "",
    });
  }

  // 전역 등록 — Ribbon에서 호출 가능
  $effect(() => {
    window.__mdi_startScan = startScan;
  });
</script>

<svelte:window onkeydown={handleAppKeydown} />

<div class="app-shell">
  <!-- 메뉴바 -->
  <MenuBar />

  <!-- 리본 -->
  <Ribbon
    {activePane}
    {activeTab}
    onUpdatePaneViewSettings={updatePaneViewSettings}
  />

  <!-- 메인 영역: 트리 + 듀얼 패널 -->
  <div class="main-area">
    <!-- 좌측 트리 사이드바 -->
    <div class="tree-sidebar" style="width: {treeWidth}px">
      <FolderTree onSelect={onTreeSelect} {activePane} />
    </div>

    <!-- 리사이저 -->
    <div
      class="tree-resizer"
      role="separator"
      aria-orientation="vertical"
      aria-valuemin="150"
      aria-valuemax="400"
      aria-valuenow={Math.round(treeWidth)}
      tabindex="0"
      onkeydown={resizeTreeByKeyboard}
      onmousedown={(e) => {
        const startX = e.clientX;
        const startW = treeWidth;
        const onMove = (ev) => {
          treeWidth = Math.max(
            150,
            Math.min(400, startW + ev.clientX - startX),
          );
        };
        const onUp = () => {
          window.removeEventListener("mousemove", onMove);
          window.removeEventListener("mouseup", onUp);
        };
        window.addEventListener("mousemove", onMove);
        window.addEventListener("mouseup", onUp);
      }}
    ></div>

    <!-- 우측 탭 + 듀얼 패널 영역 -->
    <div class="content-area">
      <TabGroup
        {tabs}
        {activeTabId}
        {activePane}
        closingTabIds={closingTabs}
        onTabSelect={(id) => (activeTabId = id)}
        onTabClose={closeTab}
        onTabAdd={addTab}
        {onPaneActivate}
        {onNavigate}
        onUpdateScanSession={updateScanSession}
        onCloseScan={closeScan}
        onUpdatePaneViewSettings={updatePaneViewSettings}
        onUpdatePaneNavigationState={updatePaneNavigationState}
      />
    </div>
  </div>

  <!-- 상태바 -->
  <StatusBar {activeTab} {activePane} />
  <span
    id="mdi-tab-lifecycle-state"
    class="sr-only"
    role="group"
    aria-live="off"
    aria-label={`count=${tabs.length};tabIds=${tabs.map((tab) => tab.id).sort().join(",")};active=${activeTabId};valid=${tabs.some((tab) => tab.id === activeTabId)};reserved=${closingTabs.size};reservedIds=${[...closingTabs].sort().join(",")};committedIds=${[...committedCloseIds].sort().join(",")};focusSource=${focusRestore.source};focusTarget=${focusRestore.targetId};focusRestored=${focusRestore.restored};focusGeneration=${focusRestore.generation};hydrated=${sessionHydrated && sessionPathsValidated}`}
  >tab lifecycle</span>

  <!-- 글로벌 오버레이 컴포넌트 -->
  <ToastContainer />
  <ContextMenu />
  <ConflictDialog />
</div>

<style>
  /* [v2.0.0] 앱 셸 레이아웃 — 명도대비 5:4:1 */
  .app-shell {
    display: flex;
    flex-direction: column;
    height: 100vh;
    overflow: hidden;
  }

  .main-area {
    flex: 1;
    display: flex;
    overflow: hidden;
    border-top: 1px solid var(--border-subtle);
  }

  .tree-sidebar {
    flex-shrink: 0;
    overflow-y: auto;
    overflow-x: hidden;
    background: var(--bg-surface);
    border-right: 1px solid var(--border-subtle);
  }

  .tree-resizer {
    width: 4px;
    cursor: col-resize;
    background: transparent;
    flex-shrink: 0;
  }
  .tree-resizer:hover {
    background: var(--accent-dim);
  }

  .content-area {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    min-width: 0;
  }

  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    padding: 0;
    margin: -1px;
    overflow: hidden;
    clip: rect(0, 0, 0, 0);
    white-space: nowrap;
    border: 0;
  }
</style>
