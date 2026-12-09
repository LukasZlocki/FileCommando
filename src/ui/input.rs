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
    NewFolder,
    CloseViewer,
    Confirm,
    Cancel,
    TypeAhead(char),
}

/// Keys handled while the new-folder prompt is open. Printable characters are text, not commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptKey {
    Char(char),
    Backspace,
    Submit,
    Cancel,
}

pub fn map_prompt_key(key: KeyEvent) -> Option<PromptKey> {
    match key.code {
        KeyCode::Enter => Some(PromptKey::Submit),
        KeyCode::Esc => Some(PromptKey::Cancel),
        KeyCode::Backspace => Some(PromptKey::Backspace),
        KeyCode::Char(c) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
            Some(PromptKey::Char(c))
        }
        _ => None,
    }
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
        KeyCode::F(10) => Action::Quit,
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
        KeyCode::F(7) => Action::NewFolder,
        KeyCode::Esc => Action::CloseViewer,
        KeyCode::Char(c) if !key.modifiers.contains(KeyModifiers::CONTROL) => Action::TypeAhead(c),
        _ => return None,
    };
    Some(action)
}
