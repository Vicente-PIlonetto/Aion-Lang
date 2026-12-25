//! Source files, spans and human-readable error messages.

pub mod json;
mod render;
mod source;
mod translations;

pub use render::{Diagnostic, Severity, json_string};
pub use source::{Location, SourceFile, Span};
pub use translations::{Language, translate};
