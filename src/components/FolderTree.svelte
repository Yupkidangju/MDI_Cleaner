<!-- [v2.0.0] FolderTree.svelte — 좌측 폴더 트리 사이드바 -->
<script>
  import { cmd } from "../lib/tauri.js";
  import { t } from "../lib/i18n.svelte.js";

  let { onSelect, activePane } = $props();

  // 트리 데이터: 시스템 경로 + 하위 디렉토리
  let roots = $state([]);
  let expandedPaths = $state(new Set());
  let childrenMap = $state({}); // path → children[]
  let selectedPath = $state("");

  // 시스템 경로 로드
  $effect(() => {
    loadRoots();
  });

  async function loadRoots() {
    const paths = await cmd("get_system_paths");
    if (paths) {
      roots = paths;
    }
  }

  // 하위 디렉토리 로드 (비동기)
  async function loadChildren(path) {
    if (childrenMap[path]) return;
    const subs = await cmd("get_sub_directories", { path });
    childrenMap[path] = subs || [];
    // 반응성 트리거
    childrenMap = { ...childrenMap };
  }

  // 노드 클릭 → 선택 + 활성 패널에 반영
  function selectNode(path) {
    selectedPath = path;
    onSelect(path);
  }

  // 노드 확장/접기
  async function toggleExpand(path) {
    if (expandedPaths.has(path)) {
      expandedPaths.delete(path);
      expandedPaths = new Set(expandedPaths);
    } else {
      expandedPaths.add(path);
      expandedPaths = new Set(expandedPaths);
      await loadChildren(path);
    }
  }

  // 노드 클릭 핸들러 — 선택 + 확장 동시
  async function handleNodeClick(path) {
    selectNode(path);
    await toggleExpand(path);
  }
</script>

<div class="folder-tree">
  <div class="tree-header">
    <span class="tree-title">{t("file")}</span>
    <span class="tree-indicator">
      {activePane === "left" ? "◀" : "▶"}
    </span>
  </div>

  <div class="tree-list">
    {#each roots as root}
      <div class="tree-root">
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div
          class="tree-node"
          class:selected={selectedPath === root.path}
          onclick={() => handleNodeClick(root.path)}
        >
          <span class="arrow" class:open={expandedPaths.has(root.path)}>▶</span
          >
          <span class="node-icon">💻</span>
          <span class="node-label">{root.label}</span>
        </div>

        {#if expandedPaths.has(root.path) && childrenMap[root.path]}
          {#each childrenMap[root.path] as child}
            <!-- svelte-ignore a11y_click_events_have_key_events -->
            <!-- svelte-ignore a11y_no_static_element_interactions -->
            <div
              class="tree-node depth-1"
              class:selected={selectedPath === child.path}
              onclick={(e) => {
                e.stopPropagation();
                handleNodeClick(child.path);
              }}
            >
              <span class="arrow" class:open={expandedPaths.has(child.path)}
                >▶</span
              >
              <span class="node-icon">📁</span>
              <span class="node-label">{child.label}</span>
            </div>

            {#if expandedPaths.has(child.path) && childrenMap[child.path]}
              {#each childrenMap[child.path] as sub}
                <!-- svelte-ignore a11y_click_events_have_key_events -->
                <!-- svelte-ignore a11y_no_static_element_interactions -->
                <div
                  class="tree-node depth-2"
                  class:selected={selectedPath === sub.path}
                  onclick={(e) => {
                    e.stopPropagation();
                    handleNodeClick(sub.path);
                  }}
                >
                  <span class="arrow" class:open={expandedPaths.has(sub.path)}
                    >▶</span
                  >
                  <span class="node-icon">📁</span>
                  <span class="node-label">{sub.label}</span>
                </div>
              {/each}
            {/if}
          {/each}
        {/if}
      </div>
    {/each}
  </div>
</div>

<style>
  .folder-tree {
    height: 100%;
    display: flex;
    flex-direction: column;
  }
  .tree-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 6px 10px;
    border-bottom: 1px solid var(--border-subtle);
    font-size: var(--font-size-sm);
    color: var(--text-secondary);
  }
  .tree-indicator {
    color: var(--accent);
    font-size: 10px;
  }
  .tree-list {
    flex: 1;
    overflow-y: auto;
    padding: 4px 0;
  }
  .tree-node {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 3px 8px;
    cursor: pointer;
    font-size: var(--font-size);
    color: var(--text-primary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .tree-node:hover {
    background: var(--bg-hover);
  }
  .tree-node.selected {
    background: var(--bg-selected);
    color: var(--text-bright);
  }
  .tree-node.depth-1 {
    padding-left: 24px;
  }
  .tree-node.depth-2 {
    padding-left: 44px;
  }
  .arrow {
    font-size: 8px;
    color: var(--text-muted);
    width: 12px;
    text-align: center;
    transition: transform 0.15s;
    flex-shrink: 0;
  }
  .arrow.open {
    transform: rotate(90deg);
  }
  .node-icon {
    font-size: 14px;
    flex-shrink: 0;
  }
  .node-label {
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
