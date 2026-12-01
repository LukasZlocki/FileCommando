use std::fmt::Display;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::domain::error::DomainError;
use crate::domain::ports::ConfigStore;
use crate::domain::settings::Settings;

#[derive(Debug, Clone)]
pub struct TomlConfigStore {
    path: PathBuf,
}

impl TomlConfigStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

impl ConfigStore for TomlConfigStore {
    fn load(&self) -> Result<Settings, DomainError> {
        match fs::read_to_string(&self.path) {
            Ok(text) => toml::from_str(&text).map_err(|e| storage_error(&self.path, e)),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(Settings::default()),
            Err(e) => Err(storage_error(&self.path, e)),
        }
    }

    fn save(&self, settings: &Settings) -> Result<(), DomainError> {
        let text = toml::to_string_pretty(settings).map_err(|e| storage_error(&self.path, e))?;
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(|e| storage_error(&self.path, e))?;
        }
        fs::write(&self.path, text).map_err(|e| storage_error(&self.path, e))
    }
}

fn storage_error(path: &Path, error: impl Display) -> DomainError {
    DomainError::Storage(format!("{}: {error}", path.display()))
}
