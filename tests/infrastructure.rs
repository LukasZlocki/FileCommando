use std::fs;

use file_commando::domain::error::DomainError;
use file_commando::domain::ports::{ConfigStore, FileSystem};
use file_commando::domain::settings::Settings;
use file_commando::infrastructure::config_file::TomlConfigStore;
use file_commando::infrastructure::fs::StdFileSystem;

#[test]
fn create_dir_makes_folder_and_rejects_existing_name() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("docs");

    StdFileSystem.create_dir(&folder).unwrap();
    assert!(folder.is_dir());

    let error = StdFileSystem.create_dir(&folder).unwrap_err();
    assert!(matches!(error, DomainError::AlreadyExists(_)));
}

#[test]
fn delete_removes_folder_with_contents() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("docs");
    fs::create_dir_all(folder.join("nested")).unwrap();
    fs::write(folder.join("nested").join("a.txt"), b"hello").unwrap();

    StdFileSystem.delete(&folder).unwrap();

    assert!(!folder.exists());
    assert!(dir.path().exists());
}

#[cfg(unix)]
#[test]
fn delete_removes_symlink_but_not_its_target() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("target");
    let link = dir.path().join("link");
    fs::create_dir(&target).unwrap();
    fs::write(target.join("keep.txt"), b"keep").unwrap();
    std::os::unix::fs::symlink(&target, &link).unwrap();

    StdFileSystem.delete(&link).unwrap();

    assert!(fs::symlink_metadata(&link).is_err());
    assert!(target.join("keep.txt").exists());
}

#[test]
fn copy_creates_destination_visible_in_listing() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("a.txt");
    fs::write(&source, b"hello").unwrap();

    StdFileSystem
        .copy(&source, &dir.path().join("b.txt"))
        .unwrap();

    let mut names: Vec<String> = StdFileSystem
        .list_dir(dir.path())
        .unwrap()
        .into_iter()
        .map(|entry| entry.name)
        .collect();
    names.sort();
    assert_eq!(names, vec!["a.txt", "b.txt"]);
}

#[test]
fn missing_config_file_loads_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let store = TomlConfigStore::new(dir.path().join("config.toml"));

    assert_eq!(store.load().unwrap(), Settings::default());
}

#[test]
fn read_head_caps_the_bytes_and_reports_truncation() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("long.txt");
    fs::write(&file, b"0123456789").unwrap();

    let head = StdFileSystem.read_head(&file, 4).unwrap();
    assert_eq!(head.bytes, b"0123");
    assert!(head.truncated);

    let head = StdFileSystem.read_head(&file, 10).unwrap();
    assert_eq!(head.bytes.len(), 10);
    assert!(!head.truncated);
}
