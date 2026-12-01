use ratatui::layout::{Constraint, Layout, Rect};

pub struct DualPaneLayout {
    pub left: Rect,
    pub right: Rect,
    pub status: Rect,
    pub menu: Rect,
}

pub fn split(area: Rect) -> DualPaneLayout {
    let rows = Layout::vertical([
        Constraint::Min(3),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .split(area);
    let columns =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).split(rows[0]);
    DualPaneLayout {
        left: columns[0],
        right: columns[1],
        status: rows[1],
        menu: rows[2],
    }
}

pub fn centered(area: Rect, width: u16, height: u16) -> Rect {
    let width = width.min(area.width);
    let height = height.min(area.height);
    Rect {
        x: area.x + (area.width - width) / 2,
        y: area.y + (area.height - height) / 2,
        width,
        height,
    }
}
