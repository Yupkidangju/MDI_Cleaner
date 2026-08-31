use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use xxhash_rust::xxh3::Xxh3;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FileIdentity {
    pub size_bytes: u64,
    pub modified_ticks: String,
    #[serde(default)]
    pub creation_ticks: String,
    pub volume_id: String,
    pub file_id: String,
    pub content_hash: String,
}

pub fn to_io_path(path: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        let value = path.to_string_lossy();
        if value.starts_with(r"\\?\") || value.starts_with(r"\\.\") {
            return path.to_path_buf();
        }
        if let Some(unc) = value.strip_prefix(r"\\") {
            return PathBuf::from(format!(r"\\?\UNC\{}", unc));
        }
        PathBuf::from(format!(r"\\?\{}", value))
    }
    #[cfg(not(windows))]
    {
        path.to_path_buf()
    }
}

pub fn hash_file(path: &Path) -> Result<String, String> {
    let mut file = File::open(to_io_path(path)).map_err(|error| error.to_string())?;
    let mut hasher = Xxh3::new();
    let mut buffer = vec![0u8; 1024 * 1024];
    loop {
        let read = file.read(&mut buffer).map_err(|error| error.to_string())?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(format!("{:032x}", hasher.digest128()))
}

#[cfg(windows)]
fn path_metadata_identity(path: &Path) -> Result<(u64, String, String, String, String), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION,
        FILE_FLAG_BACKUP_SEMANTICS, FILE_READ_ATTRIBUTES, FILE_SHARE_DELETE, FILE_SHARE_READ,
        FILE_SHARE_WRITE, OPEN_EXISTING,
    };

    let mut wide: Vec<u16> = to_io_path(path).as_os_str().encode_wide().collect();
    wide.push(0);
    let handle = unsafe {
        CreateFileW(
            wide.as_ptr(),
            FILE_READ_ATTRIBUTES,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            std::ptr::null(),
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS,
            std::ptr::null_mut(),
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        return Err(std::io::Error::last_os_error().to_string());
    }
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    let result = unsafe { GetFileInformationByHandle(handle, &mut info) };
    let close_result = unsafe { CloseHandle(handle) };
    if result == 0 {
        return Err(std::io::Error::last_os_error().to_string());
    }
    if close_result == 0 {
        return Err("FILE_IDENTITY_HANDLE_CLOSE_FAILED".to_string());
    }
    let size = (u64::from(info.nFileSizeHigh) << 32) | u64::from(info.nFileSizeLow);
    let modified = (u64::from(info.ftLastWriteTime.dwHighDateTime) << 32)
        | u64::from(info.ftLastWriteTime.dwLowDateTime);
    let creation = (u64::from(info.ftCreationTime.dwHighDateTime) << 32)
        | u64::from(info.ftCreationTime.dwLowDateTime);
    let file_id = (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow);
    Ok((
        size,
        modified.to_string(),
        creation.to_string(),
        format!("{:08x}", info.dwVolumeSerialNumber),
        format!("{:016x}", file_id),
    ))
}

#[cfg(not(windows))]
fn path_metadata_identity(path: &Path) -> Result<(u64, String, String, String, String), String> {
    use std::os::unix::fs::MetadataExt;
    let metadata = std::fs::metadata(path).map_err(|error| error.to_string())?;
    let modified = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|duration| duration.as_nanos().to_string())
        .unwrap_or_default();
    Ok((
        metadata.len(),
        modified,
        String::new(),
        format!("{:x}", metadata.dev()),
        format!("{:x}", metadata.ino()),
    ))
}

pub fn read_path_metadata_identity(path: &Path) -> Result<FileIdentity, String> {
    let (size_bytes, modified_ticks, creation_ticks, volume_id, file_id) =
        path_metadata_identity(path)?;
    Ok(FileIdentity {
        size_bytes,
        modified_ticks,
        creation_ticks,
        volume_id,
        file_id,
        content_hash: String::new(),
    })
}

pub fn read_path_identity(path: &Path) -> Result<FileIdentity, String> {
    let mut identity = read_path_metadata_identity(path)?;
    let metadata = std::fs::metadata(to_io_path(path)).map_err(|error| error.to_string())?;
    if metadata.is_file() {
        identity.content_hash = hash_file(path)?;
    }
    Ok(identity)
}

pub fn read_file_identity(path: &Path) -> Result<FileIdentity, String> {
    let identity = read_path_identity(path)?;
    let metadata = std::fs::metadata(to_io_path(path)).map_err(|error| error.to_string())?;
    if !metadata.is_file() {
        return Err("FILE_IDENTITY_NOT_FILE".to_string());
    }
    Ok(identity)
}

pub fn identities_match(expected: &FileIdentity, actual: &FileIdentity) -> bool {
    expected.size_bytes == actual.size_bytes
        && expected.modified_ticks == actual.modified_ticks
        && expected.creation_ticks == actual.creation_ticks
        && !expected.volume_id.is_empty()
        && expected.volume_id == actual.volume_id
        && !expected.file_id.is_empty()
        && expected.file_id == actual.file_id
        && expected.content_hash == actual.content_hash
}

pub fn object_identity_matches(expected: &FileIdentity, actual: &FileIdentity) -> bool {
    !expected.volume_id.is_empty()
        && expected.volume_id == actual.volume_id
        && !expected.file_id.is_empty()
        && expected.file_id == actual.file_id
        && !expected.creation_ticks.is_empty()
        && expected.creation_ticks == actual.creation_ticks
}

pub fn metadata_is_link_or_reparse(metadata: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        metadata.file_type().is_symlink() || metadata.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    {
        metadata.file_type().is_symlink()
    }
}

pub fn path_digest<C>(path: &Path, mut is_cancelled: C) -> Result<String, String>
where
    C: FnMut() -> bool,
{
    fn visit<C>(
        root: &Path,
        current: &Path,
        hasher: &mut Xxh3,
        is_cancelled: &mut C,
    ) -> Result<(), String>
    where
        C: FnMut() -> bool,
    {
        if is_cancelled() {
            return Err("FILE_OP_CANCELLED".to_string());
        }
        let metadata =
            std::fs::symlink_metadata(to_io_path(current)).map_err(|error| error.to_string())?;
        if metadata_is_link_or_reparse(&metadata) {
            return Err("FILE_OP_LINK_FORBIDDEN".to_string());
        }
        let relative = current.strip_prefix(root).unwrap_or(current);
        let relative_text = relative.to_string_lossy();
        hasher.update(&(relative_text.len() as u64).to_le_bytes());
        hasher.update(relative_text.as_bytes());
        if metadata.is_file() {
            hasher.update(b"F");
            hasher.update(&metadata.len().to_le_bytes());
            let mut file = File::open(to_io_path(current)).map_err(|error| error.to_string())?;
            let mut buffer = vec![0u8; 1024 * 1024];
            loop {
                if is_cancelled() {
                    return Err("FILE_OP_CANCELLED".to_string());
                }
                let read = file.read(&mut buffer).map_err(|error| error.to_string())?;
                if read == 0 {
                    break;
                }
                hasher.update(&buffer[..read]);
            }
        } else if metadata.is_dir() {
            hasher.update(b"D");
            let mut children: Vec<_> = std::fs::read_dir(to_io_path(current))
                .map_err(|error| error.to_string())?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| error.to_string())?;
            children.sort_by_key(|entry| entry.file_name());
            for child in children {
                let child_path = current.join(child.file_name());
                visit(root, &child_path, hasher, is_cancelled)?;
            }
        } else {
            return Err("FILE_OP_UNSUPPORTED_ITEM".to_string());
        }
        Ok(())
    }

    let mut hasher = Xxh3::new();
    visit(path, path, &mut hasher, &mut is_cancelled)?;
    Ok(format!("{:032x}", hasher.digest128()))
}
