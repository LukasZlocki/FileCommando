use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Block, Paragraph, Widget, Wrap};

use crate::domain::markdown::{
    inline_spans, list_item, HeadingLevel, InlineKind, InlineSpan, LineKind,
};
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
        let top = self.viewer.top;
        let visible =
            self.viewer.lines[top..]
                .iter()
                .enumerate()
                .take(rows)
                .map(|(offset, line)| match self.viewer.kinds.get(top + offset) {
                    Some(kind) => markdown_line(line, *kind, self.theme),
                    None => Line::from(line.as_str()),
                });
        Paragraph::new(Text::from_iter(visible))
            .block(block)
            .style(self.theme.panel)
            .wrap(Wrap { trim: false })
            .render(area, buf);
    }
}

fn markdown_line<'a>(line: &'a str, kind: LineKind, theme: &Theme) -> Line<'a> {
    match kind {
        LineKind::CodeFence | LineKind::CodeBody => Line::styled(line, theme.code),
        LineKind::Rule => Line::styled(line, theme.rule),
        LineKind::FrontMatter => Line::styled(line, theme.front_matter),
        _ => {
            let mut spans = Vec::new();
            let mut rest = line;
            if matches!(kind, LineKind::ListMarker | LineKind::TaskBox) {
                if let Some(item) = list_item(line) {
                    let (prefix, tail) = line.split_at(item.prefix_len);
                    spans.push(Span::styled(prefix, theme.list_marker));
                    rest = tail;
                }
            }
            for span in inline_spans(rest) {
                push_inline(&mut spans, span, kind, theme);
            }
            Line::from(spans).style(line_style(kind, theme))
        }
    }
}

fn line_style(kind: LineKind, theme: &Theme) -> Style {
    match kind {
        LineKind::Heading(HeadingLevel::One) => theme.heading_1,
        LineKind::Heading(HeadingLevel::Two) => theme.heading_2,
        LineKind::Heading(HeadingLevel::Three) => theme.heading_3,
        LineKind::Quote => theme.quote,
        _ => Style::default(),
    }
}

fn push_inline<'a>(spans: &mut Vec<Span<'a>>, span: InlineSpan<'a>, kind: LineKind, theme: &Theme) {
    let mut style = match span.kind {
        InlineKind::Text => Style::default(),
        InlineKind::Code => theme.code_inline,
        InlineKind::Link | InlineKind::Image => theme.link,
        InlineKind::LinkUrl => theme.link_url,
    };
    if span.emphasis.bold {
        style = style.bold();
    }
    if span.emphasis.italic {
        style = style.italic();
    }
    if span.emphasis.strike {
        style = style.crossed_out();
    }

    if kind == LineKind::TableRow && span.kind == InlineKind::Text {
        for (index, part) in span.text.split('|').enumerate() {
            if index > 0 {
                spans.push(Span::styled("|", theme.table_pipe));
            }
            if !part.is_empty() {
                spans.push(Span::styled(part, style));
            }
        }
    } else {
        spans.push(Span::styled(span.text, style));
    }
}
