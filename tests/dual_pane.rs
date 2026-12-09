use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use file_commando::domain::entry::{FileEntry, FileKind, Permissions};
use file_commando::domain::error::DomainError;
use file_commando::domain::ports::{FileHead, FileSystem};
use file_commando::domain::settings::Settings;
use file_commando::service::navigation_service::NavigationService;
use file_commando::ui::app::{App, Side};
use file_commando::ui::input::{self, Action, PromptKey};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use std::path::Path;

#[derive(Default, Clone)]
struct MockFileSystem {
    directories: Arc<Mutex<std::collections::HashMap<String, Vec<FileEntry>>>>,
    files: Arc<Mutex<std::collections::HashMap<String, Vec<u8>>>>,
    ops: Arc<Mutex<Vec<String>>>,
}

impl MockFileSystem {
    fn with_dir(self, path: &str, entries: Vec<FileEntry>) -> Self {
        self.directories
            .lock()
            .unwrap()
            .insert(path.to_string(), entries);
        self
    }

    fn with_file_content(self, path: &str, content: &[u8]) -> Self {
        self.files
            .lock()
            .unwrap()
            .insert(path.to_string(), content.to_vec());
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
            created: None,
            permissions: Permissions::default(),
        }
    }

    fn file(name: &str, size: u64) -> FileEntry {
        FileEntry {
            name: name.to_string(),
            path: PathBuf::from(format!("/test/{}", name)),
            kind: FileKind::File,
            size,
            created: None,
            permissions: Permissions::default(),
        }
    }
}

impl FileSystem for MockFileSystem {
    fn list_dir(&self, path: &Path) -> Result<Vec<FileEntry>, DomainError> {
        self.directories
            .lock()
            .unwrap()
            .get(path.to_str().unwrap_or("/test"))
            .cloned()
            .ok_or_else(|| DomainError::Storage("Directory not found".into()))
    }

    fn read_head(&self, path: &Path, max_bytes: u64) -> Result<FileHead, DomainError> {
        let files = self.files.lock().unwrap();
        let content = files
            .get(path.to_str().unwrap_or("/test"))
            .ok_or_else(|| DomainError::NotFound(path.to_path_buf()))?;
        let limit = max_bytes as usize;
        Ok(FileHead {
            bytes: content[..content.len().min(limit)].to_vec(),
            truncated: content.len() > limit,
        })
    }

    fn copy(&self, source: &Path, destination: &Path) -> Result<(), DomainError> {
        self.record("copy", source, destination);
        Ok(())
    }

    fn create_dir(&self, path: &Path) -> Result<(), DomainError> {
        let parent = path.parent().and_then(Path::to_str).unwrap_or("/test");
        let mut directories = self.directories.lock().unwrap();
        let entries = directories.entry(parent.to_string()).or_default();
        if entries.iter().any(|entry| entry.path == path) {
            return Err(DomainError::AlreadyExists(path.to_path_buf()));
        }
        entries.push(FileEntry {
            name: path.file_name().unwrap().to_string_lossy().into_owned(),
            path: path.to_path_buf(),
            kind: FileKind::Directory,
            size: 0,
            created: None,
            permissions: Permissions::default(),
        });
        self.ops
            .lock()
            .unwrap()
            .push(format!("mkdir {}", path.display()));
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
fn configured_file_columns_apply_to_both_panels() {
    use ratatui::{backend::TestBackend, Terminal};
    use std::time::UNIX_EPOCH;

    let mut entry = MockFileSystem::file("file.txt", 4_200);
    entry.created = Some(UNIX_EPOCH);
    let fs = MockFileSystem::default().with_dir("/test", vec![entry]);
    let mut app = App::new(
        NavigationService::new(fs),
        Settings::default(),
        PathBuf::from("/test"),
    )
    .unwrap();
    let mut terminal = Terminal::new(TestBackend::new(100, 10)).unwrap();

    for (date, size) in [(true, true), (true, false), (false, true), (false, false)] {
        app.settings.show_created_date = date;
        app.settings.show_size = size;
        terminal.draw(|frame| app.draw(frame)).unwrap();
        let buffer = terminal.backend().buffer();
        let row: String = (0..100).map(|x| buffer[(x, 2)].symbol()).collect();
        assert_eq!(row.matches("01.01.1970").count(), if date { 2 } else { 0 });
        assert_eq!(row.matches("4.2 KB").count(), if size { 2 } else { 0 });
    }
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
fn delete_with_marks_waits_for_confirmation_then_deletes_marked_items() {
    let ops = MockFileSystem::default();
    let mut app = transfer_app(&ops);

    select_left(&mut app, "folder1");
    app.handle(Action::ToggleMark);
    select_left(&mut app, "file1.txt");
    app.handle(Action::ToggleMark);
    app.handle(Action::Delete);
    assert!(!app.is_transferring());
    assert!(ops.recorded().is_empty());

    app.handle(Action::Confirm);
    wait_for_transfer(&mut app);

    let recorded = ops.recorded();
    assert_eq!(recorded.len(), 2);
    assert!(recorded.contains(&"delete /test/folder1".to_string()));
    assert!(recorded.contains(&"delete /test/file1.txt".to_string()));
    assert!(app.left.marked.is_empty());
    assert_eq!(app.status, "Deleted 2 items");
}

#[test]
fn delete_without_marks_targets_item_under_cursor() {
    let ops = MockFileSystem::default();
    let mut app = transfer_app(&ops);

    select_left(&mut app, "file1.txt");
    app.handle(Action::Delete);
    app.handle(Action::Confirm);
    wait_for_transfer(&mut app);

    assert_eq!(ops.recorded(), vec!["delete /test/file1.txt".to_string()]);
}

#[test]
fn delete_cancel_deletes_nothing() {
    let ops = MockFileSystem::default();
    let mut app = transfer_app(&ops);

    select_left(&mut app, "file1.txt");
    app.handle(Action::Delete);
    app.handle(Action::Cancel);

    assert!(ops.recorded().is_empty());
    assert!(!app.is_transferring());
    assert_eq!(app.status, "Delete cancelled");
}

#[test]
fn delete_on_parent_row_does_nothing() {
    let ops = MockFileSystem::default();
    let mut app = transfer_app(&ops);

    app.left.move_selection(-1000);
    app.handle(Action::Delete);

    assert!(ops.recorded().is_empty());
    assert_eq!(app.status, "Nothing to delete");
}

#[test]
fn delete_skips_confirmation_when_setting_is_off() {
    let ops = MockFileSystem::default();
    let mut app = transfer_app(&ops);
    app.settings.confirm_delete = false;

    select_left(&mut app, "file1.txt");
    app.handle(Action::Delete);
    wait_for_transfer(&mut app);

    assert_eq!(ops.recorded(), vec!["delete /test/file1.txt".to_string()]);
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

fn type_text(app: &mut App<MockFileSystem>, text: &str) {
    for c in text.chars() {
        app.handle_prompt(PromptKey::Char(c));
    }
}

#[test]
fn f7_opens_new_folder_prompt() {
    assert_eq!(
        input::map_key(KeyEvent::new(KeyCode::F(7), KeyModifiers::NONE)),
        Some(Action::NewFolder)
    );
}

#[test]
fn new_folder_is_trimmed_created_in_active_pane_and_selected() {
    let ops = MockFileSystem::default();
    let mut app = transfer_app(&ops);

    app.handle(Action::NewFolder);
    type_text(&mut app, "  docs  ");
    app.handle_prompt(PromptKey::Submit);

    assert_eq!(ops.recorded(), vec!["mkdir /test/docs".to_string()]);
    assert!(!app.is_creating_folder());
    assert_eq!(app.status, "Created folder docs");
    assert_eq!(app.left.selected_entry().unwrap().name, "docs");
    assert_eq!(app.right.current_dir, PathBuf::from("/test/dest"));
}

#[test]
fn typed_characters_are_text_not_commands() {
    let ops = MockFileSystem::default();
    let mut app = transfer_app(&ops);

    app.handle(Action::NewFolder);
    type_text(&mut app, "q");
    app.handle(Action::Quit);

    assert!(app.running);
    assert!(app.is_creating_folder());
    assert!(matches!(
        input::map_prompt_key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE)),
        Some(PromptKey::Char('q'))
    ));
}

#[test]
fn escape_cancels_new_folder_without_creating() {
    let ops = MockFileSystem::default();
    let mut app = transfer_app(&ops);

    app.handle(Action::NewFolder);
    type_text(&mut app, "docs");
    app.handle_prompt(PromptKey::Cancel);

    assert!(!app.is_creating_folder());
    assert_eq!(app.status, "New folder cancelled");
    assert!(ops.recorded().is_empty());
}

#[test]
fn existing_name_keeps_prompt_open_for_correction() {
    let ops = MockFileSystem::default();
    let mut app = transfer_app(&ops);

    app.handle(Action::NewFolder);
    type_text(&mut app, "dest");
    app.handle_prompt(PromptKey::Submit);

    assert!(app.is_creating_folder());
    assert!(ops.recorded().is_empty());
}

fn preview_app() -> App<MockFileSystem> {
    let text: String = (1..=30).map(|n| format!("line {n}\n")).collect();
    let fs = MockFileSystem::default()
        .with_dir(
            "/test",
            vec![
                MockFileSystem::file("notes.md", 0),
                MockFileSystem::file("data.bin", 0),
                MockFileSystem::file("broken.txt", 0),
            ],
        )
        .with_file_content("/test/notes.md", text.as_bytes())
        .with_file_content("/test/broken.txt", b"abc\0def");
    let mut app = App::new(
        NavigationService::new(fs),
        Settings::default(),
        PathBuf::from("/test"),
    )
    .unwrap();
    app.handle(Action::Down);
    app
}

fn select_named(app: &mut App<MockFileSystem>, name: &str) {
    let index = app
        .left
        .entries
        .iter()
        .position(|e| e.name == name)
        .unwrap();
    app.left.select_entry(index);
}

#[test]
fn enter_on_text_file_previews_it_in_the_other_pane() {
    let mut app = preview_app();
    select_named(&mut app, "notes.md");
    app.handle(Action::Enter);

    let (side, viewer) = app.viewer().unwrap();
    assert_eq!(side, Side::Right);
    assert_eq!(viewer.lines.len(), 30);
    assert_eq!(app.active, Side::Left);
    assert_eq!(app.right.current_dir, PathBuf::from("/test"));
}

#[test]
fn tab_focus_scrolls_preview_instead_of_panel_selection() {
    let mut app = preview_app();
    select_named(&mut app, "notes.md");
    app.handle(Action::Enter);
    let selected = app.left.selected();

    app.handle(Action::SwitchPanel);
    app.handle(Action::Down);
    app.handle(Action::PageDown);
    assert_eq!(app.viewer().unwrap().1.top, 11);
    assert_eq!(app.left.selected(), selected);

    app.handle(Action::PageUp);
    app.handle(Action::Up);
    assert_eq!(app.viewer().unwrap().1.top, 0);
}

#[test]
fn escape_closes_preview_and_returns_focus_to_file_pane() {
    let mut app = preview_app();
    select_named(&mut app, "notes.md");
    app.handle(Action::Enter);
    app.handle(Action::SwitchPanel);

    app.handle(Action::CloseViewer);
    assert!(app.viewer().is_none());
    assert_eq!(app.active, Side::Left);
}

#[test]
fn enter_on_non_text_file_does_not_open_preview() {
    let mut app = preview_app();
    select_named(&mut app, "data.bin");
    app.handle(Action::Enter);
    assert!(app.viewer().is_none());
}

#[test]
fn enter_on_binary_text_file_reports_error_and_opens_nothing() {
    let mut app = preview_app();
    select_named(&mut app, "broken.txt");
    app.handle(Action::Enter);
    assert!(app.viewer().is_none());
    assert!(app.status.contains("not a text file"), "{}", app.status);
}

fn search_app() -> App<MockFileSystem> {
    let fs = MockFileSystem::default().with_dir(
        "/test",
        vec![
            MockFileSystem::file("Alpha", 1),
            MockFileSystem::file("beta", 1),
            MockFileSystem::file("tamago", 1),
            MockFileSystem::file("tango", 1),
            MockFileSystem::file("zulu", 1),
        ],
    );
    let nav = NavigationService::new(fs);
    App::new(nav, Settings::default(), PathBuf::from("/test")).unwrap()
}

fn selected_name(app: &App<MockFileSystem>) -> String {
    app.left
        .selected_entry()
        .map(|entry| entry.name.clone())
        .unwrap_or_default()
}

#[test]
fn typing_letters_narrows_search_to_nearest_match() {
    let mut app = search_app();

    app.handle(Action::TypeAhead('t'));
    assert_eq!(selected_name(&app), "tamago");

    app.handle(Action::TypeAhead('a'));
    assert_eq!(selected_name(&app), "tamago");

    app.handle(Action::TypeAhead('n'));
    assert_eq!(selected_name(&app), "tango");
    assert_eq!(app.left.search(), "tan");
}

#[test]
fn type_ahead_is_case_insensitive_and_wraps_around() {
    let mut app = search_app();
    app.left.select_entry(4); // "zulu"

    app.handle(Action::TypeAhead('A'));
    assert_eq!(selected_name(&app), "Alpha");
}

#[test]
fn no_match_keeps_selection_and_prefix() {
    let mut app = search_app();
    app.handle(Action::TypeAhead('t'));
    app.handle(Action::TypeAhead('z'));
    app.handle(Action::TypeAhead('x'));

    assert_eq!(selected_name(&app), "tamago");
    assert_eq!(app.left.search(), "t");
}

#[test]
fn navigation_clears_search_prefix() {
    let mut app = search_app();
    app.handle(Action::TypeAhead('t'));
    app.handle(Action::Down);
    assert_eq!(app.left.search(), "");
}

#[test]
fn q_types_into_search_and_escape_quits_without_viewer() {
    let q = KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE);
    assert_eq!(input::map_key(q), Some(Action::TypeAhead('q')));

    let mut app = search_app();
    app.handle(Action::CloseViewer);
    assert!(!app.running);
}
