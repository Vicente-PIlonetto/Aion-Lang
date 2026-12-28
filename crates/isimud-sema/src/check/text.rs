//! What high-level files write as Python does: methods of strings and `range`.

use super::items::Item;
use super::uses::Meaning;
use super::{Checker, LocalKind, RANGE, Rounds, STRINGS};
use crate::hir::{self, ArithOp, CompareOp, ExprKind, Stmt, Type};
use isimud_ast as ast;
use isimud_diagnostics::{Diagnostic, Span};

/// The functions of `std.string`, which strings have as methods.
pub const STRING_METHODS: [&str; 14] = [
    "code",
    "contains",
    "ends_with",
    "find",
    "join",
    "length",
    "lower",
    "repeat",
    "replace",
    "slice",
    "split",
    "starts_with",
    "trim",
    "upper",
];

impl<'a> Checker<'a> {
    /// Checks a call such as `name.upper()`, where `base` is what is before the `.`.
    pub(super) fn text_method(
        &mut self,
        base: hir::Expr,
        name: &ast::Name,
        args: &[ast::Arg],
        span: Span,
    ) -> Option<(ExprKind, Type)> {
        let text = name.text.as_str();
        let is_known = STRING_METHODS.contains(&text);
        if base.ty != Type::String || !is_known {
            let ty = self.show(base.ty);
            let mut error = Diagnostic::error(name.span, format!("`{ty}` has no `{text}`"));
            let other = match text {
                "strip" => "trim",
                "startswith" => "starts_with",
                "endswith" => "ends_with",
                "index" => "find",
                _ => "",
            };
            if base.ty == Type::String && !other.is_empty() {
                error = error.with_help(format!("it is called `{other}`"));
            } else if base.ty == Type::String && text == "chars" {
                error = error.with_help(
                    "go through the text itself, as in `for c in text`, or use `list(text)`",
                );
            } else if text == "join" && matches!(base.ty, Type::List(_)) {
                error = error.with_help("write the separator first, as in `\", \".join(items)`");
            }
            self.diagnostics.push(error);
            self.unused_arguments(args);
            return None;
        }
        let Some(Item::Function(id)) = self.library_item(STRINGS, text) else {
            // The loader adds it to files that call methods of strings.
            self.error(
                name.span,
                "methods of strings need `import std.string` here",
            );
            self.unused_arguments(args);
            return None;
        };
        self.means(name.span, Meaning::Item(Item::Function(id)));
        let mut params = self.signatures[id.0].params.clone();
        // `join` takes the separator last.
        let position = if text == "join" { params.len() - 1 } else { 0 };
        params.remove(position);
        let mut values = self.typed_arguments(text, args, &params, span)?;
        values.insert(position, base);
        let result = self.signatures[id.0].result?;
        Some((ExprKind::Call(id, values), result))
    }

    /// Something in a module of the library, if it is loaded.
    pub(super) fn library_item(&self, module: &str, name: &str) -> Option<Item> {
        let module = self.modules.iter().position(|found| found.name == module)?;
        self.names[module].items.get(name).copied()
    }

    /// Checks `text.chars()`.
    pub(super) fn chars(&mut self, text: hir::Expr, span: Span) -> Option<(ExprKind, Type)> {
        self.uses_string(span);
        let Some(Item::Function(id)) = self.library_item(STRINGS, "chars") else {
            // Its absence was just reported.
            return None;
        };
        let ty = self.list_of(Type::Char);
        Some((ExprKind::Call(id, vec![text]), ty))
    }

    /// The characters of a text, each as a string.
    pub(super) fn letters(&mut self, text: hir::Expr) -> Option<hir::Expr> {
        let span = text.span;
        self.uses_string(span);
        let Some(Item::Function(id)) = self.library_item(STRINGS, "split") else {
            self.error(span, "going through text needs `import std.string` here");
            return None;
        };
        let empty = hir::Expr {
            kind: ExprKind::Str(String::new()),
            ty: Type::String,
            span,
        };
        Some(hir::Expr {
            kind: ExprKind::Call(id, vec![text, empty]),
            ty: self.list_of(Type::String),
            span,
        })
    }

    /// The arguments of `range(...)`, unless the program has a `range` of its own.
    pub(super) fn range<'e>(&self, expr: &'e ast::Expr) -> Option<&'e [ast::Arg]> {
        match &expr.kind {
            ast::ExprKind::Call {
                path, callee, args, ..
            } if path.is_empty()
                && callee.text == RANGE
                && self.is_high()
                && !self.scope.contains_key(RANGE)
                && self.item_named(RANGE).is_none() =>
            {
                Some(args)
            }
            _ => None,
        }
    }

    /// Checks `for name in range(...)`.
    pub(super) fn for_range(
        &mut self,
        name: &'a ast::Name,
        args: &[ast::Arg],
        span: Span,
        body: Rounds<'_, 'a>,
    ) -> Option<Stmt> {
        if let Some(named) = args.iter().find_map(|arg| arg.name.as_ref()) {
            self.error(named.span, "the arguments of `range` have no names");
        }
        let zero = ast::Expr {
            kind: ast::ExprKind::Int(0),
            span,
        };
        match args {
            [end] => self.count(name, (&zero, &end.value), false, body),
            [start, end] => self.count(name, (&start.value, &end.value), false, body),
            [start, end, step] => self.for_steps(name, [start, end, step], span, body),
            _ => {
                self.diagnostics.push(
                    Diagnostic::error(span, "`range` takes 1 to 3 numbers").with_help(
                        "write `range(end)`, `range(start, end)` or `range(start, end, step)`",
                    ),
                );
                self.count(name, (&zero, &zero), false, body);
                None
            }
        }
    }

    /// Checks a `for` that goes on by more than one, or backwards. The number of rounds is
    /// known before the first, so that no step goes past the end.
    fn for_steps(
        &mut self,
        name: &'a ast::Name,
        [start, end, step]: [&ast::Arg; 3],
        span: Span,
        body: Rounds<'_, 'a>,
    ) -> Option<Stmt> {
        let (start, end) = self.bounds(&start.value, &end.value);
        let ty = start.as_ref().map(|start| start.ty);
        let step = self.expr(&step.value, ty);
        let mut step = self.expect(step, ty);
        if step
            .as_ref()
            .is_some_and(|step| step.kind == ExprKind::Int(0))
        {
            self.error(step.as_ref()?.span, "a range cannot go on by 0");
            step = None;
        }
        if let Some(found) = ty.filter(|ty| matches!(ty, Type::Int(int) if !int.signed)) {
            let found = self.show(found);
            self.error(
                span,
                format!("a range with a step cannot be of type `{found}`"),
            );
        }
        let is_new = !self.is_declared(&name.text);
        let variable = self.declare(name, LocalKind::Loop, ty);
        let body = body(self);
        if is_new {
            self.leave(name.text.as_str());
        }
        let (start, end, step, ty, variable) = (start?, end?, step?, ty?, variable?);

        let expr = |kind, ty| Box::new(hir::Expr { kind, ty, span });
        // The distance between two small numbers may not fit in their type.
        let wide = match ty {
            Type::Int(int) if int.bits < 64 => Type::INT,
            _ => ty,
        };
        let convert = |value: hir::Expr, to| {
            if value.ty == to {
                return Box::new(value);
            }
            expr(ExprKind::Convert(Box::new(value)), to)
        };
        let arith = |op, left, right| expr(ExprKind::Arith(op, left, right), wide);
        let number = |value| expr(ExprKind::Int(value), wide);
        let set = |local, value: Box<hir::Expr>| Stmt::Store {
            local,
            path: Vec::new(),
            value: *value,
        };
        let [first, last, by, rounds, round] = [(); 5].map(|()| self.hidden(wide));
        let read = |local| expr(ExprKind::Local(local), wide);
        // How many steps fit in the distance, which is negative if there are none.
        let fit = |from, to, by| {
            let distance = arith(ArithOp::Sub, arith(ArithOp::Sub, to, from), number(1));
            arith(
                ArithOp::Add,
                arith(ArithOp::FloorDiv, distance, by),
                number(1),
            )
        };
        let forward = fit(read(first), read(last), read(by));
        // If the step is 0, this division says so.
        let backward = fit(read(last), read(first), expr(ExprKind::Neg(read(by)), wide));
        let is_forward = ExprKind::Compare(CompareOp::Gt, read(by), number(0));
        let value = arith(
            ArithOp::Add,
            read(first),
            arith(ArithOp::Mul, read(round), read(by)),
        );
        let mut inside = vec![set(variable, convert(*value, ty))];
        inside.extend(body);
        Some(Stmt::Block(vec![
            set(first, convert(start, wide)),
            set(last, convert(end, wide)),
            set(by, convert(step, wide)),
            Stmt::If {
                branches: vec![(*expr(is_forward, Type::Bool), vec![set(rounds, forward)])],
                otherwise: vec![set(rounds, backward)],
            },
            Stmt::For {
                variable: round,
                start: *number(0),
                end: *read(rounds),
                inclusive: false,
                body: inside,
            },
        ]))
    }
}
