//! Name resolution and type checking: syntax tree in, checked program out.

mod check;
pub mod hir;

pub use check::{Module, check, check_library};
