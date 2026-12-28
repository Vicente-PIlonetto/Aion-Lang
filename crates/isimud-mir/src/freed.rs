//! Finds memory that is used after it was freed, freed twice or never freed, and addresses of variables
//! that are gone.
//!
//! What is known belongs to the memory, not to the variable: variables that lead to the same memory have
//! the same `Id`. What is wrong on every path is an error, and what is on some is a warning.

use std::collections::{BTreeMap, HashMap, VecDeque};

use isimud_diagnostics::{Diagnostic, SourceFile, Span};
use isimud_sema::hir::{Function, LocalId};

use crate::{Action, BlockId, Body, Value};

/// Some memory. Each only stands for one place at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Id {
    /// What a parameter led to at first.
    Parameter(usize),
    /// What this statement of a block gave.
    Statement(usize, usize),
    /// What a variable, and those with it, lead to when this block begins, as the paths to it differ.
    Joined(usize, usize),
    /// A variable of the function.
    Variable(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Freed {
    No,
    OnSomePaths,
    Yes,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Fact {
    id: Id,
    freed: Freed,
    /// The first place that freed it.
    place: Option<Span>,
}

impl Fact {
    fn new(id: Id) -> Self {
        Self {
            id,
            freed: Freed::No,
            place: None,
        }
    }
}

/// What is known about each variable. `None` if it is null, or has no value yet.
type State = Vec<Option<Fact>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Use,
    Free,
    /// Goes to a function or somewhere else.
    Give,
}

/// What the paths to a place found there.
struct Mistake {
    local: LocalId,
    /// Whether this happens however the program gets there.
    is_certain: bool,
    is_wrong: bool,
    place: Option<Span>,
}

pub(crate) fn check(function: &Function, body: &Body, source: &SourceFile) -> Vec<Diagnostic> {
    let states = states(function, body);
    let mut mistakes = BTreeMap::new();
    let mut problems = Vec::new();
    for (index, state) in states.into_iter().enumerate() {
        let Some(mut state) = state else { continue };
        for (at, statement) in body.blocks[index].statements.iter().enumerate() {
            let (kind, local) = match statement.kind {
                Action::Use(local) => (Kind::Use, local),
                Action::Free(local) => (Kind::Free, local),
                Action::Give(local) => (Kind::Give, local),
                Action::Return(value) => {
                    problems.extend(gone(function, value, &state, statement.span));
                    let Value::Same(local) = value else { continue };
                    (Kind::Give, local)
                }
                Action::Touch(..) | Action::Lend { .. } | Action::Keep { .. } => continue,
                Action::Assign(..) => {
                    step(&mut state, &statement.kind, statement.span, (index, at));
                    continue;
                }
            };
            let fact = state[local.0];
            let freed = fact.map_or(Freed::No, |fact| fact.freed);
            // A block that was copied, as those of `defer`, can be wrong in one of the copies only.
            let key = (statement.span.start, statement.span.end, kind);
            let mistake = mistakes.entry(key).or_insert(Mistake {
                local,
                is_certain: true,
                is_wrong: false,
                place: None,
            });
            mistake.is_certain &= freed == Freed::Yes;
            mistake.is_wrong |= freed != Freed::No;
            mistake.place = mistake.place.or(fact.and_then(|fact| fact.place));
            step(&mut state, &statement.kind, statement.span, (index, at));
        }
    }
    for ((start, end, kind), mistake) in mistakes {
        let name = &function
            .locals
            .get(mistake.local.0)
            .map(|local| &local.name);
        let (true, Some(name), Some(place)) = (mistake.is_wrong, name, mistake.place) else {
            continue;
        };
        if !name.is_empty() {
            let line = source.location(place.start).line;
            let span = Span::new(start, end);
            problems.push(describe(kind, mistake.is_certain, name, line, span));
        }
    }
    problems.extend(never_freed(function, body));
    problems
}

fn describe(kind: Kind, is_certain: bool, name: &str, line: usize, span: Span) -> Diagnostic {
    match (kind, is_certain) {
        (Kind::Use, true) => {
            Diagnostic::error(span, format!("`{name}` is used after its memory was freed"))
                .with_help(format!("it was freed in line {line}"))
        }
        (Kind::Free, true) => {
            Diagnostic::error(span, format!("the memory of `{name}` is freed twice"))
                .with_help(format!("it was freed in line {line}"))
        }
        // Whoever gets it may not use it.
        (Kind::Use | Kind::Give, _) => {
            let message = format!("`{name}` may be used after its memory was freed");
            let help = if is_certain {
                format!("it was freed in line {line}")
            } else {
                format!("line {line} can free it before")
            };
            Diagnostic::warning(span, message).with_help(help)
        }
        (Kind::Free, false) => {
            let message = format!("the memory of `{name}` may be freed twice");
            Diagnostic::warning(span, message).with_help(format!("line {line} can free it before"))
        }
    }
}

/// The error for returning the address of a variable of the function.
fn gone(function: &Function, value: Value, state: &State, span: Span) -> Option<Diagnostic> {
    let id = match value {
        Value::Variable(local) => Id::Variable(local.0),
        Value::Same(local) => state[local.0]?.id,
        _ => return None,
    };
    let Id::Variable(variable) = id else {
        return None;
    };
    let name = &function.locals[variable].name;
    let message =
        format!("`{name}` is gone when the function returns, so its address leads nowhere");
    let help = "return its value, or take memory with `memory.alloc`";
    (!name.is_empty()).then(|| Diagnostic::error(span, message).with_help(help))
}

/// What is known when each block begins. `None` for those that no path reaches.
fn states(function: &Function, body: &Body) -> Vec<Option<State>> {
    let mut first: State = vec![None; body.locals];
    for (index, fact) in first.iter_mut().enumerate().take(function.param_count) {
        *fact = body.followed[index].then_some(Fact::new(Id::Parameter(index)));
    }
    let mut states = vec![None; body.blocks.len()];
    states[0] = Some(first);
    let mut waiting = VecDeque::from([BlockId(0)]);
    let mut is_waiting = vec![false; body.blocks.len()];
    while let Some(BlockId(index)) = waiting.pop_front() {
        is_waiting[index] = false;
        let block = &body.blocks[index];
        let Some(mut state) = states[index].clone() else {
            continue;
        };
        for (at, statement) in block.statements.iter().enumerate() {
            step(&mut state, &statement.kind, statement.span, (index, at));
        }
        for next in &block.next {
            let has_changed = match &mut states[next.0] {
                Some(known) => join(known, &state, next.0),
                unknown => {
                    *unknown = Some(state.clone());
                    true
                }
            };
            if has_changed && !std::mem::replace(&mut is_waiting[next.0], true) {
                waiting.push_back(*next);
            }
        }
    }
    states
}

/// Changes what is known as a statement does. `at` is its block and its place there.
fn step(state: &mut State, action: &Action, span: Span, at: (usize, usize)) {
    let same = |state: &State, local: LocalId| state[local.0].map(|fact| fact.id);
    match action {
        Action::Assign(local, value) => {
            state[local.0] = match value {
                Value::Same(other) => state[other.0],
                Value::Variable(variable) => Some(Fact::new(Id::Variable(variable.0))),
                Value::Null => None,
                Value::Alloc | Value::Lent(_) | Value::Other => {
                    let id = Id::Statement(at.0, at.1);
                    // In a loop, others can still have what it gave before.
                    forget(state, id);
                    Some(Fact::new(id))
                }
            };
        }
        Action::Free(local) => {
            let Some(id) = same(state, *local) else {
                return;
            };
            for fact in state.iter_mut().flatten().filter(|fact| fact.id == id) {
                fact.freed = Freed::Yes;
                fact.place = Some(span);
            }
        }
        Action::Use(local) => {
            // One mistake is told once, and not at each use that follows.
            let Some(id) = same(state, *local) else {
                return;
            };
            for fact in state.iter_mut().flatten().filter(|fact| fact.id == id) {
                fact.freed = Freed::No;
                fact.place = None;
            }
        }
        Action::Give(_)
        | Action::Return(_)
        | Action::Touch(..)
        | Action::Lend { .. }
        | Action::Keep { .. } => {}
    }
}

fn forget(state: &mut State, id: Id) {
    for fact in state.iter_mut() {
        if fact.is_some_and(|fact| fact.id == id) {
            *fact = None;
        }
    }
}

/// Adds what another path to a block knows. Returns whether that changed anything.
fn join(known: &mut State, other: &State, block: usize) -> bool {
    let mut has_changed = false;
    // Variables that led to the same memory on both paths still do. The first of them names it.
    let mut firsts = HashMap::new();
    for (index, (fact, other)) in known.iter_mut().zip(other).enumerate() {
        if fact.is_none() && other.is_none() {
            continue;
        }
        let ids = [*fact, *other].map(|fact| fact.map(|fact| fact.id));
        // Another variable can still have what this block joined in an earlier round.
        let is_older = |id| matches!(id, Id::Joined(at, _) if at == block);
        let id = match ids {
            [Some(id), Some(same)] if id == same && !is_older(id) => id,
            [Some(_), Some(_)] => Id::Joined(block, *firsts.entry(ids).or_insert(index)),
            _ => Id::Joined(block, index),
        };
        let freed = [*fact, *other].map(|fact| fact.map_or(Freed::No, |fact| fact.freed));
        let places = [*fact, *other].map(|fact| fact.and_then(|fact| fact.place));
        let joined = Fact {
            id,
            freed: match freed {
                [freed, same] if freed == same => freed,
                _ => Freed::OnSomePaths,
            },
            place: places.into_iter().flatten().min_by_key(|place| place.start),
        };
        if *fact != Some(joined) {
            *fact = Some(joined);
            has_changed = true;
        }
    }
    has_changed
}

/// Warnings for memory in variables that nothing frees, returns, stores or passes on, on any path.
fn never_freed(function: &Function, body: &Body) -> Vec<Diagnostic> {
    // Variables that got their value from each other have the same root.
    let mut roots: Vec<_> = (0..body.locals).collect();
    fn root(roots: &mut [usize], mut at: usize) -> usize {
        while roots[at] != at {
            roots[at] = roots[roots[at]];
            at = roots[at];
        }
        at
    }
    let statements = || body.blocks.iter().flat_map(|block| &block.statements);
    for statement in statements() {
        if let Action::Assign(to, Value::Same(from)) = statement.kind {
            let (to, from) = (root(&mut roots, to.0), root(&mut roots, from.0));
            roots[to] = from;
        }
    }
    let mut is_given = vec![false; body.locals];
    for statement in statements() {
        if let Action::Free(local) | Action::Give(local) | Action::Return(Value::Same(local)) =
            statement.kind
        {
            is_given[root(&mut roots, local.0)] = true;
        }
    }
    let mut problems = Vec::new();
    for statement in statements() {
        let Action::Assign(local, Value::Alloc) = statement.kind else {
            continue;
        };
        let name = function.locals.get(local.0).map_or("", |local| &local.name);
        if name.is_empty() || is_given[root(&mut roots, local.0)] {
            continue;
        }
        let message = format!("nothing frees the memory of `{name}`");
        let help = format!("write `defer unsafe {{ memory.free({name}) }}` after it");
        problems.push(Diagnostic::warning(statement.span, message).with_help(help));
    }
    problems
}
