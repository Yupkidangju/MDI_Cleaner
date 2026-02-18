<!-- [v2.0.0] Ribbon.svelte — 리본 툴바 -->
<script>
  import { t } from '../lib/i18n.svelte.js'

  let { activePane, activeTab } = $props()
</script>

<div class="ribbon">
  <div class="ribbon-group">
    <span class="ribbon-label">File Ops</span>
    <div class="ribbon-buttons">
      <button class="ribbon-btn" title={t('copy')}>📋 {t('copy')}</button>
      <button class="ribbon-btn" title={t('cut')}>✂ {t('cut')}</button>
      <button class="ribbon-btn" title={t('paste')}>📋 {t('paste')}</button>
      <button class="ribbon-btn" title={t('delete')}>🗑 {t('delete')}</button>
      <button class="ribbon-btn" title={t('rename')}>✏ {t('rename')}</button>
    </div>
  </div>

  <div class="ribbon-sep"></div>

  <div class="ribbon-group">
    <span class="ribbon-label">Analysis</span>
    <div class="ribbon-buttons">
      <button class="ribbon-btn" title={t('scanThis')}>📊 {t('scan')}</button>
      <button class="ribbon-btn" title={t('patternRename')}>🔄 Pattern</button>
    </div>
  </div>

  <div class="ribbon-sep"></div>

  <div class="ribbon-group">
    <span class="ribbon-label">View</span>
    <div class="ribbon-buttons">
      <button class="ribbon-btn" title={t('listView')}>≡</button>
      <button class="ribbon-btn" title={t('iconView')}>⊞</button>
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
