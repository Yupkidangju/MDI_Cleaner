<!-- [v2.0.0] FolderTree.svelte — 좌측 폴더 트리 사이드바 (컨텍스트 메뉴 + 자동 갱신) -->
<script>
  import { cmd } from "../lib/tauri.js";
  import { t } from "../lib/i18n.svelte.js";
  import { onMount } from "svelte";
  import PropertiesDialog from "./PropertiesDialog.svelte";

  let { onSelect, activePane } = $props();

  // 트리 데이터: 시스템 경로 + 하위 디렉토리
  let roots = $state([]);
  let expandedPaths = $state(new Set());
  let childrenMap = $state({}); // path → children[]
  let selectedPath = $state("");

  // 속성 다이얼로그 상태
  let treePropsDlg = $state({ visible: false, path: "" });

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

  // [v2.0.0] 특정 경로의 하위 디렉토리 캐시를 무효화하고 다시 로드
  async function refreshChildren(path) {
    delete childrenMap[path];
    childrenMap = { ...childrenMap };
    if (expandedPaths.has(path)) {
      await loadChildren(path);
    }
  }

  // [v2.0.0] FilePane에서 파일 작업 후 발행하는 이벤트 수신
  // 변경된 폴더와 상위 폴더의 캐시를 갱신
  onMount(() => {
    function onTreeRefresh(e) {
      const changedPath = e.detail?.path;
      if (!changedPath) return;
      // 해당 폴더 캐시 무효화
      refreshChildren(changedPath);
      // 부모 폴더도 갱신 (폴더 생성/삭제/이름변경이 부모에 반영되어야 함)
      const sep = changedPath.includes("/") ? "/" : "\\";
      const parts = changedPath.split(sep);
      if (parts.length > 1) {
        parts.pop();
        const parentPath = parts.join(sep);
        refreshChildren(parentPath);
      }
    }

    window.addEventListener("mdi-tree-refresh", onTreeRefresh);
    return () => window.removeEventListener("mdi-tree-refresh", onTreeRefresh);
  });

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

  // ─── [v2.0.0] 트리 노드 우클릭 컨텍스트 메뉴 ──────────
  // Windows 탐색기와 유사하게 복사/붙여넣기/삭제/새 폴더 제공
  function handleTreeContextMenu(e, nodePath) {
    e.preventDefault();
    e.stopPropagation();

    // 먼저 해당 노드를 선택
    selectedPath = nodePath;
    onSelect(nodePath);

    const menuItems = [
      {
        icon: "📋",
        label: "이 폴더 경로 복사",
        shortcut: "",
        action: () => {
          // 폴더 경로를 클립보드에 등록
          window.__mdi_clipboard = { paths: [nodePath], mode: "copy" };
          window.__mdi_toast?.(`📋 폴더 경로 복사됨`, "info", 2000);
        },
      },
      {
        icon: "📋",
        label: "여기에 붙여넣기",
        shortcut: "Ctrl+V",
        action: async () => {
          const cb = window.__mdi_clipboard;
          if (!cb || !cb.paths.length) {
            window.__mdi_toast?.("클립보드가 비어 있습니다", "warn", 2000);
            return;
          }
          try {
            let result;
            if (cb.mode === "cut") {
              result = await cmd("move_files", {
                sources: cb.paths,
                destDir: nodePath,
                onConflict: "auto_rename",
              });
              window.__mdi_clipboard = { paths: [], mode: "" };
            } else {
              result = await cmd("copy_files", {
                sources: cb.paths,
                destDir: nodePath,
                onConflict: "auto_rename",
              });
            }
            if (result.success > 0) {
              window.__mdi_toast?.(
                `✅ ${result.success}개 ${cb.mode === "cut" ? "이동" : "복사"} 완료`,
                "success",
                3000,
              );
            }
            if (result.errors.length) {
              for (const err of result.errors)
                window.__mdi_toast?.(err, "error", 5000);
            }
            // 트리 갱신
            refreshChildren(nodePath);
            // 파일 패널도 갱신
            window.dispatchEvent(
              new CustomEvent("mdi-tree-refresh", {
                detail: { path: nodePath },
              }),
            );
          } catch (err) {
            window.__mdi_toast?.(`⚠️ 붙여넣기 실패: ${err}`, "error", 5000);
          }
        },
      },
      { separator: true },
      {
        icon: "📁",
        label: "새 폴더",
        shortcut: "",
        action: async () => {
          try {
            await cmd("create_directory", {
              parentPath: nodePath,
              name: "새 폴더",
            });
            window.__mdi_toast?.("📁 새 폴더 생성 완료", "success", 2000);
            refreshChildren(nodePath);
          } catch (err) {
            window.__mdi_toast?.(`${err}`, "error", 4000);
          }
        },
      },
      {
        icon: "🗑",
        label: "삭제",
        shortcut: "",
        action: async () => {
          try {
            await cmd("delete_items", { paths: [nodePath] });
            window.__mdi_toast?.("🗑 삭제 완료 (휴지통)", "success", 2000);
            // 부모 갱신
            const sep = nodePath.includes("/") ? "/" : "\\";
            const parts = nodePath.split(sep);
            parts.pop();
            const parentPath = parts.join(sep);
            refreshChildren(parentPath);
          } catch (err) {
            window.__mdi_toast?.(`⚠️ 삭제 실패: ${err}`, "error", 5000);
          }
        },
      },
      { separator: true },
      {
        icon: "🔄",
        label: "새로고침",
        shortcut: "",
        action: () => refreshChildren(nodePath),
      },
      { separator: true },
      {
        icon: "📊",
        label: "유사도 스캔",
        shortcut: "",
        action: () => {
          // [v2.0.0-alpha.3] 우클릭한 폴더 경로로 스캔 시작 (활성 패널에서 열림)
          window.__mdi_startScan?.(nodePath);
        },
      },
      { separator: true },
      {
        icon: "📊",
        label: "속성",
        shortcut: "",
        action: () => {
          treePropsDlg = { visible: true, path: nodePath };
        },
      },
    ];

    window.__mdi_ctxmenu?.(e, menuItems);
  }

  // ─── [v2.0.0-alpha.3] 트리 노드 커스텀 드래그 & 드롭 ────────
  // Tauri WebView2에서 HTML5 DnD drop 이벤트 미발생 → 커스텀 이벤트 기반
  let treeDropTarget = $state("");

  // 트리 노드 호버 감지 (드래그 중일 때만)
  function onNodeMouseEnter(nodePath) {
    if (!window.__mdi_dragging) return;
    treeDropTarget = nodePath;
  }
  function onNodeMouseLeave(nodePath) {
    if (treeDropTarget === nodePath) {
      treeDropTarget = "";
    }
  }

  // 드래그 시작/종료 이벤트 수신
  $effect(() => {
    function onDragEnd() {
      treeDropTarget = "";
    }
    window.addEventListener("mdi-drag-end", onDragEnd);
    return () => window.removeEventListener("mdi-drag-end", onDragEnd);
  });

  // 드롭 이벤트 수신 — 트리 노드 위에 드롭되면 해당 폴더로 복사/이동
  $effect(() => {
    async function onDragDrop(e) {
      const detail = e.detail;
      if (!detail || !window.__mdi_dragging) return;
      if (!treeDropTarget) return; // 트리 노드 위가 아니면 무시

      const { sourcePaths, sourceDir } = window.__mdi_dragging;
      if (!sourcePaths?.length) return;
      // 같은 폴더로 드롭 방지
      if (sourceDir === treeDropTarget) return;

      const nodePath = treeDropTarget;
      treeDropTarget = "";

      try {
        const isMove = !detail.ctrlKey;
        if (isMove) {
          await cmd("move_files", {
            sources: sourcePaths,
            destDir: nodePath,
            onConflict: "ask",
          });
          window.__mdi_toast?.(
            `📦 ${sourcePaths.length}개 이동 완료 → ${nodePath.split("\\").pop()}`,
            "success",
            3000,
          );
        } else {
          await cmd("copy_files", {
            sources: sourcePaths,
            destDir: nodePath,
            onConflict: "ask",
          });
          window.__mdi_toast?.(
            `📋 ${sourcePaths.length}개 복사 완료 → ${nodePath.split("\\").pop()}`,
            "success",
            3000,
          );
        }

        // 양쪽 패널 새로고침
        refreshChildren(nodePath);
        window.dispatchEvent(
          new CustomEvent("mdi-pane-refresh", {
            detail: { path: nodePath },
          }),
        );
        window.dispatchEvent(
          new CustomEvent("mdi-pane-refresh", {
            detail: { path: sourceDir },
          }),
        );
      } catch (err) {
        window.__mdi_toast?.(`⚠️ 드롭 실패: ${err}`, "error", 5000);
      }
    }

    window.addEventListener("mdi-drag-drop", onDragDrop);
    return () => window.removeEventListener("mdi-drag-drop", onDragDrop);
  });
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
          class:tree-drop-target={treeDropTarget === root.path}
          onclick={() => handleNodeClick(root.path)}
          oncontextmenu={(e) => handleTreeContextMenu(e, root.path)}
          onmouseenter={() => onNodeMouseEnter(root.path)}
          onmouseleave={() => onNodeMouseLeave(root.path)}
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
              class:tree-drop-target={treeDropTarget === child.path}
              onclick={(e) => {
                e.stopPropagation();
                handleNodeClick(child.path);
              }}
              oncontextmenu={(e) => handleTreeContextMenu(e, child.path)}
              onmouseenter={() => onNodeMouseEnter(child.path)}
              onmouseleave={() => onNodeMouseLeave(child.path)}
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
                  class:tree-drop-target={treeDropTarget === sub.path}
                  onclick={(e) => {
                    e.stopPropagation();
                    handleNodeClick(sub.path);
                  }}
                  oncontextmenu={(e) => handleTreeContextMenu(e, sub.path)}
                  onmouseenter={() => onNodeMouseEnter(sub.path)}
                  onmouseleave={() => onNodeMouseLeave(sub.path)}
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

<!-- 트리에서 열린 속성 다이얼로그 -->
<PropertiesDialog
  bind:visible={treePropsDlg.visible}
  itemPath={treePropsDlg.path}
/>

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

  /* [v2.0.0-alpha.3] 드래그 & 드롭 — 드롭 대상 트리 노드 하이라이트 */
  .tree-node.tree-drop-target {
    background: rgba(74, 158, 255, 0.15) !important;
    outline: 1px solid var(--accent);
    outline-offset: -1px;
  }
</style>
