use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct FileEntry {
    pub id: String,
    pub name: String,
    pub path: String,
    #[serde(rename = "sizeBytes")]
    pub size_bytes: u64,
    pub date: String,
    #[serde(rename = "contentHash")]
    pub hash: String,
    #[serde(rename = "candidateHash")]
    pub candidate_hash: String,
    #[serde(rename = "headHash")]
    pub head_hash: String,
    #[serde(rename = "tailHash")]
    pub tail_hash: String,
    #[serde(rename = "modifiedTicks")]
    pub modified_ticks: String,
    #[serde(rename = "creationTicks")]
    pub creation_ticks: String,
    #[serde(rename = "volumeId")]
    pub volume_id: String,
    #[serde(rename = "fileId")]
    pub file_id: String,
    #[serde(rename = "exactVerified")]
    pub exact_verified: bool,
    pub score: f32,
    #[serde(rename = "groupId")]
    pub group_id: String,
}

#[derive(Serialize, Clone)]
pub struct Stats {
    pub scanned: usize,
    pub groups: usize,
    #[serde(rename = "memoryMb")]
    pub memory_mb: u32,
    #[serde(rename = "candidatePairs")]
    pub candidate_pairs: usize,
}

#[derive(Serialize, Clone)]
pub struct ScanResult {
    pub files: Vec<FileEntry>,
    pub stats: Stats,
    pub complete: bool,
    pub warnings: Vec<String>,
    #[serde(rename = "scanId")]
    pub scan_id: Option<String>,
    #[serde(rename = "tabId")]
    pub tab_id: Option<String>,
    pub side: Option<String>,
}
