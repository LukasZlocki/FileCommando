use std::path::{Path, PathBuf};

use super::error::DomainError;
use super::ports::FileHead;

/// Text of a file being previewed, with the scroll position in logical lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Viewer {
    pub path: PathBuf,
    pub lines: Vec<String>,
    pub top: usize,
    pub truncated: bool,
}

impl Viewer {
    /// Extensions that open in the preview pane, compared case-insensitively.
    pub fn is_text_file(name: &str) -> bool {
        name.rsplit_once('.').is_some_and(|(_, ext)| {
            ["md", "markdown", "txt"]
                .iter()
                .any(|known| ext.eq_ignore_ascii_case(known))
        })
    }

    /// Builds a viewer from raw bytes. Files containing NUL bytes are rejected as binary.
    pub fn from_head(path: &Path, head: FileHead) -> Result<Self, DomainError> {
        if head.bytes.contains(&0) {
            return Err(DomainError::InvalidOperation(format!(
                "{} is not a text file",
                path.display()
            )));
        }
        let text = String::from_utf8_lossy(&head.bytes);
        let lines = text
            .lines()
            .map(|line| line.replace('\t', "    "))
            .collect();
        Ok(Self {
            path: path.to_path_buf(),
            lines,
            top: 0,
            truncated: head.truncated,
        })
    }

    /// Moves the top line by `delta`, staying within the text.
    pub fn scroll_by(&mut self, delta: isize) {
        let last = self.lines.len().saturating_sub(1) as isize;
        self.top = (self.top as isize + delta).clamp(0, last) as usize;
    }
}
