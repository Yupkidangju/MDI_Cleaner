// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod engine;

use engine::scanner::{
    is_scan_cancelled, reset_scan_cancel, scan_path_with_grouping_progress, set_scan_cancelled,
};
use serde::Serialize;
use std::fs::File;
use std::path::PathBuf;
use tauri::{Emitter, Listener, Window};
use zip::ZipArchive;

#[derive(Serialize, Clone)]
struct ScanProgress {
    processed: usize,
    total: usize,
    percent: u8,
}

// [v1.0.0] 그룹핑 진행률 이벤트 페이로드
#[derive(Serialize, Clone)]
struct GroupingProgress {
    processed: usize,
    total: usize,
    percent: u8,
    phase: String,
}

#[derive(Serialize, Clone)]
struct SystemPath {
    label: String,
    path: String,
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
fn get_system_paths() -> Vec<SystemPath> {
    let mut paths = Vec::new();

    // Use dirs crate for cross-platform standard directories
    if let Some(home) = dirs::home_dir() {
        paths.push(SystemPath {
            label: "Home".to_string(),
            path: home.to_string_lossy().to_string(),
        });
    }

    if let Some(desktop) = dirs::desktop_dir() {
        paths.push(SystemPath {
            label: "Desktop".to_string(),
            path: desktop.to_string_lossy().to_string(),
        });
    }

    if let Some(documents) = dirs::document_dir() {
        paths.push(SystemPath {
            label: "Documents".to_string(),
            path: documents.to_string_lossy().to_string(),
        });
    }

    if let Some(downloads) = dirs::download_dir() {
        paths.push(SystemPath {
            label: "Downloads".to_string(),
            path: downloads.to_string_lossy().to_string(),
        });
    }

    // Windows Drives
    #[cfg(target_os = "windows")]
    {
        for drive in b'A'..=b'Z' {
            let drive_str = format!("{}:\\", drive as char);
            let drive_path = PathBuf::from(&drive_str);
            if drive_path.exists() {
                paths.push(SystemPath {
                    label: format!("Drive ({}:)", drive as char),
                    path: drive_str,
                });
            }
        }
    }

    paths
}

// [v0.2.0] 스캔 시작 전 취소 플래그 초기화
#[tauri::command]
fn prepare_scan() {
    reset_scan_cancel();
}

// [v0.2.0] 스캔 취소 명령
#[tauri::command]
fn cancel_scan() {
    set_scan_cancelled();
}

// [v1.0.0] 스캔 + 그룹핑 통합 커맨드
// Stage 1: "scan-progress" 이벤트 (파일 해싱)
// Stage 2: "scan-grouping" 이벤트 (유사도 분석)
#[tauri::command]
async fn scan_path(window: Window, path: String) -> Result<engine::model::ScanResult, String> {
    reset_scan_cancel();

    let path = PathBuf::from(path);
    let mut last_scan_pct = 0u8;
    let win_group = window.clone();

    let result = scan_path_with_grouping_progress(
        &path,
        // Stage 1 콜백: 파일 해싱 진행률
        |processed, total| {
            if is_scan_cancelled() {
                return;
            }
            let percent = if total == 0 {
                100u8
            } else {
                ((processed * 100) / total).min(100) as u8
            };
            if percent != last_scan_pct {
                last_scan_pct = percent;
                let _ = window.emit(
                    "scan-progress",
                    ScanProgress {
                        processed,
                        total,
                        percent,
                    },
                );
            }
        },
        // Stage 2 콜백: 그룹핑 진행률
        move |processed, total, phase| {
            if is_scan_cancelled() {
                return;
            }
            let percent = if total == 0 {
                100u8
            } else {
                ((processed * 100) / total).min(100) as u8
            };
            let _ = win_group.emit(
                "scan-grouping",
                GroupingProgress {
                    processed,
                    total,
                    percent,
                    phase: phase.to_string(),
                },
            );
        },
    );

    if is_scan_cancelled() {
        return Err("Scan cancelled".to_string());
    }

    result
}

#[tauri::command]
fn delete_files(paths: Vec<String>) -> Result<(), String> {
    // [v1.0.0] 휴지통으로 안전하게 삭제 + 권한 에러 상세 감지
    let path_bufs: Vec<PathBuf> = paths
        .iter()
        .map(PathBuf::from)
        .filter(|p| p.exists())
        .collect();
    if !path_bufs.is_empty() {
        trash::delete_all(path_bufs).map_err(|e| {
            let msg = e.to_string();
            // [v1.0.0] 권한 부족 에러를 별도로 식별하여 프론트에서 관리자 권한 안내 가능
            if msg.contains("Access is denied") || msg.contains("Permission denied") {
                format!("PERMISSION_DENIED: {}", msg)
            } else {
                msg
            }
        })?;
    }
    Ok(())
}

// [v1.0.0] 탐색기에서 폴더 열기
#[tauri::command]
fn open_in_explorer(path: String) -> Result<(), String> {
    let p = PathBuf::from(&path);
    // 경로가 파일이면 상위 폴더를 열고 해당 파일을 선택
    if p.is_file() {
        #[cfg(target_os = "windows")]
        {
            std::process::Command::new("explorer")
                .arg("/select,")
                .arg(&path)
                .spawn()
                .map_err(|e| e.to_string())?;
        }
    } else {
        // 폴더면 그냥 열기
        #[cfg(target_os = "windows")]
        {
            std::process::Command::new("explorer")
                .arg(&path)
                .spawn()
                .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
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
    let p = PathBuf::from(path);
    if !p.is_dir() {
        return Err("Not a directory".to_string());
    }

    let mut dirs = Vec::new();
    if let Ok(entries) = std::fs::read_dir(p) {
        for entry in entries.flatten() {
            if let Ok(file_type) = entry.file_type() {
                if file_type.is_dir() {
                    let path = entry.path();
                    let label = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("Unknown")
                        .to_string();
                    dirs.push(SystemPath {
                        label,
                        path: path.to_string_lossy().to_string(),
                    });
                }
            }
        }
    }
    // 이름순 정렬
    dirs.sort_by(|a, b| a.label.to_lowercase().cmp(&b.label.to_lowercase()));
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
}

#[tauri::command]
fn list_directory(path: String) -> Result<Vec<DirEntry>, String> {
    let p = PathBuf::from(&path);
    if !p.is_dir() {
        return Err("지정된 경로가 디렉토리가 아닙니다".to_string());
    }

    let mut entries = Vec::new();
    let read_dir = std::fs::read_dir(&p).map_err(|e| format!("디렉토리 읽기 실패: {}", e))?;

    for entry in read_dir.flatten() {
        let meta = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue, // 접근 불가 항목 건너뛰기
        };

        // [v2.0.0] Unicode 파일명 완벽 지원 — to_string_lossy()로 한/중/일 문자열 보존
        let name = entry.file_name().to_string_lossy().to_string();

        let is_dir = meta.is_dir();
        let size = if is_dir { 0 } else { meta.len() };

        // 수정일 포맷팅
        let date = meta
            .modified()
            .ok()
            .and_then(|t| {
                let dt: chrono::DateTime<chrono::Local> = t.into();
                Some(dt.format("%Y-%m-%d %H:%M").to_string())
            })
            .unwrap_or_default();

        entries.push(DirEntry {
            name,
            path: entry.path().to_string_lossy().to_string(),
            is_dir,
            size,
            date,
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
    let s = p.to_string_lossy();
    if s.starts_with("\\\\?\\") {
        p.to_path_buf()
    } else {
        PathBuf::from(format!("\\\\?\\{}", s))
    }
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

// [v2.0.0] 파일 작업 취소 플래그 (AtomicBool)
use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
static FILE_OP_CANCELLED: AtomicBool = AtomicBool::new(false);

fn reset_file_op_cancel() {
    FILE_OP_CANCELLED.store(false, Ordering::SeqCst);
}
fn set_file_op_cancelled() {
    FILE_OP_CANCELLED.store(true, Ordering::SeqCst);
}
fn is_file_op_cancelled() -> bool {
    FILE_OP_CANCELLED.load(Ordering::SeqCst)
}

// [v2.0.0] 파일 작업 취소 커맨드 — async로 선언하여 copy/move와 동일 런타임 처리
#[tauri::command]
async fn cancel_file_op() {
    set_file_op_cancelled();
}

// ─── 전체 바이트 사전 계산 (빠른 stat 패스) ─────────────────────────
// 디렉토리 재귀 순회하여 총 바이트 합산 — 진행률(%) 계산에 필요
fn count_total_bytes(paths: &[String]) -> u64 {
    let mut total = 0u64;
    for p in paths {
        let path = std::path::Path::new(p);
        if path.is_file() {
            total += path.metadata().map(|m| m.len()).unwrap_or(0);
        } else if path.is_dir() {
            total += count_dir_bytes(path);
        }
    }
    total
}

// 디렉토리 내 전체 파일 바이트 합산 (재귀)
fn count_dir_bytes(dir: &std::path::Path) -> u64 {
    let mut total = 0u64;
    let long_dir = to_long_path(dir);
    if let Ok(entries) = std::fs::read_dir(&long_dir) {
        for entry in entries {
            if let Ok(entry) = entry {
                if let Ok(meta) = entry.metadata() {
                    if meta.is_dir() {
                        total += count_dir_bytes(&dir.join(entry.file_name()));
                    } else {
                        total += meta.len();
                    }
                }
            }
        }
    }
    total
}

// ─── 청크 단위 파일 복사 (64KB) — 취소 + 진행 이벤트 지원 ──────────
// std::fs::copy 대신 직접 read/write → 64KB마다 취소 확인 + 바이트 카운터 갱신
fn copy_file_chunked(
    src: &std::path::Path,
    dst: &std::path::Path,
    window: &Window,
    bytes_done: &mut u64,
    total_bytes: u64,
    last_emit: &mut std::time::Instant,
    operation: &str,
    current_name: &str,
) -> Result<u64, String> {
    let mut reader = std::fs::File::open(to_long_path(src))
        .map_err(|e| format_fs_error(&e, &src.to_string_lossy()))?;
    let mut writer = std::fs::File::create(to_long_path(dst))
        .map_err(|e| format_fs_error(&e, &dst.to_string_lossy()))?;

    let mut buf = [0u8; 64 * 1024]; // 64KB 청크
    let mut file_bytes = 0u64;

    loop {
        // 64KB마다 취소 확인 — 즉시 중단 가능
        if is_file_op_cancelled() {
            drop(writer);
            let _ = std::fs::remove_file(to_long_path(dst)); // 불완전 파일 삭제
            return Err("⛔ 사용자에 의해 취소됨".to_string());
        }

        let n = reader
            .read(&mut buf)
            .map_err(|e| format_fs_error(&e, &src.to_string_lossy()))?;
        if n == 0 {
            break;
        } // EOF

        writer
            .write_all(&buf[..n])
            .map_err(|e| format_fs_error(&e, &dst.to_string_lossy()))?;
        file_bytes += n as u64;
        *bytes_done += n as u64;

        // 200ms 간격으로 진행 이벤트 emit
        if last_emit.elapsed().as_millis() >= 200 {
            let _ = window.emit(
                "file-op-progress",
                FileOpProgress {
                    current_name: current_name.to_string(),
                    bytes_done: *bytes_done,
                    total_bytes,
                    operation: operation.to_string(),
                },
            );
            *last_emit = std::time::Instant::now();
        }
    }

    Ok(file_bytes)
}

// 재귀적 디렉토리 복사 — Unicode + Long Path + 청크 복사 + 취소 지원
fn copy_dir_recursive_with_progress(
    src: &std::path::Path,
    dst: &std::path::Path,
    window: &Window,
    bytes_done: &mut u64,
    total_bytes: u64,
    last_emit: &mut std::time::Instant,
    operation: &str,
) -> Result<u64, String> {
    // 취소 확인
    if is_file_op_cancelled() {
        return Err("⛔ 사용자에 의해 취소됨".to_string());
    }

    let src_long = to_long_path(src);
    let dst_long = to_long_path(dst);

    std::fs::create_dir_all(&dst_long).map_err(|e| format_fs_error(&e, &dst.to_string_lossy()))?;

    let mut local_bytes: u64 = 0;

    let entries =
        std::fs::read_dir(&src_long).map_err(|e| format_fs_error(&e, &src.to_string_lossy()))?;

    for entry in entries {
        // 매 엔트리마다 취소 확인
        if is_file_op_cancelled() {
            return Err("⛔ 사용자에 의해 취소됨".to_string());
        }

        let entry = entry.map_err(|e| format!("엔트리 읽기 실패: {}", e))?;
        let src_child = entry.path();
        let file_name = entry.file_name();
        let dst_child = dst_long.join(&file_name);

        let meta = entry
            .metadata()
            .map_err(|e| format_fs_error(&e, &src_child.to_string_lossy()))?;

        if meta.is_dir() {
            let child_src = src.join(&file_name);
            let child_dst = dst.join(&file_name);
            local_bytes += copy_dir_recursive_with_progress(
                &child_src,
                &child_dst,
                window,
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

// ─── 복사 ────────────────────────────────────────────────────────────
// sources: 복사할 파일/폴더 경로 목록
// dest_dir: 복사 대상 디렉토리
// on_conflict: "auto_rename" | "skip" | "overwrite"
// 반환: 성공 개수, 건너뛴 개수, 에러 목록
#[derive(Serialize, Clone)]
struct FileOpResult {
    success: u32,
    skipped: u32,
    errors: Vec<String>,
    #[serde(rename = "totalBytes")]
    total_bytes: u64,
}

// [v2.0.0] 파일 작업 진행 이벤트 페이로드 — 바이트 기반 진행률
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct FileOpProgress {
    current_name: String, // 현재 파일/폴더명
    bytes_done: u64,      // 누적 처리 바이트
    total_bytes: u64,     // 전체 바이트 (사전 계산)
    operation: String,    // "copy" | "move"
}

// [v2.0.0] 파일 충돌 이벤트 페이로드 — 프론트엔드 다이얼로그 표시용
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct FileConflict {
    file_name: String,   // 충돌 파일명
    source_path: String, // 원본 전체 경로
    target_path: String, // 대상 전체 경로
    source_size: u64,    // 원본 크기
    target_size: u64,    // 기존 파일 크기
    is_dir: bool,        // 디렉토리 여부
    remaining: u32,      // 남은 항목 수
}

// [v2.0.0] 충돌 해결 응답을 블로킹 대기하는 헬퍼
// spawn_blocking 내부에서 호출 — mpsc 채널로 프론트엔드 응답 수신
fn ask_conflict_resolution(window: &Window, conflict: FileConflict) -> String {
    use std::sync::mpsc;

    let (tx, rx) = mpsc::channel::<String>();
    let tx = std::sync::Arc::new(std::sync::Mutex::new(Some(tx)));
    let tx_clone = tx.clone();

    // 1) 리스너 먼저 등록 (응답 누락 방지)
    let handler_id = window.listen("file-conflict-response", move |event| {
        if let Some(sender) = tx_clone.lock().unwrap().take() {
            // Tauri v2 payload는 JSON — serde_json으로 역직렬화
            let raw = event.payload().to_string();
            let clean = serde_json::from_str::<String>(&raw)
                .unwrap_or_else(|_| raw.trim_matches('"').to_string());
            let _ = sender.send(clean);
        }
    });

    // 2) 충돌 이벤트 발송 → 프론트엔드에서 다이얼로그 표시
    let _ = window.emit("file-conflict", conflict);

    // 3) 프론트엔드 응답 블로킹 대기 (최대 5분)
    let response = rx
        .recv_timeout(std::time::Duration::from_secs(300))
        .unwrap_or_else(|_| "skip".to_string());

    window.unlisten(handler_id);
    response
}

// [v2.0.0] async + spawn_blocking 패턴 — 메인/IPC 스레드 비차단
// 이벤트 emit과 cancel_file_op이 동시에 작동하도록 보장
#[tauri::command]
async fn copy_files(
    window: Window,
    sources: Vec<String>,
    dest_dir: String,
    on_conflict: String,
) -> Result<FileOpResult, String> {
    let win = window;
    tauri::async_runtime::spawn_blocking(move || {
        copy_files_sync(win, sources, dest_dir, on_conflict)
    })
    .await
    .map_err(|e| format!("스레드 실행 오류: {}", e))?
}

// 실제 동기 복사 로직 — spawn_blocking 내부에서 실행
fn copy_files_sync(
    window: Window,
    sources: Vec<String>,
    dest_dir: String,
    on_conflict: String,
) -> Result<FileOpResult, String> {
    let dest = PathBuf::from(&dest_dir);
    if !dest.is_dir() {
        return Err("대상 경로가 디렉토리가 아닙니다".to_string());
    }

    // 취소 플래그 초기화
    reset_file_op_cancel();

    // [v2.0.0] 이벤트 기반 취소 리스너 — cmd 경로가 막히는 경우의 백업 메커니즘
    // 프론트엔드가 emit("cancel-file-op") 이벤트를 보내면 즉시 플래그 설정
    let cancel_handler = window.listen("cancel-file-op", |_event| {
        set_file_op_cancelled();
    });

    // 전체 바이트 사전 계산 (진행률 % 표시용)
    let grand_total = count_total_bytes(&sources);

    // 사전 계산 완료 — 프론트에서 total_bytes 수신
    let _ = window.emit(
        "file-op-progress",
        FileOpProgress {
            current_name: "준비 완료...".to_string(),
            bytes_done: 0,
            total_bytes: grand_total,
            operation: "copy".to_string(),
        },
    );
    let mut result = FileOpResult {
        success: 0,
        skipped: 0,
        errors: Vec::new(),
        total_bytes: 0,
    };
    let mut bytes_done: u64 = 0;
    let mut last_emit = std::time::Instant::now();
    // "모두 적용" 선택 저장 — overwrite_all/rename_all/skip_all 시 이후 충돌에 자동 적용
    let mut conflict_all_decision: Option<String> = None;

    for src_path in &sources {
        // 취소 확인
        if is_file_op_cancelled() {
            result.errors.push("⛔ 사용자에 의해 취소됨".to_string());
            break;
        }

        let src = PathBuf::from(src_path);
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

        // 자기 자신으로 복사 시도 방지
        if src == target {
            result.skipped += 1;
            continue;
        }

        // [v2.0.0] 충돌 처리 — 프론트엔드 다이얼로그로 사용자 선택
        if target.exists() {
            // "모두 적용" 선택이 이미 있으면 그 선택을 자동 적용
            let decision = if let Some(ref saved) = conflict_all_decision {
                saved.clone()
            } else {
                // 남은 항목 수 계산
                let processed = result.success + result.skipped + result.errors.len() as u32;
                let total_items = sources.len() as u32;
                let remaining = total_items.saturating_sub(processed + 1);

                let src_size = src.metadata().map(|m| m.len()).unwrap_or(0);
                let tgt_size = target.metadata().map(|m| m.len()).unwrap_or(0);

                let resp = ask_conflict_resolution(
                    &window,
                    FileConflict {
                        file_name: file_name.to_string_lossy().to_string(),
                        source_path: src_path.clone(),
                        target_path: target.to_string_lossy().to_string(),
                        source_size: src_size,
                        target_size: tgt_size,
                        is_dir: src.is_dir(),
                        remaining,
                    },
                );

                // "모두 적용" 응답 처리 — 이후 충돌에 자동 적용
                match resp.as_str() {
                    "overwrite_all" => {
                        conflict_all_decision = Some("overwrite".to_string());
                        "overwrite".to_string()
                    }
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
            };

            match decision.as_str() {
                "overwrite" => {
                    // 기존 파일/디렉토리 삭제 후 복사
                    if target.is_dir() {
                        let _ = std::fs::remove_dir_all(to_long_path(&target));
                    } else {
                        let _ = std::fs::remove_file(to_long_path(&target));
                    }
                }
                "rename" => {
                    target = resolve_conflict(&target);
                }
                "skip" => {
                    result.skipped += 1;
                    continue;
                }
                "cancel" => {
                    set_file_op_cancelled();
                    result.errors.push("⛔ 사용자에 의해 취소됨".to_string());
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
            match copy_dir_recursive_with_progress(
                &src,
                &target,
                &window,
                &mut bytes_done,
                grand_total,
                &mut last_emit,
                "copy",
            ) {
                Ok(bytes) => {
                    result.success += 1;
                    result.total_bytes += bytes;
                }
                Err(e) => {
                    result.errors.push(e);
                    if is_file_op_cancelled() {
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
                &mut bytes_done,
                grand_total,
                &mut last_emit,
                "copy",
                &name,
            ) {
                Ok(bytes) => {
                    result.success += 1;
                    result.total_bytes += bytes;
                }
                Err(e) => {
                    result.errors.push(e);
                    if is_file_op_cancelled() {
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
            current_name: "".to_string(),
            bytes_done,
            total_bytes: grand_total,
            operation: "copy".to_string(),
        },
    );

    // 취소 이벤트 리스너 해제
    window.unlisten(cancel_handler);

    Ok(result)
}

// ─── 이동 ────────────────────────────────────────────────────────────
// 동일 볼륨: rename (즉시), 다른 볼륨: copy + delete
// [v2.0.0] async + spawn_blocking 패턴
#[tauri::command]
async fn move_files(
    window: Window,
    sources: Vec<String>,
    dest_dir: String,
    on_conflict: String,
) -> Result<FileOpResult, String> {
    let win = window;
    tauri::async_runtime::spawn_blocking(move || {
        move_files_sync(win, sources, dest_dir, on_conflict)
    })
    .await
    .map_err(|e| format!("스레드 실행 오류: {}", e))?
}

// 실제 동기 이동 로직 — spawn_blocking 내부에서 실행 [v2.0.0 바이트 기반]
fn move_files_sync(
    window: Window,
    sources: Vec<String>,
    dest_dir: String,
    on_conflict: String,
) -> Result<FileOpResult, String> {
    let dest = PathBuf::from(&dest_dir);
    if !dest.is_dir() {
        return Err("대상 경로가 디렉토리가 아닙니다".to_string());
    }

    // 취소 플래그 초기화
    reset_file_op_cancel();

    // [v2.0.0] 이벤트 기반 취소 리스너
    let cancel_handler = window.listen("cancel-file-op", |_event| {
        set_file_op_cancelled();
    });

    let grand_total = count_total_bytes(&sources);

    let _ = window.emit(
        "file-op-progress",
        FileOpProgress {
            current_name: "준비 완료...".to_string(),
            bytes_done: 0,
            total_bytes: grand_total,
            operation: "move".to_string(),
        },
    );

    let mut result = FileOpResult {
        success: 0,
        skipped: 0,
        errors: Vec::new(),
        total_bytes: 0,
    };
    let mut bytes_done: u64 = 0;
    let mut last_emit = std::time::Instant::now();
    let mut conflict_all_decision: Option<String> = None;

    for src_path in &sources {
        // 취소 확인
        if is_file_op_cancelled() {
            result.errors.push("⛔ 사용자에 의해 취소됨".to_string());
            break;
        }

        let src = PathBuf::from(src_path);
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
                current_name: file_name.to_string_lossy().to_string(),
                bytes_done,
                total_bytes: grand_total,
                operation: "move".to_string(),
            },
        );

        let mut target = dest.join(&file_name);

        // 자기 자신으로 이동 시도 방지
        if src == target {
            result.skipped += 1;
            continue;
        }

        // [v2.0.0] 충돌 처리 — 프론트엔드 다이얼로그
        if target.exists() {
            let decision = if let Some(ref saved) = conflict_all_decision {
                saved.clone()
            } else {
                let processed = result.success + result.skipped + result.errors.len() as u32;
                let total_items = sources.len() as u32;
                let remaining = total_items.saturating_sub(processed + 1);
                let src_size = src.metadata().map(|m| m.len()).unwrap_or(0);
                let tgt_size = target.metadata().map(|m| m.len()).unwrap_or(0);

                let resp = ask_conflict_resolution(
                    &window,
                    FileConflict {
                        file_name: file_name.to_string_lossy().to_string(),
                        source_path: src_path.clone(),
                        target_path: target.to_string_lossy().to_string(),
                        source_size: src_size,
                        target_size: tgt_size,
                        is_dir: src.is_dir(),
                        remaining,
                    },
                );

                match resp.as_str() {
                    "overwrite_all" => {
                        conflict_all_decision = Some("overwrite".to_string());
                        "overwrite".to_string()
                    }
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
            };

            match decision.as_str() {
                "overwrite" => {
                    if target.is_dir() {
                        let _ = std::fs::remove_dir_all(to_long_path(&target));
                    } else {
                        let _ = std::fs::remove_file(to_long_path(&target));
                    }
                }
                "rename" => {
                    target = resolve_conflict(&target);
                }
                "skip" => {
                    result.skipped += 1;
                    continue;
                }
                "cancel" => {
                    set_file_op_cancelled();
                    result.errors.push("⛔ 사용자에 의해 취소됨".to_string());
                    break;
                }
                _ => {
                    result.skipped += 1;
                    continue;
                }
            }
        }

        let src_long = to_long_path(&src);
        let target_long = to_long_path(&target);

        // 같은 볼륨이면 rename (즉시), 아니면 copy + delete
        match std::fs::rename(&src_long, &target_long) {
            Ok(()) => {
                // rename 성공 (같은 볼륨) — 즉시 완료
                let size = src.metadata().map(|m| m.len()).unwrap_or(0);
                result.success += 1;
                result.total_bytes += size;
                bytes_done += size;
            }
            Err(_) => {
                // 다른 볼륨이거나 rename 실패 → copy + delete
                if src.is_dir() {
                    match copy_dir_recursive_with_progress(
                        &src,
                        &target,
                        &window,
                        &mut bytes_done,
                        grand_total,
                        &mut last_emit,
                        "move",
                    ) {
                        Ok(bytes) => {
                            // 복사 성공 → 원본 삭제
                            if let Err(e) = std::fs::remove_dir_all(&src_long) {
                                result.errors.push(format!(
                                    "⚠️ 복사 완료, 원본 삭제 실패: {} ({})",
                                    src_path, e
                                ));
                            } else {
                                result.success += 1;
                                result.total_bytes += bytes;
                            }
                        }
                        Err(e) => {
                            result.errors.push(e);
                            if is_file_op_cancelled() {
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
                        &mut bytes_done,
                        grand_total,
                        &mut last_emit,
                        "move",
                        &name,
                    ) {
                        Ok(bytes) => {
                            if let Err(e) = std::fs::remove_file(&src_long) {
                                result.errors.push(format!(
                                    "⚠️ 복사 완료, 원본 삭제 실패: {} ({})",
                                    src_path, e
                                ));
                            } else {
                                result.success += 1;
                                result.total_bytes += bytes;
                            }
                        }
                        Err(e) => {
                            result.errors.push(e);
                            if is_file_op_cancelled() {
                                break;
                            }
                        }
                    }
                }
            }
        }
    }

    // 완료 이벤트
    let _ = window.emit(
        "file-op-progress",
        FileOpProgress {
            current_name: "".to_string(),
            bytes_done,
            total_bytes: grand_total,
            operation: "move".to_string(),
        },
    );

    // 취소 이벤트 리스너 해제
    window.unlisten(cancel_handler);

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

    let src = PathBuf::from(&path);
    if !src.exists() {
        return Err(format!("❌ 파일/폴더를 찾을 수 없음: {}", path));
    }

    let parent = src
        .parent()
        .ok_or_else(|| "부모 디렉토리를 찾을 수 없습니다".to_string())?;

    let target = parent.join(&new_name);

    // 동일 이름 확인
    if src == target {
        return Ok(target.to_string_lossy().to_string());
    }

    // 이미 같은 이름 존재 시 거부
    if target.exists() {
        return Err(format!("⚠️ 이미 동일한 이름이 존재합니다: {}", new_name));
    }

    let src_long = to_long_path(&src);
    let target_long = to_long_path(&target);

    std::fs::rename(&src_long, &target_long).map_err(|e| format_fs_error(&e, &path))?;

    Ok(target.to_string_lossy().to_string())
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

    let parent = PathBuf::from(&parent_path);
    if !parent.is_dir() {
        return Err("부모 경로가 디렉토리가 아닙니다".to_string());
    }

    let new_dir = parent.join(&name);
    if new_dir.exists() {
        return Err(format!("⚠️ 이미 존재하는 폴더: {}", name));
    }

    let long_path = to_long_path(&new_dir);
    std::fs::create_dir(&long_path).map_err(|e| format_fs_error(&e, &new_dir.to_string_lossy()))?;

    Ok(new_dir.to_string_lossy().to_string())
}

// ─── 안전 삭제 (휴지통) ──────────────────────────────────────────────
// 기존 delete_files 보강: 개별 결과 반환 + 권한 오류 명시
#[tauri::command]
fn delete_items(paths: Vec<String>) -> Result<FileOpResult, String> {
    let mut result = FileOpResult {
        success: 0,
        skipped: 0,
        errors: Vec::new(),
        total_bytes: 0,
    };

    for p in &paths {
        let path = PathBuf::from(p);
        if !path.exists() {
            result
                .errors
                .push(format!("❌ 파일/폴더를 찾을 수 없음: {}", p));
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
    let file_path = PathBuf::from(&path);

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
    file_count: u64,
    dir_count: u64,
    size: u64,
}

// 디렉토리 내부 재귀 카운팅 (파일 수, 폴더 수, 총 크기)
// 진행 상황을 Tauri Window 이벤트로 주기적으로 emit
fn count_dir_contents_with_progress(
    dir: &std::path::Path,
    window: &tauri::Window,
    counters: &mut (u64, u64, u64), // (files, dirs, size)
    last_emit: &mut std::time::Instant,
) {
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };

    for entry in entries.flatten() {
        if let Ok(meta) = entry.metadata() {
            if meta.is_dir() {
                counters.1 += 1;
                count_dir_contents_with_progress(&entry.path(), window, counters, last_emit);
            } else {
                counters.0 += 1;
                counters.2 += meta.len();
            }

            // 200ms 간격으로 진행 이벤트 emit — UI 갱신 빈도 최적화
            if last_emit.elapsed() >= std::time::Duration::from_millis(200) {
                let _ = window.emit(
                    "props-progress",
                    PropsProgress {
                        file_count: counters.0,
                        dir_count: counters.1,
                        size: counters.2,
                    },
                );
                *last_emit = std::time::Instant::now();
            }
        }
    }
}

#[tauri::command]
async fn get_item_properties(
    window: tauri::Window,
    path: String,
) -> Result<ItemProperties, String> {
    let p = PathBuf::from(&path);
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
        count_dir_contents_with_progress(&long_p, &window, &mut counters, &mut last_emit);
        (counters.2, counters.0, counters.1)
    } else {
        (meta.len(), 1, 0)
    };

    Ok(ItemProperties {
        name,
        path: p.to_string_lossy().to_string(),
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

fn run_tauri() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            scan_path,
            delete_files,
            get_system_paths,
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
            cancel_file_op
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
