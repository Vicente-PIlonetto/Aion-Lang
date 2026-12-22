//! The result types that high-level functions leave out.
//!
//! The first `return` with a value decides the type. Bodies are checked again and
//! again until all types are known or nothing changes. When the first `return` of
//! some functions needs a type that only they could give, as in recursion, their
//! later ones decide. The order of the functions never matters.

use std::collections::BTreeSet;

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
        self.infer_results(&functions);
        let mut result = Vec::new();
        for (index, &(module, function)) in functions.iter().enumerate() {
            self.module = module;
            self.reports_cycles = self.signatures[index].is_pending;
            result.push(self.function(function, index));
            let errors = std::mem::take(&mut self.diagnostics);
            self.reported
                .extend(errors.into_iter().map(|error| (module, error)));
        }
        result
    }

    /// Finds the result types that are not written. Those that depend on
    /// themselves stay pending.
    fn infer_results(&mut self, functions: &[(usize, &'a ast::Function)]) {
        // By function: those that need its result type.
        let mut waiting: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); functions.len()];
        let mut stack: Vec<usize> = (0..functions.len()).rev().collect();
        loop {
            while let Some(index) = stack.pop() {
                if !self.signatures[index].is_pending {
                    continue;
                }
                let needed = self.try_function(functions[index], index);
                if needed.is_empty() {
                    // Without a type here, the body has an error.
                    self.signatures[index].is_pending = false;
                }
                if !self.signatures[index].is_pending {
                    stack.extend(std::mem::take(&mut waiting[index]));
                    continue;
                }
                for id in needed {
                    waiting[id.0].insert(index);
                }
            }
            // All at once, so that none depends on what another just decided.
            self.decides_late = true;
            let mut decided = Vec::new();
            for (index, &function) in functions.iter().enumerate() {
                if self.signatures[index].is_pending {
                    self.try_function(function, index);
                    let signature = &mut self.signatures[index];
                    if !signature.is_pending {
                        decided.push((index, signature.result.take()));
                        signature.is_pending = true;
                    }
                }
            }
            self.decides_late = false;
            if decided.is_empty() {
                return;
            }
            for (index, result) in decided {
                self.signatures[index].result = result;
                self.signatures[index].is_pending = false;
                stack.extend(std::mem::take(&mut waiting[index]));
            }
        }
    }

    /// Checks a body only for its result type. Returns the functions whose type
    /// was missing.
    fn try_function(
        &mut self,
        (module, function): (usize, &'a ast::Function),
        index: usize,
    ) -> Vec<FunctionId> {
        self.module = module;
        self.waits_for.clear();
        self.function(function, index);
        self.diagnostics.clear();
        std::mem::take(&mut self.waits_for)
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
        if let Some(value) = value
            .as_ref()
            .filter(|v| self.is_inferred && v.ty == Type::Void)
        {
            self.error(value.span, "cannot return a value of type `void`");
            return None;
        }
        if !self.signatures[self.current.0].is_pending {
            return value;
        }
        let Some(value) = value else {
            self.skipped_return = true;
            return None;
        };
        if self.skipped_return && !self.waits_for.is_empty() && !self.decides_late {
            return Some(value);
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
