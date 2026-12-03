use std::path::Path;

use file_commando::domain::markdown::{
    classify_lines, inline_spans, HeadingLevel, InlineKind, LineKind,
};
use file_commando::domain::ports::FileHead;
use file_commando::domain::viewer::Viewer;

fn kinds(text: &str) -> Vec<LineKind> {
    let lines: Vec<String> = text.lines().map(str::to_string).collect();
    classify_lines(&lines)
}

fn kind_of(line: &str) -> LineKind {
    kinds(line)[0]
}

#[test]
fn atx_headings_are_classified_by_level() {
    assert_eq!(kind_of("# Title"), LineKind::Heading(HeadingLevel::One));
    assert_eq!(kind_of("## Title"), LineKind::Heading(HeadingLevel::Two));
    assert_eq!(kind_of("### Title"), LineKind::Heading(HeadingLevel::Three));
    assert_eq!(kind_of("#"), LineKind::Heading(HeadingLevel::One));
    assert_eq!(
        kind_of("  ## Indented"),
        LineKind::Heading(HeadingLevel::Two)
    );
}

#[test]
fn non_headings_are_plain() {
    assert_eq!(kind_of("#### Four"), LineKind::Plain);
    assert_eq!(kind_of("#hashtag"), LineKind::Plain);
    assert_eq!(kind_of("    # indented code"), LineKind::Plain);
}

#[test]
fn fenced_code_is_not_marked_as_headings() {
    let result = kinds("# Real\n```sh\n# install deps\n```\n# After");
    assert_eq!(
        result,
        vec![
            LineKind::Heading(HeadingLevel::One),
            LineKind::CodeFence,
            LineKind::CodeBody,
            LineKind::CodeFence,
            LineKind::Heading(HeadingLevel::One),
        ]
    );
}

#[test]
fn front_matter_is_kept_apart_from_later_rules() {
    let result = kinds("---\ntitle: x\n---\n---");
    assert_eq!(
        result,
        vec![
            LineKind::FrontMatter,
            LineKind::FrontMatter,
            LineKind::FrontMatter,
            LineKind::Rule,
        ]
    );
}

#[test]
fn list_quote_rule_and_table_lines_are_classified() {
    assert_eq!(kind_of("> quote"), LineKind::Quote);
    assert_eq!(kind_of("- item"), LineKind::ListMarker);
    assert_eq!(kind_of("* item"), LineKind::ListMarker);
    assert_eq!(kind_of("1. item"), LineKind::ListMarker);
    assert_eq!(kind_of("- [ ] todo"), LineKind::TaskBox);
    assert_eq!(kind_of("- [x] done"), LineKind::TaskBox);
    assert_eq!(kind_of("***"), LineKind::Rule);
    assert_eq!(kind_of("| a | b |"), LineKind::TableRow);
}

#[test]
fn markdown_extension_is_case_insensitive() {
    assert!(Viewer::is_markdown_file("README.md"));
    assert!(Viewer::is_markdown_file("notes.MD"));
    assert!(Viewer::is_markdown_file("x.markdown"));
    assert!(!Viewer::is_markdown_file("notes.txt"));
    assert!(!Viewer::is_markdown_file("md"));
    assert!(!Viewer::is_markdown_file("file.md.bak"));
}

#[test]
fn only_markdown_files_get_line_kinds() {
    let head = || FileHead {
        bytes: b"# Title\n".to_vec(),
        truncated: false,
    };
    let markdown = Viewer::from_head(Path::new("/t/a.md"), head()).unwrap();
    assert_eq!(markdown.kinds, vec![LineKind::Heading(HeadingLevel::One)]);

    let text = Viewer::from_head(Path::new("/t/a.txt"), head()).unwrap();
    assert!(text.kinds.is_empty());
}

fn styled(line: &str) -> Vec<(String, InlineKind, bool, bool, bool)> {
    inline_spans(line)
        .into_iter()
        .map(|span| {
            (
                span.text.to_string(),
                span.kind,
                span.emphasis.bold,
                span.emphasis.italic,
                span.emphasis.strike,
            )
        })
        .collect()
}

fn text(value: &str) -> (String, InlineKind, bool, bool, bool) {
    (value.to_string(), InlineKind::Text, false, false, false)
}

#[test]
fn emphasis_markers_set_bold_italic_and_strike() {
    assert_eq!(
        styled("**b**"),
        vec![("b".into(), InlineKind::Text, true, false, false)]
    );
    assert_eq!(
        styled("*i*"),
        vec![("i".into(), InlineKind::Text, false, true, false)]
    );
    assert_eq!(
        styled("~~s~~"),
        vec![("s".into(), InlineKind::Text, false, false, true)]
    );
    assert_eq!(
        styled("***both***"),
        vec![("both".into(), InlineKind::Text, true, true, false)]
    );
}

#[test]
fn code_links_and_images_are_recognised() {
    assert_eq!(
        styled("`c`"),
        vec![("c".into(), InlineKind::Code, false, false, false)]
    );
    assert_eq!(
        styled("[t](u)"),
        vec![
            ("[t]".into(), InlineKind::Link, false, false, false),
            ("(u)".into(), InlineKind::LinkUrl, false, false, false),
        ]
    );
    assert_eq!(
        styled("![a](s)"),
        vec![("![a](s)".into(), InlineKind::Image, false, false, false)]
    );
}

#[test]
fn unclosed_and_escaped_markers_stay_plain() {
    assert_eq!(styled("**x"), vec![text("**x")]);
    assert_eq!(styled(r"\*x\*"), vec![text(r"\*x\*")]);
    assert_eq!(styled("snake_case_name"), vec![text("snake_case_name")]);
}

#[test]
fn code_spans_hide_inner_markers() {
    assert_eq!(
        styled("`**x**`"),
        vec![("**x**".into(), InlineKind::Code, false, false, false)]
    );
}
