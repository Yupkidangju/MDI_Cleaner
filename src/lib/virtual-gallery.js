/**
 * 아이콘 보기에서 현재 뷰포트에 필요한 항목 범위만 계산한다.
 * 전체 항목 수와 무관하게 반환 범위는 뷰포트 행과 overscan에 비례한다.
 */
export function computeVirtualGalleryWindow({
    itemCount,
    columnCount,
    rowHeight,
    viewportHeight,
    scrollTop,
    overscanRows,
}) {
    const columns = Math.max(1, Math.floor(columnCount));
    const totalRows = Math.ceil(Math.max(0, itemCount) / columns);
    const startRow = Math.max(0, Math.floor(Math.max(0, scrollTop) / rowHeight) - overscanRows);
    const visibleRows = Math.ceil(Math.max(0, viewportHeight) / rowHeight) + overscanRows * 2;
    const endRow = Math.min(totalRows, startRow + visibleRows);
    return {
        totalRows,
        startRow,
        endRow,
        startIndex: startRow * columns,
        endIndex: Math.min(itemCount, endRow * columns),
        topSpacer: startRow * rowHeight,
        bottomSpacer: Math.max(0, (totalRows - endRow) * rowHeight),
    };
}
