//! Name resolution and type checking: syntax tree in, checked program out.

mod bare;
mod check;
pub mod hir;

pub use bare::check_bare;
pub use check::{
    BUILTIN_FUNCTIONS, BUILTINS, Completion, MARKER, Module, STRING_METHODS, STRINGS, check,
    check_library, complete,
};
