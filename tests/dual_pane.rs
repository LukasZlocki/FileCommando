use std::path::PathBuf;

use file_commando::domain::entry::{FileEntry, FileKind, Permissions};
use file_commando::domain::error::DomainError;
use file_commando::domain::ports::FileSystem;
use file_commando::service::navigation_service::NavigationService;
use file_commando::ui::app::{App, Side};
use file_commando::domain::settings::Settings;

use std::path::Path;

#[derive(Default, Clone)]
struct MockFileSystem {
    directories: std::collections::HashMap<String, Vec<FileEntry>>,
}

impl MockFileSystem {
    fn with_dir(mut self, path: &str, entries: Vec<FileEntry>) -> Self {
        self.directories.insert(path.to_string(), entries);
        self
    }

    fn dir(name: &str) -> FileEntry {
        FileEntry {
            name: name.to_string(),
            path: PathBuf::from(format!("/test/{}", name)),
            kind: FileKind::Directory,
            size: 0,
            permissions: Permissions::default(),
        }
    }

    fn file(name: &str, size: u64) -> FileEntry {
        FileEntry {
            name: name.to_string(),
            path: PathBuf::from(format!("/test/{}", name)),
            kind: FileKind::File,
            size,
            permissions: Permissions::default(),
        }
    }
}

impl FileSystem for MockFileSystem {
    fn list_dir(&self, path: &Path) -> Result<Vec<FileEntry>, DomainError> {
        self.directories
            .get(path.to_str().unwrap_or("/test"))
            .cloned()
            .ok_or_else(|| DomainError::Storage("Directory not found".into()))
    }

    fn copy(&self, _source: &Path, _destination: &Path) -> Result<(), DomainError> {
        Ok(())
    }

    fn move_path(&self, _source: &Path, _destination: &Path) -> Result<(), DomainError> {
        Ok(())
    }

    fn delete(&self, _path: &Path) -> Result<(), DomainError> {
        Ok(())
    }
}

#[test]
fn dual_pane_starts_with_left_pane_active() {
    let fs = MockFileSystem::default().with_dir(
        "/test",
        vec![MockFileSystem::dir("folder1"), MockFileSystem::file("file1.txt", 100)],
    );

    let nav = NavigationService::new(fs);
    let settings = Settings::default();
    let app = App::new(nav, settings, PathBuf::from("/test")).unwrap();

    assert_eq!(app.active, Side::Left);
}

#[test]
fn switching_panels_toggles_active_side() {
    let fs = MockFileSystem::default().with_dir(
        "/test",
        vec![MockFileSystem::dir("folder1"), MockFileSystem::file("file1.txt", 100)],
    );

    let nav = NavigationService::new(fs);
    let settings = Settings::default();
    let mut app = App::new(nav, settings, PathBuf::from("/test")).unwrap();

    assert_eq!(app.active, Side::Left);

    app.handle(file_commando::ui::input::Action::SwitchPanel);
    assert_eq!(app.active, Side::Right);

    app.handle(file_commando::ui::input::Action::SwitchPanel);
    assert_eq!(app.active, Side::Left);
}

#[test]
fn up_arrow_navigates_within_active_panel() {
    let fs = MockFileSystem::default().with_dir(
        "/test",
        vec![
            MockFileSystem::dir("folder1"),
            MockFileSystem::dir("folder2"),
            MockFileSystem::file("file1.txt", 100),
        ],
    );

    let nav = NavigationService::new(fs);
    let settings = Settings::default();
    let mut app = App::new(nav, settings, PathBuf::from("/test")).unwrap();

    // Start at first item
    assert_eq!(app.left.selected, 0);

    // Move down
    app.handle(file_commando::ui::input::Action::Down);
    assert_eq!(app.left.selected, 1);

    // Move down again
    app.handle(file_commando::ui::input::Action::Down);
    assert_eq!(app.left.selected, 2);

    // Move up
    app.handle(file_commando::ui::input::Action::Up);
    assert_eq!(app.left.selected, 1);
}

#[test]
fn pane_navigation_is_independent() {
    let fs = MockFileSystem::default().with_dir(
        "/test",
        vec![
            MockFileSystem::dir("folder1"),
            MockFileSystem::dir("folder2"),
            MockFileSystem::file("file1.txt", 100),
        ],
    );

    let nav = NavigationService::new(fs);
    let settings = Settings::default();
    let mut app = App::new(nav, settings, PathBuf::from("/test")).unwrap();

    // Move selection in left pane
    app.handle(file_commando::ui::input::Action::Down);
    app.handle(file_commando::ui::input::Action::Down);
    assert_eq!(app.left.selected, 2);
    assert_eq!(app.right.selected, 0);

    // Switch to right pane and move
    app.handle(file_commando::ui::input::Action::SwitchPanel);
    app.handle(file_commando::ui::input::Action::Down);
    assert_eq!(app.right.selected, 1);
    assert_eq!(app.left.selected, 2); // Left pane unchanged
}

#[test]
fn toggle_mark_marks_items_in_active_panel() {
    let fs = MockFileSystem::default().with_dir(
        "/test",
        vec![
            MockFileSystem::dir("folder1"),
            MockFileSystem::file("file1.txt", 100),
        ],
    );

    let nav = NavigationService::new(fs);
    let settings = Settings::default();
    let mut app = App::new(nav, settings, PathBuf::from("/test")).unwrap();

    let first_path = app.left.entries[0].path.clone();

    // Mark item in left pane
    app.handle(file_commando::ui::input::Action::ToggleMark);
    assert!(app.left.marked.contains(&first_path));
    assert!(app.right.marked.is_empty());

    // Switch and check right pane unaffected
    app.handle(file_commando::ui::input::Action::SwitchPanel);
    assert!(app.right.marked.is_empty());
}

#[test]
fn page_down_moves_selection_by_10() {
    let fs = MockFileSystem::default().with_dir(
        "/test",
        vec![
            MockFileSystem::file("file1.txt", 100),
            MockFileSystem::file("file2.txt", 100),
            MockFileSystem::file("file3.txt", 100),
            MockFileSystem::file("file4.txt", 100),
            MockFileSystem::file("file5.txt", 100),
            MockFileSystem::file("file6.txt", 100),
            MockFileSystem::file("file7.txt", 100),
            MockFileSystem::file("file8.txt", 100),
            MockFileSystem::file("file9.txt", 100),
            MockFileSystem::file("file10.txt", 100),
            MockFileSystem::file("file11.txt", 100),
            MockFileSystem::file("file12.txt", 100),
            MockFileSystem::file("file13.txt", 100),
            MockFileSystem::file("file14.txt", 100),
            MockFileSystem::file("file15.txt", 100),
        ],
    );

    let nav = NavigationService::new(fs);
    let settings = Settings::default();
    let mut app = App::new(nav, settings, PathBuf::from("/test")).unwrap();

    assert_eq!(app.left.selected, 0);

    app.handle(file_commando::ui::input::Action::PageDown);
    assert_eq!(app.left.selected, 10);

    app.handle(file_commando::ui::input::Action::PageUp);
    assert_eq!(app.left.selected, 0);
}

#[test]
fn both_panes_start_with_entries() {
    let fs = MockFileSystem::default().with_dir(
        "/test",
        vec![
            MockFileSystem::dir("folder1"),
            MockFileSystem::file("file1.txt", 100),
        ],
    );

    let nav = NavigationService::new(fs);
    let settings = Settings::default();
    let app = App::new(nav, settings, PathBuf::from("/test")).unwrap();

    assert!(!app.left.entries.is_empty());
    assert!(!app.right.entries.is_empty());
    assert_eq!(app.left.entries, app.right.entries);
}

#[test]
fn selected_entry_clamped_to_valid_range() {
    let fs = MockFileSystem::default().with_dir(
        "/test",
        vec![MockFileSystem::file("file1.txt", 100)],
    );

    let nav = NavigationService::new(fs);
    let settings = Settings::default();
    let mut app = App::new(nav, settings, PathBuf::from("/test")).unwrap();

    assert_eq!(app.left.selected, 0);

    // Try to move beyond bounds
    app.handle(file_commando::ui::input::Action::Down);
    assert_eq!(app.left.selected, 0); // Clamped to valid range

    app.handle(file_commando::ui::input::Action::Up);
    assert_eq!(app.left.selected, 0); // Can't go below 0
}
