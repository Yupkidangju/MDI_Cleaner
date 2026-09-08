// [v2.1.0-alpha.7] Tauri 브릿지 모듈 — 전역 API 노출 없이 모듈 API만 사용한다.
import { invoke } from "@tauri-apps/api/core";
import { listen as tauriListen } from "@tauri-apps/api/event";
import { localizeBackendError } from "./i18n.svelte.js";
import { paneJobRegistry } from "./pane-job-registry.js";

const TERMINAL_JOB_COMMANDS = new Set(["copy_files", "move_files", "compress_files", "extract_zip"]);
const isCancellation = (value) => /CANCELLED|CANCELED|사용자에 의해 취소/i.test(String(value || ""));

/**
 * Tauri invoke 래퍼 — 백엔드 Rust 커맨드 호출
 * @param {string} name - 커맨드 이름
 * @param {object} args - 인수 객체
 * @returns {Promise<any>}
 */
export async function cmd(name, args) {
    if (typeof window !== "undefined" && !window.__TAURI_INTERNALS__) {
        // 일반 브라우저 검증에서는 운영체제 루트 조회만 읽기 전용 빈 상태로 강등한다.
        if (name === "get_system_paths") return []
        throw new Error(`TAURI_IPC_UNAVAILABLE: ${name}`)
    }
    try {
        const result = await invoke(name, args || {})
        if (TERMINAL_JOB_COMMANDS.has(name) && args?.jobId) {
            const terminal = {
                cancelled: Boolean(result?.cancelled) || (result?.errors || []).some(isCancellation),
                errors: result?.errors || [],
                partial: result?.partial || 0,
                result,
            }
            if (terminal.cancelled) paneJobRegistry.finishCancelled(args.jobId, terminal)
            else if (terminal.errors.length) paneJobRegistry.finishFailed(args.jobId, terminal)
            else paneJobRegistry.finishSuccess(args.jobId, terminal)
        }
        if (Array.isArray(result?.errors)) result.errors = result.errors.map(localizeBackendError)
        return result
    } catch (e) {
        const error = localizeBackendError(e)
        if (TERMINAL_JOB_COMMANDS.has(name) && args?.jobId) {
            if (isCancellation(error)) paneJobRegistry.finishCancelled(args.jobId, { errors: [String(error)] })
            else paneJobRegistry.finishFailed(args.jobId, { errors: [String(error)] })
        }
        throw error
    }
}

/**
 * Tauri 이벤트 리스너 래퍼
 * @param {string} event - 이벤트 이름
 * @param {function} callback - 콜백 함수
 * @returns {Promise<function>} 언리슨 함수
 */
export async function listen(event, callback) {
    if (typeof window !== "undefined" && !window.__TAURI_INTERNALS__) return () => { }
    try {
        return await tauriListen(event, callback)
    } catch (e) {
        console.warn('[Tauri] 이벤트 리스너 등록 실패:', event)
    }
    return () => { }
}
