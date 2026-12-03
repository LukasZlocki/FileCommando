use std::path::{Path, PathBuf};

use super::error::DomainError;
use super::markdown::{classify_lines, LineKind};
use super::ports::FileHead;

/// Text of a file being previewed, with the scroll position in logical lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Viewer {
    pub path: PathBuf,
    pub lines: Vec<String>,
    /// One entry per line for Markdown files; empty for plain text.
    pub kinds: Vec<LineKind>,
    pub top: usize,
    pub truncated: bool,
}

impl Viewer {
    /// Extensions that open in the preview pane, compared case-insensitively.
    pub fn is_text_file(name: &str) -> bool {
        Self::is_markdown_file(name) || extension_is(name, "txt")
    }

    /// Markdown extensions, compared case-insensitively.
    pub fn is_markdown_file(name: &str) -> bool {
        extension_is(name, "md") || extension_is(name, "markdown")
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
        let lines: Vec<String> = text
            .lines()
            .map(|line| line.replace('\t', "    "))
            .collect();
        let is_markdown = path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(Self::is_markdown_file);
        let kinds = if is_markdown {
            classify_lines(&lines)
        } else {
            Vec::new()
        };
        Ok(Self {
            path: path.to_path_buf(),
            lines,
            kinds,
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

fn extension_is(name: &str, expected: &str) -> bool {
    name.rsplit_once('.')
        .is_some_and(|(_, ext)| ext.eq_ignore_ascii_case(expected))
}
