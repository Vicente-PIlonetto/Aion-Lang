use std::collections::HashMap;

use crate::hir::{self, ArithOp, CompareOp, FunctionId, IntType, Local, LocalId, Type};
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
            } else if Type::from_name(name).is_some() {
                self.type_name_reused(&function.name);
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

    fn type_name_reused(&mut self, name: &ast::Name) {
        let text = &name.text;
        self.error(
            name.span,
            format!("`{text}` is a built-in type and cannot be redefined"),
        );
    }

    fn resolve_type(&mut self, name: &ast::Name) -> Option<Type> {
        let ty = Type::from_name(&name.text);
        if ty.is_none() {
            self.error(name.span, format!("unknown type `{}`", name.text));
        }
        ty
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
            name_span: function.name.span,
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
                let start_is_literal = literal_type(start).is_some();
                let (mut start, end) = self.operands(start, end, None);
                if start_is_literal && end.as_ref().is_some_and(|end| end.ty == Type::Float) {
                    // The literal only followed the type of the end, which is
                    // where the mistake is.
                    start = None;
                }
                let start = self.integer(start);
                let ty = start.as_ref().map(|start| start.ty);
                let end = match ty {
                    Some(_) => self.expect(end, ty),
                    None => self.integer(end),
                };

                let is_new = !self.scope.contains_key(name.text.as_str());
                let variable = self.declare(name, LocalKind::Loop, ty);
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
        let condition = self.expr(condition, None);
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
                let value = self.expr(value, annotation.flatten());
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
                let binding = self.scope.get(target.text.as_str());
                let wanted = binding.and_then(|binding| binding.local);
                let value = self.expr(value, wanted.map(|(_, ty)| ty));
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
                let value = self.expr(value, self.result);
                let result = self.result?;
                if result == Type::Void {
                    let name = self.function;
                    self.error(span, format!("function `{name}` does not return a value"));
                    return None;
                }
                Some(hir::Stmt::Return(Some(self.expect(value, Some(result))?)))
            }
            ast::Stmt::Expr(expr) => Some(hir::Stmt::Expr(self.expr(expr, None)?)),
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
        if Type::from_name(&name.text).is_some() {
            self.type_name_reused(name);
        } else if self.scope.contains_key(name.text.as_str()) {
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
            let mut diagnostic =
                Diagnostic::error(value.span, format!("expected `{wanted}`, found `{found}`"));
            if wanted.is_number() && found.is_number() {
                diagnostic = diagnostic.with_help(format!("convert it with `{wanted}(...)`"));
            } else if wanted == Type::String && found != Type::Void {
                diagnostic = diagnostic.with_help("convert it with `string(...)`");
            }
            self.diagnostics.push(diagnostic);
            return None;
        }
        Some(value)
    }

    fn integer(&mut self, value: Option<hir::Expr>) -> Option<hir::Expr> {
        let value = value?;
        if !matches!(value.ty, Type::Int(_)) {
            let found = value.ty;
            let mut diagnostic =
                Diagnostic::error(value.span, format!("expected an integer, found `{found}`"));
            if found == Type::Float {
                diagnostic = diagnostic.with_help("convert it with `int(...)`");
            }
            self.diagnostics.push(diagnostic);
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

    /// Checks an expression. `wanted` is the type its surroundings call for, if
    /// any. Literals adopt it when they can; the caller must still compare the
    /// resulting type.
    fn expr(&mut self, expr: &ast::Expr, wanted: Option<Type>) -> Option<hir::Expr> {
        let (kind, ty) = match &expr.kind {
            ast::ExprKind::Int(value) => self.int_literal(*value, false, wanted, expr.span)?,
            ast::ExprKind::Float(value) => (hir::ExprKind::Float(*value), Type::Float),
            ast::ExprKind::Bool(value) => (hir::ExprKind::Bool(*value), Type::Bool),
            ast::ExprKind::Str(value) => (hir::ExprKind::Str(value.clone()), Type::String),
            ast::ExprKind::Template(parts) => (self.template(parts, expr.span)?, Type::String),
            ast::ExprKind::Name(name) => {
                if let Some(binding) = self.scope.get(name.as_str()) {
                    let (id, ty) = binding.local?;
                    (hir::ExprKind::Local(id), ty)
                } else {
                    let message = if Type::from_name(name).is_some() {
                        format!("type `{name}` is not a value")
                    } else if self.is_function(name) {
                        format!("function `{name}` must be called")
                    } else {
                        format!("unknown name `{name}`")
                    };
                    self.error(expr.span, message);
                    return None;
                }
            }
            ast::ExprKind::Unary { op, operand } => self.unary(*op, operand, wanted, expr.span)?,
            ast::ExprKind::Binary { op, lhs, rhs } => {
                self.binary(*op, lhs, rhs, wanted, expr.span)?
            }
            ast::ExprKind::Call { callee, args } => self.call(callee, args, expr.span)?,
        };
        Some(hir::Expr {
            kind,
            ty,
            span: expr.span,
        })
    }

    /// Checks an integer literal together with a minus sign before it, since the
    /// smallest value of a type has no positive counterpart.
    fn int_literal(
        &mut self,
        magnitude: u64,
        negative: bool,
        wanted: Option<Type>,
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        if wanted == Some(Type::Float) {
            let value = magnitude as f64;
            if value as u128 != u128::from(magnitude) {
                self.error(span, "integer literal has no exact `float` value");
                return None;
            }
            let value = if negative { -value } else { value };
            return Some((hir::ExprKind::Float(value), Type::Float));
        }

        let ty = match wanted {
            Some(ty @ Type::Int(_)) => ty,
            _ => Type::INT,
        };
        let value = i128::from(magnitude);
        let value = if negative { -value } else { value };
        if !fits(value, ty) {
            self.error(span, format!("integer literal does not fit in `{ty}`"));
            return None;
        }
        Some((hir::ExprKind::Int(value), ty))
    }

    /// Checks two operands that should have the same type. If only one is made
    /// of literals, those adopt the type of the other.
    fn operands(
        &mut self,
        lhs: &ast::Expr,
        rhs: &ast::Expr,
        wanted: Option<Type>,
    ) -> (Option<hir::Expr>, Option<hir::Expr>) {
        match (literal_type(lhs), literal_type(rhs)) {
            (Some(_), None) => {
                let rhs = self.expr(rhs, wanted);
                let ty = rhs.as_ref().map(|rhs| rhs.ty);
                (self.expr(lhs, ty), rhs)
            }
            (None, _) => {
                let lhs = self.expr(lhs, wanted);
                let ty = lhs.as_ref().map(|lhs| lhs.ty);
                let rhs = self.expr(rhs, ty);
                (lhs, rhs)
            }
            (Some(left), Some(right)) => {
                let wanted = if left == Type::Float || right == Type::Float {
                    Some(Type::Float)
                } else {
                    wanted
                };
                (self.expr(lhs, wanted), self.expr(rhs, wanted))
            }
        }
    }

    fn unary(
        &mut self,
        op: UnaryOp,
        operand: &ast::Expr,
        wanted: Option<Type>,
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        if let (UnaryOp::Neg, ast::ExprKind::Int(magnitude)) = (op, &operand.kind) {
            return self.int_literal(*magnitude, true, wanted, span);
        }

        let operand = self.expr(operand, wanted)?;
        match (op, operand.ty) {
            (UnaryOp::Neg, ty @ (Type::Int(IntType { signed: true, .. }) | Type::Float)) => {
                Some((hir::ExprKind::Neg(Box::new(operand)), ty))
            }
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
        wanted: Option<Type>,
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        // Check both sides before giving up, to report errors in each.
        let is_arithmetic = matches!(
            op,
            BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Rem
        );
        // The operands of a comparison are unrelated to its `bool` result.
        let wanted = wanted.filter(|_| is_arithmetic);
        let (lhs, rhs) = self.operands(lhs, rhs, wanted);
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
        let ty = lhs.ty;
        let is_same = lhs.ty == rhs.ty;
        let numbers = is_same && ty.is_number();
        let comparable = is_same && (ty.is_number() || matches!(ty, Type::Bool | Type::String));

        let arith = |op, lhs, rhs| (hir::ExprKind::Arith(op, lhs, rhs), ty);
        let compare = |op, lhs, rhs| (hir::ExprKind::Compare(op, lhs, rhs), Type::Bool);
        Some(match (op, types) {
            (BinaryOp::Add, _) if numbers => arith(ArithOp::Add, lhs, rhs),
            (BinaryOp::Add, (Type::String, Type::String)) => {
                (hir::ExprKind::Concat(vec![*lhs, *rhs]), Type::String)
            }
            (BinaryOp::Sub, _) if numbers => arith(ArithOp::Sub, lhs, rhs),
            (BinaryOp::Mul, _) if numbers => arith(ArithOp::Mul, lhs, rhs),
            (BinaryOp::Div, _) if numbers => arith(ArithOp::Div, lhs, rhs),
            (BinaryOp::Rem, _) if numbers => arith(ArithOp::Rem, lhs, rhs),
            (BinaryOp::Eq, _) if comparable => compare(CompareOp::Eq, lhs, rhs),
            (BinaryOp::Ne, _) if comparable => compare(CompareOp::Ne, lhs, rhs),
            (BinaryOp::Lt, _) if numbers => compare(CompareOp::Lt, lhs, rhs),
            (BinaryOp::Le, _) if numbers => compare(CompareOp::Le, lhs, rhs),
            (BinaryOp::Gt, _) if numbers => compare(CompareOp::Gt, lhs, rhs),
            (BinaryOp::Ge, _) if numbers => compare(CompareOp::Ge, lhs, rhs),
            (BinaryOp::And, (Type::Bool, Type::Bool)) => (hir::ExprKind::And(lhs, rhs), Type::Bool),
            (BinaryOp::Or, (Type::Bool, Type::Bool)) => (hir::ExprKind::Or(lhs, rhs), Type::Bool),
            (_, (left, right)) => {
                let symbol = op.symbol();
                let mut diagnostic = Diagnostic::error(
                    span,
                    format!("operator `{symbol}` cannot be applied to `{left}` and `{right}`"),
                );
                if left.is_number() && right.is_number() {
                    diagnostic =
                        diagnostic.with_help(format!("convert one side, as in `{left}(...)`"));
                } else if op == BinaryOp::Add && (left == Type::String) != (right == Type::String) {
                    diagnostic = diagnostic
                        .with_help("write the value inside a string, as in `\"total: {value}\"`");
                }
                self.diagnostics.push(diagnostic);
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
        let conversion = Type::from_name(name);
        if is_variable {
            self.error(
                callee.span,
                format!("`{name}` is a variable, not a function"),
            );
        } else if function.is_none() && conversion.is_none() && name != PRINT {
            self.error(callee.span, format!("unknown function `{name}`"));
        }
        // Arguments are checked even if the call is wrong, to report their
        // own errors.
        let params = match function {
            Some(id) if !is_variable => self.signatures[id.0].params.clone(),
            // An integer in `float(...)` stays one, so that the conversion rounds.
            _ => vec![conversion.filter(|ty| *ty != Type::Float)],
        };
        let wanted = params.iter().copied().chain(std::iter::repeat(None));
        let checked: Vec<Option<hir::Expr>> = args
            .iter()
            .zip(wanted)
            .map(|(arg, wanted)| self.expr(arg, wanted))
            .collect();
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
        if let Some(ty) = conversion {
            return self.conversion(ty, callee, checked, span);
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

    fn template(&mut self, parts: &[ast::TemplatePart], span: Span) -> Option<hir::ExprKind> {
        // All values are checked, to report the errors of each.
        let parts: Vec<Option<hir::Expr>> = parts
            .iter()
            .map(|part| match part {
                ast::TemplatePart::Text(text) => Some(hir::Expr {
                    kind: hir::ExprKind::Str(text.clone()),
                    ty: Type::String,
                    span,
                }),
                ast::TemplatePart::Value(value) => {
                    let value = self.expr(value, None)?;
                    self.text_of(value)
                }
            })
            .collect();
        let mut parts = parts.into_iter().collect::<Option<Vec<_>>>()?;
        Some(if parts.len() == 1 {
            parts.remove(0).kind
        } else {
            hir::ExprKind::Concat(parts)
        })
    }

    fn text_of(&mut self, value: hir::Expr) -> Option<hir::Expr> {
        let span = value.span;
        let kind = match value.ty {
            Type::String => return Some(value),
            Type::Void => {
                self.error(span, "cannot convert `void` to `string`");
                return None;
            }
            _ => hir::ExprKind::ToString(Box::new(value)),
        };
        Some(hir::Expr {
            kind,
            ty: Type::String,
            span,
        })
    }

    /// Checks a call such as `u8(x)`.
    fn conversion(
        &mut self,
        ty: Type,
        callee: &ast::Name,
        args: Vec<Option<hir::Expr>>,
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        if !ty.is_number() && ty != Type::String {
            self.error(callee.span, format!("cannot convert to `{ty}`"));
            return None;
        }
        self.expect_args(&callee.text, 1, args.len(), span)?;
        let value = args.into_iter().next()??;
        if ty == Type::String {
            return Some((self.text_of(value)?.kind, ty));
        }
        if !value.ty.is_number() {
            let found = value.ty;
            self.error(value.span, format!("cannot convert `{found}` to `{ty}`"));
            return None;
        }
        Some((hir::ExprKind::Convert(Box::new(value)), ty))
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

fn fits(value: i128, ty: Type) -> bool {
    matches!(ty, Type::Int(int) if (int.min()..=int.max()).contains(&value))
}

/// The type an expression made only of number literals has by itself, or `None`
/// for any other expression.
fn literal_type(expr: &ast::Expr) -> Option<Type> {
    match &expr.kind {
        ast::ExprKind::Int(_) => Some(Type::INT),
        ast::ExprKind::Float(_) => Some(Type::Float),
        ast::ExprKind::Unary {
            op: UnaryOp::Neg,
            operand,
        } => literal_type(operand),
        ast::ExprKind::Binary {
            op: BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Rem,
            lhs,
            rhs,
        } => match (literal_type(lhs)?, literal_type(rhs)?) {
            (Type::INT, Type::INT) => Some(Type::INT),
            _ => Some(Type::Float),
        },
        _ => None,
    }
}
