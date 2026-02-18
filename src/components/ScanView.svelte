<!-- [v2.0.0-alpha.3] ScanView.svelte — 유사도 스캔 그룹핑 뷰 (패널 내 렌더링) -->
<!-- v1.1.0 기능 이식: 그룹핑 뷰, 프로그레스, 자동선택, 필터/정렬, Undo -->
<!-- 핵심 차별점: 패널 안에 들어가며, 반대쪽 패널로 파일 복사/이동 가능 -->
<script>
    import { cmd, listen } from "../lib/tauri.js";
    import { t } from "../lib/i18n.svelte.js";
    import { formatSize } from "../lib/utils.js";
    import ConfirmDialog from "./ConfirmDialog.svelte";

    // [v2.0.0-alpha.3] 부모(TabGroup)에서 전달하는 props
    let {
        scanPath = "", // 스캔 대상 경로
        oppositePath = "", // 반대쪽 패널 경로 (복사/이동 대상)
        side = "left", // 이 패널의 위치 ("left" | "right")
        onClose, // 스캔 뷰 닫기 콜백
    } = $props();

    // ═══════════════════════════════════════════════════════════════════
    // 상태 관리
    // ═══════════════════════════════════════════════════════════════════
    let files = $state([]); // 전체 파일 배열 (ScanResult.files)
    let selectedIds = $state(new Set()); // 선택된 파일 ID
    let collapsedGroups = $state(new Set()); // 접힌 그룹 ID
    let deleteStack = $state([]); // Undo 스택
    let searchQuery = $state(""); // 검색어
    let sortMode = $state("score"); // 정렬: score | savings | count | name
    let filterExt = $state("all"); // 확장자 필터
    let filterSize = $state("all"); // 크기 필터
    let stats = $state({ scanned: 0, groups: 0 });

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

        return items;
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
    let unlistenProgress = null;
    let unlistenGrouping = null;
    let timerInterval = null;

    async function startScan() {
        if (!scanPath) {
            window.__mdi_toast?.(t("selectFolder"), "warn", 2000);
            return;
        }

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
            unlistenProgress = await listen("scan-progress", (ev) => {
                const d = ev.payload;
                if (!d || d.percent === undefined) return;
                scanPhase = "scanning";
                scanPercent = d.percent;
                scanDone = d.processed || 0;
                scanTotal = d.total || 0;
                const elapsed = (Date.now() - scanStartTime) / 1000;
                scanSpeed = elapsed > 0 ? Math.round(scanDone / elapsed) : 0;
                if (d.percent >= 100) scanInfo = t("analyzing");
            });

            unlistenGrouping = await listen("scan-grouping", (ev) => {
                const d = ev.payload;
                if (!d || d.percent === undefined) return;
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
            });
        }

        // prepare + scan 호출
        await cmd("prepare_scan");
        try {
            const result = await cmd("scan_path", { path: scanPath });
            if (result) {
                files = result.files || [];
                stats = result.stats || { scanned: 0, groups: 0 };
                selectedIds = new Set();
                deleteStack = [];
                window.__mdi_toast?.(
                    t("scanComplete", { n: stats.scanned, g: stats.groups }),
                    "success",
                    3000,
                );
            }
        } catch (err) {
            const msg = String(err);
            if (msg.includes("cancelled")) {
                window.__mdi_toast?.(t("scanCancelled"), "info", 2000);
            } else {
                window.__mdi_toast?.(`⚠️ ${msg}`, "error", 5000);
            }
        }

        finishScan();
    }

    function finishScan() {
        isScanning = false;
        scanPhase = "";
        clearInterval(timerInterval);
        timerInterval = null;
        unlistenProgress?.();
        unlistenGrouping?.();
        unlistenProgress = null;
        unlistenGrouping = null;
    }

    async function cancelScan() {
        await cmd("cancel_scan");
        window.__mdi_toast?.(t("scanCancelled"), "info", 2000);
    }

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
        const fid = file.id;
        if (e.ctrlKey || e.metaKey) {
            toggleSelect(fid);
        } else if (e.shiftKey && lastClickIdx >= 0) {
            const from = Math.min(lastClickIdx, idx);
            const to = Math.max(lastClickIdx, idx);
            const next = new Set(selectedIds);
            for (let i = from; i <= to; i++) {
                const item = displayItems[i];
                if (item && item.type === "file") next.add(item.file.id);
            }
            selectedIds = next;
        } else {
            toggleSelect(fid);
        }
        lastClickIdx = idx;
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
        const next = new Set();
        const gmap = Object.create(null);
        for (const f of files) {
            if (!gmap[f.groupId]) gmap[f.groupId] = [f];
            else gmap[f.groupId].push(f);
        }

        let count = 0;
        for (const gid of Object.keys(gmap)) {
            const grp = gmap[gid];
            if (grp.length < 2) continue;

            // 단일 패스: best 파일 (최신 날짜 → 최대 크기)
            let bestIdx = 0,
                bestTime = 0,
                bestSize = grp[0].sizeBytes;
            try {
                bestTime = new Date(grp[0].date).getTime() || 0;
            } catch (_) {
                /* 무시 */
            }
            for (let i = 1; i < grp.length; i++) {
                let t2 = 0;
                try {
                    t2 = new Date(grp[i].date).getTime() || 0;
                } catch (_) {
                    /* 무시 */
                }
                if (
                    t2 > bestTime ||
                    (t2 === bestTime && grp[i].sizeBytes > bestSize)
                ) {
                    bestIdx = i;
                    bestTime = t2;
                    bestSize = grp[i].sizeBytes;
                }
            }
            for (let i = 0; i < grp.length; i++) {
                if (i !== bestIdx) {
                    next.add(grp[i].id);
                    count++;
                }
            }
        }

        selectedIds = next;
        window.__mdi_toast?.(
            t("autoSelectDone", { n: count }),
            "success",
            3000,
        );
    }

    // ═══════════════════════════════════════════════════════════════════
    // 삭제 + Undo
    // ═══════════════════════════════════════════════════════════════════
    function doDeleteRequest() {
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
            await cmd("delete_files", { paths });
            const idSet = new Set(ids);
            files = files.filter((f) => !idSet.has(f.id));
            selectedIds = new Set();
            deleteStack = [...deleteStack, removed];
            window.__mdi_toast?.(
                t("deleteSuccess", { n: removed.length }),
                "success",
                3000,
            );
        } catch (err) {
            const msg = String(err);
            if (
                msg.includes("Permission") ||
                msg.includes("denied") ||
                msg.includes("Access")
            ) {
                window.__mdi_toast?.(
                    "🔒 관리자 권한이 필요합니다",
                    "error",
                    5000,
                );
            } else {
                window.__mdi_toast?.(t("deleteFail", { msg }), "error", 5000);
            }
        }
    }

    function doUndo() {
        if (!deleteStack.length) return;
        const restored = deleteStack[deleteStack.length - 1];
        deleteStack = deleteStack.slice(0, -1);
        files = [...files, ...restored];
        window.__mdi_toast?.(t("undone", { n: restored.length }), "info", 3000);
    }

    // ═══════════════════════════════════════════════════════════════════
    // [v2.0.0-alpha.3] 반대쪽 패널로 복사/이동
    // ═══════════════════════════════════════════════════════════════════
    async function copyToOpposite() {
        if (!oppositePath) {
            window.__mdi_toast?.(
                "반대쪽 패널에 폴더를 먼저 선택하세요",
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

        try {
            await cmd("copy_files", {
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
            window.__mdi_toast?.(
                `📋 ${paths.length}개 파일 복사 완료`,
                "success",
                3000,
            );
        } catch (err) {
            window.__mdi_toast?.(`⚠️ 복사 실패: ${err}`, "error", 5000);
        }
    }

    async function moveToOpposite() {
        if (!oppositePath) {
            window.__mdi_toast?.(
                "반대쪽 패널에 폴더를 먼저 선택하세요",
                "warn",
                2000,
            );
            return;
        }
        const paths = [];
        const movedIds = [];
        for (const id of selectedIds) {
            const f = fileById.get(id);
            if (f) {
                paths.push(f.path);
                movedIds.push(id);
            }
        }
        if (!paths.length) return;

        try {
            await cmd("move_files", {
                sources: paths,
                destDir: oppositePath,
                onConflict: "ask",
            });
            // 이동 완료 후 목록에서 제거
            const idSet = new Set(movedIds);
            files = files.filter((f) => !idSet.has(f.id));
            selectedIds = new Set();
            // 반대쪽 패널 자동 새로고침
            window.dispatchEvent(
                new CustomEvent("mdi-pane-refresh", {
                    detail: { path: oppositePath },
                }),
            );
            window.__mdi_toast?.(
                `📦 ${paths.length}개 파일 이동 완료`,
                "success",
                3000,
            );
        } catch (err) {
            window.__mdi_toast?.(`⚠️ 이동 실패: ${err}`, "error", 5000);
        }
    }

    // ═══════════════════════════════════════════════════════════════════
    // 키보드 단축키
    // ═══════════════════════════════════════════════════════════════════
    function handleKeydown(e) {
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
        if ((e.ctrlKey || e.metaKey) && e.key === "a") {
            e.preventDefault();
            selectAll();
        }
        if (e.key === "Delete" && selectedIds.size) {
            e.preventDefault();
            doDeleteRequest();
        }
        if ((e.ctrlKey || e.metaKey) && e.key === "z") {
            e.preventDefault();
            doUndo();
        }
    }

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

    // [v2.0.0-alpha.3] 스캔 시도 여부 플래그 — 취소 후 자동 재시작 방지
    let scanAttempted = $state(false);

    // 컴포넌트 마운트 시 자동 스캔 시작 (1회만)
    $effect(() => {
        if (scanPath && !scanAttempted && !isScanning) {
            scanAttempted = true;
            startScan();
        }
    });

    // 컴포넌트 정리
    $effect(() => {
        return () => {
            clearInterval(timerInterval);
            unlistenProgress?.();
            unlistenGrouping?.();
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
            <div class="prog-bar">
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
            <button
                class="tool-btn"
                onclick={doUndo}
                disabled={deleteStack.length === 0}
            >
                ↩ {t("undo")}
            </button>
            <span class="toolbar-sep">│</span>
            <!-- 반대쪽 패널로 복사/이동 -->
            <button
                class="tool-btn copy-btn"
                onclick={copyToOpposite}
                disabled={selectedIds.size === 0 || !oppositePath}
                title="선택 파일을 반대쪽 패널로 복사"
            >
                📋→{side === "left" ? "R" : "L"}
            </button>
            <button
                class="tool-btn move-btn"
                onclick={moveToOpposite}
                disabled={selectedIds.size === 0 || !oppositePath}
                title="선택 파일을 반대쪽 패널로 이동"
            >
                📦→{side === "left" ? "R" : "L"}
            </button>
        </div>

        <div class="toolbar-right">
            <select class="tool-select" bind:value={filterExt}>
                <option value="all">{t("filterAll")}</option>
                <option value="image">🖼 Image</option>
                <option value="video">🎬 Video</option>
                <option value="audio">🎵 Audio</option>
                <option value="document">📄 Document</option>
                <option value="archive">📦 Archive</option>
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
                    title="스캔 뷰를 닫고 파일 뷰로 복귀합니다"
                    >📂 파일뷰로 돌아가기</button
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
                    {t("selected")} — {formatSize(savingsInfo.size)} 회복 가능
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
    <div class="group-list">
        {#if displayItems.length === 0}
            <div class="empty-state">
                {#if files.length > 0}
                    <div class="empty-icon">🔍</div>
                    <div>검색 결과가 없습니다.</div>
                {:else if !isScanning}
                    <div class="empty-icon">📂</div>
                    <div>스캔 결과가 없습니다.</div>
                    <div class="empty-hint">스캔이 자동으로 시작됩니다...</div>
                {/if}
            </div>
        {:else}
            {#each displayItems as item, idx}
                {#if item.type === "group"}
                    <!-- svelte-ignore a11y_click_events_have_key_events -->
                    <!-- svelte-ignore a11y_no_static_element_interactions -->
                    <div
                        class="group-header"
                        class:collapsed={item.collapsed}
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
                            {item.fileCount} files · {formatSize(
                                item.totalSize,
                            )}
                        </span>
                    </div>
                {:else}
                    <!-- svelte-ignore a11y_click_events_have_key_events -->
                    <!-- svelte-ignore a11y_no_static_element_interactions -->
                    <div
                        class="file-row"
                        class:selected={selectedIds.has(item.file.id)}
                        onclick={(e) => handleFileClick(item.file, idx, e)}
                        title={item.file.path}
                    >
                        <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
                        <label
                            class="cell-chk"
                            onclick={(e) => e.stopPropagation()}
                        >
                            <input
                                type="checkbox"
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
        height: 26px;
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
