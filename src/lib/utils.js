// [v2.0.0] 유틸리티 함수 모듈
// 기존 app.js 섹션 5의 순수 함수들을 분리

/**
 * 바이트를 사람이 읽기 쉬운 형태로 변환
 * @param {number} bytes
 * @returns {string}
 */
export function formatSize(bytes) {
    if (bytes === 0) return '0 B'
    const u = ['B', 'KB', 'MB', 'GB', 'TB']
    const i = Math.floor(Math.log(bytes) / Math.log(1024))
    return (bytes / Math.pow(1024, i)).toFixed(i > 0 ? 1 : 0) + ' ' + u[i]
}

/**
 * HTML 이스케이프
 * @param {string} s
 * @returns {string}
 */
export function escHtml(s) {
    if (!s) return ''
    return String(s)
        .replace(/&/g, '&amp;')
        .replace(/</g, '&lt;')
        .replace(/>/g, '&gt;')
        .replace(/"/g, '&quot;')
        .replace(/'/g, '&#39;')
}

/**
 * 디바운스 래퍼
 * @param {function} fn
 * @param {number} ms
 * @returns {function}
 */
export function debounce(fn, ms) {
    let t
    return (...a) => { clearTimeout(t); t = setTimeout(() => fn(...a), ms) }
}

/**
 * 초를 사람이 읽기 쉬운 시간 형태로 변환
 * @param {number} sec
 * @returns {string}
 */
export function fmtTime(sec) {
    if (sec < 0 || !isFinite(sec)) return '—'
    sec = Math.round(sec)
    if (sec < 60) return sec + 's'
    const m = Math.floor(sec / 60)
    const s = sec % 60
    if (m < 60) return m + 'm ' + String(s).padStart(2, '0') + 's'
    const h = Math.floor(m / 60)
    return h + 'h ' + String(m % 60).padStart(2, '0') + 'm'
}

/**
 * 확장자 → 카테고리 매핑
 */
const EXT_MAP = {
    image: ['jpg', 'jpeg', 'png', 'gif', 'bmp', 'webp', 'svg', 'ico', 'tiff', 'tif', 'avif', 'heic', 'heif', 'raw', 'cr2', 'nef'],
    video: ['mp4', 'avi', 'mkv', 'mov', 'wmv', 'flv', 'webm', 'm4v', 'mpg', 'mpeg', '3gp', 'ts', 'vob'],
    audio: ['mp3', 'wav', 'flac', 'aac', 'ogg', 'wma', 'm4a', 'opus', 'aiff', 'alac'],
    document: ['pdf', 'doc', 'docx', 'xls', 'xlsx', 'ppt', 'pptx', 'txt', 'rtf', 'csv', 'odt', 'ods', 'hwp', 'hwpx', 'md'],
    archive: ['zip', 'rar', '7z', 'tar', 'gz', 'bz2', 'xz', 'cab', 'iso', 'dmg', 'lzma']
}

/**
 * 파일명으로 카테고리 반환
 * @param {string} name
 * @returns {string}
 */
export function getFileCategory(name) {
    const ext = (name.split('.').pop() || '').toLowerCase()
    for (const [cat, exts] of Object.entries(EXT_MAP)) {
        if (exts.includes(ext)) return cat
    }
    return 'other'
}

/**
 * 파일명에서 확장자 아이콘 반환
 * @param {string} name
 * @returns {string}
 */
export function getFileIcon(name) {
    const cat = getFileCategory(name)
    const icons = {
        image: '🖼️', video: '🎬', audio: '🎵',
        document: '📄', archive: '📦', other: '📄'
    }
    return icons[cat] || '📄'
}

/**
 * 그룹 라벨 추출: 공통 토큰 기반
 * @param {Array} files
 * @returns {string}
 */
export function getGroupLabel(files) {
    if (!files.length) return 'Unknown'
    if (files.length === 1) return files[0].name
    const tokenize = n => {
        const stem = n.lastIndexOf('.') > 0 ? n.substring(0, n.lastIndexOf('.')) : n
        return stem.split(/[^a-zA-Z0-9\u3040-\u9fff\uac00-\ud7af]+/).filter(t => t.length > 0)
    }
    const sets = files.map(f => tokenize(f.name))
    const common = sets[0].filter(tk => sets.every(s => s.some(x => x.toLowerCase() === tk.toLowerCase())))
    return common.length > 0 ? common.join(' ') : files[0].name
}
