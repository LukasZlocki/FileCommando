use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use file_commando::domain::entry::FileEntry;
use file_commando::domain::error::DomainError;
use file_commando::domain::operation::FileOperation;
use file_commando::domain::ports::{FileHead, FileSystem};
use file_commando::service::file_service::FileService;

type Moves = Rc<RefCell<Vec<(PathBuf, PathBuf)>>>;

#[derive(Default)]
struct RecordingFs {
    moves: Moves,
    deletes: Rc<RefCell<Vec<PathBuf>>>,
    creates: Rc<RefCell<Vec<PathBuf>>>,
    destination_exists: bool,
}

impl FileSystem for RecordingFs {
    fn list_dir(&self, _path: &Path) -> Result<Vec<FileEntry>, DomainError> {
        Ok(Vec::new())
    }

    fn read_head(&self, _path: &Path, _max_bytes: u64) -> Result<FileHead, DomainError> {
        Ok(FileHead::default())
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

    fn create_dir(&self, path: &Path) -> Result<(), DomainError> {
        self.creates.borrow_mut().push(path.to_path_buf());
        Ok(())
    }

    fn delete(&self, path: &Path) -> Result<(), DomainError> {
        self.deletes.borrow_mut().push(path.to_path_buf());
        Ok(())
    }

    fn exists(&self, _path: &Path) -> bool {
        self.destination_exists
    }
}

#[test]
fn move_over_existing_destination_deletes_it_first() {
    let fs = RecordingFs {
        destination_exists: true,
        ..Default::default()
    };
    let moves = Rc::clone(&fs.moves);
    let deletes = Rc::clone(&fs.deletes);
    let service = FileService::new(fs);

    service
        .execute(&FileOperation::Move {
            source: "/src/a.txt".into(),
            destination: "/dst/a.txt".into(),
        })
        .unwrap();

    assert_eq!(*deletes.borrow(), vec![PathBuf::from("/dst/a.txt")]);
    assert_eq!(
        *moves.borrow(),
        vec![(PathBuf::from("/src/a.txt"), PathBuf::from("/dst/a.txt"))]
    );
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

#[test]
fn create_dir_makes_folder_named_inside_parent() {
    let fs = RecordingFs::default();
    let creates = Rc::clone(&fs.creates);
    let service = FileService::new(fs);

    service
        .execute(&FileOperation::CreateDir {
            parent: "/work".into(),
            name: "docs".into(),
        })
        .unwrap();

    assert_eq!(*creates.borrow(), vec![PathBuf::from("/work/docs")]);
}

#[test]
fn create_dir_with_path_separator_is_rejected_without_touching_fs() {
    let fs = RecordingFs::default();
    let creates = Rc::clone(&fs.creates);
    let service = FileService::new(fs);

    let error = service
        .execute(&FileOperation::CreateDir {
            parent: "/work".into(),
            name: "a/b".into(),
        })
        .unwrap_err();

    assert!(matches!(error, DomainError::InvalidName(_)));
    assert!(creates.borrow().is_empty());
}
