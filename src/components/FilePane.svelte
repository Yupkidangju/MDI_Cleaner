<!-- [v2.0.0] FilePane.svelte — 개별 파일 패널 (주소바 + 파일목록 + 상태바) -->
<!-- [v2.0.0] 읽기 전용 path prop + onNavigate 콜백 패턴 -->
<script>
  import { cmd } from "../lib/tauri.js";
  import { t } from "../lib/i18n.svelte.js";
  import { formatSize, getFileIcon } from "../lib/utils.js";
  import ConfirmDialog from "./ConfirmDialog.svelte";
  import PropertiesDialog from "./PropertiesDialog.svelte";
  import FileOpProgress from "./FileOpProgress.svelte";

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
  let { path = "", side, isActive, onNavigate } = $props();

  // 로컬 파일 목록 및 선택 상태
  let files = $state([]);
  let selectedIds = $state(new Set());
  let lastAnchor = $state(-1); // [수정] Shift 범위선택 앵커 인덱스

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

  // ═══ [v2.0.0-alpha.3] 가상 스크롤 ═══════════════════════════════
  // 행 높이: CSS --row-h (28px) 기준
  const ROW_H = 28;
  const OVERSCAN = 10; // 위아래 오버스캔 버퍼 행 수
  let scrollTop = $state(0);
  let viewportHeight = $state(400);
  let listEl = $state(null); // .file-list DOM 참조

  // 스크롤 이벤트 핸들러
  function onListScroll(e) {
    scrollTop = e.target.scrollTop;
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

  // ═══ [v2.0.0-alpha.3] 가상 스크롤 — displayFiles 기반 계산 ═══
  // 표시할 행 범위 계산 (스크롤 위치 + 뷰포트 높이 기반)
  let virtualRange = $derived.by(() => {
    const totalItems = displayFiles.length;
    const totalHeight = totalItems * ROW_H;
    const startIdx = Math.max(0, Math.floor(scrollTop / ROW_H) - OVERSCAN);
    const endIdx = Math.min(
      totalItems,
      Math.ceil((scrollTop + viewportHeight) / ROW_H) + OVERSCAN,
    );
    const offsetY = startIdx * ROW_H;
    return { startIdx, endIdx, totalHeight, offsetY };
  });

  // 보이는 파일만 슬라이스
  let visibleFiles = $derived(
    displayFiles.slice(virtualRange.startIdx, virtualRange.endIdx),
  );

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

  // ─── 파일 선택 핸들러 (Shift 범위선택 지원) ─────────────
  // [수정] lastAnchor 기반 Shift 범위선택 알고리즘
  // Shift 유지 중 클릭하면 앵커~클릭점 범위가 갱신됨
  function handleItemClick(file, e) {
    const id = file.path || file.name;
    const idx = displayFiles.findIndex((f) => (f.path || f.name) === id);

    if (e.ctrlKey) {
      // Ctrl+클릭: 개별 토글
      const next = new Set(selectedIds);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      selectedIds = next;
      lastAnchor = idx;
    } else if (e.shiftKey && lastAnchor >= 0) {
      // Shift+클릭: 앵커~현재 범위 선택
      const start = Math.min(lastAnchor, idx);
      const end = Math.max(lastAnchor, idx);
      const rangeIds = new Set();
      for (let i = start; i <= end; i++) {
        rangeIds.add(displayFiles[i].path || displayFiles[i].name);
      }
      selectedIds = rangeIds;
      // 앵커 유지 (끝점만 바뀜)
    } else {
      // 일반 클릭: 단일 선택
      selectedIds = new Set([id]);
      lastAnchor = idx;
    }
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
        rangeIds.add(displayFiles[i].path || displayFiles[i].name);
      }
      selectedIds = rangeIds;
    }
  }

  function handleDragEnd() {
    if (isDragging) {
      lastAnchor = dragStartIdx;
    }
    dragStartIdx = -1;
    isDragging = false;
  }

  // ─── [v2.0.0-alpha.3] 커스텀 드래그 & 드롭 ────────────────────
  // Tauri WebView2에서 HTML5 DnD drop 이벤트 미발생 → 마우스 기반 구현
  // 전역 상태: window.__mdi_dragging = { sourcePaths, sourceDir, sourceSide }
  let isDropZone = $state(false);
  let dropTargetPath = $state("");

  // 파일 드래그 활성화 (mousedown 후 일정 거리 이동 시)
  let fileDragStartPos = null; // { x, y }
  const DRAG_THRESHOLD = 5; // 픽셀

  function onFileMouseDown(e, file) {
    if (e.button !== 0) return;
    // 파일 선택이 안 된 상태면 단일 선택
    const id = file.path || file.name;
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
          const paths = files
            .filter((f) => selectedIds.has(f.path || f.name))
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
      // 같은 패널에서 드래그 중이면 드롭존 표시 안 함
      if (window.__mdi_dragging?.sourceSide === side) return;
      isDropZone = true;
    }
    function onDragEnd() {
      isDropZone = false;
      dropTargetPath = "";
    }
    window.addEventListener("mdi-drag-start", onDragStart);
    window.addEventListener("mdi-drag-end", onDragEnd);
    return () => {
      window.removeEventListener("mdi-drag-start", onDragStart);
      window.removeEventListener("mdi-drag-end", onDragEnd);
    };
  });

  // 드롭 이벤트 수신 — 마우스 위치가 이 패널 위인지 확인
  $effect(() => {
    async function onDragDrop(e) {
      const detail = e.detail;
      if (!detail || !window.__mdi_dragging) return;

      // .file-list 엘리먼트의 영역 확인
      if (!listEl) return;
      const rect = listEl.getBoundingClientRect();
      const { clientX, clientY, ctrlKey } = detail;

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

      // 같은 폴더 내 드롭은 무시
      if (sourceDir === path) return;

      // 드롭 대상 결정: 특정 폴더 위에 호버 중이면 해당 폴더, 아니면 현재 경로
      const destDir = dropTargetPath || path;
      const destName = dropTargetPath
        ? dropTargetPath.split("\\").pop()
        : path.split("\\").pop();

      isDropZone = false;
      dropTargetPath = "";

      // 프로그레스 오버레이 표시
      fileOpVisible = true;

      try {
        const isMove = !ctrlKey;
        if (isMove) {
          await cmd("move_files", {
            sources: sourcePaths,
            destDir: destDir,
            onConflict: "ask",
          });
          window.__mdi_toast?.(
            `📦 ${sourcePaths.length}개 이동 완료 → ${destName}`,
            "success",
            3000,
          );
        } else {
          await cmd("copy_files", {
            sources: sourcePaths,
            destDir: destDir,
            onConflict: "ask",
          });
          window.__mdi_toast?.(
            `📋 ${sourcePaths.length}개 복사 완료 → ${destName}`,
            "success",
            3000,
          );
        }

        // 양쪽 패널 새로고침 (파일시스템 반영 대기)
        fileOpVisible = false;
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
        fileOpVisible = false;
        window.__mdi_toast?.(`⚠️ 드롭 실패: ${err}`, "error", 5000);
      }
    }

    window.addEventListener("mdi-drag-drop", onDragDrop);
    return () => window.removeEventListener("mdi-drag-drop", onDragDrop);
  });

  // 폴더 행 호버 감지 (드래그 중일 때만)
  function onRowMouseEnter(file) {
    if (!window.__mdi_dragging) return;
    if (file.isDir && window.__mdi_dragging.sourceSide !== side) {
      dropTargetPath = file.path;
    }
  }
  function onRowMouseLeave(file) {
    if (dropTargetPath === file.path) {
      dropTargetPath = "";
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

  // 확인 다이얼로그 상태
  let confirmDialog = $state({
    visible: false,
    title: "",
    message: "",
    items: [],
    variant: "danger",
    confirmText: "삭제",
    action: () => {},
  });

  // 선택된 파일 경로 배열 (반복 사용)
  function getSelectedPaths() {
    return files
      .filter((f) => selectedIds.has(f.path || f.name))
      .map((f) => f.path);
  }

  // ─── 복사/잘라내기 (전역 클립보드) ──────────────────────────
  function doCopy() {
    const paths = getSelectedPaths();
    if (!paths.length) return;
    setClipboard(paths, "copy");
    window.__mdi_toast?.(`📋 ${paths.length}개 항목 복사됨`, "info", 2000);
  }

  function doCut() {
    const paths = getSelectedPaths();
    if (!paths.length) return;
    setClipboard(paths, "cut");
    window.__mdi_toast?.(`✂️ ${paths.length}개 항목 잘라냄`, "info", 2000);
  }

  // ─── 붙여넣기 (전역 클립보드에서 읽기) ──────────────────────────────
  async function doPaste() {
    const cb = getClipboard();
    if (!cb.paths.length || !path) return;
    const { paths: srcPaths, mode } = cb;

    // 프로그레스 오버레이 표시 (이벤트 리스너가 등록될 시간 확보)
    fileOpVisible = true;
    // 리스너 등록을 위한 틱 대기 — $effect → listen 완료 보장
    await new Promise((r) => setTimeout(r, 100));

    try {
      let result;
      if (mode === "cut") {
        result = await cmd("move_files", {
          sources: srcPaths,
          destDir: path,
          onConflict: "ask",
        });
        // 이동 완료 시 클립보드 초기화
        setClipboard([], "");
      } else {
        result = await cmd("copy_files", {
          sources: srcPaths,
          destDir: path,
          onConflict: "ask",
        });
      }

      // 프로그레스 숨김
      fileOpVisible = false;

      // 결과 알림
      if (result.errors.length) {
        for (const e of result.errors) {
          window.__mdi_toast?.(e, "error", 5000);
        }
      }
      if (result.success > 0) {
        const action = mode === "cut" ? "이동" : "복사";
        window.__mdi_toast?.(
          `✅ ${result.success}개 ${action} 완료 (${formatSize(result.totalBytes)})`,
          "success",
          3000,
        );
      }
      if (result.skipped > 0) {
        window.__mdi_toast?.(`⏭ ${result.skipped}개 건너뜀`, "warn", 3000);
      }

      // 파일 목록 + 트리 새로고침
      doLoadFiles(path);
      notifyTreeRefresh();
    } catch (e) {
      fileOpVisible = false;
      window.__mdi_toast?.(`⚠️ 붙여넣기 실패: ${e}`, "error", 5000);
    }
  }

  // ─── 삭제 (확인 다이얼로그 필수) ───────────────────────
  function doDeleteRequest() {
    const paths = getSelectedPaths();
    if (!paths.length) return;

    // 파일명만 추출하여 표시
    const names = paths.map((p) => p.split("\\").pop() || p);

    confirmDialog = {
      visible: true,
      title: `${paths.length}개 항목 삭제`,
      message: "선택한 항목을 휴지통으로 이동합니다. 계속하시겠습니까?",
      items: names,
      variant: "danger",
      confirmText: `🗑 ${paths.length}개 삭제`,
      action: () => doDeleteConfirmed(paths),
    };
  }

  async function doDeleteConfirmed(paths) {
    try {
      const result = await cmd("delete_items", { paths });

      if (result.errors.length) {
        for (const e of result.errors) {
          window.__mdi_toast?.(e, "error", 5000);
        }
      }
      if (result.success > 0) {
        window.__mdi_toast?.(
          `🗑 ${result.success}개 삭제 완료`,
          "success",
          3000,
        );
      }

      selectedIds = new Set();
      doLoadFiles(path);
      notifyTreeRefresh();
    } catch (e) {
      window.__mdi_toast?.(`⚠️ 삭제 실패: ${e}`, "error", 5000);
    }
  }

  // ─── 이름변경 (인라인 편집) ────────────────────────────
  // [수정] ESC → 취소 시 blur 이벤트에서 커밋하지 않도록 플래그 관리
  function startRename() {
    const paths = getSelectedPaths();
    if (paths.length !== 1) return;
    const file = files.find((f) => f.path === paths[0]);
    if (!file) return;
    renamingPath = file.path;
    renameValue = file.name;
    renameCancelled = false;
  }

  async function commitRename() {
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
    const origFile = files.find((f) => f.path === renamingPath);
    if (origFile && origFile.name === renameValue.trim()) {
      renamingPath = "";
      return;
    }

    try {
      await cmd("rename_item", {
        path: renamingPath,
        newName: renameValue.trim(),
      });
      window.__mdi_toast?.("✏️ 이름 변경 완료", "success", 2000);
      renamingPath = "";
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
    creatingFolder = true;
    newFolderName = "새 폴더";
  }

  async function commitCreateFolder() {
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
        `📁 폴더 생성 완료: ${newFolderName.trim()}`,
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
    // 인라인 편집 중에는 단축키 비활성화
    if (editing || renamingPath || creatingFolder) return;

    if (e.ctrlKey && e.key === "c") {
      e.preventDefault();
      doCopy();
    } else if (e.ctrlKey && e.key === "x") {
      e.preventDefault();
      doCut();
    } else if (e.ctrlKey && e.key === "v") {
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
    } else if (e.ctrlKey && e.key === "a") {
      e.preventDefault();
      selectedIds = new Set(files.map((f) => f.path || f.name));
    } else if (e.ctrlKey && e.key === "n") {
      e.preventDefault();
      startCreateFolder();
    }
  }

  // ─── 우클릭 컨텍스트 메뉴 ──────────────────────────────
  function handleContextMenu(e) {
    e.preventDefault();
    const ops = window.__mdi_fileOps;
    if (!ops) return;

    const menuItems = [
      { icon: "📋", label: "복사", shortcut: "Ctrl+C", action: doCopy },
      { icon: "✂️", label: "잘라내기", shortcut: "Ctrl+X", action: doCut },
      { icon: "📋", label: "붙여넣기", shortcut: "Ctrl+V", action: doPaste },
      { separator: true },
      { icon: "🗑", label: "삭제", shortcut: "Del", action: doDeleteRequest },
      { icon: "✏️", label: "이름 변경", shortcut: "F2", action: startRename },
      { separator: true },
      {
        icon: "📁",
        label: "새 폴더",
        shortcut: "Ctrl+N",
        action: startCreateFolder,
      },
      {
        icon: "🔄",
        label: "새로고침",
        shortcut: "F5",
        action: () => doLoadFiles(path),
      },
      { separator: true },
      {
        icon: "🔍",
        label: "유사도 스캔",
        shortcut: "",
        action: () => {
          // [v2.0.0-alpha.3] 선택된 폴더가 있으면 해당 폴더, 없으면 현재 경로 기준
          const paths = getSelectedPaths();
          const selFile =
            paths.length === 1 ? files.find((f) => f.path === paths[0]) : null;
          const scanTarget = selFile && selFile.isDir ? selFile.path : path;
          if (scanTarget) {
            window.__mdi_startScan?.(scanTarget, side);
          } else {
            window.__mdi_toast?.("스캔할 폴더가 없습니다", "warn", 2000);
          }
        },
      },
      { separator: true },
      {
        icon: "📊",
        label: "속성",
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
              "속성은 단일 항목만 조회할 수 있습니다",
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
    if (isActive) {
      window.__mdi_fileOps = {
        copy: doCopy,
        cut: doCut,
        paste: doPaste,
        delete: doDeleteRequest,
        rename: startRename,
        newFolder: startCreateFolder,
        refresh: () => doLoadFiles(path),
        getClipboard,
        getSelectedCount: () => selectedIds.size,
      };
    }
  });
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="file-pane" onmouseup={handleMouseNav}>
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

  <!-- [v2.0.0-alpha.3] 가상 스크롤 파일 목록 -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="file-list"
    class:drop-zone-active={isDropZone}
    bind:this={listEl}
    onscroll={onListScroll}
    oncontextmenu={handleContextMenu}
  >
    {#if loading}
      <div class="file-empty">Loading...</div>
    {:else if !path}
      <div class="file-empty">{t("selectFolder")}</div>
    {:else if displayFiles.length === 0 && !creatingFolder}
      <div class="file-empty">Empty folder</div>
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
          <div class="col col-type">Folder</div>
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
            <!-- svelte-ignore a11y_no_static_element_interactions -->
            <!-- svelte-ignore a11y_click_events_have_key_events -->
            <div
              class="file-row"
              class:selected={selectedIds.has(file.path || file.name)}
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
                  <span class="file-name">{file.name}</span>
                {/if}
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
        </div>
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

<!-- 파일 복사/이동 프로그레스 -->
<FileOpProgress bind:visible={fileOpVisible} />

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
</style>
