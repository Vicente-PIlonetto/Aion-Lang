use crate::language::read;
use crate::{Language, Token, TokenKind};
use isimud_ast::Level;
use isimud_diagnostics::{Diagnostic, Span};

#[derive(Debug)]
pub struct LexOutput {
    /// The level the file declares, or else the default.
    pub level: Level,
    /// Where the code begins, after the line that declares the level, if there is one.
    pub start: usize,
    /// What `import language.portuguese` and the like chose.
    pub language: Option<Language>,
    /// Always ends with an `Eof` token.
    pub tokens: Vec<Token>,
    pub diagnostics: Vec<Diagnostic>,
}

/// Lexes a file, which is high-level unless it declares another level.
pub fn lex(text: &str) -> LexOutput {
    lex_at(text, Level::High)
}

/// Lexes a file that has the level `default` unless it declares one.
pub fn lex_at(text: &str, default: Level) -> LexOutput {
    let mut lexer = Lexer {
        text,
        pos: 0,
        level: default,
        is_level_declared: false,
        language: None,
        newline: false,
        interpolations: Vec::new(),
        stray_quote: false,
        brackets: 0,
        indentations: Vec::new(),
        tokens: Vec::new(),
        diagnostics: Vec::new(),
    };
    lexer.eat("\u{feff}");
    lexer.reject_lone_carriage_return();
    lexer.newline = lexer.level_declaration() && lexer.level == Level::High;
    let start = lexer.pos;
    lexer.run();
    LexOutput {
        level: lexer.level,
        start,
        language: lexer.language,
        tokens: lexer.tokens,
        diagnostics: lexer.diagnostics,
    }
}

struct Lexer<'a> {
    text: &'a str,
    pos: usize,
    level: Level,
    is_level_declared: bool,
    /// The language of the reserved words, besides English.
    language: Option<Language>,
    /// Whether a line break was seen since the last token.
    newline: bool,
    /// The interpolations around the current position, innermost last.
    interpolations: Vec<Interpolation>,
    /// Whether a line break cut an interpolation short. The quote that was meant
    /// to end its string then seems to open an unterminated one.
    stray_quote: bool,
    /// Parentheses and braces that are open, outside interpolations. Lines inside
    /// them have no indentation to follow.
    brackets: usize,
    /// The indentation of each open `Indent`, outermost first.
    indentations: Vec<&'a str>,
    tokens: Vec<Token>,
    diagnostics: Vec<Diagnostic>,
}

struct Interpolation {
    /// The position of its `{`.
    at: usize,
    /// How many braces opened inside it are still open.
    braces: usize,
    /// The quote that ends the string around it.
    quote: char,
}

impl<'a> Lexer<'a> {
    /// Reads a line such as `levelDefine: medium` at the start of the file. Returns
    /// whether the code after it begins on a line of its own.
    fn level_declaration(&mut self) -> bool {
        let start = self.pos;
        // Comments of any level may come first. They are read again if there is
        // no declaration.
        let errors = self.diagnostics.len();
        while self.skip_whitespace() || self.skip_comment(true) {}
        self.diagnostics.truncate(errors);
        let word = self.pos;
        let keyword = self.take_while(is_word_part);
        self.take_while(is_blank);
        if keyword == "level" {
            let name = self.take_while(is_word_part);
            if Level::from_name(name).is_some() {
                self.report(
                    Diagnostic::error(Span::new(word, self.pos), "this is not how a level is set")
                        .with_help(format!("write `levelDefine: {name}`")),
                );
                self.pos = self.text.len();
                return true;
            }
        }
        if !TokenKind::is_level_keyword(keyword) || !self.eat(":") {
            self.pos = start;
            return true;
        }
        self.take_while(is_blank);
        let is_bracketed = self.eat("<");
        self.take_while(is_blank);
        let name_start = self.pos;
        let name = self.take_while(is_word_part);
        let Some(level) = Level::from_name(name) else {
            let message = if name.is_empty() {
                format!("expected a level after `{keyword}:`")
            } else {
                format!("unknown level `{name}`")
            };
            self.report(
                Diagnostic::error(Span::new(name_start, self.pos), message)
                    .with_help("the levels are `high`, `medium` and `low`"),
            );
            self.pos = self.text.len();
            return true;
        };
        self.level = level;
        self.is_level_declared = true;
        self.take_while(is_blank);
        if is_bracketed && !self.eat(">") {
            self.error(name_start, "expected `>`");
            self.pos = self.text.len();
            return true;
        }
        self.take_while(is_blank);
        if self.eat(";") {
            return false;
        }
        let rest = &self.text[self.pos..];
        if !rest.is_empty() && !rest.starts_with(['\r', '\n', '#']) && !rest.starts_with("/") {
            self.error(word, "expected a line break after the level");
            self.pos = self.text.len();
        }
        true
    }

    /// Before the first token of a line, adds the tokens for its indentation.
    fn layout(&mut self) {
        let is_end = self.pos == self.text.len();
        if self.level != Level::High || !(self.newline || is_end) {
            return;
        }
        if self.brackets > 0 && !is_end {
            // A forgotten `)` should not hide the structure of what follows.
            let rest = &self.text[self.pos..];
            let word = rest.split(|c| !is_word_part(c)).next().unwrap_or_default();
            let after = &rest[word.len()..];
            let word = self.keyword(word, after);
            let is_elif = word == TokenKind::Else && self.if_after_else(after).is_some();
            if !word.starts_statement() || !is_elif && self.goes_on_in_brackets(&word, rest) {
                return;
            }
        }
        self.brackets = 0;

        let line = self.text[..self.pos].rfind('\n').map_or(0, |at| at + 1);
        let indentation = if is_end {
            ""
        } else {
            self.text[line..self.pos].trim_start_matches('\u{feff}')
        };
        let mut current = self.indentations.last().copied().unwrap_or_default();
        while current.len() > indentation.len() || !indentation.starts_with(current) {
            self.indentations.pop();
            let span = self
                .tokens
                .last()
                .map_or(Span::new(self.pos, self.pos), |token| token.span);
            self.push_layout(TokenKind::Dedent, span);
            let outer = self.indentations.last().copied().unwrap_or_default();
            // The line must return to where an earlier one began.
            if indentation != outer && indentation.starts_with(outer) {
                self.report(
                    Diagnostic::error(
                        Span::new(line, self.pos),
                        "the indentation of this line matches no line above",
                    )
                    .with_help("use the same spaces or tabs for every line of a block"),
                );
                return;
            }
            current = outer;
        }
        if indentation.len() > current.len() {
            self.indentations.push(indentation);
            let end = self.pos + self.peek().map_or(0, char::len_utf8);
            self.push_layout(TokenKind::Indent, Span::new(self.pos, end));
        }
    }

    fn push_layout(&mut self, kind: TokenKind, span: Span) {
        self.tokens.push(Token {
            kind,
            span,
            newline_before: true,
        });
    }

    /// Reports something written as another level does.
    fn misspelled(&mut self, start: usize, message: &str) {
        let level = self.level.name();
        // A file without a level that breaks these rules was likely meant to
        // have one, so reporting every case would not help.
        if !self.is_level_declared && !self.diagnostics.is_empty() {
            return;
        }
        let mut diagnostic = Diagnostic::error(
            Span::new(start, self.pos),
            format!("{message} in {level}-level files"),
        );
        if !self.is_level_declared && self.level == Level::High {
            diagnostic = diagnostic.with_help(
                "to use braces, `//` and `&&`, make `levelDefine: medium` the first line",
            );
        }
        self.report(diagnostic);
    }

    /// Reports operators that belong to another level and corrects them.
    fn respell(&mut self, start: usize, kind: TokenKind) -> TokenKind {
        const PAIRS: [(TokenKind, TokenKind); 5] = [
            (TokenKind::And, TokenKind::AndAnd),
            (TokenKind::Or, TokenKind::OrOr),
            (TokenKind::Not, TokenKind::Bang),
            (TokenKind::Except, TokenKind::Catch),
            (TokenKind::Raise, TokenKind::Throw),
        ];
        for (word, symbol) in PAIRS {
            let (right, wrong) = if self.level == Level::High {
                (word, symbol)
            } else {
                (symbol, word)
            };
            if kind == wrong {
                let message = format!("{} is written {}", wrong.describe(), right.describe());
                self.misspelled(start, &message);
                return right;
            }
        }
        kind
    }

    fn run(&mut self) {
        loop {
            self.skip_trivia();
            if (self.newline || self.peek().is_none()) && self.unclosed_interpolation() {
                self.stray_quote = true;
            }
            self.layout();
            let start = self.pos;
            let Some(c) = self.peek() else {
                self.push(TokenKind::Eof, start);
                return;
            };
            let kind = if c == '"' || c == '\'' && self.level == Level::High {
                self.string(c)
            } else if c == '\'' {
                self.character()
            } else if self.at_bytes() {
                self.bytes()
            } else if matches!(c, '{' | '}') {
                self.brace(c == '{')
            } else if c.is_ascii_digit() {
                self.number()
            } else if is_word_start(c) {
                self.word()
            } else if let Some(kind) = self.symbol() {
                kind
            } else {
                self.bump();
                self.error(start, format!("unexpected character `{c}`"));
                continue;
            };
            match kind {
                _ if !self.interpolations.is_empty() => {}
                TokenKind::LParen | TokenKind::LBracket | TokenKind::LBrace => self.brackets += 1,
                TokenKind::RParen | TokenKind::RBracket | TokenKind::RBrace => {
                    self.brackets = self.brackets.saturating_sub(1);
                }
                _ => {}
            }
            let kind = self.respell(start, kind);
            self.push(kind, start);
            self.choose_language();
        }
    }

    /// Lexes a name or reserved word.
    fn word(&mut self) -> TokenKind {
        let word = self.take_while(is_word_part);
        let kind = self.keyword(word, &self.text[self.pos..]);
        if kind == TokenKind::Else {
            if let Some(length) = self.if_after_else(&self.text[self.pos..]) {
                self.pos += length;
                return TokenKind::Elif;
            }
        }
        kind
    }

    /// What a word means, given the text after it.
    fn keyword(&self, word: &str, after: &str) -> TokenKind {
        let Some(language) = self.language else {
            return TokenKind::from_word(word);
        };
        // What follows a dot is a name from any file, such as `math.e`.
        let is_member = self.tokens.last().is_some_and(|last| {
            last.kind == TokenKind::Dot && last.span.end <= self.pos && !self.newline
        });
        let kind = match read(language, word, self.level) {
            Some(kind) if !is_member => kind,
            _ => return TokenKind::from_word(word),
        };
        // So that a point can have a field `y` in Spanish.
        let is_operator = matches!(kind, TokenKind::And | TokenKind::Or | TokenKind::Not);
        if is_operator && after.trim_start_matches(is_blank).starts_with(':') {
            return TokenKind::from_word(word);
        }
        kind
    }

    /// In Portuguese and Spanish, `elif` is two words. After the first one, returns the length of
    /// the rest.
    fn if_after_else(&self, after: &str) -> Option<usize> {
        let language = self.language.filter(|_| self.level == Level::High)?;
        let rest = after.trim_start_matches(is_blank);
        let word = rest.split(|c| !is_word_part(c)).next()?;
        let is_if = read(language, word, self.level) == Some(TokenKind::If);
        is_if.then_some(after.len() - rest.len() + word.len())
    }

    /// Changes the reserved words once `import language.portuguese` or the like was read.
    fn choose_language(&mut self) {
        let [before @ .., import, first, dot, last] = self.tokens.as_slice() else {
            return;
        };
        let TokenKind::Ident(name) = &last.kind else {
            return;
        };
        if import.kind != TokenKind::Import
            || first.kind != TokenKind::Ident("language".to_string())
            || dot.kind != TokenKind::Dot
        {
            return;
        }
        let Some(language) = Language::from_name(name) else {
            return;
        };
        // A longer path leads to a module of the program.
        let rest = self.text[self.pos..].trim_start_matches(is_blank);
        if rest.starts_with('.') {
            return;
        }
        let span = import.span.to(last.span);
        // Anything else would have its words in two languages.
        let is_early = before.iter().all(|token| {
            matches!(
                token.kind,
                TokenKind::Namespace
                    | TokenKind::Import
                    | TokenKind::As
                    | TokenKind::Ident(_)
                    | TokenKind::Dot
                    | TokenKind::Comma
                    | TokenKind::Semicolon
                    | TokenKind::LBrace
                    | TokenKind::RBrace
            )
        });
        if self.language.is_some() {
            self.report(Diagnostic::error(
                span,
                "this file already has a language for its reserved words",
            ));
        } else if !is_early {
            self.report(
                Diagnostic::error(span, "the language must be chosen before other code")
                    .with_help("only `namespace` and other imports can come before it"),
            );
        }
        self.language = Some(language);
    }

    /// Whether a line in brackets that begins with `for`, `if` or `else` is a part of the expression
    /// there, and not a statement after a bracket that was forgotten. Only statements have a `:`
    /// that is neither in brackets of its own nor after a `,`.
    fn goes_on_in_brackets(&self, word: &TokenKind, line: &str) -> bool {
        if !matches!(word, TokenKind::For | TokenKind::If | TokenKind::Else) {
            return false;
        }
        let mut depth = 0;
        let mut quote = None;
        let mut chars = line.char_indices();
        while let Some((at, c)) = chars.next() {
            match (quote, c) {
                (_, '\n') => return true,
                (Some(_), '\\') => {
                    chars.next();
                }
                (Some(open), _) => {
                    if c == open {
                        quote = None;
                    }
                }
                (None, '"' | '\'') => quote = Some(c),
                (None, '#') => return true,
                (None, '(' | '[' | '{') => depth += 1,
                (None, ')' | ']' | '}' | ',') if depth == 0 => return true,
                (None, ')' | ']' | '}') => depth -= 1,
                // The key of a map can end with `if a else b`.
                (None, ':') if depth == 0 => {
                    let mut words = line[..at].split(|c| !is_word_part(c));
                    return match word {
                        TokenKind::If => {
                            words.any(|word| self.keyword(word, "") == TokenKind::Else)
                        }
                        TokenKind::Else => {
                            self.keyword(line[..at].trim_end(), "") != TokenKind::Else
                        }
                        _ => false,
                    };
                }
                _ => {}
            }
        }
        true
    }

    /// Editors disagree on whether a lone carriage return ends a line, so it
    /// could hide code. Only the first is reported: such files tend to use
    /// them on every line.
    fn reject_lone_carriage_return(&mut self) {
        let lone = self
            .text
            .match_indices('\r')
            .map(|(at, _)| at)
            .find(|at| !self.text[at + 1..].starts_with('\n'));
        if let Some(at) = lone {
            self.report(
                Diagnostic::error(Span::new(at, at + 1), "carriage return without a line feed")
                    .with_help("save the file with LF or CRLF line endings"),
            );
        }
    }

    fn peek(&self) -> Option<char> {
        self.text[self.pos..].chars().next()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += c.len_utf8();
        Some(c)
    }

    fn eat(&mut self, expected: &str) -> bool {
        let found = self.text[self.pos..].starts_with(expected);
        if found {
            self.pos += expected.len();
        }
        found
    }

    fn take_while(&mut self, accept: impl Fn(char) -> bool) -> &'a str {
        let start = self.pos;
        while self.peek().is_some_and(&accept) {
            self.bump();
        }
        &self.text[start..self.pos]
    }

    fn push(&mut self, kind: TokenKind, start: usize) {
        self.tokens.push(Token {
            kind,
            span: Span::new(start, self.pos),
            newline_before: std::mem::take(&mut self.newline),
        });
    }

    /// Reports an error covering `start` up to the current position.
    fn error(&mut self, start: usize, message: impl Into<String>) {
        self.report(Diagnostic::error(Span::new(start, self.pos), message));
    }

    fn report(&mut self, diagnostic: Diagnostic) {
        self.diagnostics.push(diagnostic);
    }

    fn skip_trivia(&mut self) {
        while self.skip_whitespace() || self.skip_comment(false) {}
    }

    fn skip_whitespace(&mut self) -> bool {
        let start = self.pos;
        let skipped = self.take_while(char::is_whitespace);
        self.newline |= skipped.contains('\n');
        self.pos > start
    }

    /// Skips a comment. Unless `any_level`, it must be one of this level.
    /// Whether a statement can start here.
    fn is_at_line_start(&self) -> bool {
        let line = self.text[..self.pos].rfind('\n').map_or(0, |at| at + 1);
        self.brackets == 0
            && self.text[line..self.pos]
                .chars()
                .all(|c| is_blank(c) || c == '\u{feff}')
    }

    fn skip_comment(&mut self, any_level: bool) -> bool {
        let start = self.pos;
        let is_high = self.level == Level::High;
        if self.eat("#") {
            self.take_while(|c| c != '\n');
            if !is_high && !any_level {
                self.misspelled(start, "comments start with `//`");
            }
        } else if is_high
            && !any_level
            && !self.is_at_line_start()
            && self.text[start..].starts_with("//")
        {
            // It divides.
            return false;
        } else if self.eat("//") || is_high && !any_level && self.eat("/*") {
            self.take_while(|c| c != '\n');
            if is_high && !any_level {
                self.misspelled(start, "comments start with `#`");
            }
        } else if self.eat("/*") {
            self.block_comment();
        } else {
            return false;
        }
        true
    }

    /// Skips the rest of a block comment whose `/*` was just consumed.
    fn block_comment(&mut self) {
        let start = self.pos - 2;
        let mut depth = 1;
        while depth > 0 {
            if self.eat("/*") {
                depth += 1;
            } else if self.eat("*/") {
                depth -= 1;
            } else {
                match self.bump() {
                    Some(c) => self.newline |= c == '\n',
                    None => {
                        let opening = Span::new(start, start + 2);
                        self.report(Diagnostic::error(opening, "unterminated block comment"));
                        return;
                    }
                }
            }
        }
    }

    fn symbol(&mut self) -> Option<TokenKind> {
        // Longer symbols come before their own prefixes.
        const SYMBOLS: &[(&str, TokenKind)] = &[
            ("->", TokenKind::Arrow),
            ("..=", TokenKind::DotDotEq),
            ("..", TokenKind::DotDot),
            ("+=", TokenKind::PlusEq),
            ("-=", TokenKind::MinusEq),
            ("*=", TokenKind::StarEq),
            // Elsewhere, these were already read as a comment.
            ("//=", TokenKind::SlashSlashEq),
            ("//", TokenKind::SlashSlash),
            ("/=", TokenKind::SlashEq),
            ("%=", TokenKind::PercentEq),
            ("==", TokenKind::EqEq),
            ("=>", TokenKind::FatArrow),
            ("!=", TokenKind::BangEq),
            ("<=", TokenKind::LtEq),
            (">=", TokenKind::GtEq),
            ("&&", TokenKind::AndAnd),
            ("||", TokenKind::OrOr),
            ("&=", TokenKind::AmpEq),
            ("|=", TokenKind::PipeEq),
            ("^=", TokenKind::CaretEq),
            ("&", TokenKind::Amp),
            ("|", TokenKind::Pipe),
            ("^", TokenKind::Caret),
            ("~", TokenKind::Tilde),
            ("?", TokenKind::Question),
            ("(", TokenKind::LParen),
            (")", TokenKind::RParen),
            ("[", TokenKind::LBracket),
            ("]", TokenKind::RBracket),
            (",", TokenKind::Comma),
            (".", TokenKind::Dot),
            (":", TokenKind::Colon),
            (";", TokenKind::Semicolon),
            ("=", TokenKind::Assign),
            ("+", TokenKind::Plus),
            ("-", TokenKind::Minus),
            ("*", TokenKind::Star),
            ("/", TokenKind::Slash),
            ("%", TokenKind::Percent),
            ("!", TokenKind::Bang),
            ("<", TokenKind::Lt),
            (">", TokenKind::Gt),
        ];
        let (_, kind) = SYMBOLS.iter().find(|(text, _)| self.eat(text))?;
        Some(kind.clone())
    }

    /// Lexes a number. After an error the value is 0 so parsing could go on.
    fn number(&mut self) -> TokenKind {
        let start = self.pos;
        let (radix, base) = if self.eat("0x") {
            (16, "hexadecimal")
        } else if self.eat("0b") {
            (2, "binary")
        } else if self.eat("0o") {
            (8, "octal")
        } else {
            return self.decimal(start);
        };
        // Taking the whole word keeps `0b12` a single error.
        let digits = self.take_while(is_word_part).replace('_', "");
        if digits.is_empty() {
            self.error(start, "number has no digits");
            return TokenKind::Int(0);
        }
        if let Some(bad) = digits.chars().find(|c| !c.is_digit(radix)) {
            self.error(start, format!("invalid digit `{bad}` in a {base} number"));
            return TokenKind::Int(0);
        }
        self.integer(start, &digits, radix)
    }

    /// Lexes an integer or floating-point number in base ten.
    fn decimal(&mut self, start: usize) -> TokenKind {
        self.take_while(is_decimal_part);
        let mut is_float = false;
        if self.fraction_follows() {
            self.bump();
            self.take_while(is_decimal_part);
            is_float = true;
        }
        if self.exponent_follows() {
            self.bump();
            if matches!(self.peek(), Some('+' | '-')) {
                self.bump();
            }
            self.take_while(is_decimal_part);
            is_float = true;
        }
        // What is left of the word makes `12abc` a single error.
        if let Some(bad) = self.take_while(is_word_part).chars().next() {
            self.error(start, format!("invalid digit `{bad}` in a decimal number"));
            return TokenKind::Int(0);
        }

        let digits = self.text[start..self.pos].replace('_', "");
        if !is_float {
            return self.integer(start, &digits, 10);
        }
        match digits.parse::<f64>() {
            Ok(value) if value.is_finite() => TokenKind::Float(value, exact_digits(&digits)),
            _ => {
                self.error(start, "floating-point literal is too large");
                TokenKind::Float(0.0, None)
            }
        }
    }

    fn integer(&mut self, start: usize, digits: &str, radix: u32) -> TokenKind {
        match u128::from_str_radix(digits, radix) {
            Ok(value) => TokenKind::Int(value),
            Err(_) => {
                self.error(start, "integer literal is too large");
                TokenKind::Int(0)
            }
        }
    }

    fn exponent_follows(&self) -> bool {
        let mut rest = self.text[self.pos..].chars();
        matches!(rest.next(), Some('e' | 'E'))
            && match rest.next() {
                Some('+' | '-') => rest.next().is_some_and(|c| c.is_ascii_digit()),
                Some(c) => c.is_ascii_digit(),
                None => false,
            }
    }

    fn fraction_follows(&self) -> bool {
        let mut rest = self.text[self.pos..].chars();
        rest.next() == Some('.') && rest.next().is_some_and(|c| c.is_ascii_digit())
    }

    /// Lexes a string from its opening quote, or from the `}` that ends an
    /// interpolation, up to its closing quote or the next interpolation.
    fn string(&mut self, quote: char) -> TokenKind {
        let start = self.pos;
        let is_start = self.bump() == Some(quote);
        let mut value = String::new();
        loop {
            let at = self.pos;
            match self.peek() {
                None | Some('\n') => {
                    // A quote after a forgotten `}` seems to open a string.
                    let is_stray = std::mem::take(&mut self.stray_quote);
                    if !self.unclosed_interpolation() && !is_stray {
                        self.error(start, "unterminated string");
                    }
                    break;
                }
                Some(c) if c == quote => {
                    self.bump();
                    break;
                }
                Some('\\') => {
                    self.bump();
                    value.extend(self.escape(at));
                }
                Some('{') => {
                    self.bump();
                    let braces = 0;
                    self.interpolations
                        .push(Interpolation { at, braces, quote });
                    return if is_start {
                        TokenKind::StrStart(value)
                    } else {
                        TokenKind::StrMiddle(value)
                    };
                }
                Some(c) => {
                    self.bump();
                    value.push(c);
                }
            }
        }
        if is_start {
            TokenKind::Str(value)
        } else {
            TokenKind::StrEnd(value)
        }
    }

    /// Lexes `'a'`, where only a backslash has a meaning of its own.
    fn character(&mut self) -> TokenKind {
        let start = self.pos;
        self.bump();
        let inside = self.pos;
        let mut found = Vec::new();
        let mut is_valid = true;
        loop {
            let at = self.pos;
            match self.peek() {
                None | Some('\n') => {
                    let is_stray = std::mem::take(&mut self.stray_quote);
                    if !self.unclosed_interpolation() && !is_stray {
                        self.error(start, "unterminated `char`");
                    }
                    break;
                }
                Some('\'') => {
                    if is_valid && found.len() != 1 {
                        let written = self.text[inside..at].replace('"', "\\\"");
                        self.bump();
                        self.not_one_character(start, found.len(), &written);
                    } else {
                        self.bump();
                    }
                    break;
                }
                Some('\\') => {
                    self.bump();
                    let c = self.escape(at);
                    is_valid &= c.is_some();
                    found.extend(c);
                }
                Some(c) => {
                    self.bump();
                    found.push(c);
                }
            }
        }
        TokenKind::Char(found.first().copied().unwrap_or_default())
    }

    fn not_one_character(&mut self, start: usize, count: usize, written: &str) {
        let span = Span::new(start, self.pos);
        let error = if count == 0 {
            Diagnostic::error(span, "a `char` cannot be empty")
        } else {
            Diagnostic::error(span, "a `char` is a single character")
        };
        let help = format!("write text between double quotes, as in `\"{written}\"`");
        self.report(error.with_help(help));
    }

    /// Whether `b"text"` begins here. Inside an interpolation, a quote that nothing closes
    /// on its line more likely ends the string around a variable `b`.
    fn at_bytes(&self) -> bool {
        let Some(rest) = self.text[self.pos..].strip_prefix("b\"") else {
            return false;
        };
        let line = rest.split('\n').next().unwrap_or_default();
        self.interpolations.is_empty() || line.contains('"')
    }

    /// Lexes `b"text"`, where braces have no meaning.
    fn bytes(&mut self) -> TokenKind {
        let start = self.pos;
        self.bump();
        self.bump();
        let mut value = String::new();
        loop {
            let at = self.pos;
            match self.peek() {
                None | Some('\n') => {
                    let is_stray = std::mem::take(&mut self.stray_quote);
                    if !self.unclosed_interpolation() && !is_stray {
                        self.error(start, "unterminated string");
                    }
                    break;
                }
                Some('"') => {
                    self.bump();
                    break;
                }
                Some('\\') => {
                    self.bump();
                    value.extend(self.escape(at));
                }
                Some(c) => {
                    self.bump();
                    value.push(c);
                }
            }
        }
        TokenKind::Bytes(value)
    }

    /// Reports the innermost open interpolation, if any, and leaves them all.
    fn unclosed_interpolation(&mut self) -> bool {
        let Some(innermost) = self.interpolations.pop() else {
            return false;
        };
        self.interpolations.clear();
        let span = Span::new(innermost.at, innermost.at + 1);
        self.report(
            Diagnostic::error(span, "string interpolation is never closed").with_help(
                "close it with `}` on the same line, or write `\\{` for a literal brace",
            ),
        );
        true
    }

    /// Lexes a brace, which may be the one that ends an interpolation.
    fn brace(&mut self, is_open: bool) -> TokenKind {
        match self.interpolations.last_mut() {
            Some(innermost) if is_open => innermost.braces += 1,
            Some(innermost) if innermost.braces > 0 => innermost.braces -= 1,
            Some(innermost) => {
                let quote = innermost.quote;
                self.interpolations.pop();
                return self.string(quote);
            }
            None => {}
        }
        self.bump();
        if is_open {
            TokenKind::LBrace
        } else {
            TokenKind::RBrace
        }
    }

    /// Decodes an escape whose backslash, at `start`, was just consumed.
    fn escape(&mut self, start: usize) -> Option<char> {
        // Leave a line end for `string` to report as unterminated.
        let c = self.peek().filter(|c| *c != '\n')?;
        self.bump();
        match c {
            'n' => Some('\n'),
            'r' => Some('\r'),
            't' => Some('\t'),
            '0' => Some('\0'),
            '\\' | '"' | '\'' | '{' | '}' => Some(c),
            'u' => {
                let decoded = self.unicode_escape();
                if decoded.is_none() {
                    self.report(
                        Diagnostic::error(Span::new(start, self.pos), "invalid Unicode escape")
                            .with_help("write the code point in hexadecimal, as in `\\u{e9}`"),
                    );
                }
                decoded
            }
            _ => {
                self.error(start, format!("unknown escape `\\{c}`"));
                None
            }
        }
    }

    fn unicode_escape(&mut self) -> Option<char> {
        if !self.eat("{") {
            return None;
        }
        let digits = self.take_while(|c| c.is_ascii_hexdigit()).to_string();
        if !self.eat("}") {
            return None;
        }
        char::from_u32(u32::from_str_radix(&digits, 16).ok()?)
    }
}

fn is_blank(c: char) -> bool {
    matches!(c, ' ' | '\t')
}

fn is_word_start(c: char) -> bool {
    c == '_' || c.is_alphabetic()
}

fn is_decimal_part(c: char) -> bool {
    c == '_' || c.is_ascii_digit()
}

fn is_word_part(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}

/// The digits of a number such as `1.50e3`, as a whole number, and how many of them come after
/// the point. `None` if a `decimal` cannot hold them all.
fn exact_digits(text: &str) -> Option<(u128, u32)> {
    let (digits, exponent) = match text.split_once(['e', 'E']) {
        Some((digits, exponent)) => (digits, exponent.parse::<i64>().ok()?),
        None => (text, 0),
    };
    let after = digits.split_once('.').map_or(0, |(_, after)| after.len());
    let digits = digits.replace('.', "");
    let mut digits = digits.trim_start_matches('0');
    let mut scale = i64::try_from(after).ok()?.checked_sub(exponent)?;
    if digits.is_empty() {
        return Some((0, u32::try_from(scale.clamp(0, 38)).ok()?));
    }
    // Zeros at the end can go if there is no room for them.
    while digits.len() > 38 || scale > 38 {
        digits = digits.strip_suffix('0')?;
        scale -= 1;
    }
    let zeros = u32::try_from((-scale).max(0)).ok()?;
    if digits.len() + zeros as usize > 38 {
        return None;
    }
    let number = digits.parse::<u128>().ok()? * 10u128.pow(zeros);
    Some((number, u32::try_from(scale.max(0)).ok()?))
}
