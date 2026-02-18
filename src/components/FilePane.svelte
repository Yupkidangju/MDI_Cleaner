<!-- [v2.0.0] FilePane.svelte — 개별 파일 패널 (주소바 + 파일목록 + 상태바) -->
<!-- [v2.0.0] 읽기 전용 path prop + onNavigate 콜백 패턴 -->
<script>
  import { cmd } from "../lib/tauri.js";
  import { t } from "../lib/i18n.svelte.js";
  import { formatSize, getFileIcon } from "../lib/utils.js";

  // [v2.0.0] path는 읽기 전용 prop, 네비게이션은 onNavigate 콜백으로 부모에 알림
  let { path = "", side, isActive, onNavigate } = $props();

  // 로컬 파일 목록 및 선택 상태
  let files = $state([]);
  let selectedIds = $state(new Set());

  // 히스토리 스택 관리
  let historyBack = $state([]);
  let historyForward = $state([]);

  // 정렬 및 검색
  let sortBy = $state("name");
  let sortAsc = $state(true);
  let search = $state("");

  // 주소바 편집 모드
  let editing = $state(false);
  let editValue = $state("");

  // 로딩 상태
  let loading = $state(false);

  // [v2.0.0] 경로 변경 감시 — path prop이 바뀔 때마다 파일 로드
  let prevPath = "";
  $effect(() => {
    const p = path;
    if (p && p !== prevPath) {
      prevPath = p;
      doLoadFiles(p);
    } else if (!p) {
      prevPath = "";
      files = [];
    }
  });

  // 파일 로드 (비동기) — 권한 오류 시 토스트 알림
  async function doLoadFiles(dir) {
    loading = true;
    try {
      const result = await cmd("list_directory", { path: dir });
      files = result || [];
    } catch (e) {
      const msg = String(e);
      // [v2.0.0] 관리자 권한 필요 폴더 접근 시 토스트로 안내
      if (
        msg.includes("Access") ||
        msg.includes("Permission") ||
        msg.includes("denied")
      ) {
        window.__mdi_toast?.(
          `🔒 접근 권한 없음: ${dir.split("\\").pop()}`,
          "warn",
          4000,
        );
      }
      files = [];
    }
    selectedIds = new Set();
    loading = false;
  }

  // 정렬/필터 적용된 파일 목록
  let displayFiles = $derived.by(() => {
    let list = [...files];

    // 검색 필터
    if (search) {
      const q = search.toLowerCase();
      list = list.filter((f) => f.name.toLowerCase().includes(q));
    }

    // 디렉토리 우선 정렬
    list.sort((a, b) => {
      if (a.isDir && !b.isDir) return -1;
      if (!a.isDir && b.isDir) return 1;

      let cmp = 0;
      switch (sortBy) {
        case "name":
          cmp = a.name.localeCompare(b.name);
          break;
        case "size":
          cmp = (a.size || 0) - (b.size || 0);
          break;
        case "date":
          cmp = (a.date || "").localeCompare(b.date || "");
          break;
        case "type": {
          const ea = a.name.includes(".") ? a.name.split(".").pop() : "";
          const eb = b.name.includes(".") ? b.name.split(".").pop() : "";
          cmp = ea.localeCompare(eb);
          break;
        }
      }
      return sortAsc ? cmp : -cmp;
    });

    return list;
  });

  // 선택된 파일 수/크기 요약
  let selectionSummary = $derived.by(() => {
    const sel = files.filter((f) => selectedIds.has(f.path || f.name));
    return {
      count: sel.length,
      size: sel.reduce((s, f) => s + (f.size || 0), 0),
    };
  });

  // ── 네비게이션: 부모에 콜백으로 알림 ──
  function navigateTo(newPath) {
    if (newPath === path) return;
    historyBack = [...historyBack, path];
    historyForward = [];
    onNavigate(newPath);
  }

  function goBack() {
    if (!historyBack.length) return;
    historyForward = [...historyForward, path];
    const prev = historyBack[historyBack.length - 1];
    historyBack = historyBack.slice(0, -1);
    onNavigate(prev);
  }

  function goForward() {
    if (!historyForward.length) return;
    historyBack = [...historyBack, path];
    const next = historyForward[historyForward.length - 1];
    historyForward = historyForward.slice(0, -1);
    onNavigate(next);
  }

  function goUp() {
    if (!path) return;
    const parts = path.replace(/\\/g, "/").split("/").filter(Boolean);
    if (parts.length <= 1) return;
    parts.pop();
    // Windows 드라이브 루트 처리
    let parent = parts.join("\\");
    if (parts.length === 1 && parent.endsWith(":")) parent += "\\";
    navigateTo(parent);
  }

  // 폴더 더블클릭 → 진입
  function enterFolder(file) {
    if (file.isDir) {
      navigateTo(file.path);
    }
  }

  // 파일 선택 핸들러
  function handleItemClick(file, e) {
    const id = file.path || file.name;
    if (e.ctrlKey) {
      const next = new Set(selectedIds);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      selectedIds = next;
    } else if (e.shiftKey) {
      selectedIds = new Set([...selectedIds, id]);
    } else {
      selectedIds = new Set([id]);
    }
  }

  // 주소바 편집
  function startEdit() {
    editing = true;
    editValue = path;
  }

  function commitEdit() {
    editing = false;
    if (editValue && editValue !== path) {
      navigateTo(editValue);
    }
  }

  // 정렬 토글
  function toggleSort(col) {
    if (sortBy === col) {
      sortAsc = !sortAsc;
    } else {
      sortBy = col;
      sortAsc = true;
    }
  }

  function sortIcon(col) {
    if (sortBy !== col) return "";
    return sortAsc ? " ▲" : " ▼";
  }
</script>

<div class="file-pane">
  <!-- 주소바 -->
  <div class="addr-bar">
    <button
      class="nav-btn"
      onclick={goBack}
      disabled={!historyBack.length}
      title="Back">←</button
    >
    <button
      class="nav-btn"
      onclick={goForward}
      disabled={!historyForward.length}
      title="Forward">→</button
    >
    <button class="nav-btn" onclick={goUp} title="Up">↑</button>

    {#if editing}
      <input
        type="text"
        class="addr-input"
        bind:value={editValue}
        onkeydown={(e) => {
          if (e.key === "Enter") commitEdit();
          if (e.key === "Escape") editing = false;
        }}
        onblur={commitEdit}
      />
    {:else}
      <div class="addr-display" onclick={startEdit}>
        {path || "—"}
      </div>
    {/if}

    <input
      type="text"
      class="search-input"
      placeholder="🔍"
      bind:value={search}
    />
  </div>

  <!-- 파일 목록 헤더 -->
  <div class="file-header">
    <div class="col col-name" onclick={() => toggleSort("name")}>
      {t("colName")}{sortIcon("name")}
    </div>
    <div class="col col-size" onclick={() => toggleSort("size")}>
      {t("colSize")}{sortIcon("size")}
    </div>
    <div class="col col-date" onclick={() => toggleSort("date")}>
      {t("colDate")}{sortIcon("date")}
    </div>
    <div class="col col-type" onclick={() => toggleSort("type")}>
      {t("colType")}{sortIcon("type")}
    </div>
  </div>

  <!-- 파일 목록 본문 -->
  <div class="file-list">
    {#if loading}
      <div class="file-empty">Loading...</div>
    {:else if !path}
      <div class="file-empty">{t("selectFolder")}</div>
    {:else if displayFiles.length === 0}
      <div class="file-empty">Empty folder</div>
    {:else}
      {#each displayFiles as file}
        <div
          class="file-row"
          class:selected={selectedIds.has(file.path || file.name)}
          onclick={(e) => handleItemClick(file, e)}
          ondblclick={() => enterFolder(file)}
        >
          <div class="col col-name">
            <span class="file-icon"
              >{file.isDir ? "📁" : getFileIcon(file.name)}</span
            >
            <span class="file-name">{file.name}</span>
          </div>
          <div class="col col-size">
            {file.isDir ? "" : formatSize(file.size || 0)}
          </div>
          <div class="col col-date">{file.date || ""}</div>
          <div class="col col-type">
            {file.isDir
              ? "Folder"
              : file.name.includes(".")
                ? file.name.split(".").pop().toUpperCase()
                : ""}
          </div>
        </div>
      {/each}
    {/if}
  </div>

  <!-- 패널 하단 상태줄 -->
  <div class="pane-status">
    <span>{displayFiles.length} {t("items")}</span>
    <span>│</span>
    <span>{selectionSummary.count} {t("selected")}</span>
    <span>│</span>
    <span>{formatSize(selectionSummary.size)}</span>
  </div>
</div>

<style>
  .file-pane {
    display: flex;
    flex-direction: column;
    height: 100%;
    background: var(--bg-surface);
  }

  /* ── 주소바 ── */
  .addr-bar {
    height: var(--addr-h);
    display: flex;
    align-items: center;
    gap: 2px;
    padding: 0 4px;
    background: var(--bg-base);
    border-bottom: 1px solid var(--border-subtle);
    flex-shrink: 0;
  }
  .nav-btn {
    padding: 2px 6px;
    font-size: 12px;
    background: none;
    border: 1px solid transparent;
    min-width: 24px;
  }
  .nav-btn:hover:not(:disabled) {
    background: var(--bg-hover);
    border-color: var(--border-subtle);
  }
  .addr-display {
    flex: 1;
    padding: 2px 8px;
    font-size: var(--font-size);
    color: var(--text-primary);
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    cursor: text;
    min-width: 0;
  }
  .addr-input {
    flex: 1;
    min-width: 0;
  }
  .search-input {
    width: 100px;
    flex-shrink: 0;
  }

  /* ── 컬럼 헤더 ── */
  .file-header {
    display: flex;
    align-items: center;
    height: 24px;
    background: var(--bg-elevated);
    border-bottom: 1px solid var(--border-subtle);
    font-size: var(--font-size-sm);
    color: var(--text-secondary);
    flex-shrink: 0;
    cursor: pointer;
    user-select: none;
  }
  .file-header .col:hover {
    color: var(--text-primary);
    background: var(--bg-active);
  }

  /* ── 파일 행 ── */
  .file-list {
    flex: 1;
    overflow-y: auto;
    overflow-x: hidden;
  }
  .file-row {
    display: flex;
    align-items: center;
    height: var(--row-h);
    cursor: pointer;
    border-bottom: 1px solid transparent;
  }
  .file-row:hover {
    background: var(--bg-hover);
  }
  .file-row.selected {
    background: var(--bg-selected);
    color: var(--text-bright);
  }
  .file-empty {
    padding: 40px;
    text-align: center;
    color: var(--text-muted);
    font-size: var(--font-size);
  }

  /* ── 컬럼 레이아웃 ── */
  .col {
    padding: 0 8px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .col-name {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 4px;
    min-width: 0;
  }
  .col-size {
    width: 80px;
    text-align: right;
    flex-shrink: 0;
  }
  .col-date {
    width: 100px;
    flex-shrink: 0;
  }
  .col-type {
    width: 60px;
    flex-shrink: 0;
  }
  .file-icon {
    font-size: 14px;
    flex-shrink: 0;
  }
  .file-name {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  /* ── 패널 상태줄 ── */
  .pane-status {
    height: 22px;
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0 8px;
    background: var(--bg-base);
    border-top: 1px solid var(--border-subtle);
    font-size: var(--font-size-xs);
    color: var(--text-muted);
    flex-shrink: 0;
  }
</style>
