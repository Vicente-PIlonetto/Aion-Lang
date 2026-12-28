//! Functions of other languages, those that other languages can call, and pointers to them.
//! Both are called as C calls functions. Only low-level files can declare them.

use super::items::Item;
use super::structs::StepRef;
use super::{Checker, InC, LocalKind, MAIN};
use crate::hir::{self, CallableId, FunctionId, Type};
use isimud_ast as ast;
use isimud_diagnostics::{Diagnostic, Span};

/// The names that C knows in `isimud_rt.c`.
const RUNTIME: &str = "isimud_rt_";
/// What a program without an operating system can define to handle panics.
const ON_PANIC: &str = "isimud_panic";

impl<'a> Checker<'a> {
    pub(super) fn callable_of(&mut self, params: Vec<Type>, result: Type) -> CallableId {
        let wanted = (params, result);
        let known = self.callables.iter().position(|known| *known == wanted);
        CallableId(known.unwrap_or_else(|| {
            self.callables.push(wanted);
            self.callables.len() - 1
        }))
    }

    /// Resolves `fn T(A, B)`.
    pub(super) fn function_type(&mut self, ty: &ast::TypeRef) -> Option<Type> {
        if !self.is_low() {
            return self.closure_type(ty);
        }
        let mut params = Vec::new();
        for param in &ty.params {
            let found = self.value_type(param);
            params.push(found.filter(|found| self.crosses(*found, param.name.span)));
        }
        let result = match &ty.element {
            None => Type::Void,
            Some(written) => {
                let found = self.resolve_type(written)?;
                if found != Type::Void && !self.crosses(found, written.name.span) {
                    return None;
                }
                found
            }
        };
        let params = params.into_iter().collect::<Option<Vec<_>>>()?;
        Some(Type::Function(self.callable_of(params, result)))
    }

    /// Whether C has the same type. Reports it if not.
    fn crosses(&mut self, ty: Type, span: Span) -> bool {
        let is_known = match ty {
            Type::Int(int) => int.bits <= 64,
            Type::Float(_) | Type::Bool | Type::Pointer(_) | Type::Function(_) => true,
            _ => false,
        };
        if !is_known {
            let shown = self.show(ty);
            self.diagnostics.push(
                Diagnostic::error(span, format!("`{shown}` cannot go to or come from C"))
                    .with_help(match ty {
                        Type::View(_) => "pass a pointer, as in `view as *u8`, and the length",
                        Type::Struct(_) | Type::Array(_) => "pass a pointer to it",
                        Type::Char => "pass its number, as in `c as u32`",
                        Type::String => "pass a pointer to its bytes, which must end with a zero",
                        _ => "numbers of up to 64 bits, `bool` and pointers can",
                    }),
            );
        }
        is_known
    }

    /// Checks what a function that C calls or defines cannot have.
    pub(super) fn check_linkage(
        &mut self,
        function: &'a ast::Function,
        params: &[Option<Type>],
        result: Option<Type>,
    ) {
        if function.linkage == ast::Linkage::Isimud {
            return;
        }
        for (param, ty) in function.params.iter().zip(params) {
            if let (Some(written), Some(ty)) = (&param.ty, ty) {
                self.crosses(*ty, written.name.span);
            }
        }
        if let (Some(written), Some(ty)) = (&function.result, result) {
            if ty != Type::Void {
                self.crosses(ty, written.name.span);
            }
        }
        if let Some(section) = &function.section {
            let is_name = |c: char| c.is_ascii_alphanumeric() || "._-$,".contains(c);
            if section.name.is_empty() || !section.name.chars().all(is_name) {
                let message = format!("`{}` is not the name of a section", section.name);
                self.error(section.span, message);
            }
        }
        let name = &function.name;
        let is_handler = params
            == [
                Some(self.pointer_to(Type::unsigned(8))),
                Some(Type::signed(64)),
            ]
            && result == Some(Type::Void);
        if name.text == ON_PANIC && !is_handler {
            self.diagnostics.push(
                Diagnostic::error(name.span, "this name is for what handles panics").with_help(
                    "declare it as `public extern \"C\" fn isimud_panic(message: *u8, length: i64)`",
                ),
            );
        }
        if function.throws {
            self.diagnostics.push(
                Diagnostic::error(name.span, "an error cannot go through C").with_help(
                    "remove `throws`, handle the error inside and return a number instead",
                ),
            );
        }
        let is_named = function.linkage != ast::Linkage::C || function.is_public;
        if !is_named {
            return;
        }
        if name.text == MAIN || name.text.starts_with(RUNTIME) {
            let message = format!("C already has a `{}` in every program", name.text);
            self.error(name.span, message);
        }
        let new = InC {
            linkage: function.linkage,
            params: params.to_vec(),
            result,
        };
        let Some(known) = self.in_c.get(name.text.as_str()) else {
            self.in_c.insert(&name.text, new);
            return;
        };
        let both_define = known.linkage == ast::Linkage::C && new.linkage == ast::Linkage::C;
        let is_variadic =
            |function: &InC| function.linkage == ast::Linkage::Foreign { is_variadic: true };
        let agree = known.params == new.params
            && known.result == new.result
            && is_variadic(known) == is_variadic(&new);
        let message = if both_define {
            format!("two files define a function `{}` for C", name.text)
        } else if agree {
            // A later definition must find this one, not only what was declared before.
            if new.linkage == ast::Linkage::C {
                self.in_c.insert(&name.text, new);
            }
            return;
        } else {
            format!("`{}` of C has other types in another file", name.text)
        };
        self.diagnostics.push(
            Diagnostic::error(name.span, message)
                .with_help("all files of a program share the names of C"),
        );
    }

    /// Checks the arguments of a function such as `printf`.
    pub(super) fn variadic_arguments(
        &mut self,
        name: &str,
        args: &[ast::Arg],
        params: &[Option<Type>],
        span: Span,
    ) -> Option<Vec<hir::Expr>> {
        let checked = self.arguments(args, params);
        if args.len() < params.len() {
            let message = format!(
                "`{name}` takes {} arguments or more, but {} were given",
                params.len(),
                args.len()
            );
            self.error(span, message);
            return None;
        }
        let mut values = Vec::new();
        for (index, value) in checked.into_iter().enumerate() {
            let value = match params.get(index) {
                Some(ty) => self.expect(value, *ty),
                None => value.filter(|value| self.crosses(value.ty, value.span)),
            };
            values.push(value);
        }
        values.into_iter().collect()
    }

    /// The function that `&name` or `&module.name` is about.
    pub(super) fn function_at(&self, name: &ast::Name, steps: &[StepRef]) -> Option<FunctionId> {
        if self.scope.contains_key(name.text.as_str()) {
            return None;
        }
        let item = match steps {
            [] => self.item_named(&name.text),
            [StepRef::Field(function)] => {
                let module = self.module_named(&name.text)?;
                let item = self.names[module].items.get(function.text.as_str());
                item.copied().filter(|item| self.is_public(*item))
            }
            _ => None,
        };
        match item? {
            Item::Function(id) => Some(id),
            _ => None,
        }
    }

    /// Checks `&function`.
    pub(super) fn function_address(
        &mut self,
        id: FunctionId,
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        let function = self.bodies[id.0].function;
        let help = match function.linkage {
            ast::Linkage::Isimud => "write `extern \"C\"` before its `fn`",
            ast::Linkage::Foreign { is_variadic: true } => "it takes any number of values",
            _ => {
                let signature = self.signatures[id.0].clone();
                let params = signature.params.into_iter().collect::<Option<Vec<_>>>()?;
                let ty = self.callable_of(params, signature.result?);
                return Some((hir::ExprKind::FunctionAddress(id), Type::Function(ty)));
            }
        };
        let message = format!("`{}` has no address that C can call", function.name.text);
        self.diagnostics
            .push(Diagnostic::error(span, message).with_help(help));
        None
    }

    /// A variable that is a pointer to a function, in a call such as `compare(1, 2)`.
    pub(super) fn callable_variable(&mut self, name: &ast::Name) -> Option<hir::Expr> {
        let binding = self.scope.get(name.text.as_str())?;
        let (_, mut ty) = binding.local?;
        if matches!(binding.kind, LocalKind::Global { .. }) {
            ty = self.innermost_pointee(ty);
        }
        if !matches!(ty, Type::Function(_) | Type::Closure(_)) {
            return None;
        }
        self.expr(
            &ast::Expr {
                kind: ast::ExprKind::Name(name.text.clone()),
                span: name.span,
            },
            None,
        )
    }

    /// The same for a field, as in `table.compare(1, 2)`. Reports nothing.
    pub(super) fn callable_field(
        &mut self,
        base: &ast::Expr,
        name: &ast::Name,
    ) -> Option<hir::Expr> {
        let errors = self.diagnostics.len();
        let span = base.span.to(name.span);
        let field = self.field(base, name, span, None);
        if let Some((kind, ty @ (Type::Function(_) | Type::Closure(_)))) = field {
            return Some(hir::Expr { kind, ty, span });
        }
        self.diagnostics.truncate(errors);
        None
    }

    pub(super) fn call_pointer(
        &mut self,
        function: hir::Expr,
        args: &[ast::Arg],
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        if let Type::Closure(id) = function.ty {
            return self.call_closure(id, function, args, span);
        }
        let Type::Function(id) = function.ty else {
            unreachable!("the caller checks it");
        };
        self.needs_unsafe(span, "calling through a pointer");
        let (params, result) = self.callables[id.0].clone();
        let params: Vec<_> = params.into_iter().map(Some).collect();
        let args = self.typed_arguments("this function", args, &params, span)?;
        let kind = hir::ExprKind::CallPointer(Box::new(function), args);
        Some((kind, result))
    }
}
