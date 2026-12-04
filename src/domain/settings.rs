use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub show_hidden: bool,
    pub confirm_delete: bool,
    pub show_created_date: bool,
    pub show_size: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            show_hidden: false,
            confirm_delete: true,
            show_created_date: true,
            show_size: true,
        }
    }
}
