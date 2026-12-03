use std::path::Path;

use crate::domain::error::DomainError;
use crate::domain::operation::FileOperation;
use crate::domain::ports::FileSystem;

pub struct FileService<F: FileSystem> {
    fs: F,
}

impl<F: FileSystem> FileService<F> {
    pub fn new(fs: F) -> Self {
        Self { fs }
    }

    pub fn execute(&self, operation: &FileOperation) -> Result<(), DomainError> {
        operation.validate()?;
        match operation {
            FileOperation::Copy {
                source,
                destination,
            } => {
                self.clear_destination(destination)?;
                self.fs.copy(source, destination)
            }
            FileOperation::Move {
                source,
                destination,
            } => {
                self.clear_destination(destination)?;
                self.fs.move_path(source, destination)
            }
            FileOperation::Delete { path } => self.fs.delete(path),
            FileOperation::Rename { path, new_name } => {
                let parent = path.parent().ok_or_else(|| {
                    DomainError::InvalidOperation("entry has no parent directory".into())
                })?;
                self.fs.move_path(path, &parent.join(new_name))
            }
            FileOperation::CreateDir { parent, name } => self.fs.create_dir(&parent.join(name)),
        }
    }

    /// Copy and move replace an existing destination, so the new item never fails on a name clash.
    fn clear_destination(&self, destination: &Path) -> Result<(), DomainError> {
        if self.fs.exists(destination) {
            self.fs.delete(destination)?;
        }
        Ok(())
    }
}
