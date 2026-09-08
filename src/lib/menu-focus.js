export function focusMenuItem(menu, key = 'Home', current = null) {
  const items = [...menu.querySelectorAll('[role="menuitem"]')].filter(item => !item.disabled);
  if (!items.length) { menu.focus(); return; }
  const index = items.indexOf(current);
  const next = key === 'Home' ? 0 : key === 'End' ? items.length - 1
    : index < 0 ? (key === 'ArrowUp' ? items.length - 1 : 0)
      : (index + (key === 'ArrowUp' ? -1 : 1) + items.length) % items.length;
  items[next].focus();
}
