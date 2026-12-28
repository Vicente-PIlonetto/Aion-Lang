//! Finds variables that are never negative, whose use as an index needs no code for those that
//! count from the end. A mistake here could not read outside a list, as each index is checked.

use isimud_sema::hir::{ArithOp, Expr, ExprKind, Function, LocalId, Stmt, Type};

#[derive(Default)]
pub(super) struct Signs {
    /// For each variable, whether all that it ever has is known not to be negative.
    never_negative: Vec<bool>,
}

impl Signs {
    pub(super) fn of(function: &Function) -> Self {
        let locals = function.locals.iter().enumerate();
        let never_negative = locals
            .map(|(index, local)| {
                // Others decide what is in a parameter or a variable outside functions.
                let is_own = index >= function.param_count && local.global.is_none();
                is_own && matches!(local.ty, Type::Int(_))
            })
            .collect();
        let mut signs = Self { never_negative };
        if let Some(kept) = function.kept_result {
            signs.never_negative[kept.0] = false;
        }
        let mut stores = Vec::new();
        signs.collect(&function.body, &mut stores);
        // Each variable that turns out to be negative can make others negative.
        loop {
            let mut has_changed = false;
            for (local, value) in &stores {
                if signs.never_negative[local.0] && !signs.is_never_negative(value) {
                    signs.never_negative[local.0] = false;
                    has_changed = true;
                }
            }
            if !has_changed {
                return signs;
            }
        }
    }

    pub(super) fn is_never_negative(&self, expr: &Expr) -> bool {
        if !matches!(expr.ty, Type::Int(int) if int.signed) {
            return false;
        }
        match &expr.kind {
            ExprKind::Int(value) => *value >= 0,
            ExprKind::Local(local) => self.never_negative.get(local.0).is_some_and(|is| *is),
            ExprKind::Length(_) => true,
            // These panic instead of leaving the range of their type.
            ExprKind::Arith(ArithOp::Add | ArithOp::Mul | ArithOp::FloorDiv, lhs, rhs) => {
                self.is_never_negative(lhs) && self.is_never_negative(rhs)
            }
            ExprKind::Arith(ArithOp::FloorRem, _, rhs) => self.is_never_negative(rhs),
            _ => false,
        }
    }

    /// Finds every value that a variable gets.
    fn collect<'a>(&mut self, statements: &'a [Stmt], stores: &mut Vec<(LocalId, &'a Expr)>) {
        for statement in statements {
            match statement {
                Stmt::Store { local, value, .. } => stores.push((*local, value)),
                Stmt::StoreAll(all) => {
                    stores.extend(all.iter().map(|(local, _, value)| (*local, value)));
                }
                // It only counts up from there.
                Stmt::For {
                    variable, start, ..
                } => stores.push((*variable, start)),
                _ => {}
            }
            for expr in statement.exprs() {
                self.collect_in(expr, stores);
            }
            for block in statement.blocks() {
                self.collect(block, stores);
            }
        }
    }

    fn collect_in<'a>(&mut self, expr: &'a Expr, stores: &mut Vec<(LocalId, &'a Expr)>) {
        match &expr.kind {
            // Something else gives these their values.
            ExprKind::Address(local, _) | ExprKind::Next(local, _) => {
                self.never_negative[local.0] = false;
            }
            ExprKind::Do(statements, _) => self.collect(statements, stores),
            _ => {}
        }
        for part in expr.children() {
            self.collect_in(part, stores);
        }
    }
}
