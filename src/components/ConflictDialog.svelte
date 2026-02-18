<!-- [v2.0.0] ConflictDialog.svelte — 파일 충돌 해결 다이얼로그 (싱글턴) -->
<!-- App.svelte에서 단일 인스턴스로 마운트 — 듀얼 패널에서 중복 방지 -->
<script>
    import { listen } from "../lib/tauri.js";

    // 다이얼로그 상태
    let visible = $state(false);
    let conflict = $state(null);
    let applyToAll = $state(false);

    let unlisten = null;

    // 컴포넌트 마운트 시 전역 이벤트 리스너 등록 (한 번만)
    $effect(() => {
        registerListener();
        return () => {
            if (unlisten) {
                unlisten();
                unlisten = null;
            }
        };
    });

    async function registerListener() {
        unlisten = await listen("file-conflict", (event) => {
            conflict = event.payload;
            applyToAll = false;
            visible = true;
        });
    }

    // 응답 전송 — Tauri 이벤트로 백엔드에 전달
    async function respond(action) {
        if (!visible) return; // 이중 클릭 방지

        // "모두 적용" 체크 시 _all 접미사
        let finalAction = action;
        if (applyToAll && ["overwrite", "rename", "skip"].includes(action)) {
            finalAction = action + "_all";
        }

        visible = false;
        conflict = null;

        try {
            // Tauri v2 이벤트 emit — payload는 JSON 직렬화됨
            const emitFn = window.__TAURI__?.event?.emit;
            if (emitFn) {
                await emitFn("file-conflict-response", finalAction);
            }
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
        <div class="conflict-box">
            <div class="conflict-header">
                <span class="conflict-icon">⚠️</span>
                <h3>파일 충돌</h3>
            </div>

            <div class="conflict-body">
                <div class="conflict-info">
                    <p class="conflict-desc">
                        대상 위치에 같은 이름의 {conflict.isDir
                            ? "폴더"
                            : "파일"}이(가) 이미 존재합니다.
                    </p>

                    <div class="file-compare">
                        <div class="file-card source">
                            <div class="file-card-header">📤 원본</div>
                            <div class="file-name" title={conflict.sourcePath}>
                                {conflict.fileName}
                            </div>
                            <div class="file-size">
                                {fmtSize(conflict.sourceSize)}
                            </div>
                        </div>
                        <div class="arrow">→</div>
                        <div class="file-card target">
                            <div class="file-card-header">📁 대상 (기존)</div>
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
                            >남은 {conflict.remaining}개 항목에도 동일하게 적용</span
                        >
                    </label>
                {/if}

                <!-- 선택 버튼 -->
                <div class="conflict-actions">
                    <button
                        class="btn btn-overwrite"
                        onclick={() => respond("overwrite")}
                    >
                        🔄 덮어쓰기
                    </button>
                    <button
                        class="btn btn-rename"
                        onclick={() => respond("rename")}
                    >
                        📝 이름 변경
                    </button>
                    <button
                        class="btn btn-skip"
                        onclick={() => respond("skip")}
                    >
                        ⏭ 건너뛰기
                    </button>
                    <button
                        class="btn btn-cancel"
                        onclick={() => respond("cancel")}
                    >
                        ⛔ 취소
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
    .btn-overwrite {
        background: rgba(220, 120, 40, 0.15);
        color: #f0a050;
        border-color: rgba(220, 120, 40, 0.3);
    }
    .btn-overwrite:hover {
        background: rgba(220, 120, 40, 0.3);
        border-color: rgba(220, 120, 40, 0.5);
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
