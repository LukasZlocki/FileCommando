use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};

use crate::domain::panel::Panel;
use crate::ui::app::Side;
use crate::ui::theme::Theme;

pub struct StatusBar<'a> {
    message: &'a str,
    left_panel: &'a Panel,
    right_panel: &'a Panel,
    active_side: Side,
    theme: &'a Theme,
}

impl<'a> StatusBar<'a> {
    pub fn new(
        message: &'a str,
        left_panel: &'a Panel,
        right_panel: &'a Panel,
        active_side: Side,
        theme: &'a Theme,
    ) -> Self {
        Self {
            message,
            left_panel,
            right_panel,
            active_side,
            theme,
        }
    }
}

impl Widget for StatusBar<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let left_count = self.left_panel.entries.len();
        let right_count = self.right_panel.entries.len();
        let left_sel = self.left_panel.selected_position();
        let right_sel = self.right_panel.selected_position();

        let active_indicator = match self.active_side {
            Side::Left => "LEFT",
            Side::Right => "RIGHT",
        };

        let active_panel = match self.active_side {
            Side::Left => self.left_panel,
            Side::Right => self.right_panel,
        };
        let detail = if active_panel.search().is_empty() {
            self.message.to_string()
        } else {
            format!("Find: {}", active_panel.search())
        };

        let status_text = if detail.is_empty() {
            format!(
                "{}  L: {}/{} | R: {}/{}",
                active_indicator, left_sel, left_count, right_sel, right_count
            )
        } else {
            format!(
                "{}  {}  (L: {}/{} | R: {}/{})",
                active_indicator, detail, left_sel, left_count, right_sel, right_count
            )
        };

        Paragraph::new(Line::from(Span::styled(status_text, self.theme.status))).render(area, buf);
    }
}
