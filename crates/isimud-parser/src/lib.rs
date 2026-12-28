//! Turns tokens into a syntax tree. The grammar is specified in
//! `docs/grammar/isimud.ebnf`; keep the two in step.

mod parser;

pub use parser::{parse, parse_library, parse_partly};
