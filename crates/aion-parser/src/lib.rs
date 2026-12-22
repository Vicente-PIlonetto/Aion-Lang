//! Turns tokens into a syntax tree. The grammar is specified in
//! `docs/grammar/aion-v0.1.ebnf`; keep the two in step.

mod parser;

pub use parser::parse;
