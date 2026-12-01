use std::fs;

use file_commando::domain::ports::{ConfigStore, FileSystem};
use file_commando::domain::settings::Settings;
use file_commando::infrastructure::config_file::TomlConfigStore;
use file_commando::infrastructure::fs::StdFileSystem;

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
