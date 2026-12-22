//! The order in which functions are checked, and the result types that
//! high-level functions leave out.
//!
//! The first `return` with a value decides the type. A function that uses the
//! result of another before it is known is checked again after that one.

use super::Checker;
use crate::hir::{self, FunctionId, Type};
use aion_ast as ast;
use aion_diagnostics::{Diagnostic, Span};

impl<'a> Checker<'a> {
    /// Checks the bodies of all functions.
    pub(super) fn check_functions(&mut self) -> Vec<hir::Function> {
        let mut functions: Vec<(usize, &'a ast::Function)> = Vec::new();
        for (module, found) in self.modules.iter().enumerate() {
            functions.extend(found.program.functions.iter().map(|f| (module, f)));
        }
        let mut checked: Vec<Option<(hir::Function, Vec<Diagnostic>)>> =
            functions.iter().map(|_| None).collect();
        let mut is_waiting = vec![false; functions.len()];
        for first in 0..functions.len() {
            // Kept here instead of in calls, as such chains can be long.
            let mut stack = vec![first];
            while let Some(&index) = stack.last() {
                if checked[index].is_some() {
                    stack.pop();
                    continue;
                }
                is_waiting[index] = true;
                let (module, function) = functions[index];
                self.module = module;
                self.waits_for.clear();
                let mut found = self.function(function, index);
                let needed: Vec<usize> = self
                    .waits_for
                    .iter()
                    .map(|id| id.0)
                    .filter(|&needed| self.signatures[needed].is_pending)
                    .collect();
                if !needed.is_empty() {
                    let before = stack.len();
                    stack.extend(needed.iter().filter(|&&needed| !is_waiting[needed]));
                    if stack.len() > before {
                        self.diagnostics.clear();
                        continue;
                    }
                    // All of them wait for this function.
                    self.diagnostics.clear();
                    self.reports_cycles = true;
                    found = self.function(function, index);
                    self.reports_cycles = false;
                }
                self.signatures[index].is_pending = false;
                checked[index] = Some((found, std::mem::take(&mut self.diagnostics)));
                stack.pop();
            }
        }
        let mut result = Vec::new();
        for ((module, _), checked) in functions.iter().zip(checked) {
            let (function, errors) = checked.expect("every function was checked");
            self.reported
                .extend(errors.into_iter().map(|error| (*module, error)));
            result.push(function);
        }
        result
    }

    /// The result type of a function that is called, if known.
    pub(super) fn result_of(&mut self, id: FunctionId, name: &str, span: Span) -> Option<Type> {
        if self.signatures[id.0].is_pending {
            self.waits_for.push(id);
            if self.reports_cycles {
                self.diagnostics.push(
                    Diagnostic::error(
                        span,
                        format!("the result type of `{name}` depends on itself"),
                    )
                    .with_help("write it after the parameters, as in `-> int`"),
                );
            }
        }
        self.signatures[id.0].result
    }

    /// Lets the value of a `return` decide the result type, unless it is known.
    pub(super) fn infer_result(&mut self, value: Option<hir::Expr>) -> Option<hir::Expr> {
        self.returns_value = true;
        if !self.signatures[self.current.0].is_pending {
            return value;
        }
        let value = value?;
        if value.ty == Type::Void {
            self.error(value.span, "cannot return a value of type `void`");
            return None;
        }
        self.set_result(value.ty);
        Some(value)
    }

    pub(super) fn result_of_bare_return(&mut self) -> Option<Type> {
        if self.signatures[self.current.0].is_pending {
            self.set_result(Type::Void);
        }
        self.result
    }

    fn set_result(&mut self, ty: Type) {
        self.result = Some(ty);
        let signature = &mut self.signatures[self.current.0];
        signature.result = Some(ty);
        signature.is_pending = false;
    }

    /// Settles the result type at the end of a function.
    pub(super) fn finish_result(&mut self, function: &ast::Function) {
        if self.signatures[self.current.0].is_pending && !self.returns_value {
            self.set_result(Type::Void);
        }
        let Some(Type::Struct(id)) = self.result.filter(|_| self.is_inferred) else {
            return;
        };
        let found = &self.structs[id.0];
        if function.is_public && !found.is_public {
            let (noun, name) = (found.noun(), &found.name.text);
            let user = &function.name.text;
            let help = format!("declare it as `public {noun} {name}`");
            let message = format!("`{name}` is not public, but function `{user}` is");
            self.diagnostics
                .push(Diagnostic::error(function.name.span, message).with_help(help));
        }
    }
}
