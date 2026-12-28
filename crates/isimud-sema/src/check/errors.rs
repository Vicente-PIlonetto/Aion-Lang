//! Errors that a program can handle: raising them, `try`, and which functions can
//! fail.

use super::items::Item;
use super::{BUILTINS, Branches, Checker, LocalKind, MARKER};
use std::cmp::Reverse;
use std::collections::HashSet;

use crate::hir::{Expr, ExprKind, Function, FunctionId, ListId, LocalId, Step, Stmt, SyncOp, Type};
use isimud_ast as ast;
use isimud_diagnostics::{Diagnostic, Span};

impl<'a> Checker<'a> {
    pub(super) fn throw(&mut self, error: &'a ast::Expr, span: Span) -> Option<Stmt> {
        let error = self.expr(error, Some(Type::String))?;
        let mut error = self.not_null(error);
        error = match (&error.kind, error.ty) {
            // What is passed on is the error, and not its text.
            (ExprKind::Local(text), Type::String) => {
                let known = self.errors.iter().find(|(known, _)| known == text);
                match known {
                    Some((_, whole)) => read(*whole, Type::Error, span),
                    None => error,
                }
            }
            (_, Type::String) => error,
            (_, Type::Struct(_)) => Expr {
                ty: self.list_of(error.ty),
                kind: ExprKind::List(vec![error]),
                span,
            },
            // An object is kept like an error already.
            (_, Type::Class(id)) => Expr {
                ty: self.list_of(Type::Struct(id)),
                kind: ExprKind::ToAny(Box::new(error)),
                span,
            },
            (_, ty) => {
                let ty = self.show(ty);
                let message =
                    format!("an error is a `string`, struct, enum or object, but this is `{ty}`");
                let mut diagnostic = Diagnostic::error(error.span, message);
                if self.has_text(error.ty) {
                    diagnostic = diagnostic.with_help("convert it with `string(...)`");
                }
                self.diagnostics.push(diagnostic);
                return None;
            }
        };
        // What is reported is the statement.
        error.span = span;
        Some(Stmt::Throw(error))
    }

    /// Also returns whether running it can continue with the statement after it.
    pub(super) fn try_statement(
        &mut self,
        body: &'a ast::Block,
        handlers: &'a [ast::Handler],
        last: Option<&'a ast::Block>,
    ) -> (Option<Stmt>, bool) {
        let mut paths = Branches::default();
        let first = self.locals.len();
        let body = self.branch(body, &mut paths);
        // An error can leave the body anywhere.
        let release = self.release_from(first);
        let mut statement = if handlers.is_empty() {
            Stmt::Block(body)
        } else {
            self.handlers(body, handlers, &mut paths)
        };
        if let (Stmt::Try { handler, .. }, Some(release)) = (&mut statement, release) {
            handler.insert(0, release);
        }
        let Some(last) = last else {
            return (Some(statement), self.join(paths));
        };

        let (last, completes, variables) = self.last_block(last, "finally");
        let statement = Stmt::Finally {
            body: vec![statement],
            error: self.hidden(Type::Error),
            last,
        };
        let joins = self.join(paths);
        // These get their value whichever way the other blocks end.
        let mut always = Branches::default();
        always.add(variables);
        self.join(always);
        (Some(statement), joins && completes)
    }

    /// Checks a block that runs after others, however they end.
    pub(super) fn last_block(
        &mut self,
        block: &'a ast::Block,
        keyword: &'static str,
    ) -> (Vec<Stmt>, bool, HashSet<&'a str>) {
        // Leaving the block would forget the error or result that waits for its end.
        let loops = std::mem::take(&mut self.loops);
        let outside = self.last_keyword.replace(keyword);
        let checked = self.block_and_variables(block);
        self.last_keyword = outside;
        self.loops = loops;
        self.has_finally = true;
        checked
    }

    /// Checks the handlers of a `try` with this body.
    fn handlers(
        &mut self,
        body: Vec<Stmt>,
        handlers: &'a [ast::Handler],
        paths: &mut Branches<'a>,
    ) -> Stmt {
        let whole = self.hidden(Type::Error);
        let mut branches = Vec::new();
        let mut handled: Vec<ListId> = Vec::new();
        let mut otherwise = None;
        let mut is_wrong = false;
        for handler in handlers {
            let span = handler.span;
            if otherwise.is_some() {
                let message = "the one before it already handles every error";
                self.diagnostics
                    .push(Diagnostic::error(span, message).with_help("put this one before it"));
            }
            let (ty, name) = self.type_and_name(handler);
            let Some(ty) = ty else {
                let mut statements = Vec::new();
                let block = self.handler(name, Some(Type::String), &handler.body, paths, |text| {
                    statements.push(Stmt::Store {
                        local: text,
                        path: Vec::new(),
                        value: Expr {
                            kind: ExprKind::ToString(Box::new(read(whole, Type::Error, span))),
                            ty: Type::String,
                            span,
                        },
                    });
                    Some((text, whole))
                });
                statements.extend(block);
                otherwise.get_or_insert(statements);
                continue;
            };
            // How the values it is for are kept. Its own type is the first.
            let lists = match ty {
                None => Vec::new(),
                Some(Type::Class(id)) => {
                    let mut classes = self.descendants(id);
                    classes.sort_by_key(|class| *class != id);
                    let lists = classes.into_iter();
                    lists.map(|id| self.list_of(Type::Struct(id))).collect()
                }
                Some(ty) => vec![self.list_of(ty)],
            };
            let lists = lists.into_iter().filter_map(|list| match list {
                Type::List(id) => Some(id),
                _ => None,
            });
            let lists: Vec<ListId> = lists.collect();
            let mut statements = Vec::new();
            let block = self.handler(name, ty, &handler.body, paths, |local| {
                if let Some(ty) = ty {
                    statements.push(Stmt::Store {
                        local,
                        path: Vec::new(),
                        value: value_of(whole, ty, span),
                    });
                }
                None
            });
            statements.extend(block);
            is_wrong |= ty.is_none();
            if let (Some(ty), Some(first)) = (ty, lists.first()) {
                if handled.contains(first) {
                    self.error(span, "the errors of this type are already handled above");
                }
                handled.extend(&lists);
                let condition = match ty {
                    Type::Class(id) => self.is_instance(whole, id),
                    _ => Expr {
                        kind: ExprKind::IsError(whole, *first),
                        ty: Type::Bool,
                        span,
                    },
                };
                branches.push((condition, statements));
            }
        }
        // A type that is wrong was reported, so what it leaves out is not.
        let handles_all = otherwise.is_some() || is_wrong;
        let otherwise = otherwise.unwrap_or_else(|| vec![Stmt::PassOn(whole)]);
        Stmt::Try {
            body,
            error: whole,
            handled: (!handles_all).then_some(handled),
            handler: if branches.is_empty() {
                otherwise
            } else {
                vec![Stmt::If {
                    branches,
                    otherwise,
                }]
            },
        }
    }

    /// The type of the errors that a handler is for and the name of its variable. The type
    /// is `None` if it handles all, and `Some(None)` if it is wrong.
    fn type_and_name(
        &mut self,
        handler: &'a ast::Handler,
    ) -> (Option<Option<Type>>, Option<&'a ast::Name>) {
        let name = handler.name.as_ref();
        if let Some(written) = &handler.ty {
            let ty = self.value_type(written);
            return (Some(self.handled_type(ty, written.name.span)), name);
        }
        let Some(alone) = name else {
            return (None, None);
        };
        if alone.text == MARKER {
            self.complete_errors();
            return (None, None);
        }
        let is_type = matches!(
            self.item_named(&alone.text),
            Some(Item::Struct(_) | Item::Template(_))
        );
        // The name of a type that is misspelled would become a variable, and the handler
        // would take every error.
        if !is_type && !alone.text.starts_with(|c: char| c.is_uppercase()) {
            return (None, name);
        }
        let ty = self.value_type(&ast::TypeRef::named(alone.clone()));
        (Some(self.handled_type(ty, alone.span)), None)
    }

    fn handled_type(&mut self, ty: Option<Type>, span: Span) -> Option<Type> {
        let ty = ty?;
        if matches!(ty, Type::Struct(_) | Type::Class(_)) {
            return Some(ty);
        }
        let shown = self.show(ty);
        let keyword = if self.is_high() { "except" } else { "catch" };
        self.diagnostics.push(
            Diagnostic::error(span, format!("`{shown}` is not a struct, enum or class"))
                .with_help(format!("`{keyword} error` handles every error, as a text")),
        );
        None
    }

    /// Checks the body of a handler, whose variable `set` gives a value. If that is the
    /// text of an error, `set` returns it with the variable of the error.
    fn handler(
        &mut self,
        name: Option<&'a ast::Name>,
        ty: Option<Type>,
        body: &'a ast::Block,
        paths: &mut Branches<'a>,
        set: impl FnOnce(LocalId) -> Option<(LocalId, LocalId)>,
    ) -> Vec<Stmt> {
        let is_new = name.is_some_and(|name| !self.is_declared(&name.text));
        if let Some(local) = name.and_then(|name| self.declare(name, LocalKind::Error, ty)) {
            self.errors.extend(set(local));
        }
        let body = self.branch(body, paths);
        if let Some(name) = name.filter(|_| is_new) {
            self.leave(name.text.as_str());
        }
        body
    }

    /// Finds which high-level functions can fail, and reports errors that no other
    /// function handles or declares.
    pub(super) fn check_failures(&mut self, functions: &mut [Function]) {
        let failures: Vec<Failures> = functions.iter().map(Failures::of).collect();
        let is_high: Vec<bool> = functions
            .iter()
            .enumerate()
            .map(|(index, function)| {
                let module = &self.modules[function.module];
                // What sorts can fail if what it is given can.
                module.program.level == ast::Level::High
                    || module.name == BUILTINS
                    || self.closures.is_made_for(FunctionId(index))
            })
            .collect();
        let mut callers = vec![Vec::new(); functions.len()];
        let mut found = Vec::new();
        for (index, failures) in failures.iter().enumerate() {
            for (callee, ..) in &failures.calls {
                callers[*callee].push(index);
            }
            if functions[index].throws || is_high[index] && !failures.throws.is_empty() {
                functions[index].throws = true;
                found.push(index);
            }
        }
        while let Some(index) = found.pop() {
            for &caller in &callers[index] {
                if is_high[caller] && !functions[caller].throws {
                    functions[caller].throws = true;
                    found.push(caller);
                }
            }
        }

        let more = "add `catch error { }` after the others, or write `throws` before the `{` of this function";
        let help = "put it inside a `try`, or write `throws` before the `{` of this function";
        for (index, failures) in failures.iter().enumerate() {
            let function = &functions[index];
            if function.throws {
                continue;
            }
            let mut errors: Vec<_> = failures
                .throws
                .iter()
                .map(|(span, message, is_partial)| (*span, message.to_string(), *is_partial))
                .collect();
            let mut calls: Vec<_> = failures.calls.iter().collect();
            calls.sort_by_key(|(_, span, _)| (span.start, Reverse(span.end)));
            let mut guest_span: Option<Span> = None;
            for (callee, span, is_partial) in calls {
                let guest = self.guest_of_module(functions[*callee].module);
                if let (Some(guest), true) = (guest, functions[*callee].module != function.module) {
                    // One expression can ask it for several things.
                    let is_known = guest_span
                        .is_some_and(|known| known.start <= span.start && span.end <= known.end);
                    if functions[*callee].throws && !is_known {
                        guest_span = Some(*span);
                        let name = guest.name();
                        let message = if *is_partial {
                            format!("{name} can fail with other errors than those handled here")
                        } else {
                            format!("{name} can fail here, but nothing handles its error")
                        };
                        errors.push((*span, message, *is_partial));
                    }
                } else if functions[*callee].throws {
                    let name = &functions[*callee].name;
                    let is_unnamed = self.closures.is_made_for(FunctionId(*callee));
                    let message = if *is_partial && is_unnamed {
                        "this function can fail with other errors than those handled here"
                            .to_string()
                    } else if *is_partial {
                        format!("`{name}` can fail with other errors than those handled here")
                    } else if is_unnamed {
                        "a function given here can fail, but nothing handles its error".to_string()
                    } else {
                        format!("`{name}` can fail, but nothing handles its error")
                    };
                    errors.push((*span, message, *is_partial));
                }
            }
            errors.sort_by_key(|(span, ..)| span.start);
            for (span, message, is_partial) in errors {
                let help = if self.bodies[index].function.is_script {
                    "call it in a function that handles the error, such as `main`"
                } else if is_partial {
                    more
                } else {
                    help
                };
                let error = Diagnostic::error(span, message).with_help(help);
                self.reported.push((function.module, error));
            }
        }
    }
}

/// What in a function can end it with an error.
#[derive(Default)]
struct Failures {
    /// Each place, with what to say if nothing handles its error, and whether it is in a
    /// `try` that handles others.
    throws: Vec<(Span, &'static str, bool)>,
    /// The index of each function called, which may fail or not, and the same.
    calls: Vec<(usize, Span, bool)>,
    /// What the `try` statements around handle.
    handled: Vec<ListId>,
}

/// Reads a variable.
fn read(local: LocalId, ty: Type, span: Span) -> Expr {
    Expr {
        kind: ExprKind::Local(local),
        ty,
        span,
    }
}

/// What an error is, once its type is known.
fn value_of(whole: LocalId, ty: Type, span: Span) -> Expr {
    if matches!(ty, Type::Class(_)) {
        return Expr {
            kind: ExprKind::ToAny(Box::new(read(whole, Type::Error, span))),
            ty,
            span,
        };
    }
    Expr {
        kind: ExprKind::ErrorValue(whole),
        ty,
        span,
    }
}

impl Failures {
    fn of(function: &Function) -> Self {
        let mut found = Self::default();
        found.statements(&function.body);
        found
    }

    fn statements(&mut self, statements: &[Stmt]) {
        for statement in statements {
            self.statement(statement);
        }
    }

    fn statement(&mut self, statement: &Stmt) {
        match statement {
            Stmt::StoreAll(stores) => {
                for (_, path, value) in stores {
                    self.expr(value);
                    for step in path.iter().filter_map(Step::expr) {
                        self.expr(step);
                    }
                }
            }
            Stmt::Store { path, value, .. } | Stmt::Append { path, value, .. } => {
                self.expr(value);
                for expr in path.iter().filter_map(Step::expr) {
                    self.expr(expr);
                }
            }
            Stmt::Return(value) => {
                if let Some(value) = value {
                    self.expr(value);
                }
            }
            Stmt::If {
                branches,
                otherwise,
            } => {
                for (condition, body) in branches {
                    self.expr(condition);
                    self.statements(body);
                }
                self.statements(otherwise);
            }
            Stmt::Loop {
                condition,
                body,
                step,
            } => {
                if let Some(condition) = condition {
                    self.expr(condition);
                }
                self.statements(body);
                self.statements(step);
            }
            Stmt::For {
                start, end, body, ..
            } => {
                self.expr(start);
                self.expr(end);
                self.statements(body);
            }
            Stmt::Throw(error) => {
                self.expr(error);
                let is_handled = matches!(error.ty, Type::List(id) if self.handled.contains(&id));
                if !is_handled {
                    self.fails(error.span, "nothing handles this error");
                }
            }
            Stmt::Try {
                body,
                handled,
                handler,
                ..
            } => {
                // Without `handled`, nothing in the body gets past the handler.
                if let Some(handled) = handled {
                    let around = self.handled.len();
                    self.handled.extend(handled);
                    self.statements(body);
                    self.handled.truncate(around);
                }
                self.statements(handler);
            }
            Stmt::Finally { body, last, .. } => {
                self.statements(body);
                self.statements(last);
            }
            Stmt::Block(statements) => self.statements(statements),
            Stmt::PassOn(_)
            | Stmt::Declare(_)
            | Stmt::Release(_)
            | Stmt::At(_)
            | Stmt::Finished(..)
            | Stmt::Break(_)
            | Stmt::Continue(_) => {}
            Stmt::Expr(expr) => self.expr(expr),
        }
    }

    fn fails(&mut self, span: Span, message: &'static str) {
        self.throws.push((span, message, !self.handled.is_empty()));
    }

    fn expr(&mut self, expr: &Expr) {
        if let ExprKind::Do(statements, _) = &expr.kind {
            self.statements(statements);
        }
        for child in expr.children() {
            self.expr(child);
        }
        match &expr.kind {
            ExprKind::Convert(operand) if operand.ty == Type::String => {
                let message = "a string may not hold a number, and nothing handles that error";
                self.fails(expr.span, message);
            }
            ExprKind::Sync(SyncOp::Await, _) => {
                self.fails(
                    expr.span,
                    "the task can fail, and nothing handles its error",
                );
            }
            ExprKind::Sync(SyncOp::Receive, _) => {
                let message = "the channel may be closed, and nothing handles that error";
                self.fails(expr.span, message);
            }
            ExprKind::Call(callee, _) => {
                let is_partial = !self.handled.is_empty();
                self.calls.push((callee.0, expr.span, is_partial));
            }
            _ => {}
        }
    }
}
