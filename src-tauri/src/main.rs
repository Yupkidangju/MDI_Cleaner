// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod engine;

use engine::scanner::{
    is_scan_cancelled, reset_scan_cancel, scan_path_with_grouping_progress, set_scan_cancelled,
};
use serde::Serialize;
use std::fs::File;
use std::path::PathBuf;
use tauri::{Emitter, Window};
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

        let name = entry.file_name().to_str().unwrap_or("?").to_string();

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

fn run_tauri() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            scan_path,
            delete_files,
            get_system_paths,
            get_sub_directories,
            list_directory,
            prepare_scan,
            cancel_scan,
            get_zip_info,
            open_in_explorer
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
