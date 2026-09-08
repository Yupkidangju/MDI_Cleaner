<!-- [v2.0.0] ContextMenu.svelte — 우클릭 컨텍스트 메뉴 -->
<script>
  import { t } from '../lib/i18n.svelte.js'
  import { focusMenuItem } from '../lib/menu-focus.js'

  let visible = $state(false)
  let x = $state(0)
  let y = $state(0)
  let items = $state([])
  let menuEl = $state(null)
  let invoker = null

  // 전역 접근: 컨텍스트 메뉴 표시
  if (typeof window !== 'undefined') {
    window.__mdi_ctxmenu = function(event, menuItems) {
      event.preventDefault()
      invoker = document.activeElement
      x = event.clientX
      y = event.clientY
      items = menuItems
      visible = true
      requestAnimationFrame(() => { if (visible && menuEl) focusMenuItem(menuEl) })
    }
  }

  function handleClick(item) {
    if (item.disabled) return
    closeMenu()
    if (item.action) item.action()
  }

  function closeMenu() {
    visible = false
    if (invoker?.isConnected) invoker.focus()
  }

  // 외부 클릭 시 닫기
  function handleWindowClick() {
    if (visible) closeMenu()
  }

  function handleMenuKeydown(event) {
    if (event.key === 'Escape') {
      event.preventDefault()
      event.stopPropagation()
      closeMenu()
    } else if (['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) {
      event.preventDefault()
      event.stopPropagation()
      focusMenuItem(menuEl, event.key, event.target)
    }
  }
</script>

<svelte:window onclick={handleWindowClick} />

{#if visible}
  <div class="ctx-menu" role="menu" tabindex="-1" aria-label={t('fileOps')} bind:this={menuEl} onkeydown={handleMenuKeydown} style="left: {x}px; top: {y}px">
    {#each items as item}
      {#if item.separator}
        <div class="ctx-sep" role="separator"></div>
      {:else}
        <button type="button" role="menuitem" class="ctx-item" disabled={item.disabled} onclick={() => handleClick(item)}>
          {#if item.icon}<span>{item.icon}</span>{/if}
          <span>{item.label}</span>
          {#if item.shortcut}<span class="ctx-shortcut">{item.shortcut}</span>{/if}
        </button>
      {/if}
    {/each}
  </div>
{/if}
