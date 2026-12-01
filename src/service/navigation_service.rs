use std::path::PathBuf;

use crate::domain::error::DomainError;
use crate::domain::panel::Panel;
use crate::domain::ports::FileSystem;

pub struct NavigationService<F: FileSystem> {
    fs: F,
}

impl<F: FileSystem> NavigationService<F> {
    pub fn new(fs: F) -> Self {
        Self { fs }
    }

    pub fn filesystem(&self) -> &F {
        &self.fs
    }

    pub fn open(&self, dir: PathBuf) -> Result<Panel, DomainError> {
        let mut panel = Panel::new(PathBuf::new());
        self.change_dir(&mut panel, dir)?;
        Ok(panel)
    }

    pub fn change_dir(&self, panel: &mut Panel, dir: PathBuf) -> Result<(), DomainError> {
        let entries = self.fs.list_dir(&dir)?;
        panel.current_dir = dir;
        panel.selected = 0;
        panel.set_entries(entries);
        Ok(())
    }

    pub fn reload(&self, panel: &mut Panel) -> Result<(), DomainError> {
        let entries = self.fs.list_dir(&panel.current_dir)?;
        panel.set_entries(entries);
        Ok(())
    }

    /// Returns `true` when the selected entry was a directory and the panel moved into it.
    pub fn enter_selected(&self, panel: &mut Panel) -> Result<bool, DomainError> {
        let Some(entry) = panel.selected_entry() else {
            return Ok(false);
        };
        if !entry.is_dir() {
            return Ok(false);
        }
        let target = entry.path.clone();
        self.change_dir(panel, target)?;
        Ok(true)
    }

    /// Moves to the parent directory, selecting the directory we came from.
    pub fn go_parent(&self, panel: &mut Panel) -> Result<bool, DomainError> {
        let Some(parent) = panel.current_dir.parent().map(PathBuf::from) else {
            return Ok(false);
        };
        let previous = panel.current_dir.clone();
        self.change_dir(panel, parent)?;
        panel.selected = panel
            .entries
            .iter()
            .position(|entry| entry.path == previous)
            .unwrap_or(0);
        Ok(true)
    }
}
