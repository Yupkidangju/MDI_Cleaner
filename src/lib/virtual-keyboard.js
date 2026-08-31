/**
 * 전체 데이터의 논리 인덱스를 기준으로 가상 목록 키보드 이동 위치를 계산한다.
 */
export function nextVirtualIndex({ currentIndex, key, itemCount, columnCount = 1 }) {
  if (itemCount <= 0) return -1;
  if (key === "Home") return 0;
  if (key === "End") return itemCount - 1;
  const columns = Math.max(1, Math.floor(columnCount));
  const delta = {
    ArrowLeft: -1,
    ArrowRight: 1,
    ArrowUp: -columns,
    ArrowDown: columns,
  }[key];
  if (!delta) return Math.max(0, Math.min(itemCount - 1, currentIndex));
  return Math.max(0, Math.min(itemCount - 1, currentIndex + delta));
}

/**
 * 지정 논리 인덱스의 행이 현재 뷰포트에 완전히 보이도록 최소 scrollTop을 반환한다.
 */
export function scrollTopForVirtualIndex({
  index,
  rowHeight,
  columnCount = 1,
  viewportHeight,
  scrollTop,
}) {
  if (index < 0 || rowHeight <= 0 || viewportHeight <= 0) return Math.max(0, scrollTop);
  const columns = Math.max(1, Math.floor(columnCount));
  const row = Math.floor(index / columns);
  const rowStart = row * rowHeight;
  const rowEnd = rowStart + rowHeight;
  if (rowStart < scrollTop) return rowStart;
  if (rowEnd > scrollTop + viewportHeight) return Math.max(0, rowEnd - viewportHeight);
  return Math.max(0, scrollTop);
}
