<!-- [v2.0.0] MenuBar.svelte — 상단 메뉴바 -->
<script>
  import { t } from '../lib/i18n.svelte.js'
</script>

<div class="menubar">
  <div class="menu-items">
    <button class="menu-btn">{t('file')}</button>
    <button class="menu-btn">{t('edit')}</button>
    <button class="menu-btn">{t('view')}</button>
    <button class="menu-btn">{t('tools')}</button>
    <button class="menu-btn">{t('help')}</button>
  </div>
  <div class="menu-right">
    <span class="app-title">MDI Cleaner</span>
  </div>
</div>

<style>
  .menubar {
    height: var(--menu-h);
    display: flex;
    align-items: center;
    justify-content: space-between;
    background: var(--bg-surface);
    border-bottom: 1px solid var(--border-subtle);
    padding: 0 8px;
    flex-shrink: 0;
  }
  .menu-items {
    display: flex;
    gap: 0;
  }
  .menu-btn {
    background: none;
    border: none;
    color: var(--text-primary);
    padding: 2px 10px;
    font-size: var(--font-size);
    border-radius: 0;
    cursor: pointer;
  }
  .menu-btn:hover {
    background: var(--bg-hover);
  }
  .menu-right {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .app-title {
    font-size: var(--font-size-sm);
    color: var(--text-muted);
  }
</style>
