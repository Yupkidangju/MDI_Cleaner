<!-- [v2.0.0-alpha.3] ScanView.svelte — 유사도 스캔 그룹핑 뷰 (패널 내 렌더링) -->
<!-- v1.1.0 기능 이식: 그룹핑 뷰, 프로그레스, 자동선택, 필터/정렬 -->
<!-- 핵심 차별점: 패널 안에 들어가며, 반대쪽 패널로 파일 복사/이동 가능 -->
<script>
    import { onDestroy } from "svelte";
    import { cmd, listen } from "../lib/tauri.js";
    import { t } from "../lib/i18n.svelte.js";
    import { createFileOperationJobId } from "../lib/file-operation-job.js";
    import { selectVerifiedDuplicates } from "../lib/exact-selection.js";
    import {
        commandRouter,
        isEditableShortcutTarget,
        isModalShortcutSuspended,
    } from "../lib/command-router.js";
    import { updateSelection } from "../lib/selection-model.js";
    import { computeVirtualGalleryWindow } from "../lib/virtual-gallery.js";
    import { nextVirtualIndex, scrollTopForVirtualIndex } from "../lib/virtual-keyboard.js";
    import { paneJobRegistry } from "../lib/pane-job-registry.js";
    import { partitionOperationPaths } from "../lib/file-operation-result.js";
    import { createAsyncListenerGroup } from "../lib/async-listener-group.js";
    import { formatSize } from "../lib/utils.js";
    import ConfirmDialog from "./ConfirmDialog.svelte";
    import FileOpProgress from "./FileOpProgress.svelte";

    // [v2.0.0-alpha.3] 부모(TabGroup)에서 전달하는 props
    let {
        scanSession = null, // [Phase 3A] 탭별·패널별 스캔 세션
        scanPath = "", // 스캔 대상 경로
        scanId = "", // 백엔드 이벤트 필터링용 세션 ID
        tabId = "", // 소유 탭 ID
        oppositePath = "", // 반대쪽 패널 경로 (복사/이동 대상)
        side = "left", // 이 패널의 위치 ("left" | "right")
        isActive = false,
        onSessionChange = () => {}, // 세션 상태 패치 콜백
        onClose, // 스캔 뷰 닫기 콜백
    } = $props();

    function toSet(value) {
        if (value instanceof Set) return new Set(value);
        return new Set(Array.isArray(value) ? value : []);
    }

    function toArray(value) {
        if (value instanceof Set) return [...value];
        return Array.isArray(value) ? value : [];
    }

    // ═══════════════════════════════════════════════════════════════════
    // 상태 관리
    // ═══════════════════════════════════════════════════════════════════
    let files = $state([]); // 전체 파일 배열 (ScanResult.files)
    let selectedIds = $state(new Set()); // 선택된 파일 ID
    let collapsedGroups = $state(new Set()); // 접힌 그룹 ID
    let searchQuery = $state(""); // 검색어
    let sortMode = $state("score"); // 정렬: score | savings | count | name
    let filterExt = $state("all"); // 확장자 필터
    let filterSize = $state("all"); // 크기 필터
    let stats = $state({ scanned: 0, groups: 0 });
    let fileOpVisible = $state(false);
    let fileOpJobId = $state("");
    let groupListEl = $state(null);
    let groupScrollTop = $state(0);
    let groupViewportHeight = $state(400);
    let focusedScanFileIndex = $state(0);
    const SCAN_ROW_HEIGHT = 32;
    const SCAN_OVERSCAN_ROWS = 10;
    $effect(() => {
        focusedScanFileIndex = Math.max(0, Math.min(focusedScanFileIndex, selectableItems.length - 1));
    });

    function beginPaneJob(jobId) {
        if (paneJobRegistry.start(`${tabId}:${side}`, jobId, "file")) return true;
        window.__mdi_toast?.(t("paneJobAlreadyActive"), "warn", 3000);
        return false;
    }

    $effect(() => {
        const activeJobId = paneJobRegistry.active(`${tabId}:${side}`);
        if (!activeJobId) return;
        fileOpJobId = activeJobId;
        fileOpVisible = true;
    });

    function finishPaneJob(jobId) {
        paneJobRegistry.finishOwner(`${tabId}:${side}`, jobId);
    }

    // 스캔 진행 상태
    let isScanning = $state(false);
    let scanPercent = $state(0);
    let scanPhase = $state(""); // "" | "scanning" | "grouping"
    let scanInfo = $state(""); // 단계 설명 메시지
    let scanTotal = $state(0);
    let scanDone = $state(0);
    let scanSpeed = $state(0);
    let scanElapsed = $state(0);
    let scanStartTime = $state(0);
    let scanAttempted = $state(false);
    let sessionHydrated = false;

    // Phase 3A: 탭 전환으로 재생성된 ScanView는 부모의 세션 스냅샷을 1회 복원합니다.
    $effect(() => {
        if (sessionHydrated) return;
        sessionHydrated = true;
        const session = scanSession;
        if (!session) return;

        files = session.files || [];
        selectedIds = toSet(session.selectedIds);
        collapsedGroups = toSet(session.collapsedGroups);
        searchQuery = session.searchQuery || "";
        sortMode = session.sortMode || "score";
        filterExt = session.filterExt || "all";
        filterSize = session.filterSize || "all";
        stats = session.stats || { scanned: 0, groups: 0 };
        isScanning = false;
        scanPercent = session.scanPercent || 0;
        scanPhase = session.scanPhase || "";
        scanInfo = session.scanInfo || "";
        scanTotal = session.scanTotal || 0;
        scanDone = session.scanDone || 0;
        scanSpeed = session.scanSpeed || 0;
        scanElapsed = session.scanElapsed || 0;
        scanStartTime = session.scanStartTime || 0;
        scanAttempted = session.isScanning ? false : session.scanAttempted || false;
    });

    // 확인 다이얼로그 상태
    let confirmDialog = $state({
        visible: false,
        title: "",
        message: "",
        items: [],
        variant: "danger",
        confirmText: "",
        action: () => {},
    });

    // ═══════════════════════════════════════════════════════════════════
    // 파일 인덱스 — O(1) 조회
    // ═══════════════════════════════════════════════════════════════════
    let fileById = $derived.by(() => {
        const m = new Map();
        for (const f of files) m.set(f.id, f);
        return m;
    });

    // ═══════════════════════════════════════════════════════════════════
    // 확장자 → 카테고리 매핑 (v1.1.0 이식)
    // ═══════════════════════════════════════════════════════════════════
    const EXT_MAP = {
        image: [
            "jpg",
            "jpeg",
            "png",
            "gif",
            "bmp",
            "webp",
            "svg",
            "ico",
            "tiff",
            "tif",
            "avif",
            "heic",
            "heif",
            "raw",
            "cr2",
            "nef",
        ],
        video: [
            "mp4",
            "avi",
            "mkv",
            "mov",
            "wmv",
            "flv",
            "webm",
            "m4v",
            "mpg",
            "mpeg",
            "3gp",
            "ts",
            "vob",
        ],
        audio: [
            "mp3",
            "wav",
            "flac",
            "aac",
            "ogg",
            "wma",
            "m4a",
            "opus",
            "aiff",
            "alac",
        ],
        document: [
            "pdf",
            "doc",
            "docx",
            "xls",
            "xlsx",
            "ppt",
            "pptx",
            "txt",
            "rtf",
            "csv",
            "odt",
            "ods",
            "hwp",
            "hwpx",
            "md",
        ],
        archive: [
            "zip",
            "rar",
            "7z",
            "tar",
            "gz",
            "bz2",
            "xz",
            "cab",
            "iso",
            "dmg",
            "lzma",
        ],
    };

    function getFileCategory(name) {
        const ext = (name.split(".").pop() || "").toLowerCase();
        for (const [cat, exts] of Object.entries(EXT_MAP)) {
            if (exts.includes(ext)) return cat;
        }
        return "other";
    }

    // 크기 필터 조건
    function matchSizeFilter(sizeBytes) {
        switch (filterSize) {
            case "100mb":
                return sizeBytes >= 100 * 1024 * 1024;
            case "10mb":
                return sizeBytes >= 10 * 1024 * 1024;
            case "1mb":
                return sizeBytes >= 1024 * 1024;
            case "under1mb":
                return sizeBytes < 1024 * 1024;
            default:
                return true;
        }
    }

    // ═══════════════════════════════════════════════════════════════════
    // 그룹맵 + 디스플레이 아이템 빌드 (v1.1.0 이식)
    // ═══════════════════════════════════════════════════════════════════

    // 그룹 라벨 추출: 공통 토큰 기반
    function getGroupLabel(groupFiles) {
        if (!groupFiles.length) return "Unknown";
        if (groupFiles.length === 1) return groupFiles[0].name;
        const tokenize = (n) => {
            const stem =
                n.lastIndexOf(".") > 0 ? n.substring(0, n.lastIndexOf(".")) : n;
            return stem
                .split(/[^a-zA-Z0-9\u3040-\u9fff\uac00-\ud7af]+/)
                .filter((t) => t.length > 0);
        };
        const sets = groupFiles.map((f) => tokenize(f.name));
        const common = sets[0].filter((tk) =>
            sets.every((s) =>
                s.some((x) => x.toLowerCase() === tk.toLowerCase()),
            ),
        );
        return common.length > 0 ? common.join(" ") : groupFiles[0].name;
    }

    // 그룹 내 절약 가능 용량 (가장 큰 1개 제외 합계)
    function calcGroupSavings(groupFiles) {
        if (groupFiles.length < 2) return 0;
        const sorted = [...groupFiles].sort(
            (a, b) => b.sizeBytes - a.sizeBytes,
        );
        return sorted.slice(1).reduce((sum, f) => sum + f.sizeBytes, 0);
    }

    // 디스플레이 아이템 (그룹 헤더 + 파일 행 인터리빙)
    let displayItems = $derived.by(() => {
        const items = [];
        const q = searchQuery.toLowerCase();

        // 그룹맵 빌드
        const gmap = Object.create(null);
        for (const f of files) {
            if (!gmap[f.groupId]) gmap[f.groupId] = [f];
            else gmap[f.groupId].push(f);
        }

        // 2개 이상 그룹만 표시
        let gids = Object.keys(gmap).filter((gid) => gmap[gid].length >= 2);

        // 정렬
        gids.sort((a, b) => {
            switch (sortMode) {
                case "savings":
                    return (
                        calcGroupSavings(gmap[b]) - calcGroupSavings(gmap[a])
                    );
                case "count":
                    return gmap[b].length - gmap[a].length;
                case "name":
                    return getGroupLabel(gmap[a]).localeCompare(
                        getGroupLabel(gmap[b]),
                    );
                default: {
                    const maxA = Math.max(...gmap[a].map((f) => f.score));
                    const maxB = Math.max(...gmap[b].map((f) => f.score));
                    return maxB - maxA;
                }
            }
        });

        for (const gid of gids) {
            let gFiles = gmap[gid];

            // 확장자 필터
            if (filterExt !== "all") {
                gFiles = gFiles.filter(
                    (f) => getFileCategory(f.name) === filterExt,
                );
            }
            // 크기 필터
            if (filterSize !== "all") {
                gFiles = gFiles.filter((f) => matchSizeFilter(f.sizeBytes));
            }
            // 검색 필터
            if (q)
                gFiles = gFiles.filter((f) => f.name.toLowerCase().includes(q));
            if (gFiles.length < 2) continue;

            // 메타데이터 계산
            let maxScore = 0,
                totalSize = 0;
            for (const f of gFiles) {
                if (f.score > maxScore) maxScore = f.score;
                totalSize += f.sizeBytes;
            }

            items.push({
                type: "group",
                groupId: gid,
                label: getGroupLabel(gFiles),
                score: maxScore,
                fileCount: gFiles.length,
                totalSize,
                collapsed: collapsedGroups.has(gid),
            });

            // 접히지 않은 그룹만 파일 행 추가
            if (!collapsedGroups.has(gid)) {
                for (const f of gFiles) {
                    items.push({ type: "file", file: f });
                }
            }
        }

        return items.map((item, displayIndex) => ({ ...item, displayIndex }));
    });

    let selectableItems = $derived(
        displayItems.filter((item) => item.type === "file"),
    );
    let selectableIndexById = $derived.by(() => {
        const index = new Map();
        selectableItems.forEach((item, position) => index.set(item.file.id, position));
        return index;
    });
    let scanVirtualWindow = $derived(computeVirtualGalleryWindow({
        itemCount: displayItems.length,
        columnCount: 1,
        rowHeight: SCAN_ROW_HEIGHT,
        viewportHeight: groupViewportHeight,
        scrollTop: groupScrollTop,
        overscanRows: SCAN_OVERSCAN_ROWS,
    }));
    let visibleDisplayItems = $derived(
        displayItems.slice(scanVirtualWindow.startIndex, scanVirtualWindow.endIndex),
    );

    $effect(() => {
        if (!groupListEl) return;
        const resize = new ResizeObserver(([entry]) => {
            groupViewportHeight = entry.contentRect.height;
        });
        resize.observe(groupListEl);
        return () => resize.disconnect();
    });

    // 선택된 파일 용량 합산
    let savingsInfo = $derived.by(() => {
        let total = 0;
        for (const id of selectedIds) {
            const f = fileById.get(id);
            if (f) total += f.sizeBytes;
        }
        return { count: selectedIds.size, size: total };
    });

    // ═══════════════════════════════════════════════════════════════════
    // 스캔 실행
    // ═══════════════════════════════════════════════════════════════════
    let scanListeners = null;
    let timerInterval = null;
    let activeRunId = "";
    let cancelRequestedRunId = "";
    let runSequence = 0;
    let disposed = false;

    function persistSession(patch = {}) {
        onSessionChange({
            files,
            selectedIds: toArray(selectedIds),
            collapsedGroups: toArray(collapsedGroups),
            searchQuery,
            sortMode,
            filterExt,
            filterSize,
            stats,
            isScanning,
            scanPercent,
            scanPhase,
            scanInfo,
            scanTotal,
            scanDone,
            scanSpeed,
            scanElapsed,
            scanStartTime,
            scanAttempted,
            ...patch,
        });
    }

    async function startScan() {
        if (isScanning || disposed) return;
        if (!scanPath) {
            window.__mdi_toast?.(t("selectFolder"), "warn", 2000);
            return;
        }

        const runId = `${scanId || `${tabId}-${side}`}-run-${++runSequence}-${Date.now()}`;
        activeRunId = runId;
        cancelRequestedRunId = "";
        scanListeners?.dispose();
        const listeners = createAsyncListenerGroup();
        scanListeners = listeners;
        isScanning = true;
        scanPhase = "scanning";
        scanPercent = 0;
        scanDone = 0;
        scanTotal = 0;
        scanSpeed = 0;
        scanElapsed = 0;
        scanInfo = "";
        scanStartTime = Date.now();

        // 경과 시간 타이머
        clearInterval(timerInterval);
        timerInterval = setInterval(() => {
            scanElapsed = (Date.now() - scanStartTime) / 1000;
        }, 500);

        // 프로그레스 리스너 등록
        if (listen) {
            await Promise.all([
              listeners.add(listen("scan-progress", (ev) => {
                const d = ev.payload;
                if (!d || d.percent === undefined) return;
                if (disposed || activeRunId !== runId || d.scanId !== runId) return;
                scanPhase = "scanning";
                scanPercent = d.percent;
                scanDone = d.processed || 0;
                scanTotal = d.total || 0;
                const elapsed = (Date.now() - scanStartTime) / 1000;
                scanSpeed = elapsed > 0 ? Math.round(scanDone / elapsed) : 0;
                if (d.percent >= 100) scanInfo = t("analyzing");
              })),
              listeners.add(listen("scan-grouping", (ev) => {
                const d = ev.payload;
                if (!d || d.percent === undefined) return;
                if (disposed || activeRunId !== runId || d.scanId !== runId) return;
                scanPhase = "grouping";
                scanPercent = d.percent;
                scanDone = d.processed || 0;
                scanTotal = d.total || 0;
                const phaseMap = {
                    hash: t("groupPhaseHash"),
                    index: t("groupPhaseIndex"),
                    compare: t("groupPhaseCompare"),
                    merge: t("groupPhaseMerge"),
                    finalize: t("groupPhaseFinalize"),
                    done: "",
                };
                scanInfo = phaseMap[d.phase] || t("analyzing");
              })),
            ]);
        }

        if (disposed || activeRunId !== runId) {
            listeners.dispose();
            return;
        }

        // prepare + scan 호출 — Phase 3A 세션 식별자를 백엔드에 전달
        try {
            await cmd("prepare_scan", { scanId: runId });
            if (disposed || activeRunId !== runId || cancelRequestedRunId === runId) {
                await cmd("cancel_scan", { scanId: runId });
                return;
            }
            const result = await cmd("scan_path", { path: scanPath, scanId: runId, tabId, side });
            if (disposed || activeRunId !== runId || result?.scanId !== runId) return;
            if (result) {
                files = result.files || [];
                stats = result.stats || { scanned: 0, groups: 0 };
                selectedIds = new Set();
                persistSession({ files, stats, selectedIds: [] });
                window.__mdi_toast?.(
                    t(result.complete === false ? "scanIncomplete" : "scanComplete", { n: stats.scanned, g: stats.groups }),
                    result.complete === false ? "warn" : "success",
                    3000,
                );
                for (const warning of result.warnings || []) {
                    window.__mdi_toast?.(warning, "warn", 5000);
                }
            }
        } catch (err) {
            if (disposed || activeRunId !== runId) return;
            const msg = String(err);
            if (msg.includes("cancelled")) {
                window.__mdi_toast?.(t("scanCancelled"), "info", 2000);
            } else {
                window.__mdi_toast?.(`⚠️ ${msg}`, "error", 5000);
            }
        } finally {
            finishScan(runId);
        }
    }

    function finishScan(runId = activeRunId) {
        if (disposed || runId !== activeRunId) return;
        isScanning = false;
        scanPhase = "";
        clearInterval(timerInterval);
        timerInterval = null;
        scanListeners?.dispose();
        scanListeners = null;
        activeRunId = "";
        persistSession({ isScanning: false, scanPhase: "" });
    }

    async function cancelScan() {
        const runId = activeRunId;
        if (!runId) return;
        cancelRequestedRunId = runId;
        try {
            await cmd("cancel_scan", { scanId: runId });
        } catch (error) {
            window.__mdi_toast?.(String(error), "error", 5000);
        }
    }

    onDestroy(() => {
        disposed = true;
        const runId = activeRunId;
        if (runId) cmd("cancel_scan", { scanId: runId }).catch(() => {});
        isScanning = false;
        if (runId) { scanAttempted = false; persistSession({ isScanning: false, scanAttempted: false }); }
        scanListeners?.dispose();
        scanListeners = null;
        clearInterval(timerInterval);
        timerInterval = null;
    });

    // ═══════════════════════════════════════════════════════════════════
    // 선택 관리
    // ═══════════════════════════════════════════════════════════════════
    let lastClickIdx = -1;

    function toggleSelect(fid) {
        const next = new Set(selectedIds);
        if (next.has(fid)) next.delete(fid);
        else next.add(fid);
        selectedIds = next;
    }

    function handleFileClick(file, idx, e) {
        e.currentTarget?.focus();
        const ids = selectableItems.map((item) => item.file.id);
        const fileIndex = selectableIndexById.get(file.id) ?? -1;
        const state = updateSelection({
            ids,
            selected: selectedIds,
            index: fileIndex,
            anchor: lastClickIdx,
            ctrlKey: e.ctrlKey || e.metaKey,
            shiftKey: e.shiftKey,
        });
        selectedIds = state.selected;
        lastClickIdx = state.anchor;
    }

    function handleScanFileKeydown(file, item, event) {
        if (event.key === "Enter") {
            event.preventDefault();
            cmd("open_item", { path: file.path }).catch((error) => {
                window.__mdi_toast?.(
                    t("operationFailed", { msg: error }),
                    "error",
                    4000,
                );
            });
            return;
        }
        if (event.key === " ") {
            event.preventDefault();
            handleFileClick(file, item.displayIndex, event);
            return;
        }
        if (!["ArrowDown", "ArrowUp", "Home", "End"].includes(event.key)) return;
        event.preventDefault();
        const current = selectableIndexById.get(file.id) ?? -1;
        const next = nextVirtualIndex({
            currentIndex: current,
            key: event.key,
            itemCount: selectableItems.length,
            columnCount: 1,
        });
        const nextItem = selectableItems[next];
        if (!nextItem) return;
        focusedScanFileIndex = next;
        if (!event.ctrlKey || event.shiftKey) {
            const state = updateSelection({
                ids: selectableItems.map((entry) => entry.file.id),
                selected: selectedIds,
                index: next,
                anchor: lastClickIdx,
                shiftKey: event.shiftKey,
            });
            selectedIds = state.selected;
            lastClickIdx = state.anchor;
        }
        const nextScroll = scrollTopForVirtualIndex({
            index: nextItem.displayIndex,
            rowHeight: SCAN_ROW_HEIGHT,
            columnCount: 1,
            viewportHeight: groupViewportHeight,
            scrollTop: groupScrollTop,
        });
        if (nextScroll !== groupScrollTop) {
            groupScrollTop = nextScroll;
            groupListEl.scrollTop = nextScroll;
        }
        requestAnimationFrame(() => {
            groupListEl
                ?.querySelector(`[data-scan-file-index="${next}"]`)
                ?.focus();
        });
    }

    function handleGroupKeydown(groupId, event) {
        if (event.key === "Enter" || event.key === " ") {
            event.preventDefault();
            handleGroupClick(groupId);
        }
    }

    function handleGroupClick(gid) {
        const next = new Set(collapsedGroups);
        if (next.has(gid)) next.delete(gid);
        else next.add(gid);
        collapsedGroups = next;
    }

    function selectAll() {
        const next = new Set();
        for (const item of displayItems) {
            if (item.type === "file") next.add(item.file.id);
        }
        selectedIds = next;
    }

    function clearSelection() {
        selectedIds = new Set();
    }

    // ═══════════════════════════════════════════════════════════════════
    // 자동 선택 (최신+최대 보존) — v1.1.0 이식
    // ═══════════════════════════════════════════════════════════════════
    function autoSelectDuplicates() {
        const next = selectVerifiedDuplicates(files);
        selectedIds = next;
        window.__mdi_toast?.(
            t("autoSelectDone", { n: next.size }),
            "success",
            3000,
        );
    }

    // ═══════════════════════════════════════════════════════════════════
    // 삭제 + Undo
    // ═══════════════════════════════════════════════════════════════════
    function doDeleteRequest() {
        if (paneJobRegistry.active(`${tabId}:${side}`)) return;
        const ids = [...selectedIds];
        if (!ids.length) return;

        const names = ids
            .map((id) => fileById.get(id)?.name || id)
            .slice(0, 10);
        confirmDialog = {
            visible: true,
            title: t("confirmTitle"),
            message: t("confirmMsg", { n: ids.length }),
            items: names,
            variant: "danger",
            confirmText: `🗑 ${ids.length}`,
            action: () => doDeleteConfirmed(ids),
        };
    }

    async function doDeleteConfirmed(ids) {
        const paths = [];
        const removed = [];
        for (const id of ids) {
            const f = fileById.get(id);
            if (f) {
                paths.push(f.path);
                removed.push(f);
            }
        }

        try {
            const items = removed.map((file) => ({
                path: file.path,
                expected: {
                    sizeBytes: file.sizeBytes,
                    modifiedTicks: file.modifiedTicks,
                    creationTicks: file.creationTicks,
                    volumeId: file.volumeId,
                    fileId: file.fileId,
                    contentHash: file.contentHash,
                },
            }));
            const result = await cmd("delete_verified_items", { items });
            const completed = new Set(result.completedPaths || []);
            files = files.filter((file) => !completed.has(file.path));
            selectedIds = new Set();
            for (const error of result.errors || []) {
                window.__mdi_toast?.(error, "error", 5000);
            }
            if (result.success > 0) {
                window.__mdi_toast?.(
                    t("deleteSuccess", { n: result.success }),
                    "success",
                    3000,
                );
            }
        } catch (err) {
            const msg = String(err);
            if (
                msg.includes("Permission") ||
                msg.includes("denied") ||
                msg.includes("Access")
            ) {
                window.__mdi_toast?.(
                    `🔒 ${t("adminRequired")}`,
                    "error",
                    5000,
                );
            } else {
                window.__mdi_toast?.(t("deleteFail", { msg }), "error", 5000);
            }
        }
    }

    // ═══════════════════════════════════════════════════════════════════
    // [v2.0.0-alpha.3] 반대쪽 패널로 복사/이동
    // ═══════════════════════════════════════════════════════════════════
    async function copyToOpposite() {
        if (!oppositePath) {
            window.__mdi_toast?.(
                t("oppositeFolderFirst"),
                "warn",
                2000,
            );
            return;
        }
        const paths = [];
        for (const id of selectedIds) {
            const f = fileById.get(id);
            if (f) paths.push(f.path);
        }
        if (!paths.length) return;

        const jobId = createFileOperationJobId("copy", `${tabId}-${side}-scan`);
        if (!beginPaneJob(jobId)) return;
        fileOpJobId = jobId;
        fileOpVisible = true;
        await new Promise((resolve) => setTimeout(resolve, 100));
        try {
            const result = await cmd("copy_files", {
                jobId,
                sources: paths,
                destDir: oppositePath,
                onConflict: "ask",
            });
            // 반대쪽 패널 자동 새로고침
            window.dispatchEvent(
                new CustomEvent("mdi-pane-refresh", {
                    detail: { path: oppositePath },
                }),
            );
            if (result.success > 0) {
                window.__mdi_toast?.(
                    `📋 ${t("copyFilesComplete", { n: result.success })}`,
                    "success",
                    3000,
                );
            }
            for (const error of result.errors || []) {
                window.__mdi_toast?.(error, "error", 5000);
            }
        } catch (err) {
            window.__mdi_toast?.(`⚠️ ${t("copyFailedShort", { msg: err })}`, "error", 5000);
        } finally {
            fileOpVisible = false;
            if (fileOpJobId === jobId) fileOpJobId = "";
            finishPaneJob(jobId);
        }
    }

    async function moveToOpposite() {
        if (!oppositePath) {
            window.__mdi_toast?.(
                t("oppositeFolderFirst"),
                "warn",
                2000,
            );
            return;
        }
        const paths = [];
        for (const id of selectedIds) {
            const f = fileById.get(id);
            if (f) {
                paths.push(f.path);
            }
        }
        if (!paths.length) return;

        const jobId = createFileOperationJobId("move", `${tabId}-${side}-scan`);
        if (!beginPaneJob(jobId)) return;
        fileOpJobId = jobId;
        fileOpVisible = true;
        await new Promise((resolve) => setTimeout(resolve, 100));
        try {
            const result = await cmd("move_files", {
                jobId,
                sources: paths,
                destDir: oppositePath,
                onConflict: "ask",
            });
            // 백엔드가 완료를 증명한 원본만 현재 결과에서 제거한다.
            const { completed } = partitionOperationPaths(paths, result);
            const completedSet = new Set(completed);
            const completedIds = new Set(
                files.filter((file) => completedSet.has(file.path)).map((file) => file.id),
            );
            files = files.filter((file) => !completedSet.has(file.path));
            selectedIds = new Set([...selectedIds].filter((id) => !completedIds.has(id)));
            // 반대쪽 패널 자동 새로고침
            window.dispatchEvent(
                new CustomEvent("mdi-pane-refresh", {
                    detail: { path: oppositePath },
                }),
            );
            if (result.success > 0) {
                window.__mdi_toast?.(
                    `📦 ${t("moveFilesComplete", { n: result.success })}`,
                    "success",
                    3000,
                );
            }
            for (const error of result.errors || []) {
                window.__mdi_toast?.(error, "error", 5000);
            }
        } catch (err) {
            window.__mdi_toast?.(`⚠️ ${t("moveFailedShort", { msg: err })}`, "error", 5000);
        } finally {
            fileOpVisible = false;
            if (fileOpJobId === jobId) fileOpJobId = "";
            finishPaneJob(jobId);
        }
    }

    // ═══════════════════════════════════════════════════════════════════
    // 키보드 단축키
    // ═══════════════════════════════════════════════════════════════════
    function handleKeydown(e) {
        if (!isActive) return;
        if (isEditableShortcutTarget(e.target) || isModalShortcutSuspended()) return;
        const key = e.key.toLowerCase();
        if (e.key === "Escape") {
            if (selectedIds.size) {
                clearSelection();
                return;
            }
            if (searchQuery) {
                searchQuery = "";
                return;
            }
        }
        if ((e.ctrlKey || e.metaKey) && key === "a") {
            e.preventDefault();
            selectAll();
        }
        if ((e.ctrlKey || e.metaKey) && (key === "c" || key === "x")) {
            e.preventDefault();
            copySelectionToClipboard(key === "c" ? "copy" : "cut");
        }
        if (e.key === "Delete" && selectedIds.size) {
            e.preventDefault();
            doDeleteRequest();
        }
    }

    function copySelectionToClipboard(mode) {
        const paths = [...selectedIds]
            .map((id) => fileById.get(id)?.path)
            .filter(Boolean);
        if (!paths.length) return;
        window.__mdi_clipboard = { paths, mode };
    }

    $effect(() => {
        if (!isActive) return;
        return commandRouter.register(
            { tabId, side, view: "scan" },
            {
                copy: () => copySelectionToClipboard("copy"),
                cut: () => copySelectionToClipboard("cut"),
                delete: doDeleteRequest,
                refresh: startScan,
                getSelectedCount: () => selectedIds.size,
            },
        );
    });

    // ═══════════════════════════════════════════════════════════════════
    // 시간 포맷 유틸
    // ═══════════════════════════════════════════════════════════════════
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

    // 반대쪽 경로 표시용 — 마지막 폴더명 추출
    let oppositeLabel = $derived(() => {
        if (!oppositePath) return "";
        const parts = oppositePath
            .replace(/\\/g, "/")
            .split("/")
            .filter(Boolean);
        return parts[parts.length - 1] || oppositePath;
    });

    // 컴포넌트 마운트 시 자동 스캔 시작 (1회만)
    $effect(() => {
        if (scanPath && !scanAttempted && !isScanning) {
            scanAttempted = true;
            persistSession({ scanAttempted: true });
            startScan();
        }
    });

    // 컴포넌트 정리
    $effect(() => {
        return () => {
            clearInterval(timerInterval);
            persistSession();
            scanListeners?.dispose();
        };
    });
</script>

<svelte:window onkeydown={handleKeydown} />

<!-- ═══════════════════ 스캔 프로그레스 오버레이 (패널 내부) ═══════════════════ -->
{#if isScanning}
    <div class="scan-progress-overlay">
        <div class="scan-card">
            <h3 class="scan-title">
                {scanPhase === "grouping" ? t("grouping") : t("scanning")}
            </h3>

            <!-- 프로그레스 바 -->
            <div class="prog-bar" role="progressbar" aria-label={t("scanning")} aria-valuemin="0" aria-valuemax="100" aria-valuenow={scanPercent}>
                <div class="prog-fill" style="width: {scanPercent}%"></div>
            </div>
            <div class="prog-pct">{scanPercent}%</div>

            <!-- 상세 정보 그리드 -->
            <div class="scan-stats">
                <div class="stat-row">
                    <span class="stat-label">{t("totalFiles")}</span>
                    <span class="stat-val">{scanTotal.toLocaleString()}</span>
                </div>
                <div class="stat-row">
                    <span class="stat-label">{t("processed")}</span>
                    <span class="stat-val">{scanDone.toLocaleString()}</span>
                </div>
                <div class="stat-row">
                    <span class="stat-label">{t("speed")}</span>
                    <span class="stat-val"
                        >{scanSpeed.toLocaleString()} {t("filesPerSec")}</span
                    >
                </div>
                <div class="stat-row">
                    <span class="stat-label">{t("elapsed")}</span>
                    <span class="stat-val">{fmtTime(scanElapsed)}</span>
                </div>
                <div class="stat-row">
                    <span class="stat-label">{t("eta")}</span>
                    <span class="stat-val">
                        {scanSpeed > 0
                            ? fmtTime(
                                  Math.max(0, scanTotal - scanDone) / scanSpeed,
                              )
                            : "—"}
                    </span>
                </div>
            </div>

            {#if scanInfo}
                <div class="scan-info-msg">{scanInfo}</div>
            {/if}

            <button class="btn-cancel" onclick={cancelScan}>
                ⏹ {t("cancel")}
            </button>
        </div>
    </div>
{/if}

<!-- ═══════════════════ 메인 뷰 ═══════════════════ -->
<div class="scan-view">
    <!-- 상단 툴바 -->
    <div class="scan-toolbar">
        <div class="toolbar-left">
            <button
                class="tool-btn accent"
                onclick={startScan}
                disabled={isScanning}
            >
                🔍 {t("scan")}
            </button>
            <button
                class="tool-btn"
                onclick={autoSelectDuplicates}
                disabled={!displayItems.some((i) => i.type === "group")}
            >
                ⚡ {t("autoSelect")}
            </button>
            <span class="toolbar-sep">│</span>
            <button
                class="tool-btn danger"
                onclick={doDeleteRequest}
                disabled={selectedIds.size === 0}
            >
                🗑 {t("deleteSelected")}
                {#if selectedIds.size > 0}
                    <span class="badge">{selectedIds.size}</span>
                {/if}
            </button>
            <span class="toolbar-sep">│</span>
            <!-- 반대쪽 패널로 복사/이동 -->
            <button
                class="tool-btn copy-btn"
                onclick={copyToOpposite}
                disabled={selectedIds.size === 0 || !oppositePath}
                title={t("copyOpposite")}
            >
                📋→{side === "left" ? "R" : "L"}
            </button>
            <button
                class="tool-btn move-btn"
                onclick={moveToOpposite}
                disabled={selectedIds.size === 0 || !oppositePath}
                title={t("moveOpposite")}
            >
                📦→{side === "left" ? "R" : "L"}
            </button>
        </div>

        <div class="toolbar-right">
            <select class="tool-select" bind:value={filterExt}>
                <option value="all">{t("filterAll")}</option>
                <option value="image">🖼 {t("categoryImage")}</option>
                <option value="video">🎬 {t("categoryVideo")}</option>
                <option value="audio">🎵 {t("categoryAudio")}</option>
                <option value="document">📄 {t("categoryDocument")}</option>
                <option value="archive">📦 {t("categoryArchive")}</option>
            </select>

            <select class="tool-select" bind:value={filterSize}>
                <option value="all">{t("sizeAll")}</option>
                <option value="100mb">100MB+</option>
                <option value="10mb">10MB+</option>
                <option value="1mb">1MB+</option>
                <option value="under1mb">&lt;1MB</option>
            </select>

            <select class="tool-select" bind:value={sortMode}>
                <option value="score">{t("sortScore")}</option>
                <option value="savings">{t("sortSavings")}</option>
                <option value="count">{t("sortCount")}</option>
                <option value="name">{t("sortName")}</option>
            </select>

            <input
                type="text"
                class="tool-search"
                placeholder="🔍"
                bind:value={searchQuery}
            />

            {#if onClose}
                <button
                    class="tool-btn close-btn"
                    onclick={onClose}
                    title={t("closeScanView")}
                    >📂 {t("returnFileView")}</button
                >
            {/if}
        </div>
    </div>

    <!-- 절약 용량 + 반대쪽 패널 경로 표시 -->
    {#if savingsInfo.count > 0 || oppositePath}
        <div class="info-bar">
            {#if savingsInfo.count > 0}
                <span class="savings-text">
                    📊 {savingsInfo.count}
                    {t("selected")} — {formatSize(savingsInfo.size)} {t("recoverable")}
                </span>
            {/if}
            {#if oppositePath}
                <span class="opposite-text">
                    {side === "left" ? "→ R" : "→ L"}: {oppositeLabel()}
                </span>
            {/if}
        </div>
    {/if}

    <!-- 그룹핑 파일 목록 -->
    <div
        class="group-list"
        role="listbox"
        aria-multiselectable="true"
        aria-label={t("groups")}
        aria-busy={isScanning}
        bind:this={groupListEl}
        onscroll={(event) => (groupScrollTop = event.currentTarget.scrollTop)}
    >
        {#if displayItems.length === 0}
            <div class="empty-state">
                {#if files.length > 0}
                    <div class="empty-icon">🔍</div>
                    <div>{t("noSearchResults")}</div>
                {:else if !isScanning}
                    <div class="empty-icon">📂</div>
                    <div>{t("noScanResults")}</div>
                    <div class="empty-hint">{t("scanStartsAuto")}</div>
                {/if}
            </div>
        {:else}
            <div style:height={`${scanVirtualWindow.topSpacer}px`}></div>
            {#each visibleDisplayItems as item}
                {#if item.type === "group"}
                    <div
                        class="group-header"
                        class:collapsed={item.collapsed}
                        role="button"
                        tabindex="0"
                        aria-expanded={!item.collapsed}
                        onkeydown={(event) => handleGroupKeydown(item.groupId, event)}
                        onclick={() => handleGroupClick(item.groupId)}
                    >
                        <span class="grp-arrow"
                            >{item.collapsed ? "▶" : "▼"}</span
                        >
                        <span
                            class="grp-badge"
                            class:high={item.score >= 0.9}
                            class:mid={item.score >= 0.7 && item.score < 0.9}
                            class:low={item.score < 0.7}
                        >
                            {(item.score * 100).toFixed(0)}%
                        </span>
                        <span class="grp-label">{item.label}</span>
                        <span class="grp-meta">
                            {item.fileCount} {t("items")} · {formatSize(
                                item.totalSize,
                            )}
                        </span>
                    </div>
                {:else}
                    <div
                        class="file-row"
                        class:selected={selectedIds.has(item.file.id)}
                        role="option"
                        aria-selected={selectedIds.has(item.file.id)}
                        aria-posinset={(selectableIndexById.get(item.file.id) ?? -1) + 1}
                        aria-setsize={selectableItems.length}
                        tabindex={selectableItems[focusedScanFileIndex]?.file.id === item.file.id ? 0 : -1}
                        data-scan-file-index={selectableIndexById.get(item.file.id) ?? -1}
                        onkeydown={(event) => handleScanFileKeydown(item.file, item, event)}
                        onclick={(e) => {
                            focusedScanFileIndex = selectableIndexById.get(item.file.id) ?? 0;
                            handleFileClick(item.file, item.displayIndex, e);
                        }}
                        title={item.file.path}
                    >
                        <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
                        <label
                            class="cell-chk"
                            onclick={(e) => e.stopPropagation()}
                        >
                            <input
                                type="checkbox"
                                aria-label={item.file.name}
                                checked={selectedIds.has(item.file.id)}
                                onchange={() => toggleSelect(item.file.id)}
                            />
                        </label>
                        <div class="cell-name">{item.file.name}</div>
                        <div class="cell-size">
                            {formatSize(item.file.sizeBytes)}
                        </div>
                        <div class="cell-date">{item.file.date}</div>
                        <div class="cell-path" title={item.file.path}>
                            {item.file.path.split("\\").slice(0, -1).join("\\")}
                        </div>
                    </div>
                {/if}
            {/each}
            <div style:height={`${scanVirtualWindow.bottomSpacer}px`}></div>
        {/if}
    </div>

    <!-- 하단 상태줄 -->
    <div class="scan-status">
        <span>📊 {t("scan")}</span>
        <span>│</span>
        <span>{stats.scanned} {t("items")}</span>
        <span>│</span>
        <span>{stats.groups} {t("groups")}</span>
        <span>│</span>
        <span>{selectedIds.size} {t("selected")}</span>
        {#if savingsInfo.size > 0}
            <span>│</span>
            <span class="savings-indicator"
                >💾 {formatSize(savingsInfo.size)}</span
            >
        {/if}
    </div>
    <FileOpProgress bind:visible={fileOpVisible} {fileOpJobId} />
</div>

<!-- 확인 다이얼로그 -->
<ConfirmDialog
    bind:visible={confirmDialog.visible}
    title={confirmDialog.title}
    message={confirmDialog.message}
    items={confirmDialog.items}
    variant={confirmDialog.variant}
    confirmText={confirmDialog.confirmText}
    onConfirm={confirmDialog.action}
/>

<style>
    /* ═══════════ 스캔 뷰 컨테이너 — 패널 내부에 들어감 ═══════════ */
    .scan-view {
        display: flex;
        flex-direction: column;
        position: relative;
        height: 100%;
        background: var(--bg-surface);
    }

    /* ═══════════ 상단 툴바 ═══════════ */
    .scan-toolbar {
        display: flex;
        align-items: center;
        justify-content: space-between;
        padding: 3px 6px;
        background: var(--bg-base);
        border-bottom: 1px solid var(--border-subtle);
        flex-shrink: 0;
        gap: 2px;
        flex-wrap: wrap;
    }
    .toolbar-left,
    .toolbar-right {
        display: flex;
        align-items: center;
        gap: 3px;
    }
    .toolbar-sep {
        color: var(--text-muted);
        font-size: 10px;
        opacity: 0.4;
    }
    .tool-btn {
        font-size: 11px;
        padding: 2px 6px;
        background: var(--bg-surface);
        border: 1px solid var(--border-subtle);
        border-radius: var(--radius);
        cursor: pointer;
        color: var(--text-primary);
        white-space: nowrap;
    }
    .tool-btn:hover:not(:disabled) {
        background: var(--bg-hover);
        border-color: var(--accent-dim);
    }
    .tool-btn:disabled {
        opacity: 0.35;
        cursor: default;
    }
    .tool-btn.accent {
        border-color: var(--accent-dim);
        color: var(--accent);
    }
    .tool-btn.danger:hover:not(:disabled) {
        background: rgba(255, 80, 80, 0.12);
        border-color: #ff5050;
    }
    .tool-btn.copy-btn:hover:not(:disabled),
    .tool-btn.move-btn:hover:not(:disabled) {
        background: rgba(74, 158, 255, 0.12);
        border-color: var(--accent);
    }
    .tool-btn.close-btn {
        font-size: 13px;
        padding: 1px 5px;
        color: var(--text-muted);
    }
    .badge {
        background: var(--accent);
        color: #fff;
        border-radius: 8px;
        padding: 0 4px;
        font-size: 9px;
        margin-left: 2px;
    }
    .tool-select {
        font-size: 11px;
        padding: 1px 3px;
        background: var(--bg-surface);
        border: 1px solid var(--border-subtle);
        border-radius: var(--radius);
        color: var(--text-primary);
    }
    .tool-search {
        width: 70px;
        font-size: 11px;
        padding: 1px 4px;
        background: var(--bg-surface);
        border: 1px solid var(--border-subtle);
        border-radius: var(--radius);
        color: var(--text-primary);
    }

    /* ═══════════ 정보 바 (절약 용량 + 반대쪽 경로) ═══════════ */
    .info-bar {
        display: flex;
        align-items: center;
        justify-content: space-between;
        padding: 2px 8px;
        background: rgba(74, 158, 255, 0.06);
        border-bottom: 1px solid var(--border-subtle);
        font-size: 11px;
        flex-shrink: 0;
    }
    .savings-text {
        color: var(--accent);
    }
    .opposite-text {
        color: var(--text-muted);
        font-size: 10px;
    }

    /* ═══════════ 그룹 목록 ═══════════ */
    .group-list {
        flex: 1;
        overflow-y: auto;
        overflow-x: hidden;
    }

    /* ── 그룹 헤더 ── */
    .group-header {
        display: flex;
        align-items: center;
        gap: 6px;
        padding: 4px 8px;
        background: var(--bg-elevated);
        border-bottom: 1px solid var(--border-subtle);
        cursor: pointer;
        user-select: none;
        font-size: 12px;
        height: 32px;
        box-sizing: border-box;
    }
    .group-header:hover {
        background: var(--bg-hover);
    }
    .grp-arrow {
        font-size: 9px;
        color: var(--text-muted);
        width: 10px;
        text-align: center;
    }
    .grp-badge {
        font-size: 10px;
        font-weight: 600;
        padding: 0 5px;
        border-radius: 6px;
        min-width: 28px;
        text-align: center;
    }
    .grp-badge.high {
        background: #ff505030;
        color: #ff7070;
    }
    .grp-badge.mid {
        background: #ffaa0030;
        color: #ffcc44;
    }
    .grp-badge.low {
        background: #44cc4430;
        color: #66dd66;
    }
    .grp-label {
        flex: 1;
        font-weight: 500;
        color: var(--text-bright);
        overflow: hidden;
        text-overflow: ellipsis;
        white-space: nowrap;
    }
    .grp-meta {
        color: var(--text-muted);
        font-size: 10px;
        white-space: nowrap;
    }

    /* ── 파일 행 ── */
    .file-row {
        display: flex;
        align-items: center;
        height: 32px;
        box-sizing: border-box;
        padding: 0 8px 0 24px;
        border-bottom: 1px solid transparent;
        cursor: pointer;
        user-select: none;
        font-size: 12px;
    }
    .file-row:hover {
        background: var(--bg-hover);
    }
    .file-row.selected {
        background: var(--bg-selected);
        color: var(--text-bright);
    }
    .cell-chk {
        flex-shrink: 0;
        margin-right: 4px;
    }
    .cell-chk input {
        cursor: pointer;
        width: 13px;
        height: 13px;
    }
    .cell-name {
        flex: 2;
        overflow: hidden;
        text-overflow: ellipsis;
        white-space: nowrap;
    }
    .cell-size {
        width: 60px;
        text-align: right;
        flex-shrink: 0;
        color: var(--text-secondary);
        font-size: 11px;
    }
    .cell-date {
        width: 80px;
        flex-shrink: 0;
        color: var(--text-muted);
        padding: 0 6px;
        font-size: 10px;
    }
    .cell-path {
        flex: 1;
        overflow: hidden;
        text-overflow: ellipsis;
        white-space: nowrap;
        color: var(--text-muted);
        font-size: 10px;
    }

    /* ── 빈 상태 ── */
    .empty-state {
        display: flex;
        flex-direction: column;
        align-items: center;
        justify-content: center;
        padding: 40px 16px;
        color: var(--text-muted);
        gap: 6px;
    }
    .empty-icon {
        font-size: 32px;
    }
    .empty-hint {
        font-size: 11px;
        opacity: 0.6;
    }

    /* ── 하단 상태줄 ── */
    .scan-status {
        height: 22px;
        display: flex;
        align-items: center;
        gap: 6px;
        padding: 0 8px;
        background: var(--bg-base);
        border-top: 1px solid var(--border-subtle);
        font-size: 11px;
        color: var(--text-muted);
        flex-shrink: 0;
    }
    .savings-indicator {
        color: var(--accent);
        font-weight: 500;
    }

    /* ═══════════ 스캔 프로그레스 오버레이 (패널 내부 — 절대 위치) ═══════════ */
    .scan-progress-overlay {
        position: absolute;
        inset: 0;
        background: rgba(0, 0, 0, 0.7);
        display: flex;
        align-items: center;
        justify-content: center;
        z-index: 50;
        backdrop-filter: blur(3px);
    }
    .scan-card {
        background: var(--bg-elevated);
        border: 1px solid var(--border-subtle);
        border-radius: 10px;
        padding: 20px 24px;
        min-width: 280px;
        max-width: 380px;
        box-shadow: 0 8px 30px rgba(0, 0, 0, 0.4);
    }
    .scan-title {
        margin: 0 0 12px;
        font-size: 14px;
        color: var(--text-bright);
        text-align: center;
    }
    .prog-bar {
        height: 6px;
        background: var(--bg-base);
        border-radius: 3px;
        overflow: hidden;
        margin-bottom: 4px;
    }
    .prog-fill {
        height: 100%;
        background: linear-gradient(90deg, var(--accent), #6cf);
        border-radius: 3px;
        transition: width 0.3s ease;
    }
    .prog-pct {
        text-align: center;
        font-size: 18px;
        font-weight: 700;
        color: var(--accent);
        margin-bottom: 12px;
    }
    .scan-stats {
        display: grid;
        grid-template-columns: 1fr 1fr;
        gap: 4px 12px;
        margin-bottom: 8px;
    }
    .stat-row {
        display: flex;
        justify-content: space-between;
        font-size: 11px;
    }
    .stat-label {
        color: var(--text-muted);
    }
    .stat-val {
        color: var(--text-primary);
        font-weight: 500;
    }
    .scan-info-msg {
        text-align: center;
        font-size: 11px;
        color: var(--accent);
        margin-bottom: 8px;
        animation: pulse 1.5s ease-in-out infinite;
    }
    @keyframes pulse {
        0%,
        100% {
            opacity: 0.7;
        }
        50% {
            opacity: 1;
        }
    }
    .btn-cancel {
        display: block;
        margin: 0 auto;
        padding: 4px 18px;
        background: transparent;
        border: 1px solid var(--error, #ff5050);
        color: var(--error, #ff5050);
        border-radius: 5px;
        cursor: pointer;
        font-size: 12px;
    }
    .btn-cancel:hover {
        background: rgba(255, 80, 80, 0.1);
    }
</style>
