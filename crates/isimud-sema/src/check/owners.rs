//! Owners, which free what they lead to, and loans of it. Only low-level files can write their
//! types. An owner used as a value leaves its variable; what only looks through one is in a `Lend`.
//! Whether each is used at the right moment is found later, from the MIR.

use super::Checker;
use crate::hir::{self, ExprKind, Held, Stmt, Type};
use isimud_ast::Holding;
use isimud_diagnostics::{Diagnostic, Span};

impl Checker<'_> {
    /// An owner or loan, from the pointer or view that it is like.
    pub(super) fn held_type(&mut self, holding: Holding, like: Type) -> Type {
        let held = match like {
            Type::Pointer(id) => Held::One(id),
            Type::View(id) => Held::Many(id),
            _ => unreachable!("the parser only lets these have an owner"),
        };
        self.has_owners = true;
        match holding {
            Holding::Plain => like,
            Holding::Own => Type::Owner(held),
            Holding::Ref => Type::Loan(held, false),
            Holding::RefVar => Type::Loan(held, true),
        }
    }

    /// Whether a value has something to free, so that it can only be moved.
    pub(super) fn owns(&self, ty: Type) -> bool {
        if !self.has_owners {
            return false;
        }
        match ty {
            Type::Owner(_) => true,
            Type::Array(id) => self.owns(self.arrays[id.0].0),
            Type::Struct(id) => {
                let mut fields = self.structs[id.0].fields.iter();
                fields.any(|field| field.ty.is_some_and(|ty| self.owns(ty)))
            }
            _ => false,
        }
    }

    /// Checks that nothing which is copied, or which nobody follows, has an owner in it.
    pub(super) fn check_holder(&mut self, ty: Type, span: Span) -> Option<()> {
        let holds = match ty {
            Type::List(id) => self.owns(self.lists[id.0]),
            Type::Map(id) => self.owns(self.maps[id.0].1),
            Type::Sync(id) => self.owns(self.syncs[id.0].1),
            Type::Array(id) => self.owns(self.arrays[id.0].0),
            Type::Closure(id) | Type::Function(id) => {
                let (params, result) = &self.callables[id.0];
                params.iter().chain([result]).any(|ty| self.owns(*ty))
            }
            Type::Struct(id) | Type::Class(id) => {
                let found = &self.structs[id.0];
                let is_struct =
                    matches!(ty, Type::Struct(_)) && found.variants.is_none() && !found.is_tuple();
                !is_struct && self.owns(Type::Struct(id))
            }
            _ => false,
        };
        if holds {
            let shown = self.show(ty);
            self.cannot_hold(&shown, span);
            return None;
        }
        Some(())
    }

    pub(super) fn cannot_hold(&mut self, shown: &str, span: Span) {
        self.diagnostics.push(
            Diagnostic::error(span, format!("`{shown}` cannot hold an owner"))
                .with_help("only variables, fields of structs and what other owners have can"),
        );
    }

    /// What an owner or a loan leads to, as a pointer or view, without taking it. Other values stay
    /// as they are.
    pub(super) fn through(&mut self, value: hir::Expr) -> Option<hir::Expr> {
        let Some(held) = value.ty.held() else {
            return Some(value);
        };
        let ty = held.like();
        if value.kind == ExprKind::Null {
            return Some(hir::Expr { ty, ..value });
        }
        self.lent(value, ty)
    }

    fn lent(&mut self, value: hir::Expr, ty: Type) -> Option<hir::Expr> {
        if matches!(value.ty, Type::Owner(_)) && !is_place(&value) {
            self.diagnostics.push(
                Diagnostic::error(value.span, "nothing keeps this owner while it is lent")
                    .with_help("keep it in a variable first"),
            );
            return None;
        }
        Some(hir::Expr {
            span: value.span,
            kind: ExprKind::Lend(Box::new(value)),
            ty,
        })
    }

    /// Lends a value where a loan is wanted. `None` if it is of another type.
    pub(super) fn lend_to(&mut self, value: &hir::Expr, wanted: Type) -> Option<Option<hir::Expr>> {
        let Type::Loan(held, can_change) = wanted else {
            return None;
        };
        if value.ty.held() != Some(held) {
            return None;
        }
        if value.kind == ExprKind::Null {
            return Some(Some(value.clone()));
        }
        if can_change {
            if let Some(loan) = Self::only_reads(value) {
                self.cannot_change(loan, value.span);
                return Some(None);
            }
        }
        Some(self.lent(value.clone(), wanted))
    }

    /// The loan on the way to a value that does not let it change.
    pub(super) fn only_reads(value: &hir::Expr) -> Option<Type> {
        if matches!(value.ty, Type::Loan(_, false)) {
            return Some(value.ty);
        }
        match &value.kind {
            ExprKind::Lend(base)
            | ExprKind::Field(base, _)
            | ExprKind::Deref(base)
            | ExprKind::Element(base, _) => Self::only_reads(base),
            _ => None,
        }
    }

    pub(super) fn cannot_change(&mut self, loan: Type, span: Span) {
        let shown = self.show(loan);
        self.diagnostics.push(
            Diagnostic::error(span, format!("`{shown}` lends its value only to read it"))
                .with_help("write `ref var` in its type to change the value"),
        );
    }

    /// The value that leaves a variable, if it can only be in one place.
    pub(super) fn moved(&self, value: hir::Expr) -> hir::Expr {
        match value.kind {
            ExprKind::Local(local) if self.owns(value.ty) => hir::Expr {
                kind: ExprKind::Take(local),
                ..value
            },
            _ => value,
        }
    }

    /// Reports values with owners that would be copied, as from a field.
    pub(super) fn check_moves(&mut self, statements: &[Stmt]) {
        if !self.has_owners {
            return;
        }
        for statement in statements {
            for expr in statement.exprs() {
                self.value_moves(expr);
            }
            for block in statement.blocks() {
                self.check_moves(block);
            }
        }
    }

    fn value_moves(&mut self, expr: &hir::Expr) {
        if self.owns(expr.ty) && is_place(expr) {
            if matches!(expr.kind, ExprKind::Local(_)) {
                self.error(expr.span, "an owner cannot be used here");
                return;
            }
            let message = "what a field, an element or a pointer has cannot be moved out of it";
            self.diagnostics.push(
                Diagnostic::error(expr.span, message)
                    .with_help("`memory.take` moves an owner out and leaves `null` there"),
            );
            return;
        }
        match &expr.kind {
            ExprKind::Lend(_)
            | ExprKind::Field(..)
            | ExprKind::Deref(_)
            | ExprKind::Element(..) => self.place_moves(expr),
            ExprKind::List(values) => {
                if let Some(value) = values.iter().find(|value| self.owns(value.ty)) {
                    let shown = self.show(expr.ty);
                    self.cannot_hold(&shown, value.span);
                    return;
                }
                self.children_move(expr);
            }
            _ => self.children_move(expr),
        }
    }

    fn children_move(&mut self, expr: &hir::Expr) {
        if let ExprKind::Do(statements, _) = &expr.kind {
            self.check_moves(statements);
        }
        for child in expr.children() {
            self.value_moves(child);
        }
    }

    /// The same for what is only looked at, which stays where it is.
    fn place_moves(&mut self, expr: &hir::Expr) {
        match &expr.kind {
            ExprKind::Local(_) => {}
            ExprKind::Lend(base) | ExprKind::Field(base, _) | ExprKind::Deref(base) => {
                self.place_moves(base);
            }
            ExprKind::Element(base, index) => {
                self.place_moves(base);
                self.value_moves(&index.value);
            }
            _ => self.value_moves(expr),
        }
    }
}

/// Whether an expression reads something that is still there afterwards.
fn is_place(expr: &hir::Expr) -> bool {
    match &expr.kind {
        ExprKind::Local(_) | ExprKind::Deref(_) | ExprKind::Element(..) => true,
        ExprKind::Field(base, _) => is_place(base),
        _ => false,
    }
}
