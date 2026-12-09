use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};

use crate::ui::theme::Theme;

/// Function-key bar shown at the bottom of the screen, Norton Commander style.
pub const FUNCTION_KEYS: &[(&str, &str)] = &[
    ("F2", "Rename"),
    ("F5", "Copy"),
    ("F6", "Move"),
    ("F7", "New folder"),
    ("F8", "Delete"),
    ("F10", "Quit"),
];

pub struct MenuBar<'a> {
    theme: &'a Theme,
}

impl<'a> MenuBar<'a> {
    pub fn new(theme: &'a Theme) -> Self {
        Self { theme }
    }
}

impl Widget for MenuBar<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let help_text = "↑↓ Nav | Tab/←→ Switch | Enter Open | ⌫ Parent | Ins Mark | Ctrl+R Refresh | F10 Quit";
        
        let spans: Vec<Span> = vec![
            Span::styled(help_text, self.theme.menu_label),
        ];
        
        Paragraph::new(Line::from(spans)).render(area, buf);
    }
}
