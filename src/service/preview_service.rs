use std::path::Path;

use crate::domain::error::DomainError;
use crate::domain::ports::FileSystem;
use crate::domain::viewer::Viewer;

/// Largest part of a file that the preview pane loads.
pub const MAX_PREVIEW_BYTES: u64 = 1024 * 1024;

pub struct PreviewService<F: FileSystem> {
    fs: F,
}

impl<F: FileSystem> PreviewService<F> {
    pub fn new(fs: F) -> Self {
        Self { fs }
    }

    pub fn open(&self, path: &Path) -> Result<Viewer, DomainError> {
        let head = self.fs.read_head(path, MAX_PREVIEW_BYTES)?;
        Viewer::from_head(path, head)
    }
}
