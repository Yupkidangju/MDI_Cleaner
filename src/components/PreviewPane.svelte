<!-- [v2.1.0-alpha.7] PreviewPane.svelte — 파일 상세 정보 및 미리보기 제공 패널 (한글 주석 및 UTF-8 강제) -->
<script>
    import { onDestroy } from "svelte";
    import { cmd } from "../lib/tauri.js";
    import { t } from "../lib/i18n.svelte.js";
    import { createRequestGeneration } from "../lib/request-generation.js";
    import { thumbnailDecodeSemaphore } from "../lib/async-semaphore.js";

    // selectedItems: 선택된 파일 오브젝트 배열 ({name, path, sizeBytes, isDir, ...})
    let { selectedItems = [] } = $props();

    let textContent = $state("");
    let imageSrc = $state("");
    let previewType = $state("none"); // "image" | "text" | "multi" | "none" | "unsupported" | "large"
    let loading = $state(false);
    let errorMsg = $state("");
    const previewRequests = createRequestGeneration();
    onDestroy(() => {
        previewRequests.invalidate();
        thumbnailDecodeSemaphore.prune();
    });

    // 선택된 항목의 개수에 따른 분기
    let item = $derived(selectedItems.length === 1 ? selectedItems[0] : null);
    let isMulti = $derived(selectedItems.length > 1);

    // 단일 파일 속성 계산
    let fileSizeFormatted = $derived(() => {
        if (!item) return "";
        return fmtSize(item.sizeBytes || item.size);
    });

    $effect(() => {
        if (isMulti) {
            previewRequests.invalidate();
            previewType = "multi";
            loading = false;
            errorMsg = "";
            textContent = "";
            imageSrc = "";
        } else if (item) {
            loadPreview(item);
        } else {
            previewRequests.invalidate();
            previewType = "none";
            loading = false;
            errorMsg = "";
            textContent = "";
            imageSrc = "";
        }
    });

    async function loadPreview(file) {
        const generation = previewRequests.begin();
        if (file.isDir) {
            previewType = "unsupported";
            loading = false;
            errorMsg = "";
            textContent = "";
            imageSrc = "";
            return;
        }

        loading = true;
        errorMsg = "";
        textContent = "";
        imageSrc = "";

        const path = file.path;
        const size = file.sizeBytes || file.size || 0;
        const ext = getExtension(file.name);

        // 10MB 초과 대용량 제한
        if (size > 10 * 1024 * 1024) {
            previewType = "large";
            loading = false;
            return;
        }

        const imgExts = ["jpg", "jpeg", "png", "gif", "webp", "bmp"];
        const txtExts = ["txt", "log", "json", "rs", "js", "ts", "svelte", "md", "toml", "yaml", "html", "css"];

        try {
            if (imgExts.includes(ext)) {
                previewType = "image";
                // 썸네일 API 호출 (폭 400, 높이 300 수준 리사이징)
                const base64 = await thumbnailDecodeSemaphore.run(
                    () => cmd("get_thumbnail", { path, width: 400, height: 300 }),
                    () => previewRequests.isCurrent(generation, path, item?.path),
                );
                if (!previewRequests.isCurrent(generation, path, item?.path)) return;
                imageSrc = base64;
            } else if (txtExts.includes(ext)) {
                previewType = "text";
                // 텍스트 파일 읽기 (최대 100KB 읽기)
                const text = await cmd("read_text_file", { path, maxLen: 100 * 1024 });
                if (!previewRequests.isCurrent(generation, path, item?.path)) return;
                textContent = text;
            } else {
                previewType = "unsupported";
            }
        } catch (err) {
            if (!previewRequests.isCurrent(generation, path, item?.path)) return;
            errorMsg = String(err);
            previewType = "unsupported";
        } finally {
            if (previewRequests.isCurrent(generation, path, item?.path)) loading = false;
        }
    }

    function getExtension(filename) {
        if (!filename) return "";
        const parts = filename.split(".");
        return parts.length > 1 ? parts.pop().toLowerCase() : "";
    }

    function fmtSize(bytes) {
        if (!bytes || bytes === 0) return "0 B";
        const units = ["B", "KB", "MB", "GB", "TB"];
        const i = Math.min(
            Math.floor(Math.log(bytes) / Math.log(1024)),
            units.length - 1,
        );
        const val = bytes / Math.pow(1024, i);
        return `${val.toFixed(i === 0 ? 0 : 2)} ${units[i]}`;
    }

    // 선택 파일 크기 합산
    let totalSize = $derived(() => {
        return selectedItems.reduce((acc, curr) => acc + (curr.sizeBytes || curr.size || 0), 0);
    });
</script>

<div class="preview-pane">
    <div class="pane-header">
        <h4>🔍 {t("preview")}</h4>
    </div>

    <div class="pane-body">
        {#if loading}
            <div class="status-msg">
                <div class="spinner"></div>
                <span>{t("loading")}</span>
            </div>
        {:else if previewType === "none"}
            <div class="status-msg dim">
                <span>{t("noSelection")}</span>
            </div>
        {:else if previewType === "multi"}
            <div class="details-view">
                <div class="detail-icon">📁📂</div>
                <div class="detail-title">{t("multipleSelected")}</div>
                <table class="detail-table">
                    <tbody>
                        <tr>
                            <td class="label">{t("countLabel")}</td>
                            <td class="val">{selectedItems.length} {t("items")}</td>
                        </tr>
                        <tr>
                            <td class="label">{t("totalSizeLabel")}</td>
                            <td class="val">{fmtSize(totalSize())}</td>
                        </tr>
                    </tbody>
                </table>
            </div>
        {:else if previewType === "large"}
            <div class="status-msg warn">
                <span>⚠️ {t("largeFile")}</span>
                <p>{t("previewBlocked")}</p>
                <div class="file-meta">
                    <strong>{item?.name}</strong>
                    <span>{fileSizeFormatted()}</span>
                </div>
            </div>
        {:else if previewType === "image" && imageSrc}
            <div class="image-view">
                <img src={imageSrc} alt={t("imagePreview")} />
                <div class="file-meta">
                    <strong>{item?.name}</strong>
                    <span>{fileSizeFormatted()}</span>
                </div>
            </div>
        {:else if previewType === "text"}
            <div class="text-view">
                <pre>{textContent}</pre>
                <div class="file-meta">
                    <strong>{item?.name}</strong>
                    <span>{fileSizeFormatted()}</span>
                </div>
            </div>
        {:else}
            <div class="details-view">
                <div class="detail-icon">{item?.isDir ? "📁" : "📄"}</div>
                <div class="detail-title">{item?.name}</div>
                <table class="detail-table">
                    <tbody>
                        <tr>
                            <td class="label">{t("fileType")}</td>
                            <td class="val">{item?.isDir ? t("folder") : t("regularFile")}</td>
                        </tr>
                        <tr>
                            <td class="label">{t("sizeLabel")}</td>
                            <td class="val">{fileSizeFormatted()}</td>
                        </tr>
                        <tr>
                            <td class="label">{t("pathLabel")}</td>
                            <td class="val path">{item?.path}</td>
                        </tr>
                    </tbody>
                </table>
                {#if errorMsg}
                    <div class="error-msg">⚠️ {errorMsg}</div>
                {/if}
            </div>
        {/if}
    </div>
</div>

<style>
    .preview-pane {
        width: 100%;
        height: 100%;
        display: flex;
        flex-direction: column;
        background: var(--bg-surface);
        border-left: 1px solid var(--border-subtle);
        box-sizing: border-box;
    }
    .pane-header {
        padding: 8px 12px;
        border-bottom: 1px solid var(--border-subtle);
        background: rgba(255, 255, 255, 0.02);
    }
    .pane-header h4 {
        margin: 0;
        font-size: var(--font-size-sm);
        color: var(--text-bright);
        font-weight: 600;
    }
    .pane-body {
        flex: 1;
        overflow-y: auto;
        padding: 12px;
        display: flex;
        flex-direction: column;
    }
    .status-msg {
        flex: 1;
        display: flex;
        flex-direction: column;
        align-items: center;
        justify-content: center;
        gap: 8px;
        color: var(--text-muted);
        font-size: var(--font-size-sm);
        text-align: center;
    }
    .status-msg.dim {
        opacity: 0.6;
    }
    .status-msg.warn {
        color: #e0a030;
    }
    .spinner {
        width: 20px;
        height: 20px;
        border: 2px solid rgba(255, 255, 255, 0.1);
        border-top-color: var(--accent);
        border-radius: 50%;
        animation: spin 0.8s linear infinite;
    }
    @keyframes spin {
        to { transform: rotate(360deg); }
    }
    .image-view {
        display: flex;
        flex-direction: column;
        align-items: center;
        justify-content: center;
        gap: 12px;
        height: 100%;
    }
    .image-view img {
        max-width: 100%;
        max-height: 220px;
        object-fit: contain;
        border-radius: 4px;
        border: 1px solid var(--border-subtle);
        background: #111;
        padding: 4px;
    }
    .text-view {
        flex: 1;
        display: flex;
        flex-direction: column;
        gap: 8px;
        overflow: hidden;
    }
    .text-view pre {
        flex: 1;
        margin: 0;
        padding: 8px;
        background: #181818;
        border: 1px solid var(--border-subtle);
        border-radius: 4px;
        font-family: "Consolas", monospace;
        font-size: 11px;
        color: #ccc;
        overflow: auto;
        white-space: pre-wrap;
        word-break: break-all;
    }
    .file-meta {
        text-align: center;
        font-size: 11px;
        color: var(--text-muted);
        display: flex;
        flex-direction: column;
        gap: 2px;
        width: 100%;
        word-break: break-all;
    }
    .file-meta strong {
        color: var(--text-normal);
    }
    .details-view {
        display: flex;
        flex-direction: column;
        gap: 12px;
    }
    .detail-icon {
        font-size: 36px;
        text-align: center;
        padding: 16px 0 8px;
    }
    .detail-title {
        font-size: var(--font-size-sm);
        font-weight: 600;
        color: var(--text-bright);
        text-align: center;
        word-break: break-all;
    }
    .detail-table {
        width: 100%;
        border-collapse: collapse;
        font-size: 12px;
    }
    .detail-table td {
        padding: 6px 4px;
    }
    .detail-table .label {
        color: var(--text-muted);
        width: 70px;
    }
    .detail-table .val {
        color: var(--text-normal);
        word-break: break-all;
    }
    .detail-table .val.path {
        font-family: monospace;
        font-size: 10px;
        color: var(--text-muted);
    }
    .error-msg {
        margin-top: 8px;
        padding: 6px;
        background: rgba(230, 50, 50, 0.1);
        border-radius: 4px;
        color: #f88;
        font-size: 11px;
    }
</style>
