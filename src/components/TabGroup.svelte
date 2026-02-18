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
    onTabSelect,
    onTabClose,
    onTabAdd,
    onPaneActivate,
    onNavigate,
    // [v2.0.0-alpha.3] 스캔 뷰 상태 — App.svelte에서 전달
    scanSide = null, // null | "left" | "right"
    scanPath = "", // 스캔 대상 경로
    oppositePath = "", // 반대쪽 패널 경로 (복사/이동 대상)
    onCloseScan = () => {},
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

  // 패널 분할 비율
  let splitRatio = $state(50);
</script>

<div class="tab-group">
  <!-- 탭 바 -->
  <div class="tab-bar">
    {#each tabs as tab}
      <button
        class="tab-btn"
        class:active={tab.id === activeTabId}
        onclick={() => onTabSelect(tab.id)}
      >
        <span class="tab-title">{tabTitle(tab)}</span>
        {#if tabs.length > 1}
          <span
            class="tab-close"
            onclick={(e) => {
              e.stopPropagation();
              onTabClose(tab.id);
            }}>×</span
          >
        {/if}
      </button>
    {/each}
    <button class="tab-add" onclick={onTabAdd} title={t("newTab")}>+</button>
  </div>

  <!-- 듀얼 패널 -->
  {#if activeTab}
    <div class="dual-pane">
      <!-- 좌측 패널 -->
      <div
        class="pane left-pane"
        class:pane-active={activePane === "left"}
        style="width: {splitRatio}%"
        onclick={() => onPaneActivate("left")}
      >
        {#if scanSide === "left"}
          <!-- [v2.0.0-alpha.3] 스캔 뷰 — 패널 내 렌더링 -->
          <ScanView
            {scanPath}
            {oppositePath}
            side="left"
            onClose={onCloseScan}
          />
        {:else}
          <FilePane
            path={activeTab.leftPath}
            side="left"
            isActive={activePane === "left"}
            onNavigate={(newPath) => onNavigate("left", newPath)}
          />
        {/if}
      </div>

      <!-- 패널 리사이저 -->
      <div
        class="pane-resizer"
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
        class="pane right-pane"
        class:pane-active={activePane === "right"}
        style="width: {100 - splitRatio}%"
        onclick={() => onPaneActivate("right")}
      >
        {#if scanSide === "right"}
          <!-- [v2.0.0-alpha.3] 스캔 뷰 — 패널 내 렌더링 -->
          <ScanView
            {scanPath}
            {oppositePath}
            side="right"
            onClose={onCloseScan}
          />
        {:else}
          <FilePane
            path={activeTab.rightPath}
            side="right"
            isActive={activePane === "right"}
            onNavigate={(newPath) => onNavigate("right", newPath)}
          />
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
  .tab-btn.active {
    background: var(--bg-elevated);
    color: var(--text-bright);
    border-bottom: 2px solid var(--accent);
  }
  .tab-btn:hover {
    background: var(--bg-hover);
  }
  .tab-close {
    font-size: 14px;
    color: var(--text-muted);
    line-height: 1;
  }
  .tab-close:hover {
    color: var(--error);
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
