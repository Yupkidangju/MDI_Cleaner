<!-- [v2.0.0] TabGroup.svelte — 탭 + 듀얼 패널 영역 -->
<!-- [v2.0.0-alpha.3] 스캔 중인 패널은 FilePane 대신 ScanView를 렌더링 -->
<script>
  import FilePane from "./FilePane.svelte";
  import ScanView from "./ScanView.svelte";
  import { t } from "../lib/i18n.svelte.js";

  let {
    tabs,
    activeTabId,
    activePane,
    closingTabIds = new Set(),
    onTabSelect,
    onTabClose,
    onTabAdd,
    onPaneActivate,
    onNavigate,
    // [Phase 3A] 탭별 스캔 세션 갱신 콜백
    onUpdateScanSession = () => {},
    onCloseScan = () => {},
    // [v2.1.0-alpha.4] Phase 4A 탭·패널별 보기 설정 갱신 콜백
    onUpdatePaneViewSettings = () => {},
    // [v2.1.0-alpha.5] Phase 4B 탭·패널별 탐색 히스토리 갱신 콜백
    onUpdatePaneNavigationState = () => {},
  } = $props();

  // 현재 활성 탭 데이터
  let activeTab = $derived(
    tabs.find((tab) => tab.id === activeTabId) || tabs[0],
  );

  // 탭 제목: 경로의 마지막 폴더명
  function tabTitle(tab) {
    const p = tab.leftPath || tab.rightPath;
    if (!p) return t("newTab");
    const parts = p.replace(/\\/g, "/").split("/").filter(Boolean);
    return parts[parts.length - 1] || p;
  }

  function tabDomId(tab) {
    return `mdi-tab-${tab.id}`;
  }

  function isTabCloseDisabled(tabId) {
    return closingTabIds.has(tabId) || tabs.length - closingTabIds.size <= 1;
  }

  function handleTabKeydown(event, index) {
    let next = index;
    if (event.key === "ArrowLeft") next = (index - 1 + tabs.length) % tabs.length;
    else if (event.key === "ArrowRight") next = (index + 1) % tabs.length;
    else if (event.key === "Home") next = 0;
    else if (event.key === "End") next = tabs.length - 1;
    else if (event.key === "Delete" && tabs.length > 1 && !isTabCloseDisabled(tabs[index].id)) {
      event.preventDefault();
      onTabClose(tabs[index].id, { source: "tab-delete" });
      return;
    } else if (event.key !== "Enter" && event.key !== " ") return;
    event.preventDefault();
    onTabSelect(tabs[next].id);
    requestAnimationFrame(() => document.getElementById(tabDomId(tabs[next]))?.focus());
  }

  function resizePaneByKeyboard(event) {
    let next = splitRatio;
    if (event.key === "ArrowLeft") next -= 2;
    else if (event.key === "ArrowRight") next += 2;
    else if (event.key === "Home") next = 20;
    else if (event.key === "End") next = 80;
    else return;
    event.preventDefault();
    splitRatio = Math.max(20, Math.min(80, next));
  }

  // 패널 분할 비율
  let splitRatio = $state(50);
</script>

<div class="tab-group">
  <!-- 탭 바 -->
  <div class="tab-bar" role="tablist" aria-label={t("newTab")}>
    {#each tabs as tab, index}
      <div class="tab-item">
        <button
          id={tabDomId(tab)}
          class="tab-btn"
          class:active={tab.id === activeTabId}
          role="tab"
          aria-selected={tab.id === activeTabId}
          aria-controls="mdi-active-tabpanel"
          tabindex={tab.id === activeTabId ? 0 : -1}
          onclick={() => onTabSelect(tab.id)}
          onkeydown={(event) => handleTabKeydown(event, index)}
        >
          <span class="tab-title">{tabTitle(tab)}</span>
        </button>
        {#if tabs.length > 1}
          <button
            id={`mdi-tab-close-${tab.id}`}
            type="button"
            class="tab-close"
            aria-label={`${t("close")} ${tabTitle(tab)}`}
            aria-busy={closingTabIds.has(tab.id)}
            disabled={isTabCloseDisabled(tab.id)}
            onclick={(e) => {
              e.stopPropagation();
              onTabClose(tab.id, { source: "mouse-x" });
            }}>×</button
          >
        {/if}
      </div>
    {/each}
    <button id="mdi-tab-add" class="tab-add" onclick={onTabAdd} title={t("newTab")}>+</button>
  </div>

  <!-- 듀얼 패널 -->
  {#if activeTab}
    <div
      id="mdi-active-tabpanel"
      class="dual-pane"
      role="tabpanel"
      aria-labelledby={tabDomId(activeTab)}
    >
      <!-- 좌측 패널 -->
      <div
        id="mdi-left-pane"
        class="pane left-pane"
        class:pane-active={activePane === "left"}
        role="region"
        aria-label={t("leftPane")}
        style="width: {splitRatio}%"
        onclick={() => onPaneActivate("left")}
        onfocusin={() => onPaneActivate("left")}
        oncontextmenu={() => onPaneActivate("left")}
      >
        {#if activeTab.leftScan?.active}
          <!-- [Phase 3A] 탭·패널별 스캔 뷰 — 활성 탭의 leftScan만 렌더링 -->
          {#key `${activeTab.id}-left-${activeTab.leftScan.scanId}`}
            <ScanView
              scanSession={activeTab.leftScan}
              scanPath={activeTab.leftScan.path}
              scanId={activeTab.leftScan.scanId}
              tabId={activeTab.id}
              oppositePath={activeTab.rightPath}
              side="left"
              isActive={activePane === "left"}
              onSessionChange={(patch) => onUpdateScanSession(activeTab.id, "left", patch)}
              onClose={() => onCloseScan(activeTab.id, "left")}
            />
          {/key}
        {:else}
          {#key `${activeTab.id}-left`}
            <FilePane
              path={activeTab.leftPath}
              tabId={activeTab.id}
              side="left"
              oppositePath={activeTab.rightPath}
              isActive={activePane === "left"}
              viewSettings={activeTab.leftViewSettings}
              navigationState={activeTab.leftNavigation}
              onViewSettingsChange={(patch) =>
                onUpdatePaneViewSettings(activeTab.id, "left", patch)}
              onNavigationStateChange={(patch) =>
                onUpdatePaneNavigationState(activeTab.id, "left", patch)}
              onNavigate={(newPath) => onNavigate("left", newPath)}
            />
          {/key}
        {/if}
      </div>

      <!-- 패널 리사이저 -->
      <div
        class="pane-resizer"
        role="separator"
        aria-orientation="vertical"
        aria-valuemin="20"
        aria-valuemax="80"
        aria-valuenow={Math.round(splitRatio)}
        tabindex="0"
        onkeydown={resizePaneByKeyboard}
        onmousedown={(e) => {
          const container = e.currentTarget.parentElement;
          const startX = e.clientX;
          const startRatio = splitRatio;
          const onMove = (ev) => {
            const dx = ev.clientX - startX;
            const containerW = container.offsetWidth;
            splitRatio = Math.max(
              20,
              Math.min(80, startRatio + (dx / containerW) * 100),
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

      <!-- 우측 패널 -->
      <div
        id="mdi-right-pane"
        class="pane right-pane"
        class:pane-active={activePane === "right"}
        role="region"
        aria-label={t("rightPane")}
        style="width: {100 - splitRatio}%"
        onclick={() => onPaneActivate("right")}
        onfocusin={() => onPaneActivate("right")}
        oncontextmenu={() => onPaneActivate("right")}
      >
        {#if activeTab.rightScan?.active}
          <!-- [Phase 3A] 탭·패널별 스캔 뷰 — 활성 탭의 rightScan만 렌더링 -->
          {#key `${activeTab.id}-right-${activeTab.rightScan.scanId}`}
            <ScanView
              scanSession={activeTab.rightScan}
              scanPath={activeTab.rightScan.path}
              scanId={activeTab.rightScan.scanId}
              tabId={activeTab.id}
              oppositePath={activeTab.leftPath}
              side="right"
              isActive={activePane === "right"}
              onSessionChange={(patch) => onUpdateScanSession(activeTab.id, "right", patch)}
              onClose={() => onCloseScan(activeTab.id, "right")}
            />
          {/key}
        {:else}
          {#key `${activeTab.id}-right`}
            <FilePane
              path={activeTab.rightPath}
              tabId={activeTab.id}
              side="right"
              oppositePath={activeTab.leftPath}
              isActive={activePane === "right"}
              viewSettings={activeTab.rightViewSettings}
              navigationState={activeTab.rightNavigation}
              onViewSettingsChange={(patch) =>
                onUpdatePaneViewSettings(activeTab.id, "right", patch)}
              onNavigationStateChange={(patch) =>
                onUpdatePaneNavigationState(activeTab.id, "right", patch)}
              onNavigate={(newPath) => onNavigate("right", newPath)}
            />
          {/key}
        {/if}
      </div>
    </div>
  {/if}
</div>

<style>
  .tab-group {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }
  .tab-bar {
    height: var(--tab-h);
    display: flex;
    align-items: stretch;
    background: var(--bg-base);
    border-bottom: 1px solid var(--border-subtle);
    flex-shrink: 0;
    overflow-x: auto;
  }
  .tab-btn {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0 12px;
    background: var(--bg-surface);
    border: none;
    border-right: 1px solid var(--border-subtle);
    color: var(--text-secondary);
    font-size: var(--font-size-sm);
    cursor: pointer;
    flex-shrink: 0;
    border-radius: 0;
  }
  .tab-item {
    display: flex;
    flex-shrink: 0;
    border-right: 1px solid var(--border-subtle);
  }
  .tab-btn.active {
    background: var(--bg-elevated);
    color: var(--text-bright);
    border-bottom: 2px solid var(--accent);
  }
  .tab-btn:hover {
    background: var(--bg-hover);
  }
  .tab-close {
    border: none;
    background: var(--bg-surface);
    font-size: 14px;
    color: var(--text-muted);
    line-height: 1;
  }
  .tab-close:hover {
    color: var(--error);
  }
  .tab-close:disabled {
    color: var(--text-muted);
    cursor: default;
    opacity: 0.55;
  }
  .tab-add {
    padding: 0 10px;
    background: none;
    border: none;
    color: var(--text-muted);
    font-size: 16px;
    cursor: pointer;
    border-radius: 0;
  }
  .tab-add:hover {
    color: var(--text-primary);
    background: var(--bg-hover);
  }

  .dual-pane {
    flex: 1;
    display: flex;
    overflow: hidden;
  }
  .pane {
    position: relative;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    min-width: 0;
    border: 1px solid transparent;
    transition: border-color 0.1s;
  }
  .pane-active {
    border-color: var(--accent);
  }
  .pane-resizer {
    width: 4px;
    cursor: col-resize;
    background: var(--border-subtle);
    flex-shrink: 0;
  }
  .pane-resizer:hover {
    background: var(--accent);
  }
</style>
