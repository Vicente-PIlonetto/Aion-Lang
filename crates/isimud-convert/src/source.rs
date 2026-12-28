//! The text of a file, its tokens, and what is between them.

use std::collections::HashMap;

use isimud_lexer::{Token, TokenKind};
use isimud_sema::Place;

use crate::Step;

pub struct Source<'a> {
    pub text: &'a str,
    pub step: Step,
    /// Without those for indentation.
    pub tokens: Vec<Token>,
    /// Where the lines that are inside each `:` end, by the first byte of the `:`.
    indented: HashMap<usize, usize>,
    /// The new names of variables, by where they are written.
    pub names: HashMap<Place, String>,
}

impl<'a> Source<'a> {
    pub fn new(text: &'a str, step: Step, all: Vec<Token>) -> Self {
        let mut indented = HashMap::new();
        let mut open = Vec::new();
        let mut last = 0;
        for token in &all {
            match token.kind {
                TokenKind::Indent => open.push(last),
                TokenKind::Dedent => {
                    if let Some(colon) = open.pop() {
                        indented.insert(colon, token.span.end);
                    }
                }
                _ => last = token.span.start,
            }
        }
        let is_layout = |token: &Token| matches!(token.kind, TokenKind::Indent | TokenKind::Dedent);
        Self {
            text,
            step,
            tokens: all.into_iter().filter(|token| !is_layout(token)).collect(),
            indented,
            names: HashMap::new(),
        }
    }

    /// The first token that starts at a place or after it. The last one is the end of the file.
    pub fn index(&self, at: usize) -> usize {
        let index = self.tokens.partition_point(|token| token.span.start < at);
        index.min(self.tokens.len() - 1)
    }

    pub fn start(&self, index: usize) -> usize {
        self.tokens[index].span.start
    }

    pub fn end(&self, index: usize) -> usize {
        self.tokens[index].span.end
    }

    pub fn kind(&self, index: usize) -> &TokenKind {
        &self.tokens[index].kind
    }

    /// Where the lines inside this `:` end, if they are indented.
    pub fn indented_end(&self, colon: usize) -> Option<usize> {
        self.indented.get(&self.start(colon)).copied()
    }

    /// The token that closes an opening one.
    pub fn closing(&self, open: usize) -> usize {
        let mut depth = 0;
        for index in open..self.tokens.len() {
            match self.kind(index) {
                TokenKind::LParen | TokenKind::LBracket | TokenKind::LBrace => depth += 1,
                TokenKind::RParen | TokenKind::RBracket | TokenKind::RBrace => {
                    depth -= 1;
                    if depth == 0 {
                        return index;
                    }
                }
                _ => {}
            }
        }
        self.tokens.len() - 1
    }

    /// The next token of one of these kinds that is not in brackets opened after `at`.
    pub fn next(&self, at: usize, kinds: &[TokenKind]) -> usize {
        let mut index = self.index(at);
        while *self.kind(index) != TokenKind::Eof && !kinds.contains(self.kind(index)) {
            let opens = matches!(
                self.kind(index),
                TokenKind::LParen | TokenKind::LBracket | TokenKind::LBrace
            );
            index = if opens { self.closing(index) } else { index } + 1;
        }
        index
    }

    pub fn line_start(&self, at: usize) -> usize {
        self.text[..at].rfind('\n').map_or(0, |end| end + 1)
    }

    /// Where the line ends that has the byte before `at`.
    pub fn line_end(&self, at: usize) -> usize {
        self.text[at..]
            .find('\n')
            .map_or(self.text.len(), |end| at + end)
    }

    /// The blank characters that the line of a place begins with.
    pub fn indentation(&self, at: usize) -> &'a str {
        let line = &self.text[self.line_start(at)..];
        &line[..line.len() - line.trim_start_matches([' ', '\t']).len()]
    }

    pub fn is_multiline(&self, start: usize, end: usize) -> bool {
        self.text[start..end].contains('\n')
    }

    /// The text of a part of the file as the other level writes it, token by token.
    pub fn part(&self, start: usize, end: usize) -> String {
        let mut out = String::new();
        let mut at = start;
        let mut index = self.index(start);
        while index < self.tokens.len() && self.start(index) < end {
            let token = &self.tokens[index];
            if token.kind == TokenKind::Eof {
                break;
            }
            self.blank(&mut out, at, token.span.start);
            out.push_str(&self.token(index));
            at = token.span.end.max(at);
            index += 1;
        }
        if at < end {
            self.blank(&mut out, at, end);
        }
        out
    }

    /// Writes what is between two tokens, which has nothing but comments.
    fn blank(&self, out: &mut String, start: usize, end: usize) {
        let mut rest = &self.text[start..end];
        while let Some(at) = rest.find(['#', '/']) {
            out.push_str(&rest[..at]);
            rest = &rest[at..];
            let is_block = rest.starts_with("/*");
            let length = if is_block {
                block_comment(rest)
            } else {
                rest.find('\n').unwrap_or(rest.len())
            };
            let comment = &rest[..length];
            rest = &rest[length..];
            match self.step {
                Step::HighToMedium => {
                    let words = comment.trim_start_matches('#');
                    out.push_str(&"/".repeat((comment.len() - words.len()).max(2)));
                    out.push_str(words);
                }
                Step::MediumToHigh if is_block => {
                    let inside = comment[2..].strip_suffix("*/").unwrap_or(&comment[2..]);
                    let line = out.rsplit('\n').next().unwrap_or_default();
                    let blanks: String = line.chars().take_while(|c| c.is_whitespace()).collect();
                    let lines = inside.trim().lines().map(|line| {
                        let line = line.trim().trim_start_matches('*').trim_start();
                        format!("# {line}").trim_end().to_string()
                    });
                    out.push_str(&lines.collect::<Vec<_>>().join(&format!("\n{blanks}")));
                    // What follows on the line would become part of the comment.
                    if !rest.trim_start_matches([' ', '\t', '\r']).starts_with('\n') {
                        out.push('\n');
                        out.push_str(&blanks);
                    }
                }
                Step::MediumToHigh => {
                    let words = comment.trim_start_matches('/');
                    out.push_str(&"#".repeat((comment.len() - words.len()).max(2) - 1));
                    out.push_str(words);
                }
                Step::MediumToLow | Step::LowToMedium => out.push_str(comment),
            }
        }
        out.push_str(rest);
    }

    /// A token as the other level writes it.
    fn token(&self, index: usize) -> String {
        let token = &self.tokens[index];
        let text = &self.text[token.span.start..token.span.end];
        let before = index.checked_sub(1).map(|index| self.kind(index));
        let after = self.tokens.get(index + 1).map(|token| &token.kind);
        if let Some(name) = self.names.get(&(token.span.start, token.span.end)) {
            return name.clone();
        }
        let new = match (self.step, &token.kind) {
            (Step::HighToMedium, TokenKind::And) => "&&",
            (Step::HighToMedium, TokenKind::Or) => "||",
            (Step::HighToMedium, TokenKind::Not) => "!",
            (Step::HighToMedium, TokenKind::Elif) => "else if",
            (Step::HighToMedium, TokenKind::Except) => "catch",
            (Step::HighToMedium, TokenKind::Raise) => "throw",
            (Step::HighToMedium, TokenKind::Pass) => "",
            (Step::MediumToHigh, TokenKind::AndAnd) => "and",
            (Step::MediumToHigh, TokenKind::OrOr) => "or",
            (Step::MediumToHigh, TokenKind::Else) if after == Some(&TokenKind::If) => "elif",
            (Step::MediumToHigh, TokenKind::If) if before == Some(&TokenKind::Else) => "",
            (Step::MediumToHigh, TokenKind::Catch) => "except",
            (Step::MediumToHigh, TokenKind::Throw) => "raise",
            (Step::MediumToHigh, TokenKind::Throws) => "",
            (Step::HighToMedium, kind) if is_text(kind) => return self.requoted(index),
            (Step::MediumToHigh, TokenKind::Char(_)) => return requote(text),
            (Step::MediumToLow, TokenKind::Ident(name))
                if (after != Some(&TokenKind::LParen) || before == Some(&TokenKind::Fn))
                    && after != Some(&TokenKind::Colon)
                    && before != Some(&TokenKind::Dot) =>
            {
                low_name(name)
            }
            (Step::LowToMedium, TokenKind::Ident(name)) if before != Some(&TokenKind::Dot) => {
                medium_name(name)
            }
            _ => text,
        };
        new.to_string()
    }

    /// A part of a string that may be between `'`.
    fn requoted(&self, index: usize) -> String {
        let mut first = index;
        let mut depth = 0;
        // A string with values in it can have others inside those.
        while !matches!(self.kind(index), TokenKind::Str(_)) {
            match self.kind(first) {
                TokenKind::StrEnd(_) if first != index => depth += 1,
                TokenKind::StrStart(_) if depth == 0 => break,
                TokenKind::StrStart(_) => depth -= 1,
                _ => {}
            }
            first -= 1;
        }
        let text = &self.text[self.start(index)..self.end(index)];
        if self.text[self.start(first)..].starts_with('\'') {
            requote(text)
        } else {
            text.to_string()
        }
    }
}

fn is_text(kind: &TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Str(_) | TokenKind::StrStart(_) | TokenKind::StrMiddle(_) | TokenKind::StrEnd(_)
    )
}

/// The same text between `"`.
fn requote(text: &str) -> String {
    let mut out = String::new();
    let mut is_escaped = false;
    for (at, c) in text.char_indices() {
        let is_edge = at == 0 || at + c.len_utf8() == text.len();
        match c {
            '\'' if is_escaped => {
                out.pop();
                out.push(c);
            }
            '\'' if is_edge => out.push('"'),
            '"' if !is_escaped => out.push_str("\\\""),
            _ => out.push(c),
        }
        is_escaped = c == '\\' && !is_escaped;
    }
    out
}

fn block_comment(text: &str) -> usize {
    let (mut depth, mut at) = (0, 0);
    loop {
        let rest = &text[at..];
        if rest.starts_with("/*") {
            depth += 1;
            at += 2;
        } else if rest.starts_with("*/") {
            depth -= 1;
            at += 2;
        } else {
            at += rest.chars().next().map_or(0, char::len_utf8);
        }
        if depth == 0 || at >= text.len() {
            return at.min(text.len());
        }
    }
}

/// The name that the low level has for a type of number.
fn low_name(name: &str) -> &str {
    match name {
        "int" => "i64",
        "uint" => "u64",
        "float" => "f64",
        _ => name,
    }
}

fn medium_name(name: &str) -> &str {
    match name {
        "i64" => "int",
        "u64" => "uint",
        "f64" => "float",
        _ => name,
    }
}

/// A type as the low level writes it.
pub fn low_type(text: &str) -> String {
    with_names(text, low_name)
}

/// A type of the low level as the others write it.
pub fn medium_type(text: &str) -> String {
    with_names(text, medium_name)
}

fn with_names(text: &str, name: fn(&str) -> &str) -> String {
    let mut out = String::new();
    let mut word = String::new();
    for c in text.chars().chain([' ']) {
        if c == '_' || c.is_alphanumeric() {
            word.push(c);
        } else {
            out.push_str(name(&word));
            word.clear();
            out.push(c);
        }
    }
    out.pop();
    out
}
