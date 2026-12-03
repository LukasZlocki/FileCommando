use std::path::Path;

use super::entry::FileEntry;
use super::error::DomainError;
use super::settings::Settings;

/// The first bytes of a file. `truncated` is set when the file is longer than the bytes read.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FileHead {
    pub bytes: Vec<u8>,
    pub truncated: bool,
}

pub trait FileSystem {
    fn list_dir(&self, path: &Path) -> Result<Vec<FileEntry>, DomainError>;
    fn read_head(&self, path: &Path, max_bytes: u64) -> Result<FileHead, DomainError>;
    fn exists(&self, path: &Path) -> bool;
    fn copy(&self, source: &Path, destination: &Path) -> Result<(), DomainError>;
    fn move_path(&self, source: &Path, destination: &Path) -> Result<(), DomainError>;
    fn create_dir(&self, path: &Path) -> Result<(), DomainError>;
    fn delete(&self, path: &Path) -> Result<(), DomainError>;
}

pub trait ConfigStore {
    fn load(&self) -> Result<Settings, DomainError>;
    fn save(&self, settings: &Settings) -> Result<(), DomainError>;
}
