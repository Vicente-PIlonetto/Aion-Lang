#![allow(clippy::approx_constant)]

use isimud_diagnostics::Span;
use isimud_lexer::{Level, LexOutput, TokenKind as T, lex, lex_at};

fn lex_medium(text: &str) -> LexOutput {
    lex_at(text, Level::Medium)
}

fn kinds(text: &str) -> Vec<T> {
    let out = lex_medium(text);
    assert_eq!(out.diagnostics, [], "unexpected errors in {text:?}");
    let mut kinds: Vec<T> = out.tokens.into_iter().map(|t| t.kind).collect();
    assert_eq!(kinds.pop(), Some(T::Eof));
    kinds
}

fn error(text: &str) -> (String, Span) {
    let out = lex_medium(text);
    assert_eq!(out.diagnostics.len(), 1, "{:?}", out.diagnostics);
    let d = &out.diagnostics[0];
    (d.message.clone(), d.span)
}

fn ident(name: &str) -> T {
    T::Ident(name.into())
}

#[test]
fn keywords_names_and_reserved_words() {
    assert_eq!(
        kinds("fn main static fnord ação _x1"),
        [
            T::Fn,
            ident("main"),
            T::Reserved("static"),
            ident("fnord"),
            ident("ação"),
            ident("_x1")
        ]
    );
}

#[test]
fn takes_the_longest_operator() {
    assert_eq!(
        kinds("- -> = == ! != < <= > >= && ||"),
        [
            T::Minus,
            T::Arrow,
            T::Assign,
            T::EqEq,
            T::Bang,
            T::BangEq,
            T::Lt,
            T::LtEq,
            T::Gt,
            T::GtEq,
            T::AndAnd,
            T::OrOr
        ]
    );
}

#[test]
fn integers_in_every_base_with_separators() {
    assert_eq!(
        kinds("0 1_000 0xFF 0b1010 0o17"),
        [T::Int(0), T::Int(1000), T::Int(255), T::Int(10), T::Int(15)]
    );
}

#[test]
fn malformed_numbers_are_one_error_over_the_whole_literal() {
    assert_eq!(
        error("0b12"),
        (
            "invalid digit `2` in a binary number".into(),
            Span::new(0, 4)
        )
    );
    assert_eq!(
        error("12abc"),
        (
            "invalid digit `a` in a decimal number".into(),
            Span::new(0, 5)
        )
    );
    assert_eq!(error("0x").0, "number has no digits");
    assert_eq!(
        error("340282366920938463463374607431768211456").0,
        "integer literal is too large"
    );
}

#[test]
fn decodes_string_escapes() {
    assert_eq!(
        kinds(r#""a\n\r\t\0\\\"\{\}\u{e9}é""#),
        [T::Str("a\n\r\t\0\\\"{}éé".into())]
    );
}

#[test]
fn string_errors_point_at_the_problem() {
    assert_eq!(error("\"abc\nfn").0, "unterminated string");
    assert_eq!(
        error(r#""\q""#),
        ("unknown escape `\\q`".into(), Span::new(1, 3))
    );
    assert_eq!(error(r#""\u{D800}""#).0, "invalid Unicode escape");
    assert_eq!(error(r#""\u{""#).0, "invalid Unicode escape");
}

#[test]
fn a_bad_string_still_yields_a_token_so_later_errors_are_real() {
    let out = lex_medium(r#"("\q")"#);
    let kinds: Vec<T> = out.tokens.into_iter().map(|t| t.kind).collect();
    assert!(matches!(
        kinds[..],
        [T::LParen, T::Str(_), T::RParen, T::Eof]
    ));
}

#[test]
fn skips_comments_and_nested_block_comments() {
    assert_eq!(
        kinds("a // b\n/* c /* d */ e */ f"),
        [ident("a"), ident("f")]
    );
    assert_eq!(
        error("a /* /* */"),
        ("unterminated block comment".into(), Span::new(2, 4))
    );
}

#[test]
fn records_line_breaks_even_inside_comments() {
    let breaks: Vec<bool> = lex_medium("a b\nc /*\n*/ d // x\ne")
        .tokens
        .iter()
        .map(|t| t.newline_before)
        .collect();
    assert_eq!(breaks, [false, false, true, true, true, false]);
}

#[test]
fn spans_are_byte_ranges() {
    let out = lex_medium("é \"x\"");
    assert_eq!(out.tokens[0].span, Span::new(0, 2));
    assert_eq!(out.tokens[1].span, Span::new(3, 6));
    assert_eq!(out.tokens[2].span, Span::new(6, 6));
}

#[test]
fn unknown_characters_are_reported() {
    assert_eq!(
        error("a € b"),
        ("unexpected character `€`".into(), Span::new(2, 5))
    );
    assert_eq!(error("a § b").0, "unexpected character `§`");
}

#[test]
fn ignores_a_byte_order_mark_at_the_start() {
    assert_eq!(kinds("\u{feff}fn"), [T::Fn]);
}

#[test]
fn a_lone_carriage_return_is_one_clear_error() {
    assert_eq!(
        error("a // b\rc\rd"),
        (
            "carriage return without a line feed".into(),
            Span::new(6, 7)
        )
    );
    assert_eq!(kinds("a\r\nb"), [ident("a"), ident("b")]);
}

#[test]
fn ranges_are_not_fractions() {
    assert_eq!(kinds("0..5"), [T::Int(0), T::DotDot, T::Int(5)]);
    assert_eq!(kinds("a..=b"), [ident("a"), T::DotDotEq, ident("b")]);
}

#[test]
fn floating_point_numbers() {
    assert_eq!(
        kinds("3.14 1e3 2.5e-3 1_0.2_5 7E+2"),
        [
            T::Float(3.14, Some((314, 2))),
            T::Float(1000.0, Some((1000, 0))),
            T::Float(0.0025, Some((25, 4))),
            T::Float(10.25, Some((1025, 2))),
            T::Float(700.0, Some((700, 0)))
        ]
    );
    // Without the exact digits, if a `decimal` has no room for them.
    let long = "0.123456789012345678901234567890123456789";
    for (text, exact) in [
        (long, None),
        ("1e38", None),
        ("1e37", Some((10u128.pow(37), 0))),
        ("0.0e5", Some((0, 0))),
        ("0.00", Some((0, 2))),
        ("1.50", Some((150, 2))),
        ("1e-38", Some((1, 38))),
        ("10e-39", Some((1, 38))),
        ("1e-39", None),
    ] {
        let found = kinds(text);
        assert!(
            matches!(found[..], [T::Float(_, found)] if found == exact),
            "{text}"
        );
    }
    assert_eq!(error("1e").0, "invalid digit `e` in a decimal number");
    assert_eq!(
        error("1.5x"),
        (
            "invalid digit `x` in a decimal number".into(),
            Span::new(0, 4)
        )
    );
    assert_eq!(error("1e999").0, "floating-point literal is too large");
    assert_eq!(kinds("0xe+1"), [T::Int(14), T::Plus, T::Int(1)]);
}

#[test]
fn interpolation_splits_a_string_around_its_values() {
    assert_eq!(
        kinds(r#""a{x}b{1}" "{"{y}"}""#),
        [
            T::StrStart("a".into()),
            T::Ident("x".into()),
            T::StrMiddle("b".into()),
            T::Int(1),
            T::StrEnd("".into()),
            T::StrStart("".into()),
            T::StrStart("".into()),
            T::Ident("y".into()),
            T::StrEnd("".into()),
            T::StrEnd("".into()),
        ]
    );
    assert_eq!(kinds(r#""\{x}""#), [T::Str("{x}".into())]);
}

#[test]
fn an_interpolation_must_close_on_its_line() {
    for text in [
        "\"a{x",
        "\"a{x\"",
        "\"a{x\ny",
        "\"a{x /*\n*/ y",
        "\"a{x\n}\"",
        "\"a{1\n+ 2}\" + \"b\")",
    ] {
        assert_eq!(
            error(text),
            (
                "string interpolation is never closed".into(),
                Span::new(2, 3)
            ),
            "{text}"
        );
    }
}

#[test]
fn an_unclosed_interpolation_hides_only_the_error_it_causes() {
    let messages: Vec<_> = lex_medium("\"a{x\n}\"\n\"b")
        .diagnostics
        .into_iter()
        .map(|d| d.message)
        .collect();
    assert_eq!(
        messages,
        [
            "string interpolation is never closed",
            "unterminated string"
        ]
    );
}

#[test]
fn a_file_declares_its_level() {
    let level = |text| lex(text).level;
    assert_eq!(level(""), Level::High);
    assert_eq!(level("println(1)"), Level::High);
    assert_eq!(level("levelDefine: high\nprintln(1)"), Level::High);
    assert_eq!(
        level("\u{feff}\n// a\n# b\n levelDefine: medium // c\nfn"),
        Level::Medium
    );
    assert_eq!(level("levelDefine: low; fn"), Level::Low);
    assert_eq!(level("levelDefine: low"), Level::Low);
    for text in [
        "level_define: low",
        "defineLevel: low",
        "define_level: low",
        "DefineLevel: low",
        "LevelDefine : low",
        "levelDefine:<low>\nx",
        "levelDefine: < low > # a",
    ] {
        assert_eq!(level(text), Level::Low, "{text}");
    }
    // Here these are variables.
    assert_eq!(level("levelDefine = 3"), Level::High);
    assert_eq!(level("level = 3"), Level::High);
    assert_eq!(
        kinds_high("level = 3"),
        [ident("level"), T::Assign, T::Int(3)]
    );

    let out = lex("levelDefine: middle\nx");
    assert_eq!(out.diagnostics[0].message, "unknown level `middle`");
    let out = lex("levelDefine:\nx");
    assert_eq!(
        out.diagnostics[0].message,
        "expected a level after `levelDefine:`"
    );
    let out = lex("levelDefine: <low\nx");
    assert_eq!(out.diagnostics[0].message, "expected `>`");
    let out = lex("level low\nx");
    assert_eq!(
        out.diagnostics[0].help.as_deref(),
        Some("write `levelDefine: low`")
    );
    let out = lex("levelDefine: low fn main() {}");
    assert_eq!(
        out.diagnostics[0].message,
        "expected a line break after the level"
    );
}

fn kinds_high(text: &str) -> Vec<T> {
    let out = lex(text);
    assert_eq!(out.diagnostics, [], "unexpected errors in {text:?}");
    let mut kinds: Vec<T> = out.tokens.into_iter().map(|t| t.kind).collect();
    assert_eq!(kinds.pop(), Some(T::Eof));
    kinds
}

#[test]
fn indentation_becomes_tokens_in_high_level_files() {
    assert_eq!(
        kinds_high(
            "a:\n  b:\n\n      # note\n\tc\n"
                .replace('\t', "    ")
                .as_str()
        ),
        [
            ident("a"),
            T::Colon,
            T::Indent,
            ident("b"),
            T::Colon,
            T::Indent,
            ident("c"),
            T::Dedent,
            T::Dedent
        ]
    );
    assert_eq!(
        kinds_high("a:\r\n\tb\r\n\tc\r\nd"),
        [
            ident("a"),
            T::Colon,
            T::Indent,
            ident("b"),
            ident("c"),
            T::Dedent,
            ident("d")
        ]
    );
    // Lines inside parentheses do not count.
    assert_eq!(
        kinds_high("f(\n    a,\n  b\n)\nc"),
        [
            ident("f"),
            T::LParen,
            ident("a"),
            T::Comma,
            ident("b"),
            T::RParen,
            ident("c")
        ]
    );
    // A parenthesis that is never closed does not hide the rest of the file.
    assert_eq!(
        kinds_high("f(a\nif b:\n  c"),
        [
            ident("f"),
            T::LParen,
            ident("a"),
            T::If,
            ident("b"),
            T::Colon,
            T::Indent,
            ident("c"),
            T::Dedent
        ]
    );
    let messages = |text| -> Vec<String> {
        lex(text)
            .diagnostics
            .into_iter()
            .map(|d| d.message)
            .collect()
    };
    assert_eq!(
        messages("a:\n    b\n  c\nd"),
        ["the indentation of this line matches no line above"]
    );
    assert_eq!(
        messages("a:\n    b\n\tc\nd"),
        ["the indentation of this line matches no line above"]
    );
}

#[test]
fn expressions_in_brackets_go_on_in_the_next_line() {
    let has_layout = |text: &str| {
        let tokens = kinds_high(text);
        tokens.contains(&T::Indent) || tokens.contains(&T::Dedent)
    };
    for text in [
        "a = [b\n    for b in c]\n",
        "a = [\n    b\n    for b in c[1:2]\n    if b != ':'\n]\n",
        "a = (\n    b\n    if c  # one: two\n    else d)\n",
        "f(a\n    if b else c, d: 1)\n",
        "a = {\n    b\n    if c else d: 1}\n",
        "a = {\n    b\n    if c\n    else d: 1}\n",
    ] {
        assert!(!has_layout(text), "{text}");
    }
    // With a `:`, they are statements after a bracket that was forgotten.
    for text in [
        "f(a\nfor b in c:\n    d\n",
        "f(a\nif b[1:2]:\n    d\n",
        "if a:\n    f(b\nelse:\n    c\n",
    ] {
        assert!(has_layout(text), "{text}");
    }
}

#[test]
fn each_level_spells_operators_and_comments_its_way() {
    assert_eq!(
        kinds_high("a and b or not c # d"),
        [ident("a"), T::And, ident("b"), T::Or, T::Not, ident("c")]
    );
    // `//` starts a comment only at the other levels.
    assert_eq!(
        kinds_high("a //= b // c"),
        [
            ident("a"),
            T::SlashSlashEq,
            ident("b"),
            T::SlashSlash,
            ident("c")
        ]
    );
    let messages = |text: &str, level| -> Vec<String> {
        lex_at(text, level)
            .diagnostics
            .into_iter()
            .map(|d| d.message)
            .collect()
    };
    assert_eq!(
        messages("levelDefine: high\na && b || !c\n// d", Level::High),
        [
            "`&&` is written `and` in high-level files",
            "`||` is written `or` in high-level files",
            "`!` is written `not` in high-level files",
            "comments start with `#` in high-level files",
        ]
    );
    assert_eq!(
        messages("levelDefine: low\na and b or not c # d", Level::Low),
        [
            "`and` is written `&&` in low-level files",
            "`or` is written `||` in low-level files",
            "`not` is written `!` in low-level files",
            "comments start with `//` in low-level files",
        ]
    );
}

#[test]
fn bytes_are_text_without_interpolation() {
    let bytes = |text: &str| T::Bytes(text.to_string());
    assert_eq!(kinds(r#"b"a{b}\n""#)[0], bytes("a{b}\n"));
    assert_eq!(kinds(r#""{b"x"}""#)[1], bytes("x"));
    assert_eq!(kinds(r#"ab"x""#)[0], T::Ident("ab".to_string()));
}
