use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, List, ListItem, ListState, StatefulWidget, Widget};

use crate::domain::entry::FileKind;
use crate::domain::panel::Panel;
use crate::ui::theme::Theme;

pub struct PanelWidget<'a> {
    panel: &'a Panel,
    focused: bool,
    theme: &'a Theme,
}

impl<'a> PanelWidget<'a> {
    pub fn new(panel: &'a Panel, focused: bool, theme: &'a Theme) -> Self {
        Self {
            panel,
            focused,
            theme,
        }
    }

    fn format_entry(&self, entry_name: &str, _is_dir: bool, kind: FileKind) -> String {
        match kind {
            FileKind::Directory => format!("📁 {}/", entry_name),
            FileKind::Symlink => format!("🔗 {}", entry_name),
            FileKind::File => format!("📄 {}", entry_name),
            FileKind::Other => format!("❓ {}", entry_name),
        }
    }
}

impl Widget for PanelWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let border = if self.focused {
            self.theme.active_border
        } else {
            self.theme.border
        };
        let block = Block::bordered()
            .title(format!(" {} ", self.panel.current_dir.display()))
            .border_style(border)
            .style(self.theme.panel);

        let mut items: Vec<ListItem> = Vec::with_capacity(self.panel.entries.len() + 1);
        if self.panel.has_parent_row() {
            items.push(ListItem::new(Line::from(Span::styled(
                "    ...",
                self.theme.directory,
            ))));
        }
        items.extend(self.panel.entries.iter().map(|entry| {
            let mark = if self.panel.marked.contains(&entry.path) {
                "[✓] "
            } else {
                "    "
            };
            let formatted = self.format_entry(&entry.name, entry.is_dir(), entry.kind);
            let style = if entry.is_dir() {
                self.theme.directory
            } else {
                self.theme.file
            };
            ListItem::new(Line::from(Span::styled(
                format!("{}{}", mark, formatted),
                style,
            )))
        }));

        let list = List::new(items)
            .block(block)
            .style(self.theme.panel)
            .highlight_style(self.theme.selected);
        let mut state = ListState::default().with_selected(Some(self.panel.selected()));
        StatefulWidget::render(list, area, buf, &mut state);
    }
}
