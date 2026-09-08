<!-- [v2.0.0] FilePane.svelte — 개별 파일 패널 (주소바 + 파일목록 + 상태바) -->
<!-- [v2.0.0] 읽기 전용 path prop + onNavigate 콜백 패턴 -->
<script module>
  import { createSearchSessionStore } from "../lib/search-session-store.js";
  import { cmd as searchCommand } from "../lib/tauri.js";
  // [v2.1.0-alpha.7] 탭 전환으로 컴포넌트가 재생성돼도 검색 세션을 탭·패널별로 보존한다.
  const searchSessions = createSearchSessionStore((searchId) => searchCommand("cancel_search", { searchId }).catch(() => {}));
  if (typeof window !== "undefined" && !window.__mdi_searchSessionCleanupInstalled) {
    window.__mdi_searchSessionCleanupInstalled = true;
    window.addEventListener("mdi-tab-closing", (event) => {
      const closedTabId = event.detail?.tabId;
      if (!closedTabId) return;
      searchSessions.closeTab(closedTabId);
    });
  }
</script>
<script>
  import { tick } from "svelte";
  import { breadcrumbItems, parentPath } from "../lib/path-navigation.js";
  import { cmd, listen } from "../lib/tauri.js";
  import { t } from "../lib/i18n.svelte.js";
  import { formatSize, getFileIcon } from "../lib/utils.js";
  import ConfirmDialog from "./ConfirmDialog.svelte";
  import PropertiesDialog from "./PropertiesDialog.svelte";
  import FileOpProgress from "./FileOpProgress.svelte";
  import PreviewPane from "./PreviewPane.svelte";
  import GalleryView from "./GalleryView.svelte";
  import { createFileOperationJobId } from "../lib/file-operation-job.js";
  import { nextVirtualIndex, scrollTopForVirtualIndex } from "../lib/virtual-keyboard.js";
  import {
    commandRouter,
    isEditableShortcutTarget,
    isModalShortcutSuspended,
  } from "../lib/command-router.js";
  import { resolveDropOperation } from "../lib/drop-operation.js";
  import { updateSelection } from "../lib/selection-model.js";
  import { resolvePaneShortcut } from "../lib/shortcut-policy.js";
  import { paneJobRegistry } from "../lib/pane-job-registry.js";
  import { createRequestGeneration } from "../lib/request-generation.js";
  import { partitionOperationPaths } from "../lib/file-operation-result.js";
  import { createAsyncListenerGroup } from "../lib/async-listener-group.js";

  // [v2.0.0] Svelte 액션: 이름변경 입력창 자동 포커스 + 확장자 앞까지 선택
  // Windows 탐색기와 동일 동작 — 포커스 즉시 확보 + 파일명만 선택
  function autoFocusSelect(node) {
    requestAnimationFrame(() => {
      node.focus();
      const val = node.value;
      const dotIdx = val.lastIndexOf(".");
      if (dotIdx > 0) {
        node.setSelectionRange(0, dotIdx);
      } else {
        node.select();
      }
    });
  }

  // [v2.0.0] path는 읽기 전용 prop, 네비게이션은 onNavigate 콜백으로 부모에 알림
  let {
    path = "",
    tabId = "",
    side,
    oppositePath = "",
    isActive,
    onNavigate,
    viewSettings = {
      mode: "details",
      showHidden: false,
      showExtensions: true,
      showItemCheckboxes: false,
      showPreview: false,
    },
    navigationState = { back: [], forward: [] },
    onViewSettingsChange = () => {},
    onNavigationStateChange = () => {},
  } = $props();

  // [v2.1.0-alpha.4] Phase 4A 보기 설정 보정값
  // 기존 탭이나 외부 호출에서 일부 필드가 누락되어도 패널 렌더링이 깨지지 않게 한다.
  let paneViewSettings = $derived({
    mode: viewSettings?.mode || "details",
    showHidden: Boolean(viewSettings?.showHidden),
    showExtensions: viewSettings?.showExtensions !== false,
    showItemCheckboxes: Boolean(viewSettings?.showItemCheckboxes),
    showPreview: Boolean(viewSettings?.showPreview),
  });

  // 로컬 파일 목록 및 선택 상태
  let files = $state([]);
  let selectedIds = $state(new Set());
  let selectedFiles = $derived(
    sourceFiles.filter((f) => selectedIds.has(itemId(f)))
  );
  let lastAnchor = $state(-1); // [수정] Shift 범위선택 앵커 인덱스
  let focusedIndex = $state(0);
  let searchInputEl = $state(null);
  let addressInputEl = $state(null);

  // [v2.1.0-alpha.5] Phase 4B 히스토리 스택 관리
  // 실제 저장 범위는 App의 tabId + side이며, FilePane은 렌더링 중 로컬 사본만 유지한다.
  let historyBack = $state([]);
  let historyForward = $state([]);
  let lastNavigationStateKey = "";

  $effect(() => {
    const nextBack = Array.isArray(navigationState?.back) ? navigationState.back : [];
    const nextForward = Array.isArray(navigationState?.forward) ? navigationState.forward : [];
    const key = JSON.stringify({ back: nextBack, forward: nextForward });
    if (key !== lastNavigationStateKey) {
      historyBack = [...nextBack];
      historyForward = [...nextForward];
      lastNavigationStateKey = key;
    }
  });

  function setNavigationStacks(back, forward) {
    historyBack = [...back];
    historyForward = [...forward];
    lastNavigationStateKey = JSON.stringify({ back: historyBack, forward: historyForward });
    onNavigationStateChange({ back: historyBack, forward: historyForward });
  }

  // 정렬 및 검색
  let sortBy = $state("name");
  let sortAsc = $state(true);
  let search = $state("");

  // [v2.1.0-alpha.6] Phase 4C 고급 검색 상태
  // 검색 결과는 FilePane 인스턴스 내부에만 보관되어 탭·패널 단위 격리를 유지한다.
  let searchPanelOpen = $state(false);
  let searchQuery = $state("");
  let searchIncludeSubfolders = $state(true);
  let searchMatchCase = $state(false);
  let searchItemKind = $state("all");
  let searchMaxResults = $state(500);
  let searchResults = $state([]);
  let searchRunning = $state(false);
  let searchProgress = $state({ processed: 0, matched: 0, currentPath: "", done: false });
  let searchError = $state("");
  let searchResultTabOpen = $state(false);
  let activeSearchId = $state("");
  let observedSearchPath;
  $effect(() => {
    const currentPath = path;
    if (observedSearchPath === undefined) { observedSearchPath = currentPath; return; }
    if (observedSearchPath === currentPath) return;
    observedSearchPath = currentPath;
    const oldId = activeSearchId;
    activeSearchId = "";
    searchRunning = false;
    searchResults = [];
    searchResultTabOpen = false;
    selectedIds = new Set();
    if (oldId) void cmd("cancel_search", { searchId: oldId }).catch(() => {});
  });
  let cancelledSearchIds = $state(new Set());
  let archiveJobId = $state("");

  function beginPaneJob(jobId) {
    const owner = `${tabId}:${side}`;
    const type = jobId.startsWith("archive-") || jobId.startsWith("extract-") ? "archive" : "file";
    if (paneJobRegistry.start(owner, jobId, type)) return true;
    window.__mdi_toast?.(t("paneJobAlreadyActive"), "warn", 3000);
    return false;
  }

  function finishPaneJob(jobId) {
    paneJobRegistry.finishOwner(`${tabId}:${side}`, jobId);
  }

  function saveSearchSession(completion = undefined) {
    const previous = searchSessions.get(tabId, side) || {};
    searchSessions.save(tabId, side, {
      searchPanelOpen, searchQuery, searchIncludeSubfolders, searchMatchCase,
      searchItemKind, searchMaxResults, searchResults: [...searchResults],
      searchProgress: { ...searchProgress }, searchError, searchResultTabOpen,
      activeSearchId, searchRunning,
      rootPath: path,
      cancelledSearchIds: new Set(cancelledSearchIds),
      completion: completion === undefined ? previous.completion : completion,
    });
  }

  function restoreSearchSession(saved) {
    if (!saved) return;
    if (saved.rootPath && saved.rootPath !== path) {
      if (saved.activeSearchId && saved.searchRunning) void cmd("cancel_search", { searchId: saved.activeSearchId }).catch(() => {});
      return;
    }
    searchPanelOpen = saved.searchPanelOpen;
    searchQuery = saved.searchQuery;
    searchIncludeSubfolders = saved.searchIncludeSubfolders;
    searchMatchCase = saved.searchMatchCase;
    searchItemKind = saved.searchItemKind;
    searchMaxResults = saved.searchMaxResults;
    searchResults = [...(saved.searchResults || [])];
    searchProgress = { ...(saved.searchProgress || searchProgress) };
    searchError = saved.searchError || "";
    searchResultTabOpen = Boolean(saved.searchResultTabOpen);
    activeSearchId = saved.activeSearchId || "";
    searchRunning = Boolean(saved.searchRunning);
    cancelledSearchIds = new Set(saved.cancelledSearchIds || []);
  }

  $effect(() => {
    const saved = searchSessions.get(tabId, side);
    if (saved) {
      restoreSearchSession(saved);
      const refreshRestoredSession = () => {
        const latest = searchSessions.get(tabId, side);
        if (latest?.activeSearchId === activeSearchId) restoreSearchSession(latest);
      };
      saved.completion?.then(refreshRestoredSession, refreshRestoredSession);
    }
    return () => {
      saveSearchSession();
    };
  });

  $effect(() => {
    const handleTabClosing = (event) => {
      if (event.detail?.tabId !== tabId || !activeSearchId || !searchRunning) return;
      cancelledSearchIds = new Set([...cancelledSearchIds, activeSearchId]);
      cmd("cancel_search", { searchId: activeSearchId }).catch(() => {});
    };
    window.addEventListener("mdi-tab-closing", handleTabClosing);
    return () => window.removeEventListener("mdi-tab-closing", handleTabClosing);
  });

  // 주소바 편집 모드
  let editing = $state(false);
  let editValue = $state("");

  // 로딩 상태
  let loading = $state(false);
  const listRequests = createRequestGeneration();

  // ═══ [v2.0.0-alpha.3] 가상 스크롤 ═══════════════════════════════
  // 행 높이: CSS --row-h (28px) 기준
  const ROW_H = 28;
  const ICON_ROW_H = 48;
  const OVERSCAN = 10; // 위아래 오버스캔 버퍼 행 수
  let effectiveRowH = $derived(
    paneViewSettings.mode === "icons" ? ICON_ROW_H : ROW_H,
  );
  let scrollTop = $state(0);
  let viewportHeight = $state(400);
  let listEl = $state(null); // .file-list DOM 참조
  let dropSurfaceEl = $state(null);

  // 스크롤 이벤트 핸들러
  function onListScroll(e) {
    scrollTop = e.target.scrollTop;
  }

  function handleFileKeydown(file, idx, event) {
    if (event.key === "Enter") {
      event.preventDefault();
      enterFolder(file);
      return;
    }
    if (event.key === " ") {
      event.preventDefault();
      handleItemClick(file, event);
      return;
    }
    if (!["ArrowDown", "ArrowUp", "Home", "End"].includes(event.key)) return;
    event.preventDefault();
    const next = nextVirtualIndex({
      currentIndex: idx,
      key: event.key,
      itemCount: displayFiles.length,
      columnCount: 1,
    });
    focusedIndex = next;
    if (!event.ctrlKey || event.shiftKey) {
      const state = updateSelection({
        ids: displayFiles.map(itemId),
        selected: selectedIds,
        index: next,
        anchor: lastAnchor,
        shiftKey: event.shiftKey,
      });
      selectedIds = state.selected;
      lastAnchor = state.anchor;
    }
    const nextScrollTop = scrollTopForVirtualIndex({
      index: next,
      rowHeight: effectiveRowH,
      columnCount: 1,
      viewportHeight,
      scrollTop,
    });
    if (nextScrollTop !== scrollTop) {
      scrollTop = nextScrollTop;
      if (listEl) listEl.scrollTop = nextScrollTop;
    }
    requestAnimationFrame(() => listEl?.querySelector(`[data-file-index="${next}"]`)?.focus());
  }

  // 뷰포트 높이 관찰 (리사이즈 대응)
  $effect(() => {
    if (!listEl) return;
    const ro = new ResizeObserver((entries) => {
      for (const entry of entries) {
        viewportHeight = entry.contentRect.height;
      }
    });
    ro.observe(listEl);
    return () => ro.disconnect();
  });

  // 경로 변경 시 스크롤 위치 초기화
  $effect(() => {
    if (path) scrollTop = 0;
    if (listEl) listEl.scrollTop = 0;
  });

  // [v2.1.0-alpha.4] 경로와 숨김 항목 표시 옵션 변경 감시
  // 숨김 항목 표시 여부는 백엔드 목록 조회 조건이므로 변경 시 같은 경로도 재조회한다.
  let prevLoadKey = "";
  $effect(() => {
    const p = path;
    const loadKey = `${p || ""}::${paneViewSettings.showHidden ? "hidden" : "visible"}`;
    if (p && loadKey !== prevLoadKey) {
      prevLoadKey = loadKey;
      doLoadFiles(p);
    } else if (!p) {
      listRequests.invalidate();
      prevLoadKey = "";
      files = [];
    }
  });

  // 파일 로드 (비동기) — 권한 오류 시 토스트 알림
  async function doLoadFiles(dir) {
    const generation = listRequests.begin();
    loading = true;
    try {
      const result = await cmd("list_directory", {
        path: dir,
        options: { showHidden: paneViewSettings.showHidden },
      });
      if (!listRequests.isCurrent(generation, dir, path)) return;
      files = result || [];
    } catch (e) {
      if (!listRequests.isCurrent(generation, dir, path)) return;
      const msg = String(e);
      // [v2.0.0] 관리자 권한 필요 폴더 접근 시 토스트로 안내
      if (
        msg.includes("Access") ||
        msg.includes("Permission") ||
        msg.includes("denied")
      ) {
        window.__mdi_toast?.(
          `🔒 ${t("accessDenied", { name: dir.split("\\").pop() })}`,
          "warn",
          4000,
        );
      }
      files = [];
    } finally {
      if (!listRequests.isCurrent(generation, dir, path)) return;
      selectedIds = new Set();
      focusedIndex = 0;
      lastAnchor = -1;
      loading = false;
    }
  }

  // [v2.0.0-alpha.3] ScanView에서 복사/이동 완료 시 반대쪽 패널 자동 새로고침
  $effect(() => {
    function onPaneRefresh(e) {
      const refreshPath = e.detail?.path;
      // 대소문자 무관 비교 (Windows 경로 호환)
      if (refreshPath && refreshPath.toLowerCase() === path.toLowerCase()) {
        doLoadFiles(path);
      }
    }
    window.addEventListener("mdi-pane-refresh", onPaneRefresh);
    return () => window.removeEventListener("mdi-pane-refresh", onPaneRefresh);
  });

  // 정렬/필터 적용된 파일 목록
  let sourceFiles = $derived(searchResultTabOpen ? searchResults : files);

  let displayFiles = $derived.by(() => {
    let list = [...sourceFiles];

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

  // ═══ [v2.0.0-alpha.3] 가상 스크롤 — displayFiles 기반 계산 ═══
  $effect(() => {
    const next = Math.max(0, Math.min(focusedIndex, displayFiles.length - 1));
    if (next !== focusedIndex) {
      focusedIndex = next;
      scrollTop = Math.max(0, next * effectiveRowH - viewportHeight + effectiveRowH);
      if (listEl) listEl.scrollTop = scrollTop;
    }
  });
  // 표시할 행 범위 계산 (스크롤 위치 + 뷰포트 높이 기반)
  let virtualRange = $derived.by(() => {
    const totalItems = displayFiles.length;
    const rowH = effectiveRowH;
    const totalHeight = totalItems * rowH;
    const startIdx = Math.max(0, Math.floor(scrollTop / rowH) - OVERSCAN);
    const endIdx = Math.min(
      totalItems,
      Math.ceil((scrollTop + viewportHeight) / rowH) + OVERSCAN,
    );
    const offsetY = startIdx * rowH;
    return { startIdx, endIdx, totalHeight, offsetY };
  });

  // 보이는 파일만 슬라이스
  let visibleFiles = $derived(
    displayFiles.slice(virtualRange.startIdx, virtualRange.endIdx),
  );

  function itemId(file) {
    return file.path || file.name;
  }

  function parentPathLabel(file) {
    return file.parentPath || file.relativePath || file.path || "";
  }

  function extensionIndex(name) {
    const dotIdx = name.lastIndexOf(".");
    return dotIdx > 0 ? dotIdx : -1;
  }

  function displayName(file) {
    if (file.isDir || paneViewSettings.showExtensions) return file.name;
    const dotIdx = extensionIndex(file.name);
    return dotIdx > 0 ? file.name.slice(0, dotIdx) : file.name;
  }

  function displayType(file) {
    if (file.isDir) return t("folder");
    const dotIdx = extensionIndex(file.name);
    return dotIdx > 0 ? file.name.slice(dotIdx + 1).toUpperCase() : "";
  }

  function toggleCheckboxSelection(file, checked) {
    const id = itemId(file);
    const next = new Set(selectedIds);
    if (checked) next.add(id);
    else next.delete(id);
    selectedIds = next;
    lastAnchor = displayFiles.findIndex((f) => itemId(f) === id);
    focusedIndex = lastAnchor;
  }

  // 선택된 파일 수/크기 요약
  let selectionSummary = $derived.by(() => {
    const sel = sourceFiles.filter((f) => selectedIds.has(itemId(f)));
    return {
      count: sel.length,
      size: sel.reduce((s, f) => s + (f.size || 0), 0),
    };
  });

  function pathLabel(p) {
    if (!p) return "—";
    const normalized = displayPath(p).replace(/\\/g, "/");
    const parts = normalized.split("/").filter(Boolean);
    return parts[parts.length - 1] || p;
  }

  function displayPath(p) {
    if (p.startsWith("\\\\?\\UNC\\")) return `\\\\${p.slice(8)}`;
    if (p.startsWith("\\\\?\\")) return p.slice(4);
    return p;
  }

  let breadcrumbs = $derived(breadcrumbItems(path));

  // ── 네비게이션: 부모에 콜백으로 알림 ──
  function navigateTo(newPath) {
    if (newPath === path) return;
    setNavigationStacks(path ? [...historyBack, path] : historyBack, []);
    onNavigate(newPath);
  }

  async function navigateToValidated(newPath) {
    if (!newPath || newPath === path) return;
    try {
      const result = await cmd("validate_path", { path: newPath });
      if (!result?.exists || !result?.isDir) {
        window.__mdi_toast?.(t("pathUnavailable", { path: newPath }), "warn", 3000);
        return;
      }
      navigateTo(result.path || newPath);
    } catch (err) {
      window.__mdi_toast?.(t("pathValidationFailed", { msg: err }), "error", 4000);
    }
  }

  function goBack() {
    if (!historyBack.length) return;
    const prev = historyBack[historyBack.length - 1];
    setNavigationStacks(historyBack.slice(0, -1), path ? [...historyForward, path] : historyForward);
    onNavigate(prev);
  }

  function goForward() {
    if (!historyForward.length) return;
    const next = historyForward[historyForward.length - 1];
    setNavigationStacks(path ? [...historyBack, path] : historyBack, historyForward.slice(0, -1));
    onNavigate(next);
  }

  function goUp() {
    const parent = parentPath(path);
    if (parent) void navigateToValidated(parent);
  }

  // 폴더는 현재 패널로 이동하고 파일은 명시적 activation에서만 OS 기본 앱으로 연다.
  async function enterFolder(file) {
    if (file.isDir) {
      navigateTo(file.path);
      return;
    }
    try {
      await cmd("open_item", { path: file.path });
    } catch (error) {
      window.__mdi_toast?.(t("operationFailed", { msg: error }), "error", 4000);
    }
  }

  // ─── 파일 선택 핸들러 (Shift 범위선택 지원) ─────────────
  // [수정] lastAnchor 기반 Shift 범위선택 알고리즘
  // Shift 유지 중 클릭하면 앵커~클릭점 범위가 갱신됨
  function handleItemClick(file, e) {
    e.currentTarget?.focus();
    const id = itemId(file);
    const idx = displayFiles.findIndex((f) => itemId(f) === id);

    const state = updateSelection({
      ids: displayFiles.map(itemId),
      selected: selectedIds,
      index: idx,
      anchor: lastAnchor,
      ctrlKey: e.ctrlKey,
      shiftKey: e.shiftKey,
    });
    selectedIds = state.selected;
    lastAnchor = state.anchor;
    focusedIndex = idx;
  }

  // ─── 마우스 드래그 선택 ─────────────────────────────────
  let dragStartIdx = $state(-1);
  let isDragging = $state(false);

  function handleDragStart(e, fileIdx) {
    // 왼쪽 버튼만
    if (e.button !== 0) return;
    // Ctrl/Shift 조합 드래그는 무시
    if (e.ctrlKey || e.shiftKey) return;
    dragStartIdx = fileIdx;
    isDragging = false;
  }

  function handleDragMove(e, fileIdx) {
    if (dragStartIdx < 0) return;
    // 커스텀 파일 드래그(DnD) 활성 시 범위 선택 중단
    if (window.__mdi_dragging) return;
    if (!isDragging && Math.abs(fileIdx - dragStartIdx) >= 1) {
      isDragging = true;
    }
    if (isDragging) {
      const start = Math.min(dragStartIdx, fileIdx);
      const end = Math.max(dragStartIdx, fileIdx);
      const rangeIds = new Set();
      for (let i = start; i <= end; i++) {
        rangeIds.add(itemId(displayFiles[i]));
      }
      selectedIds = rangeIds;
    }
  }

  function handleDragEnd() {
    if (isDragging) {
      lastAnchor = dragStartIdx;
      focusedIndex = dragStartIdx;
    }
    dragStartIdx = -1;
    isDragging = false;
  }

  // ─── [v2.0.0-alpha.3] 커스텀 드래그 & 드롭 ────────────────────
  // Tauri WebView2에서 HTML5 DnD drop 이벤트 미발생 → 마우스 기반 구현
  // 전역 상태: window.__mdi_dragging = { sourcePaths, sourceDir, sourceSide }
  let isDropZone = $state(false);
  let dropTargetPath = $state("");
  let dragOperation = $state("");

  // 파일 드래그 활성화 (mousedown 후 일정 거리 이동 시)
  let fileDragStartPos = null; // { x, y }
  const DRAG_THRESHOLD = 5; // 픽셀

  function onFileMouseDown(e, file) {
    if (e.button !== 0) return;
    // 파일 선택이 안 된 상태면 단일 선택
    const id = itemId(file);
    if (!selectedIds.has(id) && !e.ctrlKey && !e.shiftKey) {
      selectedIds = new Set([id]);
    }
    fileDragStartPos = { x: e.clientX, y: e.clientY };
  }

  // window 레벨 mousemove/mouseup 리스너 — 크로스 패널 드래그 지원
  $effect(() => {
    function onWindowMouseMove(e) {
      // 드래그 시작 감지 (임계값 초과)
      if (fileDragStartPos && !window.__mdi_dragging) {
        const dx = e.clientX - fileDragStartPos.x;
        const dy = e.clientY - fileDragStartPos.y;
        if (Math.sqrt(dx * dx + dy * dy) >= DRAG_THRESHOLD) {
          // 선택된 파일 경로 추출
          const paths = sourceFiles
            .filter((f) => selectedIds.has(itemId(f)))
            .map((f) => f.path);
          if (paths.length) {
            // 범위 선택 모드 강제 해제 — 커스텀 드래그와 충돌 방지
            dragStartIdx = -1;
            isDragging = false;
            window.__mdi_dragging = {
              sourcePaths: paths,
              sourceDir: path,
              sourceSide: side,
            };
            // 드래그 시작 커스텀 이벤트 발행
            window.dispatchEvent(new CustomEvent("mdi-drag-start"));
          }
        }
      }
      if (window.__mdi_dragging) {
        window.dispatchEvent(new CustomEvent("mdi-drag-modifier", {
          detail: { ctrlKey: e.ctrlKey, shiftKey: e.shiftKey, altKey: e.altKey },
        }));
      }
    }

    function onWindowMouseUp(e) {
      fileDragStartPos = null;
      // 범위 선택 모드도 강제 초기화 — 다른 패널에서 mouseup 시 handleDragEnd 미호출 방지
      dragStartIdx = -1;
      isDragging = false;

      if (window.__mdi_dragging) {
        // 드롭 커스텀 이벤트 발행 (각 패널이 수신)
        window.dispatchEvent(
          new CustomEvent("mdi-drag-drop", {
            detail: {
              clientX: e.clientX,
              clientY: e.clientY,
              ctrlKey: e.ctrlKey,
              shiftKey: e.shiftKey,
              altKey: e.altKey,
            },
          }),
        );
        window.__mdi_dragging = null;
        window.dispatchEvent(new CustomEvent("mdi-drag-end"));
      }
    }

    window.addEventListener("mousemove", onWindowMouseMove);
    window.addEventListener("mouseup", onWindowMouseUp);
    return () => {
      window.removeEventListener("mousemove", onWindowMouseMove);
      window.removeEventListener("mouseup", onWindowMouseUp);
    };
  });

  // 드래그 시작/종료 이벤트 수신 — 드롭존 표시용
  $effect(() => {
    function onDragStart() {
      isDropZone = true;
      updateDragOperation({});
    }
    function onDragEnd() {
      isDropZone = false;
      dropTargetPath = "";
      dragOperation = "";
    }
    function updateDragOperation(modifiers) {
      const dragging = window.__mdi_dragging;
      if (!dragging?.sourcePaths?.length) return;
      dragOperation = resolveDropOperation({
        sourcePath: dragging.sourcePaths[0],
        targetPath: dropTargetPath || path,
        ...modifiers,
      }).operation;
    }
    function onDragModifier(event) {
      updateDragOperation(event.detail || {});
    }
    window.addEventListener("mdi-drag-start", onDragStart);
    window.addEventListener("mdi-drag-end", onDragEnd);
    window.addEventListener("mdi-drag-modifier", onDragModifier);
    return () => {
      window.removeEventListener("mdi-drag-start", onDragStart);
      window.removeEventListener("mdi-drag-end", onDragEnd);
      window.removeEventListener("mdi-drag-modifier", onDragModifier);
    };
  });

  // 드롭 이벤트 수신 — 마우스 위치가 이 패널 위인지 확인
  $effect(() => {
    async function onDragDrop(e) {
      const detail = e.detail;
      if (!detail || !window.__mdi_dragging) return;

      // .file-list 엘리먼트의 영역 확인
      if (!dropSurfaceEl) return;
      const rect = dropSurfaceEl.getBoundingClientRect();
      const { clientX, clientY, ctrlKey, shiftKey, altKey } = detail;

      // 마우스가 이 패널의 file-list 위에 있는지 확인
      if (
        clientX < rect.left ||
        clientX > rect.right ||
        clientY < rect.top ||
        clientY > rect.bottom
      ) {
        return; // 이 패널 밖에 드롭됨
      }

      const { sourcePaths, sourceDir, sourceSide } = window.__mdi_dragging;
      if (!sourcePaths?.length) return;

      // 드롭 대상 결정: 특정 폴더 위에 호버 중이면 해당 폴더, 아니면 현재 경로
      const destDir = dropTargetPath || path;
      const destName = dropTargetPath
        ? dropTargetPath.split("\\").pop()
        : path.split("\\").pop();

      isDropZone = false;
      dropTargetPath = "";

      // 프로그레스 오버레이 표시
      if (sourceDir === destDir) return;
      const resolution = resolveDropOperation({
        sourcePath: sourcePaths[0],
        targetPath: destDir,
        ctrlKey,
        shiftKey,
        altKey,
      });
      if (resolution.operation === "unsupported") {
        window.__mdi_toast?.(t("linkDropUnsupported"), "warn", 3000);
        return;
      }
      const isMove = resolution.operation === "move";
      const jobId = createFileOperationJobId(isMove ? "move" : "copy", `${tabId}-${side}-drop`);
      if (!beginPaneJob(jobId)) return;
      fileOpJobId = jobId;
      fileOpVisible = true;

      try {
        let result;
        if (isMove) {
          result = await cmd("move_files", {
            jobId,
            sources: sourcePaths,
            destDir: destDir,
            onConflict: "ask",
          });
        } else {
          result = await cmd("copy_files", {
            jobId,
            sources: sourcePaths,
            destDir: destDir,
            onConflict: "ask",
          });
        }
        if (result.success > 0) {
          window.__mdi_toast?.(
            `${isMove ? "📦" : "📋"} ${t("operationDone", { n: result.success, op: t(isMove ? "opMove" : "opCopy") })} → ${destName}`,
            "success",
            3000,
          );
        }
        for (const error of result.errors || []) {
          window.__mdi_toast?.(error, "error", 5000);
        }

        // 양쪽 패널 새로고침 (파일시스템 반영 대기)
        await new Promise((r) => setTimeout(r, 50));
        await doLoadFiles(path);
        // 소스 패널 새로고침 이벤트
        window.dispatchEvent(
          new CustomEvent("mdi-pane-refresh", {
            detail: { path: sourceDir },
          }),
        );
        // 대상 폴더가 하위 폴더인 경우 해당 폴더도 새로고침
        if (destDir !== path) {
          window.dispatchEvent(
            new CustomEvent("mdi-pane-refresh", {
              detail: { path: destDir },
            }),
          );
        }
      } catch (err) {
        window.__mdi_toast?.(`⚠️ ${t("dropFailed", { msg: err })}`, "error", 5000);
      } finally {
        fileOpVisible = false;
        if (fileOpJobId === jobId) fileOpJobId = "";
        finishPaneJob(jobId);
      }
    }

    window.addEventListener("mdi-drag-drop", onDragDrop);
    return () => window.removeEventListener("mdi-drag-drop", onDragDrop);
  });

  // 폴더 행 호버 감지 (드래그 중일 때만)
  function onRowMouseEnter(file) {
    if (!window.__mdi_dragging) return;
    if (file.isDir) {
      dropTargetPath = file.path;
    }
  }
  function onRowMouseLeave(file) {
    if (dropTargetPath === file.path) {
      dropTargetPath = "";
    }
  }

  // 주소바 편집
  async function startEdit() {
    editing = true;
    editValue = path;
    await tick();
    addressInputEl?.focus();
    addressInputEl?.select();
  }

  async function commitEdit() {
    editing = false;
    if (editValue && editValue !== path) {
      await navigateToValidated(editValue);
    }
  }

  function pinCurrentPathToQuickAccess() {
    if (!path) return;
    window.dispatchEvent(
      new CustomEvent("mdi-quick-access-add", {
        detail: { path, label: pathLabel(path) },
      }),
    );
    window.__mdi_toast?.(t("quickAccessAdded", { name: pathLabel(path) }), "success", 2000);
  }

  function ensureSearchScope() {
    return path || "";
  }

  async function runAdvancedSearch() {
    const rootPath = ensureSearchScope();
    const query = searchQuery.trim();
    if (!rootPath) {
      window.__mdi_toast?.(t("searchFolderMissing"), "warn", 2500);
      return;
    }
    if (!query) {
      window.__mdi_toast?.(t("searchQueryMissing"), "warn", 2500);
      return;
    }

    const searchId = `${tabId || "tab"}-${side}-${Date.now()}-${Math.random().toString(16).slice(2)}`;
    activeSearchId = searchId;
    cancelledSearchIds = new Set();
    searchRunning = true;
    searchError = "";
    searchResults = [];
    searchResultTabOpen = true;
    selectedIds = new Set();
    searchProgress = { processed: 0, matched: 0, currentPath: "", done: false };
    saveSearchSession();

    try {
      const searchCriteria = {
        searchId,
        tabId,
        side,
        rootPath,
        query,
        includeSubfolders: searchIncludeSubfolders,
        matchCase: searchMatchCase,
        itemKind: searchItemKind,
        maxResults: Number(searchMaxResults) || 500,
        showHidden: paneViewSettings.showHidden,
      };
      const completion = cmd("search_files", { criteria: searchCriteria });
      saveSearchSession(completion);
      const response = await completion;
      // [v2.1.0-alpha.7] 취소되었거나 새 검색으로 교체된 응답은 현재 결과를 덮어쓰지 않는다.
      if (activeSearchId !== searchId || path !== rootPath || cancelledSearchIds.has(searchId)) return;
      searchResults = response?.results || [];
      searchProgress = { ...searchProgress, matched: searchResults.length, done: true };
      for (const warning of response?.warnings || []) {
        window.__mdi_toast?.(warning, "warn", 4500);
      }
      saveSearchSession(null);
      window.__mdi_toast?.(t("searchCompleteN", { n: searchResults.length }), "success", 2500);
    } catch (err) {
      if (activeSearchId !== searchId || cancelledSearchIds.has(searchId)) return;
      searchError = String(err);
      saveSearchSession(null);
      window.__mdi_toast?.(t("searchFailedShort", { msg: err }), "error", 4000);
    } finally {
      if (activeSearchId === searchId) {
        searchRunning = false;
        cancelledSearchIds = new Set([...cancelledSearchIds].filter((id) => id !== searchId));
        saveSearchSession(null);
      }
    }
  }

  async function cancelAdvancedSearch() {
    const cancelledId = activeSearchId;
    cancelledSearchIds = new Set([cancelledId]);
    await cmd("cancel_search", { searchId: cancelledId });
    searchRunning = false;
    searchProgress = { ...searchProgress, done: true };
    saveSearchSession(null);
  }

  function clearSearchResults() {
    searchResults = [];
    searchResultTabOpen = false;
    searchError = "";
    selectedIds = new Set();
  }

  $effect(() => {
    const listeners = createAsyncListenerGroup();
    listeners.add(listen("search-progress", (event) => {
      const payload = event?.payload || event || {};
      if (!payload.searchId || payload.searchId !== activeSearchId) return;
      searchProgress = {
        processed: payload.processed || 0,
        matched: payload.matched || 0,
        currentPath: payload.currentPath || "",
        done: Boolean(payload.done),
      };
      saveSearchSession();
    }));
    return () => listeners.dispose();
  });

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

  // ═══════════════════════════════════════════════════════════════════
  // [v2.0.0] 파일 작업 — 모든 파괴적 작업은 사용자 확인 필수
  // ═══════════════════════════════════════════════════════════════════

  // [수정] 클립보드를 window 전역에 저장 — 패널 간 공유 가능
  // 각 패널이 독립 $state를 가지면 다른 패널에서 붙여넣기 불가
  function getClipboard() {
    if (!window.__mdi_clipboard)
      window.__mdi_clipboard = { paths: [], mode: "" };
    return window.__mdi_clipboard;
  }
  function setClipboard(paths, mode) {
    window.__mdi_clipboard = { paths, mode };
  }

  // 인라인 이름변경 상태
  let renamingPath = $state("");
  let renameValue = $state("");
  let renameCancelled = false; // [수정] ESC 취소 플래그 — blur에서 커밋 방지

  // 새 폴더 생성 상태
  let creatingFolder = $state(false);
  let newFolderName = $state("");

  // 속성 다이얼로그 상태
  let propsDialog = $state({ visible: false, path: "" });

  // 파일 작업 프로그레스 상태
  let fileOpVisible = $state(false);
  let fileOpJobId = $state("");
  let replayedJobSnapshot = $state(null);

  $effect(() => {
    const activeJobId = paneJobRegistry.active(`${tabId}:${side}`);
    if (!activeJobId) return;
    replayedJobSnapshot = paneJobRegistry.snapshotJob(activeJobId);
    fileOpVisible = true;
    if (activeJobId.startsWith("archive-") || activeJobId.startsWith("extract-")) {
      archiveJobId = activeJobId;
    } else {
      fileOpJobId = activeJobId;
    }
  });

  // 확인 다이얼로그 상태
  let confirmDialog = $state({
    visible: false,
    title: "",
    message: "",
    items: [],
    variant: "danger",
    confirmText: t("delete"),
    action: () => {},
  });

  // 선택된 파일 경로 배열 (반복 사용)
  function getSelectedPaths() {
    return sourceFiles
      .filter((f) => selectedIds.has(itemId(f)))
      .map((f) => f.path);
  }

  // ─── 복사/잘라내기 (전역 클립보드) ──────────────────────────
  function doCopy() {
    const paths = getSelectedPaths();
    if (!paths.length) return;
    setClipboard(paths, "copy");
    window.__mdi_toast?.(`📋 ${t("copiedItems", { n: paths.length })}`, "info", 2000);
  }

  function doCut() {
    const paths = getSelectedPaths();
    if (!paths.length) return;
    setClipboard(paths, "cut");
    window.__mdi_toast?.(`✂️ ${t("cutItems", { n: paths.length })}`, "info", 2000);
  }

  async function transferSelectedToOpposite(mode) {
    const srcPaths = getSelectedPaths();
    if (!srcPaths.length) return;
    if (!oppositePath) {
      window.__mdi_toast?.(t("oppositeFolderFirst"), "warn", 3000);
      return;
    }
    const jobId = createFileOperationJobId(mode, `${tabId}-${side}-opposite`);
    if (!beginPaneJob(jobId)) return;
    fileOpJobId = jobId;
    fileOpVisible = true;
    await new Promise((resolve) => setTimeout(resolve, 100));
    try {
      const command = mode === "move" ? "move_files" : "copy_files";
      const result = await cmd(command, {
        jobId,
        sources: srcPaths,
        destDir: oppositePath,
        onConflict: "ask",
      });
      for (const error of result.errors || []) {
        window.__mdi_toast?.(error, "error", 5000);
      }
      if (result.success > 0) {
        window.__mdi_toast?.(
          t(mode === "move" ? "moveFilesComplete" : "copyFilesComplete", { n: result.success }),
          "success",
          3000,
        );
      }
      if (mode === "move") doLoadFiles(path);
      window.dispatchEvent(new CustomEvent("mdi-pane-refresh", { detail: { path: oppositePath } }));
      notifyTreeRefresh();
    } catch (error) {
      window.__mdi_toast?.(
        t(mode === "move" ? "moveFailedShort" : "copyFailedShort", { msg: error }),
        "error",
        5000,
      );
    } finally {
      fileOpVisible = false;
      if (fileOpJobId === jobId) fileOpJobId = "";
      finishPaneJob(jobId);
    }
  }

  // ─── 붙여넣기 (전역 클립보드에서 읽기) ──────────────────────────────
  async function doPaste() {
    const cb = getClipboard();
    if (!cb.paths.length || !path) return;
    const { paths: srcPaths, mode } = cb;
    const jobId = createFileOperationJobId(mode === "cut" ? "move" : "copy", `${tabId}-${side}-paste`);
    if (!beginPaneJob(jobId)) return;
    fileOpJobId = jobId;

    // 프로그레스 오버레이 표시 (이벤트 리스너가 등록될 시간 확보)
    fileOpVisible = true;
    // 리스너 등록을 위한 틱 대기 — $effect → listen 완료 보장
    await new Promise((r) => setTimeout(r, 100));

    try {
      let result;
      if (mode === "cut") {
        result = await cmd("move_files", {
          jobId,
          sources: srcPaths,
          destDir: path,
          onConflict: "ask",
        });
        // 부분 실패·취소 시 재시도할 원본은 cut 클립보드에 남긴다.
        const { remaining } = partitionOperationPaths(srcPaths, result);
        setClipboard(remaining, remaining.length ? "cut" : "");
      } else {
        result = await cmd("copy_files", {
          jobId,
          sources: srcPaths,
          destDir: path,
          onConflict: "ask",
        });
      }

      // 프로그레스 숨김
      // 결과 알림
      if (result.errors.length) {
        for (const e of result.errors) {
          window.__mdi_toast?.(e, "error", 5000);
        }
      }
      if (result.success > 0) {
        const action = mode === "cut" ? t("opMove") : t("opCopy");
        window.__mdi_toast?.(
          `✅ ${t("operationDone", { n: result.success, op: action })} (${formatSize(result.totalBytes)})`,
          "success",
          3000,
        );
      }
      if (result.skipped > 0) {
        window.__mdi_toast?.(`⏭ ${t("skippedItems", { n: result.skipped })}`, "warn", 3000);
      }

      // 파일 목록 + 트리 새로고침
      // [v2.1.0-alpha.7] 검색 결과의 오래된 경로를 재사용하지 않도록 파일 변경 뒤 결과 탭을 닫는다.
      clearSearchResults();
      doLoadFiles(path);
      notifyTreeRefresh();
    } catch (e) {
      window.__mdi_toast?.(`⚠️ ${t("pasteFailed", { msg: e })}`, "error", 5000);
    } finally {
      fileOpVisible = false;
      if (fileOpJobId === jobId) fileOpJobId = "";
      finishPaneJob(jobId);
    }
  }

  // ─── 삭제 (확인 다이얼로그 필수) ───────────────────────
  function doDeleteRequest() {
    if (paneJobRegistry.active(`${tabId}:${side}`)) return;
    const paths = getSelectedPaths();
    if (!paths.length) return;

    // 파일명만 추출하여 표시
    const names = paths.map((p) => p.split("\\").pop() || p);

    confirmDialog = {
      visible: true,
      title: t("deleteItemsTitle", { n: paths.length }),
      message: t("recycleConfirm"),
      items: names,
      variant: "danger",
      confirmText: `🗑 ${t("deleteN", { n: paths.length })}`,
      action: () => doDeleteConfirmed(paths),
    };
  }

  async function doDeleteConfirmed(paths) {
    if (paneJobRegistry.active(`${tabId}:${side}`)) return;
    try {
      const result = await cmd("delete_items", { paths });

      if (result.errors.length) {
        for (const e of result.errors) {
          window.__mdi_toast?.(e, "error", 5000);
        }
      }
      if (result.success > 0) {
        window.__mdi_toast?.(
          `🗑 ${t("deleteCompleteN", { n: result.success })}`,
          "success",
          3000,
        );
      }

      selectedIds = new Set();
      clearSearchResults();
      doLoadFiles(path);
      notifyTreeRefresh();
    } catch (e) {
      window.__mdi_toast?.(`⚠️ ${t("deleteFailedShort", { msg: e })}`, "error", 5000);
    }
  }

  // ─── 이름변경 (인라인 편집) ────────────────────────────
  // [수정] ESC → 취소 시 blur 이벤트에서 커밋하지 않도록 플래그 관리
  function startRename() {
    if (paneJobRegistry.active(`${tabId}:${side}`)) return;
    const paths = getSelectedPaths();
    if (paths.length !== 1) return;
    const file = sourceFiles.find((f) => f.path === paths[0]);
    if (!file) return;
    renamingPath = file.path;
    renameValue = file.name;
    renameCancelled = false;
  }

  async function commitRename() {
    if (paneJobRegistry.active(`${tabId}:${side}`)) return;
    // ESC로 취소된 경우 커밋하지 않음
    if (renameCancelled) {
      renamingPath = "";
      renameValue = "";
      renameCancelled = false;
      return;
    }
    if (!renamingPath || !renameValue.trim()) {
      renamingPath = "";
      return;
    }

    // 원본 이름과 동일하면 무시
    const origFile = sourceFiles.find((f) => f.path === renamingPath);
    if (origFile && origFile.name === renameValue.trim()) {
      renamingPath = "";
      return;
    }

    try {
      await cmd("rename_item", {
        path: renamingPath,
        newName: renameValue.trim(),
      });
      window.__mdi_toast?.(`✏️ ${t("renameComplete")}`, "success", 2000);
      renamingPath = "";
      clearSearchResults();
      doLoadFiles(path);
      notifyTreeRefresh();
    } catch (e) {
      window.__mdi_toast?.(`${e}`, "error", 4000);
      renamingPath = "";
    }
  }

  function cancelRename() {
    renameCancelled = true;
    renamingPath = "";
    renameValue = "";
  }

  // ─── 새 폴더 생성 ─────────────────────────────────────
  function startCreateFolder() {
    if (paneJobRegistry.active(`${tabId}:${side}`)) return;
    creatingFolder = true;
    newFolderName = t("newFolder");
  }

  async function commitCreateFolder() {
    if (paneJobRegistry.active(`${tabId}:${side}`)) return;
    if (!newFolderName.trim() || !path) {
      creatingFolder = false;
      return;
    }

    try {
      await cmd("create_directory", {
        parentPath: path,
        name: newFolderName.trim(),
      });
      window.__mdi_toast?.(
        `📁 ${t("folderCreatedName", { name: newFolderName.trim() })}`,
        "success",
        2000,
      );
      creatingFolder = false;
      newFolderName = "";
      doLoadFiles(path);
      notifyTreeRefresh();
    } catch (e) {
      window.__mdi_toast?.(`${e}`, "error", 4000);
      creatingFolder = false;
    }
  }

  // ─── 압축 및 공유 (Phase 4F) ──────────────────────────
  function showArchiveResult(result, successKey) {
    if (result?.cancelled) window.__mdi_toast?.(t("scanCancelled"), "info", 3000);
    else if (!result || result.partial || result.skipped || result.errors?.length) {
      window.__mdi_toast?.(t("skippedItems", { n: (result?.skipped || 0) + (result?.partial || 0) }), "warn", 4000);
    } else window.__mdi_toast?.(t(successKey), "success", 2000);
    for (const error of result?.errors || []) window.__mdi_toast?.(String(error), "error", 5000);
  }

  async function doCompress() {
    const paths = getSelectedPaths();
    if (!paths.length || !path) return;

    const targetZip = `${path}\\archive.zip`;
    const jobId = `archive-${tabId || "tab"}-${side}-${Date.now()}-${Math.random().toString(16).slice(2)}`;
    if (!beginPaneJob(jobId)) return;
    archiveJobId = jobId;
    fileOpVisible = true;
    window.__mdi_toast?.(`📦 ${t("compressing")}`, "info", 2000);
    try {
      const result = await cmd("compress_files", { jobId, sources: paths, targetZip });
      showArchiveResult(result, "compressComplete");
      doLoadFiles(path);
      notifyTreeRefresh();
    } catch (e) {
      window.__mdi_toast?.(`⚠️ ${t("compressFailed", { msg: e })}`, "error", 4000);
    } finally {
      fileOpVisible = false;
      if (archiveJobId === jobId) archiveJobId = "";
      finishPaneJob(jobId);
    }
  }

  async function doExtract() {
    const paths = getSelectedPaths();
    if (paths.length !== 1 || !path || !/\.zip$/i.test(paths[0])) return;

    const zipPath = paths[0];
    const jobId = `extract-${tabId || "tab"}-${side}-${Date.now()}-${Math.random().toString(16).slice(2)}`;
    if (!beginPaneJob(jobId)) return;
    archiveJobId = jobId;
    fileOpVisible = true;
    window.__mdi_toast?.(`📦 ${t("extracting")}`, "info", 2000);
    try {
      const result = await cmd("extract_zip", { jobId, zipPath, destDir: path });
      showArchiveResult(result, "extractComplete");
      doLoadFiles(path);
      notifyTreeRefresh();
    } catch (e) {
      window.__mdi_toast?.(`⚠️ ${t("extractFailed", { msg: e })}`, "error", 4000);
    } finally {
      fileOpVisible = false;
      if (archiveJobId === jobId) archiveJobId = "";
      finishPaneJob(jobId);
    }
  }

  async function doShowInExplorer() {
    const paths = getSelectedPaths();
    if (paths.length !== 1) return;

    try {
      await cmd("open_in_explorer", { path: paths[0] });
    } catch (e) {
      window.__mdi_toast?.(`⚠️ ${t("showExplorerFailed", { msg: e })}`, "error", 4000);
    }
  }

  // ─── 트리 갱신 알림 ────────────────────────────────────
  // 파일 작업 후 FolderTree가 수신하여 하위 디렉토리 캐시 무효화
  function notifyTreeRefresh() {
    window.dispatchEvent(
      new CustomEvent("mdi-tree-refresh", { detail: { path } }),
    );
  }

  // ─── 마우스 사이드 버튼 (뒤로/앞으로) ──────────────────
  function handleMouseNav(e) {
    // button 3 = 뒤로, button 4 = 앞으로 (마우스 측면 버튼)
    if (e.button === 3) {
      e.preventDefault();
      goBack();
    } else if (e.button === 4) {
      e.preventDefault();
      goForward();
    }
  }

  // ─── 키보드 단축키 ────────────────────────────────────
  function handleKeydown(e) {
    if (!isActive) return;
    if (isEditableShortcutTarget(e.target) || isModalShortcutSuspended()) return;
    // 인라인 편집 중에는 단축키 비활성화
    if (editing || renamingPath || creatingFolder) return;
    const key = e.key.toLowerCase();
    if (paneJobRegistry.active(`${tabId}:${side}`) && (key === "delete" || key === "f2" || (e.ctrlKey && ["v", "x", "n"].includes(key)))) {
      e.preventDefault();
      return;
    }
    const paneShortcut = resolvePaneShortcut(e);
    if (paneShortcut) {
      e.preventDefault();
      if (paneShortcut === "focus-address") startEdit();
      else if (paneShortcut === "navigate-back") goBack();
      else if (paneShortcut === "navigate-forward") goForward();
      else if (paneShortcut === "navigate-up") goUp();
      else if (paneShortcut === "focus-search") searchInputEl?.focus();
      else if (paneShortcut === "properties") {
        const paths = getSelectedPaths();
        propsDialog = { visible: true, path: paths.length === 1 ? paths[0] : path };
      } else if (paneShortcut === "toggle-preview") {
        onViewSettingsChange({ showPreview: !paneViewSettings.showPreview });
      } else if (paneShortcut === "new-folder") startCreateFolder();
      return;
    }

    if (e.ctrlKey && key === "c") {
      e.preventDefault();
      doCopy();
    } else if (e.ctrlKey && key === "x") {
      e.preventDefault();
      doCut();
    } else if (e.ctrlKey && key === "v") {
      e.preventDefault();
      doPaste();
    } else if (e.key === "Delete") {
      e.preventDefault();
      doDeleteRequest();
    } else if (e.key === "F2") {
      e.preventDefault();
      startRename();
    } else if (e.key === "F5") {
      e.preventDefault();
      doLoadFiles(path);
    } else if (e.key === "Escape") {
      selectedIds = new Set();
    } else if (e.ctrlKey && key === "a") {
      e.preventDefault();
      selectedIds = new Set(displayFiles.map((f) => itemId(f)));
    }
  }

  // ─── 우클릭 컨텍스트 메뉴 ──────────────────────────────
  function handleContextMenu(e) {
    e.preventDefault();

    const menuItems = [
      { icon: "📋", label: t("copy"), shortcut: "Ctrl+C", action: doCopy },
      { icon: "✂️", label: t("cut"), shortcut: "Ctrl+X", action: doCut },
      { icon: "📋", label: t("paste"), shortcut: "Ctrl+V", action: doPaste },
      {
        icon: "➡️",
        label: t("copyOpposite"),
        shortcut: "",
        action: () => transferSelectedToOpposite("copy"),
      },
      {
        icon: "📦",
        label: t("moveOpposite"),
        shortcut: "",
        action: () => transferSelectedToOpposite("move"),
      },
      { separator: true },
      { icon: "🗑", label: t("delete"), shortcut: "Del", action: doDeleteRequest },
      { icon: "✏️", label: t("rename"), shortcut: "F2", action: startRename },
      { separator: true },
      {
        icon: "📁",
        label: t("newFolder"),
        shortcut: "Ctrl+Shift+N",
        action: startCreateFolder,
      },
      {
        icon: "🔄",
        label: t("refresh"),
        shortcut: "F5",
        action: () => doLoadFiles(path),
      },
      { separator: true },
      {
        icon: "📦",
        label: t("zipCompress"),
        shortcut: "",
        action: doCompress,
      },
      {
        icon: "📂",
        label: t("zipExtract"),
        disabled: selectedFiles.length !== 1 || selectedFiles[0]?.isDir || !/\.zip$/i.test(selectedFiles[0]?.name || ""),
        shortcut: "",
        action: doExtract,
      },
      {
        icon: "📤",
        label: t("showInExplorer"),
        shortcut: "",
        action: doShowInExplorer,
      },
      { separator: true },
      {
        icon: "🔍",
        label: t("scanThis"),
        shortcut: "",
        action: () => {
          // [v2.0.0-alpha.3] 선택된 폴더가 있으면 해당 폴더, 없으면 현재 경로 기준
          const paths = getSelectedPaths();
          const selFile =
            paths.length === 1 ? sourceFiles.find((f) => f.path === paths[0]) : null;
          const scanTarget = selFile && selFile.isDir ? selFile.path : path;
          if (scanTarget) {
            window.__mdi_startScan?.(scanTarget, side);
          } else {
            window.__mdi_toast?.(t("scanFolderMissing"), "warn", 2000);
          }
        },
      },
      { separator: true },
      {
        icon: "📊",
        label: t("properties"),
        shortcut: "",
        action: () => {
          const paths = getSelectedPaths();
          if (paths.length === 1) {
            propsDialog = { visible: true, path: paths[0] };
          } else if (paths.length === 0 && path) {
            // 선택 없으면 현재 폴더 속성
            propsDialog = { visible: true, path };
          } else {
            window.__mdi_toast?.(
              t("singlePropertyOnly"),
              "warn",
              2000,
            );
          }
        },
      },
    ];

    window.__mdi_ctxmenu?.(e, menuItems);
  }

  // 외부에서 접근 가능한 파일 작업 API (리본/메뉴용)
  // window 전역에 등록하여 Ribbon/MenuBar에서 호출 가능
  $effect(() => {
    if (!isActive) return;
    return commandRouter.register(
      { tabId, side, view: "files" },
      {
        copy: doCopy,
        cut: doCut,
        paste: doPaste,
        delete: doDeleteRequest,
        rename: startRename,
        newFolder: startCreateFolder,
        refresh: () => doLoadFiles(path),
        getClipboard,
        getSelectedCount: () => selectedIds.size,
        // [v2.1.0-alpha.4] 리본/메뉴가 활성 패널 보기 상태를 조회·갱신할 수 있는 확장점
        getViewSettings: () => paneViewSettings,
        updateViewSettings: (patch) => onViewSettingsChange(patch),
      },
    );
  });
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="file-pane"
  class:view-details={paneViewSettings.mode === "details"}
  class:view-list={paneViewSettings.mode === "list"}
  class:view-icons={paneViewSettings.mode === "icons"}
  onmouseup={handleMouseNav}
>
  <!-- 주소바 -->
  <div class="addr-bar">
    <button
      class="nav-btn"
      onclick={goBack}
      disabled={!historyBack.length}
      title={t("back")}>←</button
    >
    <button
      class="nav-btn"
      onclick={goForward}
      disabled={!historyForward.length}
      title={t("forward")}>→</button
    >
    <button class="nav-btn" onclick={goUp} title={t("up")}>↑</button>

    {#if editing}
      <input
        type="text"
        class="addr-input"
        aria-label={t("pathLabel")}
        bind:this={addressInputEl}
        bind:value={editValue}
        onkeydown={(e) => {
          if (e.key === "Enter") commitEdit();
          if (e.key === "Escape") editing = false;
        }}
        onblur={commitEdit}
      />
    {:else}
      <div class="addr-display breadcrumb-bar" onclick={startEdit} title={path || "—"}>
        {#if breadcrumbs.length}
          {#each breadcrumbs as crumb, index}
            <button
              type="button"
              class="breadcrumb-segment"
              class:last={index === breadcrumbs.length - 1}
              onclick={(e) => {
                e.stopPropagation();
                void navigateToValidated(crumb.path);
              }}
              title={crumb.path}
            >{crumb.label}</button>
            {#if index < breadcrumbs.length - 1}
              <span class="breadcrumb-separator">›</span>
            {/if}
          {/each}
        {:else}
          <span class="breadcrumb-empty">—</span>
        {/if}
      </div>
    {/if}

    <button
      class="nav-btn quick-pin-btn"
      onclick={pinCurrentPathToQuickAccess}
      disabled={!path}
      title={t("addCurrentQuickAccess")}>★</button
    >
    <button
      class="nav-btn advanced-search-toggle"
      onclick={() => (searchPanelOpen = !searchPanelOpen)}
      disabled={!path}
      title={t("advancedSearch")}>{t("search")}</button
    >

    <input
      type="text"
      class="search-input"
      placeholder="🔍"
      aria-label={t("search")}
      bind:value={search}
      bind:this={searchInputEl}
    />
  </div>

  {#if searchPanelOpen}
    <section class="advanced-search-panel" aria-label={t("advancedSearch")}>
      <div class="search-row">
        <input
          type="text"
          class="advanced-search-input"
          placeholder={t("currentFolderSearch")}
          bind:value={searchQuery}
          onkeydown={(e) => {
            if (e.key === "Enter") runAdvancedSearch();
          }}
        />
        <select bind:value={searchItemKind} disabled={searchRunning} title={t("searchKind")}>
          <option value="all">{t("all")}</option>
          <option value="file">{t("fileKind")}</option>
          <option value="folder">{t("folderKind")}</option>
        </select>
        <input
          class="max-results"
          type="number"
          min="1"
          max="5000"
          bind:value={searchMaxResults}
          disabled={searchRunning}
          title={t("maxResults")}
        />
        <button onclick={runAdvancedSearch} disabled={searchRunning || !path}>{t("search")}</button>
        {#if searchRunning}
          <button onclick={cancelAdvancedSearch}>{t("cancel")}</button>
        {/if}
      </div>
      <div class="search-options">
        <label><input type="checkbox" bind:checked={searchIncludeSubfolders} disabled={searchRunning} /> {t("includeSubfolders")}</label>
        <label><input type="checkbox" bind:checked={searchMatchCase} disabled={searchRunning} /> {t("matchCase")}</label>
        <span class="search-scope" title={ensureSearchScope()}>{t("scope")} {ensureSearchScope() || "—"}</span>
      </div>
      <div class="search-status" role="status" aria-live="polite">
        {#if searchRunning}
          {t("searchingStatus", { processed: searchProgress.processed, matched: searchProgress.matched })} · {searchProgress.currentPath}
        {:else if searchError}
          <span class="error">{searchError}</span>
        {:else if searchResultTabOpen}
          {t("resultsShown", { n: searchResults.length })}
        {:else}
          {t("enterSearchCriteria")}
        {/if}
      </div>
    </section>
  {/if}

  {#if searchResultTabOpen}
    <div class="result-tabs" role="group" aria-label={t("searchResults")}>
      <button class:active={searchResultTabOpen} title={activeSearchId}>{t("searchResults")} ({searchResults.length})</button>
      <button class="close-result" onclick={clearSearchResults} title={t("closeSearchResults")}>{t("close")}</button>
    </div>
  {/if}

  <!-- 파일 목록 및 미리보기 묶음 레이아웃 -->
  <div class="pane-content-wrapper">
    <div class="list-section" class:drop-zone-active={isDropZone} bind:this={dropSurfaceEl}>
      {#if isDropZone && dragOperation}
        <div id="mdi-drop-operation-badge" class="drop-operation-badge" role="status" aria-live="polite">
          {dragOperation === "move"
            ? t("opMove")
            : dragOperation === "copy"
              ? t("opCopy")
              : t("linkDropUnsupported")}
        </div>
      {/if}
      {#if paneViewSettings.mode === "icons"}
        <GalleryView
          automationPrefix={`mdi-file-${tabId}-${side}`}
          files={displayFiles}
          selectedIds={selectedIds}
          onItemClick={handleItemClick}
          onItemDblClick={enterFolder}
          onContextMenu={handleContextMenu}
          showItemCheckboxes={paneViewSettings.showItemCheckboxes}
          onCheckboxChange={toggleCheckboxSelection}
          onItemMouseDown={onFileMouseDown}
          onItemMouseEnter={onRowMouseEnter}
          onItemMouseLeave={onRowMouseLeave}
        />
      {:else}
        <!-- 파일 목록 헤더 -->
        <div class="file-header">
          {#if paneViewSettings.showItemCheckboxes}
            <div class="col col-check"></div>
          {/if}
          <button type="button" class="col col-name sort-header" aria-pressed={sortBy === "name"} onclick={() => toggleSort("name")}>
            {t("colName")}{sortIcon("name")}
          </button>
          <button type="button" class="col col-size sort-header" aria-pressed={sortBy === "size"} onclick={() => toggleSort("size")}>
            {t("colSize")}{sortIcon("size")}
          </button>
          <button type="button" class="col col-date sort-header" aria-pressed={sortBy === "date"} onclick={() => toggleSort("date")}>
            {t("colDate")}{sortIcon("date")}
          </button>
          <button type="button" class="col col-type sort-header" aria-pressed={sortBy === "type"} onclick={() => toggleSort("type")}>
            {t("colType")}{sortIcon("type")}
          </button>
        </div>

        <!-- [v2.0.0-alpha.3] 가상 스크롤 파일 목록 -->
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div
          class="file-list"
          role="listbox"
          aria-multiselectable="true"
          aria-label={t("file")}
          aria-busy={loading}
          bind:this={listEl}
          onscroll={onListScroll}
          oncontextmenu={handleContextMenu}
        >
          {#if loading}
            <div class="file-empty">{t("loading")}</div>
          {:else if !path}
            <div class="file-empty">{t("selectFolder")}</div>
          {:else if displayFiles.length === 0 && !creatingFolder}
            <div class="file-empty">{t("emptyFolder")}</div>
          {:else}
            <!-- 새 폴더 생성 행 -->
            {#if creatingFolder}
              <div class="file-row creating">
                <div class="col col-name">
                  <span class="file-icon">📁</span>
                  <input
                    type="text"
                    class="inline-input"
                    bind:value={newFolderName}
                    onkeydown={(e) => {
                      if (e.key === "Enter") commitCreateFolder();
                      if (e.key === "Escape") {
                        creatingFolder = false;
                      }
                    }}
                    onblur={commitCreateFolder}
                  />
                </div>
                <div class="col col-size"></div>
                <div class="col col-date"></div>
                <div class="col col-type">{t("folder")}</div>
              </div>
            {/if}

            <!-- 가상 스크롤 컨테이너: 전체 높이를 확보하고 보이는 부분만 렌더링 -->
            <div class="virtual-spacer" style="height: {virtualRange.totalHeight}px;">
              <div
                class="virtual-viewport"
                style="transform: translateY({virtualRange.offsetY}px);"
              >
                {#each visibleFiles as file, i}
                  {@const idx = virtualRange.startIdx + i}
                  <div
                    id={`mdi-file-${tabId}-${side}-${idx}`}
                    class="file-row"
                    role="option"
                    aria-label={file.name}
                    aria-description={file.isDir ? t("folder") : formatSize(file.size || 0)}
                    aria-selected={selectedIds.has(itemId(file))}
                    aria-posinset={idx + 1}
                    aria-setsize={displayFiles.length}
                    tabindex={idx === focusedIndex ? 0 : -1}
                    data-file-index={idx}
                    onkeydown={(event) => handleFileKeydown(file, idx, event)}
                    class:selected={selectedIds.has(itemId(file))}
                    class:cut={getClipboard().mode === "cut" &&
                      getClipboard().paths.includes(file.path)}
                    class:drop-target={dropTargetPath === file.path}
                    onclick={(e) => handleItemClick(file, e)}
                    ondblclick={() => enterFolder(file)}
                    onmousedown={(e) => {
                      handleDragStart(e, idx);
                      onFileMouseDown(e, file);
                    }}
                    onmousemove={(e) => handleDragMove(e, idx)}
                    onmouseup={handleDragEnd}
                    onmouseenter={() => onRowMouseEnter(file)}
                    onmouseleave={() => onRowMouseLeave(file)}
                  >
                    {#if paneViewSettings.showItemCheckboxes}
                      <div class="col col-check">
                        <input
                          type="checkbox"
                          class="item-checkbox"
                          checked={selectedIds.has(itemId(file))}
                          onclick={(e) => e.stopPropagation()}
                          onchange={(e) => toggleCheckboxSelection(file, e.currentTarget.checked)}
                          title={t("selectItem")}
                        />
                      </div>
                    {/if}
                    <div class="col col-name">
                      <span class="file-icon"
                        >{file.isDir ? "📁" : getFileIcon(file.name)}</span
                      >
                      {#if renamingPath === file.path}
                        <input
                          type="text"
                          class="inline-input"
                          bind:value={renameValue}
                          use:autoFocusSelect
                          onkeydown={(e) => {
                            if (e.key === "Enter") commitRename();
                            if (e.key === "Escape") cancelRename();
                          }}
                          onblur={commitRename}
                        />
                      {:else}
                        <span class="file-name" title={file.name}>{displayName(file)}</span>
                        {#if searchResultTabOpen}
                          <span class="result-path" title={file.path}>{file.path}</span>
                        {/if}
                      {/if}
                    </div>
                    <div class="col col-size">
                      {file.isDir ? "" : formatSize(file.size || 0)}
                    </div>
                    <div class="col col-date">{file.date || ""}</div>
                    <div class="col col-type">
                      {displayType(file)}
                    </div>
                  </div>
                {/each}
              </div>
            </div>
          {/if}
        </div>
      {/if}
    </div>

    {#if paneViewSettings.showPreview}
      <div class="preview-section">
        <PreviewPane selectedItems={selectedFiles} />
      </div>
    {/if}
  </div>

  <!-- 패널 하단 상태줄 -->
  <div class="pane-status">
    <span>{displayFiles.length} {t("items")}</span>
    <span>│</span>
    <span>{selectionSummary.count} {t("selected")}</span>
    <span>│</span>
    <span>{formatSize(selectionSummary.size)}</span>
    {#if getClipboard().paths.length}
      <span>│</span>
      <span class="clipboard-indicator">
        {getClipboard().mode === "cut" ? "✂️" : "📋"}
        {getClipboard().paths.length}
      </span>
    {/if}
  </div>

  <!-- 작업 진행 UI는 각 패널 안에 머물러 반대쪽 패널의 독립 작업을 막지 않는다. -->
  <FileOpProgress bind:visible={fileOpVisible} {archiveJobId} {fileOpJobId} />
  {#if replayedJobSnapshot}
    <span
      id={`mdi-job-replay-${tabId}-${side}`}
      class="sr-only"
      role="status"
      aria-label={`${replayedJobSnapshot.jobId};${replayedJobSnapshot.progress?.bytesDone || 0}/${replayedJobSnapshot.progress?.totalBytes || 0};cancelling=${replayedJobSnapshot.cancelling}`}
    >job replay</span>
  {/if}
</div>

<!-- 전역 키보드 이벤트 수신 -->
<svelte:window onkeydown={handleKeydown} />

<!-- 확인 다이얼로그 (정적 임포트 — 동적 import 패닉 방지) -->
<ConfirmDialog
  bind:visible={confirmDialog.visible}
  title={confirmDialog.title}
  message={confirmDialog.message}
  items={confirmDialog.items}
  variant={confirmDialog.variant}
  confirmText={confirmDialog.confirmText}
  onConfirm={confirmDialog.action}
/>

<!-- 속성 다이얼로그 -->
<PropertiesDialog
  bind:visible={propsDialog.visible}
  itemPath={propsDialog.path}
/>

<style>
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
  .file-pane {
    position: relative;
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
  .breadcrumb-bar {
    display: flex;
    align-items: center;
    gap: 2px;
    padding: 1px 4px;
  }
  .breadcrumb-segment {
    height: 20px;
    padding: 0 6px;
    border: 1px solid transparent;
    background: transparent;
    color: var(--text-primary);
    font-size: var(--font-size);
    border-radius: 3px;
    max-width: 160px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .breadcrumb-segment:hover {
    background: var(--bg-hover);
    border-color: var(--border-subtle);
  }
  .breadcrumb-segment.last {
    color: var(--text-bright);
    font-weight: 500;
  }
  .breadcrumb-separator,
  .breadcrumb-empty {
    color: var(--text-muted);
    flex-shrink: 0;
  }
  .quick-pin-btn {
    color: var(--accent);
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
  .sort-header {
    align-self: stretch;
    border: 0;
    border-radius: 0;
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  /* ── 파일 행 ── */
  .file-list {
    flex: 1;
    overflow-y: auto;
    overflow-x: hidden;
    position: relative; /* 가상 스크롤 기준점 */
  }

  /* [v2.0.0-alpha.3] 가상 스크롤 — 전체 높이 확보 + 보이는 부분만 렌더링 */
  .virtual-spacer {
    position: relative;
    width: 100%;
  }
  .virtual-viewport {
    position: absolute;
    top: 0;
    left: 0;
    width: 100%;
    will-change: transform;
  }
  .file-row {
    display: flex;
    align-items: center;
    height: var(--row-h);
    cursor: pointer;
    border-bottom: 1px solid transparent;
    user-select: none; /* 드래그 선택 시 텍스트 선택 방지 */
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
  .col-check {
    width: 28px;
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 0 4px;
  }
  .item-checkbox {
    width: 14px;
    height: 14px;
    accent-color: var(--accent);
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

  /* ── [v2.0.0] 인라인 입력 (이름변경/새 폴더) ── */
  .inline-input {
    flex: 1;
    min-width: 0;
    height: 22px;
    padding: 0 4px;
    background: #1a1a2e;
    border: 1px solid #4a9eff;
    border-radius: 2px;
    color: #fff;
    font-size: var(--font-size);
    font-family: inherit;
    outline: none;
  }
  .inline-input:focus {
    box-shadow: 0 0 0 1px #4a9eff40;
  }

  /* ── [v2.0.0-alpha.3] 드래그 & 드롭 — 드롭존 하이라이트 ── */
  .drop-zone-active {
    background: rgba(74, 158, 255, 0.06);
    outline: 2px dashed var(--accent);
    outline-offset: -2px;
  }
  .drop-operation-badge {
    position: sticky;
    top: 6px;
    z-index: 4;
    width: max-content;
    margin: 0 8px 0 auto;
    padding: 3px 8px;
    border: 1px solid var(--accent);
    border-radius: 4px;
    background: var(--bg-elevated);
    color: var(--text-bright);
    font-size: var(--font-size-xs);
  }
  .file-row.drop-target {
    background: rgba(74, 158, 255, 0.15) !important;
    outline: 1px solid var(--accent);
    outline-offset: -1px;
  }

  /* ── [v2.0.0] 잘라내기 상태 — 반투명 표시 ── */
  .file-row.cut {
    opacity: 0.5;
  }

  /* ── [v2.0.0] 새 폴더 생성 행 강조 ── */
  .file-row.creating {
    background: rgba(74, 158, 255, 0.1);
    border-bottom: 1px solid #4a9eff40;
  }

  /* ── [v2.0.0] 클립보드 인디케이터 ── */
  .clipboard-indicator {
    color: #4a9eff;
    font-weight: 500;
  }

  /* [v2.1.0-alpha.4] Phase 4A 보기 모드 — 같은 데이터 계약을 유지하고 표현만 전환한다. */
  .file-pane.view-list .col-size,
  .file-pane.view-list .col-date,
  .file-pane.view-list .col-type {
    display: none;
  }

  .file-pane.view-icons .file-header {
    display: none;
  }
  .file-pane.view-icons .file-row {
    height: 48px;
    gap: 8px;
    border: 1px solid transparent;
    border-radius: var(--radius);
  }
  .file-pane.view-icons .col-check {
    position: absolute;
    top: 4px;
    left: 4px;
    width: auto;
    height: auto;
  }
  .file-pane.view-icons .col-name {
    width: 100%;
    padding: 0 10px;
  }
  .file-pane.view-icons .file-icon {
    font-size: 22px;
  }
  .file-pane.view-icons .file-name {
    width: 100%;
  }
  .file-pane.view-icons .col-size,
  .file-pane.view-icons .col-date,
  .file-pane.view-icons .col-type {
    display: none;
  }

  /* [v2.1.0-alpha.6] Phase 4C 고급 검색 패널 및 결과 탭 */
  .advanced-search-panel {
    padding: 8px 10px;
    border-bottom: 1px solid var(--border, #d0d7de);
    background: var(--panel-subtle, #f6f8fa);
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .search-row {
    display: flex;
    gap: 6px;
    align-items: center;
  }

  .advanced-search-input {
    flex: 1;
    min-width: 120px;
  }

  .max-results {
    width: 72px;
  }

  .search-options {
    display: flex;
    gap: 12px;
    align-items: center;
    font-size: 12px;
    color: var(--muted, #57606a);
  }

  .search-scope {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .search-status {
    font-size: 12px;
    color: var(--muted, #57606a);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .search-status .error {
    color: #b42318;
  }

  .result-tabs {
    display: flex;
    gap: 4px;
    padding: 4px 8px;
    border-bottom: 1px solid var(--border, #d0d7de);
    background: var(--panel, #ffffff);
  }

  .result-tabs button.active {
    font-weight: 700;
    background: var(--accent-subtle, #ddf4ff);
  }

  .result-tabs .close-result {
    margin-left: auto;
  }

  .result-path {
    display: block;
    margin-top: 2px;
    font-size: 11px;
    color: var(--muted, #57606a);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* [v2.1.0-alpha.7] Phase 4D 미리보기 패널 레이아웃 */
  .pane-content-wrapper {
    flex: 1;
    display: flex;
    flex-direction: row;
    min-height: 0;
    width: 100%;
  }

  .list-section {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
    height: 100%;
  }

  .preview-section {
    width: 280px;
    height: 100%;
    flex-shrink: 0;
  }
</style>
