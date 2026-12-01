use std::io;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::Duration;

use ratatui::crossterm::event::{self, Event, KeyEventKind};
use ratatui::{DefaultTerminal, Frame};

use crate::domain::error::DomainError;
use crate::domain::operation::{FileOperation, TransferKind};
use crate::domain::panel::Panel;
use crate::domain::ports::FileSystem;
use crate::domain::settings::Settings;
use crate::service::job_service::{JobProgress, JobReport};
use crate::service::navigation_service::NavigationService;
use crate::service::transfer_service::TransferService;
use crate::ui::input::{self, Action};
use crate::ui::layout;
use crate::ui::theme::Theme;
use crate::ui::widgets::dialog::ConfirmDialog;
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

/// A move waiting for the user to confirm in the dialog.
struct PendingTransfer {
    kind: TransferKind,
    source_side: Side,
    operations: Vec<FileOperation>,
    message: String,
}

/// A batch running on a worker thread.
struct ActiveTransfer {
    kind: TransferKind,
    source_side: Side,
    operations: Vec<FileOperation>,
    events: Receiver<TransferEvent>,
}

enum TransferEvent {
    Progress(JobProgress),
    Finished(JobReport),
}

pub struct App<F: FileSystem> {
    navigation: NavigationService<F>,
    transfers: TransferService<F>,
    pub settings: Settings,
    pub left: Panel,
    pub right: Panel,
    pub active: Side,
    pub status: String,
    pub running: bool,
    pending: Option<PendingTransfer>,
    transfer: Option<ActiveTransfer>,
    theme: Theme,
}

impl<F: FileSystem + Clone + Send + 'static> App<F> {
    pub fn new(
        navigation: NavigationService<F>,
        settings: Settings,
        start_dir: PathBuf,
    ) -> Result<Self, DomainError> {
        let left = navigation.open(start_dir.clone())?;
        let right = navigation.open(start_dir)?;
        let transfers = TransferService::new(navigation.filesystem().clone());
        Ok(Self {
            navigation,
            transfers,
            settings,
            left,
            right,
            active: Side::Left,
            status: String::new(),
            running: true,
            pending: None,
            transfer: None,
            theme: Theme::default(),
        })
    }

    pub fn handle(&mut self, action: Action) {
        if self.pending.is_some() && !matches!(action, Action::Confirm | Action::Cancel) {
            return;
        }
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
                let panel = active_panel(self.active, &mut self.left, &mut self.right);
                panel.toggle_mark();
                panel.move_selection(1);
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
            Action::Rename | Action::Delete => {
                self.status = format!("{action:?} is not wired up yet");
                Ok(())
            }
            Action::Copy => {
                self.request_transfer(TransferKind::Copy);
                Ok(())
            }
            Action::Move => {
                self.request_transfer(TransferKind::Move);
                Ok(())
            }
            Action::Confirm => {
                if let Some(pending) = self.pending.take() {
                    self.spawn_transfer(pending.kind, pending.source_side, pending.operations);
                }
                Ok(())
            }
            Action::Cancel => {
                if let Some(pending) = self.pending.take() {
                    self.status = format!("{:?} cancelled", pending.kind);
                }
                Ok(())
            }
        };
        if let Err(error) = result {
            self.status = error.to_string();
        }
    }

    pub fn is_transferring(&self) -> bool {
        self.transfer.is_some()
    }

    /// Applies progress and completion messages from the worker thread. Call regularly from the event loop.
    pub fn poll_transfer(&mut self) {
        let Some(active) = self.transfer.take() else {
            return;
        };
        loop {
            match active.events.try_recv() {
                Ok(TransferEvent::Progress(progress)) => {
                    self.status = format!(
                        "{} {}/{}...",
                        progressing_label(active.kind),
                        progress.completed,
                        progress.total
                    );
                }
                Ok(TransferEvent::Finished(report)) => {
                    self.finish_transfer(&active, report);
                    return;
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.status = format!("{} stopped unexpectedly", past_label(active.kind));
                    return;
                }
            }
        }
        self.transfer = Some(active);
    }

    fn request_transfer(&mut self, kind: TransferKind) {
        let verb = format!("{kind:?}").to_lowercase();
        if self.transfer.is_some() {
            self.status = "A transfer is already running".into();
            return;
        }
        let sources = self.transfer_sources();
        if sources.is_empty() {
            self.status = format!("Nothing to {verb}");
            return;
        }
        let source_side = self.active;
        let destination = self.panel(source_side.other()).current_dir.clone();
        let operations = TransferService::<F>::plan(&sources, &destination, kind);
        if operations.is_empty() {
            self.status = format!("Nothing to {verb}");
            return;
        }
        match kind {
            TransferKind::Copy => self.spawn_transfer(kind, source_side, operations),
            TransferKind::Move => {
                let replaced = self.transfers.count_existing(&operations);
                let message = move_prompt(operations.len(), replaced, &destination);
                self.pending = Some(PendingTransfer {
                    kind,
                    source_side,
                    operations,
                    message,
                });
            }
        }
    }

    fn spawn_transfer(
        &mut self,
        kind: TransferKind,
        source_side: Side,
        operations: Vec<FileOperation>,
    ) {
        let total = operations.len();
        let (sender, events) = mpsc::channel();
        let progress_sender = sender.clone();
        let transfers = self.transfers.clone();
        let worker_operations = operations.clone();
        thread::spawn(move || {
            let report = transfers.run(&worker_operations, |progress| {
                let _ = progress_sender.send(TransferEvent::Progress(progress));
            });
            let _ = sender.send(TransferEvent::Finished(report));
        });
        self.status = format!("{} 0/{total}...", progressing_label(kind));
        self.transfer = Some(ActiveTransfer {
            kind,
            source_side,
            operations,
            events,
        });
    }

    fn finish_transfer(&mut self, active: &ActiveTransfer, report: JobReport) {
        let failed: Vec<usize> = report.failures.iter().map(|(index, _)| *index).collect();
        let source_panel = match active.source_side {
            Side::Left => &mut self.left,
            Side::Right => &mut self.right,
        };
        for (index, operation) in active.operations.iter().enumerate() {
            if let (false, Some(source)) = (failed.contains(&index), operation.source()) {
                source_panel.marked.remove(source);
            }
        }

        let succeeded = active.operations.len() - failed.len();
        let mut message = format!("{} {}", past_label(active.kind), items(succeeded));
        if let Some((_, error)) = report.failures.first() {
            message = format!(
                "{} {}, {} failed: {error}",
                past_label(active.kind),
                items(succeeded),
                failed.len()
            );
        }
        let reloaded = self
            .navigation
            .reload(&mut self.left)
            .and_then(|_| self.navigation.reload(&mut self.right));
        self.status = match reloaded {
            Ok(()) => message,
            Err(error) => format!("{message}; reload failed: {error}"),
        };
    }

    fn panel(&self, side: Side) -> &Panel {
        match side {
            Side::Left => &self.left,
            Side::Right => &self.right,
        }
    }

    /// Marked items in the active panel, or the item under the cursor when nothing is marked.
    fn transfer_sources(&self) -> Vec<PathBuf> {
        let panel = self.panel(self.active);
        if panel.marked.is_empty() {
            return panel
                .selected_entry()
                .map(|entry| vec![entry.path.clone()])
                .unwrap_or_default();
        }
        panel.marked.iter().cloned().collect()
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
            StatusBar::new(
                &self.status,
                &self.left,
                &self.right,
                self.active,
                &self.theme,
            ),
            areas.status,
        );
        frame.render_widget(MenuBar::new(&self.theme), areas.menu);
        if let Some(pending) = &self.pending {
            let title = format!("{:?}", pending.kind);
            frame.render_widget(
                ConfirmDialog::new(&title, &pending.message, &self.theme),
                frame.area(),
            );
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while self.running {
            terminal.draw(|frame| self.draw(frame))?;
            self.poll_transfer();
            let timeout = if self.is_transferring() {
                Duration::from_millis(50)
            } else {
                Duration::from_millis(250)
            };
            if event::poll(timeout)? {
                if let Event::Key(key) = event::read()? {
                    if key.kind == KeyEventKind::Press {
                        let action = if self.pending.is_some() {
                            input::map_dialog_key(key)
                        } else {
                            input::map_key(key)
                        };
                        if let Some(action) = action {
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

fn progressing_label(kind: TransferKind) -> &'static str {
    match kind {
        TransferKind::Copy => "Copying",
        TransferKind::Move => "Moving",
    }
}

fn past_label(kind: TransferKind) -> &'static str {
    match kind {
        TransferKind::Copy => "Copied",
        TransferKind::Move => "Moved",
    }
}

fn items(count: usize) -> String {
    if count == 1 {
        "1 item".into()
    } else {
        format!("{count} items")
    }
}

fn move_prompt(count: usize, replaced: usize, destination: &std::path::Path) -> String {
    let mut message = format!("Move {} to {}?", items(count), destination.display());
    if replaced > 0 {
        message.push_str(&format!(" {replaced} existing items will be replaced."));
    }
    message.push_str("\nEnter/Y: confirm   Esc/N: cancel");
    message
}
