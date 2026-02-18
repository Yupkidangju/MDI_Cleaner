// [v2.0.0] Tauri 브릿지 모듈 — invoke/listen 래퍼
// Tauri v2 글로벌 API 또는 @tauri-apps/api 패키지를 통해 접근

/**
 * Tauri invoke 래퍼 — 백엔드 Rust 커맨드 호출
 * @param {string} name - 커맨드 이름
 * @param {object} args - 인수 객체
 * @returns {Promise<any>}
 */
export async function cmd(name, args) {
    try {
        const w = window.__TAURI__
        if (w) {
            const invoke = w.core?.invoke || w.invoke
            if (invoke) return await invoke(name, args || {})
        }
        console.warn('[Tauri] API 사용 불가:', name)
        return null
    } catch (e) {
        throw e
    }
}

/**
 * Tauri 이벤트 리스너 래퍼
 * @param {string} event - 이벤트 이름
 * @param {function} callback - 콜백 함수
 * @returns {Promise<function>} 언리슨 함수
 */
export async function listen(event, callback) {
    try {
        const w = window.__TAURI__
        if (w) {
            const listenFn = w.event?.listen || w.listen
            if (listenFn) return await listenFn(event, callback)
        }
    } catch (e) {
        console.warn('[Tauri] listen 불가:', event)
    }
    return () => { }
}
