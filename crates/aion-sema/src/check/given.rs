//! Finds uses of a variable that was declared without a value and may not have got one.

use std::collections::BTreeSet;

use crate::hir::{Expr, ExprKind, LocalId, Step, Stmt};
use aion_diagnostics::Span;

/// The variables that may have no value at a place, or `None` if nothing gets there.
type Missing = Option<BTreeSet<usize>>;

/// Returns each such variable once, with the place of its first use.
pub(super) fn uses_without_value(body: &[Stmt]) -> Vec<(LocalId, Span)> {
    let mut finder = Finder {
        missing: Some(BTreeSet::new()),
        breaks: Vec::new(),
        found: Vec::new(),
    };
    finder.statements(body);
    finder.found
}

struct Finder {
    missing: Missing,
    /// For each loop around, what may be missing where a `break` leaves it.
    breaks: Vec<Missing>,
    found: Vec<(LocalId, Span)>,
}

/// What may be missing after one of two ways.
fn either(left: Missing, right: Missing) -> Missing {
    match (left, right) {
        (Some(left), Some(right)) => Some(&left | &right),
        (left, right) => left.or(right),
    }
}

impl Finder {
    fn statements(&mut self, statements: &[Stmt]) {
        for statement in statements {
            self.statement(statement);
        }
    }

    fn statement(&mut self, statement: &Stmt) {
        match statement {
            Stmt::Declare(local) => {
                if let Some(missing) = &mut self.missing {
                    missing.insert(local.0);
                }
            }
            Stmt::Store { local, path, value } => {
                self.expr(value);
                self.store(*local, path, value.span);
            }
            Stmt::StoreAll(stores) => {
                for (_, _, value) in stores {
                    self.expr(value);
                }
                for (local, path, value) in stores {
                    self.store(*local, path, value.span);
                }
            }
            Stmt::Append { local, path, value } => {
                self.expr(value);
                self.steps(path);
                self.reads(*local, value.span);
            }
            Stmt::Return(value) => {
                if let Some(value) = value {
                    self.expr(value);
                }
                self.missing = None;
            }
            Stmt::Throw(error) => {
                self.expr(error);
                self.missing = None;
            }
            Stmt::PassOn(_) => self.missing = None,
            Stmt::If {
                branches,
                otherwise,
            } => {
                let mut after = None;
                for (condition, body) in branches {
                    self.expr(condition);
                    let before = self.missing.clone();
                    self.statements(body);
                    after = either(after, std::mem::replace(&mut self.missing, before));
                }
                self.statements(otherwise);
                self.missing = either(after, self.missing.take());
            }
            Stmt::Loop {
                condition,
                body,
                step,
            } => {
                if let Some(condition) = condition {
                    self.expr(condition);
                }
                let after = self.missing.clone().filter(|_| condition.is_some());
                self.round(body, step, after);
            }
            Stmt::For {
                start, end, body, ..
            } => {
                self.expr(start);
                self.expr(end);
                let after = self.missing.clone();
                self.round(body, &[], after);
            }
            Stmt::Try { body, handler, .. } => {
                // An error can come before anything in the body.
                let before = self.missing.clone();
                self.statements(body);
                let after = std::mem::replace(&mut self.missing, before);
                self.statements(handler);
                self.missing = either(after, self.missing.take());
            }
            Stmt::Finally { body, last, .. } => {
                let before = self.missing.clone();
                self.statements(body);
                let after = std::mem::replace(&mut self.missing, before.clone());
                self.statements(last);
                let given = match (before, &self.missing) {
                    (Some(before), Some(now)) => &before - now,
                    _ => BTreeSet::new(),
                };
                self.missing = after
                    .filter(|_| self.missing.is_some())
                    .map(|after| &after - &given);
            }
            Stmt::Block(statements) => self.statements(statements),
            Stmt::Release(_) => {}
            Stmt::Break => {
                let missing = self.missing.take();
                if let Some(breaks) = self.breaks.last_mut() {
                    *breaks = either(breaks.take(), missing);
                }
            }
            Stmt::Continue => self.missing = None,
            Stmt::Expr(expr) => self.expr(expr),
        }
    }

    /// Goes through a loop once. A later round has at least what this one starts with.
    fn round(&mut self, body: &[Stmt], step: &[Stmt], after: Missing) {
        self.breaks.push(None);
        let before = self.missing.clone();
        self.statements(body);
        // `continue` can lead here from anywhere in the body.
        self.missing = before;
        self.statements(step);
        self.missing = either(after, self.breaks.pop().flatten());
    }

    fn steps(&mut self, path: &[Step]) {
        for expr in path.iter().filter_map(Step::expr) {
            self.expr(expr);
        }
    }

    fn store(&mut self, local: LocalId, path: &[Step], span: Span) {
        self.steps(path);
        if path.is_empty() {
            self.gives(local);
        } else {
            self.reads(local, span);
        }
    }

    fn gives(&mut self, local: LocalId) {
        if let Some(missing) = &mut self.missing {
            missing.remove(&local.0);
        }
    }

    fn reads(&mut self, local: LocalId, span: Span) {
        let is_missing = self.missing.as_ref();
        if is_missing.is_some_and(|missing| missing.contains(&local.0)) {
            self.found.push((local, span));
            self.gives(local);
        }
    }

    fn expr(&mut self, expr: &Expr) {
        match &expr.kind {
            ExprKind::Local(local) => return self.reads(*local, expr.span),
            // Whoever gets the address can give it a value, as `scanf` of C does.
            ExprKind::Address(local, path) => {
                self.steps(path);
                return self.gives(*local);
            }
            ExprKind::And(left, right) | ExprKind::Or(left, right) => {
                self.expr(left);
                let before = self.missing.clone();
                self.expr(right);
                self.missing = before;
                return;
            }
            ExprKind::Do(statements, _) => self.statements(statements),
            _ => {}
        }
        for child in expr.children() {
            self.expr(child);
        }
        if let ExprKind::Change { local, .. } = &expr.kind {
            self.reads(*local, expr.span);
        }
    }
}
