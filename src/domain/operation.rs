use std::path::{Path, PathBuf};

use super::error::DomainError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferKind {
    Copy,
    Move,
}

/// Maps each source to the same file name inside `dest_dir`. Sources without a file name are skipped.
pub fn plan_transfer(
    sources: &[PathBuf],
    dest_dir: &Path,
    kind: TransferKind,
) -> Vec<FileOperation> {
    sources
        .iter()
        .filter_map(|source| {
            let destination = dest_dir.join(source.file_name()?);
            Some(match kind {
                TransferKind::Copy => FileOperation::Copy {
                    source: source.clone(),
                    destination,
                },
                TransferKind::Move => FileOperation::Move {
                    source: source.clone(),
                    destination,
                },
            })
        })
        .collect()
}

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
    CreateDir {
        parent: PathBuf,
        name: String,
    },
}

impl FileOperation {
    pub fn source(&self) -> Option<&Path> {
        match self {
            FileOperation::Copy { source, .. } | FileOperation::Move { source, .. } => Some(source),
            FileOperation::Delete { .. }
            | FileOperation::Rename { .. }
            | FileOperation::CreateDir { .. } => None,
        }
    }

    pub fn destination(&self) -> Option<&Path> {
        match self {
            FileOperation::Copy { destination, .. } | FileOperation::Move { destination, .. } => {
                Some(destination)
            }
            FileOperation::Delete { .. }
            | FileOperation::Rename { .. }
            | FileOperation::CreateDir { .. } => None,
        }
    }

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
            FileOperation::CreateDir { name, .. } => validate_file_name(name),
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
