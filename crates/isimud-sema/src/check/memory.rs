//! The functions of `std.memory`, which work with values of any type a pointer can
//! lead to.

use super::Checker;
use super::items::Item;
use super::uses::Meaning;
use crate::hir::{self, Held, Memory, Type};
use isimud_ast as ast;
use isimud_diagnostics::{Diagnostic, Span};

impl<'a> Checker<'a> {
    /// What a call that gives a type is of.
    pub(super) fn takes_type(&mut self, path: &[ast::Name], callee: &ast::Name) -> Option<Item> {
        match path {
            [] => {
                let item = self.item_named(&callee.text);
                if let Some(item) = item {
                    self.means(callee.span, Meaning::Item(item));
                }
                item
            }
            [module] if !self.scope.contains_key(module.text.as_str()) => {
                let target = self.module_named(&module.text)?;
                self.means(module.span, Meaning::Module(target));
                self.item_of(target, callee)
            }
            _ => None,
        }
    }

    pub(super) fn call_memory(
        &mut self,
        module: usize,
        position: usize,
        given: Option<&ast::TypeRef>,
        args: &[ast::Arg],
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        let modules: &'a [super::Module] = self.modules;
        let function = &modules[module].program.functions[position];
        let name = function.name.text.as_str();
        let action = match name {
            "alloc" => Memory::Alloc,
            "try_alloc" => Memory::TryAlloc,
            "free" => Memory::Free,
            "resize" => Memory::Resize,
            "copy" => Memory::Copy,
            "size_of" => Memory::SizeOf,
            "read_volatile" => Memory::ReadVolatile,
            "write_volatile" => Memory::WriteVolatile,
            "own" => Memory::Own,
            "new" => Memory::New,
            "take" => Memory::TakeOut,
            "release" => Memory::Release,
            "adopt" => Memory::Adopt,
            _ => unreachable!("`{name}` is not in `std.memory`"),
        };
        let mut known = None;
        if let Some(written) = given {
            let ty = self.value_type(written)?;
            self.check_pointee(ty, written.name.span)?;
            known = Some(ty);
        }
        if args.len() != function.params.len() || args.iter().any(|arg| arg.name.is_some()) {
            let wanted = vec![None; function.params.len()];
            let checked = self.arguments(args, &wanted);
            self.expect_args(name, function.params.len(), checked.len(), span)?;
            return None;
        }
        if action == Memory::New {
            return self.new_owner(known, &args[0].value);
        }
        if action == Memory::TakeOut {
            return self.take_out(&args[0].value, span);
        }
        let mut owner = None;
        if matches!(action, Memory::Free | Memory::Resize | Memory::Release) {
            let wanted = known.map(|ty| self.pointer_to(ty));
            let first = self.expr(&args[0].value, wanted)?;
            if let Type::Owner(held) = first.ty {
                return self.with_owner(action, name, held, first, args, span);
            }
            if action == Memory::Release {
                let shown = self.show(first.ty);
                self.error(
                    first.span,
                    format!("`release` takes an owner, found `{shown}`"),
                );
                return None;
            }
            owner = Some(first);
        }
        if function.is_unsafe {
            self.needs_unsafe(span, &format!("calling `{name}`"));
        }

        let type_name = function.types[0].text.as_str();
        let mut values = Vec::new();
        for (arg, param) in args.iter().zip(&function.params) {
            let written = param.ty.as_ref()?;
            let takes_pointer = written.name.text == type_name;
            let wanted = match known {
                None if takes_pointer => None,
                _ => self.type_with(type_name, known, written),
            };
            let value = match owner.take() {
                Some(first) => Some(first),
                None => self.expr(&arg.value, wanted),
            };
            if let (None, Some(value)) = (wanted, &value) {
                let Type::Pointer(id) = value.ty else {
                    let shown = self.show(value.ty);
                    self.error(value.span, format!("expected a pointer, found `{shown}`"));
                    return None;
                };
                known = Some(self.pointers[id.0]);
            }
            values.push(match wanted {
                Some(_) => self.expect(value, wanted),
                None => value,
            });
        }
        let values = values.into_iter().collect::<Option<Vec<_>>>()?;
        let Some(ty) = known else {
            let help = format!("write it, as in `{name}::<u8>(...)`");
            self.diagnostics.push(
                Diagnostic::error(span, format!("nothing tells the type for `{name}`"))
                    .with_help(help),
            );
            return None;
        };
        let is_volatile = matches!(action, Memory::ReadVolatile | Memory::WriteVolatile);
        if is_volatile
            && !matches!(
                ty,
                Type::Int(_) | Type::Float(_) | Type::Bool | Type::Pointer(_)
            )
        {
            let shown = self.show(ty);
            self.diagnostics.push(
                Diagnostic::error(span, format!("`{name}` cannot access a `{shown}` at once"))
                    .with_help("use it for each number in it"),
            );
            return None;
        }
        let result = self.type_with(type_name, known, function.result.as_ref()?)?;
        Some((hir::ExprKind::Memory(action, ty, values), result))
    }

    /// Checks `memory.new(value)`.
    fn new_owner(
        &mut self,
        known: Option<Type>,
        value: &ast::Expr,
    ) -> Option<(hir::ExprKind, Type)> {
        let given = self.expr(value, known);
        let given = match known {
            Some(_) => self.expect(given, known)?,
            None => self.storable(given)?,
        };
        let ty = given.ty;
        self.check_pointee(ty, value.span)?;
        let like = self.pointer_to(ty);
        let owner = self.held_type(ast::Holding::Own, like);
        Some((hir::ExprKind::Memory(Memory::New, ty, vec![given]), owner))
    }

    /// Checks `memory.take(node.next)`.
    fn take_out(&mut self, value: &ast::Expr, span: Span) -> Option<(hir::ExprKind, Type)> {
        let Some((variable, steps)) = super::lists::parts(value) else {
            self.diagnostics.push(
                Diagnostic::error(value.span, "`take` needs a variable or a part of one")
                    .with_help("other values are moved without it"),
            );
            return None;
        };
        let place = self.place(&variable, steps)?;
        self.has_address(&place, span)?;
        let ty = place.ty();
        if !matches!(ty, Type::Owner(_)) {
            let shown = self.show(ty);
            self.error(
                value.span,
                format!("`take` moves an owner, found `{shown}`"),
            );
            return None;
        }
        let address = hir::Expr {
            kind: hir::ExprKind::Address(place.local, place.path()),
            ty: self.pointer_to(ty),
            span: value.span,
        };
        Some((
            hir::ExprKind::Memory(Memory::TakeOut, ty, vec![address]),
            ty,
        ))
    }

    /// Checks `free`, `resize` and `release` with an owner, which they take.
    fn with_owner(
        &mut self,
        action: Memory,
        name: &str,
        held: Held,
        owner: hir::Expr,
        args: &[ast::Arg],
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        let ty = owner.ty;
        let inner = match held {
            Held::One(id) => self.pointers[id.0],
            Held::Many(id) => self.views[id.0],
        };
        let mut values = vec![self.moved(owner)];
        let (action, result) = match (action, held) {
            (Memory::Free, _) => (Memory::FreeOwner, Type::Void),
            (Memory::Release, _) => {
                self.needs_unsafe(span, &format!("calling `{name}`"));
                (Memory::Release, self.pointer_to(inner))
            }
            (_, Held::Many(_)) => {
                let count = self.expr(&args[1].value, Some(Type::INT));
                values.push(self.expect(count, Some(Type::INT))?);
                (Memory::ResizeOwner, ty)
            }
            (_, Held::One(_)) => {
                let shown = self.show(ty);
                self.error(
                    values[0].span,
                    format!("`{shown}` has a single value, so it has no other size"),
                );
                return None;
            }
        };
        Some((hir::ExprKind::Memory(action, inner, values), result))
    }

    fn type_with(
        &mut self,
        name: &'a str,
        given: Option<Type>,
        written: &ast::TypeRef,
    ) -> Option<Type> {
        let names = given.map(|ty| (name, Some(ty))).into_iter().collect();
        let outside = std::mem::replace(&mut self.type_arguments, names);
        let ty = self.resolve_type(written);
        self.type_arguments = outside;
        ty
    }
}
