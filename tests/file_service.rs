use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use file_commando::domain::entry::FileEntry;
use file_commando::domain::error::DomainError;
use file_commando::domain::operation::FileOperation;
use file_commando::domain::ports::FileSystem;
use file_commando::service::file_service::FileService;

type Moves = Rc<RefCell<Vec<(PathBuf, PathBuf)>>>;

#[derive(Default)]
struct RecordingFs {
    moves: Moves,
}

impl FileSystem for RecordingFs {
    fn list_dir(&self, _path: &Path) -> Result<Vec<FileEntry>, DomainError> {
        Ok(Vec::new())
    }

    fn copy(&self, _source: &Path, _destination: &Path) -> Result<(), DomainError> {
        Ok(())
    }

    fn move_path(&self, source: &Path, destination: &Path) -> Result<(), DomainError> {
        self.moves
            .borrow_mut()
            .push((source.to_path_buf(), destination.to_path_buf()));
        Ok(())
    }

    fn delete(&self, _path: &Path) -> Result<(), DomainError> {
        Ok(())
    }
}

#[test]
fn rename_moves_entry_within_its_parent_directory() {
    let fs = RecordingFs::default();
    let moves = Rc::clone(&fs.moves);
    let service = FileService::new(fs);

    service
        .execute(&FileOperation::Rename {
            path: "/work/old.txt".into(),
            new_name: "new.txt".into(),
        })
        .unwrap();

    assert_eq!(
        *moves.borrow(),
        vec![(
            PathBuf::from("/work/old.txt"),
            PathBuf::from("/work/new.txt")
        )]
    );
}

#[test]
fn rename_with_path_separator_is_rejected_without_touching_fs() {
    let fs = RecordingFs::default();
    let moves = Rc::clone(&fs.moves);
    let service = FileService::new(fs);

    let error = service
        .execute(&FileOperation::Rename {
            path: "/work/old.txt".into(),
            new_name: "../escape.txt".into(),
        })
        .unwrap_err();

    assert!(matches!(error, DomainError::InvalidName(_)));
    assert!(moves.borrow().is_empty());
}
