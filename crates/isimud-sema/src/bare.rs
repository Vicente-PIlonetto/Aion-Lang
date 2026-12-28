//! Finds what a program without an operating system cannot use.

use crate::hir::{Expr, ExprKind, Function, Memory, Program, Stmt, Type};
use isimud_diagnostics::{Diagnostic, Span};

/// Returns an error, with the index of its module, for each use of what needs memory from
/// the system, its files or its screen.
pub fn check_bare(program: &Program) -> Vec<(usize, Diagnostic)> {
    let mut finder = Finder {
        program,
        module: 0,
        errors: Vec::new(),
    };
    for global in &program.globals {
        finder.module = global.module;
        if let Some(value) = &global.value {
            finder.expr(value);
        }
    }
    for id in &program.starts {
        let function = &program.functions[id.0];
        finder.module = function.module;
        finder.report(
            function.name_span,
            "variables outside functions that are not in a low-level file",
            "move them to one, where their values are known while compiling",
        );
    }
    for function in &program.functions {
        finder.function(function);
    }
    finder.errors
}

struct Finder<'a> {
    program: &'a Program,
    module: usize,
    errors: Vec<(usize, Diagnostic)>,
}

impl Finder<'_> {
    fn report(&mut self, span: Span, what: &str, help: &str) {
        let message = format!("{what} need an operating system");
        let error = Diagnostic::error(span, message).with_help(help);
        self.errors.push((self.module, error));
    }

    fn function(&mut self, function: &Function) {
        // Those of the runtime are reported where they are called.
        if function.is_native {
            return;
        }
        self.module = function.module;
        let params = &function.locals[..function.param_count];
        let is_reported = params
            .iter()
            .map(|param| param.ty)
            .chain([function.result])
            .any(|ty| self.is_missing(ty, function.name_span));
        if function.throws && !is_reported {
            self.report(
                function.name_span,
                "errors",
                "return a number that says what happened",
            );
        }
        self.block(&function.body);
    }

    /// Whether a type is not there. Reports it.
    fn is_missing(&mut self, ty: Type, span: Span) -> bool {
        match ty {
            Type::String => {
                self.report(span, "strings", "use bytes, as in `b\"text\"`");
            }
            Type::List(_) | Type::Map(_) => {
                self.report(span, "lists and maps", "use an array or a view");
            }
            Type::Class(_) | Type::Optional(_) => {
                self.report(span, "objects of classes", "use a struct")
            }
            Type::Owner(_) => self.report(span, "owners, which free memory,", "use a pointer"),
            Type::Interface(_) => self.report(span, "interfaces", "write the type"),
            Type::Sync(_) => self.report(span, "threads", "call the function without `async`"),
            Type::Any => self.report(span, "values of type `any`", "write the type"),
            Type::Closure(_) => self.report(
                span,
                "functions with copies of variables",
                "use a pointer to a function",
            ),
            Type::Error => self.report(span, "errors", "return a number that says what happened"),
            Type::Decimal => {
                self.report(
                    span,
                    "values of type `decimal`",
                    "use integers, as in cents",
                );
            }
            Type::Float(_) => {
                let message =
                    "numbers with a fraction are not available without an operating system";
                let error = Diagnostic::error(span, message)
                    .with_help("a kernel must save their registers first, so use integers");
                self.errors.push((self.module, error));
            }
            Type::Int(int) if int.bits > 64 => {
                let message = "numbers of 128 bits are not available without an operating system";
                let error = Diagnostic::error(span, message);
                self.errors.push((self.module, error));
            }
            Type::Array(id) => return self.is_missing(self.program.arrays[id.0].0, span),
            Type::Struct(id) => {
                let fields = self.program.structs[id.0].fields.clone();
                return fields.into_iter().any(|ty| self.is_missing(ty, span));
            }
            _ => return false,
        }
        true
    }

    fn block(&mut self, statements: &[Stmt]) {
        for statement in statements {
            self.statement(statement);
        }
    }

    fn statement(&mut self, statement: &Stmt) {
        match statement {
            Stmt::StoreAll(stores) => {
                for (_, path, value) in stores {
                    self.expr(value);
                    for step in path.iter().filter_map(|step| step.expr()) {
                        self.expr(step);
                    }
                }
            }
            Stmt::Store { path, value, .. } | Stmt::Append { path, value, .. } => {
                self.expr(value);
                for step in path.iter().filter_map(|step| step.expr()) {
                    self.expr(step);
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
                    self.block(body);
                }
                self.block(otherwise);
            }
            Stmt::Loop {
                condition,
                body,
                step,
            } => {
                if let Some(condition) = condition {
                    self.expr(condition);
                }
                self.block(body);
                self.block(step);
            }
            Stmt::For {
                start, end, body, ..
            } => {
                self.expr(start);
                self.expr(end);
                self.block(body);
            }
            Stmt::Throw(error) => {
                self.report(
                    error.span,
                    "errors",
                    "return a number that says what happened",
                );
            }
            Stmt::PassOn(_)
            | Stmt::Declare(_)
            | Stmt::Release(_)
            | Stmt::At(_)
            | Stmt::Finished(..)
            | Stmt::Break(_)
            | Stmt::Continue(_) => {}
            Stmt::Try { body, handler, .. } => {
                self.block(body);
                self.block(handler);
            }
            // This is what `defer` becomes, too.
            Stmt::Finally { body, last, .. } => {
                self.block(body);
                self.block(last);
            }
            Stmt::Block(body) => self.block(body),
            Stmt::Expr(value) => self.expr(value),
        }
    }

    fn expr(&mut self, expr: &Expr) {
        let write = "write to a device, with `asm` or `memory.write_volatile`";
        match &expr.kind {
            ExprKind::Async(..) => {
                let help = "call the function without `async`";
                return self.report(expr.span, "threads", help);
            }
            ExprKind::Print(..) => return self.report(expr.span, "`print` and `println`", write),
            ExprKind::Assert(..) => {
                return self.report(expr.span, "`assert`", "write an `if`");
            }
            ExprKind::Memory(
                Memory::Alloc
                | Memory::TryAlloc
                | Memory::Free
                | Memory::Resize
                | Memory::Own
                | Memory::New
                | Memory::Adopt
                | Memory::FreeOwner
                | Memory::ResizeOwner,
                ..,
            ) => {
                let help = "use an array, or addresses that the machine is known to have";
                return self.report(expr.span, "functions that take or give back memory", help);
            }
            ExprKind::Call(id, _) if self.program.functions[id.0].is_native => {
                let name = &self.program.functions[id.0].name;
                let help = "only `std.memory` has functions that work without one";
                return self.report(expr.span, &format!("functions such as `{name}`"), help);
            }
            ExprKind::Compare(_, left, _) if self.has_items(left.ty) => {
                let message = "arrays and views cannot be compared without an operating system";
                let error = Diagnostic::error(expr.span, message)
                    .with_help("compare their elements, in a loop");
                self.errors.push((self.module, error));
                return;
            }
            _ => {}
        }
        // One error is enough for all that is inside.
        if self.is_missing(expr.ty, expr.span) {
            return;
        }
        if let ExprKind::Do(statements, _) = &expr.kind {
            self.block(statements);
        }
        for child in expr.children() {
            self.expr(child);
        }
    }

    fn has_items(&self, ty: Type) -> bool {
        match ty {
            Type::Array(_) | Type::View(_) => true,
            Type::Struct(id) => {
                let fields = &self.program.structs[id.0].fields;
                fields.iter().any(|ty| self.has_items(*ty))
            }
            _ => false,
        }
    }
}
