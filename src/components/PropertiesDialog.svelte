<!-- [v2.0.0] PropertiesDialog.svelte — 파일/폴더 속성 다이얼로그 -->
<!-- Rust 백엔드 get_item_properties 커맨드를 호출하여 상세 메타데이터 표시 -->
<!-- [v2.0.0] 대용량 폴더 스캔 시 실시간 프로그레스 표시 (Tauri 이벤트 수신) -->
<script>
    import { cmd, listen } from "../lib/tauri.js";
    import { getLang, t } from "../lib/i18n.svelte.js";
    import { modalFocus } from "../lib/modal-focus.js";
    import { createRequestGeneration } from "../lib/request-generation.js";
    import { createAsyncListenerGroup } from "../lib/async-listener-group.js";

    let { visible = $bindable(false), itemPath = "" } = $props();

    // 속성 데이터 (비동기 로드)
    let props = $state(null);
    let loading = $state(false);
    let error = $state("");

    // 진행 상황 (디렉토리 카운팅 중 실시간 갱신)
    let progress = $state({ fileCount: 0, dirCount: 0, size: 0 });
    const propertyRequests = createRequestGeneration();
    let activeRequestId = "";
    let activeListeners = null;
    let requestSequence = 0;

    // visible이 true가 되면 속성 로드
    $effect(() => {
        if (visible && itemPath) {
            const requestPath = itemPath;
            queueMicrotask(() => {
                if (visible && itemPath === requestPath) void loadProperties(requestPath);
            });
        } else {
            props = null;
            error = "";
            progress = { fileCount: 0, dirCount: 0, size: 0 };
        }
        return () => {
            propertyRequests.invalidate();
            activeListeners?.dispose();
            activeListeners = null;
            if (activeRequestId) {
                cmd("cancel_properties", { requestId: activeRequestId }).catch(() => {});
            }
        };
    });

    async function loadProperties(requestPath) {
        if (activeRequestId) {
            cmd("cancel_properties", { requestId: activeRequestId }).catch(() => {});
        }
        activeListeners?.dispose();
        const listeners = createAsyncListenerGroup();
        activeListeners = listeners;
        const generation = propertyRequests.begin();
        const requestId = `props-${Date.now()}-${++requestSequence}`;
        activeRequestId = requestId;
        loading = true;
        error = "";
        progress = { fileCount: 0, dirCount: 0, size: 0 };

        // 진행 이벤트 리스너 등록 — 200ms 간격으로 카운터 업데이트
        await listeners.add(listen("props-progress", (event) => {
            const payload = event.payload;
            if (
                payload?.requestId !== requestId
                || payload?.path !== requestPath
                || !propertyRequests.isCurrent(generation, requestPath, itemPath)
            ) return;
            progress = payload;
        }));

        try {
            const result = await cmd("get_item_properties", {
                requestId,
                path: requestPath,
            });
            if (!propertyRequests.isCurrent(generation, requestPath, itemPath)) return;
            props = result;
        } catch (e) {
            if (!propertyRequests.isCurrent(generation, requestPath, itemPath)) return;
            error = String(e);
        } finally {
            listeners.dispose();
            if (activeListeners === listeners) activeListeners = null;
            if (activeRequestId === requestId) activeRequestId = "";
            if (propertyRequests.isCurrent(generation, requestPath, itemPath)) loading = false;
        }
    }

    function close() {
        propertyRequests.invalidate();
        activeListeners?.dispose();
        activeListeners = null;
        if (activeRequestId) {
            cmd("cancel_properties", { requestId: activeRequestId }).catch(() => {});
            activeRequestId = "";
        }
        visible = false;
    }

    // 크기 포맷팅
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

    // 바이트 숫자 포맷팅 (1,234,567 형태)
    function fmtNum(n) {
        return (n || 0).toLocaleString();
    }

    // UNIX epoch 초 → 로컬 날짜시간 문자열
    function fmtDate(epochStr) {
        if (!epochStr) return "-";
        const secs = parseInt(epochStr, 10);
        if (isNaN(secs)) return epochStr;
        return new Date(secs * 1000).toLocaleString(getLang(), {
            year: "numeric",
            month: "2-digit",
            day: "2-digit",
            hour: "2-digit",
            minute: "2-digit",
            second: "2-digit",
            hour12: false,
        });
    }
</script>

{#if visible}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="prop-overlay" onclick={close}>
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div
            class="prop-box"
            role="dialog"
            aria-modal="true"
            aria-labelledby="prop-title"
            tabindex="-1"
            use:modalFocus={{ onEscape: close, initialFocusSelector: ".close-btn" }}
            onclick={(e) => e.stopPropagation()}
        >
            <div class="prop-header">
                <span class="prop-icon">
                    {#if props?.isDir}📁{:else}📄{/if}
                </span>
                <h3 id="prop-title">
                    {#if loading}{t("propertyLoading")}{:else if props}{props.name}{:else}{t("properties")}{/if}
                </h3>
                <button class="close-btn" onclick={close}>✕</button>
            </div>

            <div class="prop-body">
                {#if loading}
                    <div class="loading">
                        <div class="progress-bar-track">
                            <div class="progress-bar-fill"></div>
                        </div>
                        <div class="progress-stats">
                            <span>📂 {t("folderLoading")}</span>
                        </div>
                        {#if progress.fileCount > 0 || progress.dirCount > 0}
                            <div class="progress-counters">
                                <span class="counter"
                                    >📄 {t("fileKind")} <strong
                                        >{fmtNum(progress.fileCount)}</strong
                                    > {t("items")}</span
                                >
                                <span class="counter"
                                    >📁 {t("folder")} <strong
                                        >{fmtNum(progress.dirCount)}</strong
                                    > {t("items")}</span
                                >
                                <span class="counter"
                                    >💾 {fmtSize(progress.size)}</span
                                >
                            </div>
                        {:else}
                            <div class="progress-counters">
                                <span class="counter dim"
                                    >{t("metadataPreparing")}</span
                                >
                            </div>
                        {/if}
                    </div>
                {:else if error}
                    <div class="error-msg">⚠️ {error}</div>
                {:else if props}
                    <table class="prop-table">
                        <tbody>
                            <tr>
                                <td class="label">{t("nameLabel")}</td>
                                <td class="value">{props.name}</td>
                            </tr>
                            <tr>
                                <td class="label">{t("fileType")}</td>
                                <td class="value">
                                    {#if props.isDir}
                                        {t("folder")}
                                    {:else if props.extension}
                                        {props.extension.toUpperCase()} {t("fileKind")}
                                    {:else}
                                        {t("fileKind")}
                                    {/if}
                                </td>
                            </tr>
                            <tr>
                                <td class="label">{t("pathLabel")}</td>
                                <td class="value path">{props.path}</td>
                            </tr>
                            <tr class="sep"><td colspan="2"><hr /></td></tr>
                            <tr>
                                <td class="label">{t("sizeLabel")}</td>
                                <td class="value">
                                    {fmtSize(props.size)}
                                    <span class="detail"
                                        >({t("bytesLabel", { n: fmtNum(props.size) })})</span
                                    >
                                </td>
                            </tr>
                            {#if props.isDir}
                                <tr>
                                    <td class="label">{t("contentsLabel")}</td>
                                    <td class="value">
                                        {t("contentsSummary", { files: fmtNum(props.fileCount), folders: fmtNum(props.dirCount) })}
                                    </td>
                                </tr>
                            {/if}
                            <tr class="sep"><td colspan="2"><hr /></td></tr>
                            <tr>
                                <td class="label">{t("createdDate")}</td>
                                <td class="value">{fmtDate(props.created)}</td>
                            </tr>
                            <tr>
                                <td class="label">{t("modifiedDate")}</td>
                                <td class="value">{fmtDate(props.modified)}</td>
                            </tr>
                            <tr>
                                <td class="label">{t("accessedDate")}</td>
                                <td class="value">{fmtDate(props.accessed)}</td>
                            </tr>
                            <tr class="sep"><td colspan="2"><hr /></td></tr>
                            <tr>
                                <td class="label">{t("readonlyLabel")}</td>
                                <td class="value"
                                    >{props.readonly ? `${t("yes")} 🔒` : t("no")}</td
                                >
                            </tr>
                        </tbody>
                    </table>
                {/if}
            </div>

            <div class="prop-footer">
                <button class="btn-ok" onclick={close}>{t("confirm")}</button>
            </div>
        </div>
    </div>
{/if}

<style>
    .prop-overlay {
        position: fixed;
        inset: 0;
        background: rgba(0, 0, 0, 0.55);
        display: flex;
        align-items: center;
        justify-content: center;
        z-index: 10000;
        backdrop-filter: blur(2px);
    }
    .prop-box {
        background: #2a2a2a;
        border: 1px solid #555;
        border-radius: 8px;
        min-width: 420px;
        max-width: 560px;
        box-shadow: 0 8px 32px rgba(0, 0, 0, 0.5);
        animation: propIn 0.15s ease-out;
    }
    @keyframes propIn {
        from {
            transform: scale(0.95);
            opacity: 0;
        }
        to {
            transform: scale(1);
            opacity: 1;
        }
    }

    /* 헤더 */
    .prop-header {
        display: flex;
        align-items: center;
        gap: 8px;
        padding: 14px 18px;
        border-bottom: 1px solid #444;
        background: rgba(60, 140, 220, 0.1);
        border-radius: 8px 8px 0 0;
    }
    .prop-icon {
        font-size: 22px;
    }
    .prop-header h3 {
        margin: 0;
        font-size: 14px;
        font-weight: 600;
        color: #eee;
        flex: 1;
        overflow: hidden;
        text-overflow: ellipsis;
        white-space: nowrap;
    }
    .close-btn {
        background: none;
        border: none;
        color: #999;
        font-size: 16px;
        cursor: pointer;
        padding: 2px 6px;
        border-radius: 4px;
    }
    .close-btn:hover {
        background: rgba(255, 255, 255, 0.1);
        color: #fff;
    }

    /* 본문 */
    .prop-body {
        padding: 16px 18px;
        max-height: 400px;
        overflow-y: auto;
    }
    .loading {
        display: flex;
        flex-direction: column;
        gap: 10px;
        color: #ccc;
        font-size: 13px;
        padding: 16px 0;
    }

    /* 무한 프로그레스 바 (총량 미정이므로 indeterminate) */
    .progress-bar-track {
        width: 100%;
        height: 4px;
        background: #3c3c3c;
        border-radius: 2px;
        overflow: hidden;
    }
    .progress-bar-fill {
        width: 35%;
        height: 100%;
        background: linear-gradient(90deg, #2a7acc, #52b0ff, #2a7acc);
        background-size: 200% 100%;
        border-radius: 2px;
        animation: progressSlide 1.5s linear infinite;
    }
    @keyframes progressSlide {
        0% {
            transform: translateX(-100%);
        }
        100% {
            transform: translateX(380%);
        }
    }

    .progress-stats {
        text-align: center;
        font-size: 12px;
        color: #999;
    }
    .progress-counters {
        display: flex;
        justify-content: center;
        gap: 16px;
        flex-wrap: wrap;
    }
    .counter {
        font-size: 13px;
        color: #bbb;
    }
    .counter strong {
        color: #52b0ff;
        font-weight: 700;
        font-variant-numeric: tabular-nums;
    }
    .counter.dim {
        color: #777;
        font-style: italic;
    }
    .error-msg {
        color: #f88;
        font-size: 13px;
        padding: 12px;
        background: rgba(200, 50, 50, 0.1);
        border-radius: 4px;
    }

    /* 속성 테이블 */
    .prop-table {
        width: 100%;
        border-collapse: collapse;
        font-size: 13px;
    }
    .prop-table tr {
        height: 28px;
    }
    .prop-table .sep td {
        padding: 4px 0;
    }
    .prop-table hr {
        border: none;
        border-top: 1px solid #3c3c3c;
        margin: 0;
    }
    .label {
        color: #999;
        width: 80px;
        padding-right: 12px;
        white-space: nowrap;
        vertical-align: top;
    }
    .value {
        color: #e0e0e0;
        word-break: break-all;
    }
    .value .detail {
        color: #777;
        font-size: 11px;
        margin-left: 6px;
    }
    .value.path {
        font-size: 11px;
        color: #aaa;
        font-family: "Consolas", monospace;
    }

    /* 하단 */
    .prop-footer {
        display: flex;
        justify-content: flex-end;
        padding: 12px 18px;
        border-top: 1px solid #444;
    }
    .btn-ok {
        padding: 7px 24px;
        border-radius: 4px;
        font-size: 13px;
        cursor: pointer;
        background: #2a7acc;
        border: 1px solid #2a7acc;
        color: #fff;
        font-weight: 600;
        transition: all 0.15s;
    }
    .btn-ok:hover {
        background: #3a8add;
    }
</style>
