// [v2.0.0] 전역 Window 확장 타입 선언
// MDI Cleaner에서 전역 window 객체에 추가하는 커스텀 프로퍼티 타입 정의
// 이 선언이 없으면 TypeScript/JSDoc 타입 검사에서 경고 발생

// 전역 Window 타입 확장
// @ts-ignore
window.__mdi_toast = window.__mdi_toast || undefined;
// @ts-ignore
// @ts-ignore
window.__mdi_ctxmenu = window.__mdi_ctxmenu || undefined;
// @ts-ignore
window.__mdi_clipboard = window.__mdi_clipboard || { paths: [], mode: '' };
