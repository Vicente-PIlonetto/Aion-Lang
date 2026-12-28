use isimud_diagnostics::Span;

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
    /// Whether a line break separates this token from the previous one.
    /// Statements may end at a line break, so the parser needs to know.
    pub newline_before: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Ident(String),
    Int(u128),
    /// Also with its exact digits and how many of them come after the point, unless there are more
    /// than a `decimal` holds.
    Float(f64, Option<(u128, u32)>),
    /// A string literal with its escapes already decoded.
    Str(String),
    /// `'a'`, which files at the high level do not have.
    Char(char),
    /// `b"text"`, with its escapes already decoded.
    Bytes(String),
    /// The parts of an interpolated string, `"start{a}middle{b}end"`. The tokens
    /// of each value come between them.
    StrStart(String),
    StrMiddle(String),
    StrEnd(String),
    /// A keyword of the planned language that is not implemented yet.
    Reserved(&'static str),

    Namespace,
    Import,
    As,
    Public,
    Private,
    Struct,
    Enum,
    Interface,
    Protected,
    Const,
    Abstract,
    Class,
    Match,
    Fn,
    Let,
    Var,
    Return,
    If,
    Else,
    While,
    Loop,
    For,
    In,
    Break,
    Continue,
    True,
    False,

    LParen,
    RParen,
    LBracket,
    RBracket,
    LBrace,
    RBrace,
    Comma,
    Dot,
    DotDot,
    DotDotEq,
    Colon,
    Semicolon,
    Arrow,
    FatArrow,
    Assign,
    PlusEq,
    MinusEq,
    StarEq,
    SlashEq,
    /// Only in high-level files, where it is not a comment.
    SlashSlash,
    SlashSlashEq,
    PercentEq,

    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Bang,
    EqEq,
    BangEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    /// `&`, which gives the address of a variable, or the bits that two numbers share.
    Amp,
    AmpEq,
    Pipe,
    PipeEq,
    Caret,
    CaretEq,
    Tilde,
    /// `?`
    Question,
    AndAnd,
    OrOr,
    And,
    Or,
    Not,
    Elif,
    Pass,
    Try,
    /// `Catch` and `Throw` in high-level files.
    Except,
    Raise,
    Catch,
    Finally,
    Throw,
    Throws,
    Null,
    Unsafe,
    Defer,
    Extern,
    Async,
    Await,

    /// Only in high-level files: more indentation than the line before.
    Indent,
    /// Closes an `Indent`. Covers the last token inside it.
    Dedent,
    Eof,
}

/// Keywords set aside now so that adding their features later does not break
/// programs that used them as names.
const RESERVED: &[&str] = &[
    "borrow",
    "comptime",
    "constructor",
    "destructor",
    "export",
    "file",
    "include",
    "internal",
    "macro",
    "move",
    "never",
    "static",
    "trait",
    "type",
    "union",
];

impl TokenKind {
    /// Whether a word sets the level of a file, as in `levelDefine: low`.
    pub fn is_level_keyword(word: &str) -> bool {
        matches!(
            word,
            "levelDefine"
                | "level_define"
                | "LevelDefine"
                | "defineLevel"
                | "define_level"
                | "DefineLevel"
        )
    }

    pub(crate) fn from_word(word: &str) -> TokenKind {
        match word {
            "namespace" => TokenKind::Namespace,
            "import" => TokenKind::Import,
            "as" => TokenKind::As,
            "public" => TokenKind::Public,
            "private" => TokenKind::Private,
            "struct" => TokenKind::Struct,
            "enum" => TokenKind::Enum,
            "interface" => TokenKind::Interface,
            "protected" => TokenKind::Protected,
            "const" => TokenKind::Const,
            "abstract" => TokenKind::Abstract,
            "class" => TokenKind::Class,
            "match" => TokenKind::Match,
            "fn" => TokenKind::Fn,
            "let" => TokenKind::Let,
            "var" => TokenKind::Var,
            "return" => TokenKind::Return,
            "if" => TokenKind::If,
            "else" => TokenKind::Else,
            "while" => TokenKind::While,
            "loop" => TokenKind::Loop,
            "for" => TokenKind::For,
            "in" => TokenKind::In,
            "break" => TokenKind::Break,
            "continue" => TokenKind::Continue,
            "true" => TokenKind::True,
            "and" => TokenKind::And,
            "or" => TokenKind::Or,
            "not" => TokenKind::Not,
            "elif" => TokenKind::Elif,
            "pass" => TokenKind::Pass,
            "try" => TokenKind::Try,
            "except" => TokenKind::Except,
            "raise" => TokenKind::Raise,
            "catch" => TokenKind::Catch,
            "finally" => TokenKind::Finally,
            "throw" => TokenKind::Throw,
            "throws" => TokenKind::Throws,
            "false" => TokenKind::False,
            "null" => TokenKind::Null,
            "unsafe" => TokenKind::Unsafe,
            "defer" => TokenKind::Defer,
            "extern" => TokenKind::Extern,
            "async" => TokenKind::Async,
            "await" => TokenKind::Await,
            _ => match RESERVED.iter().find(|r| **r == word) {
                Some(reserved) => TokenKind::Reserved(reserved),
                None => TokenKind::Ident(word.to_string()),
            },
        }
    }

    /// Whether this is a word that only statements and declarations begin with,
    /// so it never belongs to an expression.
    pub(crate) fn starts_statement(&self) -> bool {
        matches!(
            self,
            TokenKind::Namespace
                | TokenKind::Import
                | TokenKind::Public
                | TokenKind::Private
                | TokenKind::Struct
                | TokenKind::Enum
                | TokenKind::Interface
                | TokenKind::Abstract
                | TokenKind::Class
                | TokenKind::Fn
                | TokenKind::Let
                | TokenKind::Var
                | TokenKind::Return
                | TokenKind::If
                | TokenKind::Elif
                | TokenKind::Else
                | TokenKind::While
                | TokenKind::Loop
                | TokenKind::For
                | TokenKind::Match
                | TokenKind::Break
                | TokenKind::Continue
                | TokenKind::Pass
                | TokenKind::Try
                | TokenKind::Except
                | TokenKind::Raise
                | TokenKind::Catch
                | TokenKind::Throw
                | TokenKind::Unsafe
                | TokenKind::Defer
                | TokenKind::Extern
        )
    }

    /// The reserved word that this is, if it is one.
    pub fn word(&self) -> Option<String> {
        if matches!(self, TokenKind::Ident(_)) {
            return None;
        }
        if let TokenKind::Reserved(word) = self {
            return Some(word.to_string());
        }
        let shown = self.describe();
        let word = shown.strip_prefix('`')?.strip_suffix('`')?;
        word.starts_with(|c: char| c.is_ascii_alphabetic())
            .then(|| word.to_string())
    }

    /// How error messages refer to this token.
    pub fn describe(&self) -> String {
        let text = match self {
            TokenKind::Ident(name) => return format!("name `{name}`"),
            TokenKind::Int(_) => return "an integer".to_string(),
            TokenKind::Float(..) => return "a floating-point number".to_string(),
            TokenKind::Str(_) | TokenKind::StrStart(_) => return "a string".to_string(),
            TokenKind::Bytes(_) => return "text as bytes".to_string(),
            TokenKind::Char(_) => return "a `char`".to_string(),
            // What the source shows where these begin.
            TokenKind::StrMiddle(_) | TokenKind::StrEnd(_) => "}",
            TokenKind::Eof => return "end of file".to_string(),
            TokenKind::Indent => return "an indented line".to_string(),
            TokenKind::Dedent => return "the end of the block".to_string(),
            TokenKind::Reserved(word) => word,
            TokenKind::Namespace => "namespace",
            TokenKind::Import => "import",
            TokenKind::As => "as",
            TokenKind::Public => "public",
            TokenKind::Private => "private",
            TokenKind::Struct => "struct",
            TokenKind::Enum => "enum",
            TokenKind::Interface => "interface",
            TokenKind::Protected => "protected",
            TokenKind::Const => "const",
            TokenKind::Abstract => "abstract",
            TokenKind::Class => "class",
            TokenKind::Match => "match",
            TokenKind::Fn => "fn",
            TokenKind::Let => "let",
            TokenKind::Var => "var",
            TokenKind::Return => "return",
            TokenKind::If => "if",
            TokenKind::Else => "else",
            TokenKind::While => "while",
            TokenKind::Loop => "loop",
            TokenKind::For => "for",
            TokenKind::In => "in",
            TokenKind::Break => "break",
            TokenKind::Continue => "continue",
            TokenKind::True => "true",
            TokenKind::False => "false",
            TokenKind::Null => "null",
            TokenKind::Unsafe => "unsafe",
            TokenKind::Defer => "defer",
            TokenKind::Extern => "extern",
            TokenKind::Async => "async",
            TokenKind::Await => "await",
            TokenKind::LParen => "(",
            TokenKind::RParen => ")",
            TokenKind::LBracket => "[",
            TokenKind::RBracket => "]",
            TokenKind::LBrace => "{",
            TokenKind::RBrace => "}",
            TokenKind::Comma => ",",
            TokenKind::Dot => ".",
            TokenKind::DotDot => "..",
            TokenKind::DotDotEq => "..=",
            TokenKind::Colon => ":",
            TokenKind::Semicolon => ";",
            TokenKind::Arrow => "->",
            TokenKind::FatArrow => "=>",
            TokenKind::Assign => "=",
            TokenKind::PlusEq => "+=",
            TokenKind::MinusEq => "-=",
            TokenKind::StarEq => "*=",
            TokenKind::SlashEq => "/=",
            TokenKind::SlashSlash => "//",
            TokenKind::SlashSlashEq => "//=",
            TokenKind::PercentEq => "%=",
            TokenKind::Plus => "+",
            TokenKind::Minus => "-",
            TokenKind::Star => "*",
            TokenKind::Slash => "/",
            TokenKind::Percent => "%",
            TokenKind::Bang => "!",
            TokenKind::EqEq => "==",
            TokenKind::BangEq => "!=",
            TokenKind::Lt => "<",
            TokenKind::LtEq => "<=",
            TokenKind::Gt => ">",
            TokenKind::GtEq => ">=",
            TokenKind::Amp => "&",
            TokenKind::AmpEq => "&=",
            TokenKind::Pipe => "|",
            TokenKind::PipeEq => "|=",
            TokenKind::Caret => "^",
            TokenKind::CaretEq => "^=",
            TokenKind::Tilde => "~",
            TokenKind::Question => "?",
            TokenKind::AndAnd => "&&",
            TokenKind::OrOr => "||",
            TokenKind::And => "and",
            TokenKind::Or => "or",
            TokenKind::Not => "not",
            TokenKind::Elif => "elif",
            TokenKind::Pass => "pass",
            TokenKind::Try => "try",
            TokenKind::Except => "except",
            TokenKind::Raise => "raise",
            TokenKind::Catch => "catch",
            TokenKind::Finally => "finally",
            TokenKind::Throw => "throw",
            TokenKind::Throws => "throws",
        };
        format!("`{text}`")
    }
}
