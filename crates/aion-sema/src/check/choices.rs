//! Expressions that need more than one step: `a if c else b`, `0 <= x < 10`, lists and maps
//! made by a loop, and the built-in functions of the high level.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use super::closures::BY;
use super::{BUILTINS, Checker, ENUMERATE, LocalKind, Rounds, STRINGS, ZIP};
use crate::hir::{self, CompareOp, ExprKind, LocalId, Step, Stmt, Type};
use aion_ast::{self as ast, BinaryOp};
use aion_diagnostics::{Diagnostic, Span};

/// The functions of `std.builtins`, and `list`.
pub const BUILTIN_FUNCTIONS: [&str; 12] = [
    "abs",
    "chr",
    "enumerate",
    "list",
    "max",
    "min",
    "ord",
    "reversed",
    "round",
    "sorted",
    "sum",
    "zip",
];

pub(super) fn is_builtin(name: &str) -> bool {
    BUILTIN_FUNCTIONS.contains(&name)
}

/// The names of the variables of loops in expressions, which the checker does not borrow
/// from the program, as it also makes expressions itself. Each is kept only once.
static NAMES: LazyLock<Mutex<Names>> = LazyLock::new(Mutex::default);
type Names = HashMap<(String, usize, usize), &'static ast::Name>;

pub(super) fn kept(name: &ast::Name) -> &'static ast::Name {
    let mut names = NAMES.lock().unwrap_or_else(|error| error.into_inner());
    names
        .entry((name.text.clone(), name.span.start, name.span.end))
        .or_insert_with(|| Box::leak(Box::new(name.clone())))
}

fn set(local: LocalId, value: hir::Expr) -> Stmt {
    Stmt::Store {
        local,
        path: Vec::new(),
        value,
    }
}

impl<'a> Checker<'a> {
    /// Keeps a value for later uses.
    pub(super) fn keep(&mut self, value: hir::Expr) -> (Stmt, hir::Expr) {
        let (ty, span) = (value.ty, value.span);
        let local = self.hidden(ty);
        let read = hir::Expr {
            kind: ExprKind::Local(local),
            ty,
            span,
        };
        (set(local, value), read)
    }

    /// What a condition of a high-level file means if it is not a `bool`: whether a number is
    /// not zero, or whether there is something in a string, a list or a map.
    pub(super) fn truth(&mut self, value: Option<hir::Expr>) -> Option<hir::Expr> {
        let value = value?;
        if self.is_python(value.ty) {
            return self.python_truth(value);
        }
        if !self.is_high() {
            return Some(value);
        }
        let (ty, span) = (value.ty, value.span);
        let expr = |kind, ty| hir::Expr { kind, ty, span };
        let (value, zero) = match ty {
            Type::Int(_) => (value, expr(ExprKind::Int(0), ty)),
            Type::Float(_) => (value, expr(ExprKind::Float(0.0), ty)),
            Type::Decimal => (value, expr(ExprKind::Decimal(0, 0), ty)),
            Type::String => {
                self.uses_string(span);
                (value, expr(ExprKind::Str(String::new()), ty))
            }
            Type::List(_) | Type::Map(_) => (
                expr(ExprKind::Length(Box::new(value)), Type::INT),
                expr(ExprKind::Int(0), Type::INT),
            ),
            Type::Optional(_) => (value, expr(ExprKind::Null, ty)),
            _ => return Some(value),
        };
        let kind = ExprKind::Compare(CompareOp::Ne, Box::new(value), Box::new(zero));
        Some(expr(kind, Type::Bool))
    }

    /// Checks `value if condition else otherwise`.
    pub(super) fn conditional(
        &mut self,
        condition: &ast::Expr,
        value: &ast::Expr,
        otherwise: &ast::Expr,
        wanted: Option<Type>,
    ) -> Option<(ExprKind, Type)> {
        let condition = self.condition(condition);
        let (value, otherwise) = self.operands(value, otherwise, wanted);
        let (value, otherwise) = (self.storable(value), self.storable(otherwise));
        let (mut condition, mut value, mut otherwise) = (condition?, value?, otherwise?);
        let is_float = |ty| matches!(ty, Type::Float(_));
        if let Some(wanted) = wanted.filter(|ty| self.fits_in(value.ty, *ty)) {
            value = self.expect(Some(value), Some(wanted))?;
            otherwise = self.expect(Some(otherwise), Some(wanted))?;
        } else if self.fits_in(value.ty, otherwise.ty)
            || self.is_high() && is_float(otherwise.ty) && value.ty.is_number()
            || self.is_high() && otherwise.ty == Type::Decimal && matches!(value.ty, Type::Int(_))
        {
            value = self.expect(Some(value), Some(otherwise.ty))?;
        } else {
            otherwise = self.expect(Some(otherwise), Some(value.ty))?;
        }
        let (ty, span) = (value.ty, value.span);
        let result = self.hidden(ty);
        condition.span = span;
        let choose = Stmt::If {
            branches: vec![(condition, vec![set(result, value)])],
            otherwise: vec![set(result, otherwise)],
        };
        let read = hir::Expr {
            kind: ExprKind::Local(result),
            ty,
            span,
        };
        Some((ExprKind::Do(vec![choose], Box::new(read)), ty))
    }

    /// Checks `0 <= x < 10`, which evaluates each part at most once.
    pub(super) fn chain(
        &mut self,
        first: &ast::Expr,
        rest: &[(BinaryOp, ast::Expr)],
        span: Span,
    ) -> Option<(ExprKind, Type)> {
        let mut values: Vec<_> = std::iter::once(first)
            .chain(rest.iter().map(|(_, value)| value))
            .collect();
        // Literals adopt the type of the others.
        let is_literal = |value: &ast::Expr| super::literal_type(value, true).is_some();
        let known = values.iter().position(|value| !is_literal(value));
        let mut checked = Vec::new();
        let mut ty = None;
        if let Some(position) = known {
            let value = self.expr(values.remove(position), None);
            ty = value.as_ref().map(|value| value.ty);
            checked.push((position, value));
        }
        for (index, value) in values.into_iter().enumerate() {
            let position = index + usize::from(known.is_some_and(|known| index >= known));
            checked.push((position, self.expr(value, ty)));
        }
        checked.sort_by_key(|(position, _)| *position);
        let mut checked = checked.into_iter().map(|(_, value)| value);
        let (before, mut before_value) = self.keep(checked.next()??);
        let mut before = Some(before);
        let mut comparisons = Vec::new();
        for ((op, _), value) in rest.iter().zip(checked) {
            let (statement, read) = self.keep(value?);
            let (kind, ty) = self.operation(*op, before_value, read.clone(), span)?;
            let hir::Expr { kind, ty, .. } = if self.is_python(ty) {
                self.python_truth(hir::Expr { kind, ty, span })?
            } else {
                hir::Expr { kind, ty, span }
            };
            let mut statements: Vec<_> = before.take().into_iter().collect();
            statements.push(statement);
            let comparison = Box::new(hir::Expr { kind, ty, span });
            comparisons.push(hir::Expr {
                kind: ExprKind::Do(statements, comparison),
                ty,
                span,
            });
            before_value = read;
        }
        let mut all = comparisons.pop()?;
        while let Some(comparison) = comparisons.pop() {
            all = hir::Expr {
                kind: ExprKind::And(Box::new(comparison), Box::new(all)),
                ty: Type::Bool,
                span,
            };
        }
        Some((all.kind, Type::Bool))
    }

    /// Checks `[value for x in items]`, or `{key: value for x in items}`.
    pub(super) fn comprehension(
        &mut self,
        key: Option<&ast::Expr>,
        value: &ast::Expr,
        clauses: &[ast::Clause],
        wanted: Option<Type>,
        span: Span,
    ) -> Option<(ExprKind, Type)> {
        let (wanted_key, wanted_value) = match wanted {
            Some(Type::List(id)) if key.is_none() => (None, Some(self.lists[id.0])),
            Some(Type::Map(id)) if key.is_some() => {
                let (key, value) = self.maps[id.0];
                (Some(key), Some(value))
            }
            _ => (None, None),
        };
        // Its variables are its own.
        let outer: Vec<_> = clauses
            .iter()
            .flat_map(|clause| std::iter::once(&clause.name).chain(&clause.second))
            .filter_map(|name| {
                let name = kept(name).text.as_str();
                self.scope.remove(name).map(|binding| (name, binding))
            })
            .collect();
        let mut made = None;
        let mut add = |checker: &mut Self| {
            let mut part = |expr: &ast::Expr, wanted: Option<Type>| {
                let value = checker.expr(expr, wanted);
                let value = checker.storable(value)?;
                match wanted {
                    Some(_) => checker.expect(Some(value), wanted),
                    None => Some(value),
                }
            };
            let key = key.map(|key| part(key, wanted_key));
            let Some(value) = part(value, wanted_value) else {
                return Vec::new();
            };
            let Some(key) = key else {
                let ty = checker.list_of(value.ty);
                let local = checker.hidden(ty);
                made = Some((local, ty));
                return vec![Stmt::Append {
                    local,
                    path: Vec::new(),
                    value,
                }];
            };
            let Some(key) = key else {
                return Vec::new();
            };
            if key.ty == Type::String {
                checker.uses_string(key.span);
            }
            let Some(key_type) = checker.valid_key(key.ty, key.span) else {
                return Vec::new();
            };
            let ty = checker.map_of(key_type, value.ty);
            let local = checker.hidden(ty);
            made = Some((local, ty));
            vec![Stmt::Store {
                local,
                path: vec![Step::Key(key)],
                value,
            }]
        };
        let is_whole = std::cell::Cell::new(true);
        let filled = self.clauses(clauses, &is_whole, &mut add);
        for (name, binding) in outer {
            self.scope.insert(name, binding);
        }
        let (filled, (local, ty)) = (filled.filter(|_| is_whole.get())?, made?);
        let expr = |kind| hir::Expr { kind, ty, span };
        let empty = match ty {
            Type::Map(_) => ExprKind::Map(Vec::new()),
            _ => ExprKind::List(Vec::new()),
        };
        let statements = vec![set(local, expr(empty)), filled];
        let read = Box::new(expr(ExprKind::Local(local)));
        Some((ExprKind::Do(statements, read), ty))
    }

    /// Checks the loops of a list or map, one inside the other. `is_whole` turns false if
    /// anything in them is wrong.
    fn clauses(
        &mut self,
        clauses: &[ast::Clause],
        is_whole: &std::cell::Cell<bool>,
        add: Rounds<'_, 'a>,
    ) -> Option<Stmt> {
        let (clause, inner) = clauses.split_first()?;
        let mut rounds = |checker: &mut Self| {
            let conditions: Vec<_> = clause
                .conditions
                .iter()
                .map(|condition| checker.condition(condition))
                .collect();
            let mut body = if inner.is_empty() {
                add(checker)
            } else {
                let inside = checker.clauses(inner, is_whole, add);
                inside.into_iter().collect()
            };
            if body.is_empty() || conditions.contains(&None) {
                is_whole.set(false);
            }
            for condition in conditions.into_iter().flatten().rev() {
                body = vec![Stmt::If {
                    branches: vec![(condition, body)],
                    otherwise: Vec::new(),
                }];
            }
            body
        };
        let name = kept(&clause.name);
        if let Some((end, is_inclusive)) = &clause.end {
            return self.count(name, (&clause.list, end), *is_inclusive, &mut rounds);
        }
        match &clause.second {
            Some(second) => self.for_pairs((name, kept(second)), &clause.list, &mut rounds),
            None => self.for_each(name, &clause.list, &mut rounds),
        }
    }

    /// `[0] * 3` or `"-" * 3`. A negative number gives nothing.
    pub(super) fn times(
        &mut self,
        value: hir::Expr,
        times: hir::Expr,
        span: Span,
    ) -> Option<(ExprKind, Type)> {
        let ty = value.ty;
        if ty == Type::String {
            self.uses_string(span);
        }
        let times = super::as_number(times, Type::INT);
        if self.elements_of(ty).is_some() {
            return Some((ExprKind::Times(Box::new(value), Box::new(times)), ty));
        }
        let (first, value) = self.keep(value);
        let (second, times) = self.keep(times);
        let result = self.hidden(ty);
        let round = self.hidden(Type::INT);
        let expr = |kind, ty| hir::Expr { kind, ty, span };
        let read = || expr(ExprKind::Local(result), ty);
        let longer = expr(ExprKind::Concat(vec![read(), value]), ty);
        let statements = vec![
            first,
            second,
            set(result, expr(ExprKind::Str(String::new()), ty)),
            Stmt::For {
                variable: round,
                start: expr(ExprKind::Int(0), Type::INT),
                end: times,
                inclusive: false,
                body: vec![set(result, longer)],
            },
        ];
        Some((ExprKind::Do(statements, Box::new(read())), ty))
    }

    /// Checks `items[start:end:step]`.
    pub(super) fn slice_with_step(
        &mut self,
        slice: &ast::Expr,
        step: &ast::Expr,
    ) -> Option<(ExprKind, Type)> {
        let ast::ExprKind::Slice {
            base, start, end, ..
        } = &slice.kind
        else {
            return None;
        };
        if let Some(part) = self.python_step(base, [start, end], step, slice.span) {
            let part = part?;
            return Some((part.kind, part.ty));
        }
        let is_backwards = matches!(
            step.kind,
            ast::ExprKind::Unary {
                op: ast::UnaryOp::Neg,
                ..
            }
        );
        if is_backwards && (start.is_some() || end.is_some()) {
            self.diagnostics.push(
                Diagnostic::error(
                    slice.span,
                    "a part that goes backwards takes the whole list",
                )
                .with_help("take the part first, as in `items[1:4][::-1]`"),
            );
            return None;
        }
        let part = if start.is_none() && end.is_none() {
            self.expr(base, None)?
        } else {
            let (kind, ty) = self.slice(base, start.as_deref(), end.as_deref(), slice.span)?;
            hir::Expr {
                kind,
                ty,
                span: slice.span,
            }
        };
        let step = self.expr(step, Some(Type::INT));
        let step = self.expect(step, Some(Type::INT))?;
        let is_text = part.ty == Type::String;
        let part = if is_text { self.letters(part)? } else { part };
        let every = self.library_call("every", vec![part, step], slice.span)?;
        if !is_text {
            return Some((every.kind, every.ty));
        }
        let Some(super::items::Item::Function(join)) = self.library_item(STRINGS, "join") else {
            return None;
        };
        let nothing = hir::Expr {
            kind: ExprKind::Str(String::new()),
            ty: Type::String,
            span: slice.span,
        };
        Some((ExprKind::Call(join, vec![every, nothing]), Type::String))
    }

    /// Calls a function of `std.builtins` with checked values.
    pub(super) fn library_call(
        &mut self,
        name: &str,
        values: Vec<hir::Expr>,
        span: Span,
    ) -> Option<hir::Expr> {
        let Some(item) = self.library_item(BUILTINS, name) else {
            // Only if the parser did not see it, which is a mistake in the compiler.
            self.error(span, format!("`{name}` is not loaded"));
            return None;
        };
        // The checker calls functions with expressions of the program, so these take a detour
        // through variables that the program cannot name.
        let mut statements = Vec::new();
        let mut args = Vec::new();
        let mut names = Vec::new();
        for (index, value) in values.into_iter().enumerate() {
            let ty = value.ty;
            let (statement, read) = self.keep(value);
            statements.push(statement);
            let ExprKind::Local(local) = read.kind else {
                return None;
            };
            let name = kept(&ast::Name {
                text: format!(" {index}"),
                span: Span::new(0, 0),
            });
            let binding = super::Binding {
                kind: LocalKind::Loop,
                local: Some((local, ty)),
                defined: None,
            };
            let outer = self.scope.insert(&name.text, binding);
            names.push((name.text.as_str(), outer));
            args.push(ast::Arg {
                name: None,
                value: ast::Expr {
                    kind: ast::ExprKind::Name(name.text.clone()),
                    span,
                },
            });
        }
        let call = self.call_item(item, name, &args, span, None);
        for (name, outer) in names.into_iter().rev() {
            match outer {
                Some(outer) => self.scope.insert(name, outer),
                None => self.scope.remove(name),
            };
        }
        let (kind, ty) = call?;
        let call = Box::new(hir::Expr { kind, ty, span });
        Some(hir::Expr {
            kind: ExprKind::Do(statements, call),
            ty,
            span,
        })
    }

    /// Checks a call of a built-in function such as `max(a, b)`.
    pub(super) fn builtin(
        &mut self,
        callee: &ast::Name,
        args: &[ast::Arg],
        span: Span,
        wanted: Option<Type>,
    ) -> Option<(ExprKind, Type)> {
        let name = callee.text.as_str();
        if let Some(called) = self.python_builtin(name, args, span) {
            return called;
        }
        if let ("sorted", [items, by]) = (name, args) {
            if by.name.as_ref().is_some_and(|name| name.text == BY) {
                let items = self.expr(&items.value, None)?;
                let Some(element) = self.elements_of(items.ty) else {
                    let shown = self.show(items.ty);
                    let message = format!("`{name}` takes a list, found `{shown}`");
                    self.error(items.span, message);
                    return None;
                };
                let key = self.sort_key(&by.value, element)?;
                let call = self.library_call("sorted_by", vec![items, key], span)?;
                return Some((call.kind, call.ty));
            }
        }
        if let Some(named) = args.iter().find_map(|arg| arg.name.as_ref()) {
            self.error(
                named.span,
                format!("the arguments of `{name}` have no names"),
            );
            self.unused_arguments(args);
            return None;
        }
        if matches!(name, ENUMERATE | ZIP) {
            let takes = if name == ZIP { 2 } else { 1 };
            self.expect_args(name, takes, args.len(), span)?;
            let mut lists = Vec::new();
            for arg in args {
                let (kind, ty) = self.as_list(&arg.value, None, arg.value.span)?;
                let span = arg.value.span;
                lists.push(hir::Expr { kind, ty, span });
            }
            let call = self.library_call(name, lists, span)?;
            return Some((call.kind, call.ty));
        }
        if name == "list" {
            self.expect_args(name, 1, args.len(), span)?;
            return self.as_list(&args[0].value, wanted, span);
        }
        let several;
        let (function, args) = match (name, args.len()) {
            ("min" | "max", 2..) => {
                let values = args.iter().map(|arg| arg.value.clone()).collect();
                several = [ast::Arg {
                    name: None,
                    value: ast::Expr {
                        kind: ast::ExprKind::List(values),
                        span,
                    },
                }];
                (name, &several[..])
            }
            ("round", 2) => ("round_to", args),
            _ => (name, args),
        };
        let takes = if function == "round_to" { 2 } else { 1 };
        self.expect_args(name, takes, args.len(), span)?;
        let mut values = Vec::new();
        for arg in args {
            let value = self.expr(&arg.value, None);
            values.push(self.storable(value));
        }
        let mut values = values.into_iter().collect::<Option<Vec<_>>>()?;
        let ty = values[0].ty;
        let shown = self.show(ty);
        let element = self.elements_of(ty);
        let element = element.filter(|_| matches!(ty, Type::List(_)));
        let problem = match name {
            "abs" | "round" if !ty.is_number() => Some("a number"),
            "ord" if ty != Type::String => Some("a string"),
            "chr" if !matches!(ty, Type::Int(_)) => Some("an integer"),
            "sum" if !element.is_some_and(Type::is_number) => Some("a list of numbers"),
            "min" | "max" | "sorted" if !element.is_some_and(|ty| self.is_ordered(ty)) => {
                Some("a list of numbers, strings or tuples of them")
            }
            "reversed" if element.is_none() => Some("a list"),
            _ => None,
        };
        if let Some(takes) = problem {
            self.error(
                values[0].span,
                format!("`{name}` takes {takes}, found `{shown}`"),
            );
            return None;
        }
        // These work with the largest type.
        match (name, ty) {
            ("round", Type::Int(_)) if takes == 1 => {
                let value = super::as_number(values.remove(0), Type::INT);
                return Some((value.kind, Type::INT));
            }
            ("round", Type::Decimal) => {
                let digits = if takes == 2 { values.pop() } else { None };
                let zero = hir::Expr {
                    kind: ExprKind::Int(0),
                    ty: Type::INT,
                    span,
                };
                let digits = self.expect(Some(digits.unwrap_or(zero)), Some(Type::INT))?;
                values.push(digits);
            }
            ("round", _) => {
                let digits = values.split_off(1);
                let value = super::as_number(values.remove(0), Type::FLOAT);
                values.push(value);
                for digits in digits {
                    values.push(self.expect(Some(digits), Some(Type::INT))?);
                }
            }
            ("chr", _) => {
                let value = values.remove(0);
                values.push(super::as_number(value, Type::INT));
            }
            _ => {}
        }
        let function = match (name, ty) {
            ("round", Type::Decimal) => "round_decimal",
            _ => function,
        };
        let call = self.library_call(function, values, span)?;
        Some((call.kind, call.ty))
    }

    /// `list(...)`: the characters of a text, the keys of a map, or the numbers of a range.
    fn as_list(
        &mut self,
        value: &ast::Expr,
        wanted: Option<Type>,
        span: Span,
    ) -> Option<(ExprKind, Type)> {
        if self.range(value).is_some() {
            let name = ast::Name {
                text: " number".to_string(),
                span: value.span,
            };
            let number = ast::Expr {
                kind: ast::ExprKind::Name(name.text.clone()),
                span: value.span,
            };
            let clause = ast::Clause {
                name,
                second: None,
                list: value.clone(),
                end: None,
                conditions: Vec::new(),
            };
            return self.comprehension(None, &number, &[clause], wanted, span);
        }
        let value = self.expr(value, wanted)?;
        match value.ty {
            Type::List(_) => Some((value.kind, value.ty)),
            Type::String => {
                let letters = self.letters(value)?;
                Some((letters.kind, letters.ty))
            }
            Type::Map(id) => {
                let ty = self.list_of(self.maps[id.0].0);
                let kind = ExprKind::Entries(Box::new(value), hir::MapPart::Keys);
                Some((kind, ty))
            }
            ty => {
                let shown = self.show(ty);
                let message = format!("cannot make a list from `{shown}`");
                self.diagnostics.push(
                    Diagnostic::error(value.span, message)
                        .with_help("write the elements between brackets, as in `[1, 2]`"),
                );
                None
            }
        }
    }
}
