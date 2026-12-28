use isimud_diagnostics::{Diagnostic, Location, SourceFile, Span};

#[test]
fn columns_count_characters_not_bytes() {
    let source = SourceFile::new("a.imud", "x\nolá b");
    let offset = source.text().find('b').unwrap();
    assert_eq!(source.location(offset), Location { line: 2, column: 5 });
}

#[test]
fn line_text_drops_windows_line_endings() {
    let source = SourceFile::new("a.imud", "one\r\ntwo\r\n");
    assert_eq!(source.line_text(1), "one");
    assert_eq!(source.line_text(2), "two");
}

#[test]
fn renders_file_position_snippet_label_and_help() {
    let source = SourceFile::new("a.imud", "fn main() {\n    prnt(1)\n}\n");
    let text = Diagnostic::error(Span::new(16, 20), "unknown function `prnt`")
        .with_label("not found")
        .with_help("did you mean `print`?")
        .render(&source);
    assert_eq!(
        text,
        "error: unknown function `prnt`
 --> a.imud:2:5
  |
2 |     prnt(1)
  |     ^^^^ not found
  = help: did you mean `print`?
"
    );
}

#[test]
fn underline_keeps_tabs_so_it_lines_up() {
    let source = SourceFile::new("a.imud", "\tx");
    let text = Diagnostic::error(Span::new(1, 2), "bad").render(&source);
    assert!(text.ends_with("1 | \tx\n  | \t^\n"), "{text}");
}

#[test]
fn an_empty_span_at_end_of_file_still_shows_a_caret() {
    let source = SourceFile::new("a.imud", "ab");
    let text = Diagnostic::error(Span::new(2, 2), "bad").render(&source);
    assert!(text.contains(":1:3\n"), "{text}");
    assert!(text.ends_with("  |   ^\n"), "{text}");
}

#[test]
fn a_multi_line_span_underlines_only_its_first_line() {
    let source = SourceFile::new("a.imud", "abc\ndef");
    let text = Diagnostic::error(Span::new(1, 7), "bad").render(&source);
    assert!(text.ends_with("1 | abc\n  |  ^^\n"), "{text}");
}

#[test]
fn control_characters_in_source_never_reach_the_terminal() {
    let source = SourceFile::new("a.imud", "a\r\u{1b}[2Jb");
    let text = Diagnostic::error(Span::new(6, 7), "bad").render(&source);
    assert!(
        text.ends_with("1 | a\u{fffd}\u{fffd}[2Jb\n  |       ^\n"),
        "{text:?}"
    );
}

#[test]
fn the_underline_lines_up_after_wide_and_combining_characters() {
    // Each of these takes two places in a terminal, except for the accent, which takes none.
    for (before, places) in [
        ("日本", 4),
        ("🦅", 2),
        ("한", 2),
        ("e\u{301}", 1),
        ("é", 1),
        ("Ａ", 2),
    ] {
        let source = SourceFile::new("a.imud", format!("{before}x"));
        let start = before.len();
        let text = Diagnostic::error(Span::new(start, start + 1), "bad").render(&source);
        let line = format!("\n  | {}^\n", " ".repeat(places));
        assert!(text.ends_with(&line), "{before}: {text}");
    }
    let source = SourceFile::new("a.imud", "日本");
    let text = Diagnostic::error(Span::new(0, 6), "bad").render(&source);
    assert!(text.ends_with("  | ^^^^\n"), "{text}");
}
