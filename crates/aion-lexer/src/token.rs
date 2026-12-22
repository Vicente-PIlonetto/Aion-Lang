use aion_diagnostics::Span;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
    /// Whether a line break separates this token from the previous one.
    /// Statements may end at a line break, so the parser needs to know.
    pub newline_before: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    Ident(String),
    Int(u64),
    /// A string literal with its escapes already decoded.
    Str(String),
    /// A keyword of the planned language that is not implemented yet.
    Reserved(&'static str),

    Namespace,
    Import,
    Fn,
    Let,
    Var,
    Return,
    If,
    Else,
    While,
    Loop,
    Break,
    Continue,
    True,
    False,

    LParen,
    RParen,
    LBrace,
    RBrace,
    Comma,
    Dot,
    Colon,
    Semicolon,
    Arrow,
    Assign,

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
    AndAnd,
    OrOr,

    Eof,
}

/// Keywords set aside now so that adding their features later does not break
/// programs that used them as names.
const RESERVED: &[&str] = &[
    "abstract",
    "any",
    "as",
    "async",
    "await",
    "borrow",
    "catch",
    "class",
    "comptime",
    "const",
    "constructor",
    "defer",
    "destructor",
    "enum",
    "export",
    "extern",
    "file",
    "finally",
    "for",
    "in",
    "include",
    "interface",
    "internal",
    "macro",
    "match",
    "move",
    "never",
    "null",
    "private",
    "protected",
    "public",
    "self",
    "static",
    "struct",
    "super",
    "throw",
    "trait",
    "try",
    "type",
    "union",
    "unsafe",
];

impl TokenKind {
    pub(crate) fn from_word(word: &str) -> TokenKind {
        match word {
            "namespace" => TokenKind::Namespace,
            "import" => TokenKind::Import,
            "fn" => TokenKind::Fn,
            "let" => TokenKind::Let,
            "var" => TokenKind::Var,
            "return" => TokenKind::Return,
            "if" => TokenKind::If,
            "else" => TokenKind::Else,
            "while" => TokenKind::While,
            "loop" => TokenKind::Loop,
            "break" => TokenKind::Break,
            "continue" => TokenKind::Continue,
            "true" => TokenKind::True,
            "false" => TokenKind::False,
            _ => match RESERVED.iter().find(|r| **r == word) {
                Some(reserved) => TokenKind::Reserved(reserved),
                None => TokenKind::Ident(word.to_string()),
            },
        }
    }

    /// How error messages refer to this token.
    pub fn describe(&self) -> String {
        let text = match self {
            TokenKind::Ident(name) => return format!("name `{name}`"),
            TokenKind::Int(_) => return "an integer".to_string(),
            TokenKind::Str(_) => return "a string".to_string(),
            TokenKind::Eof => return "end of file".to_string(),
            TokenKind::Reserved(word) => word,
            TokenKind::Namespace => "namespace",
            TokenKind::Import => "import",
            TokenKind::Fn => "fn",
            TokenKind::Let => "let",
            TokenKind::Var => "var",
            TokenKind::Return => "return",
            TokenKind::If => "if",
            TokenKind::Else => "else",
            TokenKind::While => "while",
            TokenKind::Loop => "loop",
            TokenKind::Break => "break",
            TokenKind::Continue => "continue",
            TokenKind::True => "true",
            TokenKind::False => "false",
            TokenKind::LParen => "(",
            TokenKind::RParen => ")",
            TokenKind::LBrace => "{",
            TokenKind::RBrace => "}",
            TokenKind::Comma => ",",
            TokenKind::Dot => ".",
            TokenKind::Colon => ":",
            TokenKind::Semicolon => ";",
            TokenKind::Arrow => "->",
            TokenKind::Assign => "=",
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
            TokenKind::AndAnd => "&&",
            TokenKind::OrOr => "||",
        };
        format!("`{text}`")
    }
}
