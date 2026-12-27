//! Name resolution and type checking: syntax tree in, checked program out.

mod bare;
mod check;
pub mod hir;

pub use bare::check_bare;
pub use check::{
    BUILTIN_FUNCTIONS, BUILTINS, Completion, FIELDS_DETAIL, Facts, Kind, Known, MARKER, Module,
    PYTHON, PYTHON_MODULES, Place, STRING_METHODS, STRINGS, TEST_PREFIX, Use, Variable, Version,
    check, check_library, check_tests, complete, facts, tests, uses,
};
