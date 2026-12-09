use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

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
    selected: usize,
    pub marked: BTreeSet<PathBuf>,
    pub sort: SortOrder,
    search: String,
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
        self.selected = self.selected.min(self.last_row());
    }

    pub fn set_sort(&mut self, sort: SortOrder) {
        self.sort = sort;
        let entries = std::mem::take(&mut self.entries);
        self.set_entries(entries);
    }

    /// Whether the list starts with a `...` row that goes up one folder.
    /// The root directory has no parent, so it has no such row.
    pub fn has_parent_row(&self) -> bool {
        self.current_dir.parent().is_some()
    }

    /// Index of the selected row in the list as displayed, including the `...` row.
    pub fn selected(&self) -> usize {
        self.selected
    }

    pub fn on_parent_row(&self) -> bool {
        self.has_parent_row() && self.selected == 0
    }

    /// The selected file or folder. `None` on the `...` row.
    pub fn selected_entry(&self) -> Option<&FileEntry> {
        self.selected
            .checked_sub(self.row_offset())
            .and_then(|index| self.entries.get(index))
    }

    /// 1-based position of the selected entry, or 0 on the `...` row.
    pub fn selected_position(&self) -> usize {
        self.selected
            .checked_sub(self.row_offset())
            .map_or(0, |index| index + 1)
    }

    /// Selects the entry at `index` in `entries`, ignoring the `...` row.
    pub fn select_entry(&mut self, index: usize) {
        self.selected = (index + self.row_offset()).min(self.last_row());
    }

    /// Selects the entry with the given path, or the first entry if it is not listed.
    pub fn select_path(&mut self, path: &Path) {
        let index = self
            .entries
            .iter()
            .position(|entry| entry.path == path)
            .unwrap_or(0);
        self.select_entry(index);
    }

    /// Selects the first row, which is the `...` row when there is one.
    pub fn select_first(&mut self) {
        self.selected = 0;
    }

    pub fn move_selection(&mut self, delta: isize) {
        let last = self.last_row() as isize;
        self.selected = (self.selected as isize + delta).clamp(0, last) as usize;
    }

    fn row_offset(&self) -> usize {
        usize::from(self.has_parent_row())
    }

    fn last_row(&self) -> usize {
        (self.entries.len() + self.row_offset()).saturating_sub(1)
    }

    pub fn page_up(&mut self) {
        self.move_selection(-10);
    }

    pub fn page_down(&mut self) {
        self.move_selection(10);
    }

    /// The typed prefix of the current type-ahead search, empty when there is none.
    pub fn search(&self) -> &str {
        &self.search
    }

    pub fn clear_search(&mut self) {
        self.search.clear();
    }

    /// Appends `c` to the search prefix and selects the nearest entry, starting at the cursor and
    /// wrapping around, whose name starts with the prefix (case-insensitive). With no match, the
    /// selection and prefix stay unchanged.
    pub fn type_ahead(&mut self, c: char) {
        let candidate = format!("{}{c}", self.search).to_lowercase();
        let count = self.entries.len();
        if count == 0 {
            return;
        }
        let start = self.selected.saturating_sub(self.row_offset());
        for step in 0..count {
            let index = (start + step) % count;
            if self.entries[index]
                .name
                .to_lowercase()
                .starts_with(&candidate)
            {
                self.select_entry(index);
                self.search.push(c);
                return;
            }
        }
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
