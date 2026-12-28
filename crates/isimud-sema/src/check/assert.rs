//! `assert(condition)`, and which functions are tests.

use super::*;

pub(super) const ASSERT: &str = "assert";
/// How the name of a test starts.
pub const TEST_PREFIX: &str = "test_";

impl Checker<'_> {
    /// Checks `assert(condition)` and `assert(condition, "message")`. The sides of a comparison
    /// are kept, so that a failure can show them.
    pub(super) fn assert(
        &mut self,
        args: &[ast::Arg],
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        let (Some(first), true) = (args.first(), args.len() <= 2) else {
            self.unused_arguments(args);
            let given = args.len();
            let verb = if given == 1 { "was" } else { "were" };
            let message = format!("`{ASSERT}` takes 1 or 2 arguments, but {given} {verb} given");
            self.error(span, message);
            return None;
        };
        if let Some(name) = args.iter().find_map(|arg| arg.name.as_ref()) {
            self.error(name.span, "only the fields of a struct are given by name");
            self.unused_arguments(args);
            return None;
        }
        let condition = self.condition(&first.value);
        let message = args.get(1).map(|arg| {
            // Showing a text needs no library.
            self.prints_text = matches!(arg.value.kind, ast::ExprKind::Template(_));
            let message = self.expr(&arg.value, Some(Type::String));
            self.expect(message, Some(Type::String))
        });
        let (mut condition, message) = (condition?, message.map_or(Some(None), |m| m.map(Some))?);
        let mut statements = Vec::new();
        let mut detail = Vec::new();
        if let hir::ExprKind::Compare(op, left, right) = &mut condition.kind {
            if self.has_text(left.ty) && self.has_text(right.ty) {
                detail.push(text(" (", span));
                self.keep_side(left, &mut statements, &mut detail);
                detail.push(text(&format!(" {} ", symbol(*op)), span));
                self.keep_side(right, &mut statements, &mut detail);
                detail.push(text(")", span));
            }
        }
        if let Some(message) = message {
            detail.push(text(": ", span));
            detail.push(message);
        }
        let detail = (!detail.is_empty()).then(|| {
            Box::new(hir::Expr {
                kind: hir::ExprKind::Concat(detail),
                ty: Type::String,
                span,
            })
        });
        let kind = hir::ExprKind::Assert(Box::new(condition), detail);
        if statements.is_empty() {
            return Some((kind, Type::Void));
        }
        let assert = hir::Expr {
            kind,
            ty: Type::Void,
            span,
        };
        Some((hir::ExprKind::Do(statements, Box::new(assert)), Type::Void))
    }

    /// Puts a side of a comparison in a variable, and adds its text.
    fn keep_side(
        &mut self,
        side: &mut hir::Expr,
        statements: &mut Vec<hir::Stmt>,
        detail: &mut Vec<hir::Expr>,
    ) {
        let (ty, span) = (side.ty, side.span);
        let local = self.hidden(ty);
        let read = hir::Expr {
            kind: hir::ExprKind::Local(local),
            ty,
            span,
        };
        statements.push(hir::Stmt::Store {
            local,
            path: Vec::new(),
            value: std::mem::replace(side, read.clone()),
        });
        let quote = if ty == Type::String { "\"" } else { "" };
        detail.push(text(quote, span));
        detail.extend(self.text_of(read));
        detail.push(text(quote, span));
        detail.retain(|part| part.kind != hir::ExprKind::Str(String::new()));
    }
}

fn text(text: &str, span: Span) -> hir::Expr {
    hir::Expr {
        kind: hir::ExprKind::Str(text.to_string()),
        ty: Type::String,
        span,
    }
}

fn symbol(op: CompareOp) -> &'static str {
    match op {
        CompareOp::Eq => "==",
        CompareOp::Ne => "!=",
        CompareOp::Lt => "<",
        CompareOp::Le => "<=",
        CompareOp::Gt => ">",
        CompareOp::Ge => ">=",
    }
}

/// The functions of a file that are tests, in order.
pub fn tests(program: &ast::Program) -> impl Iterator<Item = &ast::Function> {
    program.functions.iter().filter(|function| {
        function.owner.is_none()
            && !matches!(function.linkage, ast::Linkage::Foreign { .. })
            && function.name.text.starts_with(TEST_PREFIX)
    })
}

/// Like `check_library`, for a program that runs one of these tests of its first module each
/// time. The statements of a high-level file outside its functions run before.
pub fn check_tests(
    modules: &[Module],
    names: &[String],
) -> Result<hir::Program, Vec<(usize, Diagnostic)>> {
    let mut errors = Vec::new();
    for function in tests(&modules[0].program) {
        if !function.params.is_empty() || !function.types.is_empty() {
            let error = Diagnostic::error(function.name.span, "a test takes no parameters")
                .with_help(format!(
                    "functions that start with `{TEST_PREFIX}` are tests"
                ));
            errors.push((0, error));
        }
    }
    for function in tests(&modules[0].program).filter(|function| function.is_const) {
        let message = "a test runs with the program, and a `const fn` while compiling";
        let error = Diagnostic::error(function.name.span, message);
        errors.push((
            0,
            error.with_help("take the `const` out, and call another `const fn`"),
        ));
    }
    let (mut program, found) = check_items(modules);
    if found.is_empty() {
        for name in names {
            let is_wanted = |f: &hir::Function| f.module == 0 && f.name == *name;
            let Some(index) = program.functions.iter().position(is_wanted) else {
                continue;
            };
            if program.functions[index].result != Type::Void {
                let span = program.functions[index].name_span;
                errors.push((0, Diagnostic::error(span, "a test gives no value")));
            }
            program.tests.push(FunctionId(index));
        }
    }
    errors.extend(found);
    let mut functions = modules[0].program.functions.iter();
    if !functions.any(|function| function.is_script) {
        // Its `main` is for running it, and not for testing it.
        program.main = None;
    }
    if errors.is_empty() {
        Ok(program)
    } else {
        Err(errors)
    }
}
