use std::path::{Path, PathBuf};

use crate::domain::operation::{plan_transfer, FileOperation, TransferKind};
use crate::domain::ports::FileSystem;

use super::file_service::FileService;
use super::job_service::{JobProgress, JobReport, JobService};

/// Copy and move of user-selected items into another directory.
#[derive(Clone)]
pub struct TransferService<F: FileSystem> {
    fs: F,
}

impl<F: FileSystem> TransferService<F> {
    pub fn new(fs: F) -> Self {
        Self { fs }
    }

    pub fn plan(sources: &[PathBuf], dest_dir: &Path, kind: TransferKind) -> Vec<FileOperation> {
        plan_transfer(sources, dest_dir, kind)
    }

    pub fn count_existing(&self, operations: &[FileOperation]) -> usize {
        operations
            .iter()
            .filter_map(FileOperation::destination)
            .filter(|destination| self.fs.exists(destination))
            .count()
    }
}

impl<F: FileSystem + Clone> TransferService<F> {
    pub fn run(
        &self,
        operations: &[FileOperation],
        on_progress: impl FnMut(JobProgress),
    ) -> JobReport {
        JobService::new(FileService::new(self.fs.clone())).run(operations, on_progress)
    }
}
