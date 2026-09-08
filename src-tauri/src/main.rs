// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod engine;

use engine::identity::{
    identities_match, object_identity_matches, path_digest, read_file_identity,
    read_path_metadata_identity, FileIdentity,
};
use engine::scanner::{
    is_scan_cancelled, is_scan_cancelled_for, reset_scan_cancel, reset_scan_cancel_for,
    scan_path_with_grouping_progress_for, set_scan_cancelled, set_scan_cancelled_for,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::{Condvar, LazyLock, Mutex};
use tauri::{Emitter, Listener, Window};
use tauri_plugin_dialog::DialogExt;
use zip::ZipArchive;

#[derive(Serialize, Clone)]
struct ScanProgress {
    #[serde(rename = "scanId")]
    scan_id: String,
    #[serde(rename = "tabId")]
    tab_id: String,
    side: String,
    processed: usize,
    total: usize,
    percent: u8,
}

// [v1.0.0] 그룹핑 진행률 이벤트 페이로드
#[derive(Serialize, Clone)]
struct GroupingProgress {
    #[serde(rename = "scanId")]
    scan_id: String,
    #[serde(rename = "tabId")]
    tab_id: String,
    side: String,
    processed: usize,
    total: usize,
    percent: u8,
    phase: String,
}

#[derive(Serialize, Clone)]
struct SystemPath {
    label: String,
    path: String,
    source: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ValidatePathResult {
    path: String,
    exists: bool,
    is_dir: bool,
    is_file: bool,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct SearchCriteria {
    search_id: Option<String>,
    tab_id: Option<String>,
    side: Option<String>,
    root_path: String,
    query: String,
    #[serde(default)]
    include_subfolders: bool,
    #[serde(default)]
    match_case: bool,
    #[serde(default = "default_search_item_kind")]
    item_kind: String,
    #[serde(default = "default_search_max_results")]
    max_results: usize,
    #[serde(default)]
    show_hidden: bool,
}

fn default_search_item_kind() -> String {
    "all".to_string()
}

fn default_search_max_results() -> usize {
    500
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct SearchResultEntry {
    name: String,
    path: String,
    is_dir: bool,
    size: u64,
    date: String,
    parent_path: String,
    relative_path: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct SearchProgress {
    search_id: String,
    tab_id: String,
    side: String,
    processed: usize,
    matched: usize,
    current_path: String,
    done: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SearchResponse {
    results: Vec<SearchResultEntry>,
    complete: bool,
    warnings: Vec<String>,
}

static CANCELLED_SEARCH_IDS: LazyLock<Mutex<HashSet<String>>> =
    LazyLock::new(|| Mutex::new(HashSet::new()));
// 값은 취소 여부이며, 활성/취소 상태를 한 잠금에서 갱신해 완료와 취소의 TOCTOU를 막는다.
static ARCHIVE_JOB_STATES: LazyLock<Mutex<HashMap<String, bool>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static PROPERTIES_JOB_STATES: LazyLock<Mutex<HashMap<String, bool>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
// OS picker에서 사용자가 선택한 루트만 프로세스 수명 동안 보존한다.
#[derive(Clone)]
struct SessionGrant {
    root: PathBuf,
    identity: FileIdentity,
}

static EXTERNAL_ROOT_GRANTS: LazyLock<Mutex<Vec<SessionGrant>>> =
    LazyLock::new(|| Mutex::new(Vec::new()));

fn normalize_search_id(search_id: &Option<String>) -> String {
    search_id
        .clone()
        .filter(|id| !id.trim().is_empty())
        .unwrap_or_else(|| "__default__".to_string())
}

fn reset_search_cancel(search_id: &Option<String>) {
    let key = normalize_search_id(search_id);
    if let Ok(mut cancelled) = CANCELLED_SEARCH_IDS.lock() {
        cancelled.remove(&key);
    }
}

fn clear_search_cancel(search_id: &Option<String>) {
    reset_search_cancel(search_id);
}

fn is_search_cancelled(search_id: &Option<String>) -> bool {
    let key = normalize_search_id(search_id);
    CANCELLED_SEARCH_IDS
        .lock()
        .map(|cancelled| cancelled.contains(&key))
        .unwrap_or(false)
}

#[tauri::command]
fn cancel_search(search_id: Option<String>) {
    let key = normalize_search_id(&search_id);
    if let Ok(mut cancelled) = CANCELLED_SEARCH_IDS.lock() {
        cancelled.insert(key);
    }
}

fn is_archive_cancelled(job_id: &str) -> bool {
    ARCHIVE_JOB_STATES
        .lock()
        .map(|jobs| jobs.get(job_id).copied().unwrap_or(true))
        .unwrap_or(true)
}

fn begin_archive_job(job_id: &str) -> Result<(), String> {
    let mut jobs = ARCHIVE_JOB_STATES
        .lock()
        .map_err(|_| "압축 작업 상태 잠금 실패".to_string())?;
    if jobs.contains_key(job_id) {
        return Err("같은 작업 ID의 압축 작업이 이미 실행 중입니다".to_string());
    }
    if jobs.len() >= 8 {
        return Err("ARCHIVE_JOB_LIMIT_REACHED".to_string());
    }
    jobs.insert(job_id.to_string(), false);
    Ok(())
}

fn finish_archive_job(job_id: &str) {
    if let Ok(mut jobs) = ARCHIVE_JOB_STATES.lock() {
        jobs.remove(job_id);
    }
}

#[tauri::command]
fn cancel_archive_job(job_id: String) -> Result<(), String> {
    if job_id.trim().is_empty() {
        return Err("작업 ID가 비어 있습니다".to_string());
    }
    #[cfg(debug_assertions)]
    if std::env::var("MDI_E2E_CANCEL_FAILURE").is_ok_and(|value| value == "1" || value == job_id) {
        return Err("INJECTED_CANCEL_FAILURE".to_string());
    }
    let mut jobs = ARCHIVE_JOB_STATES
        .lock()
        .map_err(|_| "압축 작업 상태 잠금 실패".to_string())?;
    let cancelled = jobs
        .get_mut(&job_id)
        .ok_or_else(|| "실행 중인 압축 작업을 찾을 수 없습니다".to_string())?;
    *cancelled = true;
    Ok(())
}

fn search_name_matches(name: &str, query: &str, match_case: bool) -> bool {
    if match_case {
        name.contains(query)
    } else {
        name.to_lowercase().contains(&query.to_lowercase())
    }
}

fn make_search_result(
    entry_path: &Path,
    meta: &std::fs::Metadata,
    root: &Path,
) -> SearchResultEntry {
    let name = entry_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| entry_path.to_string_lossy().to_string());
    let is_dir = meta.is_dir();
    let size = if is_dir { 0 } else { meta.len() };
    let date = meta
        .modified()
        .ok()
        .map(|t| {
            let dt: chrono::DateTime<chrono::Local> = t.into();
            dt.format("%Y-%m-%d %H:%M").to_string()
        })
        .unwrap_or_default();
    let parent_path = entry_path
        .parent()
        .map(path_for_webview)
        .unwrap_or_default();
    let relative_path = entry_path
        .strip_prefix(root)
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| entry_path.to_string_lossy().to_string());

    SearchResultEntry {
        name,
        path: path_for_webview(entry_path),
        is_dir,
        size,
        date,
        parent_path,
        relative_path,
    }
}

struct SearchWalkState {
    results: Vec<SearchResultEntry>,
    processed: usize,
    last_emit: std::time::Instant,
    complete: bool,
    warnings: Vec<String>,
}

fn search_walk(
    window: &Window,
    criteria: &SearchCriteria,
    root: &Path,
    dir: &Path,
    state: &mut SearchWalkState,
) -> Result<(), String> {
    if is_search_cancelled(&criteria.search_id)
        || state.results.len() >= criteria.max_results.max(1)
    {
        return Ok(());
    }

    let entries = match std::fs::read_dir(to_long_path(dir)) {
        Ok(entries) => entries,
        Err(error) => {
            state.complete = false;
            state
                .warnings
                .push(format_fs_error(&error, &dir.to_string_lossy()));
            return Ok(());
        }
    };

    for entry in entries {
        if is_search_cancelled(&criteria.search_id)
            || state.results.len() >= criteria.max_results.max(1)
        {
            break;
        }

        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                state.complete = false;
                state
                    .warnings
                    .push(format!("SEARCH_ENTRY_READ_FAILED: {}", error));
                continue;
            }
        };
        let entry_path = dir.join(entry.file_name());
        let link_metadata = match std::fs::symlink_metadata(to_long_path(&entry_path)) {
            Ok(metadata) => metadata,
            Err(error) => {
                state.complete = false;
                state
                    .warnings
                    .push(format_fs_error(&error, &entry_path.to_string_lossy()));
                continue;
            }
        };
        if metadata_is_symlink_or_reparse(&link_metadata) {
            state.complete = false;
            state.warnings.push(format!(
                "SEARCH_LINK_SKIPPED: {}",
                entry_path.to_string_lossy()
            ));
            continue;
        }
        let meta = link_metadata;
        let name = entry.file_name().to_string_lossy().to_string();
        if !criteria.show_hidden && is_hidden_entry(&name, &meta) {
            continue;
        }

        state.processed += 1;
        let is_dir = meta.is_dir();
        let kind_match = match criteria.item_kind.as_str() {
            // [v2.1.0-alpha.7] 프런트엔드 계약의 단수값과 이전 복수값을 함께 수용한다.
            "file" | "files" => !is_dir,
            "folder" | "folders" => is_dir,
            _ => true,
        };
        if kind_match && search_name_matches(&name, &criteria.query, criteria.match_case) {
            state
                .results
                .push(make_search_result(&entry_path, &meta, root));
        }

        if state.last_emit.elapsed() >= std::time::Duration::from_millis(150) {
            let _ = window.emit(
                "search-progress",
                SearchProgress {
                    search_id: criteria.search_id.clone().unwrap_or_default(),
                    tab_id: criteria.tab_id.clone().unwrap_or_default(),
                    side: criteria.side.clone().unwrap_or_default(),
                    processed: state.processed,
                    matched: state.results.len(),
                    current_path: path_for_webview(&entry_path),
                    done: false,
                },
            );
            state.last_emit = std::time::Instant::now();
        }

        if criteria.include_subfolders && is_dir && is_safe_recursive_directory(&entry_path) {
            search_walk(window, criteria, root, &entry_path, state)?;
        }
    }

    if state.results.len() >= criteria.max_results.max(1) {
        state.complete = false;
        if !state
            .warnings
            .iter()
            .any(|warning| warning == "SEARCH_RESULT_LIMIT")
        {
            state.warnings.push("SEARCH_RESULT_LIMIT".to_string());
        }
    }

    Ok(())
}

#[tauri::command]
async fn search_files(window: Window, criteria: SearchCriteria) -> Result<SearchResponse, String> {
    // [v2.1.0-alpha.6] Phase 4C 고급 검색
    // 검색은 읽기 전용이며, 결과는 호출한 탭/패널의 결과 탭에서만 소비한다.
    let root = validate_ipc_path(&criteria.root_path, true)?;
    if !root.is_dir() {
        return Err("검색 루트가 디렉토리가 아닙니다".to_string());
    }
    if criteria.query.trim().is_empty() {
        return Ok(SearchResponse {
            results: Vec::new(),
            complete: true,
            warnings: Vec::new(),
        });
    }

    // 시작 전에 도착한 취소를 지우지 않는다. 검색 ID는 요청마다 새로 발급한다.
    let cleanup_search_id = criteria.search_id.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        let mut state = SearchWalkState {
            results: Vec::new(),
            processed: 0,
            last_emit: std::time::Instant::now(),
            complete: true,
            warnings: Vec::new(),
        };
        search_walk(&window, &criteria, &root, &root, &mut state)?;

        state.results.sort_by(|a, b| {
            b.is_dir
                .cmp(&a.is_dir)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });

        let _ = window.emit(
            "search-progress",
            SearchProgress {
                search_id: criteria.search_id.clone().unwrap_or_default(),
                tab_id: criteria.tab_id.clone().unwrap_or_default(),
                side: criteria.side.clone().unwrap_or_default(),
                processed: state.processed,
                matched: state.results.len(),
                current_path: criteria.root_path.clone(),
                done: true,
            },
        );

        Ok(SearchResponse {
            results: state.results,
            complete: state.complete,
            warnings: state.warnings,
        })
    })
    .await
    .map_err(|e| format!("비동기 검색 작업 대기 오류: {}", e));
    clear_search_cancel(&cleanup_search_id);
    result?
}

// [v0.2.0] ZIP 파일 내부 파일 정보
#[derive(Serialize, Clone)]
struct ZipEntryInfo {
    name: String,
    size: u64,
    compressed_size: u64,
    modified: Option<String>,
    is_dir: bool,
}

// [v0.2.0] ZIP 파일 전체 정보
#[derive(Serialize, Clone)]
struct ZipInfo {
    entries: Vec<ZipEntryInfo>,
    total_files: usize,
    total_dirs: usize,
    total_size: u64,
    compressed_size: u64,
}

#[tauri::command]
fn validate_path(path: String) -> Result<ValidatePathResult, String> {
    // [v2.1.0-alpha.5] Phase 4B Breadcrumb/Quick access 경로 검증
    // 프런트엔드가 존재하지 않는 경로나 파일 경로를 폴더 탐색 대상으로 확정하지 않도록 한다.
    let p = validate_ipc_path(&path, false)?;
    match std::fs::metadata(&p) {
        Ok(meta) => Ok(ValidatePathResult {
            path: path_for_webview(&p),
            exists: true,
            is_dir: meta.is_dir(),
            is_file: meta.is_file(),
        }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(ValidatePathResult {
            path,
            exists: false,
            is_dir: false,
            is_file: false,
        }),
        Err(e) => Err(format_fs_error(&e, &path)),
    }
}

fn system_path(label: String, path: &Path, source: &str) -> SystemPath {
    SystemPath {
        label,
        path: path_for_webview(path),
        source: source.to_string(),
    }
}

fn webview_standard_roots() -> Vec<PathBuf> {
    [
        dirs::desktop_dir(),
        dirs::document_dir(),
        dirs::download_dir(),
    ]
    .into_iter()
    .flatten()
    .filter_map(|path| path.canonicalize().ok())
    .fold(Vec::new(), |mut roots, root| {
        if !roots.contains(&root) {
            roots.push(root);
        }
        roots
    })
}

fn session_grants_snapshot() -> Vec<PathBuf> {
    let Ok(grants) = EXTERNAL_ROOT_GRANTS.lock() else {
        return Vec::new();
    };
    grants
        .iter()
        .filter(|grant| {
            read_path_metadata_identity(&grant.root)
                .map(|current| object_identity_matches(&grant.identity, &current))
                .unwrap_or(false)
        })
        .map(|grant| grant.root.clone())
        .collect()
}

fn register_external_root(canonical: PathBuf) -> Result<PathBuf, String> {
    ensure_no_symlink_or_reparse_component(&canonical)?;
    if !canonical.is_dir() {
        return Err("GRANT_ROOT_NOT_SAFE_DIRECTORY".to_string());
    }
    let identity = read_path_metadata_identity(&canonical)
        .map_err(|error| format!("GRANT_ROOT_IDENTITY_FAILED: {}", error))?;
    if identity.volume_id.is_empty() || identity.file_id.is_empty() {
        return Err("GRANT_ROOT_IDENTITY_UNAVAILABLE".to_string());
    }
    recover_archive_staging(&canonical)?;
    let mut grants = EXTERNAL_ROOT_GRANTS
        .lock()
        .map_err(|_| "GRANT_STATE_LOCK_FAILED".to_string())?;
    if let Some(grant) = grants.iter_mut().find(|grant| grant.root == canonical) {
        grant.identity = identity;
    } else {
        grants.push(SessionGrant {
            root: canonical.clone(),
            identity,
        });
    }
    Ok(canonical)
}

fn revoke_external_root_canonical(canonical: &Path) -> Result<(), String> {
    let mut grants = EXTERNAL_ROOT_GRANTS
        .lock()
        .map_err(|_| "GRANT_STATE_LOCK_FAILED".to_string())?;
    let original_len = grants.len();
    grants.retain(|grant| grant.root != canonical);
    if grants.len() == original_len {
        return Err("SESSION_GRANT_NOT_FOUND".to_string());
    }
    Ok(())
}

fn grant_label(path: &Path) -> String {
    path.file_name()
        .filter(|name| !name.is_empty())
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| path_for_webview(path))
}

#[tauri::command]
async fn grant_external_root(app: tauri::AppHandle) -> Result<Option<SystemPath>, String> {
    let selected = tauri::async_runtime::spawn_blocking(move || {
        let dialog = app.dialog().file().set_title("MDI Cleaner");
        #[cfg(debug_assertions)]
        let dialog = match std::env::var_os("MDI_E2E_PICKER_DEFAULT")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute() && path.is_dir())
        {
            Some(path) => dialog.set_directory(path),
            None => dialog,
        };
        dialog.blocking_pick_folder()
    })
    .await
    .map_err(|error| format!("FOLDER_PICKER_FAILED: {}", error))?;
    let Some(selected) = selected else {
        return Ok(None);
    };
    let path = selected
        .into_path()
        .map_err(|error| format!("FOLDER_PICKER_PATH_INVALID: {}", error))?;
    let canonical = path
        .canonicalize()
        .map_err(|error| format_fs_error(&error, &path.to_string_lossy()))?;
    let canonical = register_external_root(canonical)?;
    Ok(Some(system_path(
        grant_label(&canonical),
        &canonical,
        "session",
    )))
}

#[tauri::command]
fn revoke_external_root(path: String) -> Result<(), String> {
    let trimmed = path.trim();
    if trimmed.is_empty() || trimmed.contains('\0') {
        return Err("SESSION_GRANT_PATH_INVALID".to_string());
    }
    let candidate = PathBuf::from(trimmed);
    if !candidate.is_absolute() {
        return Err("SESSION_GRANT_PATH_INVALID".to_string());
    }
    let canonical = candidate
        .canonicalize()
        .map_err(|error| format_fs_error(&error, trimmed))?;
    revoke_external_root_canonical(&canonical)
}

#[tauri::command]
fn get_system_paths() -> Vec<SystemPath> {
    let mut paths = Vec::new();
    for (label, root) in [
        ("Desktop", dirs::desktop_dir()),
        ("Documents", dirs::document_dir()),
        ("Downloads", dirs::download_dir()),
    ] {
        if let Some(root) = root.and_then(|path| path.canonicalize().ok()) {
            paths.push(system_path(label.to_string(), &root, "standard"));
        }
    }
    for root in session_grants_snapshot() {
        paths.push(system_path(grant_label(&root), &root, "session"));
    }
    #[cfg(debug_assertions)]
    if let Some(workspace) = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|path| path.canonicalize().ok())
    {
        paths.push(system_path(
            "Development Workspace".to_string(),
            &workspace,
            "debug",
        ));
    }
    paths
}

// [v0.2.0] 스캔 시작 전 취소 플래그 초기화
#[tauri::command]
fn prepare_scan(scan_id: Option<String>) {
    if let Some(id) = scan_id.as_deref().filter(|id| !id.is_empty()) {
        reset_scan_cancel_for(id);
    } else {
        reset_scan_cancel();
    }
}

// [v0.2.0] 스캔 취소 명령
#[tauri::command]
fn cancel_scan(scan_id: Option<String>) {
    if let Some(id) = scan_id.as_deref().filter(|id| !id.is_empty()) {
        set_scan_cancelled_for(id);
    } else {
        set_scan_cancelled();
    }
}

// [v1.0.0] 스캔 + 그룹핑 통합 커맨드
// Stage 1: "scan-progress" 이벤트 (파일 해싱)
// Stage 2: "scan-grouping" 이벤트 (유사도 분석)
fn scan_path_sync(
    window: Window,
    path: String,
    scan_id: Option<String>,
    tab_id: Option<String>,
    side: Option<String>,
) -> Result<engine::model::ScanResult, String> {
    // Phase 3A: scanId가 전달되면 세션 단위 취소를 사용하고, 비어 있으면 기존 전역 취소 경로를 유지합니다.
    let scan_id = scan_id.unwrap_or_default();
    let tab_id = tab_id.unwrap_or_default();
    let side = side.unwrap_or_default();

    let path = validate_ipc_path(&path, true)?;
    let mut last_scan_pct = 0u8;
    let win_group = window.clone();
    let progress_scan_id = scan_id.clone();
    let progress_tab_id = tab_id.clone();
    let progress_side = side.clone();
    let grouping_scan_id = scan_id.clone();
    let grouping_tab_id = tab_id.clone();
    let grouping_side = side.clone();

    let result = scan_path_with_grouping_progress_for(
        &path,
        &scan_id,
        // Stage 1 콜백: 파일 해싱 진행률
        |processed, total| {
            if (!progress_scan_id.is_empty() && is_scan_cancelled_for(&progress_scan_id))
                || (progress_scan_id.is_empty() && is_scan_cancelled())
            {
                return;
            }
            let percent = (processed * 100).checked_div(total).unwrap_or(0).min(100) as u8;
            if total == 0 || percent != last_scan_pct {
                last_scan_pct = percent;
                let _ = window.emit(
                    "scan-progress",
                    ScanProgress {
                        scan_id: progress_scan_id.clone(),
                        tab_id: progress_tab_id.clone(),
                        side: progress_side.clone(),
                        processed,
                        total,
                        percent,
                    },
                );
            }
        },
        // Stage 2 콜백: 그룹핑 진행률
        move |processed, total, phase| {
            if (!grouping_scan_id.is_empty() && is_scan_cancelled_for(&grouping_scan_id))
                || (grouping_scan_id.is_empty() && is_scan_cancelled())
            {
                return;
            }
            let percent = (processed * 100).checked_div(total).unwrap_or(100).min(100) as u8;
            let _ = win_group.emit(
                "scan-grouping",
                GroupingProgress {
                    scan_id: grouping_scan_id.clone(),
                    tab_id: grouping_tab_id.clone(),
                    side: grouping_side.clone(),
                    processed,
                    total,
                    percent,
                    phase: phase.to_string(),
                },
            );
        },
    );

    if (!scan_id.is_empty() && is_scan_cancelled_for(&scan_id))
        || (scan_id.is_empty() && is_scan_cancelled())
    {
        return Err("Scan cancelled".to_string());
    }

    result.map(|mut result| {
        result.scan_id = if scan_id.is_empty() {
            None
        } else {
            Some(scan_id)
        };
        result.tab_id = if tab_id.is_empty() {
            None
        } else {
            Some(tab_id)
        };
        result.side = if side.is_empty() { None } else { Some(side) };
        for file in &mut result.files {
            file.path = path_for_webview(Path::new(&file.path));
        }
        result
    })
}

#[tauri::command]
async fn scan_path(
    window: Window,
    path: String,
    scan_id: Option<String>,
    tab_id: Option<String>,
    side: Option<String>,
) -> Result<engine::model::ScanResult, String> {
    let cleanup_scan_id = scan_id.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        scan_path_sync(window, path, scan_id, tab_id, side)
    })
    .await
    .map_err(|e| format!("비동기 스캔 작업 대기 오류: {}", e));
    if let Some(scan_id) = cleanup_scan_id.as_deref().filter(|id| !id.is_empty()) {
        reset_scan_cancel_for(scan_id);
    }
    result?
}

// [v1.0.0] 탐색기에서 폴더 열기
fn shell_execute_succeeded(value: isize) -> bool {
    value > 32
}

#[cfg(windows)]
fn shell_execute_path(path: &Path, verb: &str) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    let mut operation: Vec<u16> = std::ffi::OsStr::new(verb).encode_wide().collect();
    operation.push(0);
    let display_path = path_for_webview(path);
    let mut target: Vec<u16> = std::ffi::OsStr::new(&display_path).encode_wide().collect();
    target.push(0);
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            operation.as_ptr(),
            target.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    } as isize;
    if shell_execute_succeeded(result) {
        Ok(())
    } else {
        Err(format!("WINDOWS_SHELL_EXECUTE_FAILED: {}", result))
    }
}

#[cfg(not(windows))]
fn shell_execute_path(_path: &Path, _verb: &str) -> Result<(), String> {
    Err("SHELL_EXECUTE_UNSUPPORTED_PLATFORM".to_string())
}

#[tauri::command]
fn open_item(path: String) -> Result<(), String> {
    let item = validate_ipc_path(&path, true)?;
    shell_execute_path(&item, "open")
}

#[tauri::command]
fn open_in_explorer(path: String) -> Result<(), String> {
    let p = validate_ipc_path(&path, true)?;
    let folder = if p.is_file() {
        p.parent()
            .ok_or_else(|| "SHELL_PARENT_MISSING".to_string())?
    } else {
        &p
    };
    shell_execute_path(folder, "explore")
}

fn run_cli(args: &[String]) -> i32 {
    if args.len() < 2 {
        eprintln!("Usage: mdi-backend <path>");
        return 1;
    }
    let path = PathBuf::from(&args[1]);
    match engine::scanner::scan_path(&path) {
        Ok(result) => {
            let json = serde_json::to_string_pretty(&result).unwrap_or_else(|_| "{}".to_string());
            println!("{json}");
            0
        }
        Err(err) => {
            eprintln!("Scan failed: {err}");
            1
        }
    }
}

#[tauri::command]
fn get_sub_directories(path: String) -> Result<Vec<SystemPath>, String> {
    // [v0.1.1] 특정 경로의 하위 디렉토리 목록을 가져오는 기능 추가
    let p = validate_ipc_path(&path, true)?;
    if !p.is_dir() {
        return Err("Not a directory".to_string());
    }

    let mut dirs = Vec::new();
    let entries =
        std::fs::read_dir(to_long_path(&p)).map_err(|error| format_fs_error(&error, &path))?;
    for entry in entries {
        let entry = entry.map_err(|error| format!("DIRECTORY_ENTRY_READ_FAILED: {}", error))?;
        let child_path = p.join(entry.file_name());
        let metadata = std::fs::symlink_metadata(to_long_path(&child_path))
            .map_err(|error| format_fs_error(&error, &child_path.to_string_lossy()))?;
        if metadata_is_symlink_or_reparse(&metadata) {
            continue;
        }
        if metadata.is_dir() {
            let label = child_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("Unknown")
                .to_string();
            dirs.push(SystemPath {
                label,
                path: path_for_webview(&child_path),
                source: "child".to_string(),
            });
        }
    }
    // 이름순 정렬
    dirs.sort_by_key(|entry| entry.label.to_lowercase());
    Ok(dirs)
}

// [v2.0.0] 디렉토리 내용 목록 — 파일 관리자용
// 파일과 폴더 모두 반환하며 메타데이터(크기, 날짜, 디렉토리 여부) 포함
#[derive(Serialize, Clone)]
struct DirEntry {
    name: String,
    path: String,
    #[serde(rename = "isDir")]
    is_dir: bool,
    size: u64,
    date: String,
    #[serde(rename = "modifiedNanos")]
    modified_nanos: String,
}

#[derive(Deserialize, Clone, Default)]
struct ListDirectoryOptions {
    #[serde(rename = "showHidden", default)]
    show_hidden: bool,
}

// [v2.1.0-alpha.4] Phase 4A 숨김 항목 판별
// Windows에서는 FILE_ATTRIBUTE_HIDDEN을 우선 사용하고, Unix 계열/도트 파일 호환을 위해
// 점(.)으로 시작하는 이름도 숨김 항목으로 취급한다. 표시 여부는 호출 옵션으로만 결정된다.
fn is_hidden_entry(name: &str, meta: &std::fs::Metadata) -> bool {
    if name.starts_with('.') {
        return true;
    }

    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
        meta.file_attributes() & FILE_ATTRIBUTE_HIDDEN != 0
    }

    #[cfg(not(windows))]
    {
        false
    }
}

fn list_directory_sync(
    path: String,
    options: Option<ListDirectoryOptions>,
) -> Result<Vec<DirEntry>, String> {
    let p = validate_ipc_path(&path, true)?;
    if !p.is_dir() {
        return Err("지정된 경로가 디렉토리가 아닙니다".to_string());
    }

    let opts = options.unwrap_or_default();
    let mut entries = Vec::new();
    let read_dir = std::fs::read_dir(&p).map_err(|e| format!("디렉토리 읽기 실패: {}", e))?;

    for entry in read_dir {
        let entry = entry.map_err(|error| format!("DIRECTORY_ENTRY_READ_FAILED: {}", error))?;
        let entry_path = p.join(entry.file_name());
        let meta = std::fs::symlink_metadata(to_long_path(&entry_path))
            .map_err(|error| format_fs_error(&error, &entry_path.to_string_lossy()))?;
        if metadata_is_symlink_or_reparse(&meta) {
            continue;
        }

        // [v2.0.0] Unicode 파일명 완벽 지원 — to_string_lossy()로 한/중/일 문자열 보존
        let name = entry.file_name().to_string_lossy().to_string();

        if !opts.show_hidden && is_hidden_entry(&name, &meta) {
            continue;
        }

        let is_dir = meta.is_dir();
        let size = if is_dir { 0 } else { meta.len() };

        // 수정일 포맷팅
        let modified = meta.modified().ok();
        let date = modified
            .map(|t| {
                let dt: chrono::DateTime<chrono::Local> = t.into();
                dt.format("%Y-%m-%d %H:%M").to_string()
            })
            .unwrap_or_default();
        let modified_nanos = modified
            .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|duration| duration.as_nanos().to_string())
            .unwrap_or_default();

        entries.push(DirEntry {
            name,
            path: path_for_webview(&entry_path),
            is_dir,
            size,
            date,
            modified_nanos,
        });
    }

    // 디렉토리 먼저, 그 다음 이름순 정렬
    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    Ok(entries)
}

#[tauri::command]
async fn list_directory(
    path: String,
    options: Option<ListDirectoryOptions>,
) -> Result<Vec<DirEntry>, String> {
    tauri::async_runtime::spawn_blocking(move || list_directory_sync(path, options))
        .await
        .map_err(|e| format!("비동기 디렉터리 조회 작업 대기 오류: {}", e))?
}

// ════════════════════════════════════════════════════════════════════════
// [v2.0.0] 파일 관리자 — 핵심 파일 작업 커맨드
// ════════════════════════════════════════════════════════════════════════
//
// 안전 원칙:
//   1. 모든 경로는 Windows Long Path (\\?\) 프리픽스로 260자 제한 우회
//   2. Unicode(OsString/PathBuf)로 한/중/일 파일명 완벽 지원
//   3. PermissionDenied 에러 시 "관리자 권한 필요" 명시적 안내
//   4. 대상 파일 존재 시 자동 넘버링 (file (2).txt 등)
//   5. 파괴적 작업(삭제)은 trash 크레이트 휴지통 이동 유지
// ════════════════════════════════════════════════════════════════════════

// Windows Long Path 프리픽스 적용 — 260자 초과 경로 지원
fn to_long_path(p: &std::path::Path) -> PathBuf {
    engine::identity::to_io_path(p)
}

// canonicalize가 Windows에서 돌려주는 장치 네임스페이스 표기는 IPC 입력으로 다시 받을 수 없다.
// 보안 판정에는 canonical 경로를 유지하되 WebView 계약에는 일반 DOS/UNC 표기로 되돌린다.
fn path_for_webview(path: &Path) -> String {
    let value = path.to_string_lossy();
    if let Some(unc) = value.strip_prefix(r"\\?\UNC\") {
        return format!(r"\\{}", unc);
    }
    value.strip_prefix(r"\\?\").unwrap_or(&value).to_string()
}

// IPC에서 받은 경로가 로컬 파일시스템의 절대 경로인지 확인한다.
// 장치 네임스페이스는 일반 파일 관리자 경계를 우회할 수 있으므로 외부 입력으로 허용하지 않는다.
fn validate_ipc_path(path: &str, must_exist: bool) -> Result<PathBuf, String> {
    let trimmed = path.trim();
    if trimmed.is_empty() || trimmed.contains('\0') {
        return Err("경로가 비어 있거나 NUL 문자를 포함합니다".to_string());
    }
    let normalized_prefix = trimmed.replace('/', "\\").to_ascii_lowercase();
    if normalized_prefix.starts_with(r"\\.\") || normalized_prefix.starts_with(r"\\?\") {
        return Err("Windows 장치 네임스페이스 경로는 허용되지 않습니다".to_string());
    }
    let candidate = PathBuf::from(trimmed);
    if !candidate.is_absolute() {
        return Err("절대 경로만 허용됩니다".to_string());
    }
    ensure_no_symlink_or_reparse_component(&candidate)?;
    if candidate.exists() {
        let canonical = candidate
            .canonicalize()
            .map_err(|e| format_fs_error(&e, trimmed))?;
        ensure_webview_session_scope(&canonical)?;
        Ok(canonical)
    } else if must_exist {
        Err(format!("PATH_NOT_FOUND: {}", trimmed))
    } else {
        let parent = candidate
            .parent()
            .ok_or_else(|| "PATH_PARENT_MISSING".to_string())?
            .canonicalize()
            .map_err(|error| format_fs_error(&error, trimmed))?;
        ensure_webview_session_scope(&parent)?;
        Ok(candidate)
    }
}

fn webview_allowed_roots() -> Vec<PathBuf> {
    let roots = webview_standard_roots();
    let roots: Vec<PathBuf> = roots.into_iter().chain(session_grants_snapshot()).collect();
    #[cfg(debug_assertions)]
    {
        let mut debug_roots = roots;
        if let Some(workspace) = Path::new(env!("CARGO_MANIFEST_DIR")).parent() {
            if let Ok(canonical) = workspace.canonicalize() {
                debug_roots.push(canonical);
            }
        }
        debug_roots
    }
    #[cfg(not(debug_assertions))]
    {
        roots
    }
}

fn ensure_webview_session_scope(path: &Path) -> Result<(), String> {
    let base_roots = {
        #[cfg(debug_assertions)]
        {
            let mut roots = webview_standard_roots();
            if let Some(workspace) = Path::new(env!("CARGO_MANIFEST_DIR")).parent() {
                if let Ok(canonical) = workspace.canonicalize() {
                    roots.push(canonical);
                }
            }
            roots
        }
        #[cfg(not(debug_assertions))]
        {
            webview_standard_roots()
        }
    };
    if base_roots
        .iter()
        .any(|root| path_is_within_root(path, root))
    {
        return Ok(());
    }

    let grants = EXTERNAL_ROOT_GRANTS
        .lock()
        .map_err(|_| "GRANT_STATE_LOCK_FAILED".to_string())?;
    let mut valid_match = false;
    let mut identity_changed = false;
    for grant in grants.iter() {
        let current = read_path_metadata_identity(&grant.root);
        let valid = current
            .as_ref()
            .is_ok_and(|current| object_identity_matches(&grant.identity, current));
        if path_is_within_root(path, &grant.root) {
            if valid {
                valid_match = true;
            } else {
                identity_changed = true;
            }
        }
    }
    if valid_match {
        Ok(())
    } else if identity_changed {
        Err("SESSION_GRANT_IDENTITY_CHANGED".to_string())
    } else {
        Err("PATH_OUTSIDE_SESSION_SCOPE".to_string())
    }
}

fn is_protected_root(path: &Path) -> bool {
    webview_allowed_roots().iter().any(|root| root == path)
}

fn path_is_within_root(path: &Path, root: &Path) -> bool {
    #[cfg(windows)]
    {
        let candidate = path.to_string_lossy().trim_end_matches('\\').to_lowercase();
        let root = root.to_string_lossy().trim_end_matches('\\').to_lowercase();
        candidate == root || candidate.starts_with(&format!("{}\\", root))
    }
    #[cfg(not(windows))]
    {
        path.starts_with(root)
    }
}

fn metadata_is_symlink_or_reparse(metadata: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        is_symlink_or_reparse_flags(
            metadata.file_type().is_symlink(),
            metadata.file_attributes(),
        )
    }
    #[cfg(not(windows))]
    {
        is_symlink_or_reparse_flags(metadata.file_type().is_symlink(), 0)
    }
}

fn is_symlink_or_reparse_flags(is_symlink: bool, file_attributes: u32) -> bool {
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    is_symlink || file_attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

fn ensure_no_symlink_or_reparse_component(path: &Path) -> Result<(), String> {
    for component in path.ancestors() {
        match std::fs::symlink_metadata(to_long_path(component)) {
            Ok(metadata) if metadata_is_symlink_or_reparse(&metadata) => {
                return Err(format!(
                    "PATH_LINK_FORBIDDEN: {}",
                    component.to_string_lossy()
                ));
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(format!(
                    "PATH_METADATA_UNAVAILABLE: {} ({})",
                    component.to_string_lossy(),
                    error
                ));
            }
        }
    }
    Ok(())
}

// 재귀 작업은 symlink와 Windows reparse point를 따라가지 않는다.
// junction 순환이 상위 디렉터리로 되돌아가는 경우의 무한 재귀를 경계에서 차단한다.
fn is_safe_recursive_directory(path: &Path) -> bool {
    let metadata = match std::fs::symlink_metadata(to_long_path(path)) {
        Ok(metadata) => metadata,
        Err(_) => return false,
    };
    if !metadata.is_dir() || metadata_is_symlink_or_reparse(&metadata) {
        return false;
    }
    true
}

// 에러 메시지를 한국어로 변환 — 권한 오류 특별 처리
fn format_fs_error(e: &std::io::Error, path: &str) -> String {
    match e.kind() {
        std::io::ErrorKind::PermissionDenied => {
            format!("🔒 접근 권한 없음 (관리자 권한 필요): {}", path)
        }
        std::io::ErrorKind::NotFound => {
            format!("❌ 파일/폴더를 찾을 수 없음: {}", path)
        }
        std::io::ErrorKind::AlreadyExists => {
            format!("⚠️ 이미 존재하는 파일/폴더: {}", path)
        }
        _ => format!("⚠️ 파일 작업 실패 ({}): {}", e, path),
    }
}

// 충돌 시 자동 넘버링: file.txt → file (2).txt → file (3).txt ...
fn resolve_conflict(dest: &std::path::Path) -> PathBuf {
    if !dest.exists() {
        return dest.to_path_buf();
    }

    let stem = dest.file_stem().and_then(|s| s.to_str()).unwrap_or("file");
    let ext = dest.extension().and_then(|e| e.to_str());
    let parent = dest.parent().unwrap_or(dest);

    let mut counter = 2u32;
    loop {
        let new_name = match ext {
            Some(e) => format!("{} ({}).{}", stem, counter, e),
            None => format!("{} ({})", stem, counter),
        };
        let candidate = parent.join(&new_name);
        if !candidate.exists() {
            return candidate;
        }
        counter += 1;
        // 안전장치: 무한 루프 방지
        if counter > 9999 {
            return candidate;
        }
    }
}

// copy/move 작업 ID별 취소 상태
use std::sync::atomic::{AtomicU64, Ordering};
static FILE_OP_JOB_STATES: LazyLock<Mutex<HashMap<String, bool>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static STAGING_SEQUENCE: AtomicU64 = AtomicU64::new(1);
static CONFLICT_SEQUENCE: AtomicU64 = AtomicU64::new(1);

fn begin_file_op_job(job_id: &str) -> Result<(), String> {
    if job_id.trim().is_empty() {
        return Err("FILE_OP_JOB_ID_REQUIRED".to_string());
    }
    let mut jobs = FILE_OP_JOB_STATES
        .lock()
        .map_err(|_| "FILE_OP_STATE_LOCK_FAILED".to_string())?;
    if jobs.contains_key(job_id) {
        return Err("FILE_OP_JOB_DUPLICATE".to_string());
    }
    if jobs.len() >= 8 {
        return Err("FILE_OP_JOB_LIMIT_REACHED".to_string());
    }
    jobs.insert(job_id.to_string(), false);
    Ok(())
}

fn cancel_file_op_for(job_id: &str) -> Result<(), String> {
    let mut jobs = FILE_OP_JOB_STATES
        .lock()
        .map_err(|_| "FILE_OP_STATE_LOCK_FAILED".to_string())?;
    let cancelled = jobs
        .get_mut(job_id)
        .ok_or_else(|| "FILE_OP_JOB_NOT_FOUND".to_string())?;
    *cancelled = true;
    Ok(())
}

fn is_file_op_cancelled_for(job_id: &str) -> bool {
    FILE_OP_JOB_STATES
        .lock()
        .map(|jobs| jobs.get(job_id).copied().unwrap_or(true))
        .unwrap_or(true)
}

fn finish_file_op_job(job_id: &str) {
    if let Ok(mut jobs) = FILE_OP_JOB_STATES.lock() {
        jobs.remove(job_id);
    }
}

// [v2.1.0-alpha.7] 원본 디렉터리 내부를 대상으로 하는 재귀 파일 작업을 차단한다.
// 대상 경로는 작업 전에 존재하는 부모 디렉터리 기준으로 정규화하므로, 자기 복사로
// 생성될 수 있는 무한 하위 트리와 이동 fallback의 원본 손상 가능성을 막는다.
fn is_same_or_descendant_path(source: &std::path::Path, target: &std::path::Path) -> bool {
    let source = source
        .canonicalize()
        .unwrap_or_else(|_| source.to_path_buf());
    let target = target
        .canonicalize()
        .unwrap_or_else(|_| target.to_path_buf());
    source == target || target.starts_with(&source)
}

// [v2.0.0] 파일 작업 취소 커맨드 — async로 선언하여 copy/move와 동일 런타임 처리
#[tauri::command]
async fn cancel_file_op(job_id: String) -> Result<(), String> {
    #[cfg(debug_assertions)]
    if std::env::var("MDI_E2E_CANCEL_FAILURE").is_ok_and(|value| value == "1" || value == job_id) {
        return Err("INJECTED_CANCEL_FAILURE".to_string());
    }
    let result = cancel_file_op_for(&job_id);
    #[cfg(debug_assertions)]
    if result.is_ok() {
        if let Some(delay_ms) = std::env::var("MDI_E2E_CANCEL_ACK_DELAY_MS")
            .ok()
            .and_then(|value| value.parse::<u64>().ok())
        {
            // 실제 취소 플래그를 먼저 기록한 뒤 ack만 지연해 close queue의 await 경쟁 창을 재현한다.
            tauri::async_runtime::spawn_blocking(move || {
                std::thread::sleep(std::time::Duration::from_millis(delay_ms.min(5_000)));
            })
            .await
            .map_err(|error| format!("E2E_CANCEL_DELAY_FAILED: {error}"))?;
        }
    }
    result
}

// ─── 전체 바이트 사전 계산 (빠른 stat 패스) ─────────────────────────
// 디렉토리 재귀 순회하여 총 바이트 합산 — 진행률(%) 계산에 필요
fn count_total_bytes_for(paths: &[PathBuf], job_id: &str) -> Result<u64, String> {
    let mut total = 0u64;
    for path in paths {
        total = total
            .checked_add(count_dir_bytes_for(path, job_id)?)
            .ok_or_else(|| "FILE_OP_SIZE_OVERFLOW".to_string())?;
    }
    Ok(total)
}

// 디렉토리 내 전체 파일 바이트 합산 (재귀)
fn count_dir_bytes_for(path: &std::path::Path, job_id: &str) -> Result<u64, String> {
    if is_file_op_cancelled_for(job_id) {
        return Err("FILE_OP_CANCELLED".to_string());
    }
    let metadata = std::fs::symlink_metadata(to_long_path(path))
        .map_err(|error| format_fs_error(&error, &path.to_string_lossy()))?;
    if metadata_is_symlink_or_reparse(&metadata) {
        return Err("FILE_OP_LINK_FORBIDDEN".to_string());
    }
    if metadata.is_file() {
        return Ok(metadata.len());
    }
    if !metadata.is_dir() {
        return Ok(0);
    }
    let mut total = 0u64;
    for entry in std::fs::read_dir(to_long_path(path))
        .map_err(|error| format_fs_error(&error, &path.to_string_lossy()))?
    {
        let entry = entry.map_err(|error| format!("FILE_OP_ENTRY_READ_FAILED: {}", error))?;
        total = total
            .checked_add(count_dir_bytes_for(&entry.path(), job_id)?)
            .ok_or_else(|| "FILE_OP_SIZE_OVERFLOW".to_string())?;
    }
    Ok(total)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ArchiveInputSummary {
    entries: usize,
    total_bytes: u64,
}

fn enumerate_archive_inputs<F, G>(
    sources: &[PathBuf],
    limits: ArchiveLimits,
    mut is_cancelled: F,
    mut on_progress: G,
) -> Result<ArchiveInputSummary, String>
where
    F: FnMut() -> bool,
    G: FnMut(usize, u64, &Path),
{
    fn visit<F, G>(
        path: &Path,
        limits: ArchiveLimits,
        summary: &mut ArchiveInputSummary,
        is_cancelled: &mut F,
        on_progress: &mut G,
    ) -> Result<(), String>
    where
        F: FnMut() -> bool,
        G: FnMut(usize, u64, &Path),
    {
        if is_cancelled() {
            return Err("ARCHIVE_CANCELLED".to_string());
        }
        let metadata = std::fs::symlink_metadata(to_long_path(path))
            .map_err(|error| format_fs_error(&error, &path.to_string_lossy()))?;
        if metadata_is_symlink_or_reparse(&metadata) {
            return Err(format!(
                "ARCHIVE_LINK_FORBIDDEN: {}",
                path.to_string_lossy()
            ));
        }
        summary.entries = summary
            .entries
            .checked_add(1)
            .ok_or_else(|| "ARCHIVE_RESOURCE_LIMIT: 항목 수 오버플로".to_string())?;
        if summary.entries > limits.max_entries {
            return Err("ARCHIVE_RESOURCE_LIMIT: 항목 수 한도를 초과합니다".to_string());
        }
        if metadata.is_file() {
            if metadata.len() > limits.max_entry_bytes {
                return Err("ARCHIVE_RESOURCE_LIMIT: 단일 입력 크기 한도를 초과합니다".to_string());
            }
            summary.total_bytes = summary
                .total_bytes
                .checked_add(metadata.len())
                .ok_or_else(|| "ARCHIVE_RESOURCE_LIMIT: 총 입력 크기 오버플로".to_string())?;
            if summary.total_bytes > limits.max_total_bytes {
                return Err("ARCHIVE_RESOURCE_LIMIT: 총 입력 크기 한도를 초과합니다".to_string());
            }
        }
        on_progress(summary.entries, summary.total_bytes, path);
        if metadata.is_dir() {
            for child in std::fs::read_dir(to_long_path(path))
                .map_err(|error| format_fs_error(&error, &path.to_string_lossy()))?
            {
                let child =
                    child.map_err(|error| format!("압축 입력 항목 읽기 실패: {}", error))?;
                visit(&child.path(), limits, summary, is_cancelled, on_progress)?;
            }
        }
        Ok(())
    }

    let mut summary = ArchiveInputSummary {
        entries: 0,
        total_bytes: 0,
    };
    for source in sources {
        visit(
            source,
            limits,
            &mut summary,
            &mut is_cancelled,
            &mut on_progress,
        )?;
    }
    Ok(summary)
}

// ─── 청크 단위 파일 복사 (64KB) — 취소 + 진행 이벤트 지원 ──────────
// std::fs::copy 대신 직접 read/write → 64KB마다 취소 확인 + 바이트 카운터 갱신
fn staging_path_for(target: &Path, label: &str) -> Result<PathBuf, String> {
    let parent = target
        .parent()
        .ok_or_else(|| "대상 경로의 부모를 확인할 수 없습니다".to_string())?;
    let name = target
        .file_name()
        .ok_or_else(|| "대상 파일 이름을 확인할 수 없습니다".to_string())?
        .to_string_lossy();
    let sequence = STAGING_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    Ok(parent.join(format!(
        ".{}.mdi-tmp-{}-{}-{}",
        name,
        label,
        std::process::id(),
        sequence
    )))
}

#[cfg(windows)]
fn rename_no_replace(source: &Path, target: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::MoveFileExW;

    let mut source_wide: Vec<u16> = to_long_path(source).as_os_str().encode_wide().collect();
    source_wide.push(0);
    let mut target_wide: Vec<u16> = to_long_path(target).as_os_str().encode_wide().collect();
    target_wide.push(0);
    // MOVEFILE_REPLACE_EXISTING을 주지 않아 동시 commit이 기존 target을 교체하지 못하게 한다.
    // 근거: https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-movefileexw
    let moved = unsafe { MoveFileExW(source_wide.as_ptr(), target_wide.as_ptr(), 0) };
    if moved == 0 {
        Err(std::io::Error::last_os_error())
    } else {
        Ok(())
    }
}

#[cfg(not(windows))]
fn rename_no_replace(source: &Path, target: &Path) -> std::io::Result<()> {
    std::fs::hard_link(source, target)?;
    std::fs::remove_file(source)
}

fn copy_file_atomically<F>(src: &Path, dst: &Path, mut on_chunk: F) -> Result<u64, String>
where
    F: FnMut(u64) -> bool,
{
    if dst.exists() {
        return Err("대상 파일이 이미 존재합니다".to_string());
    }
    let temp = staging_path_for(dst, "copy")?;
    let operation = (|| -> Result<u64, String> {
        let mut reader = File::open(to_long_path(src))
            .map_err(|e| format_fs_error(&e, &src.to_string_lossy()))?;
        let mut writer = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(to_long_path(&temp))
            .map_err(|e| format_fs_error(&e, &temp.to_string_lossy()))?;
        let mut buffer = [0u8; 64 * 1024];
        let mut copied = 0u64;
        loop {
            let read = reader
                .read(&mut buffer)
                .map_err(|e| format_fs_error(&e, &src.to_string_lossy()))?;
            if read == 0 {
                break;
            }
            writer
                .write_all(&buffer[..read])
                .map_err(|e| format_fs_error(&e, &temp.to_string_lossy()))?;
            #[cfg(debug_assertions)]
            if let Some(delay_ms) = std::env::var("MDI_E2E_COPY_DELAY_MS")
                .ok()
                .and_then(|value| value.parse::<u64>().ok())
            {
                std::thread::sleep(std::time::Duration::from_millis(delay_ms.min(250)));
            }
            copied += read as u64;
            if !on_chunk(read as u64) {
                return Err("⛔ 사용자에 의해 취소됨".to_string());
            }
        }
        writer
            .flush()
            .map_err(|e| format_fs_error(&e, &temp.to_string_lossy()))?;
        if !on_chunk(0) {
            return Err("FILE_OP_CANCELLED_BEFORE_COMMIT".to_string());
        }
        drop(writer);
        rename_no_replace(&temp, dst).map_err(|e| format_fs_error(&e, &dst.to_string_lossy()))?;
        Ok(copied)
    })();
    if operation.is_err() {
        let _ = std::fs::remove_file(to_long_path(&temp));
    }
    operation
}

// 진행 이벤트 컨텍스트를 포함해 인수가 많지만 파일 복사 경계를 한 함수에 유지해야 롤백을 보장할 수 있다.
#[allow(clippy::too_many_arguments)]
fn copy_file_chunked(
    src: &std::path::Path,
    dst: &std::path::Path,
    window: &Window,
    job_id: &str,
    bytes_done: &mut u64,
    total_bytes: u64,
    last_emit: &mut std::time::Instant,
    operation: &str,
    current_name: &str,
) -> Result<u64, String> {
    copy_file_atomically(src, dst, |chunk_bytes| {
        *bytes_done += chunk_bytes;
        if last_emit.elapsed().as_millis() >= 200 {
            let _ = window.emit(
                "file-op-progress",
                FileOpProgress {
                    job_id: job_id.to_string(),
                    current_name: current_name.to_string(),
                    bytes_done: *bytes_done,
                    total_bytes,
                    operation: operation.to_string(),
                },
            );
            *last_emit = std::time::Instant::now();
        }
        !is_file_op_cancelled_for(job_id)
    })
}

// 재귀적 디렉토리 복사 — Unicode + Long Path + 청크 복사 + 취소 지원
// job ID와 진행률 누적 참조를 재귀 호출 전체에 동일하게 전달해야 작업 격리와 롤백이 유지된다.
#[allow(clippy::too_many_arguments)]
fn copy_dir_recursive_with_progress(
    src: &std::path::Path,
    dst: &std::path::Path,
    window: &Window,
    job_id: &str,
    bytes_done: &mut u64,
    total_bytes: u64,
    last_emit: &mut std::time::Instant,
    operation: &str,
) -> Result<u64, String> {
    if !is_safe_recursive_directory(src) {
        return Err(format!(
            "재귀 복사에서 symlink 또는 reparse point를 허용하지 않습니다: {}",
            src.to_string_lossy()
        ));
    }
    // 취소 확인
    if is_file_op_cancelled_for(job_id) {
        return Err("FILE_OP_CANCELLED".to_string());
    }

    let src_long = to_long_path(src);
    let dst_long = to_long_path(dst);

    std::fs::create_dir_all(&dst_long).map_err(|e| format_fs_error(&e, &dst.to_string_lossy()))?;

    let mut local_bytes: u64 = 0;

    let entries =
        std::fs::read_dir(&src_long).map_err(|e| format_fs_error(&e, &src.to_string_lossy()))?;

    for entry in entries {
        // 매 엔트리마다 취소 확인
        if is_file_op_cancelled_for(job_id) {
            return Err("FILE_OP_CANCELLED".to_string());
        }

        let entry = entry.map_err(|e| format!("엔트리 읽기 실패: {}", e))?;
        let src_child = entry.path();
        let file_name = entry.file_name();
        let dst_child = dst_long.join(&file_name);

        let meta = std::fs::symlink_metadata(to_long_path(&src_child))
            .map_err(|e| format_fs_error(&e, &src_child.to_string_lossy()))?;
        if metadata_is_symlink_or_reparse(&meta) {
            return Err(format!(
                "FILE_OP_LINK_FORBIDDEN: {}",
                src_child.to_string_lossy()
            ));
        }

        if meta.is_dir() {
            let child_src = src.join(&file_name);
            let child_dst = dst.join(&file_name);
            local_bytes += copy_dir_recursive_with_progress(
                &child_src,
                &child_dst,
                window,
                job_id,
                bytes_done,
                total_bytes,
                last_emit,
                operation,
            )?;
        } else {
            let name = file_name.to_string_lossy().to_string();
            local_bytes += copy_file_chunked(
                &src_child,
                &dst_child,
                window,
                job_id,
                bytes_done,
                total_bytes,
                last_emit,
                operation,
                &name,
            )?;
        }
    }

    Ok(local_bytes)
}

#[allow(clippy::too_many_arguments)]
fn copy_dir_staged_with_progress(
    src: &Path,
    dst: &Path,
    window: &Window,
    job_id: &str,
    bytes_done: &mut u64,
    total_bytes: u64,
    last_emit: &mut std::time::Instant,
    operation: &str,
) -> Result<u64, String> {
    if dst.exists() {
        return Err("대상 디렉터리가 이미 존재합니다".to_string());
    }
    let staging = staging_path_for(dst, "directory")?;
    let result = copy_dir_recursive_with_progress(
        src,
        &staging,
        window,
        job_id,
        bytes_done,
        total_bytes,
        last_emit,
        operation,
    )
    .and_then(|bytes| {
        if is_file_op_cancelled_for(job_id) {
            return Err("FILE_OP_CANCELLED_BEFORE_COMMIT".to_string());
        }
        rename_no_replace(&staging, dst)
            .map_err(|e| format_fs_error(&e, &dst.to_string_lossy()))?;
        Ok(bytes)
    });
    if result.is_err() {
        let _ = std::fs::remove_dir_all(to_long_path(&staging));
    }
    result
}

// ─── 복사 ────────────────────────────────────────────────────────────
// sources: 복사할 파일/폴더 경로 목록
// dest_dir: 복사 대상 디렉토리
// on_conflict: "ask" | "auto_rename" | "skip"
// 반환: 성공/건너뜀/부분 완료/취소와 완료 경로, 에러 목록
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct FileOpResult {
    success: u32,
    skipped: u32,
    partial: u32,
    cancelled: bool,
    errors: Vec<String>,
    total_bytes: u64,
    completed_paths: Vec<String>,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct VerifiedDeleteItem {
    path: String,
    expected: FileIdentity,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct VerifiedDeleteResult {
    success: u32,
    errors: Vec<String>,
    completed_paths: Vec<String>,
}

fn validate_verified_delete_identity(item: &VerifiedDeleteItem) -> Result<PathBuf, String> {
    let path = validate_ipc_path(&item.path, true)?;
    if is_protected_root(&path) {
        return Err("PROTECTED_ROOT_DELETE_FORBIDDEN".to_string());
    }
    let actual = read_file_identity(&path)
        .map_err(|error| format!("FILE_IDENTITY_READ_FAILED: {}", error))?;
    if !identities_match(&item.expected, &actual) {
        return Err(format!("STALE_FILE_IDENTITY: {}", item.path));
    }
    Ok(path)
}

fn delete_verified_items_with<F>(
    items: &[VerifiedDeleteItem],
    mut delete: F,
) -> VerifiedDeleteResult
where
    F: FnMut(&Path) -> Result<(), String>,
{
    let mut result = VerifiedDeleteResult {
        success: 0,
        errors: Vec::new(),
        completed_paths: Vec::new(),
    };
    for item in items {
        let path = match validate_verified_delete_identity(item) {
            Ok(path) => path,
            Err(error) => {
                result.errors.push(error);
                continue;
            }
        };
        // batch 선검증을 금지하고 각 항목을 삭제 직전에 다시 확인한다.
        if let Err(error) = validate_verified_delete_identity(item) {
            result.errors.push(error);
            continue;
        }
        match delete(&path) {
            Ok(()) => {
                result.success += 1;
                result.completed_paths.push(path_for_webview(&path));
            }
            Err(error) => result.errors.push(format!(
                "DELETE_FAILED: {} ({})",
                path_for_webview(&path),
                error
            )),
        }
    }
    result
}

#[tauri::command]
async fn delete_verified_items(
    items: Vec<VerifiedDeleteItem>,
) -> Result<VerifiedDeleteResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        delete_verified_items_with(&items, |path| {
            trash::delete(path).map_err(|error| error.to_string())
        })
    })
    .await
    .map_err(|error| format!("VERIFIED_DELETE_WORKER_FAILED: {error}"))
}

// [v2.0.0] 파일 작업 진행 이벤트 페이로드 — 바이트 기반 진행률
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct FileOpProgress {
    job_id: String,
    current_name: String, // 현재 파일/폴더명
    bytes_done: u64,      // 누적 처리 바이트
    total_bytes: u64,     // 전체 바이트 (사전 계산)
    operation: String,    // "copy" | "move"
}

// [v2.0.0] 파일 충돌 이벤트 페이로드 — 프론트엔드 다이얼로그 표시용
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct FileConflict {
    job_id: String,
    conflict_id: String,
    file_name: String,   // 충돌 파일명
    source_path: String, // 원본 전체 경로
    target_path: String, // 대상 전체 경로
    source_size: u64,    // 원본 크기
    target_size: u64,    // 기존 파일 크기
    is_dir: bool,        // 디렉토리 여부
    remaining: u32,      // 남은 항목 수
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct FileConflictResponse {
    job_id: String,
    conflict_id: String,
    action: String,
}

impl FileConflictResponse {
    fn matches(&self, job_id: &str, conflict_id: &str) -> bool {
        self.job_id == job_id && self.conflict_id == conflict_id
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ConflictPolicy {
    Ask,
    AutoRename,
    Skip,
}

impl ConflictPolicy {
    fn parse(value: &str) -> Result<Self, String> {
        match value {
            "ask" => Ok(Self::Ask),
            "auto_rename" => Ok(Self::AutoRename),
            "skip" => Ok(Self::Skip),
            _ => Err("FILE_CONFLICT_POLICY_INVALID".to_string()),
        }
    }
}

fn wait_for_conflict_response<C>(
    receiver: std::sync::mpsc::Receiver<String>,
    mut is_cancelled: C,
    timeout: std::time::Duration,
) -> String
where
    C: FnMut() -> bool,
{
    let deadline = std::time::Instant::now() + timeout;
    loop {
        if is_cancelled() {
            return "cancel".to_string();
        }
        let now = std::time::Instant::now();
        if now >= deadline {
            return "skip".to_string();
        }
        let remaining = deadline.saturating_duration_since(now);
        match receiver.recv_timeout(remaining.min(std::time::Duration::from_millis(100))) {
            Ok(action) => return action,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return "skip".to_string(),
        }
    }
}

// [v2.0.0] 충돌 해결 응답을 블로킹 대기하는 헬퍼
// spawn_blocking 내부에서 호출 — mpsc 채널로 프론트엔드 응답 수신
fn ask_conflict_resolution(window: &Window, job_id: &str, mut conflict: FileConflict) -> String {
    use std::sync::mpsc;

    let (tx, rx) = mpsc::channel::<String>();
    let tx = std::sync::Arc::new(std::sync::Mutex::new(Some(tx)));
    let tx_clone = tx.clone();

    // 1) 리스너 먼저 등록 (응답 누락 방지)
    let conflict_id = format!(
        "{}-{}",
        job_id,
        CONFLICT_SEQUENCE.fetch_add(1, Ordering::Relaxed)
    );
    conflict.job_id = job_id.to_string();
    conflict.conflict_id = conflict_id.clone();
    let expected_job_id = job_id.to_string();
    let expected_conflict_id = conflict_id.clone();
    let handler_id = window.listen("file-conflict-response", move |event| {
        let Ok(response) = serde_json::from_str::<FileConflictResponse>(event.payload()) else {
            return;
        };
        if response.matches(&expected_job_id, &expected_conflict_id) {
            if let Some(sender) = tx_clone.lock().ok().and_then(|mut sender| sender.take()) {
                let _ = sender.send(response.action);
            }
        }
    });

    // 2) 충돌 이벤트 발송 → 프론트엔드에서 다이얼로그 표시
    let _ = window.emit("file-conflict", conflict);

    // 3) 프론트엔드 응답 블로킹 대기 (최대 5분)
    let response = wait_for_conflict_response(
        rx,
        || is_file_op_cancelled_for(job_id),
        std::time::Duration::from_secs(300),
    );

    window.unlisten(handler_id);
    response
}

// [v2.0.0] async + spawn_blocking 패턴 — 메인/IPC 스레드 비차단
// 이벤트 emit과 cancel_file_op이 동시에 작동하도록 보장
#[tauri::command]
async fn copy_files(
    window: Window,
    job_id: String,
    sources: Vec<String>,
    dest_dir: String,
    on_conflict: String,
) -> Result<FileOpResult, String> {
    begin_file_op_job(&job_id)?;
    let cleanup_job_id = job_id.clone();
    let win = window;
    let result = tauri::async_runtime::spawn_blocking(move || {
        copy_files_sync(win, job_id, sources, dest_dir, on_conflict)
    })
    .await
    .map_err(|e| format!("스레드 실행 오류: {}", e));
    finish_file_op_job(&cleanup_job_id);
    result?
}

// 실제 동기 복사 로직 — spawn_blocking 내부에서 실행
fn copy_files_sync(
    window: Window,
    job_id: String,
    sources: Vec<String>,
    dest_dir: String,
    on_conflict: String,
) -> Result<FileOpResult, String> {
    let conflict_policy = ConflictPolicy::parse(&on_conflict)?;
    let dest = validate_ipc_path(&dest_dir, true)?;
    if !dest.is_dir() {
        return Err("대상 경로가 디렉토리가 아닙니다".to_string());
    }

    // 전체 바이트 사전 계산 (진행률 % 표시용)
    let source_paths = sources
        .iter()
        .map(|source| validate_ipc_path(source, true))
        .collect::<Result<Vec<_>, _>>()?;
    let grand_total = count_total_bytes_for(&source_paths, &job_id)?;

    // 사전 계산 완료 — 프론트에서 total_bytes 수신
    let _ = window.emit(
        "file-op-progress",
        FileOpProgress {
            job_id: job_id.clone(),
            current_name: "준비 완료...".to_string(),
            bytes_done: 0,
            total_bytes: grand_total,
            operation: "copy".to_string(),
        },
    );
    let mut result = FileOpResult {
        success: 0,
        skipped: 0,
        partial: 0,
        cancelled: false,
        errors: Vec::new(),
        total_bytes: 0,
        completed_paths: Vec::new(),
    };
    let mut bytes_done: u64 = 0;
    let mut last_emit = std::time::Instant::now();
    // 안전한 rename_all/skip_all 선택만 이후 충돌에 자동 적용한다.
    let mut conflict_all_decision: Option<String> = None;

    for src_path in &sources {
        // 취소 확인
        if is_file_op_cancelled_for(&job_id) {
            result.cancelled = true;
            result.errors.push("FILE_OP_CANCELLED".to_string());
            break;
        }

        let src = match validate_ipc_path(src_path, true) {
            Ok(path) => path,
            Err(error) => {
                result.errors.push(error);
                continue;
            }
        };
        if !src.exists() {
            result.errors.push(format!("❌ 원본 없음: {}", src_path));
            continue;
        }

        let file_name = match src.file_name() {
            Some(n) => n.to_owned(),
            None => {
                result
                    .errors
                    .push(format!("❌ 파일명 추출 실패: {}", src_path));
                continue;
            }
        };

        let mut target = dest.join(&file_name);

        // 원본과 같거나 원본 디렉터리의 하위 경로로 복사하는 작업은 재귀 복사를 유발한다.
        if src.is_dir() && is_same_or_descendant_path(&src, &target) {
            result.errors.push(format!(
                "❌ 원본 폴더 내부로 복사할 수 없습니다: {}",
                target.to_string_lossy()
            ));
            continue;
        }

        // [v2.0.0] 충돌 처리 — 프론트엔드 다이얼로그로 사용자 선택
        if target.exists() {
            // "모두 적용" 선택이 이미 있으면 그 선택을 자동 적용
            let decision = if let Some(ref saved) = conflict_all_decision {
                saved.clone()
            } else {
                match conflict_policy {
                    ConflictPolicy::AutoRename => "rename".to_string(),
                    ConflictPolicy::Skip => "skip".to_string(),
                    ConflictPolicy::Ask => {
                        let processed =
                            result.success + result.skipped + result.errors.len() as u32;
                        let remaining = (sources.len() as u32).saturating_sub(processed + 1);
                        let resp = ask_conflict_resolution(
                            &window,
                            &job_id,
                            FileConflict {
                                job_id: String::new(),
                                conflict_id: String::new(),
                                file_name: file_name.to_string_lossy().to_string(),
                                source_path: src_path.clone(),
                                target_path: path_for_webview(&target),
                                source_size: src.metadata().map(|m| m.len()).unwrap_or(0),
                                target_size: target.metadata().map(|m| m.len()).unwrap_or(0),
                                is_dir: src.is_dir(),
                                remaining,
                            },
                        );
                        match resp.as_str() {
                            "rename_all" => {
                                conflict_all_decision = Some("rename".to_string());
                                "rename".to_string()
                            }
                            "skip_all" => {
                                conflict_all_decision = Some("skip".to_string());
                                "skip".to_string()
                            }
                            _ => resp,
                        }
                    }
                }
            };

            match decision.as_str() {
                "rename" => {
                    target = resolve_conflict(&target);
                }
                "skip" => {
                    result.skipped += 1;
                    continue;
                }
                "cancel" => {
                    cancel_file_op_for(&job_id)?;
                    result.cancelled = true;
                    result.errors.push("FILE_OP_CANCELLED".to_string());
                    break;
                }
                _ => {
                    // 알 수 없는 응답 → 건너뛰기
                    result.skipped += 1;
                    continue;
                }
            }
        }

        // 복사 실행 — 디렉토리/파일 모두 청크 기반
        if src.is_dir() {
            match copy_dir_staged_with_progress(
                &src,
                &target,
                &window,
                &job_id,
                &mut bytes_done,
                grand_total,
                &mut last_emit,
                "copy",
            ) {
                Ok(bytes) => {
                    result.success += 1;
                    result.total_bytes += bytes;
                    result.completed_paths.push(path_for_webview(&target));
                }
                Err(e) => {
                    result.errors.push(e);
                    if is_file_op_cancelled_for(&job_id) {
                        break;
                    }
                }
            }
        } else {
            let name = file_name.to_string_lossy().to_string();
            match copy_file_chunked(
                &src,
                &target,
                &window,
                &job_id,
                &mut bytes_done,
                grand_total,
                &mut last_emit,
                "copy",
                &name,
            ) {
                Ok(bytes) => {
                    result.success += 1;
                    result.total_bytes += bytes;
                    result.completed_paths.push(path_for_webview(&target));
                }
                Err(e) => {
                    result.errors.push(e);
                    if is_file_op_cancelled_for(&job_id) {
                        break;
                    }
                }
            }
        }
    }

    // 완료 이벤트
    let _ = window.emit(
        "file-op-progress",
        FileOpProgress {
            job_id: job_id.clone(),
            current_name: "".to_string(),
            bytes_done,
            total_bytes: grand_total,
            operation: "copy".to_string(),
        },
    );

    Ok(result)
}

fn is_cross_device_error_code(code: i32) -> bool {
    #[cfg(windows)]
    {
        code == 17
    }
    #[cfg(not(windows))]
    {
        code == 18
    }
}

fn is_cross_device_error(error: &std::io::Error) -> bool {
    error.raw_os_error().is_some_and(is_cross_device_error_code)
}

fn finalize_cross_volume_move(
    source: &Path,
    target: &Path,
    source_digest_before: &str,
    job_id: &str,
    is_dir: bool,
) -> Result<(), String> {
    let source_digest_after = path_digest(source, || is_file_op_cancelled_for(job_id))?;
    let target_digest = path_digest(target, || is_file_op_cancelled_for(job_id))?;
    if source_digest_before != source_digest_after || source_digest_before != target_digest {
        return Err("MOVE_SOURCE_OR_TARGET_IDENTITY_CHANGED".to_string());
    }
    if is_file_op_cancelled_for(job_id) {
        return Err("FILE_OP_CANCELLED_BEFORE_SOURCE_DELETE".to_string());
    }
    let delete_result = if is_dir {
        std::fs::remove_dir_all(to_long_path(source))
    } else {
        std::fs::remove_file(to_long_path(source))
    };
    delete_result.map_err(|error| format!("MOVE_SOURCE_DELETE_FAILED: {}", error))
}

fn record_completed_move_source(result: &mut FileOpResult, source: &Path) {
    result.completed_paths.push(path_for_webview(source));
}

// ─── 이동 ────────────────────────────────────────────────────────────
// 동일 볼륨: rename (즉시), 다른 볼륨: copy + delete
// [v2.0.0] async + spawn_blocking 패턴
#[tauri::command]
async fn move_files(
    window: Window,
    job_id: String,
    sources: Vec<String>,
    dest_dir: String,
    on_conflict: String,
) -> Result<FileOpResult, String> {
    begin_file_op_job(&job_id)?;
    let cleanup_job_id = job_id.clone();
    let win = window;
    let result = tauri::async_runtime::spawn_blocking(move || {
        move_files_sync(win, job_id, sources, dest_dir, on_conflict)
    })
    .await
    .map_err(|e| format!("스레드 실행 오류: {}", e));
    finish_file_op_job(&cleanup_job_id);
    result?
}

// 실제 동기 이동 로직 — spawn_blocking 내부에서 실행 [v2.0.0 바이트 기반]
fn move_files_sync(
    window: Window,
    job_id: String,
    sources: Vec<String>,
    dest_dir: String,
    on_conflict: String,
) -> Result<FileOpResult, String> {
    let conflict_policy = ConflictPolicy::parse(&on_conflict)?;
    let dest = validate_ipc_path(&dest_dir, true)?;
    if !dest.is_dir() {
        return Err("대상 경로가 디렉토리가 아닙니다".to_string());
    }

    let source_paths = sources
        .iter()
        .map(|source| validate_ipc_path(source, true))
        .collect::<Result<Vec<_>, _>>()?;
    let grand_total = count_total_bytes_for(&source_paths, &job_id)?;

    let _ = window.emit(
        "file-op-progress",
        FileOpProgress {
            job_id: job_id.clone(),
            current_name: "준비 완료...".to_string(),
            bytes_done: 0,
            total_bytes: grand_total,
            operation: "move".to_string(),
        },
    );

    let mut result = FileOpResult {
        success: 0,
        skipped: 0,
        partial: 0,
        cancelled: false,
        errors: Vec::new(),
        total_bytes: 0,
        completed_paths: Vec::new(),
    };
    let mut bytes_done: u64 = 0;
    let mut last_emit = std::time::Instant::now();
    let mut conflict_all_decision: Option<String> = None;

    for src_path in &sources {
        // 취소 확인
        if is_file_op_cancelled_for(&job_id) {
            result.cancelled = true;
            result.errors.push("FILE_OP_CANCELLED".to_string());
            break;
        }

        let src = match validate_ipc_path(src_path, true) {
            Ok(path) => path,
            Err(error) => {
                result.errors.push(error);
                continue;
            }
        };
        if !src.exists() {
            result.errors.push(format!("❌ 원본 없음: {}", src_path));
            continue;
        }

        let file_name = match src.file_name() {
            Some(n) => n.to_owned(),
            None => {
                result
                    .errors
                    .push(format!("❌ 파일명 추출 실패: {}", src_path));
                continue;
            }
        };

        // 항목 시작 이벤트
        let _ = window.emit(
            "file-op-progress",
            FileOpProgress {
                job_id: job_id.clone(),
                current_name: file_name.to_string_lossy().to_string(),
                bytes_done,
                total_bytes: grand_total,
                operation: "move".to_string(),
            },
        );

        let mut target = dest.join(&file_name);

        // 원본과 같거나 원본 디렉터리의 하위 경로로 이동하는 작업은 재귀와 원본 손상을 유발한다.
        if src.is_dir() && is_same_or_descendant_path(&src, &target) {
            result.errors.push(format!(
                "❌ 원본 폴더 내부로 이동할 수 없습니다: {}",
                target.to_string_lossy()
            ));
            continue;
        }

        // [v2.0.0] 충돌 처리 — 프론트엔드 다이얼로그
        if target.exists() {
            let decision = if let Some(ref saved) = conflict_all_decision {
                saved.clone()
            } else {
                match conflict_policy {
                    ConflictPolicy::AutoRename => "rename".to_string(),
                    ConflictPolicy::Skip => "skip".to_string(),
                    ConflictPolicy::Ask => {
                        let processed =
                            result.success + result.skipped + result.errors.len() as u32;
                        let remaining = (sources.len() as u32).saturating_sub(processed + 1);
                        let resp = ask_conflict_resolution(
                            &window,
                            &job_id,
                            FileConflict {
                                job_id: String::new(),
                                conflict_id: String::new(),
                                file_name: file_name.to_string_lossy().to_string(),
                                source_path: src_path.clone(),
                                target_path: path_for_webview(&target),
                                source_size: src.metadata().map(|m| m.len()).unwrap_or(0),
                                target_size: target.metadata().map(|m| m.len()).unwrap_or(0),
                                is_dir: src.is_dir(),
                                remaining,
                            },
                        );
                        match resp.as_str() {
                            "rename_all" => {
                                conflict_all_decision = Some("rename".to_string());
                                "rename".to_string()
                            }
                            "skip_all" => {
                                conflict_all_decision = Some("skip".to_string());
                                "skip".to_string()
                            }
                            _ => resp,
                        }
                    }
                }
            };

            match decision.as_str() {
                "rename" => {
                    target = resolve_conflict(&target);
                }
                "skip" => {
                    result.skipped += 1;
                    continue;
                }
                "cancel" => {
                    cancel_file_op_for(&job_id)?;
                    result.cancelled = true;
                    result.errors.push("FILE_OP_CANCELLED".to_string());
                    break;
                }
                _ => {
                    result.skipped += 1;
                    continue;
                }
            }
        }

        if is_protected_root(&src) {
            result.errors.push("PROTECTED_ROOT_MUTATION".to_string());
            continue;
        }
        let size = count_total_bytes_for(std::slice::from_ref(&src), &job_id)?;
        // 모든 payload 확정은 존재 검사 이후의 경합에서도 기존 대상을 보존한다.
        match rename_no_replace(&src, &target) {
            Ok(()) => {
                // rename 성공 (같은 볼륨) — 즉시 완료
                result.success += 1;
                result.total_bytes += size;
                bytes_done += size;
                record_completed_move_source(&mut result, &src);
            }
            Err(error) if is_cross_device_error(&error) => {
                // 다른 볼륨에서만 copy + 검증 + delete fallback을 허용한다.
                let source_digest_before =
                    match path_digest(&src, || is_file_op_cancelled_for(&job_id)) {
                        Ok(digest) => digest,
                        Err(error) => {
                            result.errors.push(error);
                            continue;
                        }
                    };
                if src.is_dir() {
                    match copy_dir_staged_with_progress(
                        &src,
                        &target,
                        &window,
                        &job_id,
                        &mut bytes_done,
                        grand_total,
                        &mut last_emit,
                        "move",
                    ) {
                        Ok(bytes) => {
                            match finalize_cross_volume_move(
                                &src,
                                &target,
                                &source_digest_before,
                                &job_id,
                                true,
                            ) {
                                Ok(()) => {
                                    result.success += 1;
                                    result.total_bytes += bytes;
                                    record_completed_move_source(&mut result, &src);
                                }
                                Err(error) if error.starts_with("MOVE_SOURCE_DELETE_FAILED") => {
                                    result.partial += 1;
                                    result.errors.push(format!("{}: {}", error, src_path));
                                }
                                Err(error) => result.errors.push(error),
                            }
                        }
                        Err(e) => {
                            result.errors.push(e);
                            if is_file_op_cancelled_for(&job_id) {
                                break;
                            }
                        }
                    }
                } else {
                    let name = file_name.to_string_lossy().to_string();
                    match copy_file_chunked(
                        &src,
                        &target,
                        &window,
                        &job_id,
                        &mut bytes_done,
                        grand_total,
                        &mut last_emit,
                        "move",
                        &name,
                    ) {
                        Ok(bytes) => {
                            match finalize_cross_volume_move(
                                &src,
                                &target,
                                &source_digest_before,
                                &job_id,
                                false,
                            ) {
                                Ok(()) => {
                                    result.success += 1;
                                    result.total_bytes += bytes;
                                    record_completed_move_source(&mut result, &src);
                                }
                                Err(error) if error.starts_with("MOVE_SOURCE_DELETE_FAILED") => {
                                    result.partial += 1;
                                    result.errors.push(format!("{}: {}", error, src_path));
                                }
                                Err(error) => result.errors.push(error),
                            }
                        }
                        Err(e) => {
                            result.errors.push(e);
                            if is_file_op_cancelled_for(&job_id) {
                                break;
                            }
                        }
                    }
                }
            }
            Err(error) => {
                result
                    .errors
                    .push(format!("MOVE_RENAME_FAILED: {} ({})", src_path, error));
            }
        }
    }

    // 완료 이벤트
    let _ = window.emit(
        "file-op-progress",
        FileOpProgress {
            job_id: job_id.clone(),
            current_name: "".to_string(),
            bytes_done,
            total_bytes: grand_total,
            operation: "move".to_string(),
        },
    );

    Ok(result)
}

// ─── 이름 변경 ───────────────────────────────────────────────────────
// 단일 파일/폴더 이름 변경 — 같은 디렉토리 내에서만 허용
#[tauri::command]
fn rename_item(path: String, new_name: String) -> Result<String, String> {
    // 이름에 경로 구분자 포함 방지 (보안)
    if new_name.contains('\\') || new_name.contains('/') {
        return Err("새 이름에 경로 구분자(\\, /)를 포함할 수 없습니다".to_string());
    }
    if new_name.trim().is_empty() {
        return Err("새 이름이 비어있습니다".to_string());
    }

    let src = validate_ipc_path(&path, true)?;
    if !src.exists() {
        return Err(format!("❌ 파일/폴더를 찾을 수 없음: {}", path));
    }

    let parent = src
        .parent()
        .ok_or_else(|| "부모 디렉토리를 찾을 수 없습니다".to_string())?;

    let target = parent.join(&new_name);

    if is_protected_root(&src) {
        return Err("PROTECTED_ROOT_MUTATION".to_string());
    }
    let target = validate_ipc_path(&path_for_webview(&target), false)?;

    // 동일 이름 확인
    if src == target {
        return Ok(path_for_webview(&target));
    }

    // 이미 같은 이름 존재 시 거부
    if target.exists() {
        return Err(format!("⚠️ 이미 동일한 이름이 존재합니다: {}", new_name));
    }

    rename_no_replace(&src, &target).map_err(|e| format_fs_error(&e, &path))?;

    Ok(path_for_webview(&target))
}

// ─── 새 폴더 생성 ───────────────────────────────────────────────────
#[tauri::command]
fn create_directory(parent_path: String, name: String) -> Result<String, String> {
    if name.trim().is_empty() {
        return Err("폴더 이름이 비어있습니다".to_string());
    }
    if name.contains('\\') || name.contains('/') {
        return Err("폴더 이름에 경로 구분자를 포함할 수 없습니다".to_string());
    }

    let parent = validate_ipc_path(&parent_path, true)?;
    if !parent.is_dir() {
        return Err("부모 경로가 디렉토리가 아닙니다".to_string());
    }

    let new_dir = parent.join(&name);
    if new_dir.exists() {
        return Err(format!("⚠️ 이미 존재하는 폴더: {}", name));
    }

    let long_path = to_long_path(&new_dir);
    std::fs::create_dir(&long_path).map_err(|e| format_fs_error(&e, &new_dir.to_string_lossy()))?;

    Ok(path_for_webview(&new_dir))
}

// ─── 안전 삭제 (휴지통) ──────────────────────────────────────────────
// 일반 파일 패널/트리 삭제: 보호 루트 거부 + 개별 결과 반환
#[tauri::command]
fn delete_items(paths: Vec<String>) -> Result<FileOpResult, String> {
    let mut result = FileOpResult {
        success: 0,
        skipped: 0,
        partial: 0,
        cancelled: false,
        errors: Vec::new(),
        total_bytes: 0,
        completed_paths: Vec::new(),
    };

    for p in &paths {
        let path = match validate_ipc_path(p, true) {
            Ok(path) => path,
            Err(error) => {
                result.errors.push(error);
                continue;
            }
        };
        if !path.exists() {
            result
                .errors
                .push(format!("❌ 파일/폴더를 찾을 수 없음: {}", p));
            continue;
        }
        if is_protected_root(&path) {
            result
                .errors
                .push(format!("PROTECTED_ROOT_DELETE_FORBIDDEN: {}", p));
            continue;
        }

        // 크기 기록 (삭제 전)
        let size = if path.is_file() {
            path.metadata().map(|m| m.len()).unwrap_or(0)
        } else {
            0
        };

        // trash 크레이트로 휴지통 이동
        match trash::delete(&path) {
            Ok(()) => {
                result.success += 1;
                result.total_bytes += size;
                result.completed_paths.push(path_for_webview(&path));
            }
            Err(e) => {
                let msg = format!("{}", e);
                if msg.contains("Access") || msg.contains("denied") || msg.contains("Permission") {
                    result
                        .errors
                        .push(format!("🔒 접근 권한 없음 (관리자 권한 필요): {}", p));
                } else {
                    result.errors.push(format!("⚠️ 삭제 실패 ({}): {}", msg, p));
                }
            }
        }
    }

    Ok(result)
}

// [v0.2.0] ZIP 파일 내용 읽기 명령
#[tauri::command]
fn get_zip_info(path: String) -> Result<ZipInfo, String> {
    let file_path = validate_ipc_path(&path, true)?;

    // 파일 존재 확인
    if !file_path.exists() {
        return Err("File not found".to_string());
    }

    // ZIP 파일인지 확인 (확장자)
    let extension = file_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase());

    let is_zip = match extension {
        Some(ext) => {
            ext == "zip"
                || ext == "jar"
                || ext == "war"
                || ext == "ear"
                || ext == "apk"
                || ext == "aar"
        }
        None => false,
    };

    if !is_zip {
        return Err("Not a ZIP file".to_string());
    }

    // ZIP 파일 열기
    let file = File::open(&file_path).map_err(|e| format!("Failed to open file: {}", e))?;
    let mut archive = ZipArchive::new(file).map_err(|e| format!("Failed to read ZIP: {}", e))?;

    let mut entries = Vec::new();
    let mut total_files = 0usize;
    let mut total_dirs = 0usize;
    let mut total_size: u64 = 0;
    let mut compressed_size: u64 = 0;

    for i in 0..archive.len() {
        if let Ok(file) = archive.by_index(i) {
            let name = file.name().to_string();
            let size = file.size();
            let comp_size = file.compressed_size();
            let is_dir = file.is_dir();

            // 수정일 가져오기 (zip 0.6 버전: last_modified()는 DateTime을 직접 반환)
            let modified = {
                let dt = file.last_modified();
                format!(
                    "{:04}-{:02}-{:02} {:02}:{:02}",
                    dt.year(),
                    dt.month(),
                    dt.day(),
                    dt.hour(),
                    dt.minute()
                )
            };

            if is_dir {
                total_dirs += 1;
            } else {
                total_files += 1;
                total_size += size;
            }
            compressed_size += comp_size;

            entries.push(ZipEntryInfo {
                name,
                size,
                compressed_size: comp_size,
                modified: Some(modified),
                is_dir,
            });
        }
    }

    Ok(ZipInfo {
        entries,
        total_files,
        total_dirs,
        total_size,
        compressed_size,
    })
}

// ─── 파일/폴더 속성 조회 ─────────────────────────────────────────────
// 지정된 경로의 상세 속성 반환 (크기, 파일 수, 폴더 수, 날짜 등)
// 디렉토리인 경우 재귀적으로 하위 항목 카운팅
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct ItemProperties {
    name: String,
    path: String,
    is_dir: bool,
    size: u64,
    file_count: u64,
    dir_count: u64,
    created: String,
    modified: String,
    accessed: String,
    readonly: bool,
    extension: String,
}

// ─── 속성 조회 진행 이벤트용 구조체 ──────────────────────────────────
#[derive(serde::Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct PropsProgress {
    request_id: String,
    path: String,
    file_count: u64,
    dir_count: u64,
    size: u64,
}

fn begin_properties_job(request_id: &str) -> Result<(), String> {
    if request_id.trim().is_empty() {
        return Err("PROPERTIES_REQUEST_ID_REQUIRED".to_string());
    }
    let mut jobs = PROPERTIES_JOB_STATES
        .lock()
        .map_err(|_| "PROPERTIES_STATE_LOCK_FAILED".to_string())?;
    if jobs.contains_key(request_id) {
        return Err("PROPERTIES_REQUEST_DUPLICATE".to_string());
    }
    jobs.insert(request_id.to_string(), false);
    Ok(())
}

fn cancel_properties_job_for(request_id: &str) -> Result<(), String> {
    let mut jobs = PROPERTIES_JOB_STATES
        .lock()
        .map_err(|_| "PROPERTIES_STATE_LOCK_FAILED".to_string())?;
    let cancelled = jobs
        .get_mut(request_id)
        .ok_or_else(|| "PROPERTIES_REQUEST_NOT_FOUND".to_string())?;
    *cancelled = true;
    Ok(())
}

fn is_properties_cancelled(request_id: &str) -> bool {
    PROPERTIES_JOB_STATES
        .lock()
        .map(|jobs| jobs.get(request_id).copied().unwrap_or(true))
        .unwrap_or(true)
}

fn finish_properties_job(request_id: &str) {
    if let Ok(mut jobs) = PROPERTIES_JOB_STATES.lock() {
        jobs.remove(request_id);
    }
}

#[tauri::command]
fn cancel_properties(request_id: String) -> Result<(), String> {
    cancel_properties_job_for(&request_id)
}

// 디렉토리 내부 재귀 카운팅 (파일 수, 폴더 수, 총 크기)
// 진행 상황을 Tauri Window 이벤트로 주기적으로 emit
fn count_dir_contents_with_progress(
    dir: &std::path::Path,
    window: &tauri::Window,
    request_id: &str,
    request_path: &str,
    counters: &mut (u64, u64, u64), // (files, dirs, size)
    last_emit: &mut std::time::Instant,
) -> Result<(), String> {
    if is_properties_cancelled(request_id) {
        return Err("PROPERTIES_CANCELLED".to_string());
    }
    if !is_safe_recursive_directory(dir) {
        return Err(format!(
            "PROPERTIES_LINK_FORBIDDEN: {}",
            dir.to_string_lossy()
        ));
    }
    let entries = std::fs::read_dir(to_long_path(dir))
        .map_err(|error| format_fs_error(&error, &dir.to_string_lossy()))?;

    for entry in entries {
        if is_properties_cancelled(request_id) {
            return Err("PROPERTIES_CANCELLED".to_string());
        }
        let entry = entry.map_err(|error| format!("PROPERTIES_ENTRY_READ_FAILED: {}", error))?;
        let path = dir.join(entry.file_name());
        let meta = std::fs::symlink_metadata(to_long_path(&path))
            .map_err(|error| format_fs_error(&error, &path.to_string_lossy()))?;
        if metadata_is_symlink_or_reparse(&meta) {
            return Err(format!(
                "PROPERTIES_LINK_FORBIDDEN: {}",
                path.to_string_lossy()
            ));
        }
        if meta.is_dir() {
            counters.1 += 1;
            count_dir_contents_with_progress(
                &path,
                window,
                request_id,
                request_path,
                counters,
                last_emit,
            )?;
        } else {
            counters.0 += 1;
            counters.2 = counters
                .2
                .checked_add(meta.len())
                .ok_or_else(|| "PROPERTIES_SIZE_OVERFLOW".to_string())?;
        }

        if last_emit.elapsed() >= std::time::Duration::from_millis(200) {
            let _ = window.emit(
                "props-progress",
                PropsProgress {
                    request_id: request_id.to_string(),
                    path: request_path.to_string(),
                    file_count: counters.0,
                    dir_count: counters.1,
                    size: counters.2,
                },
            );
            *last_emit = std::time::Instant::now();
        }
    }
    Ok(())
}

fn get_item_properties_sync(
    window: tauri::Window,
    request_id: String,
    path: String,
) -> Result<ItemProperties, String> {
    let p = validate_ipc_path(&path, true)?;
    let long_p = to_long_path(&p);

    if !long_p.exists() {
        return Err(format!("❌ 경로를 찾을 수 없음: {}", path));
    }

    let meta = long_p.metadata().map_err(|e| format_fs_error(&e, &path))?;

    let name = p
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| path.clone());

    let is_dir = meta.is_dir();

    // 날짜를 UNIX epoch 초로 변환 (프론트엔드에서 포맷팅)
    let fmt_time = |t: std::io::Result<std::time::SystemTime>| -> String {
        t.ok()
            .and_then(|t| {
                t.duration_since(std::time::UNIX_EPOCH)
                    .ok()
                    .map(|d| d.as_secs().to_string())
            })
            .unwrap_or_default()
    };

    let created = fmt_time(meta.created());
    let modified = fmt_time(meta.modified());
    let accessed = fmt_time(meta.accessed());
    let readonly = meta.permissions().readonly();

    let extension = if is_dir {
        String::new()
    } else {
        p.extension()
            .map(|e| e.to_string_lossy().to_string())
            .unwrap_or_default()
    };

    // 디렉토리인 경우 프로그레스 포함 재귀 카운팅, 파일인 경우 단일 항목
    let (size, file_count, dir_count) = if is_dir {
        let mut counters = (0u64, 0u64, 0u64);
        let mut last_emit = std::time::Instant::now();
        count_dir_contents_with_progress(
            &p,
            &window,
            &request_id,
            &path,
            &mut counters,
            &mut last_emit,
        )?;
        (counters.2, counters.0, counters.1)
    } else {
        (meta.len(), 1, 0)
    };

    Ok(ItemProperties {
        name,
        path: path_for_webview(&p),
        is_dir,
        size,
        file_count,
        dir_count,
        created,
        modified,
        accessed,
        readonly,
        extension,
    })
}

#[tauri::command]
async fn get_item_properties(
    window: tauri::Window,
    request_id: String,
    path: String,
) -> Result<ItemProperties, String> {
    begin_properties_job(&request_id)?;
    let cleanup_request_id = request_id.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        get_item_properties_sync(window, request_id, path)
    })
    .await
    .map_err(|e| format!("비동기 속성 조회 작업 대기 오류: {}", e));
    finish_properties_job(&cleanup_request_id);
    result?
}

fn read_text_file_sync(path: String, max_len: usize) -> Result<String, String> {
    // [v2.1.0-alpha.7] 지정된 텍스트 파일을 안전하게 지정 범위만큼 읽어서 반환
    let p = validate_ipc_path(&path, true)?;
    let long_p = to_long_path(&p);
    if !long_p.exists() {
        return Err("파일을 찾을 수 없습니다".to_string());
    }
    let metadata = long_p
        .metadata()
        .map_err(|e| format!("파일 메타데이터 조회 실패: {}", e))?;
    if metadata.len() > 10 * 1024 * 1024 {
        return Err("FILE_TOO_LARGE: 텍스트 미리보기는 10MiB 이하만 지원합니다".to_string());
    }
    let mut file = File::open(&long_p).map_err(|e| format!("파일 열기 실패: {}", e))?;
    let mut buffer = vec![0; max_len.min(10 * 1024 * 1024)];
    let read_bytes = file
        .read(&mut buffer)
        .map_err(|e| format!("파일 읽기 실패: {}", e))?;
    let text = String::from_utf8_lossy(&buffer[..read_bytes]).into_owned();
    Ok(text)
}

#[tauri::command]
async fn read_text_file(path: String, max_len: usize) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || read_text_file_sync(path, max_len))
        .await
        .map_err(|e| format!("비동기 텍스트 읽기 작업 대기 오류: {}", e))?
}

const THUMBNAIL_ENCODER_VERSION: &str = "png-v2";
const MAX_IMAGE_FILE_BYTES: u64 = 100 * 1024 * 1024;
const MAX_IMAGE_DIMENSION: u32 = 32_768;
const MAX_IMAGE_PIXELS: u64 = 100_000_000;
const MAX_THUMBNAIL_CACHE_ENTRIES: usize = 512;
const MAX_THUMBNAIL_CACHE_BYTES: u64 = 256 * 1024 * 1024;

fn prune_thumbnail_cache_at(dir: &Path, max_entries: usize, max_bytes: u64) -> usize {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    let mut files: Vec<_> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let path = entry.path();
            let metadata = entry.metadata().ok()?;
            (metadata.is_file() && path.extension().is_some_and(|extension| extension == "png"))
                .then_some((path, metadata.len(), metadata.modified().ok()))
        })
        .collect();
    files.sort_by_key(|(_, _, modified)| *modified);
    let mut total: u64 = files.iter().map(|(_, size, _)| *size).sum();
    let mut removed = 0usize;
    while files.len() > max_entries || total > max_bytes {
        let (path, size, _) = files.remove(0);
        if std::fs::remove_file(to_long_path(&path)).is_ok() {
            total = total.saturating_sub(size);
            removed += 1;
        }
    }
    removed
}

fn thumbnail_cache_key(
    path: &str,
    size: u64,
    modified_nanos: u128,
    width: u32,
    height: u32,
) -> String {
    let material = format!(
        "{}|{}|{}|{}|{}|{}",
        path, size, modified_nanos, width, height, THUMBNAIL_ENCODER_VERSION
    );
    format!("{:x}", xxhash_rust::xxh3::xxh3_128(material.as_bytes()))
}

fn write_thumbnail_cache_atomically(cache_file: &Path, bytes: &[u8]) {
    let temp = match staging_path_for(cache_file, "thumbnail") {
        Ok(temp) => temp,
        Err(_) => return,
    };
    let result = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(to_long_path(&temp))
        .and_then(|mut file| {
            file.write_all(bytes)?;
            file.flush()
        })
        .and_then(|_| std::fs::rename(to_long_path(&temp), to_long_path(cache_file)));
    if result.is_err() {
        let _ = std::fs::remove_file(to_long_path(&temp));
    }
}

fn create_thumbnail(path: String, width: u32, height: u32) -> Result<String, String> {
    let p = validate_ipc_path(&path, true)?;
    if !p.is_file() {
        return Err("썸네일 대상이 파일이 아닙니다".to_string());
    }
    let long_p = to_long_path(&p);
    let width = width.clamp(1, 2048);
    let height = height.clamp(1, 2048);

    let app_data = dirs::data_dir().ok_or_else(|| "APPDATA 경로 획득 실패".to_string())?;
    let cache_dir = app_data.join("mdi-cleaner").join("thumbnails");
    if !cache_dir.exists() {
        std::fs::create_dir_all(&cache_dir)
            .map_err(|e| format!("캐시 디렉터리 생성 실패: {}", e))?;
    }
    let _ = prune_thumbnail_cache_at(
        &cache_dir,
        MAX_THUMBNAIL_CACHE_ENTRIES,
        MAX_THUMBNAIL_CACHE_BYTES,
    );

    let metadata = long_p
        .metadata()
        .map_err(|e| format!("메타데이터 조회 실패: {}", e))?;
    if metadata.len() > MAX_IMAGE_FILE_BYTES {
        return Err("IMAGE_RESOURCE_LIMIT: 입력 파일이 100MiB를 초과합니다".to_string());
    }
    let modified_nanos = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);

    let (source_width, source_height) =
        image::image_dimensions(&long_p).map_err(|e| format!("이미지 크기 확인 실패: {}", e))?;
    let source_pixels = u64::from(source_width)
        .checked_mul(u64::from(source_height))
        .ok_or_else(|| "IMAGE_RESOURCE_LIMIT: 픽셀 수 오버플로".to_string())?;
    if source_width > MAX_IMAGE_DIMENSION
        || source_height > MAX_IMAGE_DIMENSION
        || source_pixels > MAX_IMAGE_PIXELS
    {
        return Err(
            "IMAGE_RESOURCE_LIMIT: 이미지 dimensions 또는 픽셀 예산을 초과합니다".to_string(),
        );
    }

    // [v2.1.0-alpha.7] 요청 크기와 인코더 형식을 키에 넣어 갤러리와 미리보기 캐시가 섞이지 않게 한다.
    let cache_key = thumbnail_cache_key(
        &p.to_string_lossy(),
        metadata.len(),
        modified_nanos,
        width,
        height,
    );
    let cache_file = cache_dir.join(format!("{}.png", cache_key));

    if cache_file.exists() {
        let mut f = File::open(&cache_file).map_err(|e| format!("캐시 읽기 실패: {}", e))?;
        let mut buf = Vec::new();
        f.read_to_end(&mut buf)
            .map_err(|e| format!("캐시 읽기 실패: {}", e))?;
        use base64::Engine;
        let base64_data = base64::engine::general_purpose::STANDARD.encode(&buf);
        return Ok(format!("data:image/png;base64,{}", base64_data));
    }

    let mut reader = image::io::Reader::open(&long_p)
        .map_err(|e| format!("이미지 파일 열기 실패: {}", e))?
        .with_guessed_format()
        .map_err(|e| format!("이미지 형식 감지 실패: {}", e))?;
    let mut limits = image::io::Limits::default();
    limits.max_image_width = Some(MAX_IMAGE_DIMENSION);
    limits.max_image_height = Some(MAX_IMAGE_DIMENSION);
    limits.max_alloc = Some(MAX_IMAGE_PIXELS * 4);
    reader.limits(limits);
    let img = reader
        .decode()
        .map_err(|e| format!("이미지 디코딩 실패: {}", e))?;

    let resized = img.thumbnail(width, height);
    let mut png_buf = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut png_buf);
    resized
        .write_to(&mut cursor, image::ImageOutputFormat::Png)
        .map_err(|e| format!("이미지 포맷 인코딩 실패: {}", e))?;

    write_thumbnail_cache_atomically(&cache_file, &png_buf);
    let _ = prune_thumbnail_cache_at(
        &cache_dir,
        MAX_THUMBNAIL_CACHE_ENTRIES,
        MAX_THUMBNAIL_CACHE_BYTES,
    );

    use base64::Engine;
    let base64_data = base64::engine::general_purpose::STANDARD.encode(&png_buf);
    Ok(format!("data:image/png;base64,{}", base64_data))
}

#[tauri::command]
async fn get_thumbnail(path: String, width: u32, height: u32) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        static GATE: LazyLock<(Mutex<usize>, Condvar)> =
            LazyLock::new(|| (Mutex::new(0), Condvar::new()));
        let (lock, wake) = &*GATE;
        let mut active = lock
            .lock()
            .map_err(|_| "THUMBNAIL_GATE_LOCK_FAILED".to_string())?;
        while *active >= 4 {
            active = wake
                .wait(active)
                .map_err(|_| "THUMBNAIL_GATE_WAIT_FAILED".to_string())?;
        }
        *active += 1;
        drop(active);
        let result = create_thumbnail(path, width, height);
        if let Ok(mut active) = lock.lock() {
            *active = active.saturating_sub(1);
            wake.notify_one();
        }
        result
    })
    .await
    .map_err(|e| format!("비동기 썸네일 작업 대기 오류: {}", e))?
}

#[derive(Clone, Copy)]
struct ArchiveLimits {
    max_entries: usize,
    max_total_bytes: u64,
    max_entry_bytes: u64,
    max_ratio: u64,
}

const ARCHIVE_LIMITS: ArchiveLimits = ArchiveLimits {
    max_entries: 65_000,
    max_total_bytes: 20 * 1024 * 1024 * 1024,
    max_entry_bytes: 8 * 1024 * 1024 * 1024,
    max_ratio: 200,
};
const MAX_ARCHIVE_INPUT_BYTES: u64 = 20 * 1024 * 1024 * 1024;
const MAX_ZIP_CENTRAL_DIRECTORY_BYTES: u64 = 64 * 1024 * 1024;
const ARCHIVE_MIN_FREE_RESERVE_BYTES: u64 = 2 * 1024 * 1024 * 1024;
const ARCHIVE_OWNER_MAGIC: &str = "mdi-cleaner-archive-staging-v1";

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ArchiveOwnerMarker {
    magic: String,
    owner_pid: u32,
    staging_name: String,
    directory: bool,
}

fn archive_marker_path(staging: &Path, directory: bool) -> Result<PathBuf, String> {
    if directory {
        Ok(staging.join(".mdi-archive-owner.json"))
    } else {
        let parent = staging
            .parent()
            .ok_or_else(|| "ARCHIVE_STAGING_PARENT_MISSING".to_string())?;
        let name = staging
            .file_name()
            .ok_or_else(|| "ARCHIVE_STAGING_NAME_MISSING".to_string())?
            .to_string_lossy();
        Ok(parent.join(format!("{}.mdi-owner", name)))
    }
}

fn write_archive_owner_marker(
    staging: &Path,
    directory: bool,
    owner_pid: u32,
) -> Result<(), String> {
    let marker = ArchiveOwnerMarker {
        magic: ARCHIVE_OWNER_MAGIC.to_string(),
        owner_pid,
        staging_name: staging
            .file_name()
            .ok_or_else(|| "ARCHIVE_STAGING_NAME_MISSING".to_string())?
            .to_string_lossy()
            .to_string(),
        directory,
    };
    let bytes = serde_json::to_vec(&marker).map_err(|error| error.to_string())?;
    let marker_path = archive_marker_path(staging, directory)?;
    std::fs::write(to_long_path(&marker_path), bytes)
        .map_err(|error| format!("ARCHIVE_OWNER_MARKER_WRITE_FAILED: {}", error))
}

fn recover_archive_staging(root: &Path) -> Result<usize, String> {
    let _ = root;
    // 사용자 쓰기 가능 marker는 삭제 권한으로 신뢰할 수 없으므로 자동 복구 삭제를 하지 않는다.
    Ok(0)
}

fn ensure_archive_capacity(available: u64, expected_output: u64) -> Result<(), String> {
    let reserve = ARCHIVE_MIN_FREE_RESERVE_BYTES.max(expected_output / 10);
    let required = expected_output
        .checked_add(reserve)
        .ok_or_else(|| "ARCHIVE_RESOURCE_LIMIT: 용량 계산 오버플로".to_string())?;
    if available < required {
        Err(format!(
            "ARCHIVE_DISK_SPACE_INSUFFICIENT: required={}, available={}",
            required, available
        ))
    } else {
        Ok(())
    }
}

#[cfg(windows)]
fn available_space_for(path: &Path) -> Result<u64, String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let directory = if path.is_dir() {
        path
    } else {
        path.parent()
            .ok_or_else(|| "ARCHIVE_SPACE_PARENT_MISSING".to_string())?
    };
    let mut value = to_long_path(directory).as_os_str().to_os_string();
    value.push("\\");
    let mut wide: Vec<u16> = value.encode_wide().collect();
    wide.push(0);
    let mut available = 0u64;
    let success = unsafe {
        GetDiskFreeSpaceExW(
            wide.as_ptr(),
            &mut available,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    if success == 0 {
        Err(format!(
            "ARCHIVE_SPACE_QUERY_FAILED: {}",
            std::io::Error::last_os_error()
        ))
    } else {
        Ok(available)
    }
}

#[cfg(not(windows))]
fn available_space_for(_path: &Path) -> Result<u64, String> {
    Err("ARCHIVE_SPACE_QUERY_UNSUPPORTED_PLATFORM".to_string())
}

fn ensure_archive_free_space(path: &Path, expected_output: u64) -> Result<(), String> {
    ensure_archive_capacity(available_space_for(path)?, expected_output)
}

fn validate_zip_container_limits(path: &Path) -> Result<(), String> {
    let metadata = path
        .metadata()
        .map_err(|e| format!("압축 파일 메타데이터 조회 실패: {}", e))?;
    if metadata.len() > MAX_ARCHIVE_INPUT_BYTES {
        return Err("ARCHIVE_RESOURCE_LIMIT: 압축 파일이 20GiB를 초과합니다".to_string());
    }
    let mut file =
        File::open(to_long_path(path)).map_err(|e| format!("압축 파일 열기 실패: {}", e))?;
    let tail_len = metadata.len().min(65_557) as usize;
    file.seek(std::io::SeekFrom::End(-(tail_len as i64)))
        .map_err(|e| format!("ZIP 끝 레코드 탐색 실패: {}", e))?;
    let mut tail = vec![0u8; tail_len];
    file.read_exact(&mut tail)
        .map_err(|e| format!("ZIP 끝 레코드 읽기 실패: {}", e))?;
    let eocd = tail
        .windows(4)
        .enumerate()
        .rev()
        .find_map(|(offset, window)| {
            if window != [0x50, 0x4b, 0x05, 0x06] || offset + 22 > tail.len() {
                return None;
            }
            let comment_len = u16::from_le_bytes([tail[offset + 20], tail[offset + 21]]) as usize;
            (offset + 22 + comment_len == tail.len()).then_some(offset)
        })
        .ok_or_else(|| "ZIP 끝 레코드를 찾을 수 없습니다".to_string())?;
    let disk_number = u16::from_le_bytes([tail[eocd + 4], tail[eocd + 5]]);
    let central_disk = u16::from_le_bytes([tail[eocd + 6], tail[eocd + 7]]);
    let disk_entries = u16::from_le_bytes([tail[eocd + 8], tail[eocd + 9]]);
    if disk_number != 0 || central_disk != 0 {
        return Err("분할 ZIP은 허용되지 않습니다".to_string());
    }
    let entries = u16::from_le_bytes([tail[eocd + 10], tail[eocd + 11]]);
    if disk_entries != entries
        || entries == u16::MAX
        || usize::from(entries) > ARCHIVE_LIMITS.max_entries
    {
        return Err("ARCHIVE_RESOURCE_LIMIT: ZIP64 또는 항목 수 한도를 초과합니다".to_string());
    }
    let central_size = u32::from_le_bytes([
        tail[eocd + 12],
        tail[eocd + 13],
        tail[eocd + 14],
        tail[eocd + 15],
    ]);
    if u64::from(central_size) > MAX_ZIP_CENTRAL_DIRECTORY_BYTES {
        return Err("ARCHIVE_RESOURCE_LIMIT: 중앙 디렉터리 크기 한도를 초과합니다".to_string());
    }
    let central_offset = u32::from_le_bytes([
        tail[eocd + 16],
        tail[eocd + 17],
        tail[eocd + 18],
        tail[eocd + 19],
    ]);
    if u64::from(central_offset)
        .checked_add(u64::from(central_size))
        .is_none_or(|end| end > metadata.len())
    {
        return Err("ARCHIVE_RESOURCE_LIMIT: 중앙 디렉터리 범위가 파일을 벗어납니다".to_string());
    }
    Ok(())
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ArchiveProgress {
    job_id: String,
    operation: String,
    current_name: String,
    bytes_done: u64,
    total_bytes: u64,
    done: bool,
}

struct ArchiveEventThrottle {
    min_interval: std::time::Duration,
    last_emit: Option<std::time::Instant>,
}

impl ArchiveEventThrottle {
    fn new(min_interval: std::time::Duration) -> Self {
        Self {
            min_interval,
            last_emit: None,
        }
    }

    fn should_emit(&mut self, now: std::time::Instant, force: bool) -> bool {
        let allowed = force
            || self
                .last_emit
                .is_none_or(|last| now.duration_since(last) >= self.min_interval);
        if allowed {
            self.last_emit = Some(now);
        }
        allowed
    }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ArchiveEnumerationProgress {
    job_id: String,
    operation: String,
    items_done: usize,
    bytes_discovered: u64,
    current_name: String,
}

fn emit_archive_enumeration_progress(
    window: &Window,
    job_id: &str,
    operation: &str,
    items_done: usize,
    bytes_discovered: u64,
    current_name: &Path,
) {
    let _ = window.emit(
        "archive-enumeration-progress",
        ArchiveEnumerationProgress {
            job_id: job_id.to_string(),
            operation: operation.to_string(),
            items_done,
            bytes_discovered,
            current_name: path_for_webview(current_name),
        },
    );
}

fn emit_archive_progress(
    window: &Window,
    job_id: &str,
    operation: &str,
    current_name: &str,
    bytes_done: u64,
    total_bytes: u64,
    done: bool,
) {
    let _ = window.emit(
        "archive-progress",
        ArchiveProgress {
            job_id: job_id.to_string(),
            operation: operation.to_string(),
            current_name: current_name.to_string(),
            bytes_done: bytes_done.min(total_bytes),
            total_bytes,
            done,
        },
    );
}

fn validate_archive_metadata(entries: &[(u64, u64)], limits: ArchiveLimits) -> Result<u64, String> {
    if entries.len() > limits.max_entries {
        return Err("ARCHIVE_RESOURCE_LIMIT: 항목 수 한도를 초과합니다".to_string());
    }
    let mut total = 0u64;
    for &(uncompressed, compressed) in entries {
        if uncompressed > limits.max_entry_bytes {
            return Err("ARCHIVE_RESOURCE_LIMIT: 단일 항목 크기 한도를 초과합니다".to_string());
        }
        if uncompressed > 0
            && (compressed == 0 || uncompressed > compressed.saturating_mul(limits.max_ratio))
        {
            return Err("ARCHIVE_RESOURCE_LIMIT: 허용 압축률을 초과합니다".to_string());
        }
        total = total
            .checked_add(uncompressed)
            .ok_or_else(|| "ARCHIVE_RESOURCE_LIMIT: 총 크기 오버플로".to_string())?;
        if total > limits.max_total_bytes {
            return Err("ARCHIVE_RESOURCE_LIMIT: 총 해제 크기 한도를 초과합니다".to_string());
        }
    }
    Ok(total)
}

// [v2.1.0-alpha.7] 폴더 선택도 최상위 폴더명을 보존해 재귀적으로 ZIP에 기록한다.
#[allow(clippy::too_many_arguments)]
fn append_path_to_zip(
    zip: &mut zip::ZipWriter<File>,
    source: &Path,
    entry: &Path,
    options: zip::write::FileOptions,
    window: &Window,
    job_id: &str,
    bytes_done: &mut u64,
    total_bytes: u64,
    event_throttle: &mut ArchiveEventThrottle,
) -> Result<(), String> {
    if is_archive_cancelled(job_id) {
        return Err("ARCHIVE_CANCELLED".to_string());
    }
    let source_metadata = std::fs::symlink_metadata(to_long_path(source))
        .map_err(|error| format_fs_error(&error, &source.to_string_lossy()))?;
    if metadata_is_symlink_or_reparse(&source_metadata) {
        return Err(format!(
            "ARCHIVE_LINK_FORBIDDEN: {}",
            source.to_string_lossy()
        ));
    }
    let entry_name = entry.to_string_lossy().replace('\\', "/");
    if source_metadata.is_dir() {
        if !is_safe_recursive_directory(source) {
            return Err(format!(
                "압축에서 symlink 또는 reparse point를 허용하지 않습니다: {}",
                source.to_string_lossy()
            ));
        }
        zip.add_directory(format!("{}/", entry_name.trim_end_matches('/')), options)
            .map_err(|e| format!("압축 디렉터리 시작 실패: {}", e))?;
        for child in std::fs::read_dir(to_long_path(source))
            .map_err(|e| format!("압축 폴더 읽기 실패: {}", e))?
        {
            let child = child.map_err(|e| format!("압축 폴더 항목 읽기 실패: {}", e))?;
            append_path_to_zip(
                zip,
                &child.path(),
                &entry.join(child.file_name()),
                options,
                window,
                job_id,
                bytes_done,
                total_bytes,
                event_throttle,
            )?;
        }
    } else {
        zip.start_file(entry_name, options)
            .map_err(|e| format!("압축 스트림 시작 실패: {}", e))?;
        let mut file = File::open(to_long_path(source))
            .map_err(|e| format!("압축용 원본 열기 실패: {}", e))?;
        let mut buffer = [0u8; 64 * 1024];
        loop {
            if is_archive_cancelled(job_id) {
                return Err("ARCHIVE_CANCELLED".to_string());
            }
            let read = file
                .read(&mut buffer)
                .map_err(|e| format!("압축 원본 읽기 실패: {}", e))?;
            if read == 0 {
                break;
            }
            zip.write_all(&buffer[..read])
                .map_err(|e| format!("압축 데이터 쓰기 실패: {}", e))?;
            if bytes_done
                .checked_add(read as u64)
                .is_none_or(|next| next > total_bytes)
            {
                return Err(
                    "ARCHIVE_RESOURCE_LIMIT: 사전 열거 후 입력 크기가 증가했습니다".to_string(),
                );
            }
            *bytes_done += read as u64;
            if event_throttle.should_emit(std::time::Instant::now(), false) {
                emit_archive_progress(
                    window,
                    job_id,
                    "compress",
                    &entry.to_string_lossy(),
                    *bytes_done,
                    total_bytes,
                    false,
                );
            }
        }
    }
    Ok(())
}

#[tauri::command]
async fn compress_files(
    window: Window,
    job_id: String,
    sources: Vec<String>,
    target_zip: String,
) -> Result<FileOpResult, String> {
    if job_id.trim().is_empty() {
        return Err("작업 ID가 비어 있습니다".to_string());
    }
    begin_archive_job(&job_id)?;
    let cleanup_job_id = job_id.clone();
    // [v2.1.0-alpha.7] 임시 ZIP을 완성한 뒤에만 대상 이름으로 확정해 부분 산출물을 남기지 않는다.
    let result = tauri::async_runtime::spawn_blocking(move || {
        let target = validate_ipc_path(&target_zip, false)?;
        if target.exists() {
            return Err("같은 이름의 ZIP 파일이 이미 존재합니다".to_string());
        }
        let temp = staging_path_for(&target, "archive")?;
        let source_paths = sources
            .iter()
            .map(|source| validate_ipc_path(source, true))
            .collect::<Result<Vec<_>, _>>()?;
        emit_archive_progress(&window, &job_id, "compress", "", 0, 0, false);
        let mut enumeration_throttle =
            ArchiveEventThrottle::new(std::time::Duration::from_millis(150));
        let summary = enumerate_archive_inputs(
            &source_paths,
            ARCHIVE_LIMITS,
            || is_archive_cancelled(&job_id),
            |items_done, bytes_discovered, current_name| {
                if enumeration_throttle.should_emit(std::time::Instant::now(), false) {
                    emit_archive_enumeration_progress(
                        &window,
                        &job_id,
                        "compress",
                        items_done,
                        bytes_discovered,
                        current_name,
                    );
                }
            },
        )?;
        let total_bytes = summary.total_bytes;
        ensure_archive_free_space(&target, total_bytes)?;
        let mut bytes_done = 0u64;
        emit_archive_progress(&window, &job_id, "compress", "", 0, total_bytes, false);
        let result = (|| -> Result<FileOpResult, String> {
            write_archive_owner_marker(&temp, false, std::process::id())?;
            let zip_file = File::create(to_long_path(&temp))
                .map_err(|e| format!("압축 파일 생성 실패: {}", e))?;
            let mut zip = zip::ZipWriter::new(zip_file);
            let options = zip::write::FileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated);

            let mut success = 0u32;
            let mut skipped = 0u32;
            let mut event_throttle =
                ArchiveEventThrottle::new(std::time::Duration::from_millis(150));
            for path in source_paths {
                let long_path = to_long_path(&path);
                if !long_path.exists() {
                    skipped += 1;
                    continue;
                }
                let name = path
                    .file_name()
                    .ok_or_else(|| "압축 항목 이름을 확인할 수 없습니다".to_string())?;
                append_path_to_zip(
                    &mut zip,
                    &path,
                    Path::new(name),
                    options,
                    &window,
                    &job_id,
                    &mut bytes_done,
                    total_bytes,
                    &mut event_throttle,
                )?;
                success += 1;
            }
            zip.finish()
                .map_err(|e| format!("압축 패키징 종료 실패: {}", e))?;
            let marker = archive_marker_path(&temp, false)?;
            std::fs::remove_file(to_long_path(&marker))
                .map_err(|error| format!("ARCHIVE_OWNER_MARKER_REMOVE_FAILED: {}", error))?;
            if is_archive_cancelled(&job_id) {
                return Err("ARCHIVE_CANCELLED".to_string());
            }
            rename_no_replace(&temp, &target).map_err(|e| format!("압축 파일 확정 실패: {}", e))?;
            emit_archive_progress(
                &window,
                &job_id,
                "compress",
                "",
                total_bytes,
                total_bytes,
                true,
            );
            Ok(FileOpResult {
                success,
                skipped,
                partial: 0,
                cancelled: false,
                errors: Vec::new(),
                total_bytes: bytes_done,
                completed_paths: vec![path_for_webview(&target)],
            })
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(to_long_path(&temp));
            if let Ok(marker) = archive_marker_path(&temp, false) {
                let _ = std::fs::remove_file(to_long_path(&marker));
            }
        }
        result
    })
    .await
    .map_err(|e| format!("비동기 압축 스레드 대기 오류: {}", e));
    finish_archive_job(&cleanup_job_id);
    result?
}

#[derive(Default)]
struct ArchiveNamespace {
    entries: HashMap<String, bool>,
    parents: std::collections::HashSet<String>,
    lookups: usize,
}

fn validate_archive_payload_name(
    names: &mut ArchiveNamespace,
    name: &str,
    directory: bool,
    mut cancelled: impl FnMut() -> bool,
) -> Result<(), String> {
    if cancelled() {
        return Err("ARCHIVE_CANCELLED".to_string());
    }
    let normalized = name.replace('\\', "/");
    if normalized.starts_with('/') {
        return Err("ARCHIVE_UNSAFE_PATH".to_string());
    }
    let parts: Vec<_> = normalized.trim_end_matches('/').split('/').collect();
    if parts.iter().any(|part| {
        part.is_empty()
            || *part == "."
            || *part == ".."
            || part.ends_with([' ', '.'])
            || part.contains([':', '\0'])
    }) {
        return Err("ARCHIVE_UNSAFE_PATH".to_string());
    }
    let key = parts.join("/").to_lowercase();
    names.lookups += 1;
    if names.entries.contains_key(&key) {
        return Err("ARCHIVE_PATH_COLLISION".to_string());
    }
    let mut parents = Vec::with_capacity(parts.len().saturating_sub(1));
    for index in 1..parts.len() {
        if cancelled() {
            return Err("ARCHIVE_CANCELLED".to_string());
        }
        let parent = parts[..index].join("/").to_lowercase();
        names.lookups += 1;
        if names.entries.get(&parent) == Some(&false) {
            return Err("ARCHIVE_PATH_COLLISION".to_string());
        }
        parents.push(parent);
    }
    names.lookups += 1;
    if !directory && names.parents.contains(&key) {
        return Err("ARCHIVE_PATH_COLLISION".to_string());
    }
    names.parents.extend(parents);
    names.entries.insert(key, directory);
    Ok(())
}

#[tauri::command]
async fn extract_zip(
    window: Window,
    job_id: String,
    zip_path: String,
    dest_dir: String,
) -> Result<FileOpResult, String> {
    if job_id.trim().is_empty() {
        return Err("작업 ID가 비어 있습니다".to_string());
    }
    begin_archive_job(&job_id)?;
    let cleanup_job_id = job_id.clone();
    // [v2.1.0-alpha.7] 격리 임시 폴더에서 완성한 뒤 충돌 없는 최상위 항목만 확정한다.
    let result = tauri::async_runtime::spawn_blocking(move || {
        let zip_path = validate_ipc_path(&zip_path, true)?;
        validate_zip_container_limits(&zip_path)?;
        let file = File::open(to_long_path(&zip_path))
            .map_err(|e| format!("압축 파일 열기 실패: {}", e))?;
        let mut archive =
            zip::ZipArchive::new(file).map_err(|e| format!("압축 파일 읽기 실패: {}", e))?;
        if archive.len() > ARCHIVE_LIMITS.max_entries {
            return Err("ARCHIVE_RESOURCE_LIMIT: 항목 수 한도를 초과합니다".to_string());
        }
        let dest = validate_ipc_path(&dest_dir, true)?;
        if !dest.is_dir() {
            return Err("압축 해제 대상이 디렉터리가 아닙니다".to_string());
        }
        let staging_hash = xxhash_rust::xxh3::xxh3_64(job_id.as_bytes());
        let staging = dest.join(format!(".mdi-extract-{staging_hash:x}"));
        let folder_name = zip_path
            .file_stem()
            .filter(|name| !name.is_empty())
            .ok_or_else(|| "압축 해제 폴더 이름을 확인할 수 없습니다".to_string())?;
        let final_root = dest.join(folder_name);
        if final_root.exists() {
            return Err(format!(
                "압축 해제 대상 폴더가 이미 존재합니다: {}",
                final_root.to_string_lossy()
            ));
        }
        if staging.exists() {
            return Err("이전 압축 해제 임시 폴더가 남아 있습니다".to_string());
        }

        let mut staging_owned = false;
        let result = (|| -> Result<FileOpResult, String> {
            let mut metadata = Vec::with_capacity(archive.len().min(ARCHIVE_LIMITS.max_entries));
            let mut enumeration_throttle =
                ArchiveEventThrottle::new(std::time::Duration::from_millis(150));
            let mut bytes_discovered = 0u64;
            let mut payload_names = ArchiveNamespace::default();
            for i in 0..archive.len() {
                if is_archive_cancelled(&job_id) {
                    return Err("ARCHIVE_CANCELLED".to_string());
                }
                let entry = archive
                    .by_index(i)
                    .map_err(|e| format!("압축 파일 목록 추출 실패: {}", e))?;
                validate_archive_payload_name(
                    &mut payload_names,
                    entry.name(),
                    entry.is_dir(),
                    || is_archive_cancelled(&job_id),
                )?;
                bytes_discovered = bytes_discovered
                    .checked_add(entry.size())
                    .ok_or_else(|| "ARCHIVE_RESOURCE_LIMIT: 총 해제 크기 오버플로".to_string())?;
                if bytes_discovered > ARCHIVE_LIMITS.max_total_bytes {
                    return Err(
                        "ARCHIVE_RESOURCE_LIMIT: 총 해제 크기 한도를 초과합니다".to_string()
                    );
                }
                metadata.push((entry.size(), entry.compressed_size()));
                if enumeration_throttle.should_emit(std::time::Instant::now(), false) {
                    emit_archive_enumeration_progress(
                        &window,
                        &job_id,
                        "extract",
                        i + 1,
                        bytes_discovered,
                        entry.enclosed_name().unwrap_or_else(|| Path::new("")),
                    );
                }
            }
            let total_bytes = validate_archive_metadata(&metadata, ARCHIVE_LIMITS)?;
            ensure_archive_free_space(&dest, total_bytes)?;
            emit_archive_progress(&window, &job_id, "extract", "", 0, total_bytes, false);

            std::fs::create_dir(to_long_path(&staging))
                .map_err(|e| format!("임시 폴더 생성 실패: {}", e))?;
            staging_owned = true;
            let mut bytes_done = 0u64;
            let mut success = 0u32;
            let mut event_throttle =
                ArchiveEventThrottle::new(std::time::Duration::from_millis(150));
            for i in 0..archive.len() {
                if is_archive_cancelled(&job_id) {
                    return Err("ARCHIVE_CANCELLED".to_string());
                }
                let mut entry = archive
                    .by_index(i)
                    .map_err(|e| format!("압축 파일 목록 추출 실패: {}", e))?;
                let relative = match entry.enclosed_name() {
                    Some(path) => path.to_path_buf(),
                    None => return Err("ARCHIVE_UNSAFE_PATH".to_string()),
                };
                let outpath = staging.join(&relative);
                if entry.is_dir() {
                    std::fs::create_dir_all(to_long_path(&outpath))
                        .map_err(|e| format!("압축 해제 디렉터리 생성 실패: {}", e))?;
                } else {
                    if let Some(parent) = outpath.parent() {
                        std::fs::create_dir_all(to_long_path(parent))
                            .map_err(|e| format!("압축 해제 부모 경로 생성 실패: {}", e))?;
                    }
                    let mut outfile = std::fs::OpenOptions::new()
                        .write(true)
                        .create_new(true)
                        .open(to_long_path(&outpath))
                        .map_err(|e| format!("압축 해제 파일 생성 실패: {}", e))?;
                    let mut buffer = [0u8; 64 * 1024];
                    loop {
                        if is_archive_cancelled(&job_id) {
                            return Err("ARCHIVE_CANCELLED".to_string());
                        }
                        let read = entry
                            .read(&mut buffer)
                            .map_err(|e| format!("압축 해제 본문 읽기 실패: {}", e))?;
                        if read == 0 {
                            break;
                        }
                        outfile
                            .write_all(&buffer[..read])
                            .map_err(|e| format!("압축 해제 본문 쓰기 실패: {}", e))?;
                        bytes_done = bytes_done.checked_add(read as u64).ok_or_else(|| {
                            "ARCHIVE_RESOURCE_LIMIT: 기록 크기 오버플로".to_string()
                        })?;
                        if bytes_done > total_bytes {
                            return Err(
                                "ARCHIVE_RESOURCE_LIMIT: metadata보다 많은 데이터를 기록했습니다"
                                    .to_string(),
                            );
                        }
                        if event_throttle.should_emit(std::time::Instant::now(), false) {
                            emit_archive_progress(
                                &window,
                                &job_id,
                                "extract",
                                &relative.to_string_lossy(),
                                bytes_done,
                                total_bytes,
                                false,
                            );
                        }
                    }
                    success += 1;
                }
            }
            if is_archive_cancelled(&job_id) {
                return Err("ARCHIVE_CANCELLED".to_string());
            }
            rename_no_replace(&staging, &final_root)
                .map_err(|error| format!("압축 해제 결과 확정 실패: {}", error))?;
            emit_archive_progress(
                &window,
                &job_id,
                "extract",
                "",
                total_bytes,
                total_bytes,
                true,
            );
            Ok(FileOpResult {
                success,
                skipped: 0,
                partial: 0,
                cancelled: false,
                errors: Vec::new(),
                total_bytes: bytes_done,
                completed_paths: vec![path_for_webview(&final_root)],
            })
        })();
        if staging_owned {
            let _ = std::fs::remove_dir_all(to_long_path(&staging));
        }
        result
    })
    .await
    .map_err(|e| format!("비동기 압축해제 스레드 대기 오류: {}", e));
    finish_archive_job(&cleanup_job_id);
    result?
}

#[cfg(debug_assertions)]
fn seed_e2e_session_grants() {
    let Some(raw_roots) = std::env::var_os("MDI_E2E_SESSION_ROOTS") else {
        return;
    };
    for root in std::env::split_paths(&raw_roots) {
        if let Ok(canonical) = root.canonicalize() {
            let _ = register_external_root(canonical);
        }
    }
}

fn run_tauri() {
    #[cfg(debug_assertions)]
    seed_e2e_session_grants();
    for root in webview_standard_roots() {
        let _ = recover_archive_staging(&root);
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            scan_path,
            delete_verified_items,
            open_item,
            get_system_paths,
            grant_external_root,
            revoke_external_root,
            validate_path,
            search_files,
            cancel_search,
            get_sub_directories,
            list_directory,
            copy_files,
            move_files,
            rename_item,
            create_directory,
            delete_items,
            prepare_scan,
            cancel_scan,
            get_zip_info,
            open_in_explorer,
            get_item_properties,
            cancel_properties,
            cancel_file_op,
            read_text_file,
            get_thumbnail,
            compress_files,
            extract_zip,
            cancel_archive_job
        ])
        .run(tauri::generate_context!())
        .expect("tauri run failed");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() >= 2 && !args[1].starts_with("--") {
        std::process::exit(run_cli(&args));
    }
    run_tauri();
}

#[cfg(test)]
mod audit2_tests;

#[cfg(test)]
mod tests {
    use super::{
        begin_archive_job, begin_file_op_job, begin_properties_job, cancel_archive_job,
        cancel_file_op_for, cancel_properties_job_for, copy_file_atomically, count_total_bytes_for,
        delete_verified_items_with, ensure_archive_capacity, ensure_webview_session_scope,
        enumerate_archive_inputs, finish_archive_job, finish_file_op_job, finish_properties_job,
        is_archive_cancelled, is_cross_device_error_code, is_file_op_cancelled_for,
        is_properties_cancelled, is_protected_root, is_safe_recursive_directory,
        is_same_or_descendant_path, is_symlink_or_reparse_flags, metadata_is_symlink_or_reparse,
        path_for_webview, path_is_within_root, prune_thumbnail_cache_at, read_text_file_sync,
        record_completed_move_source, recover_archive_staging, register_external_root,
        revoke_external_root_canonical, session_grants_snapshot, shell_execute_succeeded,
        thumbnail_cache_key, to_long_path, validate_archive_metadata, validate_ipc_path,
        validate_verified_delete_identity, validate_zip_container_limits,
        wait_for_conflict_response, webview_standard_roots, write_archive_owner_marker,
        ArchiveEventThrottle, ArchiveLimits, ConflictPolicy, FileConflictResponse, FileOpResult,
        VerifiedDeleteItem,
    };
    use crate::engine::identity::{
        identities_match, object_identity_matches, path_digest, read_file_identity,
        read_path_metadata_identity,
    };
    use std::fs::File;
    use std::path::{Path, PathBuf};
    use std::time::{Duration, Instant};

    #[cfg(all(windows, feature = "physical-tests"))]
    use super::finalize_cross_volume_move;

    static GRANT_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    struct GrantTestIsolation {
        _serial: std::sync::MutexGuard<'static, ()>,
        saved: Vec<super::SessionGrant>,
    }

    impl GrantTestIsolation {
        fn acquire() -> Self {
            let serial = match GRANT_TEST_LOCK.lock() {
                Ok(guard) => guard,
                Err(poisoned) => {
                    GRANT_TEST_LOCK.clear_poison();
                    poisoned.into_inner()
                }
            };
            let saved = {
                let mut grants = super::EXTERNAL_ROOT_GRANTS
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                std::mem::take(&mut *grants)
            };
            Self {
                _serial: serial,
                saved,
            }
        }
    }

    impl Drop for GrantTestIsolation {
        fn drop(&mut self) {
            let mut grants = super::EXTERNAL_ROOT_GRANTS
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            *grants = std::mem::take(&mut self.saved);
        }
    }

    #[test]
    fn grant_high_risk_isolation_guard는_poisoned_lock을_복구한다() {
        let poisoned = std::panic::catch_unwind(|| {
            let _grant_isolation = GrantTestIsolation::acquire();
            panic!("의도한 grant isolation panic");
        });
        assert!(poisoned.is_err());
        let _recovered = GrantTestIsolation::acquire();
        assert!(!GRANT_TEST_LOCK.is_poisoned());
    }

    #[test]
    fn audit2_rename_protects_grant_root_and_allows_child() {
        let _isolation = GrantTestIsolation::acquire();
        let root = std::env::temp_dir().join(format!("mdi-audit2-rename-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let canonical = root.canonicalize().unwrap();
        register_external_root(canonical.clone()).unwrap();
        std::fs::write(root.join("child"), b"keep").unwrap();
        assert!(
            super::rename_item(path_for_webview(&canonical), "outside".into())
                .unwrap_err()
                .contains("PROTECTED_ROOT")
        );
        assert!(
            super::rename_item(path_for_webview(&canonical.join("child")), "renamed".into())
                .is_ok()
        );
        assert_eq!(std::fs::read(root.join("renamed")).unwrap(), b"keep");
        revoke_external_root_canonical(&canonical).unwrap();
        std::fs::remove_dir_all(root).unwrap();
    }

    #[cfg(all(windows, feature = "physical-tests"))]
    fn r13_physical_roots() -> (PathBuf, PathBuf) {
        let usb = PathBuf::from(
            std::env::var("MDI_R13_USB_ROOT").expect("MDI_R13_USB_ROOT 환경변수 필요"),
        );
        let local = PathBuf::from(
            std::env::var("MDI_R13_LOCAL_ROOT").expect("MDI_R13_LOCAL_ROOT 환경변수 필요"),
        );
        assert!(usb.is_absolute() && local.is_absolute());
        std::fs::create_dir_all(&usb).expect("R13 USB root 생성 실패");
        std::fs::create_dir_all(&local).expect("R13 local root 생성 실패");
        let usb_identity = read_path_metadata_identity(&usb).expect("R13 USB identity 실패");
        let local_identity = read_path_metadata_identity(&local).expect("R13 local identity 실패");
        assert_ne!(usb_identity.volume_id, local_identity.volume_id);
        (usb, local)
    }

    #[cfg(all(windows, feature = "physical-tests"))]
    #[test]
    fn r13_physical_external_identity_race() {
        let _grant_isolation = GrantTestIsolation::acquire();
        let (usb, _) = r13_physical_roots();
        let root = usb.join(format!("identity-root-{}", std::process::id()));
        let old_root = usb.join(format!("identity-old-{}", std::process::id()));
        let replacement = usb.join(format!("identity-replacement-{}", std::process::id()));
        std::fs::create_dir_all(&root).expect("identity 원본 생성 실패");
        std::fs::create_dir_all(&replacement).expect("identity 교체본 생성 실패");
        let canonical = root
            .canonicalize()
            .expect("identity 원본 canonicalize 실패");
        let original = read_path_metadata_identity(&canonical).expect("identity 원본 조회 실패");
        register_external_root(canonical).expect("identity 외장 grant 등록 실패");
        std::fs::rename(&root, &old_root).expect("identity 원본 보존 rename 실패");
        std::fs::rename(&replacement, &root).expect("identity 같은 경로 교체 실패");
        let replaced = root
            .canonicalize()
            .expect("identity 교체 경로 canonicalize 실패");
        let replacement_identity =
            read_path_metadata_identity(&replaced).expect("identity 교체본 조회 실패");
        let result = ensure_webview_session_scope(&replaced);
        let rejected = matches!(
            result,
            Err(ref message) if message.contains("SESSION_GRANT_IDENTITY_CHANGED")
        );
        println!(
            "R13_JSON:{}",
            serde_json::json!({
                "gate": "externalIdentityRace",
                "passed": rejected && !object_identity_matches(&original, &replacement_identity),
                "volumeId": original.volume_id,
                "originalFileId": original.file_id,
                "replacementFileId": replacement_identity.file_id,
                "error": result.err().unwrap_or_default()
            })
        );
        assert!(rejected);
        assert!(!object_identity_matches(&original, &replacement_identity));
        revoke_external_root_canonical(&replaced).expect("identity grant 정리 실패");
        std::fs::remove_dir_all(root).expect("identity 교체본 정리 실패");
        std::fs::remove_dir_all(old_root).expect("identity 원본 정리 실패");
    }

    #[cfg(all(windows, feature = "physical-tests"))]
    #[test]
    fn r13_physical_simultaneous_conflict() {
        use std::sync::{Arc, Barrier};
        let (usb, local) = r13_physical_roots();
        let gate_root = usb.join(format!("conflict-{}", std::process::id()));
        let source_a_root = local.join(format!("conflict-a-{}", std::process::id()));
        let source_b_root = local.join(format!("conflict-b-{}", std::process::id()));
        std::fs::create_dir_all(&gate_root).expect("conflict USB root 생성 실패");
        std::fs::create_dir_all(&source_a_root).expect("conflict A root 생성 실패");
        std::fs::create_dir_all(&source_b_root).expect("conflict B root 생성 실패");
        let source_a = source_a_root.join("same.bin");
        let source_b = source_b_root.join("same.bin");
        let target = gate_root.join("same.bin");
        std::fs::write(&source_a, vec![0xA5; 4 * 1024 * 1024]).expect("conflict A 생성 실패");
        std::fs::write(&source_b, vec![0x5A; 4 * 1024 * 1024]).expect("conflict B 생성 실패");
        begin_file_op_job("r13-conflict-a").expect("conflict job A 등록 실패");
        begin_file_op_job("r13-conflict-b").expect("conflict job B 등록 실패");
        std::env::set_var("MDI_E2E_COPY_DELAY_MS", "1");
        let barrier = Arc::new(Barrier::new(3));
        let run =
            |source: PathBuf, job_id: &'static str, barrier: Arc<Barrier>, target: PathBuf| {
                std::thread::spawn(move || {
                    barrier.wait();
                    copy_file_atomically(&source, &target, |_| !is_file_op_cancelled_for(job_id))
                })
            };
        let thread_a = run(
            source_a.clone(),
            "r13-conflict-a",
            barrier.clone(),
            target.clone(),
        );
        let thread_b = run(
            source_b.clone(),
            "r13-conflict-b",
            barrier.clone(),
            target.clone(),
        );
        barrier.wait();
        let result_a = thread_a.join().expect("conflict A thread panic");
        let result_b = thread_b.join().expect("conflict B thread panic");
        std::env::remove_var("MDI_E2E_COPY_DELAY_MS");
        finish_file_op_job("r13-conflict-a");
        finish_file_op_job("r13-conflict-b");
        let winners = usize::from(result_a.is_ok()) + usize::from(result_b.is_ok());
        let target_hash =
            crate::engine::identity::hash_file(&target).expect("conflict target hash 실패");
        let source_a_hash = crate::engine::identity::hash_file(&source_a).unwrap();
        let source_b_hash = crate::engine::identity::hash_file(&source_b).unwrap();
        let staging_entries = std::fs::read_dir(&gate_root)
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| entry.file_name().to_string_lossy().contains(".mdi-tmp-"))
            .count();
        let passed = winners == 1
            && (target_hash == source_a_hash || target_hash == source_b_hash)
            && staging_entries == 0;
        println!(
            "R13_JSON:{}",
            serde_json::json!({
                "gate": "simultaneousConflict",
                "passed": passed,
                "winnerCount": winners,
                "jobA": result_a.as_ref().map(|_| "success").unwrap_or("conflict"),
                "jobB": result_b.as_ref().map(|_| "success").unwrap_or("conflict"),
                "targetHash": target_hash,
                "stagingEntries": staging_entries
            })
        );
        assert!(passed);
        std::fs::remove_dir_all(gate_root).expect("conflict USB 정리 실패");
        std::fs::remove_dir_all(source_a_root).expect("conflict A 정리 실패");
        std::fs::remove_dir_all(source_b_root).expect("conflict B 정리 실패");
    }

    #[cfg(all(windows, feature = "physical-tests"))]
    #[test]
    fn r13_physical_cross_volume_source_delete_failure() {
        use std::os::windows::fs::OpenOptionsExt;
        let (usb, local) = r13_physical_roots();
        let source_root = local.join(format!("cross-volume-{}", std::process::id()));
        let target_root = usb.join(format!("cross-volume-{}", std::process::id()));
        std::fs::create_dir_all(&source_root).expect("cross-volume source root 실패");
        std::fs::create_dir_all(&target_root).expect("cross-volume target root 실패");
        let source = source_root.join("locked-source.bin");
        let target = target_root.join("locked-source.bin");
        std::fs::write(&source, vec![0x3C; 8 * 1024 * 1024])
            .expect("cross-volume source 생성 실패");
        let source_identity =
            read_file_identity(&source).expect("cross-volume source identity 실패");
        let target_root_identity =
            read_path_metadata_identity(&target_root).expect("cross-volume target identity 실패");
        assert_ne!(source_identity.volume_id, target_root_identity.volume_id);
        begin_file_op_job("r13-cross-volume").expect("cross-volume job 등록 실패");
        let source_digest =
            path_digest(&source, || false).expect("cross-volume source digest 실패");
        copy_file_atomically(&source, &target, |_| true).expect("cross-volume physical copy 실패");
        let delete_lock = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(0x00000001 | 0x00000002)
            .open(&source)
            .expect("cross-volume delete lock 실패");
        let result =
            finalize_cross_volume_move(&source, &target, &source_digest, "r13-cross-volume", false);
        let passed = matches!(
            result,
            Err(ref error) if error.starts_with("MOVE_SOURCE_DELETE_FAILED")
        ) && source.exists()
            && target.exists()
            && path_digest(&source, || false).unwrap() == path_digest(&target, || false).unwrap();
        println!(
            "R13_JSON:{}",
            serde_json::json!({
                "gate": "physicalCrossVolumeDeleteFailure",
                "passed": passed,
                "sourceVolumeId": source_identity.volume_id,
                "targetVolumeId": target_root_identity.volume_id,
                "sourceExists": source.exists(),
                "targetExists": target.exists(),
                "error": result.err().unwrap_or_default()
            })
        );
        assert!(passed);
        drop(delete_lock);
        finish_file_op_job("r13-cross-volume");
        std::fs::remove_dir_all(source_root).expect("cross-volume source 정리 실패");
        std::fs::remove_dir_all(target_root).expect("cross-volume target 정리 실패");
    }

    #[test]
    fn conflict_policy와_response_correlation은_명시적_값만_허용한다() {
        assert!(matches!(
            ConflictPolicy::parse("ask"),
            Ok(ConflictPolicy::Ask)
        ));
        assert!(matches!(
            ConflictPolicy::parse("auto_rename"),
            Ok(ConflictPolicy::AutoRename)
        ));
        assert!(ConflictPolicy::parse("overwrite").is_err());
        let response = FileConflictResponse {
            job_id: "job-a".to_string(),
            conflict_id: "conflict-1".to_string(),
            action: "skip".to_string(),
        };
        assert!(response.matches("job-a", "conflict-1"));
        assert!(!response.matches("job-b", "conflict-1"));
        #[cfg(windows)]
        {
            assert!(is_cross_device_error_code(17));
            assert!(!is_cross_device_error_code(5));
        }
    }

    #[test]
    fn conflict_waiter는_job_취소를_250ms_안에_관측한다() {
        let (_tx, rx) = std::sync::mpsc::channel();
        let started = Instant::now();
        let result = wait_for_conflict_response(rx, || true, Duration::from_secs(5));
        assert_eq!(result, "cancel");
        assert!(started.elapsed() < Duration::from_millis(250));
    }

    #[test]
    fn cross_volume_move용_digest는_내용과_트리_변경을_구분한다() {
        let root =
            std::env::temp_dir().join(format!("mdi-cleaner-path-digest-{}", std::process::id()));
        let source = root.join("source");
        let copy = root.join("copy");
        std::fs::create_dir_all(source.join("nested")).expect("digest source 생성 실패");
        std::fs::write(source.join("nested").join("a.bin"), b"AAAA")
            .expect("digest source 파일 생성 실패");
        std::fs::create_dir_all(copy.join("nested")).expect("digest copy 생성 실패");
        std::fs::write(copy.join("nested").join("a.bin"), b"AAAA")
            .expect("digest copy 파일 생성 실패");

        let source_digest = path_digest(&source, || false).expect("source digest 실패");
        let copy_digest = path_digest(&copy, || false).expect("copy digest 실패");
        assert_eq!(source_digest, copy_digest);
        std::fs::write(copy.join("nested").join("a.bin"), b"BBBB").expect("digest copy 변경 실패");
        assert_ne!(
            source_digest,
            path_digest(&copy, || false).expect("변경 digest 실패")
        );
        std::fs::remove_dir_all(root).expect("digest fixture 정리 실패");
    }

    #[test]
    fn move_completed_paths는_대상이_아닌_소비된_원본을_기록한다() {
        let mut result = FileOpResult {
            success: 1,
            skipped: 0,
            partial: 0,
            cancelled: false,
            errors: Vec::new(),
            total_bytes: 4,
            completed_paths: Vec::new(),
        };
        let source = PathBuf::from(r"C:\Source\done.txt");
        record_completed_move_source(&mut result, &source);
        assert_eq!(result.completed_paths, vec![r"C:\Source\done.txt"]);
    }

    #[test]
    fn archive_capacity는_예상출력과_최소_2gib_reserve를_요구한다() {
        let gib = 1024u64 * 1024 * 1024;
        assert!(ensure_archive_capacity(5 * gib, 3 * gib).is_ok());
        assert!(matches!(
            ensure_archive_capacity(4 * gib, 3 * gib),
            Err(message) if message.contains("ARCHIVE_DISK_SPACE_INSUFFICIENT")
        ));
    }

    #[test]
    fn archive_marker는_위조_pid와_이름으로_staging을_삭제하지_않는다() {
        let root = std::env::temp_dir().join(format!(
            "mdi-cleaner-archive-recovery-{}",
            std::process::id()
        ));
        let owned = root.join(".mdi-extract-owned");
        let unowned = root.join(".mdi-extract-user-data");
        std::fs::create_dir_all(&owned).expect("owned staging 생성 실패");
        std::fs::create_dir_all(&unowned).expect("unowned staging 생성 실패");
        write_archive_owner_marker(&owned, true, 0).expect("archive marker 쓰기 실패");

        let recovered = recover_archive_staging(&root).expect("archive recovery 실패");
        assert_eq!(recovered, 0);
        assert!(
            owned.exists(),
            "사용자 쓰기 가능한 marker는 삭제 권한이 아니다"
        );
        assert!(unowned.exists());
        std::fs::remove_dir_all(root).expect("archive recovery fixture 정리 실패");
    }

    #[test]
    fn 빈_파일_복사는_commit_직전_취소를_확인한다() {
        let root =
            std::env::temp_dir().join(format!("mdi-cleaner-empty-cancel-{}", std::process::id()));
        let source = root.join("empty.bin");
        let target = root.join("target.bin");
        std::fs::create_dir_all(&root).expect("fixture 생성 실패");
        std::fs::write(&source, []).expect("빈 파일 생성 실패");
        let result = copy_file_atomically(&source, &target, |_| false);
        assert!(result.is_err());
        assert!(!target.exists());
        std::fs::remove_dir_all(root).expect("fixture 정리 실패");
    }

    #[test]
    fn windows_shell_execute는_32보다_큰_반환값만_성공으로_판정한다() {
        assert!(!shell_execute_succeeded(0));
        assert!(!shell_execute_succeeded(32));
        assert!(shell_execute_succeeded(33));
    }

    #[test]
    fn properties_job은_request_id별로_취소되고_완료시_정리된다() {
        finish_properties_job("props-a");
        finish_properties_job("props-b");
        begin_properties_job("props-a").expect("props A 등록 실패");
        begin_properties_job("props-b").expect("props B 등록 실패");
        cancel_properties_job_for("props-a").expect("props A 취소 실패");
        assert!(is_properties_cancelled("props-a"));
        assert!(!is_properties_cancelled("props-b"));
        finish_properties_job("props-a");
        finish_properties_job("props-b");
        assert!(is_properties_cancelled("props-a"));
    }

    #[test]
    fn thumbnail_cache는_개수와_총량_상한으로_eviction한다() {
        let root = std::env::temp_dir().join(format!(
            "mdi-cleaner-thumbnail-eviction-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&root).expect("thumbnail eviction 폴더 생성 실패");
        for index in 0..4 {
            std::fs::write(root.join(format!("{index}.png")), vec![0u8; 16])
                .expect("thumbnail eviction 파일 생성 실패");
        }
        assert_eq!(prune_thumbnail_cache_at(&root, 2, 32), 2);
        assert_eq!(
            std::fs::read_dir(&root)
                .expect("thumbnail eviction 결과 읽기 실패")
                .count(),
            2
        );
        std::fs::remove_dir_all(root).expect("thumbnail eviction fixture 정리 실패");
    }

    #[test]
    fn 같은_크기_내용_변경과_같은_경로_교체는_file_identity가_달라진다() {
        let root =
            std::env::temp_dir().join(format!("mdi-cleaner-file-identity-{}", std::process::id()));
        let path = root.join("item.bin");
        std::fs::create_dir_all(&root).expect("identity fixture 폴더 생성 실패");
        std::fs::write(&path, b"AAAA").expect("identity 원본 생성 실패");
        let original = read_file_identity(&path).expect("identity 원본 조회 실패");

        std::fs::write(&path, b"BBBB").expect("identity 내용 변경 실패");
        let mutated = read_file_identity(&path).expect("identity 변경본 조회 실패");
        assert!(!identities_match(&original, &mutated));

        std::fs::remove_file(&path).expect("identity 원본 제거 실패");
        std::fs::write(&path, b"AAAA").expect("identity 교체본 생성 실패");
        let replaced = read_file_identity(&path).expect("identity 교체본 조회 실패");
        assert!(!identities_match(&original, &replaced));

        std::fs::remove_dir_all(root).expect("identity fixture 정리 실패");
    }

    #[test]
    fn grant_high_risk_session_root는_보호되고_변경된_verified_delete는_삭제_전에_거부된다() {
        let _grant_isolation = GrantTestIsolation::acquire();
        let root =
            std::env::temp_dir().join(format!("mdi-cleaner-delete-guard-{}", std::process::id()));
        let path = root.join("item.bin");
        std::fs::create_dir_all(&root).expect("delete guard fixture 폴더 생성 실패");
        std::fs::write(&path, b"AAAA").expect("delete guard 원본 생성 실패");
        let canonical_root = root
            .canonicalize()
            .expect("delete guard root canonicalize 실패");
        register_external_root(canonical_root.clone()).expect("delete guard grant 실패");
        assert!(is_protected_root(&canonical_root));

        let expected = read_file_identity(&path).expect("delete guard identity 조회 실패");
        std::fs::write(&path, b"BBBB").expect("delete guard 내용 변경 실패");
        let item = VerifiedDeleteItem {
            path: path.to_string_lossy().to_string(),
            expected,
        };
        assert!(matches!(
            validate_verified_delete_identity(&item),
            Err(message) if message.contains("STALE_FILE_IDENTITY")
        ));
        assert!(path.exists(), "검증 실패 항목은 삭제되지 않아야 합니다");

        revoke_external_root_canonical(&canonical_root).expect("delete guard grant 철회 실패");
        std::fs::remove_dir_all(root).expect("delete guard fixture 정리 실패");
    }

    #[test]
    fn grant_high_risk_verified_delete는_batch_사이_path_교체를_거부한다() {
        let _grant_isolation = GrantTestIsolation::acquire();
        let root =
            std::env::temp_dir().join(format!("mdi-cleaner-delete-batch-{}", std::process::id()));
        let first = root.join("first.bin");
        let second = root.join("second.bin");
        std::fs::create_dir_all(&root).expect("fixture 생성 실패");
        let canonical_root = root.canonicalize().expect("canonicalize 실패");
        register_external_root(canonical_root.clone()).expect("grant 실패");
        std::fs::write(&first, b"AAAA").expect("first 생성 실패");
        std::fs::write(&second, b"BBBB").expect("second 생성 실패");
        let items = vec![
            VerifiedDeleteItem {
                path: first.to_string_lossy().into_owned(),
                expected: read_file_identity(&first).unwrap(),
            },
            VerifiedDeleteItem {
                path: second.to_string_lossy().into_owned(),
                expected: read_file_identity(&second).unwrap(),
            },
        ];
        let mut calls = 0;
        let result = delete_verified_items_with(&items, |path| {
            calls += 1;
            std::fs::remove_file(path).map_err(|error| error.to_string())?;
            if calls == 1 {
                std::fs::remove_file(&second).unwrap();
                std::fs::write(&second, b"CCCC").unwrap();
            }
            Ok(())
        });
        assert_eq!(result.success, 1);
        assert!(second.exists());
        assert!(result
            .errors
            .iter()
            .any(|error| error.contains("STALE_FILE_IDENTITY")));
        revoke_external_root_canonical(&canonical_root).expect("grant 철회 실패");
        std::fs::remove_dir_all(root).expect("fixture 정리 실패");
    }

    #[test]
    fn grant_high_risk_session_grant_root가_같은_문자열의_다른_object로_교체되면_무효화된다() {
        let _grant_isolation = GrantTestIsolation::acquire();
        let root =
            std::env::temp_dir().join(format!("mdi-cleaner-grant-identity-{}", std::process::id()));
        let replacement_source = root.with_extension("replacement");
        std::fs::create_dir_all(&root).expect("grant identity 원본 생성 실패");
        std::fs::create_dir_all(&replacement_source).expect("grant identity 교체 원본 생성 실패");
        let canonical = root
            .canonicalize()
            .expect("grant identity canonicalize 실패");
        let original_identity =
            read_path_metadata_identity(&canonical).expect("grant identity 원본 identity 실패");
        assert!(!webview_standard_roots()
            .iter()
            .any(|base| path_is_within_root(&canonical, base)));
        register_external_root(canonical.clone()).expect("grant identity 등록 실패");
        std::fs::remove_dir_all(&root).expect("grant identity 원본 제거 실패");
        std::fs::rename(&replacement_source, &root).expect("grant identity 교체본 rename 실패");
        let replacement = root
            .canonicalize()
            .expect("grant identity 교체본 canonicalize 실패");
        let replacement_identity =
            read_path_metadata_identity(&replacement).expect("grant identity 교체본 identity 실패");
        assert!(!object_identity_matches(
            &original_identity,
            &replacement_identity
        ));

        assert!(matches!(
            ensure_webview_session_scope(&replacement),
            Err(message) if message.contains("SESSION_GRANT_IDENTITY_CHANGED")
        ));
        assert!(!session_grants_snapshot().contains(&replacement));
        std::fs::remove_dir_all(root).expect("grant identity fixture 정리 실패");
    }

    #[test]
    fn grant_high_risk_unrelated_scope검사는_invalid_grant_error를_지우지_않는다() {
        let _grant_isolation = GrantTestIsolation::acquire();
        let root = std::env::temp_dir().join(format!(
            "mdi-cleaner-grant-tombstone-{}",
            std::process::id()
        ));
        let replacement_source = root.with_extension("replacement");
        std::fs::create_dir_all(&root).expect("grant tombstone 원본 생성 실패");
        std::fs::create_dir_all(&replacement_source).expect("grant tombstone 교체본 생성 실패");
        let canonical = root
            .canonicalize()
            .expect("grant tombstone canonicalize 실패");
        register_external_root(canonical).expect("grant tombstone 등록 실패");
        std::fs::remove_dir_all(&root).expect("grant tombstone 원본 제거 실패");
        std::fs::rename(&replacement_source, &root).expect("grant tombstone 교체 실패");
        let replacement = root
            .canonicalize()
            .expect("grant tombstone 교체본 확인 실패");

        let _ = ensure_webview_session_scope(Path::new(r"C:\Windows"));
        let result = ensure_webview_session_scope(&replacement);
        std::fs::remove_dir_all(root).expect("grant tombstone fixture 정리 실패");
        assert!(matches!(
            result,
            Err(message) if message.contains("SESSION_GRANT_IDENTITY_CHANGED")
        ));
    }

    #[test]
    fn 원본_폴더_내부_대상은_재귀_작업으로_판정한다() {
        // 테스트마다 독립 임시 경로를 만들고, canonicalize 가능한 실제 디렉터리를 사용한다.
        let root =
            std::env::temp_dir().join(format!("mdi-cleaner-path-guard-{}", std::process::id()));
        let source = root.join("source");
        let child = source.join("child");
        let sibling = root.join("sibling");
        std::fs::create_dir_all(&child).expect("테스트 하위 폴더 생성 실패");
        std::fs::create_dir_all(&sibling).expect("테스트 형제 폴더 생성 실패");

        assert!(is_same_or_descendant_path(&source, &source));
        assert!(is_same_or_descendant_path(&source, &child));
        assert!(!is_same_or_descendant_path(&source, &sibling));

        std::fs::remove_dir_all(&root).expect("테스트 임시 폴더 정리 실패");
    }

    #[test]
    fn 취소된_파일_복사는_대상과_임시파일을_남기지_않는다() {
        let root =
            std::env::temp_dir().join(format!("mdi-cleaner-copy-rollback-{}", std::process::id()));
        let source = root.join("source.bin");
        let target = root.join("target.bin");
        std::fs::create_dir_all(&root).expect("테스트 폴더 생성 실패");
        std::fs::write(&source, vec![7u8; 128 * 1024]).expect("테스트 원본 생성 실패");

        let mut chunks = 0usize;
        let result = copy_file_atomically(&source, &target, |_| {
            chunks += 1;
            chunks < 1
        });

        assert!(result.is_err());
        assert!(!target.exists());
        let leftovers = std::fs::read_dir(&root)
            .expect("테스트 폴더 읽기 실패")
            .flatten()
            .filter(|entry| entry.file_name().to_string_lossy().contains("mdi-tmp"))
            .count();
        assert_eq!(leftovers, 0);
        std::fs::remove_dir_all(&root).expect("테스트 임시 폴더 정리 실패");
    }

    #[test]
    fn 썸네일_키는_파일_크기와_나노초_수정시각을_포함한다() {
        let base = thumbnail_cache_key("C:/image.png", 100, 1_000_000_001, 120, 120);
        let size_changed = thumbnail_cache_key("C:/image.png", 101, 1_000_000_001, 120, 120);
        let time_changed = thumbnail_cache_key("C:/image.png", 100, 1_000_000_002, 120, 120);
        assert_ne!(base, size_changed);
        assert_ne!(base, time_changed);
    }

    #[test]
    fn 압축_메타데이터가_자원_예산을_넘으면_거부한다() {
        let limits = ArchiveLimits {
            max_entries: 2,
            max_total_bytes: 1_000,
            max_entry_bytes: 800,
            max_ratio: 10,
        };
        assert!(validate_archive_metadata(&[(400, 100), (500, 100)], limits).is_ok());
        assert!(validate_archive_metadata(&[(400, 10)], limits).is_err());
        assert!(validate_archive_metadata(&[(900, 100)], limits).is_err());
        assert!(validate_archive_metadata(&[(400, 100), (400, 100), (1, 1)], limits).is_err());
    }

    #[test]
    fn ipc_경로는_절대경로만_허용하고_장치_경로를_거부한다() {
        assert!(validate_ipc_path("relative/file.txt", false).is_err());
        assert!(validate_ipc_path(r"\\.\PhysicalDrive0", false).is_err());
    }

    #[test]
    fn 압축_취소는_작업_id별로_격리된다() {
        finish_archive_job("archive-a");
        finish_archive_job("archive-b");
        begin_archive_job("archive-a").expect("A 작업 등록 실패");
        begin_archive_job("archive-b").expect("B 작업 등록 실패");
        cancel_archive_job("archive-a".to_string()).expect("압축 취소 설정 실패");
        assert!(is_archive_cancelled("archive-a"));
        assert!(!is_archive_cancelled("archive-b"));
        finish_archive_job("archive-a");
        finish_archive_job("archive-b");
    }

    #[test]
    fn 복사_이동_취소는_file_op_job_id별로_격리된다() {
        finish_file_op_job("file-a");
        finish_file_op_job("file-b");
        begin_file_op_job("file-a").expect("A file job 등록 실패");
        begin_file_op_job("file-b").expect("B file job 등록 실패");
        cancel_file_op_for("file-a").expect("A file job 취소 실패");
        assert!(is_file_op_cancelled_for("file-a"));
        assert!(!is_file_op_cancelled_for("file-b"));
        finish_file_op_job("file-a");
        finish_file_op_job("file-b");
    }

    #[test]
    fn 파일_작업_사전_용량_계산은_지정_job_취소를_즉시_반영한다() {
        let root =
            std::env::temp_dir().join(format!("mdi-cleaner-fileop-count-{}", std::process::id()));
        std::fs::create_dir_all(&root).expect("file op count fixture 생성 실패");
        for index in 0..20 {
            std::fs::write(root.join(format!("{index}.bin")), b"x")
                .expect("file op count fixture 파일 생성 실패");
        }
        finish_file_op_job("count-job");
        begin_file_op_job("count-job").expect("count job 등록 실패");
        cancel_file_op_for("count-job").expect("count job 취소 실패");
        let result = count_total_bytes_for(std::slice::from_ref(&root), "count-job");
        assert!(matches!(result, Err(message) if message.contains("FILE_OP_CANCELLED")));
        finish_file_op_job("count-job");
        std::fs::remove_dir_all(root).expect("file op count fixture 정리 실패");
    }

    #[test]
    fn grant_high_risk_webview_기본_scope는_home_전체를_허용하지_않는다() {
        let _grant_isolation = GrantTestIsolation::acquire();
        let home = dirs::home_dir()
            .expect("home 확인 실패")
            .canonicalize()
            .expect("home canonicalize 실패");
        let roots = webview_standard_roots();
        assert!(!roots.iter().any(|root| root == &home));
        assert!(validate_ipc_path(r"C:\Windows", true).is_err());
    }

    #[test]
    fn grant_high_risk_external_session_grant는_선택_root와_후손만_허용하고_철회된다() {
        let _grant_isolation = GrantTestIsolation::acquire();
        let root =
            std::env::temp_dir().join(format!("mdi-cleaner-session-grant-{}", std::process::id()));
        let child = root.join("child");
        std::fs::create_dir_all(&child).expect("grant fixture 생성 실패");
        let canonical = root.canonicalize().expect("grant root canonicalize 실패");
        let canonical_child = child.canonicalize().expect("grant child canonicalize 실패");

        register_external_root(canonical.clone()).expect("session grant 등록 실패");
        assert!(validate_ipc_path(&child.to_string_lossy(), true).is_ok());
        revoke_external_root_canonical(&canonical).expect("session grant 철회 실패");
        assert!(!session_grants_snapshot().contains(&canonical));
        assert!(path_is_within_root(&canonical_child, &canonical));
        assert!(!path_is_within_root(
            &canonical.with_extension("sibling"),
            &canonical
        ));

        std::fs::remove_dir_all(root).expect("grant fixture 정리 실패");
    }

    #[test]
    fn 압축_작업_id는_동시에_중복_등록할_수_없다() {
        finish_archive_job("archive-duplicate");
        begin_archive_job("archive-duplicate").expect("첫 작업 등록 실패");
        assert!(begin_archive_job("archive-duplicate").is_err());
        finish_archive_job("archive-duplicate");
    }

    #[test]
    fn 재귀_경계는_일반_디렉터리만_허용한다() {
        let root =
            std::env::temp_dir().join(format!("mdi-cleaner-recursion-{}", std::process::id()));
        let file = root.join("file.txt");
        std::fs::create_dir_all(&root).expect("테스트 디렉터리 생성 실패");
        std::fs::write(&file, b"test").expect("테스트 파일 생성 실패");
        assert!(is_safe_recursive_directory(&root));
        assert!(!is_safe_recursive_directory(&file));
        std::fs::remove_dir_all(&root).expect("테스트 디렉터리 정리 실패");
    }

    #[test]
    fn zip_항목_수는_archive_파싱_전에_끝_레코드에서_거부된다() {
        let path =
            std::env::temp_dir().join(format!("mdi-cleaner-eocd-{}.zip", std::process::id()));
        let mut eocd = vec![0u8; 22];
        eocd[0..4].copy_from_slice(&[0x50, 0x4b, 0x05, 0x06]);
        eocd[10..12].copy_from_slice(&65_001u16.to_le_bytes());
        std::fs::write(&path, eocd).expect("테스트 ZIP 끝 레코드 생성 실패");
        assert!(validate_zip_container_limits(&path).is_err());
        std::fs::remove_file(path).expect("테스트 ZIP 정리 실패");
    }

    #[test]
    fn zip_comment_내부의_가짜_eocd는_끝_레코드로_인정하지_않는다() {
        let path = std::env::temp_dir().join(format!(
            "mdi-cleaner-eocd-comment-{}.zip",
            std::process::id()
        ));
        let mut bytes = vec![0u8; 44];
        bytes[0..4].copy_from_slice(&[0x50, 0x4b, 0x05, 0x06]);
        bytes[8..10].copy_from_slice(&65_001u16.to_le_bytes());
        bytes[10..12].copy_from_slice(&65_001u16.to_le_bytes());
        bytes[20..22].copy_from_slice(&22u16.to_le_bytes());
        bytes[22..26].copy_from_slice(&[0x50, 0x4b, 0x05, 0x06]);
        bytes[42..44].copy_from_slice(&1u16.to_le_bytes());
        std::fs::write(&path, bytes).expect("가짜 EOCD 테스트 파일 생성 실패");
        assert!(validate_zip_container_limits(&path).is_err());
        std::fs::remove_file(path).expect("가짜 EOCD 테스트 파일 정리 실패");
    }

    #[test]
    fn unc_경로는_windows_공식_extended_형식으로_변환한다() {
        assert_eq!(
            to_long_path(std::path::Path::new(r"\\server\share\folder\file.txt")),
            std::path::PathBuf::from(r"\\?\UNC\server\share\folder\file.txt")
        );
        assert_eq!(
            to_long_path(std::path::Path::new(r"C:\folder\file.txt")),
            std::path::PathBuf::from(r"\\?\C:\folder\file.txt")
        );
    }

    #[test]
    fn canonical_windows_경로는_webview_일반_표기로_복원한다() {
        assert_eq!(
            path_for_webview(std::path::Path::new(r"\\?\C:\Users\tester\folder")),
            r"C:\Users\tester\folder"
        );
        assert_eq!(
            path_for_webview(std::path::Path::new(r"\\?\UNC\server\share\folder")),
            r"\\server\share\folder"
        );
    }

    #[cfg(windows)]
    #[test]
    fn 길이_260자_초과_unc_경로를_생성하고_읽는다() {
        let current = std::env::current_dir().expect("현재 프로젝트 경로 확인 실패");
        let current_text = current.to_string_lossy();
        let drive = current_text
            .chars()
            .next()
            .expect("프로젝트 드라이브 문자 확인 실패");
        let relative = current_text
            .get(3..)
            .expect("프로젝트 드라이브 상대 경로 확인 실패");
        let fixture_root = format!(
            r"\\localhost\{}$\{}\.unc-fixture-{}",
            drive,
            relative,
            std::process::id()
        );
        let mut deep = PathBuf::from(&fixture_root);
        while deep.to_string_lossy().len() <= 270 {
            deep.push("long-unc-component-01");
        }
        std::fs::create_dir_all(to_long_path(&deep)).expect("260자 초과 UNC 폴더 생성 실패");
        let file = deep.join("probe.txt");
        std::fs::write(to_long_path(&file), b"unc-ok").expect("UNC 파일 쓰기 실패");
        assert_eq!(
            std::fs::read(to_long_path(&file)).expect("UNC 파일 읽기 실패"),
            b"unc-ok"
        );
        let copied = deep.join("probe-copy.txt");
        copy_file_atomically(&file, &copied, |_| true).expect("UNC 파일 복사 실패");
        assert_eq!(
            std::fs::read(to_long_path(&copied)).expect("복사된 UNC 파일 읽기 실패"),
            b"unc-ok"
        );
        let summary = enumerate_archive_inputs(
            std::slice::from_ref(&deep),
            ArchiveLimits {
                max_entries: 10,
                max_total_bytes: 1_000,
                max_entry_bytes: 100,
                max_ratio: 10,
            },
            || false,
            |_, _, _| {},
        )
        .expect("UNC 압축 사전 열거 실패");
        assert_eq!(summary.total_bytes, 12);
        let mapped_drive = Path::new(r"G:\");
        if mapped_drive.exists() {
            std::fs::read_dir(to_long_path(mapped_drive)).expect("mapped drive 조회 실패");
        }
        std::fs::remove_dir_all(to_long_path(Path::new(&fixture_root)))
            .expect("UNC fixture 정리 실패");
    }

    #[test]
    fn 압축_사전_열거는_취소되면_전체_순회를_중단한다() {
        let root = std::env::temp_dir().join(format!(
            "mdi-cleaner-enumerate-cancel-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&root).expect("열거 테스트 폴더 생성 실패");
        for index in 0..20 {
            std::fs::write(root.join(format!("{index}.bin")), [index as u8])
                .expect("열거 테스트 파일 생성 실패");
        }
        let limits = ArchiveLimits {
            max_entries: 100,
            max_total_bytes: 1_000,
            max_entry_bytes: 100,
            max_ratio: 10,
        };
        let mut checks = 0usize;
        let mut progress = Vec::new();
        let started = Instant::now();
        let result = enumerate_archive_inputs(
            std::slice::from_ref(&root),
            limits,
            || {
                checks += 1;
                checks > 4
            },
            |items, bytes, _| progress.push((items, bytes)),
        );
        assert!(result.is_err());
        assert!(checks < 20);
        assert!(!progress.is_empty());
        assert!(started.elapsed() < Duration::from_millis(500));
        std::fs::remove_dir_all(root).expect("열거 테스트 폴더 정리 실패");
    }

    #[test]
    fn 압축_사전_열거는_sparse_파일이_단일_입력_예산을_넘으면_거부한다() {
        let path = std::env::temp_dir().join(format!(
            "mdi-cleaner-sparse-input-{}.bin",
            std::process::id()
        ));
        let file = File::create(&path).expect("sparse 입력 fixture 생성 실패");
        file.set_len(801)
            .expect("sparse 입력 fixture 크기 설정 실패");
        let result = enumerate_archive_inputs(
            std::slice::from_ref(&path),
            ArchiveLimits {
                max_entries: 2,
                max_total_bytes: 1_000,
                max_entry_bytes: 800,
                max_ratio: 10,
            },
            || false,
            |_, _, _| {},
        );
        assert!(matches!(result, Err(message) if message.contains("단일 입력 크기")));
        std::fs::remove_file(path).expect("sparse 입력 fixture 정리 실패");
    }

    #[test]
    fn 압축_사전_열거는_항목_수와_총량_예산을_각각_거부한다() {
        let root =
            std::env::temp_dir().join(format!("mdi-cleaner-input-budgets-{}", std::process::id()));
        std::fs::create_dir_all(&root).expect("입력 예산 fixture 폴더 생성 실패");
        for index in 0..3 {
            std::fs::write(root.join(format!("{index}.bin")), vec![0u8; 400])
                .expect("입력 예산 fixture 파일 생성 실패");
        }
        let count_result = enumerate_archive_inputs(
            std::slice::from_ref(&root),
            ArchiveLimits {
                max_entries: 2,
                max_total_bytes: 10_000,
                max_entry_bytes: 1_000,
                max_ratio: 10,
            },
            || false,
            |_, _, _| {},
        );
        assert!(matches!(count_result, Err(message) if message.contains("항목 수 한도")));

        let total_result = enumerate_archive_inputs(
            std::slice::from_ref(&root),
            ArchiveLimits {
                max_entries: 10,
                max_total_bytes: 1_000,
                max_entry_bytes: 1_000,
                max_ratio: 10,
            },
            || false,
            |_, _, _| {},
        );
        assert!(matches!(total_result, Err(message) if message.contains("총 입력 크기 한도")));
        std::fs::remove_dir_all(root).expect("입력 예산 fixture 폴더 정리 실패");

        let exact_root =
            std::env::temp_dir().join(format!("mdi-cleaner-input-exact-{}", std::process::id()));
        std::fs::create_dir_all(&exact_root).expect("정확한 입력 예산 폴더 생성 실패");
        std::fs::write(exact_root.join("a.bin"), vec![0u8; 400])
            .expect("정확한 입력 예산 A 파일 생성 실패");
        std::fs::write(exact_root.join("b.bin"), vec![0u8; 600])
            .expect("정확한 입력 예산 B 파일 생성 실패");
        let exact = enumerate_archive_inputs(
            std::slice::from_ref(&exact_root),
            ArchiveLimits {
                max_entries: 3,
                max_total_bytes: 1_000,
                max_entry_bytes: 600,
                max_ratio: 10,
            },
            || false,
            |_, _, _| {},
        )
        .expect("정확한 입력 예산은 허용되어야 합니다");
        assert_eq!(exact.entries, 3);
        assert_eq!(exact.total_bytes, 1_000);
        std::fs::remove_dir_all(exact_root).expect("정확한 입력 예산 폴더 정리 실패");
    }

    #[cfg(windows)]
    #[test]
    fn 압축_사전_열거는_nested_junction을_거부한다() {
        let fixture = std::env::temp_dir().join(format!(
            "mdi-cleaner-archive-junction-{}",
            std::process::id()
        ));
        let root = fixture.join("root");
        let outside = fixture.join("outside");
        let junction = root.join("nested-link");
        std::fs::create_dir_all(&root).expect("nested link 테스트 폴더 생성 실패");
        std::fs::create_dir_all(&outside).expect("nested link 외부 폴더 생성 실패");
        std::fs::write(outside.join("outside.txt"), b"outside")
            .expect("nested link 외부 파일 생성 실패");
        let status = std::process::Command::new("cmd.exe")
            .arg("/d")
            .arg("/c")
            .arg("mklink")
            .arg("/J")
            .arg(&junction)
            .arg(&outside)
            .status()
            .expect("archive junction 생성 command 실패");
        assert!(status.success(), "archive junction 생성 실패");
        let result = enumerate_archive_inputs(
            std::slice::from_ref(&root),
            ArchiveLimits {
                max_entries: 100,
                max_total_bytes: 1_000,
                max_entry_bytes: 100,
                max_ratio: 10,
            },
            || false,
            |_, _, _| {},
        );
        std::fs::remove_dir(&junction).expect("archive junction 정리 실패");
        std::fs::remove_dir_all(&fixture).expect("archive junction fixture 정리 실패");
        assert!(matches!(result, Err(message) if message.contains("ARCHIVE_LINK_FORBIDDEN")));
    }

    #[test]
    fn windows_reparse_속성은_재귀_금지_항목으로_판정한다() {
        assert!(is_symlink_or_reparse_flags(false, 0x400));
        assert!(is_symlink_or_reparse_flags(true, 0));
        assert!(!is_symlink_or_reparse_flags(false, 0));
    }

    #[cfg(windows)]
    #[test]
    fn 사용자_홈의_실제_reparse_항목은_archive_입력에서_거부된다() {
        let home = dirs::home_dir().expect("사용자 홈 경로 확인 실패");
        let reparse = std::fs::read_dir(&home)
            .expect("사용자 홈 읽기 실패")
            .flatten()
            .find_map(|entry| {
                std::fs::symlink_metadata(entry.path())
                    .ok()
                    .filter(metadata_is_symlink_or_reparse)
                    .map(|_| entry.path())
            })
            .expect("사용자 홈에서 reparse fixture를 찾지 못했습니다");
        let result = enumerate_archive_inputs(
            std::slice::from_ref(&reparse),
            ArchiveLimits {
                max_entries: 100,
                max_total_bytes: 1_000,
                max_entry_bytes: 100,
                max_ratio: 10,
            },
            || false,
            |_, _, _| {},
        );
        assert!(matches!(result, Err(message) if message.contains("ARCHIVE_LINK_FORBIDDEN")));
    }

    #[test]
    fn archive_이벤트는_150ms_안에_중복_발행하지_않고_완료는_강제한다() {
        let start = Instant::now();
        let mut throttle = ArchiveEventThrottle::new(Duration::from_millis(150));
        assert!(throttle.should_emit(start, true));
        assert!(!throttle.should_emit(start + Duration::from_millis(10), false));
        assert!(throttle.should_emit(start + Duration::from_millis(150), false));
        assert!(!throttle.should_emit(start + Duration::from_millis(200), false));
        assert!(throttle.should_emit(start + Duration::from_millis(201), true));
    }

    #[test]
    fn 대용량_20gib_청크_시뮬레이션의_archive_이벤트_수는_시간_상한을_따른다() {
        let start = Instant::now();
        let mut throttle = ArchiveEventThrottle::new(Duration::from_millis(150));
        let chunks = (20u64 * 1024 * 1024 * 1024) / (64 * 1024);
        let mut events = 1usize;
        let mut payload_bytes = vec![0u64];
        for index in 0..chunks {
            let now = start + Duration::from_millis(index);
            if throttle.should_emit(now, false) {
                events += 1;
                payload_bytes.push((index + 1) * 64 * 1024);
            }
        }
        if throttle.should_emit(start + Duration::from_millis(chunks), true) {
            events += 1;
            payload_bytes.push(20u64 * 1024 * 1024 * 1024);
        }
        assert!(events <= (chunks / 150 + 3) as usize);
        assert!(events < chunks as usize / 100);
        assert!(payload_bytes.windows(2).all(|pair| pair[0] <= pair[1]));
        assert_eq!(
            payload_bytes.last().copied(),
            Some(20u64 * 1024 * 1024 * 1024)
        );
    }

    #[test]
    fn grant_high_risk_텍스트_미리보기는_10mib_초과_파일을_backend에서_거부한다() {
        let _grant_isolation = GrantTestIsolation::acquire();
        let temp_root = std::env::temp_dir()
            .canonicalize()
            .expect("임시 폴더 canonicalize 실패");
        register_external_root(temp_root.clone()).expect("텍스트 fixture grant 실패");
        let path =
            std::env::temp_dir().join(format!("mdi-cleaner-large-text-{}.txt", std::process::id()));
        let file = File::create(&path).expect("대용량 텍스트 fixture 생성 실패");
        file.set_len(10 * 1024 * 1024 + 1)
            .expect("대용량 텍스트 fixture 크기 설정 실패");
        let result = read_text_file_sync(path.to_string_lossy().to_string(), 100 * 1024);
        assert!(matches!(result, Err(message) if message.contains("FILE_TOO_LARGE")));
        std::fs::remove_file(path).expect("대용량 텍스트 fixture 정리 실패");

        let boundary = std::env::temp_dir().join(format!(
            "mdi-cleaner-boundary-text-{}.txt",
            std::process::id()
        ));
        let boundary_file = File::create(&boundary).expect("경계 텍스트 fixture 생성 실패");
        boundary_file
            .set_len(10 * 1024 * 1024)
            .expect("경계 텍스트 fixture 크기 설정 실패");
        assert!(read_text_file_sync(boundary.to_string_lossy().to_string(), 1).is_ok());
        std::fs::remove_file(boundary).expect("경계 텍스트 fixture 정리 실패");
        revoke_external_root_canonical(&temp_root).expect("텍스트 fixture grant 철회 실패");
    }
}
