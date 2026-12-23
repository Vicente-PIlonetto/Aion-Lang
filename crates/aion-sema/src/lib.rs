//! Name resolution and type checking: syntax tree in, checked program out.

mod bare;
mod check;
pub mod hir;

pub use bare::check_bare;
pub use check::{
    BUILTIN_FUNCTIONS, BUILTINS, Completion, FIELDS_DETAIL, MARKER, Module, STRING_METHODS,
    STRINGS, TEST_PREFIX, Use, check, check_library, check_tests, complete, tests, uses,
};
