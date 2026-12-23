//! The functions of `std.memory`, which work with values of any type a pointer can
//! lead to.

use super::Checker;
use super::items::Item;
use super::uses::Meaning;
use crate::hir::{self, Memory, Type};
use aion_ast as ast;
use aion_diagnostics::{Diagnostic, Span};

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
            _ => unreachable!("`{name}` is not in `std.memory`"),
        };
        if function.is_unsafe {
            self.needs_unsafe(span, &format!("calling `{name}`"));
        }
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

        let type_name = function.types[0].text.as_str();
        let mut values = Vec::new();
        for (arg, param) in args.iter().zip(&function.params) {
            let written = param.ty.as_ref()?;
            let takes_pointer = written.name.text == type_name;
            let wanted = match known {
                None if takes_pointer => None,
                _ => self.type_with(type_name, known, written),
            };
            let value = self.expr(&arg.value, wanted);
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
