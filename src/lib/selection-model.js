export function updateSelection({
  ids,
  selected,
  index,
  anchor = -1,
  ctrlKey = false,
  shiftKey = false,
}) {
  const itemIds = Array.isArray(ids) ? ids : [];
  if (index < 0 || index >= itemIds.length) {
    return { selected: new Set(selected || []), anchor };
  }
  if (shiftKey && anchor >= 0 && anchor < itemIds.length) {
    const start = Math.min(anchor, index);
    const end = Math.max(anchor, index);
    return { selected: new Set(itemIds.slice(start, end + 1)), anchor };
  }
  if (ctrlKey) {
    const next = new Set(selected || []);
    const id = itemIds[index];
    if (next.has(id)) next.delete(id);
    else next.add(id);
    return { selected: next, anchor: index };
  }
  return { selected: new Set([itemIds[index]]), anchor: index };
}
