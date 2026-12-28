//! Arrays, which hold their elements themselves, and views of elements that are elsewhere.
//! Only low-level files can write their types.

use super::{Checker, lists};
use crate::hir::{self, ArrayId, Index, Type, ViewId};
use isimud_ast as ast;
use isimud_diagnostics::{Diagnostic, Span};

/// How many bytes an array can take, as it is kept in the stack.
pub(super) const MAX_ARRAY: u64 = ast::MAX_ARRAY;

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
            Type::View(id)
            | Type::Owner(hir::Held::Many(id))
            | Type::Loan(hir::Held::Many(id), _) => Some(self.views[id.0]),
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

    /// How many bytes a plain value takes, as in C.
    pub(super) fn bytes_of(&self, ty: Type) -> u64 {
        self.layout_of(ty).0
    }

    /// The size and the alignment of a plain value.
    fn layout_of(&self, ty: Type) -> (u64, u64) {
        match ty {
            Type::Array(id) => {
                let (element, length) = self.arrays[id.0];
                let (size, align) = self.layout_of(element);
                (size.saturating_mul(length), align)
            }
            Type::Struct(id) => {
                let (mut size, mut align) = (0u64, 1);
                let up_to = |size: u64, align: u64| size.div_ceil(align).saturating_mul(align);
                for ty in self.structs[id.0].fields.iter().filter_map(|f| f.ty) {
                    let (field, its) = self.layout_of(ty);
                    size = up_to(size, its).saturating_add(field);
                    align = align.max(its);
                }
                (up_to(size, align), align)
            }
            Type::Int(int) => (u64::from(int.bits / 8), u64::from(int.bits / 8)),
            Type::Float(bits) => (u64::from(bits / 8), u64::from(bits / 8)),
            Type::Decimal => (24, 8),
            Type::Bool => (1, 1),
            Type::Char => (4, 4),
            Type::View(_) | Type::Owner(hir::Held::Many(_)) => (16, 8),
            _ => (8, 8),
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
        length: &ast::Length,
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
        let length = self.length_of(length)?;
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
