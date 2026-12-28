//! Lists: creating them, their elements, and what changes them.

use super::closures::BY;
use super::maps::unknown_types;
use super::structs::{Place, StepRef};
use super::{Checker, LocalKind, MARKER, Rounds, ZIP, literal_type};
use crate::hir::{self, Index, ListId, Local, LocalId, Step, Type};
use isimud_ast as ast;
use isimud_diagnostics::{Diagnostic, Span};

const APPEND: &str = "append";

/// In a high-level file, `items = []` leaves the type of the elements to a later
/// use of the variable. The body is then checked once more with that type.
#[derive(Default)]
pub(super) struct EmptyLists {
    /// The types found, by variable, as `name_in_round` names them.
    found: Vec<(String, Type)>,
    /// The variables without a type and where they are created. The type is not
    /// missed where another error, or a type not known yet, may have hidden it.
    untyped: Vec<Untyped>,
    /// The errors not reported because of that, with their modules. They are
    /// needed if it turns out that there is no other error.
    pub hidden: Vec<(usize, Diagnostic)>,
}

struct Untyped {
    name: String,
    span: Span,
    is_missed: bool,
    is_map: bool,
}

impl EmptyLists {
    /// Starts another function.
    pub fn forget(&mut self) {
        self.found.clear();
        self.untyped.clear();
    }

    fn type_of(&self, name: &str) -> Option<Type> {
        let found = self.found.iter().find(|(known, _)| known == name);
        found.map(|(_, ty)| *ty)
    }
}

impl<'a> Checker<'a> {
    /// The type of a list with elements of this type.
    pub(super) fn list_of(&mut self, element: Type) -> Type {
        let known = self.lists.iter().position(|ty| *ty == element);
        Type::List(ListId(known.unwrap_or_else(|| {
            self.lists.push(element);
            self.lists.len() - 1
        })))
    }

    /// The type inside any number of lists and of values of maps.
    pub(super) fn innermost(&self, mut ty: Type) -> Type {
        loop {
            ty = match ty {
                Type::List(id) => self.lists[id.0],
                Type::Map(id) => self.maps[id.0].1,
                Type::Pointer(id) => self.pointers[id.0],
                Type::Array(id) => self.arrays[id.0].0,
                Type::View(id) => self.views[id.0],
                _ => return ty,
            };
        }
    }

    /// Checks a list between brackets.
    pub(super) fn list(
        &mut self,
        elements: &[ast::Expr],
        wanted: Option<Type>,
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        if let Some(Type::Array(id)) = wanted {
            return self.array(elements, id, span);
        }
        let mut element = match wanted {
            Some(Type::List(id)) => Some(self.lists[id.0]),
            _ => None,
        };
        if elements.is_empty() {
            let Some(element) = element else {
                self.unknown_elements(span, "this list");
                return None;
            };
            return Some((hir::ExprKind::List(Vec::new()), self.list_of(element)));
        }
        let is_high = self.is_high();
        let mut first = None;
        if element.is_none() {
            // Number literals adapt to the other elements, as they do to the
            // other side of an operator.
            let types: Vec<_> = elements.iter().map(|e| literal_type(e, is_high)).collect();
            let literals = if types.contains(&Some(Type::FLOAT)) {
                Type::FLOAT
            } else {
                self.default_int()
            };
            if let Some(index) = types.iter().position(Option::is_none) {
                let value = self.expr(&elements[index], None);
                let mut value = self.storable(value);
                element = value.as_ref().map(|value| value.ty);
                if index > 0 && element.is_some_and(|ty| !ty.is_number()) {
                    // The literals before it cannot adapt, so it is the mistake.
                    element = Some(literals);
                    value = self.expect(value, element);
                }
                first = Some((index, value));
            } else {
                element = Some(literals);
                for value in elements {
                    self.finds_undecided(value.span);
                }
            }
        }
        let mut values = Vec::new();
        for (index, value) in elements.iter().enumerate() {
            values.push(match &mut first {
                Some((at, value)) if *at == index => value.take(),
                _ => {
                    let value = self.expr(value, element);
                    self.expect(value, element)
                }
            });
        }
        let values = values.into_iter().collect::<Option<Vec<_>>>()?;
        Some((hir::ExprKind::List(values), self.list_of(element?)))
    }

    fn unknown_elements(&mut self, span: Span, what: &str) {
        let example = self.show(self.default_int());
        self.diagnostics
            .push(unknown_elements(span, what, &example));
    }

    /// Checks an expression such as `items[0]`.
    pub(super) fn element(
        &mut self,
        base: &ast::Expr,
        index: &ast::Expr,
    ) -> Option<(hir::ExprKind, Type)> {
        let base = self.expr(base, None);
        if let Some(ty) = base
            .as_ref()
            .map(|base| base.ty)
            .filter(|ty| self.is_tuple(*ty))
        {
            let (index, ty) = self.tuple_index(ty, index)?;
            return Some((hir::ExprKind::Field(Box::new(base?), index), ty));
        }
        if self.is_guest_value(&base) {
            let value = self.guest_element(base?, index)?;
            return Some((value.kind, value.ty));
        }
        if let Some(Type::Map(id)) = base.as_ref().map(|base| base.ty) {
            let (key, value) = self.maps[id.0];
            let key = Box::new(self.key(index, key)?);
            return Some((hir::ExprKind::AtKey(Box::new(base?), key), value));
        }
        let index = self.index(index);
        let base = base?;
        if base.ty == Type::String {
            self.uses_string(base.span);
            let base = Box::new(base);
            return Some((hir::ExprKind::Element(base, index?), Type::String));
        }
        let ty = self.element_of(base.ty, base.span)?;
        let base = self.through(base)?;
        Some((hir::ExprKind::Element(Box::new(base), index?), ty))
    }

    pub(super) fn element_of(&mut self, ty: Type, span: Span) -> Option<Type> {
        if let Type::Pointer(id) = ty {
            self.needs_unsafe(span, "using what a pointer points to");
            return Some(self.pointers[id.0]);
        }
        if let Some(element) = self.elements_of(ty) {
            return Some(element);
        }
        let ty = self.show(ty);
        self.diagnostics.push(
            Diagnostic::error(span, format!("cannot take an element of `{ty}`"))
                .with_help("only lists and maps have elements"),
        );
        None
    }

    pub(super) fn index(&mut self, index: &ast::Expr) -> Option<Index> {
        let value = self.expr(index, None);
        Some(Index {
            value: Box::new(self.integer(value)?),
            from_end: self.is_high(),
        })
    }

    /// Checks `len(items)`.
    pub(super) fn length(
        &mut self,
        args: &[ast::Arg],
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        let mut args_checked = self.arguments(args, &[]);
        self.expect_args("len", 1, args.len(), span)?;
        let list = args_checked.remove(0)?;
        let list = self.through(list)?;
        if self.is_guest(list.ty) {
            let length = self.guest_length(list)?;
            return Some((length.kind, length.ty));
        }
        if list.ty == Type::String {
            self.uses_string(list.span);
        } else if self.elements_of(list.ty).is_none() && !matches!(list.ty, Type::Map(_)) {
            let found = self.show(list.ty);
            let message = format!("`len` takes a list, a map or a string, found `{found}`");
            self.error(list.span, message);
            return None;
        }
        Some((hir::ExprKind::Length(Box::new(list)), Type::INT))
    }

    /// Checks a statement such as `items.append(1)`. Returns `None` if the
    /// expression is something else.
    pub(super) fn append(&mut self, expr: &ast::Expr) -> Option<Option<hir::Stmt>> {
        if self.appends_in_guest(expr) || self.has_own_append(expr) {
            return None;
        }
        let (variable, steps, args, called) = match &expr.kind {
            ast::ExprKind::Call {
                path, callee, args, ..
            } if callee.text == APPEND => {
                let (variable, fields) = path.split_first()?;
                let steps = fields.iter().map(StepRef::Field).collect();
                (variable.clone(), steps, args, callee.span)
            }
            ast::ExprKind::Method {
                base, name, args, ..
            } if name.text == APPEND => {
                let (variable, steps) = parts(base)?;
                (variable, steps, args, name.span)
            }
            _ => return None,
        };
        let name = variable.text.as_str();
        let binding = self.scope.get(name).copied()?;
        if steps.is_empty() && binding.local.is_none() && self.field_named(name).is_none() {
            let value = self.arguments(args, &[]).into_iter().next().flatten();
            let ty = value.map(|value| self.list_of(value.ty));
            self.settle(name, ty);
            return Some(None);
        }
        let place = self.place(&variable, steps);
        if let Some(place) = &place {
            self.means_method(place.ty(), APPEND, called);
        }
        Some(self.append_to(place, args, expr.span))
    }

    /// Whether this calls the `append` of a class and not that of a list.
    fn has_own_append(&mut self, expr: &ast::Expr) -> bool {
        if !self.methods.values().any(|own| own.contains_key(APPEND)) {
            return false;
        }
        let written;
        let base = match &expr.kind {
            ast::ExprKind::Call { path, callee, .. }
                if callee.text == APPEND && !path.is_empty() =>
            {
                written = expression(path);
                &written
            }
            ast::ExprKind::Method { base, name, .. } if name.text == APPEND => base,
            _ => return false,
        };
        let (errors, locals) = (self.diagnostics.len(), self.locals.len());
        let value = self.expr(base, None);
        self.diagnostics.truncate(errors);
        self.locals.truncate(locals);
        value.is_some_and(|value| !matches!(value.ty, Type::List(_)))
    }

    fn append_to(
        &mut self,
        place: Option<Place>,
        args: &[ast::Arg],
        span: Span,
    ) -> Option<hir::Stmt> {
        let Some(mut place) = place else {
            self.unused_arguments(args);
            return None;
        };
        let Type::List(id) = place.ty() else {
            let ty = self.show(place.ty());
            self.error(place.span, format!("`{ty}` has no `append`"));
            self.unused_arguments(args);
            return None;
        };
        let element = self.lists[id.0];
        let value = self
            .typed_arguments(APPEND, args, &[Some(element)], span)?
            .remove(0);
        // The indexes come before the value, as they are written.
        let mut statements = self.fix_indexes(&mut place);
        let append = hir::Stmt::Append {
            local: place.local,
            path: place.path(),
            value,
        };
        if statements.is_empty() {
            return Some(append);
        }
        statements.push(append);
        Some(hir::Stmt::Block(statements))
    }

    /// Checks an expression such as `items[1..3]`.
    pub(super) fn slice(
        &mut self,
        base: &ast::Expr,
        start: Option<&ast::Expr>,
        end: Option<&ast::Expr>,
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        let list = self.expr(base, None);
        if self.is_guest_value(&list) {
            let part = self.guest_part(list?, [start, end, None], span)?;
            return Some((part.kind, part.ty));
        }
        let start = start.map(|start| self.index(start));
        let end = end.map(|end| self.index(end));
        let mut list = list?;
        let loan = list.ty.held().map(|held| {
            let can_change = Self::only_reads(&list).is_none();
            Type::Loan(held, can_change)
        });
        if loan.is_some() {
            list = self.through(list)?;
        }
        let ty = list.ty;
        if matches!(ty, Type::Array(_) | Type::View(_) | Type::Pointer(_)) {
            let (start, end) = (or_wrong(start)?, or_wrong(end)?);
            let (kind, ty) = self.view(base, list, start, end, span)?;
            return Some((kind, loan.unwrap_or(ty)));
        }
        if ty == Type::String {
            self.uses_string(list.span);
        } else if !matches!(ty, Type::List(_)) {
            let shown = self.show(ty);
            self.diagnostics.push(
                Diagnostic::error(list.span, format!("cannot take a part of `{shown}`"))
                    .with_help("only lists and strings have parts"),
            );
            return None;
        }
        // An end that is written but wrong has reported its error.
        let (start, end) = (or_wrong(start)?, or_wrong(end)?);
        let list = Box::new(list);
        Some((hir::ExprKind::Slice { list, start, end }, ty))
    }

    /// Checks a call after an expression. Only lists and maps have any.
    pub(super) fn method(
        &mut self,
        base: &ast::Expr,
        name: &ast::Name,
        args: &[ast::Arg],
        span: Span,
        wanted: Option<Type>,
    ) -> Option<(hir::ExprKind, Type)> {
        let text = name.text.as_str();
        if text == MARKER {
            self.complete_member(base);
        }
        if let Some(ty) = self.type_before(base) {
            return self.variant_of(ty, name, Some(args), span, wanted);
        }
        if let Some(called) = self.own_method(base, name, &[], args, span, wanted) {
            return called;
        }
        self.known_method(base, name, args, span, wanted)
    }

    /// Checks a call such as `bank.query[User](...)`.
    pub(super) fn method_with_types(
        &mut self,
        base: &ast::Expr,
        name: &ast::Name,
        types: &[ast::TypeRef],
        args: &[ast::Arg],
        span: Span,
        wanted: Option<Type>,
    ) -> Option<(hir::ExprKind, Type)> {
        if let Some(called) = self.own_method(base, name, types, args, span, wanted) {
            return called;
        }
        let value = self.expr(base, None);
        self.unused_arguments(args);
        let shown = self.show(value?.ty);
        let text = &name.text;
        self.error(
            name.span,
            if matches!(text.as_str(), APPEND | "get" | "pop") {
                format!("`{text}` does not take a type")
            } else {
                format!("`{shown}` has no `{text}`")
            },
        );
        None
    }

    /// Checks a call of a method that the language has.
    pub(super) fn known_method(
        &mut self,
        base: &ast::Expr,
        name: &ast::Name,
        args: &[ast::Arg],
        span: Span,
        wanted: Option<Type>,
    ) -> Option<(hir::ExprKind, Type)> {
        let text = name.text.as_str();
        match text {
            "contains" | "find" => return self.search(base, name, args, span),
            "count" | "index" if self.is_high() => {
                return self.search_as_in_python(base, name, args, span);
            }
            "get" | "items" | "keys" | "values" => {
                match (name.text.as_str(), &base.kind, args) {
                    ("get", ast::ExprKind::Name(map), [key, other]) if self.is_untyped_map(map) => {
                        self.settle_map(map, &key.value, &other.value);
                        return None;
                    }
                    _ => {}
                }
                let Some(map) = self.expr(base, None) else {
                    self.unused_arguments(args);
                    return None;
                };
                return self.read_map(map, name, args, span);
            }
            "insert" | "pop" | "remove" | "sort" | "reverse" | "clear" => {
                return self.change(base, name, args, span);
            }
            APPEND if parts(base).is_some() => self.diagnostics.push(
                Diagnostic::error(name.span, "`append` gives no value")
                    .with_help("it changes the list, so write it as a statement of its own"),
            ),
            APPEND => self.needs_variable(name),
            "parse" if !self.is_high() && args.is_empty() => {
                let value = self.expr(base, None)?;
                if value.ty != Type::String {
                    let found = self.show(value.ty);
                    let message = format!("`parse` converts a string, found `{found}`");
                    self.error(value.span, message);
                    return None;
                }
                let Some(ty) = wanted.filter(|ty| ty.is_number()) else {
                    let ty = if self.is_low() { "i32" } else { "int" };
                    self.diagnostics.push(
                        Diagnostic::error(name.span, "nothing tells the type to convert to")
                            .with_help(format!("write it, as in `text.parse::<{ty}>()`")),
                    );
                    return None;
                };
                return self.converted(value, ty);
            }
            _ => {
                if let Some(function) = self.callable_field(base, name) {
                    return self.call_pointer(function, args, span);
                }
                if self.is_high() {
                    let Some(base) = self.expr(base, None) else {
                        self.unused_arguments(args);
                        return None;
                    };
                    if matches!(base.ty, Type::Sync(_)) {
                        return self.sync_method(base, name, args, span);
                    }
                    return self.text_method(base, name, args, span);
                }
                if let Some(base) = self.expr(base, None) {
                    if matches!(base.ty, Type::Sync(_)) {
                        return self.sync_method(base, name, args, span);
                    }
                    if base.ty == Type::String && text == "chars" {
                        self.typed_arguments(text, args, &[], span)?;
                        return self.chars(base, span);
                    }
                    let shown = self.show(base.ty);
                    self.error(name.span, format!("`{shown}` has no `{text}`"));
                }
            }
        }
        self.unused_arguments(args);
        None
    }

    fn needs_variable(&mut self, name: &ast::Name) {
        let message = format!("`{}` needs a variable to change", name.text);
        self.diagnostics.push(
            Diagnostic::error(name.span, message).with_help("put the list in a variable first"),
        );
    }

    /// The type of the elements of a list whose function is called.
    fn elements_for(&mut self, ty: Type, name: &ast::Name) -> Option<Type> {
        if let Type::List(id) = ty {
            self.means_method(ty, &name.text, name.span);
            return Some(self.lists[id.0]);
        }
        let ty = self.show(ty);
        self.error(name.span, format!("`{ty}` has no `{}`", name.text));
        None
    }

    /// Checks `for key, value in map` and `for index, item in items`. High-level files write
    /// the second as in Python, with `enumerate(items)`.
    pub(super) fn for_pairs(
        &mut self,
        (first, second): (&'a ast::Name, &'a ast::Name),
        list: &ast::Expr,
        body: Rounds<'_, 'a>,
    ) -> Option<hir::Stmt> {
        let span = list.span;
        if self.fields_call(list).is_some() {
            self.diagnostics.push(
                Diagnostic::error(second.span, "`fields` gives one name in each round")
                    .with_help("it has both, as in `field.name` and `field.value`"),
            );
            return None;
        }
        let mut is_counted = !self.is_high();
        let mut has_pairs = false;
        let mut whole = list;
        let mut zipped = None;
        let items;
        if let ast::ExprKind::Call {
            path, callee, args, ..
        } = &list.kind
        {
            match (path.as_slice(), callee.text.as_str(), args.as_slice()) {
                ([], "enumerate", [items]) if self.is_high() && !self.is_item("enumerate") => {
                    is_counted = true;
                    whole = &items.value;
                }
                ([], ZIP, [left, right]) if self.is_high() && !self.is_item(ZIP) => {
                    zipped = Some(&right.value);
                    whole = &left.value;
                }
                ([_, ..], "items", []) => {
                    items = expression(path);
                    whole = &items;
                    has_pairs = true;
                }
                _ => {}
            }
        }
        let mut list = self.expr(whole, None);
        if list.as_ref().is_some_and(|list| list.ty == Type::String) {
            list = self.letters(list?);
        }
        let mut other = None;
        if let Some(right) = zipped {
            let mut right = self.expr(right, None);
            if right.as_ref().is_some_and(|right| right.ty == Type::String) {
                right = self.letters(right?);
            }
            other = Some(right);
        }
        if self.is_guest_value(&list) || other.as_ref().is_some_and(|it| self.is_guest_value(it)) {
            let mut values = vec![list?];
            if let Some(other) = other {
                values.push(other?);
            }
            let action = if has_pairs {
                "items"
            } else if values.len() == 2 {
                ZIP
            } else if is_counted {
                "enumerate"
            } else {
                "iterate"
            };
            let pairs = self.guest_pairs(action, values, span)?;
            return self.for_guest_pairs((first, second), pairs, body);
        }
        let ty = list.as_ref().map(|list| list.ty);
        let mut pair = None;
        let types = match ty {
            Some(left) if other.is_some() => {
                let right = other.as_ref().and_then(|right| right.as_ref());
                let right = right.map(|right| right.ty);
                let types = self
                    .elements_of(left)
                    .zip(right.and_then(|ty| self.elements_of(ty)));
                if types.is_none() && right.is_some() {
                    self.error(span, "`zip` takes two lists");
                }
                types
            }
            Some(Type::Map(id)) => Some(self.maps[id.0]),
            Some(ty) => match self.elements_of(ty) {
                Some(element) if is_counted => Some((Type::INT, element)),
                Some(element @ Type::Struct(id))
                    if self.is_tuple(element) && self.structs[id.0].arguments.len() == 2 =>
                {
                    pair = Some(element);
                    let types = &self.structs[id.0].arguments;
                    Some((types[0], types[1]))
                }
                Some(_) => {
                    self.diagnostics.push(
                        Diagnostic::error(span, "a list gives one value at a time")
                            .with_help("to count them too, write `enumerate(...)` around it"),
                    );
                    None
                }
                None => {
                    let shown = self.show(ty);
                    self.error(span, format!("cannot go through `{shown}` in pairs"));
                    None
                }
            },
            None => None,
        };
        let outer: Vec<_> = [first, second]
            .iter()
            .filter(|name| !self.is_declared(&name.text))
            .map(|name| name.text.as_str())
            .collect();
        let key = self.declare(first, LocalKind::Loop, types.map(|(key, _)| key));
        let value = self.declare(second, LocalKind::Loop, types.map(|(_, value)| value));
        let body = body(self);
        for name in outer {
            self.leave(name);
        }
        let (mut list, (key_type, value_type), key, value) = (list?, types?, key?, value?);
        if let Some(held) = list.ty.held() {
            // Lent until the loop ends.
            list = self.lend_to(&list, Type::Loan(held, false))??;
        }
        let other = match other {
            Some(other) => Some(other?),
            None => None,
        };

        let expr = |kind, ty| hir::Expr { kind, ty, span };
        let set = |local, value| hir::Stmt::Store {
            local,
            path: Vec::new(),
            value,
        };
        let position = self.hidden(Type::INT);
        let place = || Index {
            value: Box::new(expr(hir::ExprKind::Local(position), Type::INT)),
            from_end: false,
        };
        let mut statements = Vec::new();
        let (values, mut rounds);
        let mut keys_of = None;
        if let Some(other) = other {
            let keys = (self.hidden(list.ty), list.ty);
            values = (self.hidden(other.ty), other.ty);
            statements.push(set(keys.0, list));
            statements.push(set(values.0, other));
            let next = Box::new(expr(hir::ExprKind::Local(keys.0), keys.1));
            let next = expr(hir::ExprKind::Element(next, place()), key_type);
            rounds = vec![set(key, next)];
            keys_of = Some(keys);
        } else if let Type::Map(_) = list.ty {
            let map = self.hidden(list.ty);
            let read = || Box::new(expr(hir::ExprKind::Local(map), list.ty));
            let (keys_type, values_type) = (self.list_of(key_type), self.list_of(value_type));
            let keys = self.hidden(keys_type);
            values = (self.hidden(values_type), values_type);
            let part = |part, ty| expr(hir::ExprKind::Entries(read(), part), ty);
            let (all_keys, all_values) = (
                part(hir::MapPart::Keys, keys_type),
                part(hir::MapPart::Values, values_type),
            );
            statements.push(set(map, list));
            statements.push(set(keys, all_keys));
            statements.push(set(values.0, all_values));
            let next = Box::new(expr(hir::ExprKind::Local(keys), keys_type));
            let next = expr(hir::ExprKind::Element(next, place()), key_type);
            rounds = vec![set(key, next)];
        } else {
            values = (self.hidden(list.ty), list.ty);
            statements.push(set(values.0, list));
            rounds = vec![set(key, expr(hir::ExprKind::Local(position), Type::INT))];
        }
        let read = || Box::new(expr(hir::ExprKind::Local(values.0), values.1));
        let read = || match values.1.held() {
            Some(held) => Box::new(expr(hir::ExprKind::Lend(read()), held.like())),
            None => read(),
        };
        if let Some(ty) = pair {
            let (pair, ty_of_pair) = (self.hidden(ty), ty);
            let part = |index, ty| {
                let pair = Box::new(expr(hir::ExprKind::Local(pair), ty_of_pair));
                expr(hir::ExprKind::Field(pair, index), ty)
            };
            rounds = vec![
                set(pair, expr(hir::ExprKind::Element(read(), place()), ty)),
                set(key, part(0, key_type)),
                set(value, part(1, value_type)),
            ];
        } else {
            let next = expr(hir::ExprKind::Element(read(), place()), value_type);
            rounds.push(set(value, next));
        }
        rounds.extend(body);
        let mut end = expr(hir::ExprKind::Length(read()), Type::INT);
        if let Some((keys, ty)) = keys_of {
            // The shorter one tells how many rounds there are.
            let length = Box::new(expr(hir::ExprKind::Local(keys), ty));
            let length = expr(hir::ExprKind::Length(length), Type::INT);
            let last = self.hidden(Type::INT);
            let read_last = || expr(hir::ExprKind::Local(last), Type::INT);
            statements.push(set(last, end));
            let is_shorter = hir::ExprKind::Compare(
                hir::CompareOp::Lt,
                Box::new(length.clone()),
                Box::new(read_last()),
            );
            statements.push(hir::Stmt::If {
                branches: vec![(expr(is_shorter, Type::Bool), vec![set(last, length)])],
                otherwise: Vec::new(),
            });
            end = read_last();
        }
        statements.push(hir::Stmt::For {
            variable: position,
            start: expr(hir::ExprKind::Int(0), Type::INT),
            end,
            inclusive: false,
            body: rounds,
        });
        Some(hir::Stmt::Block(statements))
    }

    fn is_item(&self, name: &str) -> bool {
        self.item_named(name).is_some() || self.scope.contains_key(name)
    }

    /// Checks `items.count(x)`, and `items.index(x)`, which fails if there is none.
    fn search_as_in_python(
        &mut self,
        base: &ast::Expr,
        name: &ast::Name,
        args: &[ast::Arg],
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        let list = self.expr(base, None);
        if let Some(true) = list.as_ref().map(|list| list.ty == Type::String) {
            return self.text_method(list?, name, args, span);
        }
        let element = list.as_ref().map(|list| self.elements_for(list.ty, name));
        let Some(Some(element)) = element else {
            self.unused_arguments(args);
            return None;
        };
        let mut values = self.typed_arguments(&name.text, args, &[Some(element)], span)?;
        values.insert(0, list?);
        let call = self.library_call(&format!("{}_of", name.text), values, span)?;
        Some((call.kind, call.ty))
    }

    /// Checks `items.contains(x)` and `items.find(x)`.
    fn search(
        &mut self,
        base: &ast::Expr,
        name: &ast::Name,
        args: &[ast::Arg],
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        let list = self.expr(base, None);
        if list
            .as_ref()
            .is_some_and(|list| matches!(list.ty, Type::Map(_)))
        {
            return self.read_map(list?, name, args, span);
        }
        if self.is_high() && list.as_ref().is_some_and(|list| list.ty == Type::String) {
            return self.text_method(list?, name, args, span);
        }
        let element = list.as_ref().map(|list| self.elements_for(list.ty, name));
        let Some(Some(element)) = element else {
            self.unused_arguments(args);
            return None;
        };
        let list = list?;
        let value = self.wanted_element(name, args, list.ty, element, span)?;
        let found = hir::ExprKind::Find(Box::new(list), Box::new(value));
        if name.text == "find" {
            return Some((found, Type::INT));
        }
        let number = |kind| {
            let ty = Type::INT;
            Box::new(hir::Expr { kind, ty, span })
        };
        let zero = number(hir::ExprKind::Int(0));
        let is_found = hir::ExprKind::Compare(hir::CompareOp::Ge, number(found), zero);
        Some((is_found, Type::Bool))
    }

    /// Checks the value to look for in a list. It becomes a list of its own, since
    /// the runtime knows how to compare elements of lists.
    fn wanted_element(
        &mut self,
        name: &ast::Name,
        args: &[ast::Arg],
        list: Type,
        element: Type,
        span: Span,
    ) -> Option<hir::Expr> {
        let value = self.typed_arguments(&name.text, args, &[Some(element)], span)?;
        if self.has_strings(element) {
            self.uses_string(span);
        }
        Some(hir::Expr {
            span: value[0].span,
            kind: hir::ExprKind::List(value),
            ty: list,
        })
    }

    /// Checks a call that changes a list in a variable.
    fn change(
        &mut self,
        base: &ast::Expr,
        name: &ast::Name,
        args: &[ast::Arg],
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        let text = name.text.as_str();
        let Some((variable, steps)) = parts(base) else {
            self.needs_variable(name);
            self.unused_arguments(args);
            return None;
        };
        let binding = self.scope.get(variable.text.as_str()).copied();
        let is_field = self.field_named(&variable.text).is_some();
        if steps.is_empty() && !is_field && binding.is_some_and(|binding| binding.local.is_none()) {
            let mut values = self.arguments(args, &[]);
            if text == "insert" && values.len() == 2 {
                let ty = values.remove(1).map(|value| self.list_of(value.ty));
                self.settle(&variable.text, ty);
            }
            return None;
        }
        let place = self.place(&variable, steps);
        if let Some(Type::Map(id)) = place.as_ref().map(Place::ty) {
            let key = self.maps[id.0].0;
            return self.change_map(place?, key, name, args, span);
        }
        let element = place
            .as_ref()
            .map(|place| self.elements_for(place.ty(), name));
        let (Some(place), Some(Some(element))) = (place, element) else {
            self.unused_arguments(args);
            return None;
        };
        let from_end = self.is_high();
        let index = |value| Index {
            value: Box::new(value),
            from_end,
        };
        let mut ty = Type::Void;
        let change = match text {
            "insert" | "pop" => {
                let is_pop = text == "pop";
                let mut values = self.arguments(args, &[None, Some(element)]).into_iter();
                if is_pop && args.is_empty() {
                    ty = element;
                    hir::ListChange::Pop(None)
                } else {
                    let count = if is_pop { 1 } else { 2 };
                    self.expect_args(text, count, args.len(), span)?;
                    let position = self.integer(values.next()?);
                    if is_pop {
                        ty = element;
                        hir::ListChange::Pop(Some(index(position?)))
                    } else {
                        let value = self.expect(values.next()?, Some(element));
                        hir::ListChange::Insert(index(position?), value?)
                    }
                }
            }
            "remove" => {
                let value = self.wanted_element(name, args, place.ty(), element, span)?;
                hir::ListChange::Remove(value)
            }
            "sort" if matches!(args, [arg] if arg.name.as_ref().is_some_and(|name| name.text == BY)) =>
            {
                return self.sort_by(place, element, &args[0].value, span);
            }
            "sort" if !args.is_empty() => {
                self.unused_arguments(args);
                self.diagnostics.push(
                    Diagnostic::error(args[0].value.span, "`sort` only takes `by`")
                        .with_help("give what tells how to sort, as in `by: fn(item): item.name`"),
                );
                return None;
            }
            _ => {
                self.typed_arguments(text, args, &[], span)?;
                match text {
                    "sort" if !self.is_ordered(element) => {
                        let shown = self.show(element);
                        self.diagnostics.push(
                            Diagnostic::error(
                                name.span,
                                format!("cannot sort values of type `{shown}`"),
                            )
                            .with_help("only numbers, strings and tuples of them have an order"),
                        );
                        return None;
                    }
                    "sort" => hir::ListChange::Sort,
                    "reverse" => hir::ListChange::Reverse,
                    _ => hir::ListChange::Clear,
                }
            }
        };
        let kind = hir::ExprKind::Change {
            local: place.local,
            path: place.path(),
            change: Box::new(change),
        };
        Some((kind, ty))
    }

    /// Checks `for name in list`, or in a map, which gives its keys. It goes through them as
    /// they are before the first round, whatever happens to the variable they came from.
    pub(super) fn for_each(
        &mut self,
        name: &'a ast::Name,
        list: &ast::Expr,
        body: Rounds<'_, 'a>,
    ) -> Option<hir::Stmt> {
        let span = list.span;
        if let Some(args) = self.range(list) {
            return self.for_range(name, args, span, body);
        }
        let mut list = self.expr(list, None);
        if self.is_guest_value(&list) {
            list = self.guest_rounds(list?);
        }
        if let Some(Type::Map(id)) = list.as_ref().map(|list| list.ty) {
            let ty = self.list_of(self.maps[id.0].0);
            list = list.map(|map| hir::Expr {
                kind: hir::ExprKind::Entries(Box::new(map), hir::MapPart::Keys),
                ty,
                span,
            });
        }
        if list.as_ref().is_some_and(|list| list.ty == Type::String) {
            list = self.letters(list?);
        }
        if list.as_ref().is_some_and(|list| self.is_channel(list.ty)) {
            return self.for_channel(name, list?, body);
        }
        if list.as_ref().is_some_and(|list| self.gives_values(list.ty)) {
            return self.for_object(name, list?, body);
        }
        let mut element = None;
        if let Some(list) = &list {
            element = self.elements_of(list.ty);
            if element.is_none() {
                let ty = self.show(list.ty);
                let mut error = Diagnostic::error(span, format!("cannot go through `{ty}`"));
                error = error.with_help(if matches!(list.ty, Type::Int(_)) {
                    "write a range, as in `0..10`"
                } else {
                    "`for` takes a list, a map, a string, a range or an object with `next` and `item`"
                });
                self.diagnostics.push(error);
            }
        }
        let is_new = !self.is_declared(&name.text);
        let variable = self.declare(name, LocalKind::Loop, element);
        let body = body(self);
        if is_new {
            self.leave(name.text.as_str());
        }
        let (mut list, element, variable) = (list?, element?, variable?);
        if let Some(held) = list.ty.held() {
            // Lent until the loop ends.
            list = self.lend_to(&list, Type::Loan(held, false))??;
        }

        let ty = list.ty;
        let expr = |kind, ty| hir::Expr { kind, ty, span };
        let whole = self.hidden(ty);
        let position = self.hidden(Type::INT);
        let read = || Box::new(expr(hir::ExprKind::Local(whole), ty));
        let index = Index {
            value: Box::new(expr(hir::ExprKind::Local(position), Type::INT)),
            from_end: false,
        };
        let read = || match ty.held() {
            Some(held) => Box::new(expr(hir::ExprKind::Lend(read()), held.like())),
            None => read(),
        };
        let set = |local, value| hir::Stmt::Store {
            local,
            path: Vec::new(),
            value,
        };
        let next = expr(hir::ExprKind::Element(read(), index), element);
        let mut rounds = vec![set(variable, next)];
        rounds.extend(body);
        let mut statements = vec![
            set(whole, list),
            hir::Stmt::For {
                variable: position,
                start: expr(hir::ExprKind::Int(0), Type::INT),
                end: expr(hir::ExprKind::Length(read()), Type::INT),
                inclusive: false,
                body: rounds,
            },
        ];
        if matches!(ty, Type::List(_)) {
            // Without this, changing the list later would copy it.
            statements.push(set(whole, expr(hir::ExprKind::List(Vec::new()), ty)));
        }
        Some(hir::Stmt::Block(statements))
    }

    /// Adds a variable that the program cannot name.
    pub(super) fn hidden(&mut self, ty: Type) -> LocalId {
        self.locals.push(Local {
            name: String::new(),
            ty,
            global: None,
        });
        LocalId(self.locals.len() - 1)
    }

    /// Makes the indexes of a place be evaluated once, before anything else. Returns
    /// the statements that do it.
    pub(super) fn fix_indexes(&mut self, place: &mut Place) -> Vec<hir::Stmt> {
        let mut statements = Vec::new();
        for (step, _) in &mut place.steps {
            let expr = match step {
                Step::Field(_) | Step::Deref(_) => continue,
                Step::Index(index) => &mut *index.value,
                Step::Key(key) => key,
            };
            if matches!(
                expr.kind,
                hir::ExprKind::Int(_) | hir::ExprKind::Local(_) | hir::ExprKind::Str(_)
            ) {
                continue;
            }
            let (ty, span) = (expr.ty, expr.span);
            let local = self.hidden(ty);
            let kind = hir::ExprKind::Local(local);
            let value = std::mem::replace(expr, hir::Expr { kind, ty, span });
            statements.push(hir::Stmt::Store {
                local,
                path: Vec::new(),
                value,
            });
        }
        statements
    }

    // Empty lists without a type

    /// Whether a value is an empty list whose type its variable must find.
    pub(super) fn is_untyped_list(&self, value: &ast::Expr) -> bool {
        self.is_high() && is_empty(value)
    }

    /// The type a variable created as an empty list was found to have. Without
    /// one, uses of the variable are watched from here on.
    pub(super) fn empty_list(&mut self, name: &str, value: &ast::Expr) -> Option<Type> {
        let name = self.name_in_round(name);
        let found = self.empty_lists.type_of(&name);
        let untyped = &mut self.empty_lists.untyped;
        if found.is_none() && !untyped.iter().any(|known| known.name == name) {
            untyped.push(Untyped {
                name,
                span: value.span,
                is_missed: true,
                is_map: matches!(value.kind, ast::ExprKind::Map { .. }),
            });
        }
        found
    }

    /// Whether a variable without a type yet was created as `{}`.
    pub(super) fn is_untyped_map(&self, name: &str) -> bool {
        let name = self.name_in_round(name);
        let untyped = &self.empty_lists.untyped;
        untyped
            .iter()
            .any(|known| known.name == name && known.is_map)
    }

    /// Notes what a use of a variable tells about its type. `None` if the type
    /// there is itself unknown.
    pub(super) fn settle(&mut self, name: &str, ty: Option<Type>) {
        let name = self.name_in_round(name);
        let lists = &mut self.empty_lists;
        let Some(entry) = lists.untyped.iter_mut().find(|known| known.name == name) else {
            return;
        };
        match ty {
            Some(ty @ (Type::List(_) | Type::Map(_)))
                if lists.found.iter().all(|(known, _)| *known != name) =>
            {
                lists.found.push((name, ty));
            }
            Some(_) => {}
            None => entry.is_missed = false,
        }
    }

    /// Whether checking the body again would find more types. If not, reports the
    /// lists that are left without one.
    pub(super) fn found_lists(&mut self) -> bool {
        let untyped = std::mem::take(&mut self.empty_lists.untyped);
        if untyped
            .iter()
            .any(|known| self.empty_lists.type_of(&known.name).is_some())
        {
            return true;
        }
        for known in untyped {
            let what = format!("`{}`", super::reflection::without_round(&known.name));
            let error = if known.is_map {
                unknown_types(known.span, &what)
            } else {
                unknown_elements(known.span, &what, "int")
            };
            if known.is_missed {
                self.diagnostics.push(error);
            } else if self.current.is_some()
                && !self.empty_lists.hidden.iter().any(|(_, e)| *e == error)
            {
                self.empty_lists.hidden.push((self.module, error));
            }
        }
        false
    }
}

/// Whether an expression is `[]` or `{}`.
pub(super) fn is_empty(expr: &ast::Expr) -> bool {
    match &expr.kind {
        ast::ExprKind::List(elements) => elements.is_empty(),
        ast::ExprKind::Map { keys, .. } => keys.is_empty(),
        _ => false,
    }
}

fn unknown_elements(span: Span, what: &str, example: &str) -> Diagnostic {
    let message = format!("nothing tells the type of the elements of {what}");
    Diagnostic::error(span, message)
        .with_help(format!("write it, as in `items: list[{example}] = []`"))
}

/// The variable an expression is a part of and the way there.
pub(super) fn parts(mut expr: &ast::Expr) -> Option<(ast::Name, Vec<StepRef<'_>>)> {
    let mut steps = Vec::new();
    loop {
        match &expr.kind {
            ast::ExprKind::Field { base, name } => {
                steps.push(StepRef::Field(name));
                expr = base;
            }
            ast::ExprKind::Index { base, index } => {
                steps.push(StepRef::Index(index));
                expr = base;
            }
            ast::ExprKind::Unary {
                op: ast::UnaryOp::Deref,
                operand,
            } => {
                steps.push(StepRef::Deref(expr.span));
                expr = operand;
            }
            ast::ExprKind::Name(text) => {
                steps.reverse();
                let name = ast::Name {
                    text: text.clone(),
                    span: expr.span,
                };
                return Some((name, steps));
            }
            _ => return None,
        }
    }
}

/// Turns an optional part that may be wrong into one that may be absent. Gives `None`
/// if it is wrong.
fn or_wrong(part: Option<Option<Index>>) -> Option<Option<Index>> {
    match part {
        None => Some(None),
        Some(part) => part.map(Some),
    }
}

/// The expression that a path of names stands for, as in `a.b`.
pub(super) fn expression(path: &[ast::Name]) -> ast::Expr {
    let mut names = path.iter();
    let first = names.next().expect("a path has at least one name");
    let mut expr = ast::Expr {
        kind: ast::ExprKind::Name(first.text.clone()),
        span: first.span,
    };
    for name in names {
        expr = ast::Expr {
            span: expr.span.to(name.span),
            kind: ast::ExprKind::Field {
                base: Box::new(expr),
                name: name.clone(),
            },
        };
    }
    expr
}
