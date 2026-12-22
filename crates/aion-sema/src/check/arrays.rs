//! Arrays, which hold their elements themselves, and views of elements that are elsewhere.
//! Only low-level files can write their types.

use super::{Checker, lists};
use crate::hir::{self, ArrayId, Index, Type, ViewId};
use aion_ast as ast;
use aion_diagnostics::{Diagnostic, Span};

/// How many bytes an array can take, as it is kept in the stack.
pub(super) const MAX_ARRAY: u64 = 1 << 18;

impl Checker<'_> {
    pub(super) fn array_of(&mut self, element: Type, length: u64) -> Type {
        // Its values are written and compared like those of a list.
        self.list_of(element);
        let wanted = (element, length);
        let known = self.arrays.iter().position(|known| *known == wanted);
        Type::Array(ArrayId(known.unwrap_or_else(|| {
            self.arrays.push(wanted);
            self.arrays.len() - 1
        })))
    }

    pub(super) fn view_of(&mut self, element: Type) -> Type {
        self.list_of(element);
        let known = self.views.iter().position(|known| *known == element);
        Type::View(ViewId(known.unwrap_or_else(|| {
            self.views.push(element);
            self.views.len() - 1
        })))
    }

    /// The type of the elements of a list, an array or a view.
    pub(super) fn elements_of(&self, ty: Type) -> Option<Type> {
        match ty {
            Type::List(id) => Some(self.lists[id.0]),
            Type::Array(id) => Some(self.arrays[id.0].0),
            Type::View(id) => Some(self.views[id.0]),
            _ => None,
        }
    }

    /// The type inside any number of arrays.
    pub(super) fn repeated(&self, mut ty: Type) -> Type {
        while let Type::Array(id) = ty {
            ty = self.arrays[id.0].0;
        }
        ty
    }

    /// At most how many bytes a plain value takes.
    pub(super) fn bytes_of(&self, ty: Type) -> u64 {
        match ty {
            Type::Array(id) => {
                let (element, length) = self.arrays[id.0];
                self.bytes_of(element).saturating_mul(length)
            }
            Type::Struct(id) => {
                let fields = self.structs[id.0].fields.iter();
                let sizes = fields.filter_map(|field| field.ty.map(|ty| self.bytes_of(ty)));
                sizes.fold(0, u64::saturating_add)
            }
            Type::Int(int) => u64::from(int.bits / 8),
            Type::Bool => 1,
            Type::View(_) => 16,
            _ => 8,
        }
    }

    /// Checks `[1, 2]` where an array goes.
    pub(super) fn array(
        &mut self,
        elements: &[ast::Expr],
        id: ArrayId,
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        let (element, length) = self.arrays[id.0];
        let mut values = Vec::new();
        for value in elements {
            let value = self.expr(value, Some(element));
            values.push(self.expect(value, Some(element)));
        }
        if elements.len() as u64 != length {
            let shown = self.show(Type::Array(id));
            let given = elements.len();
            self.diagnostics.push(
                Diagnostic::error(
                    span,
                    format!("`{shown}` has {length} elements, not {given}"),
                )
                .with_help("`[0; 64]` repeats a value"),
            );
            return None;
        }
        let values = values.into_iter().collect::<Option<Vec<_>>>()?;
        Some((hir::ExprKind::Array(values), Type::Array(id)))
    }

    /// Checks `[0; 64]`.
    pub(super) fn repeat(
        &mut self,
        value: &ast::Expr,
        length: u64,
        wanted: Option<Type>,
    ) -> Option<(hir::ExprKind, Type)> {
        let element = match wanted {
            Some(Type::Array(id)) => Some(self.arrays[id.0].0),
            _ => None,
        };
        let span = value.span;
        let value = self.expr(value, element);
        let value = match element {
            Some(_) => self.expect(value, element)?,
            None => self.storable(value)?,
        };
        let ty = self.array_of(value.ty, length);
        self.check_pointee(ty, span)?;
        Some((hir::ExprKind::Repeat(Box::new(value)), ty))
    }

    /// Checks `x[1..3]`, where `value` is what `base` was found to be: an array, a view or a
    /// pointer.
    pub(super) fn view(
        &mut self,
        base: &ast::Expr,
        value: hir::Expr,
        start: Option<Index>,
        end: Option<Index>,
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        let (base, length, ty) = match value.ty {
            Type::Array(id) => {
                if !self.in_unsafe {
                    self.needs_unsafe(span, "making a view of an array");
                    return None;
                }
                let Some((variable, steps)) = lists::parts(base) else {
                    self.diagnostics.push(
                        Diagnostic::error(span, "only an array in a variable has views")
                            .with_help("keep it in a `var` first"),
                    );
                    return None;
                };
                let place = self.place(&variable, steps)?;
                self.has_address(&place, span)?;
                let (element, length) = self.arrays[id.0];
                let first = hir::Expr {
                    kind: hir::ExprKind::Address(place.local, place.path()),
                    ty: self.pointer_to(element),
                    span: value.span,
                };
                (first, Some(length), self.view_of(element))
            }
            Type::Pointer(id) => {
                self.needs_unsafe(span, "making a view from a pointer");
                if end.is_none() {
                    self.diagnostics.push(
                        Diagnostic::error(span, "a pointer does not know where its values end")
                            .with_help("write the end, as in `p[0..10]`"),
                    );
                    return None;
                }
                let ty = self.view_of(self.pointers[id.0]);
                (value, None, ty)
            }
            ty => (value, None, ty),
        };
        let base = Box::new(base);
        Some((
            hir::ExprKind::View {
                base,
                length,
                start,
                end,
            },
            ty,
        ))
    }
}
