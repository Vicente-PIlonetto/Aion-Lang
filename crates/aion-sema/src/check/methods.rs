//! The methods of structs and enums: functions declared inside them, whose first parameter
//! is `self`.

use super::classes::DROP;
use super::items::Item;
use super::lists::parts;
use super::objects::{INIT, OwnerKey, hidden_as};
use super::uses::Meaning;
use super::{Binding, Checker, LocalKind, Type};
use crate::hir::{self, LocalId};
use aion_ast as ast;
use aion_diagnostics::{Diagnostic, Span};

/// The object of a method, as one of the class that its own extends.
pub(super) const SUPER: &str = "super";

/// The name that stands for the value before the `.` in the arguments of a call. No name in
/// a program has a space.
pub(super) const RECEIVER: &str = "the receiver";

impl<'a> Checker<'a> {
    /// Declares a method of a struct or enum of the current module.
    pub(super) fn declare_method(&mut self, owner: &'a ast::Name, name: &'a ast::Name, item: Item) {
        let methods = self.methods.entry((self.module, &owner.text)).or_default();
        if methods.contains_key(name.text.as_str()) {
            let message = format!("`{}` already has a method `{}`", owner.text, name.text);
            self.error(name.span, message);
        } else {
            methods.insert(&name.text, item);
        }
    }

    /// The module and name of a type that can have methods.
    pub(super) fn owner_of(&self, ty: Type) -> Option<(usize, &'a str)> {
        match ty {
            Type::Struct(id) | Type::Class(id) => {
                let found = &self.structs[id.0];
                Some((found.module, &found.name.text))
            }
            Type::Interface(id) => {
                let found = &self.interfaces[id.0];
                Some((found.module, &found.declaration.name.text))
            }
            _ => None,
        }
    }

    pub(super) fn method_of(&self, ty: Type, name: &str) -> Option<Item> {
        self.method_by_name(self.owner_of(ty)?, name)
    }

    /// The method that a type has, by its module and name. It can be of a class it extends.
    pub(super) fn method_by_name(&self, owner: OwnerKey<'a>, name: &str) -> Option<Item> {
        let mut current = Some(owner);
        while let Some(owner) = current {
            let methods = self.methods.get(&owner);
            if let Some(item) = methods.and_then(|methods| methods.get(name)) {
                return Some(*item);
            }
            current = self.base_key(owner);
        }
        None
    }

    /// The type that declares a method which `ty` has: itself or a class it extends.
    pub(super) fn declaring(&self, ty: Type, method: Item) -> Type {
        let declarer = self.declarer(method);
        let mut current = ty;
        while self.owner_of(current) != Some(declarer) {
            let Some(base) = self.base_of(current) else {
                return ty;
            };
            current = base;
        }
        current
    }

    /// The types that a version of a struct, enum or class is for.
    pub(super) fn types_of(&self, ty: Type) -> Vec<Type> {
        match ty {
            Type::Struct(id) | Type::Class(id) => self.structs[id.0].arguments.clone(),
            Type::Interface(id) => self.interfaces[id.0].arguments.clone(),
            _ => Vec::new(),
        }
    }

    /// The types that a call gives to a method, after those of the object. `Ok(None)` if it
    /// gives none, and an error if they are wrong.
    fn types_for_method(
        &mut self,
        owner: Type,
        item: Item,
        name: &ast::Name,
        written: &[ast::TypeRef],
    ) -> Result<Option<Vec<Type>>, ()> {
        if written.is_empty() {
            // The object tells those of its type, whatever the arguments look like.
            let known = self.types_of(self.declaring(owner, item));
            let is_known = matches!(item, Item::Generic(_)) && !known.is_empty();
            return Ok(is_known.then_some(known));
        }
        let function = self.function_of(item);
        let mut all = self.types_of(self.declaring(owner, item));
        let own = &function.types[all.len().min(function.types.len())..];
        if own.is_empty() {
            let message = format!("`{}` does not take a type", name.text);
            self.error(written[0].name.span, message);
            return Err(());
        }
        all.extend(self.given_types(name, own, written).ok_or(())?);
        Ok(Some(all))
    }

    /// Whether `for` can go through an object, which gives one value at a time.
    pub(super) fn gives_values(&self, ty: Type) -> bool {
        let has = |name| self.method_of(ty, name).is_some();
        matches!(ty, Type::Class(_)) && has("next") && has("item")
    }

    /// Checks `for value in object`: `next` goes to the next value and tells whether there is
    /// one, and `item` gives it.
    pub(super) fn for_object(
        &mut self,
        name: &'a ast::Name,
        object: hir::Expr,
        body: &mut dyn FnMut(&mut Self) -> Vec<hir::Stmt>,
    ) -> Option<hir::Stmt> {
        let (span, ty) = (object.span, object.ty);
        let Type::Class(id) = ty else {
            unreachable!("`gives_values` tells");
        };
        // What the file has there is the object itself, not what is kept of it.
        let written = self.found_type(span);
        // It is let go after the loop, also below a `break`.
        let kept = self.hidden(Type::Optional(id));
        let next = self.ask_object((kept, Type::Optional(id)), "next", span);
        let item = self.ask_object((kept, Type::Optional(id)), "item", span);
        self.put_back_type(span, written);
        let shown = self.show(ty);
        if next.as_ref().is_some_and(|next| next.ty != Type::Bool) {
            self.error(span, format!("`next` of `{shown}` has to give a `bool`"));
        }
        let gives_none = item.as_ref().is_some_and(|item| item.ty == Type::Void);
        if gives_none {
            self.error(span, format!("`item` of `{shown}` gives no value"));
        }
        let item = item.filter(|_| !gives_none);
        let is_new = !self.is_declared(&name.text);
        let variable = self.declare(name, LocalKind::Loop, item.as_ref().map(|item| item.ty));
        let body = body(self);
        if is_new {
            self.leave(name.text.as_str());
        }
        let set = |local, value| hir::Stmt::Store {
            local,
            path: Vec::new(),
            value,
        };
        let mut rounds = vec![set(variable?, item?)];
        rounds.extend(body);
        let expr = |kind| hir::Expr {
            kind,
            ty: Type::Optional(id),
            span,
        };
        Some(hir::Stmt::Block(vec![
            set(kept, expr(object.kind)),
            hir::Stmt::Loop {
                condition: Some(next.filter(|next| next.ty == Type::Bool)?),
                body: rounds,
                step: Vec::new(),
            },
            set(kept, expr(hir::ExprKind::Null)),
        ]))
    }

    /// Calls a method without arguments of an object in a variable that has no name.
    fn ask_object(
        &mut self,
        local: (LocalId, Type),
        method: &str,
        span: Span,
    ) -> Option<hir::Expr> {
        const OBJECT: &str = "(object)";
        let binding = Binding {
            kind: LocalKind::Loop,
            local: Some(local),
            defined: None,
        };
        let outer = self.scope.insert(OBJECT, binding);
        let base = ast::Expr {
            kind: ast::ExprKind::Name(OBJECT.to_string()),
            span,
        };
        let callee = ast::Name {
            text: method.to_string(),
            span,
        };
        let called = self.method(&base, &callee, &[], span, None);
        self.scope.remove(OBJECT);
        if let Some(outer) = outer {
            self.scope.insert(OBJECT, outer);
        }
        let (kind, ty) = called?;
        Some(hir::Expr { kind, ty, span })
    }

    /// Checks a call of a method that the program declares. The outer `None` means that
    /// there is none for this value, whose errors are then not reported yet.
    pub(super) fn own_method(
        &mut self,
        base: &ast::Expr,
        name: &ast::Name,
        types: &[ast::TypeRef],
        args: &[ast::Arg],
        span: Span,
        wanted: Option<Type>,
    ) -> Option<Option<(hir::ExprKind, Type)>> {
        let text = name.text.as_str();
        let is_super = matches!(&base.kind, ast::ExprKind::Name(name) if name == SUPER)
            && !self.scope.contains_key(SUPER);
        let has_method = self.methods.values().any(|found| found.contains_key(text));
        if !is_super && !has_method && self.python.is_none() {
            return None;
        }
        let (errors, locals) = (self.diagnostics.len(), self.locals.len());
        let value = if is_super {
            self.super_value(base.span)
        } else {
            self.expr(base, None)
        };
        if !has_method && !is_super && value.is_none() && parts(base).is_some() {
            // The type of the variable may come from this call.
            self.diagnostics.truncate(errors);
            self.locals.truncate(locals);
            return None;
        }
        let Some(mut value) = value else {
            self.unused_arguments(args);
            return Some(None);
        };
        value = self.not_null(value);
        if self.is_python(value.ty) {
            let called = self.python_method(value, name, args, span);
            return Some(called.map(|called| (called.kind, called.ty)));
        }
        let pointee = self.pointed_struct(value.ty);
        let owner = pointee.unwrap_or(value.ty);
        let receiver = ast::Expr {
            kind: ast::ExprKind::Name(RECEIVER.to_string()),
            span: base.span,
        };
        let waiting = self.receivers.len();
        let Some(item) = self.method_of(owner, text) else {
            if is_super && text == INIT {
                let shown = self.show(owner);
                self.diagnostics.push(
                    Diagnostic::error(name.span, format!("`{shown}` has no `init` to call"))
                        .with_help("give its fields a value here, as in `self.name = ...`"),
                );
                self.unused_arguments(args);
                return Some(None);
            }
            if parts(base).is_some() && !is_super {
                // It may be a list that changes, for which the variable matters.
                self.diagnostics.truncate(errors);
                self.locals.truncate(locals);
                return None;
            }
            if !types.is_empty() {
                let shown = self.show(owner);
                self.error(name.span, format!("`{shown}` has no `{text}`"));
                self.unused_arguments(args);
                return Some(None);
            }
            self.receivers.push(value);
            let called = self.known_method(&receiver, name, args, span, wanted);
            self.receivers.truncate(waiting);
            return Some(called);
        };
        self.means(name.span, Meaning::Item(item));
        let function = self.function_of(item);
        if !function.takes_self() {
            let error = self.member_of_type(owner, text);
            self.diagnostics.extend(error.map(|error| Diagnostic {
                span: name.span,
                ..error
            }));
            self.unused_arguments(args);
            return Some(None);
        }
        if !self.can_use_item(item) {
            let shown = self.show(owner);
            let hidden = hidden_as(function.access);
            self.error(
                name.span,
                format!("method `{text}` of `{shown}` is {hidden}"),
            );
            self.unused_arguments(args);
            return Some(None);
        }
        if text == INIT && matches!(owner, Type::Class(_)) {
            let error = if !is_super {
                let shown = self.show(owner);
                Diagnostic::error(name.span, "`init` cannot be called on an object")
                    .with_help(format!("it runs when one is created, as in `{shown}(...)`"))
            } else if self.function != INIT {
                Diagnostic::error(name.span, "only an `init` can call `super.init(...)`")
            } else {
                Diagnostic::error(name.span, "")
            };
            if !error.message.is_empty() {
                self.diagnostics.push(error);
                self.unused_arguments(args);
                return Some(None);
            }
        }
        if is_super && function.is_abstract {
            let shown = self.show(owner);
            let message = format!("`{text}` of `{shown}` is abstract, so it has nothing to run");
            self.error(name.span, message);
            self.unused_arguments(args);
            return Some(None);
        }
        if text == DROP && matches!(owner, Type::Class(_)) {
            self.diagnostics.push(
                Diagnostic::error(name.span, "`drop` cannot be called")
                    .with_help("it runs by itself, once nothing leads to the object"),
            );
            self.unused_arguments(args);
            return Some(None);
        }
        if let Some(ty) = pointee {
            self.uses_pointee(value.ty, span);
            let Some(seen) = self.through(value) else {
                self.unused_arguments(args);
                return Some(None);
            };
            value = seen;
            value = hir::Expr {
                span: value.span,
                kind: hir::ExprKind::Deref(Box::new(value)),
                ty,
            };
        }
        if !self.fits_method(function, text, args, span) {
            return Some(None);
        }
        let mut all = vec![ast::Arg {
            name: None,
            value: receiver,
        }];
        all.extend_from_slice(args);
        self.receivers.push(value);
        let given = self.types_for_method(owner, item, name, types);
        let mut called = match (given, item) {
            (Ok(None), _) => self.call_item(item, text, &all, span, wanted),
            (Ok(given), Item::Generic(id)) => {
                self.call_generic(id, text, given, &all, span, wanted)
            }
            _ => {
                self.unused_arguments(args);
                None
            }
        };
        if let (Some((hir::ExprKind::Call(id, _), _)), false) = (&mut called, is_super) {
            // The object can be of a class that has its own.
            if let Some(chooser) = self.chooser_of(owner, item, *id) {
                *id = chooser;
            }
        }
        self.receivers.truncate(waiting);
        Some(called)
    }
}
