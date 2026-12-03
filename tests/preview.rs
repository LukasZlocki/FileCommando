use std::path::Path;

use file_commando::domain::error::DomainError;
use file_commando::domain::ports::FileHead;
use file_commando::domain::viewer::Viewer;

#[test]
fn text_extensions_are_recognised_case_insensitively() {
    assert!(Viewer::is_text_file("README.md"));
    assert!(Viewer::is_text_file("notes.TXT"));
    assert!(Viewer::is_text_file("guide.markdown"));
    assert!(!Viewer::is_text_file("image.png"));
    assert!(!Viewer::is_text_file("Makefile"));
}

#[test]
fn crlf_and_tabs_are_normalised_into_lines() {
    let head = FileHead {
        bytes: b"a\r\n\tb\r\n".to_vec(),
        truncated: false,
    };
    let viewer = Viewer::from_head(Path::new("/t/a.txt"), head).unwrap();
    assert_eq!(viewer.lines, vec!["a", "    b"]);
}

#[test]
fn nul_bytes_mark_the_file_as_binary() {
    let head = FileHead {
        bytes: vec![b'a', 0, b'b'],
        truncated: false,
    };
    let error = Viewer::from_head(Path::new("/t/a.txt"), head).unwrap_err();
    assert!(matches!(error, DomainError::InvalidOperation(_)));
}

#[test]
fn scrolling_stays_within_the_text() {
    let head = FileHead {
        bytes: b"1\n2\n3\n".to_vec(),
        truncated: true,
    };
    let mut viewer = Viewer::from_head(Path::new("/t/a.txt"), head).unwrap();
    assert!(viewer.truncated);

    viewer.scroll_by(-1);
    assert_eq!(viewer.top, 0);
    viewer.scroll_by(10);
    assert_eq!(viewer.top, 2);
}
