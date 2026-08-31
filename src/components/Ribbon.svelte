<!-- [v2.1.0-alpha.4] Ribbon.svelte — 리본 툴바 (파일 작업 + Phase 4A 보기 설정 연동) -->
<script>
  import { t } from "../lib/i18n.svelte.js";
  import { commandRouter } from "../lib/command-router.js";

  let { activePane, activeTab, onUpdatePaneViewSettings = () => {} } = $props();

  // [v2.0.0] 활성 패널의 파일 작업 API 호출 헬퍼
  // 리본 클릭 시 활성 패널이 없거나 ops가 미등록이면 안전하게 무시
  function fileOp(action) {
    try {
      if (!commandRouter.execute(action)) {
        window.__mdi_toast?.(t("paneFirst"), "warn", 2000);
        return;
      }
    } catch (e) {
      window.__mdi_toast?.(`⚠️ ${t("operationFailed", { msg: e })}`, "error", 3000);
    }
  }

  function settingsKey(side = activePane) {
    return side === "left" ? "leftViewSettings" : "rightViewSettings";
  }

  // [v2.1.0-alpha.4] 현재 활성 탭·패널의 보기 설정을 계산한다.
  // 설정이 아직 없는 기존 탭도 안전하게 기본값을 사용한다.
  let currentViewSettings = $derived(
    activeTab?.[settingsKey()] || {
      mode: "details",
      showHidden: false,
      showExtensions: true,
      showItemCheckboxes: false,
    },
  );

  function updateView(patch) {
    if (!activeTab?.id) {
      window.__mdi_toast?.(t("activeTabMissing"), "warn", 2000);
      return;
    }
    onUpdatePaneViewSettings(activeTab.id, activePane, patch);
  }
</script>

<div class="ribbon">
  <div class="ribbon-group">
    <span class="ribbon-label">{t("fileOps")}</span>
    <div class="ribbon-buttons">
      <button id="mdi-ribbon-copy" class="ribbon-btn" title={t("copy")} onclick={() => fileOp("copy")}>📋 {t("copy")}</button>
      <button class="ribbon-btn" title={t("cut")} onclick={() => fileOp("cut")}>✂ {t("cut")}</button>
      <button id="mdi-ribbon-paste" class="ribbon-btn" title={t("paste")} onclick={() => fileOp("paste")}>📋 {t("paste")}</button>
      <button class="ribbon-btn" title={t("delete")} onclick={() => fileOp("delete")}>🗑 {t("delete")}</button>
      <button class="ribbon-btn" title={t("rename")} onclick={() => fileOp("rename")}>✏ {t("rename")}</button>
      <button class="ribbon-btn" title={`${t("newFolder")} (Ctrl+Shift+N)`} onclick={() => fileOp("newFolder")}>📁 {t("newShort")}</button>
    </div>
  </div>

  <div class="ribbon-sep"></div>

  <div class="ribbon-group">
    <span class="ribbon-label">{t("analysis")}</span>
    <div class="ribbon-buttons">
      <button class="ribbon-btn" title={t("scanThis")} onclick={() => window.__mdi_startScan?.()}>📊 {t("scan")}</button>
      <button class="ribbon-btn" title={t("patternUnavailable")} disabled>🔄 {t("patternRename")}</button>
    </div>
  </div>

  <div class="ribbon-sep"></div>

  <div class="ribbon-group">
    <span class="ribbon-label">{t("viewGroup")}</span>
    <div class="ribbon-buttons">
      <button
        id="mdi-view-icons"
        class="ribbon-btn"
        class:active={currentViewSettings.mode === "details"}
        title={t("detailView")}
        aria-label={t("detailView")}
        aria-pressed={currentViewSettings.mode === "details"}
        onclick={() => updateView({ mode: "details" })}>☷</button
      >
      <button
        class="ribbon-btn"
        class:active={currentViewSettings.mode === "list"}
        title={t("listView")}
        aria-label={t("listView")}
        aria-pressed={currentViewSettings.mode === "list"}
        onclick={() => updateView({ mode: "list" })}>≡</button
      >
      <button
        class="ribbon-btn"
        class:active={currentViewSettings.mode === "icons"}
        title={t("iconView")}
        aria-label={t("iconView")}
        aria-pressed={currentViewSettings.mode === "icons"}
        onclick={() => updateView({ mode: "icons" })}>⊞</button
      >
      <button
        class="ribbon-btn"
        class:active={currentViewSettings.showHidden}
        aria-pressed={currentViewSettings.showHidden}
        title={t("showHiddenTitle")}
        onclick={() => updateView({ showHidden: !currentViewSettings.showHidden })}>{t("showHidden")}</button
      >
      <button
        class="ribbon-btn"
        class:active={currentViewSettings.showExtensions}
        aria-pressed={currentViewSettings.showExtensions}
        title={t("showExtensionsTitle")}
        onclick={() => updateView({ showExtensions: !currentViewSettings.showExtensions })}>{t("showExtensions")}</button
      >
      <button
        class="ribbon-btn"
        class:active={currentViewSettings.showItemCheckboxes}
        title={t("itemCheckboxes")}
        aria-label={t("itemCheckboxes")}
        aria-pressed={currentViewSettings.showItemCheckboxes}
        onclick={() => updateView({ showItemCheckboxes: !currentViewSettings.showItemCheckboxes })}>☑</button
      >
      <button
        class="ribbon-btn"
        class:active={currentViewSettings.showPreview}
        title={t("togglePreview")}
        aria-label={t("togglePreview")}
        aria-pressed={currentViewSettings.showPreview}
        onclick={() => updateView({ showPreview: !currentViewSettings.showPreview })}>🔍</button
      >
      <button
        class="ribbon-btn"
        title={`${t("refresh")} (F5)`}
        aria-label={t("refresh")}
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
  .ribbon-btn.active {
    color: var(--text-bright);
    background: var(--bg-active);
    border-color: var(--accent);
  }
  .ribbon-sep {
    width: 1px;
    height: 32px;
    background: var(--border-subtle);
    margin: 0 4px;
  }
</style>
