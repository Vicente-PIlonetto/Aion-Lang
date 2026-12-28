//! Puts what high-level files need on lines of its own there: what is in blocks and types.

use isimud_ast::{Block, Program, Stmt};
use isimud_lexer::{TokenKind, lex};

use crate::layout::{Form, Layout, open_of_type};
use crate::source::Source;
use crate::{Step, walk};

/// The text of a medium-level file with each statement of a block on its own line, unless all
/// are simple and fit after a `:`. The indentation is that of `isimud fmt`.
pub fn spread(text: &str, program: &Program) -> String {
    let lexed = lex(text);
    let source = Source::new(text, Step::MediumToHigh, lexed.tokens);
    let layout = Layout::of(&source, program);
    let mut spread = Spread {
        source: &source,
        layout: &layout,
        breaks: Vec::new(),
        braces: Vec::new(),
    };
    for function in &program.functions {
        if function.is_script {
            continue;
        }
        if layout.has(&function.body) {
            // The body of `main` leaves it, so that it has to be on lines of its own.
            spread.block(&function.body, function.name.text == "main");
        }
    }
    let types = program.structs.iter().map(|found| found.name.span);
    let types = types.chain(program.enums.iter().map(|found| found.name.span));
    let types = types.chain(program.interfaces.iter().map(|found| found.name.span));
    for name in types {
        let open = open_of_type(&source, name.end);
        spread.entries(open);
    }
    let mut changes: Vec<(usize, &str)> = spread.breaks.iter().map(|at| (*at, "\n")).collect();
    changes.extend(spread.braces.iter().map(|(at, text)| (*at, *text)));
    changes.sort_by_key(|(at, _)| *at);
    changes.dedup();
    let mut out = String::new();
    let mut from = 0;
    for (at, added) in changes {
        out.push_str(&text[from..at]);
        out.push_str(added);
        from = at;
    }
    out.push_str(&text[from..]);
    isimud_format::format(&out).unwrap_or(out)
}

struct Spread<'a> {
    source: &'a Source<'a>,
    layout: &'a Layout,
    breaks: Vec<usize>,
    braces: Vec<(usize, &'static str)>,
}

impl Spread<'_> {
    fn block(&mut self, block: &Block, must_break: bool) {
        let info = self.layout.info(block);
        let (start, end) = (self.source.start(info.open), info.end);
        let is_simple = |statement: &Stmt| {
            walk::blocks(statement).is_empty() && !matches!(statement, Stmt::Match { .. })
        };
        let has_choice = |statement: &Stmt| {
            let mut found = false;
            for value in walk::values(statement) {
                walk::deep(value, &mut |value| {
                    found |= matches!(value.kind, isimud_ast::ExprKind::Match { .. });
                });
            }
            found
        };
        let is_short = !must_break
            && !self.source.is_multiline(start, end)
            && !block.statements.is_empty()
            && block
                .statements
                .iter()
                .all(|found| is_simple(found) && !has_choice(found));
        if !is_short && !block.statements.is_empty() {
            if info.form == Form::Single {
                self.braces.push((info.start, " {\n"));
                self.braces.push((end, "\n}"));
            } else {
                for place in &info.statements {
                    self.line(place.0);
                }
                if info.form == Form::Braces {
                    self.line(end - 1);
                }
            }
        }
        for statement in &block.statements {
            self.statement(statement);
        }
    }

    fn statement(&mut self, statement: &Stmt) {
        if let Stmt::Match { subject, .. } = statement {
            let open = self.layout.cases_open(self.source, subject.span.end);
            self.entries(open);
        }
        if let Stmt::Labeled { statement, .. } = statement {
            return self.statement(statement);
        }
        for block in walk::blocks(statement) {
            self.block(block, false);
        }
    }

    /// What is between braces: the cases of a `match` or `switch`, or what a type has.
    fn entries(&mut self, open: usize) {
        let close = self.source.closing(open);
        if close == open + 1 {
            return;
        }
        self.line(self.source.start(open + 1));
        self.line(self.source.start(close));
        let mut tokens = Vec::new();
        let mut index = open + 1;
        while index < close {
            tokens.push(index);
            if matches!(
                self.source.kind(index),
                TokenKind::LParen | TokenKind::LBracket | TokenKind::LBrace
            ) {
                index = self.source.closing(index);
            }
            index += 1;
        }
        let kind = |index: &usize| self.source.kind(*index);
        let has_arrows = tokens
            .iter()
            .any(|index| *kind(index) == TokenKind::FatArrow);
        let is_word = |index: &usize, word: &str| matches!(kind(index), TokenKind::Ident(name) if name == word);
        let is_switch = is_word(&tokens[0], "case");
        // The commas between the patterns of a case do not end it.
        let mut is_complete = !has_arrows;
        for pair in tokens.windows(2) {
            let (index, next) = (pair[0], pair[1]);
            if is_switch {
                if is_word(&next, "case") || is_word(&next, "default") {
                    self.line(self.source.start(next));
                }
                continue;
            }
            is_complete |= *kind(&index) == TokenKind::FatArrow;
            let ends = matches!(kind(&index), TokenKind::Comma | TokenKind::Semicolon)
                || self.source.tokens[next].newline_before;
            if ends && is_complete {
                self.line(self.source.start(next));
                is_complete = !has_arrows;
            }
        }
    }

    /// Starts a line at a place, unless one does.
    fn line(&mut self, at: usize) {
        let start = self.source.line_start(at);
        if !self.source.text[start..at].trim().is_empty() {
            self.breaks.push(at);
        }
    }
}
