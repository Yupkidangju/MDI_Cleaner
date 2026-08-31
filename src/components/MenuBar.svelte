<!-- [v2.0.0] MenuBar.svelte — 상단 메뉴바 -->
<script>
  import { getLang, LANGUAGES, setLang, t } from '../lib/i18n.svelte.js'
</script>

<div class="menubar">
  <div class="menu-items">
    <button class="menu-btn" disabled title={t('menuUnavailable')}>{t('file')}</button>
    <button class="menu-btn" disabled title={t('menuUnavailable')}>{t('edit')}</button>
    <button class="menu-btn" disabled title={t('menuUnavailable')}>{t('view')}</button>
    <button class="menu-btn" disabled title={t('menuUnavailable')}>{t('tools')}</button>
    <button class="menu-btn" disabled title={t('menuUnavailable')}>{t('help')}</button>
  </div>
  <div class="menu-right">
    <label class="language-picker">
      <span>{t('language')}</span>
      <select
        aria-label={t('language')}
        value={getLang()}
        onchange={(event) => setLang(event.currentTarget.value)}
      >
        {#each LANGUAGES as language}
          <option value={language.code}>{language.label}</option>
        {/each}
      </select>
    </label>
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
  .menu-btn:disabled {
    color: var(--text-muted);
    cursor: not-allowed;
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
  .language-picker {
    display: flex;
    align-items: center;
    gap: 4px;
    color: var(--text-muted);
    font-size: var(--font-size-xs);
  }
  .language-picker select {
    min-width: 92px;
    padding: 1px 4px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-elevated);
    color: var(--text-primary);
    font-size: var(--font-size-xs);
  }
</style>
