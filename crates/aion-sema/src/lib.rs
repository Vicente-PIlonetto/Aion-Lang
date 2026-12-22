//! Name resolution and type checking: syntax tree in, checked program out.

mod bare;
mod check;
pub mod hir;

pub use bare::check_bare;
pub use check::{Completion, MARKER, Module, check, check_library, complete};
