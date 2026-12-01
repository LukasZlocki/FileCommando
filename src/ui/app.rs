use std::io;
use std::path::PathBuf;
use std::time::Duration;

use ratatui::crossterm::event::{self, Event, KeyEventKind};
use ratatui::{DefaultTerminal, Frame};

use crate::domain::error::DomainError;
use crate::domain::panel::Panel;
use crate::domain::ports::FileSystem;
use crate::domain::settings::Settings;
use crate::service::navigation_service::NavigationService;
use crate::ui::input::{self, Action};
use crate::ui::layout;
use crate::ui::theme::Theme;
use crate::ui::widgets::menu::MenuBar;
use crate::ui::widgets::panel::PanelWidget;
use crate::ui::widgets::status_bar::StatusBar;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

impl Side {
    fn other(self) -> Self {
        match self {
            Side::Left => Side::Right,
            Side::Right => Side::Left,
        }
    }
}

pub struct App<F: FileSystem> {
    navigation: NavigationService<F>,
    pub settings: Settings,
    pub left: Panel,
    pub right: Panel,
    pub active: Side,
    pub status: String,
    pub running: bool,
    theme: Theme,
}

impl<F: FileSystem> App<F> {
    pub fn new(
        navigation: NavigationService<F>,
        settings: Settings,
        start_dir: PathBuf,
    ) -> Result<Self, DomainError> {
        let left = navigation.open(start_dir.clone())?;
        let right = navigation.open(start_dir)?;
        Ok(Self {
            navigation,
            settings,
            left,
            right,
            active: Side::Left,
            status: String::new(),
            running: true,
            theme: Theme::default(),
        })
    }

    pub fn handle(&mut self, action: Action) {
        let result = match action {
            Action::Quit => {
                self.running = false;
                Ok(())
            }
            Action::SwitchPanel => {
                self.active = self.active.other();
                Ok(())
            }
            Action::Up => {
                active_panel(self.active, &mut self.left, &mut self.right).move_selection(-1);
                Ok(())
            }
            Action::Down => {
                active_panel(self.active, &mut self.left, &mut self.right).move_selection(1);
                Ok(())
            }
            Action::PageUp => {
                active_panel(self.active, &mut self.left, &mut self.right).page_up();
                Ok(())
            }
            Action::PageDown => {
                active_panel(self.active, &mut self.left, &mut self.right).page_down();
                Ok(())
            }
            Action::ToggleMark => {
                active_panel(self.active, &mut self.left, &mut self.right).toggle_mark();
                Ok(())
            }
            Action::Enter => {
                let panel = active_panel(self.active, &mut self.left, &mut self.right);
                self.navigation.enter_selected(panel).map(|_| ())
            }
            Action::Parent => {
                let panel = active_panel(self.active, &mut self.left, &mut self.right);
                self.navigation.go_parent(panel).map(|_| ())
            }
            Action::Refresh => {
                let panel = active_panel(self.active, &mut self.left, &mut self.right);
                self.navigation.reload(panel)
            }
            Action::Rename | Action::Copy | Action::Move | Action::Delete => {
                self.status = format!("{action:?} is not wired up yet");
                Ok(())
            }
        };
        if let Err(error) = result {
            self.status = error.to_string();
        }
    }

    pub fn draw(&self, frame: &mut Frame) {
        let areas = layout::split(frame.area());
        frame.render_widget(
            PanelWidget::new(&self.left, self.active == Side::Left, &self.theme),
            areas.left,
        );
        frame.render_widget(
            PanelWidget::new(&self.right, self.active == Side::Right, &self.theme),
            areas.right,
        );
        frame.render_widget(
            StatusBar::new(&self.status, &self.left, &self.right, self.active, &self.theme),
            areas.status,
        );
        frame.render_widget(MenuBar::new(&self.theme), areas.menu);
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while self.running {
            terminal.draw(|frame| self.draw(frame))?;
            if event::poll(Duration::from_millis(250))? {
                if let Event::Key(key) = event::read()? {
                    if key.kind == KeyEventKind::Press {
                        if let Some(action) = input::map_key(key) {
                            self.handle(action);
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

fn active_panel<'a>(side: Side, left: &'a mut Panel, right: &'a mut Panel) -> &'a mut Panel {
    match side {
        Side::Left => left,
        Side::Right => right,
    }
}
