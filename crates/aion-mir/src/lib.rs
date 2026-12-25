//! The representation between HIR and LLVM IR: what a function does with memory, as blocks that lead
//! to each other. `defer`, `try` and loops are plain edges there, so that a check follows every path
//! without knowing about them. Code is still made from the HIR. See ADR 0074.

mod build;
mod freed;

use std::collections::HashSet;

use aion_diagnostics::{Diagnostic, SourceFile, Span};
use aion_sema::hir::{LocalId, Program};

/// Finds mistakes with memory. Gives each with the index of its module, whose text is in `sources`.
pub fn check(program: &Program, sources: &[SourceFile]) -> Vec<(usize, Diagnostic)> {
    let mut found = Vec::new();
    for function in &program.functions {
        if function.is_native {
            continue;
        }
        let Some(body) = build::body(program, function) else {
            continue;
        };
        let problems = freed::check(function, &body, &sources[function.module]);
        found.extend(
            problems
                .into_iter()
                .map(|problem| (function.module, problem)),
        );
    }
    // Each version of a function for other types has the same mistakes.
    let mut seen = HashSet::new();
    found.retain(|(module, problem)| {
        seen.insert((*module, problem.span.start, problem.message.clone()))
    });
    found.sort_by_key(|(module, problem)| (*module, problem.span.start));
    found
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct BlockId(usize);

/// A function. It begins with the first block.
#[derive(Debug, Default)]
struct Body {
    blocks: Vec<Block>,
    /// How many variables there are. The first are those of the function, with the same numbers.
    locals: usize,
    /// Those whose value is followed: pointers and views that only the function itself changes.
    followed: Vec<bool>,
}

/// Statements that run one after the other. Then one of the next blocks runs, or the function ends if
/// there are none.
#[derive(Debug, Default)]
struct Block {
    statements: Vec<Statement>,
    next: Vec<BlockId>,
}

#[derive(Debug)]
struct Statement {
    kind: Action,
    span: Span,
}

/// All variables in these are followed.
#[derive(Debug)]
enum Action {
    /// Gives a variable a value.
    Assign(LocalId, Value),
    /// Reads or changes what a variable leads to.
    Use(LocalId),
    /// Gives the memory back that a variable leads to.
    Free(LocalId),
    /// Stores the value of a variable where it is not followed, or gives it to a function.
    Give(LocalId),
    Return(Value),
}

/// Where a pointer or view leads to.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Value {
    /// Into the memory that this variable leads to.
    Same(LocalId),
    /// To this variable, or a part of it.
    Variable(LocalId),
    /// To memory from `alloc`.
    Alloc,
    /// To anything else.
    Other,
    Null,
}
