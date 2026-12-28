//! Small changes to a text that is still being written, which may have errors.

use isimud_lexer::{Level, LexOutput, ReservedWords, Token, TokenKind, lex};

/// Text to put in the place of what is between two bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit {
    pub start: usize,
    pub end: usize,
    pub text: String,
}

/// The line that a statement begins on.
struct Line<'a> {
    /// Where the line begins.
    start: usize,
    indentation: &'a str,
    /// The tokens until the next statement, at least one.
    tokens: &'a [Token],
    /// Whether all its brackets are closed.
    is_closed: bool,
}

impl Line<'_> {
    fn first(&self) -> &TokenKind {
        &self.tokens[0].kind
    }

    /// The word that tells what the line is, after the name of a loop if it has one.
    fn keyword(&self) -> &TokenKind {
        match self.tokens {
            [name, colon, keyword, ..]
                if matches!(name.kind, TokenKind::Ident(_)) && colon.kind == TokenKind::Colon =>
            {
                &keyword.kind
            }
            _ => self.first(),
        }
    }

    fn end(&self) -> usize {
        self.tokens.last().map_or(self.start, |last| last.span.end)
    }

    fn opens_block(&self) -> bool {
        self.is_closed
            && self
                .tokens
                .last()
                .is_some_and(|last| last.kind == TokenKind::Colon)
    }
}

/// The lines that are not inside brackets of another.
fn lines<'a>(text: &'a str, tokens: &'a [Token]) -> Vec<Line<'a>> {
    let mut lines = Vec::new();
    let mut depth = 0_usize;
    let mut first = None;
    let mut add = |first: Option<(usize, usize)>, end: usize, is_closed| {
        if let Some((index, start)) = first {
            lines.push(Line {
                start,
                indentation: &text[start..tokens[index].span.start],
                tokens: &tokens[index..end],
                is_closed,
            });
        }
    };
    for (index, token) in tokens.iter().enumerate() {
        match token.kind {
            TokenKind::Indent | TokenKind::Dedent => continue,
            TokenKind::Eof => break,
            _ => {}
        }
        let start = line_start(text, token.span.start);
        if depth == 0 && text[start..token.span.start].trim().is_empty() {
            let end = tokens[..index]
                .iter()
                .rposition(|token| !matches!(token.kind, TokenKind::Indent | TokenKind::Dedent));
            add(first, end.map_or(0, |last| last + 1), true);
            first = Some((index, start));
        }
        match token.kind {
            TokenKind::LParen | TokenKind::LBracket | TokenKind::LBrace => depth += 1,
            TokenKind::RParen | TokenKind::RBracket | TokenKind::RBrace => {
                depth = depth.saturating_sub(1);
            }
            _ => {}
        }
    }
    let is_layout = |token: &Token| {
        matches!(
            token.kind,
            TokenKind::Indent | TokenKind::Dedent | TokenKind::Eof
        )
    };
    let end = tokens.iter().rposition(|token| !is_layout(token));
    add(first, end.map_or(0, |last| last + 1), depth == 0);
    lines
}

fn line_start(text: &str, at: usize) -> usize {
    let start = text[..at].rfind('\n').map_or(0, |end| end + 1);
    let is_marked = start == 0 && text.starts_with('\u{feff}');
    start + if is_marked { '\u{feff}'.len_utf8() } else { 0 }
}

fn line_end(text: &str, at: usize) -> usize {
    let end = text[at..].find('\n').map_or(text.len(), |end| at + end);
    end - usize::from(text[at..end].ends_with('\r'))
}

/// How to indent the line of a place after the character before it was typed: a `:` or a line
/// break. Only for high-level files, where the indentation has a meaning that the braces of the
/// others have for them.
pub fn indent(text: &str, at: usize) -> Option<Edit> {
    let start = line_start(text, at);
    let before = text.get(..at)?;
    // What follows may be anything, and changes nothing.
    let lexed = lex(before);
    if lexed.level != Level::High {
        return None;
    }
    let lines = lines(before, &lexed.tokens);
    let (last, above) = lines.split_last()?;
    let wanted = if before.ends_with(':') {
        let is_whole = text[at..line_end(text, at)].trim().is_empty();
        if !is_whole || last.start != start || last.end() != at || !last.opens_block() {
            return None;
        }
        owner(last, above)?.indentation
    } else if before[start..].trim().is_empty() && last.end() <= start {
        if !leaves_block(last) || before[start..] != *last.indentation {
            return None;
        }
        // Only a comment may come after it on its line.
        let after = &before[line_end(before, last.end())..];
        if !after.trim().is_empty() {
            return None;
        }
        let is_around = |line: &&Line| line.indentation.len() < last.indentation.len();
        above.iter().rev().find(is_around)?.indentation
    } else {
        return None;
    };
    let end = start + text[start..].len() - text[start..].trim_start_matches([' ', '\t']).len();
    (text[start..end] != *wanted).then(|| Edit {
        start,
        end,
        text: wanted.to_string(),
    })
}

/// The line that an `else` or the like goes on from, among those above it. `None` if there is none
/// or if it is an `else` of a `match`, which stays in its block.
fn owner<'a, 'b>(line: &Line, above: &'b [Line<'a>]) -> Option<&'b Line<'a>> {
    let owners: &[TokenKind] = match line.first() {
        TokenKind::Else => &[
            TokenKind::If,
            TokenKind::Elif,
            TokenKind::For,
            TokenKind::While,
        ],
        TokenKind::Elif => &[TokenKind::If, TokenKind::Elif],
        TokenKind::Except => &[TokenKind::Try, TokenKind::Except],
        TokenKind::Finally => &[TokenKind::Try, TokenKind::Except],
        _ => return None,
    };
    // Each line that is further out than those below it is one that the place is inside.
    let mut limit = line.indentation.len() + 1;
    for found in above.iter().rev() {
        let width = found.indentation.len();
        if width >= limit {
            continue;
        }
        limit = width;
        if owners.contains(found.keyword()) {
            return Some(found);
        }
        let is_match = found
            .tokens
            .iter()
            .any(|token| token.kind == TokenKind::Match);
        if is_match && found.opens_block() && width < line.indentation.len() {
            return None;
        }
    }
    None
}

/// Whether nothing can follow a line in its block.
fn leaves_block(line: &Line) -> bool {
    let leaves = matches!(
        line.first(),
        TokenKind::Return
            | TokenKind::Pass
            | TokenKind::Break
            | TokenKind::Continue
            | TokenKind::Raise
            | TokenKind::Throw
    );
    leaves && line.is_closed && !line.opens_block()
}

/// How to import a module of the library, by its name after `std`. `None` if it is there already.
pub fn import(text: &str, name: &str) -> Option<Edit> {
    import_path(text, ["std", name])
}

/// The same for a module with any path of two names.
pub fn import_path(text: &str, path: [&str; 2]) -> Option<Edit> {
    let lexed = lex(text);
    let lines = lines(text, &lexed.tokens);
    let imports = lines
        .iter()
        .skip_while(|line| *line.first() == TokenKind::Namespace)
        .take_while(|line| *line.first() == TokenKind::Import);
    if imports.clone().any(|line| imports_path(line, path)) {
        return None;
    }
    let word = lexed.language.and_then(|language| language.word("import"));
    let written = format!("{} {}", word.unwrap_or("import"), path.join("."));
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let insert = |at: usize, text: String| Edit {
        start: at,
        end: at,
        text,
    };
    if let Some(last) = imports.last() {
        return Some(insert(
            line_end(text, last.end()),
            format!("{newline}{written}"),
        ));
    }

    if let Some(namespace) = lines
        .first()
        .filter(|line| *line.first() == TokenKind::Namespace)
    {
        return Some(insert(
            line_end(text, namespace.end()),
            format!("{newline}{newline}{written}"),
        ));
    }

    let top = top(text, &lexed);
    let first = lines.first().map_or(text.len(), |line| line.start);
    // A comment right above the code belongs to it.
    let mut at = first.max(top);
    while at > top {
        let above = line_start(text, at - 1);
        if above < top || text[above..at].trim().is_empty() {
            break;
        }
        at = above;
    }
    let edit_at = |at: usize| {
        let has_gap = text[..at].trim_end_matches([' ', '\t', '\r']).len();
        let above = text[..at].lines().next_back().unwrap_or_default();
        let is_joined = has_gap > 0 && !above.trim_start_matches('\u{feff}').trim().is_empty();
        let before = match (
            text[..at].ends_with('\n') || at == line_start(text, at),
            is_joined,
        ) {
            (true, false) => String::new(),
            (true, true) => newline.to_string(),
            (false, _) => newline.repeat(2),
        };
        let is_free = text[at..line_end(text, at)].trim().is_empty();
        let after = newline.repeat(if is_free { 1 } else { 2 });
        insert(at, format!("{before}{written}{after}"))
    };
    let edit = edit_at(at);
    // A comment can have empty lines too.
    let changed = format!("{}{}{}", &text[..at], edit.text, &text[at..]);
    let is_first = lex(&changed)
        .tokens
        .iter()
        .find(|token| !matches!(token.kind, TokenKind::Indent))
        .is_some_and(|token| token.kind == TokenKind::Import);
    Some(if is_first { edit } else { edit_at(top) })
}

/// The first place where code can be: after the line that starts the program in a shell and the one
/// that declares the level.
fn top(text: &str, lexed: &LexOutput) -> usize {
    let start = line_start(text, 0);
    let is_header = !text[start..lexed.start.max(start)].trim().is_empty();
    if !is_header && !text[start..].starts_with("#!") {
        return start;
    }
    let from = if is_header { lexed.start } else { start };
    text[from..]
        .find('\n')
        .map_or(text.len(), |end| from + end + 1)
}

fn imports_path(line: &Line, [first, second]: [&str; 2]) -> bool {
    let is_name = |token: &Token, wanted: &str| matches!(&token.kind, TokenKind::Ident(name) if name == wanted);
    match line.tokens {
        [_, start, dot, module, rest @ ..] => {
            is_name(start, first)
                && dot.kind == TokenKind::Dot
                && is_name(module, second)
                && !rest
                    .first()
                    .is_some_and(|next| matches!(next.kind, TokenKind::Dot | TokenKind::As))
        }
        _ => false,
    }
}
