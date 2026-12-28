//! Turns Isimud source text into tokens.

mod language;
mod lexer;
mod token;

pub use isimud_ast::Level;
pub use isimud_diagnostics::Language;
pub use language::ReservedWords;
pub use lexer::{LexOutput, lex, lex_at};
pub use token::{Token, TokenKind};
