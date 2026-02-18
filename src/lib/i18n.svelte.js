// [v2.0.0] 다국어(i18n) Svelte 5 Store
// 기존 app.js 섹션 1의 번역 데이터를 reactive store로 전환

// 번역 사전 — 5개 국어 (한/영/일/중번/중간)
const TR = {
    en: {
        // ── 일반 ──
        scan: 'Scan', cancel: 'Cancel', scanning: 'Scanning...',
        ready: 'Ready', close: 'Close', confirm: 'Confirm',
        settings: 'Settings', language: 'Language',
        // ── 파일 관리자 ──
        copy: 'Copy', cut: 'Cut', paste: 'Paste', delete: 'Delete',
        rename: 'Rename', newFolder: 'New Folder', properties: 'Properties',
        openInExplorer: 'Open in Explorer', copyPath: 'Copy Path',
        open: 'Open',
        // ── 뷰 ──
        listView: 'List View', iconView: 'Icon View', detailView: 'Detail View',
        // ── 스캔/그룹핑 ──
        scanThis: 'Scan this folder', patternRename: 'Pattern Rename',
        autoSelect: 'Auto Select', undo: 'Undo',
        deleteSelected: 'Delete Selected', keepSelected: 'Keep Selected',
        // ── 상태바 ──
        items: 'items', selected: 'selected', groups: 'groups',
        cacheHit: 'Cache: HIT', cacheMiss: 'Cache: MISS',
        // ── 탭 ──
        newTab: 'New Tab',
        // ── 다이얼로그 ──
        confirmTitle: 'Confirm Delete',
        confirmMsg: 'Move {n} file(s) to Recycle Bin?',
        // ── 토스트 ──
        deleteSuccess: '{n} file(s) moved to Recycle Bin',
        deleteFail: 'Failed to delete: {msg}',
        scanComplete: 'Scan complete — {n} files, {g} groups',
        scanCancelled: 'Scan cancelled',
        copied: 'Path copied to clipboard',
        undone: 'Undo: {n} file(s) restored',
        autoSelectDone: '{n} files auto-selected (keep newest)',
        selectFolder: 'Select a folder first',
        // ── 프로그레스 ──
        totalFiles: 'Total files', processed: 'Processed',
        remaining: 'Remaining', speed: 'Speed',
        elapsed: 'Elapsed', eta: 'ETA',
        filesPerSec: 'files/s', analyzing: 'Analyzing similarities...',
        groupPhaseHash: 'Finding exact duplicates...',
        groupPhaseIndex: 'Building search index...',
        groupPhaseCompare: 'Comparing files...',
        groupPhaseMerge: 'Merging groups...',
        groupPhaseFinalize: 'Finalizing results...',
        grouping: 'Grouping',
        // ── 정렬/필터 ──
        filterAll: 'All Types', sizeAll: 'All Sizes',
        sortScore: 'By Similarity', sortSavings: 'By Savings',
        sortCount: 'By File Count', sortName: 'By Name',
        // ── 파일/폴더 공통 ──
        colName: 'Name', colSize: 'Size', colDate: 'Date', colType: 'Type',
        // ── 메뉴 ──
        file: 'File', edit: 'Edit', view: 'View', tools: 'Tools', help: 'Help',
        about: 'About', shortcuts: 'Shortcut List',
    },
    ko: {
        scan: '스캔', cancel: '취소', scanning: '스캔 중...',
        ready: '준비', close: '닫기', confirm: '확인',
        settings: '설정', language: '언어',
        copy: '복사', cut: '잘라내기', paste: '붙여넣기', delete: '삭제',
        rename: '이름 변경', newFolder: '새 폴더', properties: '속성',
        openInExplorer: '탐색기에서 열기', copyPath: '경로 복사',
        open: '열기',
        listView: '목록 보기', iconView: '아이콘 보기', detailView: '상세 보기',
        scanThis: '이 폴더 스캔', patternRename: '패턴 이름변경',
        autoSelect: '자동 선택', undo: '되돌리기',
        deleteSelected: '선택 삭제', keepSelected: '선택 유지',
        items: '항목', selected: '선택됨', groups: '그룹',
        cacheHit: '캐시: HIT', cacheMiss: '캐시: MISS',
        newTab: '새 탭',
        confirmTitle: '삭제 확인',
        confirmMsg: '{n}개 파일을 휴지통으로 이동하시겠습니까?',
        deleteSuccess: '{n}개 파일이 휴지통으로 이동됨',
        deleteFail: '삭제 실패: {msg}',
        scanComplete: '스캔 완료 — {n}개 파일, {g}개 그룹',
        scanCancelled: '스캔이 취소됨',
        copied: '경로가 클립보드에 복사됨',
        undone: '되돌리기: {n}개 파일이 복원됨',
        autoSelectDone: '{n}개 파일 자동 선택됨',
        selectFolder: '먼저 폴더를 선택하세요',
        totalFiles: '전체 파일', processed: '처리됨',
        remaining: '남은 파일', speed: '속도',
        elapsed: '경과 시간', eta: '남은 시간',
        filesPerSec: '파일/초', analyzing: '유사도 분석 중...',
        groupPhaseHash: '완전 일치 파일 검색 중...', groupPhaseIndex: '검색 인덱스 구축 중...',
        groupPhaseCompare: '파일 비교 중...', groupPhaseMerge: '그룹 병합 중...',
        groupPhaseFinalize: '결과 정리 중...', grouping: '그룹핑',
        filterAll: '모든 유형', sizeAll: '모든 크기',
        sortScore: '유사도순', sortSavings: '절약량순', sortCount: '파일수순', sortName: '이름순',
        colName: '이름', colSize: '크기', colDate: '날짜', colType: '종류',
        file: '파일', edit: '편집', view: '보기', tools: '도구', help: '도움말',
        about: '정보', shortcuts: '단축키 목록',
    },
    ja: {
        scan: 'スキャン', cancel: 'キャンセル', scanning: 'スキャン中...',
        ready: '準備完了', close: '閉じる', confirm: '確認',
        settings: '設定', language: '言語',
        copy: 'コピー', cut: '切り取り', paste: '貼り付け', delete: '削除',
        rename: '名前変更', newFolder: '新規フォルダ', properties: 'プロパティ',
        openInExplorer: 'エクスプローラーで開く', copyPath: 'パスをコピー',
        open: '開く',
        listView: 'リスト表示', iconView: 'アイコン表示', detailView: '詳細表示',
        scanThis: 'このフォルダをスキャン', patternRename: 'パターンリネーム',
        autoSelect: '自動選択', undo: '元に戻す',
        deleteSelected: '選択削除', keepSelected: '選択保持',
        items: '項目', selected: '選択中', groups: 'グループ',
        cacheHit: 'キャッシュ: HIT', cacheMiss: 'キャッシュ: MISS',
        newTab: '新しいタブ',
        confirmTitle: '削除の確認',
        confirmMsg: '{n}件をごみ箱に移動しますか？',
        deleteSuccess: '{n}件がごみ箱に移動されました',
        deleteFail: '削除失敗: {msg}',
        scanComplete: 'スキャン完了 — {n}件, {g}グループ',
        scanCancelled: 'スキャンがキャンセルされました',
        copied: 'パスがコピーされました',
        undone: '元に戻す: {n}件が復元されました',
        autoSelectDone: '{n}件が自動選択されました',
        selectFolder: 'フォルダを先に選択してください',
        totalFiles: '全ファイル', processed: '処理済', remaining: '残り', speed: '速度',
        elapsed: '経過時間', eta: '残り時間', filesPerSec: 'ファイル/秒',
        analyzing: '類似度分析中...',
        groupPhaseHash: '完全一致検索中...', groupPhaseIndex: 'インデックス構築中...',
        groupPhaseCompare: 'ファイル比較中...', groupPhaseMerge: 'グループ統合中...',
        groupPhaseFinalize: '結果整理中...', grouping: 'グルーピング',
        filterAll: 'すべての種類', sizeAll: 'すべてのサイズ',
        sortScore: '類似度順', sortSavings: '節約量順', sortCount: 'ファイル数順', sortName: '名前順',
        colName: '名前', colSize: 'サイズ', colDate: '日付', colType: '種類',
        file: 'ファイル', edit: '編集', view: '表示', tools: 'ツール', help: 'ヘルプ',
        about: '情報', shortcuts: 'ショートカット一覧',
    },
    'zh-TW': {
        scan: '掃描', cancel: '取消', scanning: '掃描中...', ready: '就緒', close: '關閉', confirm: '確認',
        settings: '設定', language: '語言',
        copy: '複製', cut: '剪下', paste: '貼上', delete: '刪除',
        rename: '重新命名', newFolder: '新資料夾', properties: '屬性',
        openInExplorer: '在檔案總管中開啟', copyPath: '複製路徑', open: '開啟',
        listView: '清單檢視', iconView: '圖示檢視', detailView: '詳細檢視',
        scanThis: '掃描此資料夾', patternRename: '模式重新命名',
        autoSelect: '自動選取', undo: '復原', deleteSelected: '刪除選取', keepSelected: '保留選取',
        items: '個項目', selected: '已選', groups: '組',
        cacheHit: '快取: HIT', cacheMiss: '快取: MISS', newTab: '新分頁',
        confirmTitle: '確認刪除', confirmMsg: '將 {n} 個檔案移至資源回收筒？',
        deleteSuccess: '{n} 個檔案已移至資源回收筒', deleteFail: '刪除失敗: {msg}',
        scanComplete: '掃描完成 — {n} 個檔案, {g} 組', scanCancelled: '掃描已取消',
        copied: '路徑已複製', undone: '復原: {n} 個檔案已恢復', autoSelectDone: '{n} 個檔案已自動選取',
        selectFolder: '請先選擇資料夾',
        totalFiles: '全部檔案', processed: '已處理', remaining: '剩餘', speed: '速度',
        elapsed: '經過時間', eta: '剩餘時間', filesPerSec: '檔案/秒', analyzing: '分析相似度中...',
        groupPhaseHash: '搜尋完全相同檔案...', groupPhaseIndex: '建立索引...',
        groupPhaseCompare: '比較檔案...', groupPhaseMerge: '合併群組...',
        groupPhaseFinalize: '整理結果...', grouping: '分組',
        filterAll: '所有類型', sizeAll: '所有大小',
        sortScore: '依相似度', sortSavings: '依節省量', sortCount: '依檔案數', sortName: '依名稱',
        colName: '名稱', colSize: '大小', colDate: '日期', colType: '類型',
        file: '檔案', edit: '編輯', view: '檢視', tools: '工具', help: '說明',
        about: '關於', shortcuts: '快捷鍵清單',
    },
    'zh-CN': {
        scan: '扫描', cancel: '取消', scanning: '扫描中...', ready: '就绪', close: '关闭', confirm: '确认',
        settings: '设置', language: '语言',
        copy: '复制', cut: '剪切', paste: '粘贴', delete: '删除',
        rename: '重命名', newFolder: '新建文件夹', properties: '属性',
        openInExplorer: '在资源管理器中打开', copyPath: '复制路径', open: '打开',
        listView: '列表视图', iconView: '图标视图', detailView: '详细视图',
        scanThis: '扫描此文件夹', patternRename: '模式重命名',
        autoSelect: '自动选择', undo: '撤销', deleteSelected: '删除选中', keepSelected: '保留选中',
        items: '个项目', selected: '已选', groups: '组',
        cacheHit: '缓存: HIT', cacheMiss: '缓存: MISS', newTab: '新标签页',
        confirmTitle: '确认删除', confirmMsg: '将 {n} 个文件移至回收站？',
        deleteSuccess: '{n} 个文件已移至回收站', deleteFail: '删除失败: {msg}',
        scanComplete: '扫描完成 — {n} 个文件, {g} 组', scanCancelled: '扫描已取消',
        copied: '路径已复制', undone: '撤销: {n} 个文件已恢复', autoSelectDone: '{n} 个文件已自动选择',
        selectFolder: '请先选择文件夹',
        totalFiles: '全部文件', processed: '已处理', remaining: '剩余', speed: '速度',
        elapsed: '已用时间', eta: '剩余时间', filesPerSec: '文件/秒', analyzing: '分析相似度中...',
        groupPhaseHash: '搜索完全相同文件...', groupPhaseIndex: '构建索引...',
        groupPhaseCompare: '比较文件...', groupPhaseMerge: '合并分组...',
        groupPhaseFinalize: '整理结果...', grouping: '分组',
        filterAll: '所有类型', sizeAll: '所有大小',
        sortScore: '按相似度', sortSavings: '按节省量', sortCount: '按文件数', sortName: '按名称',
        colName: '名称', colSize: '大小', colDate: '日期', colType: '类型',
        file: '文件', edit: '编辑', view: '视图', tools: '工具', help: '帮助',
        about: '关于', shortcuts: '快捷键列表',
    }
}

// Svelte 5 reactive 상태
let currentLang = $state(localStorage.getItem('mdi-lang') || 'en')

/**
 * 번역 함수
 * @param {string} key - 번역 키
 * @param {object} vars - 변수 치환 맵
 * @returns {string}
 */
export function t(key, vars) {
    let s = TR[currentLang]?.[key] || TR.en[key] || key
    if (vars) {
        Object.entries(vars).forEach(([k, v]) => { s = s.replace(`{${k}}`, v) })
    }
    return s
}

/**
 * 현재 언어 코드 반환
 * @returns {string}
 */
export function getLang() {
    return currentLang
}

/**
 * 언어 변경
 * @param {string} code
 */
export function setLang(code) {
    currentLang = code
    localStorage.setItem('mdi-lang', code)
}

/** 사용 가능한 언어 목록 */
export const LANGUAGES = [
    { code: 'en', label: 'English' },
    { code: 'ko', label: '한국어' },
    { code: 'ja', label: '日本語' },
    { code: 'zh-TW', label: '繁體中文' },
    { code: 'zh-CN', label: '简体中文' }
]
