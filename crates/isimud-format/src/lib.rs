//! Writes Isimud source text with the usual spaces and indentation.
//!
//! Only what is between the tokens changes, and accents of reserved words, which programs do
//! without: the author chooses where lines break, and the comments stay. See ADR 0057.

mod edits;
mod spacing;

use isimud_lexer::{Level, LexOutput, ReservedWords, Token, TokenKind, lex};

pub use edits::{Edit, import, import_path, indent};
use spacing::{Side, Spacing};

const INDENTATION: usize = 4;

/// The same source text with the usual spaces and indentation. `None` if it has errors that
/// the lexer finds, or if it would not say exactly the same afterwards.
pub fn format(text: &str) -> Option<String> {
    let lexed = lex(text);
    if !lexed.diagnostics.is_empty() {
        return None;
    }
    let (spelled, lexed) = with_usual_words(text, lexed)?;
    let text = spelled.as_str();
    let header = text[..lexed.start].trim_end();
    let items = items(text, header.len(), &lexed.tokens, lexed.level);
    let mut writer = Writer::new(header, lexed.level);
    for (index, item) in items.iter().enumerate() {
        let next = items[index + 1..].iter().find_map(Item::token);
        writer.write(item, next);
    }
    let mut out = writer.out.trim_end().to_string();
    if !out.trim_start_matches('\u{feff}').is_empty() {
        out.push('\n');
    }
    if text
        .split('\n')
        .next()
        .is_some_and(|line| line.ends_with('\r'))
    {
        out = out.replace('\n', "\r\n");
    }
    says_the_same(text, &out).then_some(out)
}

/// Writes the reserved words of other languages as usual, such as `senao` for `senão`.
fn with_usual_words(text: &str, lexed: LexOutput) -> Option<(String, LexOutput)> {
    let Some(language) = lexed.language else {
        return Some((text.to_string(), lexed));
    };
    let mut out = String::new();
    let mut at = 0;
    for token in &lexed.tokens {
        let word = &text[token.span.start..token.span.end];
        // Names stay, and so do the tokens for indentation, which cover others.
        if matches!(
            token.kind,
            TokenKind::Ident(_) | TokenKind::Indent | TokenKind::Dedent
        ) {
            continue;
        }
        if let Some(usual) = language.spell(word) {
            out.push_str(&text[at..token.span.start]);
            out.push_str(usual);
            at = token.span.end;
        }
    }
    out.push_str(&text[at..]);
    let after = lex(&out);
    let kinds = |lexed: &LexOutput| -> Vec<_> {
        let tokens = lexed.tokens.iter();
        tokens.map(|token| token.kind.clone()).collect()
    };
    (kinds(&lexed) == kinds(&after)).then_some((out, after))
}

/// Whether two texts have the same tokens and comments.
fn says_the_same(before: &str, after: &str) -> bool {
    let is_visible = |c: &char| !c.is_whitespace();
    let visible = |text: &'_ str| text.chars().filter(is_visible).collect::<String>();
    if visible(before) != visible(after) {
        return false;
    }
    let (before, after) = (lex(before), lex(after));
    let level = before.level;
    before.level == after.level
        && after.diagnostics.is_empty()
        && before.tokens.len() == after.tokens.len()
        && before
            .tokens
            .windows(2)
            .zip(after.tokens.windows(2))
            .all(|(a, b)| {
                a[0].kind == b[0].kind
                    && a[1].kind == b[1].kind
                    && (a[1].newline_before == b[1].newline_before || a[1].kind == TokenKind::Eof)
                    && (!spacing::is_one_operator(a, level) && !spacing::is_one_operator(b, level)
                        || spacing::touch(a) == spacing::touch(b))
            })
}

/// Something to write: a token or a comment.
struct Item<'a> {
    text: &'a str,
    /// `None` for a comment.
    kind: Option<TokenKind>,
    /// How many line breaks come before it, and how many other blank characters after those.
    breaks: usize,
    blanks: usize,
    /// How many blocks of a high-level file it is in, if it begins a line.
    level: Option<usize>,
    /// Whether nothing is between it and the next token.
    touches_next: bool,
    /// Whether the token after the next one ends a statement or a part of a `for`.
    pair_ends: bool,
}

impl Item<'_> {
    fn token(&self) -> Option<&TokenKind> {
        self.kind.as_ref()
    }

    fn is_line_comment(&self) -> bool {
        self.kind.is_none() && !self.text.starts_with("/*")
    }
}

/// Takes a text apart. Strings with values in them are a single item, which stays as it is.
fn items<'a>(text: &'a str, start: usize, tokens: &[Token], level: Level) -> Vec<Item<'a>> {
    let mut items = Vec::new();
    let mut at = start;
    // The indentation that the lines of each open block have in the text.
    let mut widths = vec![0];
    let mut index = 0;
    while index < tokens.len() {
        let outer = widths.clone();
        let mut has_layout = false;
        while matches!(tokens[index].kind, TokenKind::Indent | TokenKind::Dedent) {
            has_layout = true;
            if tokens[index].kind == TokenKind::Indent {
                widths.push(width_at(text, tokens[index].span.start));
            } else {
                widths.pop();
            }
            index += 1;
        }
        let first = &tokens[index];
        let mut last = index;
        let mut strings = 0;
        loop {
            match tokens[last].kind {
                TokenKind::StrStart(_) => strings += 1,
                TokenKind::StrEnd(_) => strings -= 1,
                _ => {}
            }
            if strings == 0 {
                break;
            }
            last += 1;
        }

        let gap = &text[at..first.span.start];
        let mut gap = Gap { text: gap, at: 0 };
        let (mut breaks, mut blanks);
        loop {
            (breaks, blanks) = gap.blank();
            let Some(comment) = gap.comment(level) else {
                break;
            };
            // Between two blocks, its indentation tells which of them it is about.
            let depth = if has_layout && outer.len() > widths.len() {
                let is_inside = |depth: &usize| outer[*depth] <= blanks;
                let inner = widths.len()..outer.len();
                inner.rev().find(is_inside).unwrap_or(widths.len() - 1)
            } else {
                widths.len() - 1
            };
            items.push(Item {
                text: comment,
                kind: None,
                breaks,
                blanks,
                level: Some(depth),
                touches_next: false,
                pair_ends: false,
            });
        }
        items.push(Item {
            text: &text[first.span.start..tokens[last].span.end],
            kind: Some(first.kind.clone()),
            breaks,
            blanks,
            level: Some(widths.len() - 1),
            touches_next: tokens.get(last..last + 2).is_some_and(spacing::touch),
            pair_ends: tokens.get(last + 2).is_none_or(|token| {
                token.newline_before
                    || matches!(
                        token.kind,
                        TokenKind::Semicolon
                            | TokenKind::Comma
                            | TokenKind::LBrace
                            | TokenKind::RBrace
                            | TokenKind::RParen
                            | TokenKind::Colon
                            | TokenKind::Eof
                    )
            }),
        });
        at = tokens[last].span.end;
        index = last + 1;
    }
    items
}

/// How many characters come before a place on its line.
fn width_at(text: &str, at: usize) -> usize {
    let line = text[..at].rfind('\n').map_or(0, |end| end + 1);
    let blanks = text[line..at].trim_start_matches('\u{feff}');
    blanks.chars().count()
}

/// What is between two tokens.
struct Gap<'a> {
    text: &'a str,
    at: usize,
}

impl<'a> Gap<'a> {
    /// Skips blank characters. Returns how many lines end, and how many characters follow.
    fn blank(&mut self) -> (usize, usize) {
        let rest = &self.text[self.at..];
        let blank = &rest[..rest.len() - rest.trim_start_matches(is_blank).len()];
        self.at += blank.len();
        let line = blank.rsplit('\n').next().unwrap_or_default();
        let blanks = line.trim_start_matches('\u{feff}').chars().count();
        (blank.matches('\n').count(), blanks)
    }

    fn comment(&mut self, level: Level) -> Option<&'a str> {
        let rest = &self.text[self.at..];
        if rest.is_empty() {
            return None;
        }
        let length = if level != Level::High && rest.starts_with("/*") {
            let mut depth = 0;
            let mut at = 0;
            loop {
                if rest[at..].starts_with("/*") {
                    depth += 1;
                    at += 2;
                } else if rest[at..].starts_with("*/") {
                    depth -= 1;
                    at += 2;
                } else {
                    at += rest[at..].chars().next().map_or(0, char::len_utf8);
                }
                if depth == 0 || at >= rest.len() {
                    break at;
                }
            }
        } else {
            rest.find('\n').unwrap_or(rest.len())
        };
        self.at += length;
        Some(rest[..length].trim_end())
    }
}

fn is_blank(c: char) -> bool {
    c.is_whitespace() || c == '\u{feff}'
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// The file, or a block of it.
    Block,
    /// The block of a `switch`, whose cases are not in blocks of their own.
    Switch,
    /// A map, or the names of an `import`.
    Map,
    Round,
    Square,
}

/// Brackets that are open, or the file itself.
struct Place {
    kind: Kind,
    /// The indentation of the lines inside it, and of one that begins with its end.
    inside: usize,
    outside: usize,
    /// The indentation of the statement that is being written, and how it starts.
    statement: usize,
    first: Option<TokenKind>,
    is_switch: bool,
}

impl Place {
    fn new(kind: Kind, inside: usize, outside: usize) -> Self {
        Self {
            kind,
            inside,
            outside,
            statement: inside,
            first: None,
            is_switch: false,
        }
    }

    fn has_statements(&self) -> bool {
        matches!(self.kind, Kind::Block | Kind::Switch)
    }
}

struct Writer {
    out: String,
    is_high: bool,
    /// The file, and the brackets that are open in it.
    places: Vec<Place>,
    /// The indentation of the line that is being written.
    line: usize,
    /// How the last token was written, and what it was.
    last: Spacing,
    last_kind: Option<TokenKind>,
    /// Whether the last thing written opened brackets, so that no empty line comes next.
    has_opened: bool,
    spacing: spacing::State,
}

impl Writer {
    fn new(header: &str, level: Level) -> Self {
        let mut out = String::new();
        for line in header.trim_start_matches(is_blank).lines() {
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str(line.trim_end());
        }
        if header.starts_with('\u{feff}') {
            out.insert(0, '\u{feff}');
        }
        Self {
            has_opened: false,
            out,
            is_high: level == Level::High,
            places: vec![Place::new(Kind::Block, 0, 0)],
            line: 0,
            last: Spacing::default(),
            last_kind: None,
            spacing: spacing::State::new(level),
        }
    }

    fn place(&mut self) -> &mut Place {
        self.places.last_mut().expect("the file is never closed")
    }

    fn write(&mut self, item: &Item, next: Option<&TokenKind>) {
        let Some(kind) = &item.kind else {
            self.write_comment(item, next);
            return;
        };
        if *kind == TokenKind::Eof {
            return;
        }
        let begins_line = item.breaks > 0 || self.out.trim_start_matches('\u{feff}').is_empty();
        let is_end = matches!(
            kind,
            TokenKind::RParen | TokenKind::RBracket | TokenKind::RBrace
        );
        if begins_line {
            self.line = self.indentation(Some(kind), next, item.level);
            self.begin_line(item.breaks > 1 && !is_end);
        }

        let is_statement = self.begins_statement(kind, begins_line);
        let line = self.line;
        let place = self.place();
        if is_statement {
            place.statement = line;
            place.first = Some(kind.clone());
            place.is_switch = false;
        }
        let is_word = |word: &str| matches!(kind, TokenKind::Ident(name) if name == word);
        // A label can come before it.
        if is_word("switch") && (is_statement || self.last_kind == Some(TokenKind::Colon)) {
            self.place().is_switch = true;
        }

        let opened = self.opened_by(kind);
        let has_statements = self.place().has_statements() && begins_line;
        let place = opened.unwrap_or(self.place().kind);
        let spacing = self.spacing.of(&spacing::Context {
            kind,
            next,
            last: self.last_kind.as_ref(),
            place,
            is_statement,
            has_statements,
            touches_next: item.touches_next,
            pair_ends: item.pair_ends,
        });
        if !begins_line {
            let is_empty = is_end && self.has_opened;
            let had_space = item.breaks + item.blanks > 0;
            if !is_empty && self.last.space_before(spacing.before, had_space) {
                self.out.push(' ');
            }
        }
        self.out.push_str(item.text);

        if let Some(opened) = opened {
            let outside =
                if matches!(opened, Kind::Block | Kind::Switch) && self.place().has_statements() {
                    self.place().statement
                } else {
                    self.line
                };
            self.places.push(Place::new(opened, outside + 1, outside));
        } else if is_end && self.places.len() > 1 {
            self.places.pop();
        }
        if *kind == TokenKind::Semicolon {
            self.place().first = None;
        }
        self.has_opened = opened.is_some();
        self.last = spacing;
        self.last_kind = Some(kind.clone());
    }

    fn write_comment(&mut self, item: &Item, next: Option<&TokenKind>) {
        let is_first = self.out.trim_start_matches('\u{feff}').is_empty();
        if item.breaks > 0 || is_first {
            self.line = self.indentation(None, next, item.level);
            self.begin_line(item.breaks > 1);
        } else if item.is_line_comment() {
            // Comments of several lines may be aligned.
            self.out.push_str(&" ".repeat(item.blanks.max(1)));
        } else if self.last.space_before(Side::Free, true) {
            self.out.push(' ');
        }
        for (index, line) in item.text.lines().enumerate() {
            if index > 0 {
                self.out.push('\n');
            }
            self.out.push_str(line.trim_end());
        }
        self.has_opened = false;
        self.last = Spacing::default();
    }

    /// Starts a line of `self.line` indentation, after an empty one if that is wanted.
    fn begin_line(&mut self, after_empty: bool) {
        if !self.out.trim_start_matches('\u{feff}').is_empty() {
            self.out.push('\n');
            if after_empty && !self.has_opened {
                self.out.push('\n');
            }
        }
        self.out.push_str(&" ".repeat(self.line * INDENTATION));
    }

    /// The indentation of a line that begins with a token, or with a comment. `next` comes
    /// after it, and `level` is what the lexer says about a high-level file.
    fn indentation(
        &mut self,
        kind: Option<&TokenKind>,
        next: Option<&TokenKind>,
        level: Option<usize>,
    ) -> usize {
        if self.is_high && self.places.len() == 1 {
            return level.unwrap_or_default();
        }
        if matches!(
            kind,
            Some(TokenKind::RParen | TokenKind::RBracket | TokenKind::RBrace)
        ) {
            return self.place().outside;
        }
        if self.goes_on() {
            return self.place().statement + 1;
        }
        let inside = self.place().inside;
        let is_case = match (kind, next) {
            (Some(kind), next) => is_case(kind, next),
            // What comes after the case is not known, but few names are the same.
            (None, Some(next)) => {
                matches!(next, TokenKind::Ident(name) if name == "case" || name == "default")
            }
            (None, None) => false,
        };
        if self.place().kind == Kind::Switch && !is_case {
            inside + 1
        } else {
            inside
        }
    }

    /// Whether the last line needs the next one to be complete, outside brackets.
    fn goes_on(&mut self) -> bool {
        if self.is_high || !self.place().has_statements() || self.has_opened {
            return false;
        }
        match &self.last_kind {
            Some(TokenKind::Comma) => matches!(
                self.place().first,
                Some(TokenKind::Let | TokenKind::Var | TokenKind::Extern)
            ),
            Some(kind) => spacing::is_operator(kind) && !self.last.is_postfix,
            None => false,
        }
    }

    fn begins_statement(&mut self, kind: &TokenKind, begins_line: bool) -> bool {
        if !self.place().has_statements() || *kind == TokenKind::RBrace {
            return false;
        }
        self.place().first.is_none() || begins_line && !self.goes_on()
    }

    /// What a token opens, if anything.
    fn opened_by(&mut self, kind: &TokenKind) -> Option<Kind> {
        match kind {
            TokenKind::LParen => Some(Kind::Round),
            TokenKind::LBracket => Some(Kind::Square),
            TokenKind::LBrace => {
                let is_map = self.is_high
                    || match &self.last_kind {
                        // More likely the block of a `match` than a map.
                        Some(TokenKind::FatArrow) => false,
                        Some(kind) => {
                            spacing::is_operator(kind) && !self.last.is_postfix
                                || matches!(
                                    kind,
                                    TokenKind::Dot
                                        | TokenKind::LParen
                                        | TokenKind::LBracket
                                        | TokenKind::Comma
                                        | TokenKind::Colon
                                        | TokenKind::Return
                                )
                        }
                        None => false,
                    };
                Some(if is_map {
                    Kind::Map
                } else if self.place().is_switch {
                    Kind::Switch
                } else {
                    Kind::Block
                })
            }
            _ => None,
        }
    }
}

/// Whether a line of a `switch` starts one of its cases. These words are names elsewhere.
fn is_case(kind: &TokenKind, next: Option<&TokenKind>) -> bool {
    let TokenKind::Ident(name) = kind else {
        return false;
    };
    match name.as_str() {
        "case" => !matches!(next, Some(TokenKind::Dot | TokenKind::Assign)),
        "default" => next == Some(&TokenKind::Colon),
        _ => false,
    }
}
