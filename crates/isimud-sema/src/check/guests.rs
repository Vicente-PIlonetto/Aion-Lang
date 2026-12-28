//! `import python.name` and `import javascript.name`, and what a program does with the values of
//! these languages. Such a value is an `Object` of `std.python` or `std.javascript`. What is written
//! with one becomes calls of the functions there, whose results are such values again, until
//! something needs a type of Isimud.

use super::items::Item;
use super::uses::Meaning;
use super::{Checker, LocalKind, lists};
use crate::hir::{self, ExprKind, Guest, Type};
use isimud_ast::{self as ast, BinaryOp, UnaryOp};
use isimud_diagnostics::{Diagnostic, Span};

const OBJECT: &str = "Object";
const TAKES: &str = "it takes numbers, texts, `bool`, lists, maps and tuples of them, and its own \
                     values";

/// What a file imports from another language by a name.
#[derive(Clone)]
pub(super) struct Imported {
    language: Guest,
    module: String,
    /// Something in the module, instead of all of it.
    item: Option<String>,
    /// Where the import is `std.python` or `std.javascript` itself.
    target: usize,
}

/// Functions of Python that programs have under the same name. For the values of JavaScript its
/// module has them.
const SHARED: [&str; 12] = [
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

fn text(value: &str, span: Span) -> hir::Expr {
    hir::Expr {
        kind: ExprKind::Str(value.to_string()),
        ty: Type::String,
        span,
    }
}

impl<'a> Checker<'a> {
    /// Looks for the classes of the values of other languages, once all names are known.
    pub(super) fn find_guest(&mut self) {
        for language in Guest::ALL {
            if let Some(Item::Struct(id)) = self.library_item(language.library(), OBJECT) {
                self.guests[language as usize] = Some(id);
            }
        }
    }

    pub(super) fn has_guests(&self) -> bool {
        self.guests.iter().any(Option::is_some)
    }

    /// The language that a type has the values of. The module for that language itself sees them
    /// as a class like any other.
    pub(super) fn language_of(&self, ty: Type) -> Option<Guest> {
        let (Type::Class(id) | Type::Optional(id)) = ty else {
            return None;
        };
        let mut languages = Guest::ALL.into_iter();
        languages.find(|language| {
            self.guests[*language as usize] == Some(id)
                && self.modules[self.module].name != language.library()
        })
    }

    /// The language that a module of the library is for.
    pub(super) fn guest_of_module(&self, module: usize) -> Option<Guest> {
        let mut languages = Guest::ALL.into_iter();
        languages.find(|language| self.modules[module].name == language.library())
    }

    pub(super) fn is_guest(&self, ty: Type) -> bool {
        self.language_of(ty).is_some()
    }

    pub(super) fn is_guest_value(&self, value: &Option<hir::Expr>) -> bool {
        value.as_ref().is_some_and(|value| self.is_guest(value.ty))
    }

    /// The language that an import takes a module from.
    pub(super) fn imports_guest(&self, import: &ast::Import, target: usize) -> Option<Guest> {
        let language = Guest::of_import(&import.path.segments[0].text)?;
        (self.modules[target].name == language.library()).then_some(language)
    }

    pub(super) fn import_guest(&mut self, import: &'a ast::Import, target: usize, language: Guest) {
        let segments = &import.path.segments[1..];
        let segments: Vec<_> = segments.iter().map(|part| part.text.as_str()).collect();
        let module = segments.join(language.separator());
        let (names, is_module): (&[ast::Name], _) = match &import.kind {
            ast::ImportKind::Module { name } => (std::slice::from_ref(name), true),
            ast::ImportKind::Items(names) => (names, false),
        };
        for name in names {
            let text = name.text.as_str();
            let is_known = self.module_named(text).is_some()
                || self.names[self.module].guests.contains_key(text);
            if is_known && is_module {
                self.already_imported(name, &import.path);
                continue;
            }
            if is_known || self.item_named(text).is_some() || self.constant_named(text).is_some() {
                self.already_defined(name);
                continue;
            }
            let found = Imported {
                language,
                module: module.clone(),
                item: (!is_module).then(|| name.text.clone()),
                target,
            };
            self.names[self.module].guests.insert(text, found);
        }
    }

    /// What a name imports from another language, unless a variable hides it.
    pub(super) fn guest_named(&mut self, name: &str, span: Span) -> Option<Option<hir::Expr>> {
        if self.scope.contains_key(name) {
            return None;
        }
        let found = self.names[self.module].guests.get(name)?.clone();
        self.means(span, Meaning::Module(found.target));
        let mut args = vec![text(&found.module, span)];
        let function = if let Some(item) = &found.item {
            args.push(text(item, span));
            "load_item"
        } else {
            "load"
        };
        Some(self.guest_call(found.language, function, args, span))
    }

    /// Calls a function of the module for a language.
    fn guest_call(
        &mut self,
        language: Guest,
        name: &str,
        args: Vec<hir::Expr>,
        span: Span,
    ) -> Option<hir::Expr> {
        let Some(Item::Function(id)) = self.library_item(language.library(), name) else {
            self.error(span, format!("`{name}` is not loaded"));
            return None;
        };
        let ty = self.signatures[id.0].result?;
        Some(hir::Expr {
            kind: ExprKind::Call(id, args),
            ty,
            span,
        })
    }

    /// Asks a language to do something with values.
    pub(super) fn ask_guest(
        &mut self,
        language: Guest,
        action: &str,
        values: Vec<hir::Expr>,
        span: Span,
    ) -> Option<hir::Expr> {
        let args = self.guest_arguments(action, values, span);
        self.guest_call(language, "give", args, span)
    }

    fn guest_arguments(
        &mut self,
        action: &str,
        values: Vec<hir::Expr>,
        span: Span,
    ) -> Vec<hir::Expr> {
        let values = values.into_iter().map(|value| match value.ty {
            Type::Any => value,
            _ => self.boxed(value, Type::Any),
        });
        let values = values.collect();
        let list = hir::Expr {
            kind: ExprKind::List(values),
            ty: self.list_of(Type::Any),
            span,
        };
        vec![text(action, span), list]
    }

    /// The same for what is done for its effect.
    fn tell_guest(
        &mut self,
        language: Guest,
        action: &str,
        values: Vec<hir::Expr>,
        span: Span,
    ) -> Option<hir::Stmt> {
        let args = self.guest_arguments(action, values, span);
        Some(hir::Stmt::Expr(
            self.guest_call(language, "tell", args, span)?,
        ))
    }

    /// Whether a language can have values of a type.
    fn has_guest(&self, language: Guest, ty: Type, is_given: bool) -> bool {
        let object = self.guests[language as usize];
        let has = |ty| self.has_guest(language, ty, is_given);
        match ty {
            Type::Int(_) | Type::Float(_) => true,
            Type::Decimal => language == Guest::Python,
            Type::Bool | Type::Char | Type::String => true,
            Type::Any => is_given,
            Type::List(id) => has(self.lists[id.0]),
            Type::Map(id) => {
                let (key, value) = self.maps[id.0];
                has(key) && has(value)
            }
            Type::Struct(id) if self.structs[id.0].is_tuple() => {
                let mut types = self.structs[id.0].arguments.iter();
                types.all(|ty| has(*ty))
            }
            Type::Class(id) => object == Some(id),
            Type::Optional(id) => is_given && object == Some(id),
            _ => false,
        }
    }

    /// Makes the lists of the parts of all types that go to other languages, as the runtime learns from
    /// them how to take a value apart.
    pub(super) fn describe_for_guest(&mut self) {
        let known: Vec<_> = Guest::ALL
            .into_iter()
            .filter_map(|language| Some((language, self.guests[language as usize]?)))
            .collect();
        for (_, object) in &known {
            self.list_of(Type::Struct(*object));
        }
        let mut next = 0;
        while next < self.lists.len() {
            let ty = self.lists[next];
            next += 1;
            if !known.iter().any(|(it, _)| self.has_guest(*it, ty, true)) {
                continue;
            }
            match ty {
                Type::Map(id) => {
                    let (key, value) = self.maps[id.0];
                    self.list_of(key);
                    self.list_of(value);
                }
                Type::Struct(id) => {
                    for ty in self.structs[id.0].arguments.clone() {
                        self.list_of(ty);
                    }
                }
                _ => {}
            }
        }
    }

    /// Checks what a program gives to another language. The values of a list or map that is written there
    /// can have different types.
    pub(super) fn guest_value(&mut self, language: Guest, expr: &ast::Expr) -> Option<hir::Expr> {
        let span = expr.span;
        let (kind, ty) = match &expr.kind {
            ast::ExprKind::Null => (
                ExprKind::Null,
                Type::Optional(self.guests[language as usize]?),
            ),
            ast::ExprKind::List(values) => {
                let (values, ty) = self.guest_values(language, values)?;
                (ExprKind::List(values), self.list_of(ty))
            }
            ast::ExprKind::Tuple(values) => {
                let values: Vec<_> = values
                    .iter()
                    .map(|value| self.guest_value(language, value))
                    .collect();
                let values = values.into_iter().collect::<Option<Vec<_>>>()?;
                let ty = self.tuple_of(values.iter().map(|value| value.ty).collect());
                let values = values.into_iter().enumerate().collect();
                (ExprKind::Struct(values), ty)
            }
            ast::ExprKind::Map { keys, values } => {
                let has_same_keys = keys.iter().all(|key| {
                    matches!(key.kind, ast::ExprKind::Str(_) | ast::ExprKind::Template(_))
                });
                if !has_same_keys {
                    return self.guest_dict(language, keys, values, span);
                }
                let keys: Vec<_> = keys.iter().map(|key| self.expr(key, None)).collect();
                let (values, value) = self.guest_values(language, values)?;
                let keys = keys.into_iter().collect::<Option<Vec<_>>>()?;
                let ty = self.map_of(Type::String, value);
                (ExprKind::Map(keys.into_iter().zip(values).collect()), ty)
            }
            _ => {
                let value = self.expr(expr, None);
                let value = self.storable(value)?;
                return self.given_to_guest(language, value);
            }
        };
        Some(hir::Expr { kind, ty, span })
    }

    fn guest_values(
        &mut self,
        language: Guest,
        values: &[ast::Expr],
    ) -> Option<(Vec<hir::Expr>, Type)> {
        let values: Vec<_> = values
            .iter()
            .map(|value| self.guest_value(language, value))
            .collect();
        let mut values = values.into_iter().collect::<Option<Vec<_>>>()?;
        let Some(ty) = values.first().map(|value| value.ty) else {
            return Some((values, Type::Any));
        };
        if values.iter().all(|value| value.ty == ty) {
            return Some((values, ty));
        }
        for value in &mut values {
            if value.ty != Type::Any {
                *value = self.boxed(value.clone(), Type::Any);
            }
        }
        Some((values, Type::Any))
    }

    /// A map whose keys can be of any type, which only other languages have.
    fn guest_dict(
        &mut self,
        language: Guest,
        keys: &[ast::Expr],
        values: &[ast::Expr],
        span: Span,
    ) -> Option<hir::Expr> {
        let pair = |(key, value): (&ast::Expr, &ast::Expr)| ast::Expr {
            kind: ast::ExprKind::Tuple(vec![key.clone(), value.clone()]),
            span: key.span.to(value.span),
        };
        let pairs = ast::Expr {
            kind: ast::ExprKind::List(keys.iter().zip(values).map(pair).collect()),
            span,
        };
        let pairs = self.guest_value(language, &pairs)?;
        self.ask_guest(language, "builtin", vec![text("dict", span), pairs], span)
    }

    fn given_to_guest(&mut self, language: Guest, value: hir::Expr) -> Option<hir::Expr> {
        let value = self.through(value)?;
        if self.has_guest(language, value.ty, true) {
            return Some(value);
        }
        let shown = self.show(value.ty);
        let message = format!("{} cannot take a value of type `{shown}`", language.name());
        self.diagnostics
            .push(Diagnostic::error(value.span, message).with_help(TAKES));
        None
    }

    /// Makes a value one of another language.
    pub(super) fn made_guest(&mut self, language: Guest, value: hir::Expr) -> Option<hir::Expr> {
        let span = value.span;
        let value = self.given_to_guest(language, value)?;
        self.ask_guest(language, "value", vec![value], span)
    }

    /// Reads a value of another language as one of a type of Isimud. It fails while the program runs if it
    /// is something else.
    pub(super) fn out_of_guest(&mut self, value: hir::Expr, wanted: Type) -> Option<hir::Expr> {
        let span = value.span;
        let language = self.language_of(value.ty)?;
        if !self.has_guest(language, wanted, false) {
            let shown = self.show(wanted);
            let message = format!("a value of {} cannot become `{shown}`", language.name());
            self.diagnostics
                .push(Diagnostic::error(span, message).with_help(
                    "it can become a number, a text, a `bool`, or a list, map or tuple of them",
                ));
            return None;
        }
        let value = self.not_null(value);
        let Type::List(list) = self.list_of(wanted) else {
            return None;
        };
        let element = hir::Expr {
            kind: ExprKind::Described(list),
            ty: Type::INT,
            span,
        };
        let read = self.guest_call(language, "convert", vec![value, element], span)?;
        let from = read.ty;
        let (keep, read) = self.keep(read);
        let ExprKind::Local(local) = read.kind else {
            return None;
        };
        let read = Box::new(self.unboxed(local, from, wanted, span));
        Some(hir::Expr {
            kind: ExprKind::Do(vec![keep], read),
            ty: wanted,
            span,
        })
    }

    /// What a language makes of its value and then gives as one of a type of Isimud.
    fn ask_guest_for(
        &mut self,
        action: &str,
        values: Vec<hir::Expr>,
        ty: Type,
        span: Span,
    ) -> Option<hir::Expr> {
        let language = self.language_of(values.first()?.ty)?;
        let value = self.ask_guest(language, action, values, span)?;
        self.out_of_guest(value, ty)
    }

    pub(super) fn guest_truth(&mut self, value: hir::Expr) -> Option<hir::Expr> {
        let span = value.span;
        let value = self.not_null(value);
        let language = self.language_of(value.ty)?;
        let truth = self.guest_call(language, "truth", vec![value], span)?;
        self.out_of_guest(truth, Type::Bool)
    }

    pub(super) fn guest_text(&mut self, value: hir::Expr) -> Option<hir::Expr> {
        let span = value.span;
        self.ask_guest_for("text", vec![value], Type::String, span)
    }

    pub(super) fn guest_length(&mut self, value: hir::Expr) -> Option<hir::Expr> {
        let span = value.span;
        self.ask_guest_for("length", vec![value], Type::INT, span)
    }

    /// Checks `int(value)` and the like, which convert as they do in the other language.
    pub(super) fn guest_conversion(&mut self, value: hir::Expr, ty: Type) -> Option<hir::Expr> {
        let span = value.span;
        let (name, letter) = match ty {
            Type::Int(_) => ("int", b'I'),
            Type::Float(_) => ("float", b'D'),
            _ => return self.out_of_guest(value, ty),
        };
        let letter = hir::Expr {
            kind: ExprKind::Int(letter.into()),
            ty: Type::INT,
            span,
        };
        let value = self.not_null(value);
        let language = self.language_of(value.ty)?;
        let number = self.guest_call(
            language,
            "number",
            vec![value, text(name, span), letter],
            span,
        )?;
        self.out_of_guest(number, ty)
    }

    pub(super) fn guest_field(&mut self, value: hir::Expr, name: &ast::Name) -> Option<hir::Expr> {
        let span = value.span.to(name.span);
        let language = self.language_of(value.ty)?;
        self.ask_guest(
            language,
            "get",
            vec![value, text(&name.text, name.span)],
            span,
        )
    }

    /// The positional arguments of a call and the ones with names, after the list of these names.
    fn guest_call_values(
        &mut self,
        language: Guest,
        args: &[ast::Arg],
        span: Span,
    ) -> Option<Vec<hir::Expr>> {
        let mut names = Vec::new();
        let mut values = Vec::new();
        let mut is_wrong = false;
        for arg in args {
            if let Some(name) = &arg.name {
                names.push(text(&name.text, name.span));
            } else if !names.is_empty() && !is_wrong {
                is_wrong = true;
                let message = "a value without a name cannot follow one with a name";
                self.error(arg.value.span, message);
            }
            let value = self.guest_value(language, &arg.value);
            is_wrong |= value.is_none();
            values.extend(value);
        }
        if is_wrong {
            return None;
        }
        let names = hir::Expr {
            kind: ExprKind::List(names),
            ty: self.list_of(Type::String),
            span,
        };
        values.insert(0, names);
        Some(values)
    }

    /// Checks `value(args)`.
    pub(super) fn call_guest(
        &mut self,
        value: hir::Expr,
        args: &[ast::Arg],
        span: Span,
    ) -> Option<hir::Expr> {
        let language = self.language_of(value.ty)?;
        let mut values = self.guest_call_values(language, args, span)?;
        values.insert(0, value);
        self.ask_guest(language, "call", values, span)
    }

    /// Checks `value.name(args)`.
    pub(super) fn guest_method(
        &mut self,
        value: hir::Expr,
        name: &ast::Name,
        args: &[ast::Arg],
        span: Span,
    ) -> Option<hir::Expr> {
        let language = self.language_of(value.ty)?;
        // The parser writes `x in value` as this method, at the place of the `in`.
        let is_written = name.span.end - name.span.start == name.text.len();
        let is_in = name.text == "__contains__" || name.text == "contains" && !is_written;
        if let (true, [item]) = (is_in, args) {
            let item = self.guest_value(language, &item.value)?;
            return self.ask_guest_for("has", vec![value, item], Type::Bool, span);
        }
        let mut values = self.guest_call_values(language, args, span)?;
        values.splice(0..0, [value, text(&name.text, name.span)]);
        self.ask_guest(language, "method", values, span)
    }

    /// The index in `value[index]`. Several can stand there, as in `matrix[0, 1]`.
    fn guest_index(&mut self, language: Guest, index: &ast::Expr) -> Option<hir::Expr> {
        let ast::ExprKind::Types(types) = &index.kind else {
            return self.guest_value(language, index);
        };
        // Without knowing what comes before, the parser took the names for types.
        let names = types.iter().map(|ty| {
            let is_plain = ty.pointers == 0
                && ty.args.is_empty()
                && ty.element.is_none()
                && ty.params.is_empty()
                && !ty.is_optional;
            let name = |name: &ast::Name| ast::Expr {
                kind: ast::ExprKind::Name(name.text.clone()),
                span: name.span,
            };
            is_plain.then(|| match &ty.module {
                Some(base) => ast::Expr {
                    kind: ast::ExprKind::Field {
                        base: Box::new(name(base)),
                        name: ty.name.clone(),
                    },
                    span: base.span.to(ty.name.span),
                },
                None => name(&ty.name),
            })
        });
        let Some(names) = names.collect::<Option<Vec<_>>>() else {
            self.error(index.span, "expected a value, found types");
            return None;
        };
        self.guest_value(
            language,
            &ast::Expr {
                kind: ast::ExprKind::Tuple(names),
                span: index.span,
            },
        )
    }

    pub(super) fn guest_element(
        &mut self,
        value: hir::Expr,
        index: &ast::Expr,
    ) -> Option<hir::Expr> {
        let span = value.span.to(index.span);
        let language = self.language_of(value.ty)?;
        let index = self.guest_index(language, index)?;
        self.ask_guest(language, "item", vec![value, index], span)
    }

    pub(super) fn guest_part(
        &mut self,
        value: hir::Expr,
        ends: [Option<&ast::Expr>; 3],
        span: Span,
    ) -> Option<hir::Expr> {
        let language = self.language_of(value.ty)?;
        let nothing = ast::Expr {
            kind: ast::ExprKind::Null,
            span,
        };
        let ends = ends.map(|end| self.guest_value(language, end.unwrap_or(&nothing)));
        let mut values = vec![value];
        for end in ends {
            values.push(end?);
        }
        self.ask_guest(language, "part", values, span)
    }

    pub(super) fn guest_unary(
        &mut self,
        op: UnaryOp,
        value: hir::Expr,
        span: Span,
    ) -> Option<hir::Expr> {
        let language = self.language_of(value.ty)?;
        let action = if op == UnaryOp::Neg {
            "neg"
        } else {
            op.symbol()
        };
        self.ask_guest(language, action, vec![value], span)
    }

    /// Whether another language has to do an operation.
    pub(super) fn is_for_guest(&self, op: BinaryOp, lhs: &hir::Expr, rhs: &hir::Expr) -> bool {
        let is_null = |side: &hir::Expr| matches!(side.kind, ExprKind::Null);
        let can_be_null = |side: &hir::Expr| matches!(side.ty, Type::Optional(_));
        let compares_null = matches!(op, BinaryOp::Eq | BinaryOp::Ne)
            && (is_null(lhs) && can_be_null(rhs) || is_null(rhs) && can_be_null(lhs));
        (self.is_guest(lhs.ty) || self.is_guest(rhs.ty)) && !compares_null
    }

    pub(super) fn guest_operation(
        &mut self,
        action: &str,
        lhs: hir::Expr,
        rhs: hir::Expr,
        span: Span,
    ) -> Option<hir::Expr> {
        let language = self.language_of(lhs.ty).or(self.language_of(rhs.ty))?;
        let lhs = self.given_to_guest(language, lhs);
        let rhs = self.given_to_guest(language, rhs);
        self.ask_guest(language, action, vec![lhs?, rhs?], span)
    }

    /// The language that an expression has a value of, without a trace of having looked.
    fn gives_guest(&mut self, expr: &ast::Expr) -> Option<Guest> {
        if !self.has_guests()
            || matches!(
                expr.kind,
                ast::ExprKind::Function(_)
                    | ast::ExprKind::List(_)
                    | ast::ExprKind::Map { .. }
                    | ast::ExprKind::Comprehension { .. }
            )
        {
            return None;
        }
        let (errors, locals) = (self.diagnostics.len(), self.locals.len());
        let value = self.expr(expr, None);
        self.diagnostics.truncate(errors);
        self.locals.truncate(locals);
        self.language_of(value?.ty)
    }

    /// Checks `max(value)` and the like, which another language does for its values.
    pub(super) fn guest_builtin(
        &mut self,
        name: &str,
        args: &[ast::Arg],
        span: Span,
    ) -> Option<Option<(ExprKind, Type)>> {
        if !self.has_guests()
            || !SHARED.contains(&name)
            || args.iter().any(|arg| arg.name.is_some())
        {
            return None;
        }
        let mut args_given = args.iter();
        let language = args_given.find_map(|arg| self.gives_guest(&arg.value))?;
        let mut values = vec![Some(text(name, span))];
        values.extend(
            args.iter()
                .map(|arg| self.guest_value(language, &arg.value)),
        );
        let values = values.into_iter().collect::<Option<Vec<_>>>();
        let called = values.and_then(|values| self.ask_guest(language, "builtin", values, span));
        Some(called.map(|called| (called.kind, called.ty)))
    }

    /// Whether `append` is one of a value of another language.
    pub(super) fn appends_in_guest(&mut self, expr: &ast::Expr) -> bool {
        match &expr.kind {
            ast::ExprKind::Call { path, .. } => {
                !path.is_empty() && self.gives_guest(&lists::expression(path)).is_some()
            }
            ast::ExprKind::Method { base, .. } => self.gives_guest(base).is_some(),
            _ => false,
        }
    }

    /// Checks `value.name = x` and `value[index] += x`. The outer `None` means that the place is
    /// not in a value of another language.
    pub(super) fn assign_in_guest(
        &mut self,
        target: &ast::Place,
        op: Option<BinaryOp>,
        value: &ast::Expr,
    ) -> Option<Option<hir::Stmt>> {
        if !self.has_guests() {
            return None;
        }
        let (last, before) = target.steps.split_last()?;
        let mut base = ast::Expr {
            kind: ast::ExprKind::Name(target.variable.text.clone()),
            span: target.variable.span,
        };
        for step in before {
            let from = base.span;
            let boxed = Box::new(base);
            let (kind, span) = match step {
                ast::Step::Field(name) => (
                    ast::ExprKind::Field {
                        base: boxed,
                        name: name.clone(),
                    },
                    from.to(name.span),
                ),
                ast::Step::Index(index) => (
                    ast::ExprKind::Index {
                        base: boxed,
                        index: Box::new(index.clone()),
                    },
                    from.to(index.span),
                ),
                ast::Step::Deref(span) => (
                    ast::ExprKind::Unary {
                        op: UnaryOp::Deref,
                        operand: boxed,
                    },
                    *span,
                ),
            };
            base = ast::Expr { kind, span };
        }
        self.gives_guest(&base)?;
        Some(self.set_in_guest(&base, last, op, value))
    }

    fn set_in_guest(
        &mut self,
        base: &ast::Expr,
        last: &ast::Step,
        op: Option<BinaryOp>,
        value: &ast::Expr,
    ) -> Option<hir::Stmt> {
        let span = base.span.to(value.span);
        let base = self.expr(base, None)?;
        let base = self.not_null(base);
        let language = self.language_of(base.ty)?;
        let (get, set, place) = match last {
            ast::Step::Field(name) => ("get", "set", Some(text(&name.text, name.span))),
            ast::Step::Index(index) => ("item", "set_item", self.guest_index(language, index)),
            ast::Step::Deref(span) => {
                let message = format!("a value of {} is not a pointer", language.name());
                self.error(*span, message);
                return None;
            }
        };
        let value = self.guest_value(language, value);
        let (place, value) = (place?, value?);
        let Some(op) = op else {
            return self.tell_guest(language, set, vec![base, place, value], span);
        };
        // The base and the index are read once.
        let (keep_base, base) = self.keep(base);
        let (keep_place, place) = self.keep(place);
        let old = self.ask_guest(language, get, vec![base.clone(), place.clone()], span)?;
        let action = format!("{}=", op.symbol());
        let new = self.ask_guest(language, &action, vec![old, value], span)?;
        let store = self.tell_guest(language, set, vec![base, place, new], span)?;
        Some(hir::Stmt::Block(vec![keep_base, keep_place, store]))
    }

    /// What a `for` goes through for a value of another language.
    pub(super) fn guest_rounds(&mut self, value: hir::Expr) -> Option<hir::Expr> {
        let span = value.span;
        let value = self.not_null(value);
        let language = self.language_of(value.ty)?;
        self.guest_call(language, "each", vec![value], span)
    }

    /// Takes a value apart into so many others, as a tuple.
    pub(super) fn guest_tuple(&mut self, value: hir::Expr, count: usize) -> Option<hir::Expr> {
        let span = value.span;
        let number = |index: usize| hir::Expr {
            kind: ExprKind::Int(index as i128),
            ty: Type::INT,
            span,
        };
        let language = self.language_of(value.ty)?;
        let parts = self.ask_guest(language, "unpack", vec![value, number(count)], span)?;
        let object = parts.ty;
        let (keep, parts) = self.keep(parts);
        let mut values = Vec::new();
        for index in 0..count {
            let value =
                self.ask_guest(language, "item", vec![parts.clone(), number(index)], span)?;
            values.push((index, value));
        }
        let ty = self.tuple_of(vec![object; count]);
        let tuple = Box::new(hir::Expr {
            kind: ExprKind::Struct(values),
            ty,
            span,
        });
        Some(hir::Expr {
            kind: ExprKind::Do(vec![keep], tuple),
            ty,
            span,
        })
    }

    /// Checks `for a, b in pairs` for something that another language goes through.
    pub(super) fn for_guest_pairs(
        &mut self,
        (first, second): (&'a ast::Name, &'a ast::Name),
        pairs: hir::Expr,
        body: &mut dyn FnMut(&mut Self) -> Vec<hir::Stmt>,
    ) -> Option<hir::Stmt> {
        let object = pairs.ty;
        let rounds = self.guest_rounds(pairs)?;
        let name = super::choices::kept(&ast::Name {
            text: " pair".to_string(),
            span: rounds.span,
        });
        let mut is_right = true;
        let statement = self.for_object(name, rounds, &mut |checker| {
            let pair = checker.scope.get(name.text.as_str());
            let pair = pair.and_then(|binding| binding.local);
            let tuple = pair.and_then(|(local, ty)| {
                let value = hir::Expr {
                    kind: ExprKind::Local(local),
                    ty,
                    span: name.span,
                };
                checker.guest_tuple(value, 2)
            });
            let mut statements = Vec::new();
            let names = [first, second];
            let outer = names.map(|name| checker.is_declared(&name.text));
            let locals = names.map(|name| checker.declare(name, LocalKind::Loop, Some(object)));
            if let (Some(tuple), [Some(first), Some(second)]) = (tuple, locals) {
                let ty = tuple.ty;
                let (keep, tuple) = checker.keep(tuple);
                statements.push(keep);
                for (index, local) in [first, second].into_iter().enumerate() {
                    statements.push(hir::Stmt::Store {
                        local,
                        path: Vec::new(),
                        value: hir::Expr {
                            kind: ExprKind::Field(Box::new(tuple.clone()), index),
                            ty: object,
                            span: tuple.span,
                        },
                    });
                }
                debug_assert!(checker.is_tuple(ty));
            } else {
                is_right = false;
            }
            statements.extend(body(checker));
            for (name, was_there) in names.iter().zip(outer) {
                if !was_there {
                    checker.leave(name.text.as_str());
                }
            }
            statements
        });
        statement.filter(|_| is_right)
    }

    /// Checks `name(args)` for a name that has a value of another language.
    pub(super) fn call_guest_name(
        &mut self,
        callee: &ast::Name,
        args: &[ast::Arg],
        span: Span,
    ) -> Option<Option<hir::Expr>> {
        let name = callee.text.as_str();
        let value = if let Some(binding) = self.scope.get(name).copied() {
            if !binding.local.is_some_and(|(_, ty)| {
                self.is_guest(ty) || self.is_guest(self.innermost_pointee(ty))
            }) {
                return None;
            }
            self.expr(
                &ast::Expr {
                    kind: ast::ExprKind::Name(name.to_string()),
                    span: callee.span,
                },
                None,
            )
        } else {
            self.guest_named(name, callee.span)?
        };
        let Some(value) = value else {
            self.unused_arguments(args);
            return Some(None);
        };
        let value = self.not_null(value);
        Some(self.call_guest(value, args, span))
    }

    /// Checks `value[start:end:step]`. The outer `None` means that it is not one of another
    /// language.
    pub(super) fn guest_step(
        &mut self,
        base: &ast::Expr,
        [start, end]: [&Option<Box<ast::Expr>>; 2],
        step: &ast::Expr,
        span: Span,
    ) -> Option<Option<hir::Expr>> {
        self.gives_guest(base)?;
        let base = self.expr(base, None)?;
        Some(self.guest_part(base, [start.as_deref(), end.as_deref(), Some(step)], span))
    }

    /// What gives the pairs for a `for` with two names.
    pub(super) fn guest_pairs(
        &mut self,
        action: &str,
        mut values: Vec<hir::Expr>,
        span: Span,
    ) -> Option<hir::Expr> {
        let language = values.iter().find_map(|value| self.language_of(value.ty))?;
        if language == Guest::JavaScript && matches!(action, "iterate" | "items") {
            // Its objects have neither a method for it nor go through themselves.
            let action = if action == "items" { action } else { "pairs" };
            return self.ask_guest(language, action, values, span);
        }
        if action == "iterate" {
            return self.ask_guest(language, action, values, span);
        }
        if action == "items" {
            let names = hir::Expr {
                kind: ExprKind::List(Vec::new()),
                ty: self.list_of(Type::String),
                span,
            };
            values.extend([text(action, span), names]);
            return self.ask_guest(language, "method", values, span);
        }
        let mut given = vec![text(action, span)];
        for value in values {
            given.push(self.given_to_guest(language, value)?);
        }
        self.ask_guest(language, "builtin", given, span)
    }

    /// Checks `await value`, which waits for a promise of JavaScript. The outer `None` means that
    /// the value is something else.
    pub(super) fn await_promise(&mut self, value: &hir::Expr) -> Option<Option<hir::Expr>> {
        let language = self.language_of(value.ty)?;
        let value = self.not_null(value.clone());
        let span = value.span;
        (language == Guest::JavaScript)
            .then(|| self.ask_guest(language, "await", vec![value], span))
    }
}
