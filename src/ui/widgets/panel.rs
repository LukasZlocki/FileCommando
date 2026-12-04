use std::time::{SystemTime, UNIX_EPOCH};

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, List, ListItem, ListState, StatefulWidget, Widget};
use time::OffsetDateTime;
use unicode_truncate::UnicodeTruncateStr;

use crate::domain::entry::FileKind;
use crate::domain::panel::Panel;
use crate::domain::settings::Settings;
use crate::ui::theme::Theme;

const MIN_NAME_WIDTH: usize = 12;
const SIZE_WIDTH: usize = 8;
const DATE_WIDTH: usize = 10;

pub struct PanelWidget<'a> {
    panel: &'a Panel,
    focused: bool,
    theme: &'a Theme,
    settings: &'a Settings,
}

impl<'a> PanelWidget<'a> {
    pub fn new(panel: &'a Panel, focused: bool, theme: &'a Theme, settings: &'a Settings) -> Self {
        Self {
            panel,
            focused,
            theme,
            settings,
        }
    }

    fn format_entry(&self, entry_name: &str, kind: FileKind) -> String {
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

        let width = usize::from(area.width.saturating_sub(2));
        let mut show_size = self.settings.show_size;
        let mut show_date = self.settings.show_created_date;
        let columns_width = |size: bool, date: bool| {
            usize::from(size) * (SIZE_WIDTH + 1) + usize::from(date) * (DATE_WIDTH + 1)
        };
        if width < MIN_NAME_WIDTH + columns_width(show_size, show_date) {
            show_size = false;
        }
        if width < MIN_NAME_WIDTH + columns_width(show_size, show_date) {
            show_date = false;
        }
        let name_width = width.saturating_sub(columns_width(show_size, show_date));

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
            let formatted = self.format_entry(&entry.name, entry.kind);
            let name = format!("{mark}{formatted}");
            let (name, name_cells) = name.unicode_truncate(name_width);
            let mut row = format!("{name}{}", " ".repeat(name_width - name_cells));
            if show_size {
                let size = match entry.kind {
                    FileKind::File => format_size(entry.size),
                    FileKind::Directory => "<DIR>".to_string(),
                    FileKind::Symlink | FileKind::Other => "-".to_string(),
                };
                row.push_str(&format!(" {size:>SIZE_WIDTH$}"));
            }
            if show_date {
                let date = entry.created.and_then(format_date).unwrap_or_default();
                row.push_str(&format!(" {date:DATE_WIDTH$}"));
            }
            let style = if entry.is_dir() {
                self.theme.directory
            } else {
                self.theme.file
            };
            ListItem::new(Line::from(Span::styled(row, style)))
        }));

        let list = List::new(items)
            .block(block)
            .style(self.theme.panel)
            .highlight_style(self.theme.selected);
        let mut state = ListState::default().with_selected(Some(self.panel.selected()));
        StatefulWidget::render(list, area, buf, &mut state);
    }
}

fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 7] = ["B", "KB", "MB", "GB", "TB", "PB", "EB"];
    if bytes < 1_000 {
        return format!("{bytes} B");
    }

    let bytes = u128::from(bytes);
    let mut unit = 1;
    let mut divisor = 1_000_u128;
    while unit < UNITS.len() - 1 && (bytes * 10 + divisor / 2) / divisor >= 10_000 {
        divisor *= 1_000;
        unit += 1;
    }
    let tenths = (bytes * 10 + divisor / 2) / divisor;
    if tenths % 10 == 0 {
        format!("{} {}", tenths / 10, UNITS[unit])
    } else {
        format!("{}.{} {}", tenths / 10, tenths % 10, UNITS[unit])
    }
}

fn format_date(time: SystemTime) -> Option<String> {
    let nanos = match time.duration_since(UNIX_EPOCH) {
        Ok(duration) => i128::try_from(duration.as_nanos()).ok()?,
        Err(error) => -i128::try_from(error.duration().as_nanos()).ok()?,
    };
    let date = OffsetDateTime::from_unix_timestamp_nanos(nanos).ok()?;
    let year = date.year();
    if !(0..=9999).contains(&year) {
        return None;
    }
    Some(format!(
        "{:02}.{:02}.{year:04}",
        date.day(),
        u8::from(date.month())
    ))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::Duration;

    use super::*;
    use crate::domain::entry::{FileEntry, Permissions};

    fn entry(name: &str, kind: FileKind, created: Option<SystemTime>) -> FileEntry {
        FileEntry {
            name: name.into(),
            path: PathBuf::from("/test").join(name),
            kind,
            size: 4_200,
            created,
            permissions: Permissions::default(),
        }
    }

    fn render(panel: &Panel, settings: &Settings, width: u16) -> Buffer {
        let area = Rect::new(0, 0, width, 8);
        let mut buffer = Buffer::empty(area);
        PanelWidget::new(panel, true, &Theme::default(), settings).render(area, &mut buffer);
        buffer
    }

    fn row(buffer: &Buffer, y: u16) -> String {
        (1..buffer.area.width - 1)
            .map(|x| buffer[(x, y)].symbol())
            .collect()
    }

    #[test]
    fn size_formatting_handles_rounding_and_boundaries() {
        for (bytes, expected) in [
            (0, "0 B"),
            (999, "999 B"),
            (1_000, "1 KB"),
            (4_200, "4.2 KB"),
            (999_949, "999.9 KB"),
            (999_950, "1 MB"),
            (5_000_000, "5 MB"),
            (6_000_000_000, "6 GB"),
            (u64::MAX, "18.4 EB"),
        ] {
            assert_eq!(format_size(bytes), expected);
        }
    }

    #[test]
    fn date_formatting_uses_utc_and_supports_pre_epoch_times() {
        assert_eq!(format_date(UNIX_EPOCH).as_deref(), Some("01.01.1970"));
        assert_eq!(
            format_date(UNIX_EPOCH + Duration::from_secs(1_709_164_800)).as_deref(),
            Some("29.02.2024")
        );
        assert_eq!(
            format_date(UNIX_EPOCH - Duration::from_nanos(1)).as_deref(),
            Some("31.12.1969")
        );
        if let Some(future) = UNIX_EPOCH.checked_add(Duration::from_secs(253_402_300_800)) {
            assert_eq!(format_date(future), None);
        }
    }

    #[test]
    fn columns_are_independently_configurable() {
        let mut panel = Panel::new("/test".into());
        panel.set_entries(vec![entry("file.txt", FileKind::File, Some(UNIX_EPOCH))]);
        for (show_date, show_size) in [(true, true), (true, false), (false, true), (false, false)] {
            let settings = Settings {
                show_created_date: show_date,
                show_size,
                ..Settings::default()
            };
            let buffer = render(&panel, &settings, 50);
            let text = row(&buffer, 2);
            assert!(text.contains("file.txt"));
            assert_eq!(text.contains("4.2 KB"), show_size, "{text}");
            assert_eq!(text.contains("01.01.1970"), show_date, "{text}");
            assert!(row(&buffer, 1).contains("..."));
        }
    }

    #[test]
    fn non_file_sizes_and_missing_dates_are_distinguished() {
        let mut panel = Panel::new("/test".into());
        panel.set_entries(vec![
            entry("dir", FileKind::Directory, None),
            entry("link", FileKind::Symlink, None),
            entry("other", FileKind::Other, None),
        ]);
        let buffer = render(&panel, &Settings::default(), 50);
        assert!(row(&buffer, 2).contains("<DIR>"));
        assert!(row(&buffer, 3).contains("       -"));
        assert!(row(&buffer, 4).contains("       -"));
        for y in 2..=4 {
            assert!(row(&buffer, y).ends_with("           "));
        }
    }

    #[test]
    fn narrow_panels_drop_size_then_date_and_clip_unicode_names() {
        let mut panel = Panel::new("/test".into());
        panel.set_entries(vec![entry(
            "界界界界界界界界界界.txt",
            FileKind::File,
            Some(UNIX_EPOCH),
        )]);
        let settings = Settings::default();
        let wide_buffer = render(&panel, &settings, 34);
        let wide = row(&wide_buffer, 2);
        assert!(wide.contains("4.2 KB"));
        assert!(wide.contains("01.01.1970"));
        assert_eq!(wide_buffer[(23, 2)].symbol(), "0");
        assert_eq!(wide_buffer[(32, 2)].symbol(), "0");
        assert_eq!(wide_buffer[(33, 2)].symbol(), "│");
        let date_only = row(&render(&panel, &settings, 25), 2);
        assert!(!date_only.contains("4.2 KB"));
        assert!(date_only.contains("01.01.1970"));
        let name_only = row(&render(&panel, &settings, 24), 2);
        assert!(!name_only.contains("4.2 KB"));
        assert!(!name_only.contains("01.01.1970"));
        for width in 0..=34 {
            render(&panel, &settings, width);
        }
    }

    #[test]
    fn selection_and_mark_style_are_preserved() {
        let mut panel = Panel::new("/test".into());
        panel.set_entries(vec![entry("file", FileKind::File, None)]);
        panel.select_entry(0);
        panel.toggle_mark();
        let buffer = render(&panel, &Settings::default(), 50);
        assert!(row(&buffer, 2).contains("[✓]"));
        assert_eq!(buffer[(1, 2)].bg, Theme::default().selected.bg.unwrap());
    }
}
