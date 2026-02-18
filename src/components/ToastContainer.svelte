<!-- [v2.0.0] ToastContainer.svelte — 토스트 알림 관리 -->
<script>
  // 토스트 스택은 전역에서 관리
  // 이 컴포넌트는 toast-store에서 상태를 가져와 렌더링
  let toasts = $state([])

  // 전역 접근을 위해 window에 등록
  if (typeof window !== 'undefined') {
    window.__mdi_toast = function(msg, type = 'info', duration = 3000) {
      const id = Date.now() + Math.random()
      toasts = [...toasts, { id, msg, type }]
      setTimeout(() => {
        toasts = toasts.map(t => t.id === id ? { ...t, removing: true } : t)
        setTimeout(() => { toasts = toasts.filter(t => t.id !== id) }, 200)
      }, duration)
    }
  }

  function dismiss(id) {
    toasts = toasts.map(t => t.id === id ? { ...t, removing: true } : t)
    setTimeout(() => { toasts = toasts.filter(t => t.id !== id) }, 200)
  }
</script>

<div class="toast-container">
  {#each toasts as toast}
    <div class="toast {toast.type}" class:removing={toast.removing}>
      <span>{toast.msg}</span>
      <button class="toast-close" onclick={() => dismiss(toast.id)}>×</button>
    </div>
  {/each}
</div>
