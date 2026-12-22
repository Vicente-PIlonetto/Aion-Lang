//! Turns AION source text into tokens.

mod lexer;
mod token;

pub use aion_ast::Level;
pub use lexer::{LexOutput, lex, lex_at};
pub use token::{Token, TokenKind};
