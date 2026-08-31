<!-- [v2.0.0] StatusBar.svelte — 하단 글로벌 상태바 -->
<script>
  import { t } from '../lib/i18n.svelte.js'

  let { activeTab, activePane } = $props()

  let leftLabel = $derived(activeTab?.leftPath || '—')
  let rightLabel = $derived(activeTab?.rightPath || '—')
</script>

<div class="status-bar">
  <span class="status-item">📊 {t('ready')}</span>
  <span class="status-sep">│</span>
  <span class="status-item">{t('cacheHit')}</span>
  <span class="status-sep">│</span>
  <span class="status-item">{t('leftPane')}: {leftLabel}</span>
  <span class="status-sep">│</span>
  <span class="status-item">{t('rightPane')}: {rightLabel}</span>
  <span class="status-active">{activePane === 'left' ? `◀ ${t('leftPane')}` : `${t('rightPane')} ▶`}</span>
</div>

<style>
  .status-bar {
    height: var(--status-h);
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0 10px;
    background: var(--bg-surface);
    border-top: 1px solid var(--border-subtle);
    font-size: var(--font-size-xs);
    color: var(--text-muted);
    flex-shrink: 0;
    overflow: hidden;
  }
  .status-sep { color: var(--border-subtle); }
  .status-item {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 300px;
  }
  .status-active {
    margin-left: auto;
    color: var(--accent);
    font-weight: 500;
  }
</style>
