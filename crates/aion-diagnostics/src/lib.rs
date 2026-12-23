//! Source files, spans and human-readable error messages.

pub mod json;
mod render;
mod source;

pub use render::{Diagnostic, json_string};
pub use source::{Location, SourceFile, Span};
