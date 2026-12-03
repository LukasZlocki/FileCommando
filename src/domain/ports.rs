use std::path::Path;

use super::entry::FileEntry;
use super::error::DomainError;
use super::settings::Settings;

pub trait FileSystem {
    fn list_dir(&self, path: &Path) -> Result<Vec<FileEntry>, DomainError>;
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
