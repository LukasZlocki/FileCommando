use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DomainError {
    #[error("invalid file name: {0:?}")]
    InvalidName(String),
    #[error("invalid operation: {0}")]
    InvalidOperation(String),
    #[error("path not found: {}", .0.display())]
    NotFound(PathBuf),
    #[error("path already exists: {}", .0.display())]
    AlreadyExists(PathBuf),
    #[error("storage failure: {0}")]
    Storage(String),
}
