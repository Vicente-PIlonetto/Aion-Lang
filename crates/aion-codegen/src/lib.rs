//! Generates LLVM IR as text. See ADR 0001 for why text and not the LLVM API.

mod llvm;
mod units;

pub use llvm::{TEST_PASSED, Target, generate, generate_units};
