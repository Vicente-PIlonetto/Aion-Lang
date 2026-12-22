use std::collections::HashMap;

use crate::hir::{self, ArithOp, CompareOp, FunctionId, Local, LocalId, Type};
use aion_ast::{self as ast, BinaryOp, UnaryOp};
use aion_diagnostics::{Diagnostic, Span};

const PRINT: &str = "print";
const MAIN: &str = "main";

/// Checks a parsed file as a complete program. On failure, returns every
/// error found.
pub fn check(program: &ast::Program) -> Result<hir::Program, Vec<Diagnostic>> {
    let mut checker = Checker {
        functions: HashMap::new(),
        signatures: Vec::new(),
        diagnostics: Vec::new(),
        scope: HashMap::new(),
        locals: Vec::new(),
        function: "",
        result: None,
        loops: Vec::new(),
        reachable: true,
    };
    for import in &program.imports {
        checker.error(import.span, "imports are not supported yet");
    }
    checker.declare_functions(&program.functions);

    let functions = program
        .functions
        .iter()
        .enumerate()
        .map(|(index, function)| checker.function(function, index))
        .collect();

    match checker.functions.get(MAIN) {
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

/// A function's types. `None` stands for a type that is wrong and already
/// reported.
#[derive(Clone)]
struct Signature {
    params: Vec<Option<Type>>,
    result: Option<Type>,
}

#[derive(Clone, Copy)]
enum LocalKind {
    Let,
    Var,
    Param,
    Loop,
}

/// What a name means inside the current function.
#[derive(Clone, Copy)]
struct Binding {
    kind: LocalKind,
    /// `None` if the type is unknown because of an error already reported.
    local: Option<(LocalId, Type)>,
}

struct Checker<'a> {
    functions: HashMap<&'a str, FunctionId>,
    /// Indexed by `FunctionId`.
    signatures: Vec<Signature>,
    diagnostics: Vec<Diagnostic>,

    // State of the function being checked.
    /// Every visible variable.
    scope: HashMap<&'a str, Binding>,
    locals: Vec<Local>,
    function: &'a str,
    result: Option<Type>,
    /// For each loop around the current statement, whether a `break` that can
    /// run leaves it.
    loops: Vec<bool>,
    /// Whether any path leads to the current statement.
    reachable: bool,
}

impl<'a> Checker<'a> {
    fn error(&mut self, span: Span, message: impl Into<String>) {
        self.diagnostics.push(Diagnostic::error(span, message));
    }

    // Functions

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

            let params = function
                .params
                .iter()
                .map(|param| self.value_type(&param.ty))
                .collect();
            let result = match &function.result {
                Some(ty) => self.resolve_type(ty),
                None => Some(Type::Void),
            };
            let returns_value = result.is_some_and(|ty| ty != Type::Void);
            if name == MAIN && (returns_value || !function.params.is_empty()) {
                self.error(
                    function.name.span,
                    "`main` cannot take parameters or return a value",
                );
            }
            self.signatures.push(Signature { params, result });
        }
    }

    fn is_function(&self, name: &str) -> bool {
        name == PRINT || self.functions.contains_key(name)
    }

    fn resolve_type(&mut self, name: &ast::Name) -> Option<Type> {
        match name.text.as_str() {
            "int" => Some(Type::Int),
            "bool" => Some(Type::Bool),
            "string" => Some(Type::String),
            "void" => Some(Type::Void),
            unknown => {
                self.error(name.span, format!("unknown type `{unknown}`"));
                None
            }
        }
    }

    /// Resolves the type of a variable or parameter.
    fn value_type(&mut self, name: &ast::Name) -> Option<Type> {
        let ty = self.resolve_type(name)?;
        if ty == Type::Void {
            self.error(name.span, "`void` can only be used as a result type");
            return None;
        }
        Some(ty)
    }

    fn function(&mut self, function: &'a ast::Function, index: usize) -> hir::Function {
        self.scope.clear();
        self.locals.clear();
        let signature = self.signatures[index].clone();
        for (param, ty) in function.params.iter().zip(&signature.params) {
            self.declare(&param.name, LocalKind::Param, *ty);
        }

        self.function = &function.name.text;
        self.result = signature.result;

        let (body, completes) = self.block(&function.body);
        let result = signature.result.unwrap_or(Type::Void);
        if result != Type::Void && completes {
            let name = self.function;
            self.error(
                function.body.close,
                format!("function `{name}` can end without returning `{result}`"),
            );
        }
        hir::Function {
            name: function.name.text.clone(),
            locals: std::mem::take(&mut self.locals),
            param_count: function.params.len(),
            result,
            body,
        }
    }

    // Statements

    /// Checks a block in its own scope. Also returns whether running it can
    /// reach its end.
    fn block(&mut self, block: &'a ast::Block) -> (Vec<hir::Stmt>, bool) {
        let mut statements = Vec::new();
        let mut completes = true;
        let mut declared = Vec::new();
        let block_reachable = self.reachable;
        for statement in &block.statements {
            if let ast::Stmt::Let { name, .. } = statement {
                if !self.scope.contains_key(name.text.as_str()) {
                    declared.push(name.text.as_str());
                }
            }
            self.reachable = block_reachable && completes;
            let (checked, statement_completes) = self.statement(statement);
            // Failed statements are dropped, which is safe because each one
            // left a diagnostic and so no program is returned.
            statements.extend(checked);
            completes &= statement_completes;
        }
        self.reachable = block_reachable;
        for name in declared {
            self.scope.remove(name);
        }
        (statements, completes)
    }

    /// Checks a statement. Also returns whether running it can continue with
    /// the statement after it, which is known even if the check fails.
    fn statement(&mut self, statement: &'a ast::Stmt) -> (Option<hir::Stmt>, bool) {
        match statement {
            ast::Stmt::Return { .. } => (self.simple_statement(statement), false),
            ast::Stmt::If {
                branches,
                otherwise,
            } => {
                let mut completes = false;
                let mut checked = Vec::new();
                for branch in branches {
                    let condition = self.condition(&branch.condition);
                    let (body, body_completes) = self.block(&branch.body);
                    completes |= body_completes;
                    checked.extend(condition.map(|condition| (condition, body)));
                }
                let otherwise = match otherwise {
                    Some(block) => {
                        let (body, body_completes) = self.block(block);
                        completes |= body_completes;
                        body
                    }
                    None => {
                        completes = true;
                        Vec::new()
                    }
                };
                let statement = hir::Stmt::If {
                    branches: checked,
                    otherwise,
                };
                (Some(statement), completes)
            }
            ast::Stmt::While { condition, body } => {
                let condition = self.condition(condition);
                let (body, _) = self.loop_body(body);
                let statement = condition.map(|condition| hir::Stmt::Loop {
                    condition: Some(condition),
                    body,
                });
                (statement, true)
            }
            ast::Stmt::Loop { body } => {
                let (body, has_break) = self.loop_body(body);
                let statement = hir::Stmt::Loop {
                    condition: None,
                    body,
                };
                (Some(statement), has_break)
            }
            ast::Stmt::For {
                name,
                start,
                end,
                inclusive,
                body,
            } => {
                let start = self.expr(start);
                let start = self.expect(start, Some(Type::Int));
                let end = self.expr(end);
                let end = self.expect(end, Some(Type::Int));

                let is_new = !self.scope.contains_key(name.text.as_str());
                let variable = self.declare(name, LocalKind::Loop, Some(Type::Int));
                let (body, _) = self.loop_body(body);
                if is_new {
                    self.scope.remove(name.text.as_str());
                }
                let parts = variable.zip(start.zip(end));
                let statement = parts.map(|(variable, (start, end))| hir::Stmt::For {
                    variable,
                    start,
                    end,
                    inclusive: *inclusive,
                    body,
                });
                // The range may be empty.
                (statement, true)
            }
            ast::Stmt::Break(span) => {
                match self.loops.last_mut() {
                    Some(has_break) => *has_break |= self.reachable,
                    None => self.error(*span, "`break` outside of a loop"),
                }
                (Some(hir::Stmt::Break), false)
            }
            ast::Stmt::Continue(span) => {
                if self.loops.is_empty() {
                    self.error(*span, "`continue` outside of a loop");
                }
                (Some(hir::Stmt::Continue), false)
            }
            ast::Stmt::Let { .. } | ast::Stmt::Assign { .. } | ast::Stmt::Expr(_) => {
                (self.simple_statement(statement), true)
            }
        }
    }

    fn condition(&mut self, condition: &ast::Expr) -> Option<hir::Expr> {
        let condition = self.expr(condition);
        self.expect(condition, Some(Type::Bool))
    }

    /// Checks the body of a loop. Also returns whether a `break` can leave it.
    fn loop_body(&mut self, body: &'a ast::Block) -> (Vec<hir::Stmt>, bool) {
        self.loops.push(false);
        let (body, _) = self.block(body);
        let has_break = self.loops.pop().unwrap_or(false);
        (body, has_break)
    }

    /// Checks a statement that contains no other statements.
    fn simple_statement(&mut self, statement: &'a ast::Stmt) -> Option<hir::Stmt> {
        match statement {
            ast::Stmt::Let {
                name,
                mutable,
                ty,
                value,
            } => {
                let annotation = ty.as_ref().map(|ty| self.value_type(ty));
                // The value is checked first, so it cannot refer to the
                // variable being declared.
                let value = self.expr(value);
                let (ty, value) = match annotation {
                    Some(ty) => (ty, self.expect(value, ty)),
                    None => {
                        let value = self.storable(value);
                        (value.as_ref().map(|value| value.ty), value)
                    }
                };
                let kind = if *mutable {
                    LocalKind::Var
                } else {
                    LocalKind::Let
                };
                let id = self.declare(name, kind, ty);
                Some(hir::Stmt::Store(id?, value?))
            }
            ast::Stmt::Assign { target, op, value } => {
                let value = self.expr(value);
                let (id, ty) = self.assignable(target)?;
                if let Some(op) = op {
                    let current = hir::Expr {
                        kind: hir::ExprKind::Local(id),
                        ty,
                        span: target.span,
                    };
                    let value = value?;
                    let span = target.span.to(value.span);
                    let (kind, ty) = self.operation(*op, current, value, span)?;
                    return Some(hir::Stmt::Store(id, hir::Expr { kind, ty, span }));
                }
                Some(hir::Stmt::Store(id, self.expect(value, Some(ty))?))
            }
            ast::Stmt::Return { span, value: None } => match self.result? {
                Type::Void => Some(hir::Stmt::Return(None)),
                ty => {
                    self.error(*span, format!("expected a value of type `{ty}`"));
                    None
                }
            },
            ast::Stmt::Return {
                value: Some(value), ..
            } => {
                let span = value.span;
                let value = self.expr(value);
                let result = self.result?;
                if result == Type::Void {
                    let name = self.function;
                    self.error(span, format!("function `{name}` does not return a value"));
                    return None;
                }
                Some(hir::Stmt::Return(Some(self.expect(value, Some(result))?)))
            }
            ast::Stmt::Expr(expr) => Some(hir::Stmt::Expr(self.expr(expr)?)),
            _ => unreachable!("`statement` handles statements with blocks"),
        }
    }

    /// Adds a variable to the current function.
    fn declare(
        &mut self,
        name: &'a ast::Name,
        kind: LocalKind,
        ty: Option<Type>,
    ) -> Option<LocalId> {
        if self.scope.contains_key(name.text.as_str()) {
            let name_text = &name.text;
            self.error(name.span, format!("`{name_text}` is already declared"));
            return None;
        }
        let local = ty.map(|ty| {
            let id = LocalId(self.locals.len());
            self.locals.push(Local {
                name: name.text.clone(),
                ty,
            });
            (id, ty)
        });
        self.scope.insert(&name.text, Binding { kind, local });
        local.map(|(id, _)| id)
    }

    /// Finds the variable an assignment changes.
    fn assignable(&mut self, target: &ast::Name) -> Option<(LocalId, Type)> {
        let name = &target.text;
        let Some(binding) = self.scope.get(name.as_str()).copied() else {
            if self.is_function(name) {
                self.error(
                    target.span,
                    format!("function `{name}` cannot be assigned to"),
                );
                return None;
            }
            self.diagnostics.push(
                Diagnostic::error(target.span, format!("unknown name `{name}`"))
                    .with_help(format!("declare it first, as in `var {name} = ...`")),
            );
            return None;
        };
        let (message, help) = match binding.kind {
            LocalKind::Var => return binding.local,
            LocalKind::Let => (
                format!("`{name}` is declared with `let` and cannot change"),
                "declare it with `var` instead",
            ),
            LocalKind::Param => (
                format!("parameter `{name}` cannot change"),
                "copy it into a `var` first",
            ),
            LocalKind::Loop => (
                format!("loop variable `{name}` cannot change"),
                "copy it into a `var`, or use `while` to control the steps",
            ),
        };
        self.diagnostics
            .push(Diagnostic::error(target.span, message).with_help(help));
        None
    }

    // Expressions. `None` means an expression is invalid and already reported,
    // so callers must not report a consequence of it.

    /// Checks that a value has the wanted type, if both are known.
    fn expect(&mut self, value: Option<hir::Expr>, wanted: Option<Type>) -> Option<hir::Expr> {
        let (value, wanted) = (value?, wanted?);
        if value.ty != wanted {
            let found = value.ty;
            self.error(value.span, format!("expected `{wanted}`, found `{found}`"));
            return None;
        }
        Some(value)
    }

    /// Checks that a value can be kept in a variable.
    fn storable(&mut self, value: Option<hir::Expr>) -> Option<hir::Expr> {
        let value = value?;
        if value.ty == Type::Void {
            self.error(value.span, "cannot store a value of type `void`");
            return None;
        }
        Some(value)
    }

    fn expr(&mut self, expr: &ast::Expr) -> Option<hir::Expr> {
        let (kind, ty) = match &expr.kind {
            ast::ExprKind::Int(value) => match i64::try_from(*value) {
                Ok(value) => (hir::ExprKind::Int(value), Type::Int),
                Err(_) => return self.literal_too_large(expr.span),
            },
            ast::ExprKind::Bool(value) => (hir::ExprKind::Bool(*value), Type::Bool),
            ast::ExprKind::Str(value) => (hir::ExprKind::Str(value.clone()), Type::String),
            ast::ExprKind::Name(name) => {
                if let Some(binding) = self.scope.get(name.as_str()) {
                    let (id, ty) = binding.local?;
                    (hir::ExprKind::Local(id), ty)
                } else {
                    let message = if self.is_function(name) {
                        format!("function `{name}` must be called")
                    } else {
                        format!("unknown name `{name}`")
                    };
                    self.error(expr.span, message);
                    return None;
                }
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
        self.operation(op, lhs?, rhs?, span)
    }

    /// Checks a binary operator whose operands are already checked.
    fn operation(
        &mut self,
        op: BinaryOp,
        lhs: hir::Expr,
        rhs: hir::Expr,
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        let (lhs, rhs) = (Box::new(lhs), Box::new(rhs));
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
        let is_variable = self.scope.contains_key(name);
        let function = self.functions.get(name).copied();
        if is_variable {
            self.error(
                callee.span,
                format!("`{name}` is a variable, not a function"),
            );
        } else if function.is_none() && name != PRINT {
            self.error(callee.span, format!("unknown function `{name}`"));
        }
        // Arguments are checked even if the call is wrong, to report their
        // own errors.
        let checked: Vec<Option<hir::Expr>> = args.iter().map(|arg| self.expr(arg)).collect();
        if is_variable {
            return None;
        }

        if let Some(id) = function {
            let signature = self.signatures[id.0].clone();
            self.expect_args(name, signature.params.len(), args.len(), span)?;
            let args: Vec<Option<hir::Expr>> = checked
                .into_iter()
                .zip(signature.params)
                .map(|(arg, ty)| self.expect(arg, ty))
                .collect();
            let args = args.into_iter().collect::<Option<Vec<_>>>()?;
            return Some((hir::ExprKind::Call(id, args), signature.result?));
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
