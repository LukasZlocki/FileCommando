use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Text};
use ratatui::widgets::{Block, Paragraph, Widget, Wrap};

use crate::domain::viewer::Viewer;
use crate::ui::theme::Theme;

pub struct ViewerWidget<'a> {
    viewer: &'a Viewer,
    focused: bool,
    theme: &'a Theme,
}

impl<'a> ViewerWidget<'a> {
    pub fn new(viewer: &'a Viewer, focused: bool, theme: &'a Theme) -> Self {
        Self {
            viewer,
            focused,
            theme,
        }
    }
}

impl Widget for ViewerWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let border = if self.focused {
            self.theme.active_border
        } else {
            self.theme.border
        };
        let mut title = format!(" {} ", self.viewer.path.display());
        if self.viewer.truncated {
            title.push_str("(truncated) ");
        }
        let block = Block::bordered()
            .title(title)
            .border_style(border)
            .style(self.theme.panel);

        // Each logical line takes at least one row, so this many lines always fills the pane.
        let rows = area.height.saturating_sub(2) as usize;
        let visible = self.viewer.lines[self.viewer.top..]
            .iter()
            .take(rows)
            .map(|line| Line::from(line.as_str()));
        Paragraph::new(Text::from_iter(visible))
            .block(block)
            .style(self.theme.panel)
            .wrap(Wrap { trim: false })
            .render(area, buf);
    }
}
