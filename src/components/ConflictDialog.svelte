<!-- [v2.1.0-alpha.7] job/conflict ID별 FIFO 충돌 다이얼로그 -->
<script>
    import { onMount } from "svelte";
    import { listen } from "../lib/tauri.js";
    import { emit } from "@tauri-apps/api/event";
    import { t } from "../lib/i18n.svelte.js";
    import { createConflictQueue } from "../lib/conflict-queue.js";
    import { createAsyncListenerGroup } from "../lib/async-listener-group.js";
    import { modalFocus } from "../lib/modal-focus.js";

    // 다이얼로그 상태
    let visible = $state(false);
    let conflict = $state(null);
    let applyToAll = $state(false);

    const conflictQueue = createConflictQueue();

    onMount(() => {
        const listeners = createAsyncListenerGroup();
        listeners.add(listen("file-conflict", (event) => {
            if (!conflictQueue.enqueue(event.payload)) return;
            conflict = conflictQueue.current();
            applyToAll = false;
            visible = Boolean(conflict);
        }));
        listeners.add(listen("file-op-progress", (event) => {
            const payload = event.payload;
            if (!payload?.jobId || payload.currentName !== "") return;
            conflictQueue.discardJob(payload.jobId);
            conflict = conflictQueue.current();
            visible = Boolean(conflict);
        }));
        return () => listeners.dispose();
    });

    // 응답 전송 — Tauri 이벤트로 백엔드에 전달
    async function respond(action) {
        if (!visible) return; // 이중 클릭 방지

        // "모두 적용" 체크 시 _all 접미사
        let finalAction = action;
        if (applyToAll && ["rename", "skip"].includes(action)) {
            finalAction = action + "_all";
        }

        const response = {
            jobId: conflict.jobId,
            conflictId: conflict.conflictId,
            action: finalAction,
        };
        conflictQueue.resolve(response);
        conflict = conflictQueue.current();
        applyToAll = false;
        visible = Boolean(conflict);

        try {
            // Tauri v2 이벤트 emit — payload는 JSON 직렬화됨
            await emit("file-conflict-response", response);
        } catch (_) {}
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
</script>

{#if visible && conflict}
    <div class="conflict-overlay">
        <div
            class="conflict-box"
            role="dialog"
            aria-modal="true"
            aria-labelledby="conflict-title"
            tabindex="-1"
            use:modalFocus={{ onEscape: () => respond("cancel"), initialFocusSelector: ".btn-cancel" }}
        >
            <div class="conflict-header">
                <span class="conflict-icon">⚠️</span>
                <h3 id="conflict-title">{t("conflictTitle")}</h3>
            </div>

            <div class="conflict-body">
                <div class="conflict-info">
                    <p class="conflict-desc">
                        {t("conflictExists", { kind: conflict.isDir ? t("folder") : t("fileKind") })}
                    </p>

                    <div class="file-compare">
                        <div class="file-card source">
                            <div class="file-card-header">📤 {t("sourceItem")}</div>
                            <div class="file-name" title={conflict.sourcePath}>
                                {conflict.fileName}
                            </div>
                            <div class="file-size">
                                {fmtSize(conflict.sourceSize)}
                            </div>
                        </div>
                        <div class="arrow">→</div>
                        <div class="file-card target">
                            <div class="file-card-header">📁 {t("existingTarget")}</div>
                            <div class="file-name" title={conflict.targetPath}>
                                {conflict.fileName}
                            </div>
                            <div class="file-size">
                                {fmtSize(conflict.targetSize)}
                            </div>
                        </div>
                    </div>
                </div>

                <!-- 모두 적용 — 남은 항목이 1개 이상일 때만 표시 -->
                {#if conflict.remaining > 0}
                    <label class="apply-all">
                        <input type="checkbox" bind:checked={applyToAll} />
                        <span
                            >{t("applyRemaining", { n: conflict.remaining })}</span
                        >
                    </label>
                {/if}

                <!-- 선택 버튼 -->
                <div class="conflict-actions">
                    <button
                        class="btn btn-rename"
                        onclick={() => respond("rename")}
                    >
                        📝 {t("rename")}
                    </button>
                    <button
                        class="btn btn-skip"
                        onclick={() => respond("skip")}
                    >
                        ⏭ {t("skip")}
                    </button>
                    <button
                        class="btn btn-cancel"
                        onclick={() => respond("cancel")}
                    >
                        ⛔ {t("cancel")}
                    </button>
                </div>
            </div>
        </div>
    </div>
{/if}

<style>
    .conflict-overlay {
        position: fixed;
        inset: 0;
        background: rgba(0, 0, 0, 0.6);
        z-index: 9500;
        display: flex;
        align-items: center;
        justify-content: center;
        backdrop-filter: blur(3px);
    }

    .conflict-box {
        background: #2b2b2b;
        border: 1px solid #555;
        border-radius: 12px;
        width: 480px;
        box-shadow: 0 16px 48px rgba(0, 0, 0, 0.7);
        overflow: hidden;
        animation: dialogIn 0.15s ease-out;
    }

    @keyframes dialogIn {
        from {
            opacity: 0;
            transform: scale(0.95) translateY(-10px);
        }
        to {
            opacity: 1;
            transform: scale(1) translateY(0);
        }
    }

    .conflict-header {
        display: flex;
        align-items: center;
        gap: 10px;
        padding: 16px 20px;
        border-bottom: 1px solid #444;
        background: rgba(220, 160, 40, 0.1);
    }
    .conflict-icon {
        font-size: 24px;
    }
    .conflict-header h3 {
        margin: 0;
        font-size: 15px;
        font-weight: 600;
        color: #f0d060;
    }

    .conflict-body {
        padding: 20px;
        display: flex;
        flex-direction: column;
        gap: 16px;
    }

    .conflict-desc {
        margin: 0;
        font-size: 13px;
        color: #ccc;
        line-height: 1.5;
    }

    .file-compare {
        display: flex;
        align-items: center;
        gap: 12px;
    }
    .file-card {
        flex: 1;
        background: rgba(255, 255, 255, 0.04);
        border: 1px solid #444;
        border-radius: 8px;
        padding: 12px;
        text-align: center;
    }
    .file-card-header {
        font-size: 11px;
        color: #888;
        margin-bottom: 6px;
        text-transform: uppercase;
        letter-spacing: 0.5px;
    }
    .file-name {
        font-size: 13px;
        color: #eee;
        font-weight: 600;
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
        margin-bottom: 4px;
    }
    .file-size {
        font-size: 12px;
        color: #999;
        font-family: "Consolas", monospace;
    }
    .arrow {
        font-size: 20px;
        color: #666;
        flex-shrink: 0;
    }

    .apply-all {
        display: flex;
        align-items: center;
        gap: 8px;
        font-size: 12px;
        color: #aaa;
        cursor: pointer;
        padding: 8px 10px;
        background: rgba(255, 255, 255, 0.03);
        border-radius: 6px;
        border: 1px solid #3a3a3a;
    }
    .apply-all input[type="checkbox"] {
        accent-color: #52b0ff;
        width: 16px;
        height: 16px;
        cursor: pointer;
    }

    .conflict-actions {
        display: grid;
        grid-template-columns: 1fr 1fr;
        gap: 8px;
    }
    .btn {
        padding: 10px 14px;
        font-size: 13px;
        border-radius: 7px;
        border: 1px solid transparent;
        cursor: pointer;
        transition: all 0.15s ease;
        font-weight: 500;
    }
    .btn-rename {
        background: rgba(60, 140, 220, 0.15);
        color: #52b0ff;
        border-color: rgba(60, 140, 220, 0.3);
    }
    .btn-rename:hover {
        background: rgba(60, 140, 220, 0.3);
        border-color: rgba(60, 140, 220, 0.5);
    }
    .btn-skip {
        background: rgba(150, 150, 150, 0.1);
        color: #aaa;
        border-color: rgba(150, 150, 150, 0.2);
    }
    .btn-skip:hover {
        background: rgba(150, 150, 150, 0.2);
        border-color: rgba(150, 150, 150, 0.35);
    }
    .btn-cancel {
        background: rgba(220, 60, 60, 0.12);
        color: #ff6b6b;
        border-color: rgba(220, 60, 60, 0.25);
    }
    .btn-cancel:hover {
        background: rgba(220, 60, 60, 0.25);
        border-color: rgba(220, 60, 60, 0.45);
    }
</style>
