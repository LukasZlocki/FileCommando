use ratatui::style::{Color, Style};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Theme {
    pub panel: Style,
    pub border: Style,
    pub active_border: Style,
    pub directory: Style,
    pub file: Style,
    pub selected: Style,
    pub status: Style,
    pub menu_key: Style,
    pub menu_label: Style,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            panel: Style::new().fg(Color::Gray).bg(Color::Black),
            border: Style::new().fg(Color::DarkGray).bg(Color::Black),
            active_border: Style::new().fg(Color::Green).bg(Color::Black).bold(),
            directory: Style::new().fg(Color::Cyan).bold(),
            file: Style::new().fg(Color::White),
            selected: Style::new().fg(Color::Black).bg(Color::Yellow),
            status: Style::new().fg(Color::Black).bg(Color::Cyan),
            menu_key: Style::new().fg(Color::White).bg(Color::Blue).bold(),
            menu_label: Style::new().fg(Color::White).bg(Color::Blue),
        }
    }
}
