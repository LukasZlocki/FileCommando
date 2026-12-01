use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::path::PathBuf;

use super::entry::FileEntry;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortOrder {
    #[default]
    Name,
    Size,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Panel {
    pub current_dir: PathBuf,
    pub entries: Vec<FileEntry>,
    pub selected: usize,
    pub marked: BTreeSet<PathBuf>,
    pub sort: SortOrder,
}

impl Panel {
    pub fn new(current_dir: PathBuf) -> Self {
        Self {
            current_dir,
            ..Self::default()
        }
    }

    /// Replaces the listing, keeps the selection in range and drops marks for vanished paths.
    pub fn set_entries(&mut self, mut entries: Vec<FileEntry>) {
        let sort = self.sort;
        entries.sort_by(|a, b| compare(a, b, sort));
        self.marked
            .retain(|path| entries.iter().any(|entry| &entry.path == path));
        self.entries = entries;
        self.selected = self.selected.min(self.entries.len().saturating_sub(1));
    }

    pub fn set_sort(&mut self, sort: SortOrder) {
        self.sort = sort;
        let entries = std::mem::take(&mut self.entries);
        self.set_entries(entries);
    }

    pub fn selected_entry(&self) -> Option<&FileEntry> {
        self.entries.get(self.selected)
    }

    pub fn move_selection(&mut self, delta: isize) {
        let last = self.entries.len().saturating_sub(1) as isize;
        self.selected = (self.selected as isize + delta).clamp(0, last) as usize;
    }

    pub fn page_up(&mut self) {
        self.move_selection(-10);
    }

    pub fn page_down(&mut self) {
        self.move_selection(10);
    }

    pub fn toggle_mark(&mut self) {
        if let Some(entry) = self.selected_entry() {
            let path = entry.path.clone();
            if !self.marked.remove(&path) {
                self.marked.insert(path);
            }
        }
    }
}

/// Directories always come first; ties fall back to name so the order is stable.
fn compare(a: &FileEntry, b: &FileEntry, sort: SortOrder) -> Ordering {
    let dirs_first = b.is_dir().cmp(&a.is_dir());
    let key = match sort {
        SortOrder::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        SortOrder::Size => a.size.cmp(&b.size),
    };
    dirs_first.then(key).then_with(|| a.name.cmp(&b.name))
}
