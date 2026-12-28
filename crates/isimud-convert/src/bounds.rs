//! Which numbers are never negative, as `//`, `%` and indexes only differ between levels for
//! those that are.

use std::collections::HashMap;

use isimud_ast::{BinaryOp, Expr, ExprKind, Program, Stmt, UnaryOp};
use isimud_sema::{Facts, Place};

use crate::walk;

/// The lowest value a number can have. `None` if it is not known to be at least 0. Larger ones
/// count as `HIGHEST`, so that finding them ends.
type Lowest = Option<u8>;
const HIGHEST: u8 = 2;

enum Given<'a> {
    Value(&'a Expr),
    /// `x += value`
    Changed(BinaryOp, &'a Expr),
    /// A position, or the length of something.
    Count(u8),
    Unknown,
}

pub struct Bounds<'a> {
    facts: &'a Facts,
    lowest: HashMap<Place, Lowest>,
}

impl<'a> Bounds<'a> {
    pub fn of(program: &'a Program, facts: &'a Facts) -> Self {
        let mut given: Vec<(Place, Given<'a>)> = Vec::new();
        let declared = |span: isimud_diagnostics::Span| {
            let found = facts.variables.get(&(span.start, span.end))?;
            Some(found.declared)
        };
        let mut calls: HashMap<&str, Vec<&'a [isimud_ast::Arg]>> = HashMap::new();
        let mut names: Vec<&str> = Vec::new();
        walk::all_values(program, &mut |value| match &value.kind {
            ExprKind::Call {
                path, callee, args, ..
            } if path.is_empty() => calls.entry(&callee.text).or_default().push(args),
            // It can be called from anywhere.
            ExprKind::Name(name) => names.push(name),
            ExprKind::Comprehension { clauses, .. } => {
                for clause in clauses {
                    let count =
                        is_range(&clause.list).map_or(Given::Unknown, |args| lowest_of_range(args));
                    let count = match &clause.end {
                        Some(_) => Given::Value(&clause.list),
                        None if clause.second.is_some() => Given::Count(0),
                        None => count,
                    };
                    if let Some(place) = declared(clause.name.span) {
                        given.push((place, count));
                    }
                }
            }
            _ => {}
        });
        for function in &program.functions {
            for (position, param) in function.params.iter().enumerate() {
                let Some(place) = declared(param.name.span) else {
                    continue;
                };
                let is_hidden = !function.is_public
                    && function.owner.is_none()
                    && !names.contains(&function.name.text.as_str());
                let calls = calls.get(function.name.text.as_str());
                let calls = calls.filter(|_| is_hidden);
                let Some(calls) = calls else {
                    given.push((place, Given::Unknown));
                    continue;
                };
                for args in calls {
                    let value = args.get(position).map(|arg| &arg.value);
                    let value = value.or(param.default.as_ref());
                    given.push((place, value.map_or(Given::Unknown, Given::Value)));
                }
            }
            walk::statements(&function.body, &mut |statement| {
                let (name, value) = match statement {
                    Stmt::Let { name, value, .. } => (name, Given::Value(value)),
                    Stmt::Assign { target, op, value } if target.steps.is_empty() => {
                        let given = match op {
                            Some(op) => Given::Changed(*op, value),
                            None => Given::Value(value),
                        };
                        (&target.variable, given)
                    }
                    Stmt::For { name, start, .. } => (name, Given::Value(start)),
                    Stmt::ForEach {
                        name, second, list, ..
                    } => {
                        let given = match is_range(list) {
                            Some(args) => lowest_of_range(args),
                            // Also of a map, whose keys then only count if they are numbers.
                            None if second.is_some() && is_list(facts, list) => Given::Count(0),
                            None => Given::Unknown,
                        };
                        (name, given)
                    }
                    _ => return,
                };
                if let Some(place) = declared(name.span) {
                    given.push((place, value));
                }
            });
        }
        let mut bounds = Self {
            facts,
            lowest: HashMap::new(),
        };
        for (place, _) in &given {
            bounds.lowest.insert(*place, Some(HIGHEST));
        }
        // Starts with the most and takes away what does not hold, until all the rest does.
        loop {
            let mut has_changed = false;
            for (place, value) in &given {
                let old = bounds.lowest[place];
                let new = old.min(match value {
                    Given::Value(value) => bounds.lowest(value),
                    Given::Changed(op, value) => combine(*op, old, bounds.lowest(value)),
                    Given::Count(from) => Some(*from),
                    Given::Unknown => None,
                });
                if new != old {
                    bounds.lowest.insert(*place, new);
                    has_changed = true;
                }
            }
            if !has_changed {
                return bounds;
            }
        }
    }

    /// The same for a variable, by a place that names it.
    pub fn is_variable_never_negative(&self, place: Place) -> bool {
        let found = self.facts.variables.get(&place);
        let found = found.and_then(|found| self.lowest.get(&found.declared));
        found.copied().flatten().is_some()
    }

    pub fn is_never_negative(&self, value: &Expr) -> bool {
        self.lowest(value).is_some()
    }

    fn lowest(&self, value: &Expr) -> Lowest {
        let place = (value.span.start, value.span.end);
        if let Some(types) = self.facts.types.get(&place) {
            let is_unsigned = |known: &isimud_sema::Known| {
                known.text.as_deref().is_some_and(|text| {
                    text == "uint" || text.starts_with('u') && text[1..].parse::<u8>().is_ok()
                })
            };
            if !types.is_empty() && types.iter().all(is_unsigned) {
                return Some(0);
            }
        }
        match &value.kind {
            ExprKind::Int(number) => Some(u8::try_from(*number).unwrap_or(HIGHEST).min(HIGHEST)),
            ExprKind::Float(..) => Some(0),
            ExprKind::Name(_) => {
                let found = self.facts.variables.get(&place)?;
                self.lowest.get(&found.declared).copied().flatten()
            }
            ExprKind::Call {
                path, callee, args, ..
            } if path.is_empty() => match (callee.text.as_str(), args.as_slice()) {
                ("len" | "abs", _) => Some(0),
                ("int" | "float", [arg]) => self.lowest(&arg.value),
                ("max", args) => args.iter().filter_map(|arg| self.lowest(&arg.value)).max(),
                ("min", args) => {
                    let all: Option<Vec<_>> =
                        args.iter().map(|arg| self.lowest(&arg.value)).collect();
                    all.and_then(|all| all.into_iter().min())
                }
                _ => None,
            },
            ExprKind::Convert {
                value,
                is_parse: false,
                ..
            } => self.lowest(value),
            ExprKind::Binary {
                op: BinaryOp::Sub,
                lhs,
                rhs,
            } => {
                let ExprKind::Int(number) = rhs.kind else {
                    return None;
                };
                self.lowest(lhs)?.checked_sub(u8::try_from(number).ok()?)
            }
            ExprKind::Binary { op, lhs, rhs } => combine(*op, self.lowest(lhs), self.lowest(rhs)),
            ExprKind::Conditional {
                value, otherwise, ..
            } => Some(self.lowest(value)?.min(self.lowest(otherwise)?)),
            ExprKind::Unary {
                op: UnaryOp::Neg, ..
            } => None,
            _ => None,
        }
    }
}

fn combine(op: BinaryOp, lhs: Lowest, rhs: Lowest) -> Lowest {
    Some(match op {
        BinaryOp::Add => (lhs? + rhs?).min(HIGHEST),
        BinaryOp::Mul => (lhs? * rhs?).min(HIGHEST),
        BinaryOp::Div | BinaryOp::FloorDiv | BinaryOp::Rem | BinaryOp::ShiftRight => {
            lhs?;
            rhs?;
            0
        }
        BinaryOp::BitAnd | BinaryOp::BitOr => {
            lhs?;
            rhs?;
            0
        }
        BinaryOp::Pow => lhs?.min(1),
        _ => return None,
    })
}

/// The arguments of `range(...)`.
pub fn is_range(value: &Expr) -> Option<&[isimud_ast::Arg]> {
    match &value.kind {
        ExprKind::Call {
            path, callee, args, ..
        } if path.is_empty() && callee.text == "range" => Some(args),
        _ => None,
    }
}

fn lowest_of_range(args: &[isimud_ast::Arg]) -> Given<'_> {
    match args {
        [_] => Given::Count(0),
        [start, _] => Given::Value(&start.value),
        [start, _, step] if matches!(step.value.kind, ExprKind::Int(_)) => {
            Given::Value(&start.value)
        }
        // Counting down, the last value is above the end.
        [_, end, _] => Given::Value(&end.value),
        _ => Given::Unknown,
    }
}

fn is_list(facts: &Facts, value: &Expr) -> bool {
    let found = facts.types.get(&(value.span.start, value.span.end));
    found.is_some_and(|types| {
        let is_list = |known: &isimud_sema::Known| known.kind == isimud_sema::Kind::List;
        types.iter().all(is_list)
    })
}
