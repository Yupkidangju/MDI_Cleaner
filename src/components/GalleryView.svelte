<!-- [v2.1.0-alpha.7] GalleryView.svelte — 격자형 이미지 갤러리 뷰 컴포넌트 (한글 주석 및 UTF-8 강제) -->
<script>
    import { onMount, onDestroy } from "svelte";
    import { cmd } from "../lib/tauri.js";
    import { t } from "../lib/i18n.svelte.js";
    import { computeVirtualGalleryWindow } from "../lib/virtual-gallery.js";
    import { nextVirtualIndex, scrollTopForVirtualIndex } from "../lib/virtual-keyboard.js";
    import { formatSize, getFileIcon } from "../lib/utils.js";
    import { thumbnailDecodeSemaphore } from "../lib/async-semaphore.js";

    let {
        files = [],
        selectedIds = new Set(),
        onItemClick = () => {},
        onItemDblClick = () => {},
        onContextMenu = () => {},
        showItemCheckboxes = false,
        onCheckboxChange = () => {},
        onItemMouseDown = () => {},
        onItemMouseEnter = () => {},
        onItemMouseLeave = () => {},
        automationPrefix = "mdi-gallery",
    } = $props();

    let thumbnailData = $state({});
    let viewport = $state(null);
    let viewportHeight = $state(480);
    let viewportWidth = $state(640);
    let scrollTop = $state(0);
    let focusedIndex = $state(0);
    const CELL_WIDTH = 146;
    const ROW_HEIGHT = 174;
    const OVERSCAN_ROWS = 2;
    const MAX_THUMBNAIL_CONCURRENCY = 4;
    const MAX_THUMBNAIL_CACHE_ENTRIES = 256;
    const requestQueue = [];
    const queuedKeys = new Set();
    const activeKeys = new Set();
    const cacheOrder = [];
    let visibleVersionKeys = new Set();
    let activeRequests = 0;
    let disposed = false;
    onDestroy(() => {
        disposed = true;
        visibleVersionKeys.clear();
        requestQueue.length = 0;
        queuedKeys.clear();
        thumbnailDecodeSemaphore.prune();
    });
    $effect(() => {
        const next = Math.max(0, Math.min(focusedIndex, files.length - 1));
        if (next !== focusedIndex) {
            focusedIndex = next;
            scrollTop = scrollTopForVirtualIndex({ index: next, rowHeight: ROW_HEIGHT, columnCount, viewportHeight, scrollTop });
            if (viewport) viewport.scrollTop = scrollTop;
        }
    });

    let columnCount = $derived(Math.max(1, Math.floor((viewportWidth - 32) / CELL_WIDTH)));
    let virtualWindow = $derived(computeVirtualGalleryWindow({
        itemCount: files.length,
        columnCount,
        rowHeight: ROW_HEIGHT,
        viewportHeight,
        scrollTop,
        overscanRows: OVERSCAN_ROWS,
    }));
    let visibleFiles = $derived(files.slice(virtualWindow.startIndex, virtualWindow.endIndex));
    let topSpacer = $derived(virtualWindow.topSpacer);
    let bottomSpacer = $derived(virtualWindow.bottomSpacer);

    onMount(() => {
        if (!viewport) return;
        const resize = new ResizeObserver(([entry]) => {
            viewportHeight = entry.contentRect.height;
            viewportWidth = entry.contentRect.width;
        });
        resize.observe(viewport);
        return () => resize.disconnect();
    });

    function fileVersionKey(file) {
        return `${file.path}|${file.sizeBytes || file.size || 0}|${file.modifiedNanos || file.modified || file.date || ""}`;
    }

    function enqueueThumbnail(file) {
        const key = fileVersionKey(file);
        if (thumbnailData[key] || queuedKeys.has(key) || activeKeys.has(key)) return;
        queuedKeys.add(key);
        requestQueue.push({ file, key });
        drainThumbnailQueue();
    }

    function drainThumbnailQueue() {
        while (!disposed && activeRequests < MAX_THUMBNAIL_CONCURRENCY && requestQueue.length > 0) {
            const { file, key } = requestQueue.shift();
            queuedKeys.delete(key);
            activeKeys.add(key);
            activeRequests += 1;
            thumbnailDecodeSemaphore.run(
                () => cmd("get_thumbnail", { path: file.path, width: 120, height: 120 }),
                () => visibleVersionKeys.has(key),
            )
                .then((base64) => {
                    if (visibleVersionKeys.has(key)) rememberThumbnail(key, base64);
                })
                .catch(() => {
                    if (visibleVersionKeys.has(key)) rememberThumbnail(key, "error");
                })
                .finally(() => {
                    activeRequests -= 1;
                    activeKeys.delete(key);
                    drainThumbnailQueue();
                });
        }
    }

    function rememberThumbnail(key, value) {
        const previousIndex = cacheOrder.indexOf(key);
        if (previousIndex >= 0) cacheOrder.splice(previousIndex, 1);
        cacheOrder.push(key);
        thumbnailData[key] = value;
        while (cacheOrder.length > MAX_THUMBNAIL_CACHE_ENTRIES) {
            const oldest = cacheOrder.shift();
            delete thumbnailData[oldest];
        }
    }

    $effect(() => {
        const imgExts = ["jpg", "jpeg", "png", "gif", "webp", "bmp"];
        const candidates = visibleFiles.filter((file) => !file.isDir && imgExts.includes(getExtension(file.name)));
        visibleVersionKeys = new Set(candidates.map(fileVersionKey));
        for (let index = requestQueue.length - 1; index >= 0; index -= 1) {
            const queued = requestQueue[index];
            if (!visibleVersionKeys.has(queued.key)) {
                queuedKeys.delete(queued.key);
                requestQueue.splice(index, 1);
            }
        }
        candidates.forEach((file) => {
            enqueueThumbnail(file);
        });
    });

    function getExtension(filename) {
        if (!filename) return "";
        const parts = filename.split(".");
        return parts.length > 1 ? parts.pop().toLowerCase() : "";
    }

    function itemId(file) {
        return file.path || file.name;
    }

    function handleGalleryKeydown(file, index, event) {
        if (event.key === "Enter") {
            event.preventDefault();
            onItemDblClick(file);
            return;
        }
        if (event.key === " ") {
            event.preventDefault();
            onItemClick(file, event);
            return;
        }
        if (!event.key.startsWith("Arrow") && event.key !== "Home" && event.key !== "End") return;
        event.preventDefault();
        const next = nextVirtualIndex({
            currentIndex: index,
            key: event.key,
            itemCount: files.length,
            columnCount,
        });
        focusedIndex = next;
        if (files[next] && (!event.ctrlKey || event.shiftKey)) onItemClick(files[next], event);
        const nextScrollTop = scrollTopForVirtualIndex({
            index: next,
            rowHeight: ROW_HEIGHT,
            columnCount,
            viewportHeight,
            scrollTop,
        });
        if (nextScrollTop !== scrollTop) {
            scrollTop = nextScrollTop;
            viewport.scrollTop = nextScrollTop;
        }
        requestAnimationFrame(() => {
            viewport?.querySelector(`[data-gallery-index="${next}"]`)?.focus();
        });
    }
</script>

<div
    id={`${automationPrefix}-list`}
    class="gallery-view"
    oncontextmenu={onContextMenu}
    bind:this={viewport}
    onscroll={(event) => (scrollTop = event.currentTarget.scrollTop)}
    aria-label={t("iconView")}
    role="listbox"
    aria-multiselectable="true"
>
    <div class="gallery-grid" style:padding-top={`${topSpacer}px`} style:padding-bottom={`${bottomSpacer}px`}>
        {#each visibleFiles as file, index (fileVersionKey(file))}
            {@const logicalIndex = virtualWindow.startIndex + index}
            <div
                id={`${automationPrefix}-${logicalIndex}`}
                class="gallery-item"
                class:selected={selectedIds.has(itemId(file))}
                role="option"
                aria-selected={selectedIds.has(itemId(file))}
                aria-posinset={logicalIndex + 1}
                aria-setsize={files.length}
                aria-label={file.name}
                aria-description={file.isDir ? t("folder") : formatSize(file.size || 0)}
                tabindex={logicalIndex === focusedIndex ? 0 : -1}
                data-gallery-index={logicalIndex}
                onkeydown={(event) => handleGalleryKeydown(file, logicalIndex, event)}
                onclick={(e) => {
                    e.currentTarget.focus();
                    focusedIndex = logicalIndex;
                    onItemClick(file, e);
                }}
                ondblclick={() => onItemDblClick(file)}
                onmousedown={(event) => onItemMouseDown(event, file)}
                onmouseenter={() => onItemMouseEnter(file)}
                onmouseleave={() => onItemMouseLeave(file)}
            >
                {#if showItemCheckboxes}
                    <input
                        class="gallery-checkbox"
                        type="checkbox"
                        aria-label={`${t("selected")} ${file.name}`}
                        checked={selectedIds.has(itemId(file))}
                        onclick={(event) => event.stopPropagation()}
                        onchange={(event) => onCheckboxChange(file, event.currentTarget.checked)}
                    />
                {/if}
                <div class="thumbnail-wrapper">
                    {#if file.isDir}
                        <span class="large-icon">📁</span>
                    {:else if thumbnailData[fileVersionKey(file)] && thumbnailData[fileVersionKey(file)] !== "error"}
                        <img class="thumbnail-img" src={thumbnailData[fileVersionKey(file)]} alt={file.name} />
                    {:else}
                        <span class="large-icon">{getFileIcon(file.name) || "📄"}</span>
                    {/if}
                </div>
                <div class="item-name" title={file.name}>{file.name}</div>
                <div class="item-size">{file.isDir ? t("folder") : formatSize(file.size || 0)}</div>
            </div>
        {/each}
    </div>
</div>

<style>
    .gallery-view {
        flex: 1;
        overflow-y: auto;
        padding: 16px;
        background: var(--bg-surface);
        box-sizing: border-box;
    }
    .gallery-grid {
        display: grid;
        grid-template-columns: repeat(auto-fill, minmax(130px, 1fr));
        gap: 16px;
        box-sizing: border-box;
    }
    .gallery-item {
        position: relative;
        display: flex;
        flex-direction: column;
        align-items: center;
        padding: 8px;
        border: 1px solid transparent;
        border-radius: 6px;
        cursor: pointer;
        user-select: none;
        transition: background 0.15s, border-color 0.15s;
    }
    .gallery-checkbox {
        position: absolute;
        top: 6px;
        left: 6px;
        z-index: 2;
    }
    .gallery-item:hover {
        background: var(--bg-hover);
        border-color: var(--border-subtle);
    }
    .gallery-item.selected {
        background: var(--bg-active);
        border-color: var(--accent);
    }
    .thumbnail-wrapper {
        width: 120px;
        height: 120px;
        display: flex;
        align-items: center;
        justify-content: center;
        background: rgba(0, 0, 0, 0.2);
        border-radius: 4px;
        margin-bottom: 8px;
        overflow: hidden;
        border: 1px solid var(--border-subtle);
    }
    .thumbnail-img {
        max-width: 100%;
        max-height: 100%;
        object-fit: contain;
    }
    .large-icon {
        font-size: 48px;
    }
    .item-name {
        width: 100%;
        font-size: var(--font-size-sm);
        color: var(--text-bright);
        text-align: center;
        overflow: hidden;
        text-overflow: ellipsis;
        white-space: nowrap;
        font-weight: 500;
    }
    .item-size {
        font-size: 11px;
        color: var(--text-muted);
        margin-top: 2px;
    }
</style>
