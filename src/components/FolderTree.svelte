<!-- [v2.0.0] FolderTree.svelte — 좌측 폴더 트리 사이드바 (컨텍스트 메뉴 + 자동 갱신) -->
<script>
  import { cmd } from "../lib/tauri.js";
  import { t } from "../lib/i18n.svelte.js";
  import { onMount } from "svelte";
  import PropertiesDialog from "./PropertiesDialog.svelte";
  import FileOpProgress from "./FileOpProgress.svelte";
  import ConfirmDialog from "./ConfirmDialog.svelte";
  import { createFileOperationJobId } from "../lib/file-operation-job.js";
  import { resolveDropOperation } from "../lib/drop-operation.js";
  import { paneJobRegistry } from "../lib/pane-job-registry.js";
  import { partitionOperationPaths } from "../lib/file-operation-result.js";

  let { onSelect, activePane } = $props();

  const QUICK_ACCESS_KEY = "mdi_cleaner_phase4b_quick_access_v1";

  // [v2.1.0-alpha.5] Phase 4B 빠른 실행: 사용자가 고정한 폴더 경로 목록
  let quickAccess = $state([]);

  function normalizeQuickAccess(items) {
    const seen = new Set();
    return (Array.isArray(items) ? items : [])
      .filter((item) => item?.path && !seen.has(item.path) && seen.add(item.path))
      .map((item) => ({
        label: item.label || item.path.split(/[\\/]/).filter(Boolean).pop() || item.path,
        path: item.path,
      }));
  }

  function loadQuickAccess() {
    try {
      quickAccess = normalizeQuickAccess(JSON.parse(localStorage.getItem(QUICK_ACCESS_KEY) || "[]"));
    } catch {
      quickAccess = [];
    }
  }

  function saveQuickAccess() {
    localStorage.setItem(QUICK_ACCESS_KEY, JSON.stringify(quickAccess));
  }

  function addQuickAccess(item) {
    const next = normalizeQuickAccess([item, ...quickAccess]);
    quickAccess = next;
    saveQuickAccess();
  }

  function removeQuickAccess(path) {
    quickAccess = quickAccess.filter((item) => item.path !== path);
    saveQuickAccess();
    window.__mdi_toast?.(t("quickAccessRemoved"), "info", 2000);
  }

  async function selectQuickAccess(item) {
    try {
      const result = await cmd("validate_path", { path: item.path });
      if (!result?.exists || !result?.isDir) {
        window.__mdi_toast?.(t("quickAccessUnavailable", { path: item.path }), "warn", 3000);
        return;
      }
      selectedPath = result.path || item.path;
      onSelect(selectedPath);
    } catch (err) {
      window.__mdi_toast?.(t("quickAccessValidationFailed", { msg: err }), "error", 4000);
    }
  }

  function handleQuickAccessContextMenu(e, item) {
    e.preventDefault();
    e.stopPropagation();
    window.__mdi_ctxmenu?.(e, [
      {
        icon: "★",
        label: t("removeQuickAccess"),
        shortcut: "",
        action: () => removeQuickAccess(item.path),
      },
      { separator: true },
      {
        icon: "📊",
        label: t("properties"),
        shortcut: "",
        action: () => {
          treePropsDlg = { visible: true, path: item.path };
        },
      },
    ]);
  }

  // 트리 데이터: 시스템 경로 + 하위 디렉토리
  let roots = $state([]);
  let expandedPaths = $state(new Set());
  let childrenMap = $state({}); // path → children[]
  let selectedPath = $state("");
  let fileOpVisible = $state(false);
  let fileOpJobId = $state("");
  let treeDeleteDialog = $state({ visible: false, path: "" });

  let visibleTreeNodes = $derived.by(() => {
    const nodes = [];
    const appendChildren = (parentPath, depth, root) => {
      if (!expandedPaths.has(parentPath)) return;
      for (const child of childrenMap[parentPath] || []) {
        nodes.push({ ...child, depth, parentPath, root });
        appendChildren(child.path, depth + 1, root);
      }
    };
    for (const root of roots) {
      nodes.push({ ...root, depth: 1, parentPath: "", root });
      appendChildren(root.path, 2, root);
    }
    return nodes;
  });

  function treeAutomationId(node) {
    if (node.depth !== 1) return undefined;
    const label = String(node.label || "root").replace(/[^a-zA-Z0-9_-]+/g, "-").toLowerCase();
    return `mdi-tree-root-${node.source || "root"}-${label}`;
  }

  // 속성 다이얼로그 상태
  let treePropsDlg = $state({ visible: false, path: "" });

  async function runTreeFileJob(jobId, operation) {
    const owner = `tree:${activePane}`;
    if (!paneJobRegistry.start(owner, jobId, "file")) {
      window.__mdi_toast?.(t("paneJobAlreadyActive"), "warn", 3000);
      throw new Error("PANE_JOB_ALREADY_ACTIVE");
    }
    fileOpJobId = jobId;
    fileOpVisible = true;
    await new Promise((resolve) => setTimeout(resolve, 100));
    try {
      return await operation();
    } finally {
      fileOpVisible = false;
      if (fileOpJobId === jobId) fileOpJobId = "";
      paneJobRegistry.finishOwner(owner, jobId);
    }
  }

  function requestTreeDelete(nodePath) {
    treeDeleteDialog = { visible: true, path: nodePath };
  }

  async function deleteTreeNodeConfirmed(nodePath) {
    try {
      const result = await cmd("delete_items", { paths: [nodePath] });
      for (const error of result.errors || []) {
        window.__mdi_toast?.(error, "error", 5000);
      }
      if (result.success > 0) {
        window.__mdi_toast?.(`🗑 ${t("deleteComplete")}`, "success", 2000);
        window.__mdi_toast?.(t("restoreRecycleNotice"), "info", 3500);
        const normalized = nodePath.replace(/\//g, "\\");
        const parentPath = normalized.slice(0, normalized.lastIndexOf("\\"));
        if (parentPath) refreshChildren(parentPath);
        window.dispatchEvent(new CustomEvent("mdi-tree-refresh", { detail: { path: parentPath } }));
      }
    } catch (error) {
      window.__mdi_toast?.(`⚠️ ${t("deleteFailedShort", { msg: error })}`, "error", 5000);
    }
  }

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

  async function grantFolderAccess() {
    try {
      const granted = await cmd("grant_external_root");
      if (!granted) return;
      await loadRoots();
      selectedPath = granted.path;
      onSelect(granted.path);
      window.__mdi_toast?.(t("folderAccessGranted", { name: granted.label }), "success", 3000);
    } catch (error) {
      window.__mdi_toast?.(t("operationFailed", { msg: error }), "error", 5000);
    }
  }

  function pathIsInside(path, root) {
    const candidate = path.replace(/\//g, "\\").replace(/\\+$/, "").toLowerCase();
    const base = root.replace(/\//g, "\\").replace(/\\+$/, "").toLowerCase();
    return candidate === base || candidate.startsWith(`${base}\\`);
  }

  async function revokeFolderAccess(root) {
    try {
      await cmd("revoke_external_root", { path: root.path });
      window.dispatchEvent(new CustomEvent("mdi-grant-revoked", { detail: { root: root.path } }));
      expandedPaths.delete(root.path);
      expandedPaths = new Set(expandedPaths);
      delete childrenMap[root.path];
      childrenMap = { ...childrenMap };
      if (selectedPath && pathIsInside(selectedPath, root.path)) {
        selectedPath = "";
      }
      await loadRoots();
      window.__mdi_toast?.(t("folderAccessRevoked", { name: root.label }), "info", 3000);
    } catch (error) {
      window.__mdi_toast?.(t("operationFailed", { msg: error }), "error", 5000);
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
    loadQuickAccess();

    function onQuickAccessAdd(e) {
      if (e.detail?.path) addQuickAccess(e.detail);
    }

    window.addEventListener("mdi-quick-access-add", onQuickAccessAdd);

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
    return () => {
      window.removeEventListener("mdi-tree-refresh", onTreeRefresh);
      window.removeEventListener("mdi-quick-access-add", onQuickAccessAdd);
    };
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

  function focusAdjacentTreeItem(event, delta) {
    const tree = event.currentTarget.closest('[role="tree"]');
    const items = tree ? [...tree.querySelectorAll('[role="treeitem"]')] : [];
    const index = items.indexOf(event.currentTarget);
    items[Math.max(0, Math.min(items.length - 1, index + delta))]?.focus();
  }

  function focusVisibleTreeIndex(index) {
    const items = [...document.querySelectorAll('.tree-list [data-tree-path]')];
    items[Math.max(0, Math.min(items.length - 1, index))]?.focus();
  }

  function handleTreeKeydown(event, node) {
    const path = node.path;
    const index = visibleTreeNodes.findIndex((item) => item.path === path);
    if (event.key === "Enter" || event.key === " ") {
      event.preventDefault();
      handleNodeClick(path);
    } else if (event.key === "ArrowRight") {
      event.preventDefault();
      if (!expandedPaths.has(path)) toggleExpand(path);
      else if (visibleTreeNodes[index + 1]?.parentPath === path) focusVisibleTreeIndex(index + 1);
    } else if (event.key === "ArrowLeft") {
      event.preventDefault();
      if (expandedPaths.has(path)) toggleExpand(path);
      else if (node.parentPath) {
        const parentIndex = visibleTreeNodes.findIndex((item) => item.path === node.parentPath);
        focusVisibleTreeIndex(parentIndex);
      }
    } else if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      focusVisibleTreeIndex(index + (event.key === "ArrowDown" ? 1 : -1));
    } else if (event.key === "Home" || event.key === "End") {
      event.preventDefault();
      focusVisibleTreeIndex(event.key === "Home" ? 0 : visibleTreeNodes.length - 1);
    }
  }

  function handleQuickKeydown(event, item) {
    if (event.key === "Enter" || event.key === " ") {
      event.preventDefault();
      selectQuickAccess(item);
    } else if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      focusAdjacentTreeItem(event, event.key === "ArrowDown" ? 1 : -1);
    } else if (event.key === "Home" || event.key === "End") {
      event.preventDefault();
      const items = [...event.currentTarget.closest('[role="tree"]').querySelectorAll('.quick-access-node')];
      (event.key === "Home" ? items[0] : items.at(-1))?.focus();
    }
  }

  // ─── [v2.0.0] 트리 노드 우클릭 컨텍스트 메뉴 ──────────
  // Windows 탐색기와 유사하게 복사/붙여넣기/삭제/새 폴더 제공
  function handleTreeContextMenu(e, nodePath, root = null) {
    e.preventDefault();
    e.stopPropagation();

    // 먼저 해당 노드를 선택
    selectedPath = nodePath;
    onSelect(nodePath);

    const menuItems = [
      {
        icon: "📋",
        label: t("copyFolderPath"),
        shortcut: "",
        action: () => {
          // 폴더 경로를 클립보드에 등록
          window.__mdi_clipboard = { paths: [nodePath], mode: "copy" };
          window.__mdi_toast?.(`📋 ${t("copiedFolderPath")}`, "info", 2000);
        },
      },
      {
        icon: "📋",
        label: t("pasteHere"),
        shortcut: "Ctrl+V",
        action: async () => {
          const cb = window.__mdi_clipboard;
          if (!cb || !cb.paths.length) {
            window.__mdi_toast?.(t("clipboardEmpty"), "warn", 2000);
            return;
          }
          try {
            let result;
            const jobId = createFileOperationJobId(cb.mode === "cut" ? "move" : "copy", "tree-paste");
            if (cb.mode === "cut") {
              result = await runTreeFileJob(jobId, () =>
                cmd("move_files", {
                  jobId,
                  sources: cb.paths,
                  destDir: nodePath,
                  onConflict: "auto_rename",
                }),
              );
              const { remaining } = partitionOperationPaths(cb.paths, result);
              window.__mdi_clipboard = {
                paths: remaining,
                mode: remaining.length ? "cut" : "",
              };
            } else {
              result = await runTreeFileJob(jobId, () =>
                cmd("copy_files", {
                  jobId,
                  sources: cb.paths,
                  destDir: nodePath,
                  onConflict: "auto_rename",
                }),
              );
            }
            if (result.success > 0) {
              window.__mdi_toast?.(
                `✅ ${t("operationDone", { n: result.success, op: cb.mode === "cut" ? t("opMove") : t("opCopy") })}`,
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
            window.__mdi_toast?.(`⚠️ ${t("pasteFailed", { msg: err })}`, "error", 5000);
          }
        },
      },
      { separator: true },
      {
        icon: "📁",
        label: t("newFolder"),
        shortcut: "",
        action: async () => {
          try {
            await cmd("create_directory", {
              parentPath: nodePath,
              name: t("newFolder"),
            });
            window.__mdi_toast?.(`📁 ${t("folderCreated")}`, "success", 2000);
            refreshChildren(nodePath);
          } catch (err) {
            window.__mdi_toast?.(`${err}`, "error", 4000);
          }
        },
      },
      ...(!root
        ? [{
            icon: "🗑",
            label: t("delete"),
            shortcut: "",
            action: () => requestTreeDelete(nodePath),
          }]
        : []),
      { separator: true },
      {
        icon: "🔄",
        label: t("refresh"),
        shortcut: "",
        action: () => refreshChildren(nodePath),
      },
      { separator: true },
      {
        icon: "📊",
        label: t("scanThis"),
        shortcut: "",
        action: () => {
          // [v2.0.0-alpha.3] 우클릭한 폴더 경로로 스캔 시작 (활성 패널에서 열림)
          window.__mdi_startScan?.(nodePath);
        },
      },
      { separator: true },
      {
        icon: "📊",
        label: t("properties"),
        shortcut: "",
        action: () => {
          treePropsDlg = { visible: true, path: nodePath };
        },
      },
      ...(root?.source === "session"
        ? [
            { separator: true },
            {
              icon: "🔒",
              label: t("revokeFolderAccess"),
              shortcut: "",
              action: () => revokeFolderAccess(root),
            },
          ]
        : []),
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
        const resolution = resolveDropOperation({
          sourcePath: sourcePaths[0],
          targetPath: nodePath,
          ctrlKey: detail.ctrlKey,
          shiftKey: detail.shiftKey,
          altKey: detail.altKey,
        });
        if (resolution.operation === "unsupported") {
          window.__mdi_toast?.(t("linkDropUnsupported"), "warn", 3000);
          return;
        }
        const isMove = resolution.operation === "move";
        const jobId = createFileOperationJobId(isMove ? "move" : "copy", "tree-drop");
        let result;
        if (isMove) {
          result = await runTreeFileJob(jobId, () =>
            cmd("move_files", {
              jobId,
              sources: sourcePaths,
              destDir: nodePath,
              onConflict: "ask",
            }),
          );
        } else {
          result = await runTreeFileJob(jobId, () =>
            cmd("copy_files", {
              jobId,
              sources: sourcePaths,
              destDir: nodePath,
              onConflict: "ask",
            }),
          );
        }
        if (result.success > 0) {
          window.__mdi_toast?.(
            `${isMove ? "📦" : "📋"} ${t("operationDone", { n: result.success, op: t(isMove ? "opMove" : "opCopy") })} → ${nodePath.split("\\").pop()}`,
            "success",
            3000,
          );
        }
        for (const error of result.errors || []) {
          window.__mdi_toast?.(error, "error", 5000);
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
        window.__mdi_toast?.(`⚠️ ${t("dropFailed", { msg: err })}`, "error", 5000);
      }
    }

    window.addEventListener("mdi-drag-drop", onDragDrop);
    return () => window.removeEventListener("mdi-drag-drop", onDragDrop);
  });
</script>

<div class="folder-tree">
  <div class="tree-header">
    <span class="tree-title">{t("file")}</span>
    <button
      type="button"
      class="grant-root-btn"
      onclick={grantFolderAccess}
      title={t("addFolderAccess")}
      aria-label={t("addFolderAccess")}
    >＋</button>
    <span class="tree-indicator">
      {activePane === "left" ? "◀" : "▶"}
    </span>
  </div>

  <div class="tree-list" role="tree" aria-label={t("file")}>
    {#if quickAccess.length}
      <div class="tree-section-title">{t("quickAccess")}</div>
      {#each quickAccess as item, quickIndex}
        <div
          class="tree-node quick-access-node"
          role="treeitem"
          aria-selected={selectedPath === item.path}
          tabindex={selectedPath === item.path || quickIndex === 0 ? 0 : -1}
          onkeydown={(event) => handleQuickKeydown(event, item)}
          class:selected={selectedPath === item.path}
          onclick={() => selectQuickAccess(item)}
          oncontextmenu={(e) => handleQuickAccessContextMenu(e, item)}
          title={item.path}
        >
          <span class="arrow placeholder"></span>
          <span class="node-icon">★</span>
          <span class="node-label">{item.label}</span>
        </div>
      {/each}
      <div class="tree-section-divider"></div>
    {/if}

    {#each visibleTreeNodes as node, index}
      <div
        id={treeAutomationId(node)}
        class="tree-node"
        role="treeitem"
        aria-level={node.depth}
        aria-posinset={index + 1}
        aria-setsize={visibleTreeNodes.length}
        aria-selected={selectedPath === node.path}
        aria-expanded={expandedPaths.has(node.path)}
        tabindex={selectedPath === node.path || (!selectedPath && index === 0) ? 0 : -1}
        data-tree-path={node.path}
        style="--tree-depth: {node.depth - 1}"
        onkeydown={(event) => handleTreeKeydown(event, node)}
        class:selected={selectedPath === node.path}
        class:tree-drop-target={treeDropTarget === node.path}
        onclick={(event) => {
          event.currentTarget.focus();
          handleNodeClick(node.path);
        }}
        oncontextmenu={(event) => handleTreeContextMenu(event, node.path, node.depth === 1 ? node.root : null)}
        onmouseenter={() => onNodeMouseEnter(node.path)}
        onmouseleave={() => onNodeMouseLeave(node.path)}
      >
        <span class="arrow" class:open={expandedPaths.has(node.path)}>▶</span>
        <span class="node-icon">{node.depth === 1 ? "💻" : "📁"}</span>
        <span class="node-label">{node.label}</span>
      </div>
    {/each}
  </div>
  <FileOpProgress bind:visible={fileOpVisible} {fileOpJobId} />
</div>

<!-- 트리에서 열린 속성 다이얼로그 -->
<PropertiesDialog
  bind:visible={treePropsDlg.visible}
  itemPath={treePropsDlg.path}
/>

<ConfirmDialog
  bind:visible={treeDeleteDialog.visible}
  title={t("deleteItemsTitle", { n: 1 })}
  message={t("recycleConfirm")}
  items={treeDeleteDialog.path ? [treeDeleteDialog.path] : []}
  confirmText={`🗑 ${t("deleteN", { n: 1 })}`}
  onConfirm={() => deleteTreeNodeConfirmed(treeDeleteDialog.path)}
  onCancel={() => (treeDeleteDialog = { visible: false, path: "" })}
/>

<style>
  .folder-tree {
    position: relative;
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
  .grant-root-btn {
    margin-left: auto;
    border: 1px solid var(--border-subtle);
    border-radius: 3px;
    background: var(--bg-elevated);
    color: var(--text-primary);
    cursor: pointer;
    line-height: 1;
    padding: 2px 6px;
  }
  .grant-root-btn:hover,
  .grant-root-btn:focus-visible {
    border-color: var(--accent);
    outline: 1px solid var(--accent);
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
    padding: 3px 8px 3px calc(8px + var(--tree-depth, 0) * 16px);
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
  .tree-section-title {
    padding: 6px 10px 3px;
    color: var(--text-muted);
    font-size: var(--font-size-xs);
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }
  .tree-section-divider {
    height: 1px;
    margin: 4px 8px;
    background: var(--border-subtle);
  }
  .quick-access-node .node-icon {
    color: var(--accent);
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
