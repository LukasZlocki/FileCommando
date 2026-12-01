use crate::domain::error::DomainError;
use crate::domain::operation::FileOperation;
use crate::domain::ports::FileSystem;

use super::file_service::FileService;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JobProgress {
    pub completed: usize,
    pub total: usize,
}

#[derive(Debug, Default, PartialEq)]
pub struct JobReport {
    pub succeeded: usize,
    /// Index into the submitted operations, paired with its error.
    pub failures: Vec<(usize, DomainError)>,
}

pub struct JobService<F: FileSystem> {
    files: FileService<F>,
}

impl<F: FileSystem> JobService<F> {
    pub fn new(files: FileService<F>) -> Self {
        Self { files }
    }

    /// Runs every operation in order, continuing past failures so one bad item does not abort the batch.
    pub fn run(
        &self,
        operations: &[FileOperation],
        mut on_progress: impl FnMut(JobProgress),
    ) -> JobReport {
        let total = operations.len();
        let mut report = JobReport::default();
        for (index, operation) in operations.iter().enumerate() {
            match self.files.execute(operation) {
                Ok(()) => report.succeeded += 1,
                Err(error) => report.failures.push((index, error)),
            }
            on_progress(JobProgress {
                completed: index + 1,
                total,
            });
        }
        report
    }
}
