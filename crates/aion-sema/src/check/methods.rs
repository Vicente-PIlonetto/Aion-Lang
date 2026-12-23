//! The methods of structs and enums: functions declared inside them, whose first parameter
//! is `self`.

use super::classes::DROP;
use super::items::Item;
use super::lists::parts;
use super::{Checker, Type};
use crate::hir;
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
        let methods = self.methods.get(&self.owner_of(ty)?);
        let own = methods.and_then(|methods| methods.get(name).copied());
        own.or_else(|| self.method_of(self.base_of(ty)?, name))
    }

    /// Checks a call of a method that the program declares. The outer `None` means that
    /// there is none for this value, whose errors are then not reported yet.
    pub(super) fn own_method(
        &mut self,
        base: &ast::Expr,
        name: &ast::Name,
        args: &[ast::Arg],
        span: Span,
        wanted: Option<Type>,
    ) -> Option<Option<(hir::ExprKind, Type)>> {
        let text = name.text.as_str();
        let is_super = matches!(&base.kind, ast::ExprKind::Name(name) if name == SUPER)
            && !self.scope.contains_key(SUPER);
        if !is_super && !self.methods.values().any(|found| found.contains_key(text)) {
            return None;
        }
        let (errors, locals) = (self.diagnostics.len(), self.locals.len());
        let value = if is_super {
            self.super_value(base.span)
        } else {
            self.expr(base, None)
        };
        let Some(mut value) = value else {
            self.unused_arguments(args);
            return Some(None);
        };
        value = self.not_null(value);
        let pointee = self.pointed_struct(value.ty);
        let owner = pointee.unwrap_or(value.ty);
        let receiver = ast::Expr {
            kind: ast::ExprKind::Name(RECEIVER.to_string()),
            span: base.span,
        };
        let waiting = self.receivers.len();
        let Some(item) = self.method_of(owner, text) else {
            if parts(base).is_some() && !is_super {
                // It may be a list that changes, for which the variable matters.
                self.diagnostics.truncate(errors);
                self.locals.truncate(locals);
                return None;
            }
            self.receivers.push(value);
            let called = self.known_method(&receiver, name, args, span, wanted);
            self.receivers.truncate(waiting);
            return Some(called);
        };
        if !self.is_public(item) && self.module_of(item) != self.module {
            let shown = self.show(owner);
            self.error(
                name.span,
                format!("method `{text}` of `{shown}` is not public"),
            );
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
            self.needs_unsafe(span, "using what a pointer points to");
            value = hir::Expr {
                span: value.span,
                kind: hir::ExprKind::Deref(Box::new(value)),
                ty,
            };
        }
        let function = match item {
            Item::Function(id) => self.bodies[id.0].function,
            Item::Generic(id) => self.generics[id.0].body.function,
            _ => unreachable!("methods are functions"),
        };
        // `self` is not one of the arguments that messages count.
        let most = function.params.len() - 1;
        let needed = function.params[1..].iter();
        let needed = needed.filter(|param| param.default.is_none()).count();
        if args.len() < needed || args.len() > most {
            self.unused_arguments(args);
            if needed == most {
                self.expect_args(text, most, args.len(), span);
            } else {
                let given = args.len();
                let verb = if given == 1 { "was" } else { "were" };
                let message = format!(
                    "`{text}` takes {needed} to {most} arguments, but {given} {verb} given"
                );
                self.error(span, message);
            }
            return Some(None);
        }
        let mut all = vec![ast::Arg {
            name: None,
            value: receiver,
        }];
        all.extend_from_slice(args);
        self.receivers.push(value);
        let mut called = self.call_item(item, text, &all, span, wanted);
        if let (Some((hir::ExprKind::Call(id, _), _)), false) = (&mut called, is_super) {
            // The object can be of a class that has its own.
            if let Some(chooser) = self.replaced.get(id) {
                *id = *chooser;
            }
        }
        self.receivers.truncate(waiting);
        Some(called)
    }
}
