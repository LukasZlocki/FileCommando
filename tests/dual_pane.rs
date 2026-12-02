use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use file_commando::domain::entry::{FileEntry, FileKind, Permissions};
use file_commando::domain::error::DomainError;
use file_commando::domain::ports::FileSystem;
use file_commando::domain::settings::Settings;
use file_commando::service::navigation_service::NavigationService;
use file_commando::ui::app::{App, Side};
use file_commando::ui::input::Action;

use std::path::Path;

#[derive(Default, Clone)]
struct MockFileSystem {
    directories: std::collections::HashMap<String, Vec<FileEntry>>,
    ops: Arc<Mutex<Vec<String>>>,
}

impl MockFileSystem {
    fn with_dir(mut self, path: &str, entries: Vec<FileEntry>) -> Self {
        self.directories.insert(path.to_string(), entries);
        self
    }

    fn recorded(&self) -> Vec<String> {
        self.ops.lock().unwrap().clone()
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

    fn copy(&self, source: &Path, destination: &Path) -> Result<(), DomainError> {
        self.record("copy", source, destination);
        Ok(())
    }

    fn move_path(&self, source: &Path, destination: &Path) -> Result<(), DomainError> {
        self.record("move", source, destination);
        Ok(())
    }

    fn delete(&self, path: &Path) -> Result<(), DomainError> {
        self.ops
            .lock()
            .unwrap()
            .push(format!("delete {}", path.display()));
        Ok(())
    }

    fn exists(&self, _path: &Path) -> bool {
        false
    }
}

impl MockFileSystem {
    fn record(&self, verb: &str, source: &Path, destination: &Path) {
        self.ops.lock().unwrap().push(format!(
            "{verb} {} {}",
            source.display(),
            destination.display()
        ));
    }
}

#[test]
fn dual_pane_starts_with_left_pane_active() {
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

    assert_eq!(app.active, Side::Left);
}

#[test]
fn switching_panels_toggles_active_side() {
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

    // Start on the `...` row
    assert_eq!(app.left.selected(), 0);

    // Move down
    app.handle(file_commando::ui::input::Action::Down);
    assert_eq!(app.left.selected(), 1);

    // Move down again
    app.handle(file_commando::ui::input::Action::Down);
    assert_eq!(app.left.selected(), 2);

    // Move up
    app.handle(file_commando::ui::input::Action::Up);
    assert_eq!(app.left.selected(), 1);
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
    assert_eq!(app.left.selected(), 2);
    assert_eq!(app.right.selected(), 0);

    // Switch to right pane and move
    app.handle(file_commando::ui::input::Action::SwitchPanel);
    app.handle(file_commando::ui::input::Action::Down);
    assert_eq!(app.right.selected(), 1);
    assert_eq!(app.left.selected(), 2); // Left pane unchanged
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
    app.left.select_entry(0);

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

    assert_eq!(app.left.selected(), 0);

    app.handle(file_commando::ui::input::Action::PageDown);
    assert_eq!(app.left.selected(), 10);

    app.handle(file_commando::ui::input::Action::PageUp);
    assert_eq!(app.left.selected(), 0);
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
    let fs =
        MockFileSystem::default().with_dir("/test", vec![MockFileSystem::file("file1.txt", 100)]);

    let nav = NavigationService::new(fs);
    let settings = Settings::default();
    let mut app = App::new(nav, settings, PathBuf::from("/test")).unwrap();

    assert_eq!(app.left.selected(), 0);

    // Rows are the `...` row and the one file
    app.handle(file_commando::ui::input::Action::Down);
    assert_eq!(app.left.selected(), 1);

    // Try to move beyond bounds
    app.handle(file_commando::ui::input::Action::Down);
    assert_eq!(app.left.selected(), 1); // Clamped to valid range

    app.handle(file_commando::ui::input::Action::Up);
    app.handle(file_commando::ui::input::Action::Up);
    assert_eq!(app.left.selected(), 0); // Can't go below 0
}

fn transfer_app(ops: &MockFileSystem) -> App<MockFileSystem> {
    let fs = ops
        .clone()
        .with_dir(
            "/test",
            vec![
                MockFileSystem::dir("dest"),
                MockFileSystem::dir("folder1"),
                MockFileSystem::file("file1.txt", 100),
            ],
        )
        .with_dir("/test/dest", vec![]);

    let nav = NavigationService::new(fs);
    let mut app = App::new(nav, Settings::default(), PathBuf::from("/test")).unwrap();

    // Open /test/dest in the right pane so the transfer destination differs from the source.
    app.handle(Action::SwitchPanel);
    let index = app
        .right
        .entries
        .iter()
        .position(|e| e.name == "dest")
        .unwrap();
    app.right.select_entry(index);
    app.handle(Action::Enter);
    app.handle(Action::SwitchPanel);
    assert_eq!(app.right.current_dir, PathBuf::from("/test/dest"));
    app
}

fn wait_for_transfer(app: &mut App<MockFileSystem>) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while app.is_transferring() {
        assert!(Instant::now() < deadline, "transfer did not finish");
        app.poll_transfer();
        thread::sleep(Duration::from_millis(5));
    }
}

fn select_left(app: &mut App<MockFileSystem>, name: &str) {
    let index = app
        .left
        .entries
        .iter()
        .position(|e| e.name == name)
        .unwrap();
    app.left.select_entry(index);
}

#[test]
fn copy_transfers_marked_items_to_other_pane() {
    let ops = MockFileSystem::default();
    let mut app = transfer_app(&ops);

    select_left(&mut app, "folder1");
    app.handle(Action::ToggleMark);
    select_left(&mut app, "file1.txt");
    app.handle(Action::ToggleMark);
    app.handle(Action::Copy);
    wait_for_transfer(&mut app);

    let recorded = ops.recorded();
    assert_eq!(recorded.len(), 2);
    assert!(recorded.contains(&"copy /test/folder1 /test/dest/folder1".to_string()));
    assert!(recorded.contains(&"copy /test/file1.txt /test/dest/file1.txt".to_string()));
    assert!(app.left.marked.is_empty());
}

#[test]
fn copy_without_marks_transfers_item_under_cursor() {
    let ops = MockFileSystem::default();
    let mut app = transfer_app(&ops);

    select_left(&mut app, "file1.txt");
    app.handle(Action::Copy);
    wait_for_transfer(&mut app);

    assert_eq!(
        ops.recorded(),
        vec!["copy /test/file1.txt /test/dest/file1.txt".to_string()]
    );
}

#[test]
fn toggle_mark_advances_cursor_to_next_row() {
    let ops = MockFileSystem::default();
    let mut app = transfer_app(&ops);

    select_left(&mut app, "dest");
    app.handle(Action::ToggleMark);
    assert_eq!(app.left.selected(), 2);
    assert_eq!(app.left.marked.len(), 1);
}

#[test]
fn move_waits_for_confirmation_before_touching_fs() {
    let ops = MockFileSystem::default();
    let mut app = transfer_app(&ops);

    select_left(&mut app, "file1.txt");
    app.handle(Action::Move);
    assert!(ops.recorded().is_empty());
    assert!(!app.is_transferring());

    // Keys other than Enter/Y/Esc/N are ignored while the dialog is open.
    let before = app.left.selected();
    app.handle(Action::Up);
    assert_eq!(app.left.selected(), before);
    assert!(ops.recorded().is_empty());
}

#[test]
fn confirming_move_runs_the_transfer() {
    let ops = MockFileSystem::default();
    let mut app = transfer_app(&ops);

    select_left(&mut app, "file1.txt");
    app.handle(Action::Move);
    app.handle(Action::Confirm);
    wait_for_transfer(&mut app);

    assert_eq!(
        ops.recorded(),
        vec!["move /test/file1.txt /test/dest/file1.txt".to_string()]
    );
}

#[test]
fn cancelling_move_runs_nothing_and_closes_dialog() {
    let ops = MockFileSystem::default();
    let mut app = transfer_app(&ops);

    select_left(&mut app, "file1.txt");
    app.handle(Action::Move);
    app.handle(Action::Cancel);
    assert!(!app.is_transferring());
    assert!(ops.recorded().is_empty());

    // Dialog is closed, so navigation works again.
    let before = app.left.selected();
    app.handle(Action::Up);
    assert_eq!(app.left.selected(), before - 1);
}

#[test]
fn enter_on_parent_row_goes_up_and_selects_folder_left() {
    let fs = MockFileSystem::default()
        .with_dir(
            "/test",
            vec![
                MockFileSystem::dir("dest"),
                MockFileSystem::file("file1.txt", 100),
            ],
        )
        .with_dir("/test/dest", vec![MockFileSystem::file("inside.txt", 10)]);

    let nav = NavigationService::new(fs);
    let mut app = App::new(nav, Settings::default(), PathBuf::from("/test/dest")).unwrap();

    assert!(app.left.on_parent_row());
    app.handle(Action::Enter);

    assert_eq!(app.left.current_dir, PathBuf::from("/test"));
    assert_eq!(app.left.selected(), 1);
    assert_eq!(
        app.left.selected_entry().map(|e| e.name.as_str()),
        Some("dest")
    );
}

#[test]
fn root_directory_has_no_parent_row() {
    let fs = MockFileSystem::default().with_dir("/", vec![MockFileSystem::file("file1.txt", 100)]);

    let nav = NavigationService::new(fs);
    let app = App::new(nav, Settings::default(), PathBuf::from("/")).unwrap();

    assert!(!app.left.has_parent_row());
    assert_eq!(app.left.selected(), 0);
    assert_eq!(
        app.left.selected_entry().map(|e| e.name.as_str()),
        Some("file1.txt")
    );
}

#[test]
fn parent_row_cannot_be_marked_or_copied() {
    let ops = MockFileSystem::default();
    let mut app = transfer_app(&ops);

    assert!(app.left.on_parent_row());
    app.handle(Action::ToggleMark);
    assert!(app.left.marked.is_empty());

    app.left.select_first();
    app.handle(Action::Copy);
    wait_for_transfer(&mut app);
    assert!(ops.recorded().is_empty());
}
