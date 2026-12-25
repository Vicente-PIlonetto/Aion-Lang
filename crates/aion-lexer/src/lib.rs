//! Turns AION source text into tokens.

mod language;
mod lexer;
mod token;

pub use aion_ast::Level;
pub use aion_diagnostics::Language;
pub use language::ReservedWords;
pub use lexer::{LexOutput, lex, lex_at};
pub use token::{Token, TokenKind};
