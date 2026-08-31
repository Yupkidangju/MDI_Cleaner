<!-- [v2.0.0] ContextMenu.svelte — 우클릭 컨텍스트 메뉴 -->
<script>
  import { t } from '../lib/i18n.svelte.js'

  let visible = $state(false)
  let x = $state(0)
  let y = $state(0)
  let items = $state([])
  let menuEl = $state(null)

  // 전역 접근: 컨텍스트 메뉴 표시
  if (typeof window !== 'undefined') {
    window.__mdi_ctxmenu = function(event, menuItems) {
      event.preventDefault()
      x = event.clientX
      y = event.clientY
      items = menuItems
      visible = true
      requestAnimationFrame(() => menuEl?.querySelector('[role="menuitem"]')?.focus())
    }
  }

  function handleClick(item) {
    visible = false
    if (item.action) item.action()
  }

  // 외부 클릭 시 닫기
  function handleWindowClick() {
    if (visible) visible = false
  }

  function handleMenuKeydown(event) {
    const menuItems = [...menuEl.querySelectorAll('[role="menuitem"]')]
    const index = menuItems.indexOf(event.target)
    if (event.key === 'Escape') {
      visible = false
    } else if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault()
      const delta = event.key === 'ArrowDown' ? 1 : -1
      menuItems[(index + delta + menuItems.length) % menuItems.length]?.focus()
    }
  }
</script>

<svelte:window onclick={handleWindowClick} />

{#if visible}
  <div class="ctx-menu" role="menu" aria-label={t('fileOps')} bind:this={menuEl} onkeydown={handleMenuKeydown} style="left: {x}px; top: {y}px">
    {#each items as item}
      {#if item.separator}
        <div class="ctx-sep" role="separator"></div>
      {:else}
        <button type="button" role="menuitem" class="ctx-item" onclick={() => handleClick(item)}>
          {#if item.icon}<span>{item.icon}</span>{/if}
          <span>{item.label}</span>
          {#if item.shortcut}<span class="ctx-shortcut">{item.shortcut}</span>{/if}
        </button>
      {/if}
    {/each}
  </div>
{/if}
