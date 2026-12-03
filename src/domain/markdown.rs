/// Heading depth for ATX headings (`#`, `##`, `###`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeadingLevel {
    One,
    Two,
    Three,
}

/// Role of one logical line in a Markdown document.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineKind {
    Heading(HeadingLevel),
    CodeFence,
    CodeBody,
    Quote,
    ListMarker,
    TaskBox,
    Rule,
    TableRow,
    FrontMatter,
    Plain,
}

/// Returns one kind per line, in the same order as `lines`.
pub fn classify_lines(lines: &[String]) -> Vec<LineKind> {
    let front_matter_end = front_matter_end(lines);
    let mut kinds = Vec::with_capacity(lines.len());
    let mut open_fence: Option<(char, usize)> = None;

    for (index, line) in lines.iter().enumerate() {
        if front_matter_end.is_some_and(|end| index <= end) {
            kinds.push(LineKind::FrontMatter);
            continue;
        }
        if let Some((marker, length)) = open_fence {
            if closes_fence(line, marker, length) {
                open_fence = None;
                kinds.push(LineKind::CodeFence);
            } else {
                kinds.push(LineKind::CodeBody);
            }
            continue;
        }
        if let Some((marker, length)) = opens_fence(line) {
            open_fence = Some((marker, length));
            kinds.push(LineKind::CodeFence);
            continue;
        }
        kinds.push(classify_line(line));
    }
    kinds
}

/// Returns the byte length of the list marker and checkbox that start a list item.
pub fn list_item(line: &str) -> Option<ListItem> {
    let indent = leading_spaces(line);
    let rest = &line[indent..];
    let marker_len = unordered_marker(rest).or_else(|| ordered_marker(rest))?;
    let mut prefix = indent + marker_len;
    let after_marker = &line[prefix..];
    if after_marker.is_empty() {
        return Some(ListItem {
            prefix_len: prefix,
            task: false,
        });
    }
    if !after_marker.starts_with(' ') {
        return None;
    }
    prefix += 1;

    let after_space = &line[prefix..];
    let checkbox = matches!(after_space.get(..3), Some("[ ]" | "[x]" | "[X]"))
        && (after_space.len() == 3 || after_space.as_bytes()[3] == b' ');
    if checkbox {
        prefix += if after_space.len() == 3 { 3 } else { 4 };
        return Some(ListItem {
            prefix_len: prefix,
            task: true,
        });
    }
    Some(ListItem {
        prefix_len: prefix,
        task: false,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListItem {
    pub prefix_len: usize,
    pub task: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Emphasis {
    pub bold: bool,
    pub italic: bool,
    pub strike: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InlineKind {
    Text,
    Code,
    Link,
    LinkUrl,
    Image,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InlineSpan<'a> {
    pub text: &'a str,
    pub kind: InlineKind,
    pub emphasis: Emphasis,
}

/// Splits one line into styled inline pieces. Unclosed markers stay as plain text.
pub fn inline_spans(line: &str) -> Vec<InlineSpan<'_>> {
    parse_inline(line, Emphasis::default())
}

fn classify_line(line: &str) -> LineKind {
    if let Some(level) = heading_level(line) {
        return LineKind::Heading(level);
    }
    if is_rule(line) {
        return LineKind::Rule;
    }
    if let Some(item) = list_item(line) {
        return if item.task {
            LineKind::TaskBox
        } else {
            LineKind::ListMarker
        };
    }
    let trimmed = line.trim_start();
    if trimmed.starts_with('>') {
        return LineKind::Quote;
    }
    if trimmed.starts_with('|') {
        return LineKind::TableRow;
    }
    LineKind::Plain
}

fn leading_spaces(line: &str) -> usize {
    line.len() - line.trim_start_matches(' ').len()
}

fn heading_level(line: &str) -> Option<HeadingLevel> {
    let indent = leading_spaces(line);
    if indent > 3 {
        return None;
    }
    let rest = &line[indent..];
    let hashes = rest.bytes().take_while(|b| *b == b'#').count();
    if !(1..=3).contains(&hashes) {
        return None;
    }
    let after = &rest[hashes..];
    if !(after.is_empty() || after.starts_with(' ')) {
        return None;
    }
    Some(match hashes {
        1 => HeadingLevel::One,
        2 => HeadingLevel::Two,
        _ => HeadingLevel::Three,
    })
}

fn is_rule(line: &str) -> bool {
    if leading_spaces(line) > 3 {
        return false;
    }
    let marks: Vec<char> = line.chars().filter(|c| !c.is_whitespace()).collect();
    marks.len() >= 3
        && (marks.iter().all(|c| *c == '-')
            || marks.iter().all(|c| *c == '*')
            || marks.iter().all(|c| *c == '_'))
}

fn unordered_marker(rest: &str) -> Option<usize> {
    let first = rest.chars().next()?;
    (matches!(first, '-' | '*' | '+')).then_some(1)
}

fn ordered_marker(rest: &str) -> Option<usize> {
    let digits = rest.bytes().take_while(|b| b.is_ascii_digit()).count();
    let delimiter = *rest.as_bytes().get(digits)?;
    ((1..=9).contains(&digits) && matches!(delimiter, b'.' | b')')).then_some(digits + 1)
}

/// Returns the fence marker and its run length if the line opens a code fence.
fn opens_fence(line: &str) -> Option<(char, usize)> {
    let (marker, length, rest) = fence_run(line)?;
    (marker != '`' || !rest.contains('`')).then_some((marker, length))
}

fn closes_fence(line: &str, marker: char, length: usize) -> bool {
    fence_run(line).is_some_and(|(found, run, rest)| {
        found == marker && run >= length && rest.trim().is_empty()
    })
}

fn fence_run(line: &str) -> Option<(char, usize, &str)> {
    let indent = leading_spaces(line);
    if indent > 3 {
        return None;
    }
    let rest = &line[indent..];
    let marker = rest.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let length = rest.chars().take_while(|c| *c == marker).count();
    (length >= 3).then(|| (marker, length, &rest[length..]))
}

/// Index of the closing `---` when the file starts with a front matter block.
fn front_matter_end(lines: &[String]) -> Option<usize> {
    if lines.first()?.trim_end() != "---" {
        return None;
    }
    lines
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, line)| line.trim_end() == "---")
        .map(|(index, _)| index)
}

fn parse_inline(text: &str, base: Emphasis) -> Vec<InlineSpan<'_>> {
    let bytes = text.as_bytes();
    let mut spans = Vec::new();
    let mut plain_start = 0;
    let mut i = 0;

    while i < bytes.len() {
        let construct = match bytes[i] {
            b'\\' if bytes.get(i + 1).is_some_and(|b| b.is_ascii_punctuation()) => {
                i += 2;
                continue;
            }
            b'`' => code_span(text, i),
            b'!' if bytes.get(i + 1) == Some(&b'[') => image(text, i),
            b'[' => link(text, i, base),
            b'*' | b'_' | b'~' => emphasis(text, i, base),
            _ => None,
        };
        match construct {
            Some((end, mut found)) => {
                if plain_start < i {
                    spans.push(plain(&text[plain_start..i], base));
                }
                spans.append(&mut found);
                i = end;
                plain_start = end;
            }
            None => i += 1,
        }
    }
    if plain_start < text.len() {
        spans.push(plain(&text[plain_start..], base));
    }
    spans
}

fn plain(text: &str, emphasis: Emphasis) -> InlineSpan<'_> {
    InlineSpan {
        text,
        kind: InlineKind::Text,
        emphasis,
    }
}

fn run_len(bytes: &[u8], start: usize, marker: u8) -> usize {
    bytes[start..].iter().take_while(|b| **b == marker).count()
}

fn code_span(text: &str, start: usize) -> Option<(usize, Vec<InlineSpan<'_>>)> {
    let bytes = text.as_bytes();
    let width = run_len(bytes, start, b'`');
    let content_start = start + width;
    let mut j = content_start;
    while j < bytes.len() {
        if bytes[j] == b'`' {
            let run = run_len(bytes, j, b'`');
            if run == width {
                let span = InlineSpan {
                    text: &text[content_start..j],
                    kind: InlineKind::Code,
                    emphasis: Emphasis::default(),
                };
                return Some((j + run, vec![span]));
            }
            j += run;
        } else {
            j += 1;
        }
    }
    None
}

/// Returns the exclusive end of `[text](url)` starting at `open`, and the index of `]`.
fn link_end(text: &str, open: usize) -> Option<(usize, usize)> {
    let bytes = text.as_bytes();
    let close = open + text[open..].find(']')?;
    if bytes.get(close + 1) != Some(&b'(') {
        return None;
    }
    let paren = close + 1 + text[close + 1..].find(')')?;
    Some((close, paren + 1))
}

fn link(text: &str, open: usize, base: Emphasis) -> Option<(usize, Vec<InlineSpan<'_>>)> {
    let (close, end) = link_end(text, open)?;
    let label = InlineSpan {
        text: &text[open..=close],
        kind: InlineKind::Link,
        emphasis: base,
    };
    let url = InlineSpan {
        text: &text[close + 1..end],
        kind: InlineKind::LinkUrl,
        emphasis: base,
    };
    Some((end, vec![label, url]))
}

fn image(text: &str, start: usize) -> Option<(usize, Vec<InlineSpan<'_>>)> {
    let (_, end) = link_end(text, start + 1)?;
    let span = InlineSpan {
        text: &text[start..end],
        kind: InlineKind::Image,
        emphasis: Emphasis::default(),
    };
    Some((end, vec![span]))
}

fn emphasis(text: &str, start: usize, base: Emphasis) -> Option<(usize, Vec<InlineSpan<'_>>)> {
    let bytes = text.as_bytes();
    let marker = bytes[start];
    let width = run_len(bytes, start, marker);
    let added = match (marker, width) {
        (b'~', 2) => Emphasis {
            strike: true,
            ..Emphasis::default()
        },
        (b'*' | b'_', 1) => Emphasis {
            italic: true,
            ..Emphasis::default()
        },
        (b'*' | b'_', 2) => Emphasis {
            bold: true,
            ..Emphasis::default()
        },
        (b'*' | b'_', 3) => Emphasis {
            bold: true,
            italic: true,
            strike: false,
        },
        _ => return None,
    };

    let content_start = start + width;
    let after = text[content_start..].chars().next()?;
    if after.is_whitespace() || (marker == b'_' && !intraword_ok(text, start)) {
        return None;
    }

    let mut j = content_start + 1;
    while j < bytes.len() {
        if bytes[j] == marker {
            let run = run_len(bytes, j, marker);
            let before = text[..j].chars().next_back();
            let next = text[j + run..].chars().next();
            let closes_word = marker != b'_' || !next.is_some_and(char::is_alphanumeric);
            if run == width && before.is_some_and(|c| !c.is_whitespace()) && closes_word {
                let merged = Emphasis {
                    bold: base.bold || added.bold,
                    italic: base.italic || added.italic,
                    strike: base.strike || added.strike,
                };
                let inner = parse_inline(&text[content_start..j], merged);
                return Some((j + run, inner));
            }
            j += run;
        } else {
            j += 1;
        }
    }
    None
}

/// An underscore opener must not directly follow a letter or digit.
fn intraword_ok(text: &str, start: usize) -> bool {
    !text[..start]
        .chars()
        .next_back()
        .is_some_and(char::is_alphanumeric)
}
