//! Variables outside functions. Those of low-level files have values known while compiling,
//! and functions reach one through a hidden variable that holds its address. For the others,
//! see `shared`.

use super::{Binding, Checker, GlobalInfo, LocalKind};
use crate::hir::{self, ExprKind, Local, LocalId, Type};
use isimud_ast as ast;
use isimud_diagnostics::{Diagnostic, Span};

impl<'a> Checker<'a> {
    /// Declares the variables outside functions and checks their values.
    pub(super) fn check_globals(&mut self) -> Vec<hir::Global> {
        self.for_each_module(|checker, module| {
            for statement in &module.program.variables {
                checker.declare_global(statement);
            }
        });
        let mut found = Vec::new();
        let mut index = 0;
        self.for_each_module(|checker, module| {
            checker.scope.clear();
            checker.declared.clear();
            checker.locals.clear();
            checker.function = "";
            // Nothing runs here that could go wrong.
            checker.in_unsafe = true;
            for statement in &module.program.variables {
                let ast::Stmt::Let { value, .. } = statement else {
                    unreachable!("the parser only puts declarations here");
                };
                let ty = checker.globals[index].ty;
                let info = &checker.globals[index];
                let (name, is_mutable) = (info.name.text.clone(), info.is_mutable);
                index += 1;
                let value = checker.expr(value, ty);
                let Some(value) = ty.and_then(|ty| checker.expect(value, Some(ty))) else {
                    continue;
                };
                if checker.is_known(&value) {
                    found.push(hir::Global {
                        module: checker.module,
                        name,
                        is_mutable,
                        ty: value.ty,
                        value: Some(value),
                    });
                }
            }
        });
        found
    }

    fn declare_global(&mut self, statement: &'a ast::Stmt) {
        let ast::Stmt::Let {
            name, mutable, ty, ..
        } = statement
        else {
            unreachable!("the parser only puts declarations here");
        };
        let found = match ty {
            Some(written) => self.value_type(written).filter(|ty| {
                if self.owns(*ty) {
                    self.cannot_hold(&name.text, written.name.span);
                    return false;
                }
                let is_plain = self.check_pointee(*ty, written.name.span);
                is_plain.is_some()
            }),
            None => {
                self.diagnostics.push(
                    Diagnostic::error(name.span, "variables need a type in low-level files")
                        .with_help(format!("write it, as in `{}: i32`", name.text)),
                );
                None
            }
        };
        if self.basic_type(&name.text).is_some() {
            self.type_name_reused(name);
        } else {
            let mut others = self.globals.iter();
            let is_known = others.any(|g| g.module == self.module && g.name.text == name.text)
                || self.item_named(&name.text).is_some();
            if is_known {
                self.error(name.span, format!("`{}` is already defined", name.text));
            }
        }
        self.globals.push(GlobalInfo {
            module: self.module,
            name,
            is_mutable: *mutable,
            ty: found,
        });
    }

    /// Whether a value is known while compiling. Reports it if not.
    fn is_known(&mut self, value: &hir::Expr) -> bool {
        let is_leaf = match &value.kind {
            ExprKind::Int(_)
            | ExprKind::Float(_)
            | ExprKind::Decimal(..)
            | ExprKind::Bool(_)
            | ExprKind::Null
            | ExprKind::Bytes(_)
            | ExprKind::FunctionAddress(_) => return true,
            ExprKind::Convert(inner) => {
                matches!(value.ty, Type::Pointer(_) | Type::Function(_))
                    && !matches!(inner.ty, Type::View(_))
            }
            ExprKind::Array(_) | ExprKind::Repeat(_) | ExprKind::Struct(_) => true,
            _ => false,
        };
        if !is_leaf {
            let message = "the first value of a variable outside functions must be known";
            self.diagnostics
                .push(Diagnostic::error(value.span, message).with_help(
                    "use literals, and arrays and structs of them, and change it later",
                ));
            return false;
        }
        let children = value.children();
        children.into_iter().all(|child| self.is_known(child))
    }

    /// Lets the function being checked use the variables of its file.
    pub(super) fn add_globals(&mut self) {
        for index in 0..self.globals.len() {
            let global = &self.globals[index];
            if global.module != self.module {
                continue;
            }
            let (name, is_mutable, ty) = (global.name, global.is_mutable, global.ty);
            if self.scope.contains_key(name.text.as_str()) {
                let function = self.function;
                let message = format!("`{}` is also a parameter of `{function}`", name.text);
                self.error(name.span, message);
                continue;
            }
            let local = ty.map(|ty| {
                let ty = self.pointer_to(ty);
                self.locals.push(Local {
                    name: name.text.clone(),
                    ty,
                    global: Some(index),
                });
                (LocalId(self.locals.len() - 1), ty)
            });
            let kind = LocalKind::Global { is_mutable };
            let binding = Binding {
                kind,
                local,
                defined: Some(name.span),
            };
            self.scope.insert(&name.text, binding);
        }
    }

    /// What the pointer to a variable outside functions leads to.
    pub(super) fn innermost_pointee(&self, ty: Type) -> Type {
        match ty {
            Type::Pointer(id) => self.pointers[id.0],
            _ => ty,
        }
    }

    /// Whether a value has a view in it, through which even a `let` leads to shared values that
    /// can change.
    pub(super) fn has_view(&self, ty: Type) -> bool {
        match ty {
            Type::View(_) => true,
            Type::Array(id) => self.has_view(self.arrays[id.0].0),
            Type::Struct(id) => {
                let mut fields = self.structs[id.0].fields.iter();
                fields.any(|field| field.ty.is_some_and(|ty| self.has_view(ty)))
            }
            _ => false,
        }
    }

    pub(super) fn needs_unsafe_for_global(&mut self, name: &str, span: Span) {
        self.needs_unsafe(span, &format!("using `{name}`, which all functions share,"));
    }

    pub(super) fn read_global(
        &mut self,
        name: &str,
        local: LocalId,
        pointer: Type,
        is_mutable: bool,
        span: Span,
    ) -> Option<hir::Expr> {
        if is_mutable || self.has_view(self.innermost_pointee(pointer)) {
            self.needs_unsafe_for_global(name, span);
        }
        let address = hir::Expr {
            kind: ExprKind::Local(local),
            ty: pointer,
            span,
        };
        Some(hir::Expr {
            kind: ExprKind::Deref(Box::new(address)),
            ty: self.innermost_pointee(pointer),
            span,
        })
    }
}
