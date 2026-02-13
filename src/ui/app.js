// ============================================================
// MDI Cleaner v1.0.0 — 프론트엔드 애플리케이션
// [v1.0.0] 전면 재작성: 모듈화 구조, 2패널 레이아웃,
//          탐색기 스타일 선택, 안전 삭제, 토스트 알림
// ============================================================

document.addEventListener("DOMContentLoaded", () => {

  // ── 섹션 1: 다국어 시스템 (기본: English) ──────────────────
  const TR = {
    en: {
      scan: "Scan", cancelScan: "Cancel", scanning: "Scanning...",
      pathPlaceholder: "Select a folder to scan...",
      folders: "Folders", scanResults: "Scan Results",
      searchPlaceholder: "Search files...",
      noResults: "No scan results yet.\nSelect a folder and click Scan to find duplicates.",
      noMatch: "No files match your search.",
      filesUnit: "files", groupsUnit: "groups",
      deleteSelected: "Delete Selected", undo: "Undo",
      settings: "Settings", language: "Language", close: "Close",
      ready: "Ready", scanned: "scanned", groups: "groups", selected: "selected",
      deleteSuccess: "{n} file(s) moved to Recycle Bin",
      deleteFail: "Failed to delete: {msg}",
      scanComplete: "Scan complete — {n} files, {g} groups",
      scanCancelled: "Scan cancelled",
      adminRequired: "Permission denied. Try running as Administrator.",
      confirmTitle: "Confirm Delete",
      confirmMsg: "Move {n} file(s) to Recycle Bin?",
      cancel: "Cancel", confirm: "Confirm",
      deepAnalysis: "Scan This Folder", openExplorer: "Open in Explorer",
      copyPath: "Copy Path", colName: "Name", colSize: "Size", colDate: "Date",
      undone: "Undo: {n} file(s) restored to list",
      copied: "Path copied to clipboard",
      selectFolder: "Select a folder first",
      totalFiles: "Total files", processed: "Processed",
      remaining: "Remaining", speed: "Speed",
      elapsed: "Elapsed", eta: "ETA",
      analyzing: "Analyzing similarities...", filesPerSec: "files/s",
      groupPhaseHash: "Finding exact duplicates...",
      groupPhaseIndex: "Building search index...",
      groupPhaseCompare: "Comparing files...",
      groupPhaseMerge: "Merging groups...",
      groupPhaseFinalize: "Finalizing results...",
      grouping: "Grouping",
      autoSelect: "Auto Select", autoSelectDone: "{n} files auto-selected (keep newest)",
      savingsLabel: "{size} recoverable",
      preview: "Preview", previewHint: "Click a file to preview",
      filterAll: "All Types", sizeAll: "All Sizes",
      sizeOver100: "100MB+", sizeOver10: "10MB+", sizeOver1: "1MB+", sizeUnder1: "Under 1MB",
      sortScore: "By Similarity", sortSavings: "By Savings", sortCount: "By File Count", sortName: "By Name",
      previewName: "Name", previewSize: "Size", previewDate: "Date", previewPath: "Path"
    },
    ko: {
      scan: "스캔", cancelScan: "취소", scanning: "스캔 중...",
      pathPlaceholder: "스캔할 폴더를 선택하세요...",
      folders: "폴더", scanResults: "스캔 결과",
      searchPlaceholder: "파일 검색...",
      noResults: "스캔 결과가 없습니다.\n폴더를 선택하고 스캔을 클릭하세요.",
      noMatch: "검색 결과가 없습니다.",
      filesUnit: "개 파일", groupsUnit: "그룹",
      deleteSelected: "선택 삭제", undo: "되돌리기",
      settings: "설정", language: "언어", close: "닫기",
      ready: "준비", scanned: "스캔됨", groups: "그룹", selected: "선택됨",
      deleteSuccess: "{n}개 파일이 휴지통으로 이동됨",
      deleteFail: "삭제 실패: {msg}",
      scanComplete: "스캔 완료 — {n}개 파일, {g}개 그룹",
      scanCancelled: "스캔이 취소됨",
      adminRequired: "권한이 거부되었습니다. 관리자 권한으로 실행하세요.",
      confirmTitle: "삭제 확인",
      confirmMsg: "{n}개 파일을 휴지통으로 이동하시겠습니까?",
      cancel: "취소", confirm: "확인",
      deepAnalysis: "이 폴더 스캔", openExplorer: "탐색기에서 열기",
      copyPath: "경로 복사", colName: "파일 이름", colSize: "크기", colDate: "날짜",
      undone: "되돌리기: {n}개 파일이 목록에 복원됨",
      copied: "경로가 클립보드에 복사됨",
      selectFolder: "먼저 폴더를 선택하세요",
      totalFiles: "전체 파일", processed: "처리됨",
      remaining: "남은 파일", speed: "속도",
      elapsed: "경과 시간", eta: "남은 시간",
      analyzing: "유사도 분석 중...", filesPerSec: "파일/초",
      groupPhaseHash: "완전 일치 파일 검색 중...",
      groupPhaseIndex: "검색 인덱스 구축 중...",
      groupPhaseCompare: "파일 비교 중...",
      groupPhaseMerge: "그룹 병합 중...",
      groupPhaseFinalize: "결과 정리 중...",
      grouping: "그룹핑",
      autoSelect: "자동 선택", autoSelectDone: "{n}개 파일 자동 선택됨 (최신 유지)",
      savingsLabel: "{size} 회복 가능",
      preview: "미리보기", previewHint: "파일을 클릭하면 미리보기",
      filterAll: "모든 유형", sizeAll: "모든 크기",
      sizeOver100: "100MB 이상", sizeOver10: "10MB 이상", sizeOver1: "1MB 이상", sizeUnder1: "1MB 미만",
      sortScore: "유사도순", sortSavings: "절약량순", sortCount: "파일수순", sortName: "이름순",
      previewName: "파일명", previewSize: "크기", previewDate: "날짜", previewPath: "경로"
    },
    ja: {
      scan: "スキャン", cancelScan: "キャンセル", scanning: "スキャン中...",
      pathPlaceholder: "スキャンするフォルダを選択...",
      folders: "フォルダ", scanResults: "スキャン結果",
      searchPlaceholder: "ファイル検索...",
      noResults: "スキャン結果がありません。\nフォルダを選択してスキャンしてください。",
      noMatch: "該当ファイルがありません。",
      filesUnit: "ファイル", groupsUnit: "グループ",
      deleteSelected: "選択削除", undo: "元に戻す",
      settings: "設定", language: "言語", close: "閉じる",
      ready: "準備完了", scanned: "スキャン済", groups: "グループ", selected: "選択中",
      deleteSuccess: "{n}件がごみ箱に移動されました",
      deleteFail: "削除失敗: {msg}",
      scanComplete: "スキャン完了 — {n}件, {g}グループ",
      scanCancelled: "スキャンがキャンセルされました",
      adminRequired: "権限が不足しています。管理者として実行してください。",
      confirmTitle: "削除の確認",
      confirmMsg: "{n}件をごみ箱に移動しますか？",
      cancel: "キャンセル", confirm: "確認",
      deepAnalysis: "このフォルダをスキャン", openExplorer: "エクスプローラーで開く",
      copyPath: "パスをコピー", colName: "ファイル名", colSize: "サイズ", colDate: "日付",
      undone: "元に戻す: {n}件が復元されました",
      copied: "パスがコピーされました",
      selectFolder: "フォルダを先に選択してください",
      autoSelect: "自動選択", autoSelectDone: "{n}件が自動選択されました（最新を保持）",
      savingsLabel: "{size} 回復可能",
      preview: "プレビュー", previewHint: "ファイルをクリックしてプレビュー",
      filterAll: "すべての種類", sizeAll: "すべてのサイズ",
      sizeOver100: "100MB以上", sizeOver10: "10MB以上", sizeOver1: "1MB以上", sizeUnder1: "1MB未満",
      sortScore: "類似度順", sortSavings: "節約量順", sortCount: "ファイル数順", sortName: "名前順",
      previewName: "ファイル名", previewSize: "サイズ", previewDate: "日付", previewPath: "パス"
    },
    "zh-TW": {
      scan: "掃描", cancelScan: "取消", scanning: "掃描中...",
      pathPlaceholder: "選擇要掃描的資料夾...",
      folders: "資料夾", scanResults: "掃描結果",
      searchPlaceholder: "搜尋檔案...",
      noResults: "尚無掃描結果。\n選擇資料夾並點擊掃描。",
      noMatch: "沒有符合的檔案。",
      filesUnit: "個檔案", groupsUnit: "組",
      deleteSelected: "刪除選取", undo: "復原",
      settings: "設定", language: "語言", close: "關閉",
      ready: "就緒", scanned: "已掃描", groups: "組", selected: "已選",
      deleteSuccess: "{n} 個檔案已移至資源回收筒",
      deleteFail: "刪除失敗: {msg}",
      scanComplete: "掃描完成 — {n} 個檔案, {g} 組",
      scanCancelled: "掃描已取消",
      adminRequired: "權限不足，請以系統管理員身份執行。",
      confirmTitle: "確認刪除",
      confirmMsg: "將 {n} 個檔案移至資源回收筒？",
      cancel: "取消", confirm: "確認",
      deepAnalysis: "掃描此資料夾", openExplorer: "在檔案總管中開啟",
      copyPath: "複製路徑", colName: "檔名", colSize: "大小", colDate: "日期",
      undone: "復原: {n} 個檔案已恢復", copied: "路徑已複製",
      selectFolder: "請先選擇資料夾",
      autoSelect: "自動選取", autoSelectDone: "{n} 個檔案已自動選取（保留最新）",
      savingsLabel: "{size} 可回收",
      preview: "預覽", previewHint: "點擊檔案預覽",
      filterAll: "所有類型", sizeAll: "所有大小",
      sizeOver100: "100MB以上", sizeOver10: "10MB以上", sizeOver1: "1MB以上", sizeUnder1: "1MB以下",
      sortScore: "依相似度", sortSavings: "依節省量", sortCount: "依檔案數", sortName: "依名稱",
      previewName: "檔名", previewSize: "大小", previewDate: "日期", previewPath: "路徑"
    },
    "zh-CN": {
      scan: "扫描", cancelScan: "取消", scanning: "扫描中...",
      pathPlaceholder: "选择要扫描的文件夹...",
      folders: "文件夹", scanResults: "扫描结果",
      searchPlaceholder: "搜索文件...",
      noResults: "暂无扫描结果。\n选择文件夹并点击扫描。",
      noMatch: "没有匹配的文件。",
      filesUnit: "个文件", groupsUnit: "组",
      deleteSelected: "删除选中", undo: "撤销",
      settings: "设置", language: "语言", close: "关闭",
      ready: "就绪", scanned: "已扫描", groups: "组", selected: "已选",
      deleteSuccess: "{n} 个文件已移至回收站",
      deleteFail: "删除失败: {msg}",
      scanComplete: "扫描完成 — {n} 个文件, {g} 组",
      scanCancelled: "扫描已取消",
      adminRequired: "权限不足，请以管理员身份运行。",
      confirmTitle: "确认删除",
      confirmMsg: "将 {n} 个文件移至回收站？",
      cancel: "取消", confirm: "确认",
      deepAnalysis: "扫描此文件夹", openExplorer: "在资源管理器中打开",
      copyPath: "复制路径", colName: "文件名", colSize: "大小", colDate: "日期",
      undone: "撤销: {n} 个文件已恢复", copied: "路径已复制",
      selectFolder: "请先选择文件夹",
      autoSelect: "自动选择", autoSelectDone: "{n} 个文件已自动选择（保留最新）",
      savingsLabel: "{size} 可回收",
      preview: "预览", previewHint: "点击文件预览",
      filterAll: "所有类型", sizeAll: "所有大小",
      sizeOver100: "100MB以上", sizeOver10: "10MB以上", sizeOver1: "1MB以上", sizeUnder1: "1MB以下",
      sortScore: "按相似度", sortSavings: "按节省量", sortCount: "按文件数", sortName: "按名称",
      previewName: "文件名", previewSize: "大小", previewDate: "日期", previewPath: "路径"
    }
  };

  // [v1.0.0] 기본 언어: English
  let lang = localStorage.getItem("mdi-lang") || "en";

  // 번역 함수
  function t(key, vars) {
    let s = TR[lang]?.[key] || TR.en[key] || key;
    if (vars) Object.entries(vars).forEach(([k, v]) => { s = s.replace(`{${k}}`, v); });
    return s;
  }

  // DOM 번역 적용
  function applyI18n() {
    document.querySelectorAll("[data-i18n]").forEach(el => {
      el.textContent = t(el.dataset.i18n);
    });
    document.querySelectorAll("[data-i18n-placeholder]").forEach(el => {
      el.placeholder = t(el.dataset.i18nPlaceholder);
    });
  }

  // ── 섹션 2: 상태 관리 ──────────────────────────────────────
  const state = {
    files: [],           // 전체 파일 배열
    displayItems: [],    // 가상 스크롤용 평탄화된 아이템
    selectedIds: new Set(),
    collapsedGroups: new Set(), // [v1.0.0] 접힌 그룹 ID 목록
    lastClickIdx: -1,    // Shift 클릭용 마지막 인덱스
    deleteStack: [],     // Undo 스택
    scanPath: "",
    isScanning: false,
    searchQuery: "",
    stats: { scanned: 0, groups: 0 },
    sortMode: "score",     // [v1.0.0] 정렬 모드
    filterExt: "all",      // [v1.0.0] 확장자 필터
    filterSize: "all",     // [v1.0.0] 크기 필터
    previewFile: null,     // [v1.0.0] 현재 미리보기 파일
    fileById: new Map(),   // [v1.0.0] O(1) 파일 조회용 인덱스
    groupCache: null       // [v1.0.0] 그룹맵 캐시 (파일 변경 시 무효화)
  };

  // [v1.0.0] 파일 인덱스 재구축 — files 배열 변경 시 호출
  function rebuildFileIndex() {
    state.fileById.clear();
    for (let i = 0; i < state.files.length; i++) {
      state.fileById.set(state.files[i].id, state.files[i]);
    }
    state.groupCache = null; // 그룹 캐시 무효화
  }

  // [v1.0.0] 그룹맵 가져오기 (캐시 활용)
  function getGroupMap() {
    if (state.groupCache) return state.groupCache;
    const gmap = Object.create(null);
    for (let i = 0; i < state.files.length; i++) {
      const f = state.files[i];
      if (!gmap[f.groupId]) gmap[f.groupId] = [f];
      else gmap[f.groupId].push(f);
    }
    state.groupCache = gmap;
    return gmap;
  }

  // ── 섹션 3: DOM 요소 참조 ──────────────────────────────────
  const el = {
    btnScan: document.getElementById("btn-scan"),
    btnCancel: document.getElementById("btn-cancel"),
    pathInput: document.getElementById("path-input"),
    btnSettings: document.getElementById("btn-settings"),
    tree: document.getElementById("tree"),
    searchInput: document.getElementById("search-input"),
    btnSearchClear: document.getElementById("btn-search-clear"),
    chkAll: document.getElementById("chk-all"),
    fileList: document.getElementById("file-list"),
    btnDelete: document.getElementById("btn-delete"),
    btnUndo: document.getElementById("btn-undo"),
    badgeDel: document.getElementById("badge-del"),
    stDot: document.getElementById("st-dot"),
    stText: document.getElementById("st-text"),
    stScanned: document.getElementById("st-scanned"),
    stGroups: document.getElementById("st-groups"),
    stSelected: document.getElementById("st-selected"),
    modalSettings: document.getElementById("modal-settings"),
    langSelect: document.getElementById("lang-select"),
    modalConfirm: document.getElementById("modal-confirm"),
    confirmTitle: document.getElementById("confirm-title"),
    confirmMsg: document.getElementById("confirm-msg"),
    scanOverlay: document.getElementById("scan-overlay"),
    progFill: document.getElementById("prog-fill"),
    scanPct: document.getElementById("scan-pct"),
    scanValTotal: document.getElementById("scan-val-total"),
    scanValDone: document.getElementById("scan-val-done"),
    scanValRemain: document.getElementById("scan-val-remain"),
    scanValSpeed: document.getElementById("scan-val-speed"),
    scanValElapsed: document.getElementById("scan-val-elapsed"),
    scanValEta: document.getElementById("scan-val-eta"),
    scanLabelTotal: document.getElementById("scan-label-total"),
    scanLabelDone: document.getElementById("scan-label-done"),
    scanLabelRemain: document.getElementById("scan-label-remain"),
    scanLabelSpeed: document.getElementById("scan-label-speed"),
    scanLabelElapsed: document.getElementById("scan-label-elapsed"),
    scanLabelEta: document.getElementById("scan-label-eta"),
    scanInfo: document.getElementById("scan-info"),
    btnScanCancel: document.getElementById("btn-scan-cancel"),
    toastBox: document.getElementById("toast-box"),
    ctxMenu: document.getElementById("ctx-menu"),
    // [v1.0.0] 신규 기능 DOM
    btnAutoSelect: document.getElementById("btn-auto-select"),
    savingsDisplay: document.getElementById("savings-display"),
    savingsText: document.getElementById("savings-text"),
    filterExt: document.getElementById("filter-ext"),
    filterSize: document.getElementById("filter-size"),
    sortSelect: document.getElementById("sort-select"),
    previewPanel: document.getElementById("preview-panel"),
    previewContent: document.getElementById("preview-content"),
    previewMeta: document.getElementById("preview-meta"),
    btnPreviewClose: document.getElementById("btn-preview-close"),
    mainGrid: document.querySelector(".main-grid")
  };

  // ── 섹션 4: Tauri 브릿지 ──────────────────────────────────
  let invoke = null;
  let listen = null;

  function initTauri() {
    try {
      const w = window.__TAURI__;
      if (w) {
        invoke = w.core?.invoke || w.invoke;
        listen = w.event?.listen || w.listen;
      }
    } catch (e) { /* 브라우저 환경에서는 무시 */ }
  }

  async function cmd(name, args) {
    if (!invoke) { console.warn("Tauri not available:", name); return null; }
    return invoke(name, args || {});
  }

  // ── 섹션 5: 유틸리티 ──────────────────────────────────────
  function formatSize(bytes) {
    if (bytes === 0) return "0 B";
    const u = ["B", "KB", "MB", "GB", "TB"];
    const i = Math.floor(Math.log(bytes) / Math.log(1024));
    return (bytes / Math.pow(1024, i)).toFixed(i > 0 ? 1 : 0) + " " + u[i];
  }

  function escHtml(s) {
    const d = document.createElement("div"); d.textContent = s; return d.innerHTML;
  }

  function debounce(fn, ms) {
    let t; return (...a) => { clearTimeout(t); t = setTimeout(() => fn(...a), ms); };
  }

  // 그룹 라벨 추출: 공통 토큰 기반
  function getGroupLabel(files) {
    if (!files.length) return "Unknown";
    if (files.length === 1) return files[0].name;
    const tokenize = n => {
      const stem = n.lastIndexOf(".") > 0 ? n.substring(0, n.lastIndexOf(".")) : n;
      return stem.split(/[^a-zA-Z0-9\u3040-\u9fff\uac00-\ud7af]+/).filter(t => t.length > 0);
    };
    const sets = files.map(f => tokenize(f.name));
    const common = sets[0].filter(tk => sets.every(s => s.some(x => x.toLowerCase() === tk.toLowerCase())));
    return common.length > 0 ? common.join(" ") : files[0].name;
  }

  // ── 섹션 6: 토스트 노티피케이션 ──────────────────────────
  function toast(type, msg, ms) {
    ms = ms || (type === "error" ? 5000 : 3000);
    const icons = { success: "✅", error: "❌", warning: "⚠️", info: "ℹ️" };
    const div = document.createElement("div");
    div.className = "toast " + type;
    div.innerHTML = `<span class="toast-ico">${icons[type] || ""}</span>
    <span class="toast-msg">${escHtml(msg)}</span>
    <button class="toast-close">✕</button>`;
    div.querySelector(".toast-close").onclick = () => removeToast(div);
    el.toastBox.appendChild(div);
    setTimeout(() => removeToast(div), ms);
  }
  function removeToast(div) {
    if (!div.parentNode) return;
    div.classList.add("removing");
    setTimeout(() => div.remove(), 200);
  }

  // ── 섹션 7: 확인 다이얼로그 ──────────────────────────────
  let confirmResolve = null;

  function showConfirm(title, msg) {
    return new Promise(resolve => {
      confirmResolve = resolve;
      el.confirmTitle.textContent = title;
      el.confirmMsg.textContent = msg;
      el.modalConfirm.hidden = false;
    });
  }

  document.getElementById("btn-cfm-ok").onclick = () => {
    el.modalConfirm.hidden = true;
    if (confirmResolve) confirmResolve(true);
    confirmResolve = null;
  };
  document.getElementById("btn-cfm-cancel").onclick = () => {
    el.modalConfirm.hidden = true;
    if (confirmResolve) confirmResolve(false);
    confirmResolve = null;
  };

  // ── 섹션 8: Settings 모달 ────────────────────────────────
  el.btnSettings.onclick = () => {
    el.langSelect.value = lang;
    el.modalSettings.hidden = false;
  };
  document.getElementById("btn-settings-close").onclick = () => { el.modalSettings.hidden = true; };
  document.getElementById("btn-settings-done").onclick = () => { el.modalSettings.hidden = true; };
  el.langSelect.onchange = () => {
    lang = el.langSelect.value;
    localStorage.setItem("mdi-lang", lang);
    applyI18n();
    updateStatus();
    renderList();
  };

  // ── 섹션 9: 폴더 트리 ────────────────────────────────────
  let activeTreeNode = null;

  async function loadTree() {
    const paths = await cmd("get_system_paths");
    if (!paths) return;
    el.tree.innerHTML = "";
    paths.forEach(p => {
      el.tree.appendChild(createTreeNode(p.label, p.path, 0));
    });
  }

  function createTreeNode(label, path, depth) {
    const wrap = document.createElement("div");
    const node = document.createElement("div");
    node.className = "tree-node";
    node.innerHTML = `<span class="arrow">▶</span>
    <span class="node-icon">${depth === 0 ? "💻" : "📁"}</span>
    <span class="node-label">${escHtml(label)}</span>`;
    node.dataset.path = path;

    const children = document.createElement("div");
    children.className = "tree-children";

    let loaded = false;

    // 클릭: 선택 + 토글
    node.onclick = async (ev) => {
      ev.stopPropagation();
      selectTreePath(path, node);
      const arrow = node.querySelector(".arrow");
      if (!loaded) {
        loaded = true;
        const subs = await cmd("get_sub_directories", { path });
        if (subs && subs.length) {
          subs.forEach(s => children.appendChild(createTreeNode(s.label, s.path, depth + 1)));
        }
      }
      const open = children.classList.toggle("open");
      arrow.classList.toggle("open", open);
    };

    // 우클릭: 컨텍스트 메뉴
    node.oncontextmenu = (ev) => {
      ev.preventDefault();
      ev.stopPropagation();
      selectTreePath(path, node);
      showCtx(ev.clientX, ev.clientY, [
        { label: t("deepAnalysis"), icon: "🔍", action: () => startScan(path) },
        { label: t("openExplorer"), icon: "📂", action: () => cmd("open_in_explorer", { path }) },
        { sep: true },
        { label: t("copyPath"), icon: "📋", action: () => { navigator.clipboard.writeText(path); toast("info", t("copied")); } }
      ]);
    };

    wrap.appendChild(node);
    wrap.appendChild(children);
    return wrap;
  }

  function selectTreePath(path, nodeEl) {
    state.scanPath = path;
    el.pathInput.value = path;
    if (activeTreeNode) activeTreeNode.classList.remove("active");
    nodeEl.classList.add("active");
    activeTreeNode = nodeEl;
  }

  // ── 섹션 10: 스캔 컨트롤러 ──────────────────────────────
  let scanStartTime = 0;
  let scanTimerInterval = null;

  // [v1.0.0] 시간 포맷 (초 → 분:초 또는 시:분:초)
  function fmtTime(sec) {
    if (sec < 0 || !isFinite(sec)) return "—";
    sec = Math.round(sec);
    if (sec < 60) return sec + "s";
    const m = Math.floor(sec / 60);
    const s = sec % 60;
    if (m < 60) return m + "m " + String(s).padStart(2, "0") + "s";
    const h = Math.floor(m / 60);
    return h + "h " + String(m % 60).padStart(2, "0") + "m";
  }

  // [v1.0.0] 프로그레스 라벨 다국어 적용
  function applyScanLabels() {
    if (el.scanLabelTotal) el.scanLabelTotal.textContent = t("totalFiles");
    if (el.scanLabelDone) el.scanLabelDone.textContent = t("processed");
    if (el.scanLabelRemain) el.scanLabelRemain.textContent = t("remaining");
    if (el.scanLabelSpeed) el.scanLabelSpeed.textContent = t("speed");
    if (el.scanLabelElapsed) el.scanLabelElapsed.textContent = t("elapsed");
    if (el.scanLabelEta) el.scanLabelEta.textContent = t("eta");
  }

  // [v1.0.0] 스캔 오버레이 초기화
  function resetScanUI() {
    el.progFill.style.width = "0%";
    el.scanPct.textContent = "0%";
    el.scanValTotal.textContent = "—";
    el.scanValDone.textContent = "—";
    el.scanValRemain.textContent = "—";
    el.scanValSpeed.textContent = "—";
    el.scanValElapsed.textContent = "0s";
    el.scanValEta.textContent = "—";
    el.scanInfo.textContent = "";
    applyScanLabels();
  }

  async function startScan(path) {
    path = path || state.scanPath;
    if (!path) { toast("warning", t("selectFolder")); return; }

    state.isScanning = true;
    state.scanPath = path;
    el.pathInput.value = path;
    el.btnScan.hidden = true;
    el.btnCancel.hidden = false;
    el.scanOverlay.hidden = false;
    resetScanUI();
    el.stDot.classList.add("scanning");
    el.stText.textContent = t("scanning");

    // [v1.0.0] 경과 시간 타이머 시작
    scanStartTime = Date.now();
    clearInterval(scanTimerInterval);
    scanTimerInterval = setInterval(() => {
      const elapsed = (Date.now() - scanStartTime) / 1000;
      el.scanValElapsed.textContent = fmtTime(elapsed);
    }, 500);

    // 스캔 시작 전 취소 플래그 초기화
    await cmd("prepare_scan");

    try {
      const result = await cmd("scan_path", { path });
      if (result) {
        state.files = result.files || [];
        rebuildFileIndex(); // [v1.0.0] 파일 인덱스 구축
        state.stats = result.stats || { scanned: 0, groups: 0 };
        state.selectedIds.clear();
        state.deleteStack = [];
        buildDisplayItems();
        renderList();
        toast("success", t("scanComplete", { n: state.stats.scanned, g: state.stats.groups }));
      }
    } catch (err) {
      const msg = String(err);
      if (msg.includes("cancelled")) {
        toast("info", t("scanCancelled"));
      } else {
        toast("error", t("deleteFail", { msg }));
      }
    }

    finishScan();
  }

  function finishScan() {
    state.isScanning = false;
    clearInterval(scanTimerInterval);
    scanTimerInterval = null;
    el.btnScan.hidden = false;
    el.btnCancel.hidden = true;
    el.scanOverlay.hidden = true;
    el.stDot.classList.remove("scanning");
    updateStatus();
  }

  el.btnScan.onclick = () => startScan();

  // [v1.0.0] 취소 핸들러 (도구 모음 + 오버레이 내 취소 버튼 모두)
  async function cancelScan() {
    await cmd("cancel_scan");
    toast("info", t("scanCancelled"));
  }
  el.btnCancel.onclick = cancelScan;
  el.btnScanCancel.onclick = cancelScan;

  // [v1.0.0] 스캔 프로그레스 이벤트 수신 — 풍부한 정보 표시
  function listenProgress() {
    if (!listen) return;
    listen("scan-progress", (ev) => {
      const d = ev.payload?.payload || ev.payload || ev;
      if (!d || d.percent === undefined) return;

      const pct = d.percent;
      const done = d.processed || 0;
      const total = d.total || 0;
      const remain = Math.max(0, total - done);
      const elapsed = (Date.now() - scanStartTime) / 1000;
      const speed = elapsed > 0 ? (done / elapsed) : 0;
      const eta = speed > 0 ? (remain / speed) : 0;

      // UI 업데이트
      el.progFill.style.width = pct + "%";
      el.scanPct.textContent = pct + "%";
      el.scanValTotal.textContent = total.toLocaleString();
      el.scanValDone.textContent = done.toLocaleString();
      el.scanValRemain.textContent = remain.toLocaleString();
      el.scanValSpeed.textContent = Math.round(speed).toLocaleString() + " " + t("filesPerSec");
      el.scanValElapsed.textContent = fmtTime(elapsed);
      el.scanValEta.textContent = pct < 100 ? fmtTime(eta) : "—";

      // 100%에서 유사도 분석 단계 표시
      if (pct >= 100) {
        el.scanInfo.textContent = t("analyzing");
      }
    });

    // [v1.0.0] 그룹핑 단계 프로그레스 이벤트 수신
    listen("scan-grouping", (ev) => {
      const d = ev.payload?.payload || ev.payload || ev;
      if (!d || d.percent === undefined) return;

      const pct = d.percent;
      const phase = d.phase || "";

      // 단계별 메시지 매핑
      const phaseMap = {
        hash: t("groupPhaseHash"),
        index: t("groupPhaseIndex"),
        compare: t("groupPhaseCompare"),
        merge: t("groupPhaseMerge"),
        finalize: t("groupPhaseFinalize"),
        done: ""
      };
      const phaseMsg = phaseMap[phase] || t("analyzing");

      // 프로그레스 바 업데이트 (그룹핑 단계에서는 별도 진행률)
      el.progFill.style.width = pct + "%";
      el.scanPct.textContent = t("grouping") + " " + pct + "%";
      el.scanInfo.textContent = phaseMsg;

      // 그룹핑 단계에서는 속도/ETA 대신 단계 정보 표시
      el.scanValSpeed.textContent = phaseMsg;
      el.scanValEta.textContent = pct < 100 ? "..." : "—";
      el.scanValDone.textContent = (d.processed || 0).toLocaleString();
      el.scanValTotal.textContent = (d.total || 0).toLocaleString();
      el.scanValRemain.textContent = Math.max(0, (d.total || 0) - (d.processed || 0)).toLocaleString();
    });
  }

  // [v1.0.0] 확장자 → 카테고리 매핑
  const EXT_MAP = {
    image: ["jpg", "jpeg", "png", "gif", "bmp", "webp", "svg", "ico", "tiff", "tif", "avif", "heic", "heif", "raw", "cr2", "nef"],
    video: ["mp4", "avi", "mkv", "mov", "wmv", "flv", "webm", "m4v", "mpg", "mpeg", "3gp", "ts", "vob"],
    audio: ["mp3", "wav", "flac", "aac", "ogg", "wma", "m4a", "opus", "aiff", "alac"],
    document: ["pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "txt", "rtf", "csv", "odt", "ods", "hwp", "hwpx", "md"],
    archive: ["zip", "rar", "7z", "tar", "gz", "bz2", "xz", "cab", "iso", "dmg", "lzma"]
  };

  function getFileCategory(name) {
    const ext = (name.split(".").pop() || "").toLowerCase();
    for (const [cat, exts] of Object.entries(EXT_MAP)) {
      if (exts.includes(ext)) return cat;
    }
    return "other";
  }

  // [v1.0.0] 크기 필터 조건 확인
  function matchSizeFilter(sizeBytes) {
    switch (state.filterSize) {
      case "100mb": return sizeBytes >= 100 * 1024 * 1024;
      case "10mb": return sizeBytes >= 10 * 1024 * 1024;
      case "1mb": return sizeBytes >= 1024 * 1024;
      case "under1mb": return sizeBytes < 1024 * 1024;
      default: return true;
    }
  }

  function buildDisplayItems() {
    const items = [];
    const q = state.searchQuery.toLowerCase();

    // [v1.0.0] 캐시된 그룹맵 사용
    const gmap = getGroupMap();

    // 2개 이상인 그룹만 표시 (중복 그룹)
    const gids = Object.keys(gmap).filter(gid => gmap[gid].length >= 2);

    // [v1.0.0] 정렬용 메타데이터 사전 계산 (O(n)으로 1회만)
    const gmeta = Object.create(null);
    for (let k = 0; k < gids.length; k++) {
      const gid = gids[k];
      const grp = gmap[gid];
      let maxScore = 0;
      let totalSize = 0;
      for (let i = 0; i < grp.length; i++) {
        if (grp[i].score > maxScore) maxScore = grp[i].score;
        totalSize += grp[i].sizeBytes;
      }
      gmeta[gid] = { maxScore, totalSize };
    }

    // [v1.0.0] 정렬 모드에 따른 그룹 정렬
    gids.sort((a, b) => {
      switch (state.sortMode) {
        case "savings": {
          const savA = calcGroupSavings(gmap[a]);
          const savB = calcGroupSavings(gmap[b]);
          return savB - savA;
        }
        case "count":
          return gmap[b].length - gmap[a].length;
        case "name": {
          const la = getGroupLabel(gmap[a]);
          const lb = getGroupLabel(gmap[b]);
          return la.localeCompare(lb);
        }
        default:
          return gmeta[b].maxScore - gmeta[a].maxScore;
      }
    });

    for (let k = 0; k < gids.length; k++) {
      const gid = gids[k];
      let files = gmap[gid];

      // [v1.0.0] 확장자 필터
      if (state.filterExt !== "all") {
        files = files.filter(f => getFileCategory(f.name) === state.filterExt);
      }

      // [v1.0.0] 크기 필터
      if (state.filterSize !== "all") {
        files = files.filter(f => matchSizeFilter(f.sizeBytes));
      }

      // 검색 필터
      if (q) files = files.filter(f => f.name.toLowerCase().includes(q));
      if (files.length < 2) continue;

      // 필터 적용 후 메타 재계산
      let maxScore = 0;
      let totalSize = 0;
      for (let i = 0; i < files.length; i++) {
        if (files[i].score > maxScore) maxScore = files[i].score;
        totalSize += files[i].sizeBytes;
      }

      items.push({
        type: "group", groupId: gid,
        label: getGroupLabel(files),
        score: maxScore, fileCount: files.length, totalSize,
        collapsed: state.collapsedGroups.has(gid)
      });

      // [v1.0.0] 접힌 그룹이면 파일 행 생략
      if (!state.collapsedGroups.has(gid)) {
        for (let i = 0; i < files.length; i++) {
          items.push({ type: "file", file: files[i] });
        }
      }
    }

    state.displayItems = items;

    // [v1.0.0] 자동선택 버튼 활성화 (그룹이 있을 때만)
    const hasGroups = items.some(i => i.type === "group");
    el.btnAutoSelect.disabled = !hasGroups;

    // [v1.0.0] 절약 용량 업데이트
    updateSavingsDisplay();
  }

  // [v1.0.0] 그룹 내 절약 가능 용량 계산 (가장 큰/최신 1개 제외)
  function calcGroupSavings(files) {
    if (files.length < 2) return 0;
    const sorted = [...files].sort((a, b) => b.sizeBytes - a.sizeBytes);
    return sorted.slice(1).reduce((sum, f) => sum + f.sizeBytes, 0);
  }

  // [v1.0.0] 절약 용량 표시 업데이트 (Map 기반 O(n) → O(선택수))
  function updateSavingsDisplay() {
    const n = state.selectedIds.size;
    if (n === 0) {
      el.savingsDisplay.hidden = true;
      return;
    }
    let totalSave = 0;
    state.selectedIds.forEach(id => {
      const f = state.fileById.get(id);
      if (f) totalSave += f.sizeBytes;
    });
    el.savingsDisplay.hidden = false;
    el.savingsText.textContent = t("savingsLabel", { size: formatSize(totalSave) });
  }

  // [v1.0.0] 스마트 자동 선택 — 정렬 없이 단일 패스 O(n)으로 최적화
  function autoSelectDuplicates() {
    state.selectedIds.clear();

    // 캐시된 그룹맵 사용
    const gmap = getGroupMap();
    const gids = Object.keys(gmap);

    let count = 0;
    for (let k = 0; k < gids.length; k++) {
      const files = gmap[gids[k]];
      if (files.length < 2) continue;

      // 단일 패스로 "best" 파일 탐색 (최신 날짜 → 동률 시 최대 크기)
      let bestIdx = 0;
      let bestTime = 0;
      let bestSize = 0;
      try { bestTime = new Date(files[0].date).getTime() || 0; } catch (e) { }
      bestSize = files[0].sizeBytes;

      for (let i = 1; i < files.length; i++) {
        let t2 = 0;
        try { t2 = new Date(files[i].date).getTime() || 0; } catch (e) { }
        if (t2 > bestTime || (t2 === bestTime && files[i].sizeBytes > bestSize)) {
          bestIdx = i;
          bestTime = t2;
          bestSize = files[i].sizeBytes;
        }
      }

      // best 제외하고 나머지 선택
      for (let i = 0; i < files.length; i++) {
        if (i !== bestIdx) {
          state.selectedIds.add(files[i].id);
          count++;
        }
      }
    }

    buildDisplayItems();
    renderList();
    toast("success", t("autoSelectDone", { n: count }));
  }

  el.btnAutoSelect.onclick = autoSelectDuplicates;

  // [v1.0.0] 필터/정렬 이벤트 바인딩
  el.filterExt.onchange = () => {
    state.filterExt = el.filterExt.value;
    buildDisplayItems();
    renderList();
  };

  el.filterSize.onchange = () => {
    state.filterSize = el.filterSize.value;
    buildDisplayItems();
    renderList();
  };

  el.sortSelect.onchange = () => {
    state.sortMode = el.sortSelect.value;
    buildDisplayItems();
    renderList();
  };

  // [v1.0.0] 미리보기 패널 제어
  function showPreview(file) {
    state.previewFile = file;
    el.previewPanel.hidden = false;
    el.mainGrid.classList.add("with-preview");

    // 파일 카테고리별 미리보기
    const cat = getFileCategory(file.name);
    const ext = (file.name.split(".").pop() || "").toLowerCase();

    if (cat === "image") {
      // Tauri v2 asset 프로토콜로 이미지 표시
      let src = file.path;
      try {
        if (window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.core.convertFileSrc) {
          src = window.__TAURI__.core.convertFileSrc(file.path);
        } else if (window.__TAURI__) {
          src = "https://asset.localhost/" + encodeURIComponent(file.path);
        }
      } catch (e) { /* fallback */ }
      el.previewContent.innerHTML = `<img src="${src}" alt="${escHtml(file.name)}" onerror="this.outerHTML='<div class=\\'preview-icon\\'>🖼</div><div>Cannot load image</div>'" />`;
    } else if (cat === "video") {
      el.previewContent.innerHTML = `<div class="preview-icon">🎬</div><div style="color:var(--text-dim);font-size:13px">${escHtml(file.name)}</div><div style="color:var(--text-dim);font-size:11px;margin-top:4px">${formatSize(file.sizeBytes)}</div>`;
    } else if (cat === "audio") {
      el.previewContent.innerHTML = `<div class="preview-icon">🎵</div><div style="color:var(--text-dim);font-size:13px">${escHtml(file.name)}</div><div style="color:var(--text-dim);font-size:11px;margin-top:4px">${formatSize(file.sizeBytes)}</div>`;
    } else if (cat === "document") {
      el.previewContent.innerHTML = `<div class="preview-icon">📄</div><div style="color:var(--text-dim);font-size:13px">${escHtml(file.name)}</div><div style="color:var(--text-dim);font-size:11px;margin-top:4px">${formatSize(file.sizeBytes)}</div>`;
    } else if (cat === "archive") {
      el.previewContent.innerHTML = `<div class="preview-icon">📦</div><div style="color:var(--text-dim);font-size:13px">${escHtml(file.name)}</div><div style="color:var(--text-dim);font-size:11px;margin-top:4px">${formatSize(file.sizeBytes)}</div>`;
    } else {
      el.previewContent.innerHTML = `<div class="preview-icon">📁</div><div style="color:var(--text-dim);font-size:13px">${escHtml(file.name)}</div><div style="color:var(--text-dim);font-size:11px;margin-top:4px">${formatSize(file.sizeBytes)}</div>`;
    }

    // 메타 정보
    el.previewMeta.innerHTML = `
      <div class="meta-row"><span class="meta-label">${t("previewName")}</span><span class="meta-val">${escHtml(file.name)}</span></div>
      <div class="meta-row"><span class="meta-label">${t("previewSize")}</span><span class="meta-val">${formatSize(file.sizeBytes)}</span></div>
      <div class="meta-row"><span class="meta-label">${t("previewDate")}</span><span class="meta-val">${file.date}</span></div>
      <div class="meta-row"><span class="meta-label">${t("previewPath")}</span><span class="meta-val" title="${escHtml(file.path)}" style="max-width:200px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${escHtml(file.path)}</span></div>
    `;
  }

  function hidePreview() {
    state.previewFile = null;
    el.previewPanel.hidden = true;
    el.mainGrid.classList.remove("with-preview");
  }

  el.btnPreviewClose.onclick = hidePreview;

  // ── 섹션 11b: 가상 스크롤 (렌더링) ──────────────────────
  const GRP_H = 44; // 그룹 헤더 높이
  const ROW_H = 38; // 파일 행 높이
  const BUF = 15;   // 버퍼 행 수

  // 가상 스크롤 렌더링
  let renderPending = false;

  function scheduleRender() {
    if (!renderPending) {
      renderPending = true;
      requestAnimationFrame(() => { renderList(); renderPending = false; });
    }
  }

  function renderList() {
    const container = el.fileList;
    const items = state.displayItems;

    if (!items.length) {
      const msg = state.files.length ? t("noMatch") : t("noResults");
      container.innerHTML = `<div class="empty-state"><div class="empty-icon">📂</div><div>${escHtml(msg).replace(/\n/g, "<br>")}</div></div>`;
      updateActionButtons();
      return;
    }

    const scrollTop = container.scrollTop;
    const viewH = container.clientHeight;

    // 각 아이템 위치 계산
    let totalH = 0;
    for (const item of items) {
      item._y = totalH;
      item._h = item.type === "group" ? GRP_H : ROW_H;
      totalH += item._h;
    }

    // 표시 범위 계산
    let si = 0;
    for (let i = 0; i < items.length; i++) {
      if (items[i]._y + items[i]._h >= scrollTop - ROW_H * BUF) { si = i; break; }
    }
    let ei = items.length;
    for (let i = si; i < items.length; i++) {
      if (items[i]._y > scrollTop + viewH + ROW_H * BUF) { ei = i; break; }
    }

    // HTML 생성
    const parts = [];
    parts.push(`<div class="vlist-inner" style="height:${totalH}px">`);

    for (let i = si; i < ei; i++) {
      const item = items[i];
      if (item.type === "group") {
        const collapsed = item.collapsed;
        const arrow = collapsed ? "▶" : "▼";
        parts.push(`<div class="grp-hd${collapsed ? ' collapsed' : ''}" data-gid="${item.groupId}" style="top:${item._y}px;height:${item._h}px">
        <span class="grp-arrow">${arrow}</span>
        <span class="grp-badge">${item.score.toFixed(2)}</span>
        <span class="grp-label">${escHtml(item.label)}</span>
        <span class="grp-meta">${item.fileCount} ${t("filesUnit")} · ${formatSize(item.totalSize)}</span>
      </div>`);
      } else {
        const f = item.file;
        const sel = state.selectedIds.has(f.id);
        parts.push(`<div class="file-row${sel ? " selected" : ""}" data-id="${f.id}" data-idx="${i}" style="top:${item._y}px;height:${item._h}px">
        <label class="cell-chk">
          <input type="checkbox" ${sel ? "checked" : ""} data-fid="${f.id}">
          <span class="cmark"></span>
        </label>
        <div class="fname" title="${escHtml(f.path)}">${escHtml(f.name)}</div>
        <div class="fsize">${formatSize(f.sizeBytes)}</div>
        <div class="fdate">${f.date}</div>
      </div>`);
      }
    }

    parts.push("</div>");
    container.innerHTML = parts.join("");
    updateActionButtons();
  }

  el.fileList.addEventListener("scroll", scheduleRender);

  // ── 섹션 12: 선택 관리자 ────────────────────────────────
  // [v1.0.0] Windows 탐색기 스타일 선택: Click, Ctrl+Click, Shift+Click, Checkbox

  el.fileList.addEventListener("click", (ev) => {
    // [v1.0.1] 그룹 헤더 클릭 — 접기/펼치기
    const grpHd = ev.target.closest(".grp-hd");
    if (grpHd) {
      const gid = grpHd.dataset.gid;
      if (gid) {
        if (state.collapsedGroups.has(gid)) {
          state.collapsedGroups.delete(gid);
        } else {
          state.collapsedGroups.add(gid);
        }
        buildDisplayItems();
        renderList();
      }
      return;
    }

    // [v1.0.1] 체크박스/라벨 영역 클릭 — 토글만 수행, 다른 선택 절대 해제 안함
    const chkArea = ev.target.closest(".cell-chk");
    if (chkArea) {
      // 체크박스 입력에서 fid 추출 (라벨 또는 입력 둘 다 대응)
      const inputEl = chkArea.querySelector("input[data-fid]") || ev.target.closest("input[data-fid]");
      if (inputEl) {
        const fid = inputEl.dataset.fid;
        // 브라우저 기본 체크 동작 무시 — selectedIds만으로 상태 관리
        ev.preventDefault();
        toggleSelect(fid);
        // 미리보기 표시
        const previewFile = state.fileById.get(fid);
        if (previewFile) showPreview(previewFile);
      }
      return; // 행 클릭 핸들러에 도달하지 않음
    }

    // 파일 행 클릭 (체크박스 외 영역)
    const row = ev.target.closest(".file-row");
    if (!row) return;

    const fid = row.dataset.id;
    const idx = parseInt(row.dataset.idx);

    if (ev.ctrlKey || ev.metaKey) {
      // Ctrl+클릭: 기존 선택 유지하며 토글
      toggleSelect(fid);
    } else if (ev.shiftKey && state.lastClickIdx >= 0) {
      // Shift+클릭: 범위 선택 (기존 선택 유지)
      const from = Math.min(state.lastClickIdx, idx);
      const to = Math.max(state.lastClickIdx, idx);
      for (let i = from; i <= to; i++) {
        const item = state.displayItems[i];
        if (item && item.type === "file") state.selectedIds.add(item.file.id);
      }
      renderList();
    } else {
      // [v1.0.1] 일반 클릭: 토글 (기존 선택 절대 해제 안함)
      // 선택 해제는 체크박스 직접 클릭 또는 전체선택 해제로만 가능
      toggleSelect(fid);
    }

    // [v1.0.0] 클릭한 파일 미리보기 표시
    const clickedFile = state.fileById.get(fid);
    if (clickedFile) showPreview(clickedFile);

    state.lastClickIdx = idx;
  });

  // 우클릭: 파일 컨텍스트 메뉴
  el.fileList.addEventListener("contextmenu", (ev) => {
    const row = ev.target.closest(".file-row");
    if (!row) return;
    ev.preventDefault();
    const fid = row.dataset.id;
    const file = state.fileById.get(fid);
    if (!file) return;

    // [v1.0.1] 우클릭한 파일이 선택 안 되어 있으면 기존 선택에 추가만 (켈리 절대 안 함)
    if (!state.selectedIds.has(fid)) {
      state.selectedIds.add(fid);
      renderList();
    }

    const dir = file.path.substring(0, file.path.lastIndexOf("\\") || file.path.lastIndexOf("/"));
    showCtx(ev.clientX, ev.clientY, [
      { label: t("openExplorer"), icon: "📂", action: () => cmd("open_in_explorer", { path: dir }) },
      { label: t("copyPath"), icon: "📋", action: () => { navigator.clipboard.writeText(file.path); toast("info", t("copied")); } },
      { sep: true },
      { label: t("deleteSelected"), icon: "🗑", action: () => deleteSelected() }
    ]);
  });

  function toggleSelect(fid) {
    if (state.selectedIds.has(fid)) state.selectedIds.delete(fid);
    else state.selectedIds.add(fid);
    renderList();
  }

  // 전체 선택
  el.chkAll.onchange = () => {
    if (el.chkAll.checked) {
      state.displayItems.forEach(item => {
        if (item.type === "file") state.selectedIds.add(item.file.id);
      });
    } else {
      state.selectedIds.clear();
    }
    renderList();
  };

  // [v1.0.1] stale ID 정리 — selectedIds에 존재하지 않는 파일 ID 제거
  function cleanupSelectedIds() {
    const stale = [];
    state.selectedIds.forEach(id => {
      if (!state.fileById.has(id)) stale.push(id);
    });
    stale.forEach(id => state.selectedIds.delete(id));
  }

  function updateActionButtons() {
    cleanupSelectedIds(); // [v1.0.1] stale ID 정리
    const n = state.selectedIds.size;
    el.btnDelete.disabled = n === 0;
    el.btnUndo.disabled = state.deleteStack.length === 0;
    if (n > 0) {
      el.badgeDel.textContent = n;
      el.badgeDel.hidden = false;
    } else {
      el.badgeDel.hidden = true;
    }
    updateSavingsDisplay(); // [v1.0.0] 절약 용량 표시 업데이트
    updateStatus();
  }

  // [v1.0.1] 드래그 선택 (체크박스 영역 제외)
  let dragStart = null;
  el.fileList.addEventListener("mousedown", (ev) => {
    if (ev.button !== 0) return;
    // [v1.0.1] 체크박스/라벨 영역이면 드래그 무시
    if (ev.target.closest(".cell-chk") || ev.target.closest("input")) return;
    const row = ev.target.closest(".file-row");
    if (!row) return;
    dragStart = { idx: parseInt(row.dataset.idx), y: ev.clientY };
  });

  document.addEventListener("mousemove", (ev) => {
    if (!dragStart) return;
    const dy = Math.abs(ev.clientY - dragStart.y);
    if (dy < 5) return; // 최소 드래그 거리

    // 현재 마우스 위치에서 가장 가까운 아이템 찾기
    const rect = el.fileList.getBoundingClientRect();
    const relY = ev.clientY - rect.top + el.fileList.scrollTop;
    let curIdx = -1;
    for (let i = 0; i < state.displayItems.length; i++) {
      const item = state.displayItems[i];
      if (item._y <= relY && relY < item._y + item._h) { curIdx = i; break; }
    }
    if (curIdx < 0) return;

    // [v1.0.1] 드래그는 기존 선택에 추가만 (콈리 절대 안 함)
    const from = Math.min(dragStart.idx, curIdx);
    const to = Math.max(dragStart.idx, curIdx);
    for (let i = from; i <= to; i++) {
      const item = state.displayItems[i];
      if (item && item.type === "file") state.selectedIds.add(item.file.id);
    }
    scheduleRender();
  });

  document.addEventListener("mouseup", () => { dragStart = null; });

  // ── 섹션 13: 액션 핸들러 ────────────────────────────────
  el.btnDelete.onclick = () => deleteSelected();

  async function deleteSelected() {
    const ids = [...state.selectedIds];
    if (!ids.length) return;

    const ok = await showConfirm(
      t("confirmTitle"),
      t("confirmMsg", { n: ids.length })
    );
    if (!ok) return;

    const paths = [];
    const removed = [];
    // [v1.0.1] Set 기반 조회로 O(n²) → O(n) 최적화
    const idSet = new Set(ids);
    ids.forEach(id => {
      const f = state.fileById.get(id);
      if (f) { paths.push(f.path); removed.push(f); }
    });

    try {
      await cmd("delete_files", { paths });

      // [v1.0.1] UI에서 제거 — Set 기반 필터
      state.files = state.files.filter(f => !idSet.has(f.id));
      rebuildFileIndex(); // [v1.0.0] 인덱스 + 그룹캐시 재구축
      state.selectedIds.clear();
      state.deleteStack.push(removed);
      buildDisplayItems();
      renderList();
      toast("success", t("deleteSuccess", { n: removed.length }));
    } catch (err) {
      const msg = String(err);
      if (msg.toLowerCase().includes("permission") || msg.toLowerCase().includes("denied") || msg.toLowerCase().includes("access")) {
        toast("error", t("adminRequired"));
      } else {
        toast("error", t("deleteFail", { msg }));
      }
    }
  }

  // Undo: UI 목록에 복원 (휴지통에서의 물리적 복원은 OS 한계로 불가)
  el.btnUndo.onclick = () => {
    if (!state.deleteStack.length) return;
    const restored = state.deleteStack.pop();
    state.files.push(...restored);
    rebuildFileIndex(); // [v1.0.0] 인덱스 재구축
    buildDisplayItems();
    renderList();
    toast("info", t("undone", { n: restored.length }));
  };

  // ── 섹션 14: 컨텍스트 메뉴 ──────────────────────────────
  function showCtx(x, y, items) {
    let html = "";
    items.forEach(item => {
      if (item.sep) { html += '<div class="ctx-sep"></div>'; return; }
      html += `<div class="ctx-item" data-action="${item.label}">
      <span>${item.icon || ""}</span><span>${escHtml(item.label)}</span>
    </div>`;
    });
    el.ctxMenu.innerHTML = html;
    el.ctxMenu.style.left = x + "px";
    el.ctxMenu.style.top = y + "px";
    el.ctxMenu.hidden = false;

    // 화면 밖으로 넘어가지 않도록 보정
    requestAnimationFrame(() => {
      const r = el.ctxMenu.getBoundingClientRect();
      if (r.right > window.innerWidth) el.ctxMenu.style.left = (x - r.width) + "px";
      if (r.bottom > window.innerHeight) el.ctxMenu.style.top = (y - r.height) + "px";
    });

    // 클릭 이벤트 바인딩
    el.ctxMenu.querySelectorAll(".ctx-item").forEach((el, i) => {
      const actionItems = items.filter(it => !it.sep);
      el.onclick = () => {
        hideCtx();
        if (actionItems[i]) actionItems[i].action();
      };
    });
  }

  function hideCtx() { el.ctxMenu.hidden = true; }
  document.addEventListener("click", () => hideCtx());
  document.addEventListener("contextmenu", (ev) => {
    if (!ev.target.closest(".tree-node") && !ev.target.closest(".file-row")) hideCtx();
  });

  // ── 섹션 15: 상태바 ────────────────────────────────────
  function updateStatus() {
    el.stText.textContent = state.isScanning ? t("scanning") : t("ready");
    el.stScanned.textContent = `${state.stats.scanned} ${t("scanned")}`;
    el.stGroups.textContent = `${state.stats.groups} ${t("groups")}`;

    const selCount = state.selectedIds.size;
    if (selCount > 0) {
      let selSize = 0;
      state.selectedIds.forEach(id => {
        const f = state.fileById.get(id);
        if (f) selSize += f.sizeBytes;
      });
      el.stSelected.textContent = `${selCount} ${t("selected")} (${formatSize(selSize)})`;
    } else {
      el.stSelected.textContent = "";
    }
  }

  // ── 섹션 16: 검색 ──────────────────────────────────────
  const doSearch = debounce(() => {
    state.searchQuery = el.searchInput.value.trim();
    el.btnSearchClear.hidden = !state.searchQuery;
    buildDisplayItems();
    renderList();
  }, 200);

  el.searchInput.addEventListener("input", doSearch);
  el.btnSearchClear.onclick = () => {
    el.searchInput.value = "";
    state.searchQuery = "";
    el.btnSearchClear.hidden = true;
    buildDisplayItems();
    renderList();
  };

  // ── 섹션 17: 키보드 단축키 ──────────────────────────────
  document.addEventListener("keydown", (ev) => {
    // Escape: 모달 닫기, 선택 해제, 컨텍스트 메뉴 닫기
    if (ev.key === "Escape") {
      hideCtx();
      if (!el.modalSettings.hidden) { el.modalSettings.hidden = true; return; }
      if (!el.modalConfirm.hidden) { el.modalConfirm.hidden = true; if (confirmResolve) confirmResolve(false); confirmResolve = null; return; }
      if (state.selectedIds.size) { state.selectedIds.clear(); renderList(); return; }
      if (state.searchQuery) { el.searchInput.value = ""; state.searchQuery = ""; el.btnSearchClear.hidden = true; buildDisplayItems(); renderList(); return; }
    }

    // Ctrl+A: 전체 선택
    if ((ev.ctrlKey || ev.metaKey) && ev.key === "a") {
      ev.preventDefault();
      state.displayItems.forEach(item => {
        if (item.type === "file") state.selectedIds.add(item.file.id);
      });
      el.chkAll.checked = true;
      renderList();
    }

    // Delete: 선택 삭제
    if (ev.key === "Delete" && state.selectedIds.size) {
      ev.preventDefault();
      deleteSelected();
    }

    // Ctrl+Z: Undo
    if ((ev.ctrlKey || ev.metaKey) && ev.key === "z") {
      ev.preventDefault();
      el.btnUndo.click();
    }

    // F5: 다시 스캔
    if (ev.key === "F5" && !state.isScanning && state.scanPath) {
      ev.preventDefault();
      startScan();
    }
  });

  // ── 초기화 ──────────────────────────────────────────────
  function init() {
    initTauri();
    listenProgress();
    applyI18n();
    loadTree();
    updateStatus();
    renderList();
  }

  init();

}); // end DOMContentLoaded
