use std::fs;
use std::path::Path;

use crate::domain::entry::{FileEntry, FileKind, Permissions};
use crate::domain::error::DomainError;
use crate::domain::ports::FileSystem;

#[derive(Debug, Default, Clone, Copy)]
pub struct StdFileSystem;

impl FileSystem for StdFileSystem {
    fn list_dir(&self, path: &Path) -> Result<Vec<FileEntry>, DomainError> {
        let read_dir = fs::read_dir(path).map_err(|e| map_io(e, path))?;
        let mut entries = Vec::new();
        for item in read_dir {
            let item = item.map_err(|e| map_io(e, path))?;
            let entry_path = item.path();
            let meta = fs::symlink_metadata(&entry_path).map_err(|e| map_io(e, &entry_path))?;
            let file_type = meta.file_type();
            let kind = if file_type.is_symlink() {
                FileKind::Symlink
            } else if file_type.is_dir() {
                FileKind::Directory
            } else if file_type.is_file() {
                FileKind::File
            } else {
                FileKind::Other
            };
            entries.push(FileEntry {
                name: item.file_name().to_string_lossy().into_owned(),
                path: entry_path,
                kind,
                size: if kind == FileKind::File {
                    meta.len()
                } else {
                    0
                },
                permissions: Permissions {
                    readonly: meta.permissions().readonly(),
                    mode: mode_of(&meta),
                },
            });
        }
        Ok(entries)
    }

    fn copy(&self, source: &Path, destination: &Path) -> Result<(), DomainError> {
        ensure_absent(destination)?;
        copy_recursive(source, destination)
    }

    fn move_path(&self, source: &Path, destination: &Path) -> Result<(), DomainError> {
        ensure_absent(destination)?;
        fs::rename(source, destination).map_err(|e| map_io(e, source))
    }

    fn delete(&self, path: &Path) -> Result<(), DomainError> {
        let meta = fs::symlink_metadata(path).map_err(|e| map_io(e, path))?;
        let result = if meta.is_dir() {
            fs::remove_dir_all(path)
        } else {
            fs::remove_file(path)
        };
        result.map_err(|e| map_io(e, path))
    }
}

fn copy_recursive(source: &Path, destination: &Path) -> Result<(), DomainError> {
    let meta = fs::symlink_metadata(source).map_err(|e| map_io(e, source))?;
    if meta.is_dir() {
        fs::create_dir(destination).map_err(|e| map_io(e, destination))?;
        let read_dir = fs::read_dir(source).map_err(|e| map_io(e, source))?;
        for item in read_dir {
            let item = item.map_err(|e| map_io(e, source))?;
            copy_recursive(&item.path(), &destination.join(item.file_name()))?;
        }
        Ok(())
    } else {
        fs::copy(source, destination)
            .map(|_| ())
            .map_err(|e| map_io(e, source))
    }
}

fn ensure_absent(path: &Path) -> Result<(), DomainError> {
    if fs::symlink_metadata(path).is_ok() {
        Err(DomainError::AlreadyExists(path.to_path_buf()))
    } else {
        Ok(())
    }
}

fn map_io(error: std::io::Error, path: &Path) -> DomainError {
    match error.kind() {
        std::io::ErrorKind::NotFound => DomainError::NotFound(path.to_path_buf()),
        std::io::ErrorKind::AlreadyExists => DomainError::AlreadyExists(path.to_path_buf()),
        _ => DomainError::Storage(format!("{}: {error}", path.display())),
    }
}

#[cfg(unix)]
fn mode_of(meta: &fs::Metadata) -> Option<u32> {
    use std::os::unix::fs::PermissionsExt;
    Some(meta.permissions().mode())
}

#[cfg(not(unix))]
fn mode_of(_meta: &fs::Metadata) -> Option<u32> {
    None
}
