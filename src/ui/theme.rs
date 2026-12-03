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
    pub heading_1: Style,
    pub heading_2: Style,
    pub heading_3: Style,
    pub code: Style,
    pub quote: Style,
    pub list_marker: Style,
    pub task_box: Style,
    pub rule: Style,
    pub front_matter: Style,
    pub table_pipe: Style,
    pub code_inline: Style,
    pub link: Style,
    pub link_url: Style,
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
            heading_1: Style::new().fg(Color::Blue).bold(),
            heading_2: Style::new().fg(Color::LightBlue).bold(),
            heading_3: Style::new().fg(Color::LightBlue),
            code: Style::new().fg(Color::Yellow),
            quote: Style::new().fg(Color::Green).dim(),
            list_marker: Style::new().fg(Color::Cyan),
            task_box: Style::new().fg(Color::Cyan),
            rule: Style::new().fg(Color::DarkGray),
            front_matter: Style::new().fg(Color::DarkGray),
            table_pipe: Style::new().fg(Color::DarkGray),
            code_inline: Style::new().fg(Color::Yellow),
            link: Style::new().fg(Color::Blue).underlined(),
            link_url: Style::new().fg(Color::DarkGray),
        }
    }
}
