use std::collections::HashMap;

use crate::hir::{self, ArithOp, CompareOp, FunctionId, Type};
use aion_ast::{self as ast, BinaryOp, UnaryOp};
use aion_diagnostics::{Diagnostic, Span};

const PRINT: &str = "print";

/// Checks a parsed file as a complete program. On failure, returns every
/// error found.
pub fn check(program: &ast::Program) -> Result<hir::Program, Vec<Diagnostic>> {
    let mut checker = Checker {
        functions: HashMap::new(),
        diagnostics: Vec::new(),
    };
    for import in &program.imports {
        checker.error(import.span, "imports are not supported yet");
    }
    checker.declare_functions(&program.functions);

    let mut functions = Vec::new();
    for function in &program.functions {
        functions.push(hir::Function {
            name: function.name.text.clone(),
            // Failed expressions are dropped, which is safe because each one
            // left a diagnostic and so no program is returned.
            body: function
                .body
                .iter()
                .filter_map(|e| checker.expr(e))
                .collect(),
        });
    }

    match checker.functions.get("main") {
        Some(&main) if checker.diagnostics.is_empty() => Ok(hir::Program { functions, main }),
        Some(_) => Err(checker.diagnostics),
        None => {
            checker.diagnostics.push(
                Diagnostic::error(Span::new(0, 0), "program has no `main` function")
                    .with_help("add `fn main() { }`"),
            );
            Err(checker.diagnostics)
        }
    }
}

struct Checker<'a> {
    functions: HashMap<&'a str, FunctionId>,
    diagnostics: Vec<Diagnostic>,
}

impl<'a> Checker<'a> {
    fn error(&mut self, span: Span, message: impl Into<String>) {
        self.diagnostics.push(Diagnostic::error(span, message));
    }

    fn declare_functions(&mut self, functions: &'a [ast::Function]) {
        for (index, function) in functions.iter().enumerate() {
            let name = function.name.text.as_str();
            if name == PRINT {
                self.error(
                    function.name.span,
                    "`print` is a built-in function and cannot be redefined",
                );
            } else if self.functions.contains_key(name) {
                self.error(
                    function.name.span,
                    format!("function `{name}` is already defined"),
                );
            } else {
                self.functions.insert(name, FunctionId(index));
            }
        }
    }

    /// Checks an expression. `None` means it is invalid and already reported,
    /// so callers must not report a consequence of it.
    fn expr(&mut self, expr: &ast::Expr) -> Option<hir::Expr> {
        let (kind, ty) = match &expr.kind {
            ast::ExprKind::Int(value) => match i64::try_from(*value) {
                Ok(value) => (hir::ExprKind::Int(value), Type::Int),
                Err(_) => return self.literal_too_large(expr.span),
            },
            ast::ExprKind::Bool(value) => (hir::ExprKind::Bool(*value), Type::Bool),
            ast::ExprKind::Str(value) => (hir::ExprKind::Str(value.clone()), Type::String),
            ast::ExprKind::Name(name) => {
                let message = if name == PRINT || self.functions.contains_key(name.as_str()) {
                    format!("function `{name}` must be called")
                } else {
                    format!("unknown name `{name}`")
                };
                self.error(expr.span, message);
                return None;
            }
            ast::ExprKind::Unary { op, operand } => self.unary(*op, operand, expr.span)?,
            ast::ExprKind::Binary { op, lhs, rhs } => self.binary(*op, lhs, rhs, expr.span)?,
            ast::ExprKind::Call { callee, args } => self.call(callee, args, expr.span)?,
        };
        Some(hir::Expr {
            kind,
            ty,
            span: expr.span,
        })
    }

    fn literal_too_large<T>(&mut self, span: Span) -> Option<T> {
        self.error(span, "integer literal does not fit in `int`");
        None
    }

    fn unary(
        &mut self,
        op: UnaryOp,
        operand: &ast::Expr,
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        // The smallest `int` has no positive counterpart, so a negated literal
        // is range-checked as a whole.
        if let (UnaryOp::Neg, ast::ExprKind::Int(magnitude)) = (op, &operand.kind) {
            return match 0i64.checked_sub_unsigned(*magnitude) {
                Some(value) => Some((hir::ExprKind::Int(value), Type::Int)),
                None => self.literal_too_large(span),
            };
        }

        let operand = self.expr(operand)?;
        match (op, operand.ty) {
            (UnaryOp::Neg, Type::Int) => Some((hir::ExprKind::Neg(Box::new(operand)), Type::Int)),
            (UnaryOp::Not, Type::Bool) => Some((hir::ExprKind::Not(Box::new(operand)), Type::Bool)),
            (_, ty) => {
                let symbol = op.symbol();
                self.error(
                    span,
                    format!("operator `{symbol}` cannot be applied to `{ty}`"),
                );
                None
            }
        }
    }

    fn binary(
        &mut self,
        op: BinaryOp,
        lhs: &ast::Expr,
        rhs: &ast::Expr,
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        // Check both sides before giving up, to report errors in each.
        let (lhs, rhs) = (self.expr(lhs), self.expr(rhs));
        let (lhs, rhs) = (Box::new(lhs?), Box::new(rhs?));
        let types = (lhs.ty, rhs.ty);

        let arith = |op, lhs, rhs| (hir::ExprKind::Arith(op, lhs, rhs), Type::Int);
        let compare = |op, lhs, rhs| (hir::ExprKind::Compare(op, lhs, rhs), Type::Bool);
        Some(match (op, types) {
            (BinaryOp::Add, (Type::Int, Type::Int)) => arith(ArithOp::Add, lhs, rhs),
            (BinaryOp::Sub, (Type::Int, Type::Int)) => arith(ArithOp::Sub, lhs, rhs),
            (BinaryOp::Mul, (Type::Int, Type::Int)) => arith(ArithOp::Mul, lhs, rhs),
            (BinaryOp::Div, (Type::Int, Type::Int)) => arith(ArithOp::Div, lhs, rhs),
            (BinaryOp::Rem, (Type::Int, Type::Int)) => arith(ArithOp::Rem, lhs, rhs),
            (BinaryOp::Eq, (Type::Int, Type::Int) | (Type::Bool, Type::Bool)) => {
                compare(CompareOp::Eq, lhs, rhs)
            }
            (BinaryOp::Ne, (Type::Int, Type::Int) | (Type::Bool, Type::Bool)) => {
                compare(CompareOp::Ne, lhs, rhs)
            }
            (BinaryOp::Lt, (Type::Int, Type::Int)) => compare(CompareOp::Lt, lhs, rhs),
            (BinaryOp::Le, (Type::Int, Type::Int)) => compare(CompareOp::Le, lhs, rhs),
            (BinaryOp::Gt, (Type::Int, Type::Int)) => compare(CompareOp::Gt, lhs, rhs),
            (BinaryOp::Ge, (Type::Int, Type::Int)) => compare(CompareOp::Ge, lhs, rhs),
            (BinaryOp::And, (Type::Bool, Type::Bool)) => (hir::ExprKind::And(lhs, rhs), Type::Bool),
            (BinaryOp::Or, (Type::Bool, Type::Bool)) => (hir::ExprKind::Or(lhs, rhs), Type::Bool),
            (_, (left, right)) => {
                let symbol = op.symbol();
                self.error(
                    span,
                    format!("operator `{symbol}` cannot be applied to `{left}` and `{right}`"),
                );
                return None;
            }
        })
    }

    fn call(
        &mut self,
        callee: &ast::Name,
        args: &[ast::Expr],
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        let name = callee.text.as_str();
        let function = self.functions.get(name).copied();
        if function.is_none() && name != PRINT {
            self.error(callee.span, format!("unknown function `{name}`"));
        }
        // Arguments are checked even if the call is wrong, to report their
        // own errors.
        let checked: Vec<Option<hir::Expr>> = args.iter().map(|arg| self.expr(arg)).collect();

        if let Some(id) = function {
            self.expect_args(name, 0, args.len(), span)?;
            return Some((hir::ExprKind::Call(id), Type::Void));
        }
        if name != PRINT {
            return None;
        }
        self.expect_args(name, 1, args.len(), span)?;
        let arg = checked.into_iter().next()??;
        if arg.ty == Type::Void {
            self.error(arg.span, "cannot print a value of type `void`");
            return None;
        }
        Some((hir::ExprKind::Print(Box::new(arg)), Type::Void))
    }

    fn expect_args(&mut self, name: &str, wanted: usize, given: usize, span: Span) -> Option<()> {
        if wanted == given {
            return Some(());
        }
        let noun = if wanted == 1 { "argument" } else { "arguments" };
        let verb = if given == 1 { "was" } else { "were" };
        self.error(
            span,
            format!("`{name}` takes {wanted} {noun}, but {given} {verb} given"),
        );
        None
    }
}
