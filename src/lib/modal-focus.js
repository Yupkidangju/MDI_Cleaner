const FOCUSABLE = [
  "button:not([disabled])",
  "input:not([disabled])",
  "select:not([disabled])",
  "textarea:not([disabled])",
  "[href]",
  '[tabindex]:not([tabindex="-1"])',
].join(",");

/** WAI-ARIA modal dialog의 초기 focus, Tab 순환과 호출자 focus 복원을 적용한다. */
export function modalFocus(node, options = {}) {
  const previous = document.activeElement;
  const focusInitial = () => {
    const preferred = options.initialFocusSelector
      ? node.querySelector(options.initialFocusSelector)
      : null;
    (preferred || node.querySelector(FOCUSABLE) || node).focus();
  };
  requestAnimationFrame(focusInitial);

  function onKeydown(event) {
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      options.onEscape?.();
      return;
    }
    if (event.key !== "Tab") return;
    const items = [...node.querySelectorAll(FOCUSABLE)];
    if (!items.length) {
      event.preventDefault();
      node.focus();
      return;
    }
    const first = items[0];
    const last = items[items.length - 1];
    if (event.shiftKey && document.activeElement === first) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && document.activeElement === last) {
      event.preventDefault();
      first.focus();
    }
  }

  node.addEventListener("keydown", onKeydown);
  return {
    update(next) {
      options = next || {};
    },
    destroy() {
      node.removeEventListener("keydown", onKeydown);
      if (previous?.isConnected) previous.focus();
    },
  };
}
