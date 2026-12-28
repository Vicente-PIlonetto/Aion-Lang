//! Finds owners that are used after they were given away, and changes to what a loan still needs.
//!
//! What was moved is followed forwards. So is what each loan is of: the variables that keep it, and the
//! loans it was made from. A loan only matters while something can still use it, which is found
//! backwards.

use std::collections::{BTreeMap, VecDeque};

use isimud_diagnostics::{Diagnostic, SourceFile, Span};
use isimud_sema::hir::{Function, LocalId};

use crate::{Action, BlockId, Body, Statement, Touch};

/// The variables that a loan is of.
type Sources = BTreeMap<usize, Lent>;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Lent {
    can_change: bool,
    place: Span,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Moved {
    is_certain: bool,
    place: Span,
}

#[derive(Debug, Clone, Default, PartialEq)]
struct State {
    moved: BTreeMap<usize, Moved>,
    loans: BTreeMap<usize, Sources>,
}

/// The loans that something can still use, with the place of the next use.
type Live = BTreeMap<usize, Span>;

pub(crate) fn check(function: &Function, body: &Body, source: &SourceFile) -> Vec<Diagnostic> {
    if !body.has_owners {
        return Vec::new();
    }
    if body.is_too_large {
        let message = "this function is too large to follow its owners";
        let problem = Diagnostic::error(function.name_span, message);
        return vec![problem.with_help("make several of it")];
    }
    let live = live(body);
    let states = states(body, &live);
    let mut problems = BTreeMap::new();
    for (index, state) in states.into_iter().enumerate() {
        let Some(mut state) = state else { continue };
        let statements = &body.blocks[index].statements;
        // What can be used after each statement.
        let mut needed = vec![Live::new(); statements.len()];
        let mut after = live[index].clone();
        for (at, statement) in statements.iter().enumerate().rev() {
            needed[at].clone_from(&after);
            before(&mut after, &statement.kind, statement.span);
        }
        for (statement, needed) in statements.iter().zip(&needed) {
            let found = conflict(function, &state, statement, needed, source)
                .or_else(|| moved_before(function, &state, statement, source));
            if let Some(problem) = found {
                // The first is enough, also of the copies that `defer` makes of a block.
                let place = (problem.span.start, problem.span.end);
                problems.entry(place).or_insert(problem);
            }
            step(&mut state, &statement.kind, statement.span);
        }
    }
    problems.into_values().collect()
}

fn line(source: &SourceFile, span: Span) -> usize {
    source.location(span.start).line
}

fn name(function: &Function, local: usize) -> &str {
    let found = function.locals.get(local);
    found.map_or("", |local| local.name.as_str())
}

/// The variable that a statement needs to have its value.
fn needs(action: &Action) -> Option<LocalId> {
    match action {
        Action::Touch(local, Touch::Look | Touch::Change | Touch::Move) => Some(*local),
        Action::Lend { from, .. } => *from,
        _ => None,
    }
}

fn moved_before(
    function: &Function,
    state: &State,
    statement: &Statement,
    source: &SourceFile,
) -> Option<Diagnostic> {
    let local = needs(&statement.kind)?.0;
    let moved = state.moved.get(&local)?;
    let name = name(function, local);
    let line = line(source, moved.place);
    let (message, help) = if moved.is_certain {
        (
            format!("`{name}` was given away and cannot be used"),
            format!("it was given away in line {line}"),
        )
    } else {
        (
            format!("`{name}` may have been given away and cannot be used"),
            format!("line {line} can give it away before"),
        )
    };
    Some(Diagnostic::error(statement.span, message).with_help(help))
}

/// A loan that something still uses, and that a statement would break.
fn conflict(
    function: &Function,
    state: &State,
    statement: &Statement,
    needed: &Live,
    source: &SourceFile,
) -> Option<Diagnostic> {
    let (local, touch, new) = match &statement.kind {
        Action::Touch(local, touch) => (local.0, *touch, None),
        Action::Lend {
            to,
            from: Some(from),
            can_change,
        } => {
            let touch = if *can_change {
                Touch::Change
            } else {
                Touch::Look
            };
            (from.0, touch, Some(to.0))
        }
        _ => return None,
    };
    let is_kept = |loan: usize| loan < function.locals.len();
    if !is_kept(local) && touch == Touch::Change && new.is_none() {
        return twice(function, state, local, needed, statement.span);
    }
    let broken = |(loan, sources): (&usize, &Sources)| {
        // An argument only changes what it lends once the function is called.
        let lent = sources.get(&local)?;
        let can_change = lent.can_change && is_kept(*loan);
        let next = needed.get(loan)?;
        // A loan that gets another value leaves alone what others got from it. In a loop, an
        // argument still has what it lent the last time.
        let is_other = *loan != local && Some(*loan) != new;
        (is_other && (can_change || touch != Touch::Look)).then_some((*loan, *next, lent.place))
    };
    let mut all = state.loans.iter().filter_map(broken);
    let (loan, next, lent) = all.next()?;
    // A loop has a variable without a name for what it goes through.
    let is_loop = is_kept(loan);
    // The end of a block is no place to look at, but where the loan was made is.
    let place = if touch == Touch::End {
        lent
    } else {
        statement.span
    };
    let (kept, loan) = (name(function, local), name(function, loan));
    let next = line(source, next);
    if loan.is_empty() {
        let (message, help) = match (is_loop, touch) {
            (true, Touch::Move | Touch::End) => (
                format!("`{kept}` cannot be given away while a loop goes through it"),
                "do it after the loop".to_string(),
            ),
            (true, _) => (
                format!("`{kept}` cannot change while a loop goes through it"),
                "go through its indexes, as in `for i in 0..len(items)`".to_string(),
            ),
            (false, _) => return Some(still_lent(kept, place)),
        };
        return Some(Diagnostic::error(place, message).with_help(help));
    }
    let message = match touch {
        Touch::Look => format!("`{kept}` cannot be used while `{loan}` can change it"),
        Touch::Change | Touch::Set => format!("`{kept}` cannot change while `{loan}` lends it"),
        Touch::Move => format!("`{kept}` cannot be given away while `{loan}` lends it"),
        Touch::End => {
            format!("`{kept}` is gone at the end of its block, but `{loan}` still lends it")
        }
    };
    let help = format!("`{loan}` is used again in line {next}");
    Some(Diagnostic::error(place, message).with_help(help))
}

/// What a function would change through one argument while another one lends it.
fn twice(
    function: &Function,
    state: &State,
    argument: usize,
    needed: &Live,
    span: Span,
) -> Option<Diagnostic> {
    let mine = state.loans.get(&argument)?;
    let mut changed = mine.iter().filter(|(_, lent)| lent.can_change);
    let (source, _) = changed.find(|(source, _)| {
        let mut others = state.loans.iter();
        others.any(|(loan, sources)| {
            let is_argument = *loan >= function.locals.len() && *loan != argument;
            is_argument && needed.contains_key(loan) && sources.contains_key(source)
        })
    })?;
    Some(still_lent(name(function, *source), span))
}

fn still_lent(name: &str, span: Span) -> Diagnostic {
    Diagnostic::error(span, format!("`{name}` is still lent here"))
        .with_help("do one of the two first, and keep its result in a variable")
}

/// What is known when each block begins. `None` for those that no path reaches.
fn states(body: &Body, live: &[Live]) -> Vec<Option<State>> {
    let mut states = vec![None; body.blocks.len()];
    states[0] = Some(State::default());
    let mut waiting = VecDeque::from([BlockId(0)]);
    let mut is_waiting = vec![false; body.blocks.len()];
    while let Some(BlockId(index)) = waiting.pop_front() {
        is_waiting[index] = false;
        let Some(mut state) = states[index].clone() else {
            continue;
        };
        for statement in &body.blocks[index].statements {
            step(&mut state, &statement.kind, statement.span);
        }
        // The others cannot be used anymore.
        state.loans.retain(|loan, _| live[index].contains_key(loan));
        for next in &body.blocks[index].next {
            let has_changed = match &mut states[next.0] {
                Some(known) => join(known, &state),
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

fn step(state: &mut State, action: &Action, span: Span) {
    if let Action::Touch(local, touch) = action {
        if *touch != Touch::Look {
            // A loan that is used after this was told here, which is enough.
            for sources in state.loans.values_mut() {
                sources.remove(&local.0);
            }
        }
    }
    match action {
        Action::Touch(local, Touch::Move) => {
            let moved = Moved {
                is_certain: true,
                place: span,
            };
            state.moved.insert(local.0, moved);
        }
        Action::Touch(local, Touch::Set) => {
            state.moved.remove(&local.0);
        }
        Action::Touch(_, Touch::Look | Touch::Change | Touch::End) => {}
        Action::Lend {
            to,
            from,
            can_change,
        } => {
            let mut sources = Sources::new();
            if let Some(from) = from {
                sources.clone_from(state.loans.get(&from.0).unwrap_or(&Sources::new()));
                // What the one before could change is only read through this one.
                for lent in sources.values_mut() {
                    lent.can_change &= can_change;
                }
                let lent = Lent {
                    can_change: *can_change,
                    place: span,
                };
                sources.insert(from.0, lent);
            }
            state.loans.insert(to.0, sources);
        }
        Action::Keep { loan, value } => {
            let mut sources = match value {
                Some(value) => state.loans.get(&value.0).cloned().unwrap_or_default(),
                None => Sources::new(),
            };
            sources.remove(&loan.0);
            // It leads elsewhere now, so what others got from it before is not from it anymore.
            for others in state.loans.values_mut() {
                others.remove(&loan.0);
            }
            state.loans.insert(loan.0, sources);
        }
        _ => {}
    }
}

/// Adds what another path to a block knows. Returns whether that changed anything.
fn join(known: &mut State, other: &State) -> bool {
    let before = known.clone();
    for (local, moved) in &mut known.moved {
        moved.is_certain &= other.moved.get(local).is_some_and(|moved| moved.is_certain);
    }
    for (local, moved) in &other.moved {
        let is_known = known.moved.contains_key(local);
        let found = known.moved.entry(*local).or_insert(Moved {
            is_certain: false,
            ..*moved
        });
        if is_known && moved.place.start < found.place.start {
            found.place = moved.place;
        }
    }
    for (loan, sources) in &other.loans {
        let found = known.loans.entry(*loan).or_default();
        for (source, lent) in sources {
            let found = found.entry(*source).or_insert(*lent);
            found.can_change |= lent.can_change;
            if lent.place.start < found.place.start {
                found.place = lent.place;
            }
        }
    }
    before != *known
}

/// The loans that are used after each block.
fn live(body: &Body) -> Vec<Live> {
    let mut previous = vec![Vec::new(); body.blocks.len()];
    for (index, block) in body.blocks.iter().enumerate() {
        for next in &block.next {
            previous[next.0].push(index);
        }
    }
    let mut ends = vec![Live::new(); body.blocks.len()];
    let mut waiting: VecDeque<_> = (0..body.blocks.len()).rev().collect();
    let mut is_waiting = vec![true; body.blocks.len()];
    while let Some(index) = waiting.pop_front() {
        is_waiting[index] = false;
        let mut found = ends[index].clone();
        for statement in body.blocks[index].statements.iter().rev() {
            before(&mut found, &statement.kind, statement.span);
        }
        for &block in &previous[index] {
            let mut has_changed = false;
            for (loan, next) in &found {
                // Whichever use was found first tells where, so that this comes to an end.
                has_changed |= !ends[block].contains_key(loan);
                ends[block].entry(*loan).or_insert(*next);
            }
            if has_changed && !std::mem::replace(&mut is_waiting[block], true) {
                waiting.push_back(block);
            }
        }
    }
    ends
}

/// Changes what is used after a statement to what is used from it on.
fn before(live: &mut Live, action: &Action, span: Span) {
    match action {
        Action::Touch(local, Touch::Set) => {
            live.remove(&local.0);
        }
        Action::Touch(local, Touch::Look | Touch::Change | Touch::Move) => {
            live.insert(local.0, span);
        }
        Action::Lend { to, from, .. } => {
            live.remove(&to.0);
            if let Some(from) = from {
                live.insert(from.0, span);
            }
        }
        Action::Keep { loan, value } => {
            live.remove(&loan.0);
            if let Some(value) = value {
                live.insert(value.0, span);
            }
        }
        _ => {}
    }
}
