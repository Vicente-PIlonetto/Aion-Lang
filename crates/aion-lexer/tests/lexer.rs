#![allow(clippy::approx_constant)]

use aion_diagnostics::Span;
use aion_lexer::{TokenKind as T, lex};

fn kinds(text: &str) -> Vec<T> {
    let out = lex(text);
    assert_eq!(out.diagnostics, [], "unexpected errors in {text:?}");
    let mut kinds: Vec<T> = out.tokens.into_iter().map(|t| t.kind).collect();
    assert_eq!(kinds.pop(), Some(T::Eof));
    kinds
}

fn error(text: &str) -> (String, Span) {
    let out = lex(text);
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
        kinds("fn main class fnord ação _x1"),
        [
            T::Fn,
            ident("main"),
            T::Reserved("class"),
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
        error("99999999999999999999").0,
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
    let out = lex(r#"("\q")"#);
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
    let breaks: Vec<bool> = lex("a b\nc /*\n*/ d // x\ne")
        .tokens
        .iter()
        .map(|t| t.newline_before)
        .collect();
    assert_eq!(breaks, [false, false, true, true, true, false]);
}

#[test]
fn spans_are_byte_ranges() {
    let out = lex("é \"x\"");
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
    assert_eq!(error("a & b").0, "unexpected character `&`");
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
            T::Float(3.14),
            T::Float(1000.0),
            T::Float(0.0025),
            T::Float(10.25),
            T::Float(700.0)
        ]
    );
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
    let messages: Vec<_> = lex("\"a{x\n}\"\n\"b")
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
