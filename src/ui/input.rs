use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Quit,
    Up,
    Down,
    PageUp,
    PageDown,
    Enter,
    Parent,
    SwitchPanel,
    ToggleMark,
    Refresh,
    Rename,
    Copy,
    Move,
    Delete,
    Confirm,
    Cancel,
}

/// Keys handled while a confirmation dialog is open. Every other key is ignored.
pub fn map_dialog_key(key: KeyEvent) -> Option<Action> {
    match key.code {
        KeyCode::Enter | KeyCode::Char('y' | 'Y') => Some(Action::Confirm),
        KeyCode::Esc | KeyCode::Char('n' | 'N') => Some(Action::Cancel),
        _ => None,
    }
}

pub fn map_key(key: KeyEvent) -> Option<Action> {
    let action = match key.code {
        KeyCode::Char('r') if key.modifiers.contains(KeyModifiers::CONTROL) => Action::Refresh,
        KeyCode::Char('q') | KeyCode::F(10) => Action::Quit,
        KeyCode::Up => Action::Up,
        KeyCode::Down => Action::Down,
        KeyCode::PageUp => Action::PageUp,
        KeyCode::PageDown => Action::PageDown,
        KeyCode::Left | KeyCode::Right => Action::SwitchPanel,
        KeyCode::Enter => Action::Enter,
        KeyCode::Backspace => Action::Parent,
        KeyCode::Tab => Action::SwitchPanel,
        KeyCode::Insert => Action::ToggleMark,
        KeyCode::F(2) => Action::Rename,
        KeyCode::F(5) => Action::Copy,
        KeyCode::F(6) => Action::Move,
        KeyCode::F(8) => Action::Delete,
        _ => return None,
    };
    Some(action)
}
