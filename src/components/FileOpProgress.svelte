<!-- [v2.0.0] FileOpProgress.svelte — 파일 복사/이동 프로그레스 오버레이 -->
<!-- 바이트 기반 진행률 표시 + 64KB 단위 취소 지원 -->
<script>
    import { cmd, listen } from "../lib/tauri.js";

    let { visible = $bindable(false) } = $props();

    // 진행 상태 — 바이트 기반
    let progress = $state({
        currentName: "",
        bytesDone: 0,
        totalBytes: 0,
        operation: "copy",
    });

    // 취소 요청 상태
    let cancelling = $state(false);

    let unlisten = null;

    // visible 상태에 따라 이벤트 리스너 등록/해제
    $effect(() => {
        if (visible) {
            startListening();
        }
        return () => {
            if (unlisten) {
                unlisten();
                unlisten = null;
            }
        };
    });

    async function startListening() {
        // 초기화
        progress = {
            currentName: "",
            bytesDone: 0,
            totalBytes: 0,
            operation: "copy",
        };
        cancelling = false;

        unlisten = await listen("file-op-progress", (event) => {
            progress = event.payload;
        });
    }

    // 취소 버튼 클릭 시 — 이벤트 + 커맨드 이중 경로로 취소 신호 전송
    async function handleCancel() {
        cancelling = true;
        // 경로 1: Tauri 이벤트 (독립 채널 — 빠름)
        try {
            await window.__TAURI__?.event?.emit("cancel-file-op");
        } catch (_) {}
        // 경로 2: Tauri 커맨드 (백업)
        try {
            await cmd("cancel_file_op");
        } catch (_) {}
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
        return progress.operation === "move" ? "이동" : "복사";
    }
</script>

{#if visible}
    <div class="fileop-overlay">
        <div class="fileop-box">
            <div class="fileop-header">
                <span class="fileop-icon">
                    {#if progress.operation === "move"}📦{:else}📋{/if}
                </span>
                <h3>
                    {#if cancelling}
                        취소 중...
                    {:else}
                        파일 {opLabel()} 중...
                    {/if}
                </h3>
            </div>

            <div class="fileop-body">
                <!-- 프로그레스 바 — 바이트 기반 -->
                <div class="progress-track">
                    {#if progress.totalBytes > 0}
                        <div
                            class="progress-fill"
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
                        <span class="detail">크기 계산 중...</span>
                    {/if}
                </div>

                <!-- 현재 파일명 -->
                {#if progress.currentName}
                    <div class="current-file" title={progress.currentName}>
                        📄 {progress.currentName}
                    </div>
                {/if}

                <!-- 취소 버튼 -->
                <div class="cancel-area">
                    <button
                        class="cancel-btn"
                        onclick={handleCancel}
                        disabled={cancelling}
                    >
                        {#if cancelling}
                            ⏳ 중지 요청됨...
                        {:else}
                            ⛔ 취소
                        {/if}
                    </button>
                </div>
            </div>
        </div>
    </div>
{/if}

<style>
    .fileop-overlay {
        position: fixed;
        inset: 0;
        background: rgba(0, 0, 0, 0.5);
        z-index: 9000;
        display: flex;
        align-items: center;
        justify-content: center;
        backdrop-filter: blur(2px);
    }

    .fileop-box {
        background: #2b2b2b;
        border: 1px solid #555;
        border-radius: 10px;
        width: 400px;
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
