<!-- [v2.0.0] ContextMenu.svelte — 우클릭 컨텍스트 메뉴 -->
<script>
  import { t } from '../lib/i18n.svelte.js'

  let visible = $state(false)
  let x = $state(0)
  let y = $state(0)
  let items = $state([])

  // 전역 접근: 컨텍스트 메뉴 표시
  if (typeof window !== 'undefined') {
    window.__mdi_ctxmenu = function(event, menuItems) {
      event.preventDefault()
      x = event.clientX
      y = event.clientY
      items = menuItems
      visible = true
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
</script>

<svelte:window onclick={handleWindowClick} />

{#if visible}
  <div class="ctx-menu" style="left: {x}px; top: {y}px">
    {#each items as item}
      {#if item.separator}
        <div class="ctx-sep"></div>
      {:else}
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div class="ctx-item" onclick={() => handleClick(item)}>
          {#if item.icon}<span>{item.icon}</span>{/if}
          <span>{item.label}</span>
          {#if item.shortcut}<span class="ctx-shortcut">{item.shortcut}</span>{/if}
        </div>
      {/if}
    {/each}
  </div>
{/if}
