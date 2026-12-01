use std::path::{Path, PathBuf};

use super::error::DomainError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileOperation {
    Copy {
        source: PathBuf,
        destination: PathBuf,
    },
    Move {
        source: PathBuf,
        destination: PathBuf,
    },
    Delete {
        path: PathBuf,
    },
    Rename {
        path: PathBuf,
        new_name: String,
    },
}

impl FileOperation {
    pub fn validate(&self) -> Result<(), DomainError> {
        match self {
            FileOperation::Copy {
                source,
                destination,
            }
            | FileOperation::Move {
                source,
                destination,
            } => {
                if source == destination {
                    return Err(DomainError::InvalidOperation(
                        "source and destination are the same".into(),
                    ));
                }
                if destination.starts_with(source) {
                    return Err(DomainError::InvalidOperation(
                        "cannot copy or move a directory into itself".into(),
                    ));
                }
                Ok(())
            }
            FileOperation::Delete { path } => ensure_not_root(path),
            FileOperation::Rename { path, new_name } => {
                ensure_not_root(path)?;
                validate_file_name(new_name)
            }
        }
    }
}

pub fn validate_file_name(name: &str) -> Result<(), DomainError> {
    let invalid =
        name.is_empty() || name == "." || name == ".." || name.contains(['/', '\\', '\0']);
    if invalid {
        Err(DomainError::InvalidName(name.to_string()))
    } else {
        Ok(())
    }
}

fn ensure_not_root(path: &Path) -> Result<(), DomainError> {
    if path.parent().is_none() {
        Err(DomainError::InvalidOperation(
            "refusing to operate on a filesystem root".into(),
        ))
    } else {
        Ok(())
    }
}
