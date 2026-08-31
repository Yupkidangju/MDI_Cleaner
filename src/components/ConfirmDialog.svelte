<script>
    import { t } from "../lib/i18n.svelte.js";
    import { modalFocus } from "../lib/modal-focus.js";
    // [v2.0.0] 확인 다이얼로그 — 파괴적 작업 시 사용자 승인 필수
    // 삭제/이동/덮어쓰기 등 되돌릴 수 없는 작업에 대해 명시적 승인을 요청
    let {
        visible = $bindable(false),
        title = "",
        message = "",
        items = [],
        confirmText = t("confirm"),
        cancelText = t("cancel"),
        variant = "danger",
        onConfirm = () => {},
        onCancel = () => {},
    } = $props();

    function handleConfirm() {
        visible = false;
        onConfirm();
    }

    function handleCancel() {
        visible = false;
        onCancel();
    }

</script>

{#if visible}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="dialog-overlay">
        <div
            class="dialog-box"
            role="alertdialog"
            aria-modal="true"
            aria-labelledby="dialog-title"
            aria-describedby="dialog-msg"
            tabindex="-1"
            use:modalFocus={{ onEscape: handleCancel, initialFocusSelector: ".btn-cancel" }}
        >
            <div class="dialog-header {variant}">
                <span class="dialog-icon">
                    {#if variant === "danger"}🗑️{:else if variant === "warn"}⚠️{:else}ℹ️{/if}
                </span>
                <h3 id="dialog-title">{title}</h3>
            </div>
            <div class="dialog-body">
                <p id="dialog-msg">{message}</p>
                {#if items.length > 0}
                    <ul class="dialog-items">
                        {#each items.slice(0, 10) as item}
                            <li title={item}>
                                {item.length > 60
                                    ? item.slice(0, 57) + "..."
                                    : item}
                            </li>
                        {/each}
                        {#if items.length > 10}
                            <li class="more">{t("moreItems", { n: items.length - 10 })}</li>
                        {/if}
                    </ul>
                {/if}
            </div>
            <div class="dialog-footer">
                <button class="btn-cancel" onclick={handleCancel}
                    >{cancelText}</button
                >
                <button class="btn-confirm {variant}" onclick={handleConfirm}
                    >{confirmText}</button
                >
            </div>
        </div>
    </div>
{/if}

<style>
    /* [v2.0.0] 확인 다이얼로그 스타일 — 5:4:1 명도대비 준수 */
    .dialog-overlay {
        position: fixed;
        inset: 0;
        background: rgba(0, 0, 0, 0.6);
        display: flex;
        align-items: center;
        justify-content: center;
        z-index: 10000;
        backdrop-filter: blur(2px);
    }
    .dialog-box {
        background: #2a2a2a;
        border: 1px solid #555;
        border-radius: 8px;
        min-width: 380px;
        max-width: 520px;
        box-shadow: 0 8px 32px rgba(0, 0, 0, 0.5);
        animation: dialogIn 0.15s ease-out;
    }
    @keyframes dialogIn {
        from {
            transform: scale(0.95);
            opacity: 0;
        }
        to {
            transform: scale(1);
            opacity: 1;
        }
    }
    .dialog-header {
        display: flex;
        align-items: center;
        gap: 8px;
        padding: 14px 18px;
        border-bottom: 1px solid #444;
        border-radius: 8px 8px 0 0;
    }
    .dialog-header.danger {
        background: rgba(220, 50, 50, 0.15);
    }
    .dialog-header.warn {
        background: rgba(220, 170, 30, 0.15);
    }
    .dialog-header.info {
        background: rgba(60, 140, 220, 0.15);
    }
    .dialog-icon {
        font-size: 20px;
    }
    .dialog-header h3 {
        margin: 0;
        font-size: 14px;
        font-weight: 600;
        color: #eee;
    }
    .dialog-body {
        padding: 16px 18px;
        color: #ccc;
        font-size: 13px;
        line-height: 1.5;
    }
    .dialog-body p {
        margin: 0 0 8px;
    }
    .dialog-items {
        margin: 8px 0 0;
        padding: 0;
        list-style: none;
        max-height: 200px;
        overflow-y: auto;
        background: #1e1e1e;
        border-radius: 4px;
        padding: 6px 10px;
        font-family: "Consolas", monospace;
        font-size: 12px;
    }
    .dialog-items li {
        padding: 2px 0;
        color: #bbb;
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
    }
    .dialog-items li.more {
        color: #888;
        font-style: italic;
    }
    .dialog-footer {
        display: flex;
        justify-content: flex-end;
        gap: 8px;
        padding: 12px 18px;
        border-top: 1px solid #444;
    }
    .dialog-footer button {
        padding: 7px 18px;
        border-radius: 4px;
        font-size: 13px;
        cursor: pointer;
        border: 1px solid #555;
        transition: all 0.15s;
    }
    .btn-cancel {
        background: #3c3c3c;
        color: #ccc;
    }
    .btn-cancel:hover {
        background: #4a4a4a;
    }
    .btn-confirm {
        color: #fff;
        font-weight: 600;
    }
    .btn-confirm.danger {
        background: #c33;
        border-color: #c33;
    }
    .btn-confirm.danger:hover {
        background: #d44;
    }
    .btn-confirm.warn {
        background: #b8860b;
        border-color: #b8860b;
    }
    .btn-confirm.warn:hover {
        background: #d4a017;
    }
    .btn-confirm.info {
        background: #2a7acc;
        border-color: #2a7acc;
    }
    .btn-confirm.info:hover {
        background: #3a8add;
    }
</style>
