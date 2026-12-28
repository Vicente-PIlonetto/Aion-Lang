//! The result types that high-level functions leave out.
//!
//! The first `return` with a value decides the type. Bodies are checked again and
//! again until all types are known or nothing changes. When the first `return` of
//! some functions needs a type that only they could give, as in recursion, their
//! later ones decide. The order of the functions never matters.

use std::collections::{BTreeSet, HashMap, HashSet};

use super::Checker;
use super::generics::GenericId;
use super::interfaces::never;
use crate::hir::{self, FunctionId, Type};
use isimud_ast as ast;
use isimud_diagnostics::{Diagnostic, Span};

/// How the errors about types that are not known begin.
const NOTHING_TELLS: &str = "nothing tells";

/// A function to check.
#[derive(Clone, Copy)]
pub(super) struct Body<'a> {
    pub module: usize,
    /// Its place among the functions of its module.
    pub position: usize,
    pub function: &'a ast::Function,
    /// Set for a version of a function that leaves out types of parameters: that
    /// function and the number of the version.
    pub version: Option<(GenericId, usize)>,
    /// Whether a version was asked for by code that can use all fields of the types it gave.
    pub shares_fields: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Work {
    Function(FunctionId),
    Generic(GenericId),
}

impl Checker<'_> {
    /// Checks the bodies of all functions.
    pub(super) fn check_functions(&mut self) -> Vec<hir::Function> {
        self.infer_results();
        // More was known at the end than when these were found.
        self.empty_lists.hidden.clear();
        let mut errors: Vec<((usize, usize), Vec<Diagnostic>)> = Vec::new();
        // Without the types of its parameters, a function that is never called
        // still shows most of its errors.
        let mut shared: Vec<HashSet<(usize, usize)>> = Vec::new();
        for index in 0..self.generics.len() {
            let body = self.generics[index].body;
            self.check_work(Work::Generic(GenericId(index)));
            let found = std::mem::take(&mut self.diagnostics);
            let places = found.iter().map(|error| (error.span.start, error.span.end));
            shared.push(places.collect());
            errors.push(((body.module, body.position), found));
        }
        let mut has_errors = vec![false; self.generics.len()];
        let mut result = Vec::new();
        self.closures.forget_uses();
        let mut in_closures = HashSet::new();
        // `infer_results` has found all versions, so none is added here.
        for index in 0..self.bodies.len() {
            let id = FunctionId(index);
            let body = self.bodies[index];
            self.reports_cycles = self.signatures[index].is_pending;
            result.push(self.check_work(Work::Function(id)));
            self.reports_cycles = false;
            let mut found = std::mem::take(&mut self.diagnostics);
            if self.closures.body(id).is_some() {
                if !self.closures.is_used(id) {
                    // It was made while less was known.
                    let made: Option<&mut hir::Function> = result.last_mut();
                    made.expect("it was just added").body = never();
                    continue;
                }
                // Each version of the function around it has one.
                found.retain(|error| {
                    in_closures.insert((body.module, error.span.start, error.message.clone()))
                });
            }
            if let Some((generic, _)) = body.version {
                // One version is enough to show what is wrong.
                if has_errors[generic.0] {
                    continue;
                }
                let shared = &shared[generic.0];
                found.retain(|error| !shared.contains(&(error.span.start, error.span.end)));
                has_errors[generic.0] = !found.is_empty();
                for error in &mut found {
                    self.name_types(id, error);
                }
            }
            errors.push(((body.module, body.position), found));
        }
        // Only now are all types known whose values became values of an interface.
        for (index, function) in result.iter_mut().enumerate() {
            let id = FunctionId(index);
            if self.is_made(id) {
                *function = self.check_work(Work::Function(id));
            }
        }
        self.check_drop_results();
        let has_errors = errors.iter().any(|(_, found)| !found.is_empty());
        if !has_errors && self.empty_lists.hidden.is_empty() {
            errors.extend(self.untyped_shared());
        }
        errors.sort_by_key(|(place, _)| *place);
        for ((module, _), found) in errors {
            self.reported
                .extend(found.into_iter().map(|error| (module, error)));
        }
        result
    }

    /// Finds the result types that are not written, and all versions of functions
    /// that leave out types of parameters. Results that depend on themselves stay
    /// pending.
    fn infer_results(&mut self) {
        // Any body can need a new version of a function.
        let has_closures = self.modules.iter().any(|m| !m.program.closures.is_empty());
        let has_versions = !self.generics.is_empty() || has_closures;
        // By function: those that need its result type.
        let mut waiting: HashMap<FunctionId, BTreeSet<Work>> = HashMap::new();
        // Those that use a variable outside functions whose type is not known yet.
        let mut waiting_for_shared: BTreeSet<Work> = BTreeSet::new();
        let mut stack: Vec<Work> = (0..self.generics.len())
            .map(|index| Work::Generic(GenericId(index)))
            .collect();
        let mut added = 0;
        loop {
            // The versions found since the last round.
            let new = added..self.bodies.len();
            added = new.end;
            stack.extend(new.rev().map(|index| Work::Function(FunctionId(index))));
            while let Some(work) = stack.pop() {
                let pending = match work {
                    Work::Function(id) if self.signatures[id.0].is_pending => Some(id),
                    Work::Function(id) if self.lacks_shared(self.bodies[id.0]) => None,
                    _ if has_versions => None,
                    _ => continue,
                };
                let known = self.count_shared();
                let needed = self.try_work(work);
                if self.misses_shared {
                    waiting_for_shared.insert(work);
                }
                if self.count_shared() > known {
                    stack.extend(std::mem::take(&mut waiting_for_shared));
                }
                if let Some(id) = pending.filter(|_| !self.misses_shared) {
                    if needed.is_empty() {
                        // Without a type here, the body has an error.
                        self.signatures[id.0].is_pending = false;
                    }
                    if !self.signatures[id.0].is_pending {
                        stack.extend(waiting.remove(&id).unwrap_or_default());
                    }
                }
                for id in needed {
                    if self.signatures[id.0].is_pending {
                        waiting.entry(id).or_default().insert(work);
                    } else if has_versions && stack.last() != Some(&work) {
                        // It found its own result after it needed it.
                        stack.push(work);
                    }
                }
                let new = added..self.bodies.len();
                added = new.end;
                stack.extend(new.rev().map(|index| Work::Function(FunctionId(index))));
            }
            // All at once, so that none depends on what another just decided.
            self.decides_late = true;
            let mut decided = Vec::new();
            for index in 0..self.bodies.len() {
                if self.signatures[index].is_pending {
                    let id = FunctionId(index);
                    self.try_work(Work::Function(id));
                    let signature = &mut self.signatures[index];
                    if !signature.is_pending {
                        decided.push((id, signature.result.take()));
                        signature.is_pending = true;
                    }
                }
            }
            self.decides_late = false;
            let is_done = decided.is_empty() && added == self.bodies.len();
            if is_done && !waiting_for_shared.is_empty() {
                // What gives those variables a value has an error.
                self.ignores_shared = true;
                stack.extend(std::mem::take(&mut waiting_for_shared));
                continue;
            }
            if is_done {
                // They may need versions of the methods they call.
                self.try_dispatchers();
                self.find_drops();
                if has_closures && added == self.bodies.len() {
                    // More is known now, which can change what a function without a name uses.
                    stack.extend(self.changed_by_closures());
                }
                if added == self.bodies.len() && stack.is_empty() {
                    return;
                }
            }
            for (id, result) in decided {
                self.signatures[id.0].result = result;
                self.signatures[id.0].is_pending = false;
                stack.extend(waiting.remove(&id).unwrap_or_default());
                if has_versions {
                    stack.push(Work::Function(id));
                }
            }
        }
    }

    /// Checks all functions again. Returns those whose result is known only since then.
    fn changed_by_closures(&mut self) -> Vec<Work> {
        let mut changed = Vec::new();
        for index in 0..self.bodies.len() {
            let was_pending = self.signatures[index].is_pending;
            let work = Work::Function(FunctionId(index));
            self.try_work(work);
            if was_pending && !self.signatures[index].is_pending {
                changed.push(work);
            }
        }
        changed
    }

    /// Whether the compiler makes this function up, to find out which method to call.
    fn is_made(&self, id: FunctionId) -> bool {
        self.dispatchers.contains_key(&id)
            || self.choosers.contains_key(&id)
            || self.closures.calls(id).is_some()
    }

    fn try_dispatchers(&mut self) {
        for index in 0..self.bodies.len() {
            let id = FunctionId(index);
            if self.is_made(id) {
                self.try_work(Work::Function(id));
            }
        }
    }

    /// Checks a body only for what it tells about types. Returns the functions
    /// whose result type was missing.
    fn try_work(&mut self, work: Work) -> Vec<FunctionId> {
        self.waits_for.clear();
        self.misses_shared = false;
        self.check_work(work);
        self.diagnostics.clear();
        std::mem::take(&mut self.waits_for)
    }

    /// Checks a function before all others, for the value of a constant.
    pub(super) fn check_function(&mut self, id: FunctionId) -> hir::Function {
        self.check_work(Work::Function(id))
    }

    fn check_work(&mut self, work: Work) -> hir::Function {
        let (body, id, signature) = match work {
            Work::Function(id) => (self.bodies[id.0], Some(id), &self.signatures[id.0]),
            Work::Generic(id) => (
                self.generics[id.0].body,
                None,
                &self.generics[id.0].signature,
            ),
        };
        let signature = signature.clone();
        let types = signature.arguments.iter().copied().map(Some);
        let types = types.chain(std::iter::repeat(None));
        let names = body.function.types.iter().map(|name| name.text.as_str());
        self.type_arguments = match id.and_then(|id| self.closures.body(id)) {
            Some(closure) => closure.type_arguments.clone(),
            None => names.zip(types).collect(),
        };
        self.shares_fields = body.shares_fields;
        let hidden = self.empty_lists.hidden.len();
        let function = self.function(body, id, &signature);
        self.type_arguments.clear();
        self.shares_fields = false;
        if id.is_none() && !body.function.types.is_empty() {
            // The versions know the types that nothing tells here.
            self.diagnostics
                .retain(|error| !error.message.starts_with(NOTHING_TELLS));
            self.empty_lists.hidden.truncate(hidden);
        }
        function
    }

    /// Whether the result type of the current function is left out and not found.
    pub(super) fn is_pending(&self) -> bool {
        self.current
            .is_some_and(|id| self.signatures[id.0].is_pending)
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
        if !self.is_pending() {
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
        if self.is_pending() {
            self.set_result(Type::Void);
        }
        self.result
    }

    /// Lets the current function give `null` if one of its `return` does and it leaves out its
    /// result type.
    pub(super) fn allow_null(&mut self, value: &ast::Expr, found: Option<Type>) {
        if !self.is_inferred {
            return;
        }
        let is_null = matches!(value.kind, ast::ExprKind::Null);
        self.returns_null |= is_null;
        if let (Some(Type::Class(id)), true) = (
            self.result,
            is_null || matches!(found, Some(Type::Optional(_))),
        ) {
            self.set_result(Type::Optional(id));
        }
    }

    pub(super) fn set_result(&mut self, ty: Type) {
        let ty = match ty {
            Type::Class(id) if self.returns_null => Type::Optional(id),
            _ => ty,
        };
        self.result = Some(ty);
        if let Some(id) = self.current {
            let signature = &mut self.signatures[id.0];
            signature.result = Some(ty);
            signature.is_pending = false;
        }
    }

    /// Settles the result type at the end of a function.
    pub(super) fn finish_result(&mut self, function: &ast::Function) {
        if self.is_pending() && !self.returns_value {
            self.set_result(Type::Void);
        }
        let Some(result) = self.result.filter(|_| self.is_inferred) else {
            return;
        };
        let (Type::Struct(id) | Type::Class(id) | Type::Optional(id)) = self.innermost(result)
        else {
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
