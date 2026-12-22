//! Source files, spans and human-readable error messages.

mod render;
mod source;

pub use render::{Diagnostic, json_string};
pub use source::{Location, SourceFile, Span};
