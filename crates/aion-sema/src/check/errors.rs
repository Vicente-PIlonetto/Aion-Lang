//! Errors that a program can handle: raising them, `try`, and which functions can
//! fail.

use super::{Branches, Checker, LocalKind};
use crate::hir::{self, Expr, ExprKind, Function, Local, LocalId, Step, Stmt, Type};
use aion_ast as ast;
use aion_diagnostics::{Diagnostic, Span};

impl<'a> Checker<'a> {
    pub(super) fn throw(&mut self, error: &'a ast::Expr, span: Span) -> Option<Stmt> {
        let mut error = self.expr(error, Some(Type::String))?;
        if error.ty != Type::String {
            let ty = self.show(error.ty);
            let message = format!("an error is a `string`, but this is `{ty}`");
            let mut diagnostic = Diagnostic::error(error.span, message);
            if self.has_text(error.ty) {
                diagnostic = diagnostic.with_help("convert it with `string(...)`");
            }
            self.diagnostics.push(diagnostic);
            return None;
        }
        // What is reported is the statement.
        error.span = span;
        Some(Stmt::Throw(error))
    }

    /// Also returns whether running it can continue with the statement after it.
    pub(super) fn try_statement(
        &mut self,
        body: &'a ast::Block,
        error: Option<&'a ast::Name>,
        handler: &'a ast::Block,
    ) -> (Option<Stmt>, bool) {
        let mut paths = Branches::default();
        let body = self.branch(body, &mut paths);

        let is_new = error.is_some_and(|name| !self.scope.contains_key(name.text.as_str()));
        let local = if let Some(name) = error {
            self.declare(name, LocalKind::Error, Some(Type::String))
        } else {
            self.locals.push(Local {
                name: String::new(),
                ty: Type::String,
            });
            Some(LocalId(self.locals.len() - 1))
        };
        let handler = self.branch(handler, &mut paths);
        if let Some(name) = error.filter(|_| is_new) {
            self.scope.remove(name.text.as_str());
        }
        let statement = local.map(|error| Stmt::Try {
            body,
            error,
            handler,
        });
        (statement, self.join(paths))
    }

    /// Finds which high-level functions can fail, and reports errors that no other
    /// function handles or declares.
    pub(super) fn check_failures(&mut self, functions: &mut [Function]) {
        let failures: Vec<Failures> = functions.iter().map(Failures::of).collect();
        let is_high: Vec<bool> = functions
            .iter()
            .map(|function| self.modules[function.module].program.level == ast::Level::High)
            .collect();
        let mut callers = vec![Vec::new(); functions.len()];
        let mut found = Vec::new();
        for (index, failures) in failures.iter().enumerate() {
            for (callee, _) in &failures.calls {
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

        let help = "put it inside a `try`, or write `throws` before the `{` of this function";
        for (index, failures) in failures.iter().enumerate() {
            let function = &functions[index];
            if function.throws {
                continue;
            }
            let mut errors: Vec<_> = failures
                .throws
                .iter()
                .map(|(span, message)| (*span, message.to_string()))
                .collect();
            for (callee, span) in &failures.calls {
                if functions[*callee].throws {
                    let name = &functions[*callee].name;
                    let message = format!("`{name}` can fail, but nothing handles its error");
                    errors.push((*span, message));
                }
            }
            errors.sort_by_key(|(span, _)| span.start);
            for (span, message) in errors {
                let error = Diagnostic::error(span, message).with_help(help);
                self.reported.push((function.module, error));
            }
        }
    }
}

/// What in a function can end it with an error.
#[derive(Default)]
struct Failures {
    /// Each place, with what to say if nothing handles its error.
    throws: Vec<(Span, &'static str)>,
    /// The index of each function called, which may fail or not.
    calls: Vec<(usize, Span)>,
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
            Stmt::Store { path, value, .. } | Stmt::Append { path, value, .. } => {
                self.expr(value);
                for step in path {
                    if let Step::Index(index) = step {
                        self.expr(&index.value);
                    }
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
            Stmt::Loop { condition, body } => {
                if let Some(condition) = condition {
                    self.expr(condition);
                }
                self.statements(body);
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
                self.throws.push((error.span, "nothing handles this error"));
            }
            // Nothing in the body gets past the handler.
            Stmt::Try { handler, .. } => self.statements(handler),
            Stmt::Block(statements) => self.statements(statements),
            Stmt::Break | Stmt::Continue => {}
            Stmt::Expr(expr) => self.expr(expr),
        }
    }

    fn expr(&mut self, expr: &Expr) {
        match &expr.kind {
            ExprKind::Int(_)
            | ExprKind::Float(_)
            | ExprKind::Bool(_)
            | ExprKind::Str(_)
            | ExprKind::Print(None, _)
            | ExprKind::Local(_) => {}
            ExprKind::Neg(operand)
            | ExprKind::Not(operand)
            | ExprKind::Field(operand, _)
            | ExprKind::Length(operand)
            | ExprKind::ToString(operand)
            | ExprKind::Print(Some(operand), _) => self.expr(operand),
            ExprKind::Convert(operand) => {
                self.expr(operand);
                if operand.ty == Type::String {
                    let message = "a string may not hold a number, and nothing handles that error";
                    self.throws.push((expr.span, message));
                }
            }
            ExprKind::Arith(_, lhs, rhs)
            | ExprKind::Quotient(lhs, rhs)
            | ExprKind::Compare(_, lhs, rhs)
            | ExprKind::And(lhs, rhs)
            | ExprKind::Or(lhs, rhs) => {
                self.expr(lhs);
                self.expr(rhs);
            }
            ExprKind::Element(base, hir::Index { value, .. }) => {
                self.expr(base);
                self.expr(value);
            }
            ExprKind::Call(callee, args) => {
                self.exprs(args);
                self.calls.push((callee.0, expr.span));
            }
            ExprKind::Struct(fields) => {
                for (_, value) in fields {
                    self.expr(value);
                }
            }
            ExprKind::List(values) | ExprKind::Concat(values) => self.exprs(values),
        }
    }

    fn exprs(&mut self, exprs: &[Expr]) {
        for expr in exprs {
            self.expr(expr);
        }
    }
}
