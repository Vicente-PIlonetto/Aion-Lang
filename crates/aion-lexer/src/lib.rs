//! Turns AION source text into tokens.

mod language;
mod lexer;
mod token;

pub use aion_ast::Level;
pub use language::Language;
pub use lexer::{LexOutput, lex, lex_at};
pub use token::{Token, TokenKind};
