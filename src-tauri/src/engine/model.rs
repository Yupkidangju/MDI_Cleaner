use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct FileEntry {
  pub id: String,
  pub name: String,
  pub path: String,
  #[serde(rename = "sizeBytes")]
  pub size_bytes: u64,
  pub date: String,
  pub hash: String,
  #[serde(rename = "headHash")]
  pub head_hash: String,
  #[serde(rename = "tailHash")]
  pub tail_hash: String,
  pub score: f32,
  #[serde(rename = "groupId")]
  pub group_id: String
}

#[derive(Serialize, Clone)]
pub struct Stats {
  pub scanned: usize,
  pub groups: usize,
  #[serde(rename = "memoryMb")]
  pub memory_mb: u32
}

#[derive(Serialize, Clone)]
pub struct ScanResult {
  pub files: Vec<FileEntry>,
  pub stats: Stats
}
