use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::{Block, Clear, Paragraph, Widget, Wrap};

use crate::ui::layout::centered;
use crate::ui::theme::Theme;

pub struct ConfirmDialog<'a> {
    title: &'a str,
    message: &'a str,
    theme: &'a Theme,
}

impl<'a> ConfirmDialog<'a> {
    pub fn new(title: &'a str, message: &'a str, theme: &'a Theme) -> Self {
        Self {
            title,
            message,
            theme,
        }
    }
}

const DIALOG_WIDTH: u16 = 60;

impl Widget for ConfirmDialog<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let inner_width = DIALOG_WIDTH.saturating_sub(2).max(1) as usize;
        let text_rows: usize = self
            .message
            .split('\n')
            .map(|line| (line.chars().count().max(1) + inner_width - 1) / inner_width)
            .sum();
        let height = text_rows as u16 + 2;
        let rect = centered(area, DIALOG_WIDTH, height);
        Clear.render(rect, buf);
        let block = Block::bordered()
            .title(format!(" {} ", self.title))
            .border_style(self.theme.active_border)
            .style(self.theme.panel);
        Paragraph::new(self.message)
            .block(block)
            .wrap(Wrap { trim: true })
            .render(rect, buf);
    }
}
