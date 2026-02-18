<!-- [v2.0.0] Ribbon.svelte — 리본 툴바 (파일 작업 연동) -->
<script>
  import { t } from "../lib/i18n.svelte.js";

  let { activePane, activeTab } = $props();

  // [v2.0.0] 활성 패널의 파일 작업 API 호출 헬퍼
  // 리본 클릭 시 활성 패널이 없거나 ops가 미등록이면 안전하게 무시
  function fileOp(action) {
    try {
      const ops = window.__mdi_fileOps;
      if (!ops || typeof ops[action] !== "function") {
        window.__mdi_toast?.("파일 패널을 먼저 선택하세요", "warn", 2000);
        return;
      }
      ops[action]();
    } catch (e) {
      window.__mdi_toast?.(`⚠️ 작업 실패: ${e}`, "error", 3000);
    }
  }
</script>

<div class="ribbon">
  <div class="ribbon-group">
    <span class="ribbon-label">File Ops</span>
    <div class="ribbon-buttons">
      <button
        class="ribbon-btn"
        title={t("copy")}
        onclick={() => fileOp("copy")}>📋 {t("copy")}</button
      >
      <button class="ribbon-btn" title={t("cut")} onclick={() => fileOp("cut")}
        >✂ {t("cut")}</button
      >
      <button
        class="ribbon-btn"
        title={t("paste")}
        onclick={() => fileOp("paste")}>📋 {t("paste")}</button
      >
      <button
        class="ribbon-btn"
        title={t("delete")}
        onclick={() => fileOp("delete")}>🗑 {t("delete")}</button
      >
      <button
        class="ribbon-btn"
        title={t("rename")}
        onclick={() => fileOp("rename")}>✏ {t("rename")}</button
      >
      <button
        class="ribbon-btn"
        title="새 폴더 (Ctrl+N)"
        onclick={() => fileOp("newFolder")}>📁 New</button
      >
    </div>
  </div>

  <div class="ribbon-sep"></div>

  <div class="ribbon-group">
    <span class="ribbon-label">Analysis</span>
    <div class="ribbon-buttons">
      <button
        class="ribbon-btn"
        title={t("scanThis")}
        onclick={() => window.__mdi_startScan?.()}>📊 {t("scan")}</button
      >
      <button class="ribbon-btn" title={t("patternRename")}>🔄 Pattern</button>
    </div>
  </div>

  <div class="ribbon-sep"></div>

  <div class="ribbon-group">
    <span class="ribbon-label">View</span>
    <div class="ribbon-buttons">
      <button class="ribbon-btn" title={t("listView")}>≡</button>
      <button class="ribbon-btn" title={t("iconView")}>⊞</button>
      <button
        class="ribbon-btn"
        title="새로고침 (F5)"
        onclick={() => fileOp("refresh")}>🔄</button
      >
    </div>
  </div>
</div>

<style>
  .ribbon {
    height: var(--ribbon-h);
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 0 8px;
    background: var(--bg-surface);
    border-bottom: 1px solid var(--border-subtle);
    flex-shrink: 0;
  }
  .ribbon-group {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 1px;
  }
  .ribbon-label {
    font-size: var(--font-size-xs);
    color: var(--text-muted);
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }
  .ribbon-buttons {
    display: flex;
    gap: 2px;
  }
  .ribbon-btn {
    font-size: var(--font-size-sm);
    padding: 3px 8px;
    background: none;
    border: 1px solid transparent;
  }
  .ribbon-btn:hover {
    background: var(--bg-hover);
    border-color: var(--border-subtle);
  }
  .ribbon-sep {
    width: 1px;
    height: 32px;
    background: var(--border-subtle);
    margin: 0 4px;
  }
</style>
