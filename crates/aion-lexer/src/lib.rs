//! Turns AION source text into tokens.

mod lexer;
mod token;

pub use lexer::{LexOutput, lex};
pub use token::{Token, TokenKind};
