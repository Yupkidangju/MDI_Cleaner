// [v2.0.0] 전역 Window 확장 타입 선언
// MDI Cleaner에서 전역 window 객체에 추가하는 커스텀 프로퍼티 타입 정의
// 이 선언이 없으면 TypeScript/JSDoc 타입 검사에서 경고 발생

/**
 * @typedef {Object} MdiFileOps
 * @property {() => void} copy - 선택된 파일 복사 (클립보드)
 * @property {() => void} cut - 선택된 파일 잘라내기 (클립보드)
 * @property {() => void} paste - 클립보드에서 붙여넣기
 * @property {() => void} delete - 선택된 파일 삭제 (확인 다이얼로그)
 * @property {() => void} rename - 선택된 파일 이름변경 (인라인)
 * @property {() => void} newFolder - 새 폴더 생성
 * @property {() => void} refresh - 파일 목록 새로고침
 * @property {() => {paths: string[], mode: string}} getClipboard - 클립보드 상태
 * @property {() => number} getSelectedCount - 선택된 항목 수
 */

// 전역 Window 타입 확장
// @ts-ignore
window.__mdi_toast = window.__mdi_toast || undefined;
// @ts-ignore
window.__mdi_fileOps = window.__mdi_fileOps || undefined;
// @ts-ignore
window.__mdi_ctxmenu = window.__mdi_ctxmenu || undefined;
// @ts-ignore
window.__mdi_clipboard = window.__mdi_clipboard || { paths: [], mode: '' };
