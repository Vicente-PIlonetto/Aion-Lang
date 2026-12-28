//! Finds values that can leave a variable instead of being copied, as nothing reads them there
//! afterwards. A list that nothing else shares is changed in place, and any other is copied first.

use std::collections::BTreeSet;

use super::borrows::Borrows;
use isimud_sema::hir::{Expr, ExprKind, LocalId, Program, Step, Stmt, Type};

/// How a function uses one of its variables.
#[derive(Clone, Copy, Default)]
struct Uses {
    /// How often its code reads the variable, or changes a part of it.
    reads: usize,
    is_read_in_loop: bool,
    /// Whether a pointer can lead to it.
    has_address: bool,
}

/// What can be moved out of the variables of a function.
#[derive(Default)]
pub(super) struct Moves {
    /// For each variable, whether its value can be moved at all.
    movable: Vec<bool>,
    /// For each variable, whether the only place that reads it can take the value.
    read_once: Vec<bool>,
}

impl Moves {
    pub(super) fn of(program: &Program, index: usize, borrows: &Borrows) -> Self {
        let function = &program.functions[index];
        let mut uses = vec![Uses::default(); function.locals.len()];
        visit_all(&function.body, false, &mut uses);
        let locals = function.locals.iter().zip(&uses).enumerate();
        let movable: Vec<_> = locals
            .map(|(at, (local, uses))| {
                // Any function can read a variable outside functions.
                local.global.is_none()
                    && !uses.has_address
                    && !borrows.has(index, LocalId(at))
                    && is_data(program, local.ty)
            })
            .collect();
        let read_once = movable.iter().zip(&uses);
        let read_once = read_once
            .map(|(movable, uses)| *movable && uses.reads == 1 && !uses.is_read_in_loop)
            .collect();
        Self { movable, read_once }
    }

    pub(super) fn is_read_once(&self, local: LocalId) -> bool {
        self.read_once.get(local.0).is_some_and(|found| *found)
    }

    /// The call of `items = change(items)` with an argument that leaves the variable, which gets
    /// another value right afterwards.
    pub(super) fn call_for(&self, program: &Program, local: LocalId, value: &Expr) -> Option<Expr> {
        let ExprKind::Call(id, args) = &value.kind else {
            return None;
        };
        // With an error the variable keeps its value.
        if !*self.movable.get(local.0)? || program.functions[id.0].throws {
            return None;
        }
        let is_it = |arg: &Expr| arg.kind == ExprKind::Local(local);
        let place = args.iter().position(is_it)?;
        let mut others = args.iter().enumerate().filter(|(index, _)| *index != place);
        if !others.all(|(_, arg)| is_simple(arg, local)) {
            return None;
        }
        let mut call = value.clone();
        if let ExprKind::Call(_, args) = &mut call.kind {
            args[place].kind = ExprKind::Take(local);
        }
        Some(call)
    }
}

/// Whether a value is made of numbers and texts, and has something that is counted. When others
/// are freed can be seen, as their `drop` runs then.
pub(super) fn is_data(program: &Program, ty: Type) -> bool {
    /// `seen` has the structs that were looked at, which can have lists of themselves.
    fn has_only_data(program: &Program, ty: Type, seen: &mut BTreeSet<usize>) -> bool {
        match ty {
            Type::Int(_)
            | Type::Float(_)
            | Type::Decimal
            | Type::Bool
            | Type::Char
            | Type::String => true,
            Type::List(id) => has_only_data(program, program.lists[id.0], seen),
            Type::Map(id) => {
                let (key, value) = program.maps[id.0];
                has_only_data(program, key, seen) && has_only_data(program, value, seen)
            }
            Type::Struct(id) => {
                let mut fields = program.structs[id.0].fields.iter();
                !seen.insert(id.0) || fields.all(|field| has_only_data(program, *field, seen))
            }
            _ => false,
        }
    }
    !super::types::references(program, ty).is_empty()
        && has_only_data(program, ty, &mut BTreeSet::new())
}

/// Whether evaluating this neither ends with an error nor uses the variable.
fn is_simple(expr: &Expr, local: LocalId) -> bool {
    let is_simple_itself = match &expr.kind {
        ExprKind::Local(other) => *other != local,
        ExprKind::Int(_)
        | ExprKind::Float(_)
        | ExprKind::Decimal(..)
        | ExprKind::Bool(_)
        | ExprKind::Str(_)
        | ExprKind::Neg(_)
        | ExprKind::Not(_)
        | ExprKind::Arith(..)
        | ExprKind::Compare(..)
        | ExprKind::And(..)
        | ExprKind::Or(..)
        | ExprKind::Field(..)
        | ExprKind::Element(..)
        | ExprKind::Length(_) => true,
        _ => false,
    };
    is_simple_itself
        && expr
            .children()
            .into_iter()
            .all(|part| is_simple(part, local))
}

fn visit_all(statements: &[Stmt], in_loop: bool, uses: &mut [Uses]) {
    for statement in statements {
        visit(statement, in_loop, uses);
    }
}

fn read(local: LocalId, in_loop: bool, uses: &mut [Uses]) {
    uses[local.0].reads += 1;
    uses[local.0].is_read_in_loop |= in_loop;
}

fn visit(statement: &Stmt, in_loop: bool, uses: &mut [Uses]) {
    let mut change = |local: LocalId, path: &[Step]| {
        // One that gets a whole new value is not read.
        if !path.is_empty() {
            read(local, in_loop, uses);
        }
    };
    match statement {
        Stmt::Store { local, path, .. } => change(*local, path),
        Stmt::StoreAll(stores) => {
            for (local, path, _) in stores {
                change(*local, path);
            }
        }
        Stmt::Append { local, .. } | Stmt::PassOn(local) | Stmt::Finished(local, _) => {
            read(*local, in_loop, uses);
        }
        _ => {}
    }
    let is_loop = matches!(statement, Stmt::Loop { .. });
    for expr in statement.exprs() {
        visit_expr(expr, in_loop || is_loop, uses);
    }
    let has_loop = is_loop || matches!(statement, Stmt::For { .. });
    for block in statement.blocks() {
        visit_all(block, in_loop || has_loop, uses);
    }
}

fn visit_expr(expr: &Expr, in_loop: bool, uses: &mut [Uses]) {
    match &expr.kind {
        ExprKind::Local(local)
        | ExprKind::Take(local)
        | ExprKind::Next(local, _)
        | ExprKind::IsError(local, _)
        | ExprKind::ErrorValue(local)
        | ExprKind::Change { local, .. } => read(*local, in_loop, uses),
        ExprKind::Address(local, _) => uses[local.0].has_address = true,
        ExprKind::Do(statements, _) => visit_all(statements, in_loop, uses),
        _ => {}
    }
    for part in expr.children() {
        visit_expr(part, in_loop, uses);
    }
}
