use std::fs;
use std::io::Read;
use std::path::Path;

use crate::domain::entry::{FileEntry, FileKind, Permissions};
use crate::domain::error::DomainError;
use crate::domain::ports::{FileHead, FileSystem};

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
            let created = match meta.created() {
                Ok(created) => Some(created),
                Err(error) if error.kind() == std::io::ErrorKind::Unsupported => None,
                Err(error) => return Err(map_io(error, &entry_path)),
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
                created,
                permissions: Permissions {
                    readonly: meta.permissions().readonly(),
                    mode: mode_of(&meta),
                },
            });
        }
        Ok(entries)
    }

    fn read_head(&self, path: &Path, max_bytes: u64) -> Result<FileHead, DomainError> {
        let file = fs::File::open(path).map_err(|e| map_io(e, path))?;
        let mut bytes = Vec::new();
        file.take(max_bytes + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| map_io(e, path))?;
        let truncated = bytes.len() as u64 > max_bytes;
        bytes.truncate(max_bytes as usize);
        Ok(FileHead { bytes, truncated })
    }

    fn copy(&self, source: &Path, destination: &Path) -> Result<(), DomainError> {
        ensure_absent(destination)?;
        copy_recursive(source, destination)
    }

    fn exists(&self, path: &Path) -> bool {
        fs::symlink_metadata(path).is_ok()
    }

    fn move_path(&self, source: &Path, destination: &Path) -> Result<(), DomainError> {
        ensure_absent(destination)?;
        rename_or_copy(source, destination, |from, to| fs::rename(from, to))
    }

    fn create_dir(&self, path: &Path) -> Result<(), DomainError> {
        ensure_absent(path)?;
        fs::create_dir(path).map_err(|e| map_io(e, path))
    }

    fn delete(&self, path: &Path) -> Result<(), DomainError> {
        remove_path(path)
    }
}

/// Renames `source` to `destination`. When the rename crosses devices, falls back to copy then delete.
fn rename_or_copy(
    source: &Path,
    destination: &Path,
    rename: impl FnOnce(&Path, &Path) -> std::io::Result<()>,
) -> Result<(), DomainError> {
    match rename(source, destination) {
        Ok(()) => Ok(()),
        Err(error) if is_cross_device(&error) => {
            copy_recursive(source, destination)?;
            remove_path(source)
        }
        Err(error) => Err(map_io(error, source)),
    }
}

fn remove_path(path: &Path) -> Result<(), DomainError> {
    let meta = fs::symlink_metadata(path).map_err(|e| map_io(e, path))?;
    let result = if meta.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    };
    result.map_err(|e| map_io(e, path))
}

#[cfg(unix)]
fn is_cross_device(error: &std::io::Error) -> bool {
    // errno EXDEV on Linux and macOS.
    error.raw_os_error() == Some(18)
}

#[cfg(windows)]
fn is_cross_device(error: &std::io::Error) -> bool {
    // ERROR_NOT_SAME_DEVICE.
    error.raw_os_error() == Some(17)
}

#[cfg(not(any(unix, windows)))]
fn is_cross_device(_error: &std::io::Error) -> bool {
    false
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

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn move_falls_back_to_copy_and_delete_when_rename_crosses_devices() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("source.txt");
        let destination = dir.path().join("moved.txt");
        fs::write(&source, b"hello").unwrap();

        rename_or_copy(&source, &destination, |_, _| {
            Err(std::io::Error::from_raw_os_error(18))
        })
        .unwrap();

        assert!(!source.exists());
        assert_eq!(fs::read(&destination).unwrap(), b"hello");
    }
}
