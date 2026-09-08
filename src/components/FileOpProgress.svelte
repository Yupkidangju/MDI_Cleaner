<!-- [v2.0.0] FileOpProgress.svelte — 파일 복사/이동 프로그레스 오버레이 -->
<!-- 바이트 기반 진행률 표시 + 64KB 단위 취소 지원 -->
<script>
    import { cmd } from "../lib/tauri.js";
    import { t } from "../lib/i18n.svelte.js";
    import { paneJobRegistry } from "../lib/pane-job-registry.js";
    import { connectPaneJobEvents } from "../lib/pane-job-events.js";

    let { visible = $bindable(false), archiveJobId = "", fileOpJobId = "" } = $props();

    // 진행 상태 — 바이트 기반
    let progress = $state({
        currentName: "",
        bytesDone: 0,
        totalBytes: 0,
        operation: "copy",
        itemsDone: 0,
    });

    // 취소 요청 상태
    let cancelling = $state(false);

    connectPaneJobEvents();

    $effect(() => {
        const jobId = archiveJobId || fileOpJobId;
        if (!jobId) return;
        return paneJobRegistry.subscribeJob(jobId, (snapshot) => {
            if (!snapshot) {
                progress = { currentName: "", bytesDone: 0, totalBytes: 0, operation: archiveJobId ? "compress" : "copy", itemsDone: 0 };
                cancelling = false;
                return;
            }
            if (["completed", "cancelled", "failed"].includes(snapshot.status)) {
                visible = false;
                return;
            }
            visible = true;
            if (snapshot.progress) {
                const payload = snapshot.progress;
                progress = payload.bytesDiscovered !== undefined
                    ? { currentName: payload.currentName || "", bytesDone: payload.bytesDiscovered || 0, totalBytes: 0, operation: payload.operation || progress.operation, itemsDone: payload.itemsDone || 0 }
                    : { ...payload, itemsDone: payload.itemsDone || 0 };
            }
            cancelling = Boolean(snapshot.cancelling);
        });
    });

    // 취소 버튼 클릭 시 — 이벤트 + 커맨드 이중 경로로 취소 신호 전송
    async function handleCancel() {
        cancelling = true;
        const jobId = archiveJobId || fileOpJobId;
        if (jobId) paneJobRegistry.requestCancel(jobId);
        if (!jobId) { cancelling = false; return; }
        const type = paneJobRegistry.snapshotJob(jobId)?.type;
        try {
            if (type === "archive" || archiveJobId) await cmd("cancel_archive_job", { jobId });
            else await cmd("cancel_file_op", { jobId });
        } catch (error) {
            paneJobRegistry.markCancelFailed(jobId, error);
            cancelling = false;
            window.__mdi_toast?.(String(error), "error", 5000);
        }
    }

    // 바이트 기반 진행률 계산
    function percent() {
        if (!progress.totalBytes || progress.totalBytes === 0) return 0;
        return Math.min(
            100,
            Math.round((progress.bytesDone / progress.totalBytes) * 100),
        );
    }

    // 바이트 포맷팅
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

    // 작업명 변환
    function opLabel() {
        if (progress.operation === "move") return t("opMove");
        if (progress.operation === "compress") return t("opCompress");
        if (progress.operation === "extract") return t("opExtract");
        return t("opCopy");
    }
</script>

{#if visible}
    <div class="fileop-overlay" aria-busy={!cancelling}>
        <div class="fileop-box" role="status" aria-live="polite" aria-atomic="true">
            <div class="fileop-header">
                <span class="fileop-icon">
                    {#if progress.operation === "move"}📦{:else}📋{/if}
                </span>
                <h3>
                    {#if cancelling}
                        {t("cancelling")}
                    {:else}
                        {t("fileOperationProgress", { op: opLabel() })}
                    {/if}
                </h3>
            </div>

            <div class="fileop-body">
                <!-- 프로그레스 바 — 바이트 기반 -->
                <div
                    id="mdi-fileop-progress"
                    class="progress-track"
                    role="status"
                    aria-label={`${progress.bytesDone}/${progress.totalBytes};cancelling=${cancelling}`}
                >
                    {#if progress.totalBytes > 0}
                        <div
                            class="progress-fill"
                            role="progressbar"
                            aria-label={t("fileOperationProgress", { op: opLabel() })}
                            aria-valuemin="0"
                            aria-valuemax="100"
                            aria-valuenow={percent()}
                            style="width: {percent()}%"
                        ></div>
                    {:else}
                        <div class="progress-fill indeterminate"></div>
                    {/if}
                </div>

                <!-- 진행률 텍스트 -->
                <div class="progress-text">
                    {#if progress.totalBytes > 0}
                        <span class="pct">{percent()}%</span>
                        <span class="detail"
                            >{fmtSize(progress.bytesDone)} / {fmtSize(
                                progress.totalBytes,
                            )}</span
                        >
                    {:else}
                        <span class="detail">{progress.itemsDone > 0 ? t("enumeratedItems", { n: progress.itemsDone }) : t("calculatingSize")}</span>
                    {/if}
                </div>

                <!-- 현재 파일명 -->
                {#if progress.currentName}
                    <div class="current-file" title={progress.currentName}>
                        📄 {progress.currentName}
                    </div>
                {/if}

                <!-- [v2.1.0-alpha.7] 작업 ID별 취소 계약이 완료될 때까지 다른 작업을 중단시키지 않도록 비활성화 -->
                <div class="cancel-area">
                    <button
                        id="mdi-fileop-cancel"
                        class="cancel-btn"
                        disabled={(!archiveJobId && !fileOpJobId) || cancelling}
                        onclick={handleCancel}
                        title={archiveJobId ? t("cancelCurrentArchive") : t("cancelCurrentFileOperation")}
                    >
                        {archiveJobId || fileOpJobId ? `⛔ ${t("cancel")}` : `⛔ ${t("cancelPreparing")}`}
                    </button>
                </div>
            </div>
        </div>
    </div>
{/if}

<style>
    .fileop-overlay {
        position: absolute;
        inset: 0;
        background: rgba(0, 0, 0, 0.5);
        z-index: 90;
        display: flex;
        align-items: center;
        justify-content: center;
        backdrop-filter: blur(2px);
    }

    .fileop-box {
        background: #2b2b2b;
        border: 1px solid #555;
        border-radius: 10px;
        width: min(400px, calc(100% - 24px));
        box-shadow: 0 12px 40px rgba(0, 0, 0, 0.6);
        overflow: hidden;
    }

    .fileop-header {
        display: flex;
        align-items: center;
        gap: 8px;
        padding: 14px 18px;
        border-bottom: 1px solid #444;
        background: rgba(60, 140, 220, 0.1);
    }
    .fileop-icon {
        font-size: 22px;
    }
    .fileop-header h3 {
        margin: 0;
        font-size: 14px;
        font-weight: 600;
        color: #eee;
    }

    .fileop-body {
        padding: 18px;
        display: flex;
        flex-direction: column;
        gap: 12px;
    }

    .progress-track {
        width: 100%;
        height: 6px;
        background: #3c3c3c;
        border-radius: 3px;
        overflow: hidden;
    }
    .progress-fill {
        height: 100%;
        background: linear-gradient(90deg, #2a7acc, #52b0ff);
        border-radius: 3px;
        transition: width 0.3s ease;
        min-width: 2%;
    }
    .progress-fill.indeterminate {
        width: 40%;
        animation: slide 1.5s ease-in-out infinite;
    }
    @keyframes slide {
        0% {
            margin-left: 0;
        }
        50% {
            margin-left: 60%;
        }
        100% {
            margin-left: 0;
        }
    }

    .progress-text {
        display: flex;
        justify-content: space-between;
        align-items: center;
        font-size: 13px;
    }
    .pct {
        font-size: 20px;
        font-weight: 700;
        color: #52b0ff;
        font-variant-numeric: tabular-nums;
    }
    .detail {
        color: #999;
        font-size: 12px;
    }

    .current-file {
        font-size: 12px;
        color: #bbb;
        background: rgba(255, 255, 255, 0.05);
        padding: 6px 10px;
        border-radius: 4px;
        overflow: hidden;
        text-overflow: ellipsis;
        white-space: nowrap;
        font-family: "Consolas", "Courier New", monospace;
    }

    .cancel-area {
        display: flex;
        justify-content: center;
        margin-top: 4px;
    }
    .cancel-btn {
        padding: 6px 20px;
        font-size: 13px;
        background: rgba(220, 60, 60, 0.15);
        color: #ff6b6b;
        border: 1px solid rgba(220, 60, 60, 0.3);
        border-radius: 6px;
        cursor: pointer;
        transition: all 0.2s;
    }
    .cancel-btn:hover:not(:disabled) {
        background: rgba(220, 60, 60, 0.3);
        border-color: rgba(220, 60, 60, 0.5);
    }
    .cancel-btn:disabled {
        opacity: 0.6;
        cursor: not-allowed;
        color: #999;
    }
</style>
