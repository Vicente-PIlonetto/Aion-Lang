//! Pointers, which only low-level files can make and use.

use super::structs::{Place, StepRef};
use super::{Checker, arrays::MAX_ARRAY, lists};
use crate::hir::{self, Held, Index, PointerId, Type};
use isimud_ast as ast;
use isimud_diagnostics::{Diagnostic, Span};

impl Checker<'_> {
    pub(super) fn pointer_to(&mut self, ty: Type) -> Type {
        let known = self.pointers.iter().position(|known| *known == ty);
        Type::Pointer(PointerId(known.unwrap_or_else(|| {
            self.pointers.push(ty);
            self.pointers.len() - 1
        })))
    }

    /// Reports what only an `unsafe` block can do, unless this is one.
    pub(super) fn needs_unsafe(&mut self, span: Span, what: &str) {
        if !self.in_unsafe {
            let help = if self.is_low() {
                "put it in a block, as in `unsafe { ... }`"
            } else {
                "only low-level files have it, so do this in a function of one"
            };
            self.diagnostics
                .push(Diagnostic::error(span, format!("{what} needs `unsafe`")).with_help(help));
        }
    }

    /// Whether a copy of the bytes of a value is a copy of the value.
    fn is_plain(&self, ty: Type) -> bool {
        match ty {
            Type::Int(_)
            | Type::Float(_)
            | Type::Decimal
            | Type::Bool
            | Type::Char
            | Type::Pointer(_)
            | Type::Function(_) => true,
            Type::Struct(id) => {
                let found = &self.structs[id.0];
                // A field without a type has an error of its own.
                let mut types = found.fields.iter().filter_map(|field| field.ty);
                found.variants.is_none() && types.all(|ty| self.is_plain(ty))
            }
            // The elements were checked with the type itself.
            Type::Array(id) => self.is_plain(self.arrays[id.0].0),
            // Moved, as the checker does with all that has one.
            Type::View(_) | Type::Owner(_) => true,
            Type::String
            | Type::List(_)
            | Type::Map(_)
            | Type::Error
            | Type::Any
            | Type::Interface(_)
            | Type::Closure(_)
            | Type::Class(_)
            | Type::Optional(_)
            | Type::Sync(_)
            | Type::Loan(..)
            | Type::Void => false,
        }
    }

    /// Checks that a pointer can lead to a type, or that an array or view can be of its
    /// elements.
    pub(super) fn check_pointee(&mut self, ty: Type, span: Span) -> Option<()> {
        let (user, inner) = match ty {
            Type::Array(id) => ("an array cannot hold", self.arrays[id.0].0),
            Type::View(id) => ("a view cannot lead to", self.views[id.0]),
            _ => ("a pointer cannot lead to", ty),
        };
        if !self.is_plain(inner) {
            let shown = self.show(inner);
            self.diagnostics.push(
                Diagnostic::error(span, format!("{user} `{shown}`")).with_help(
                    "only numbers, `bool`, pointers, views, and arrays and structs of these",
                ),
            );
            return None;
        }
        if matches!(ty, Type::Array(_)) && self.bytes_of(ty) > MAX_ARRAY {
            let shown = self.show(ty);
            self.diagnostics.push(
                Diagnostic::error(span, format!("`{shown}` takes more than {MAX_ARRAY} bytes"))
                    .with_help("`memory.alloc` of `std.memory` gives more memory"),
            );
            return None;
        }
        Some(())
    }

    /// The type of `*p`, from the one of `p`.
    pub(super) fn pointee(&mut self, ty: Type, span: Span) -> Option<Type> {
        if let Some(Held::One(id)) = ty.held() {
            return Some(self.pointers[id.0]);
        }
        let Type::Pointer(id) = ty else {
            let ty = self.show(ty);
            self.error(span, format!("`*` needs a pointer, found `{ty}`"));
            return None;
        };
        self.needs_unsafe(span, "using what a pointer points to");
        Some(self.pointers[id.0])
    }

    /// The struct that a pointer leads to.
    pub(super) fn pointed_struct(&self, ty: Type) -> Option<Type> {
        match ty {
            Type::Pointer(id) | Type::Owner(Held::One(id)) | Type::Loan(Held::One(id), _) => {
                Some(self.pointers[id.0]).filter(|ty| matches!(ty, Type::Struct(_)))
            }
            _ => None,
        }
    }

    /// Reports a use of what a pointer leads to outside `unsafe`. Owners and loans need none.
    pub(super) fn uses_pointee(&mut self, ty: Type, span: Span) {
        if ty.held().is_none() {
            self.needs_unsafe(span, "using what a pointer points to");
        }
    }

    /// Whether the way from a variable to a part leads through a pointer.
    pub(super) fn goes_through_pointer(&self, mut ty: Type, steps: &[StepRef]) -> bool {
        for step in steps {
            ty = match (step, ty) {
                (
                    _,
                    Type::Pointer(_)
                    | Type::Class(_)
                    | Type::Optional(_)
                    | Type::Owner(_)
                    | Type::Loan(..),
                )
                | (StepRef::Index(_), Type::View(_)) => {
                    return true;
                }
                (StepRef::Index(_), Type::Array(id)) => self.arrays[id.0].0,
                (StepRef::Field(name), Type::Struct(id)) => {
                    let mut fields = self.structs[id.0].fields.iter();
                    match fields.find(|field| field.name.text == name.text) {
                        Some(field) => field.ty.unwrap_or(Type::Void),
                        None => return false,
                    }
                }
                (StepRef::Index(_), Type::List(id)) => self.lists[id.0],
                (StepRef::Index(_), Type::Map(id)) => self.maps[id.0].1,
                _ => return false,
            };
        }
        false
    }

    /// Checks `&x`.
    pub(super) fn address(
        &mut self,
        operand: &ast::Expr,
        wanted: Option<Type>,
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        let Some((variable, steps)) = lists::parts(operand) else {
            self.diagnostics.push(
                Diagnostic::error(span, "only a variable or a part of it has an address")
                    .with_help("keep the value in a `var` first"),
            );
            return None;
        };
        if let Some(id) = self.function_at(&variable, &steps) {
            return self.function_address(id, span);
        }
        let only_reads = matches!(wanted, Some(Type::Loan(_, false)));
        let place = self.find_place(&variable, steps, !only_reads)?;
        self.has_address(&place, span)?;
        let ty = place.ty();
        self.check_pointee(ty, operand.span)?;
        if let Some(loan) = wanted.filter(|ty| matches!(ty, Type::Loan(..))) {
            return self.lend_address(place, loan, operand.span);
        }
        let ty = self.pointer_to(ty);
        Some((hir::ExprKind::Address(place.local, place.path()), ty))
    }

    /// Lends a variable or a part of it, where a loan is wanted.
    fn lend_address(
        &mut self,
        place: Place,
        loan: Type,
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        let ty = place.ty();
        if let (Type::Array(id), Type::Loan(Held::Many(view), _)) = (ty, loan) {
            let (element, length) = self.arrays[id.0];
            if element == self.views[view.0] {
                let first = hir::Expr {
                    kind: hir::ExprKind::Address(place.local, place.path()),
                    ty: self.pointer_to(element),
                    span,
                };
                let kind = hir::ExprKind::View {
                    base: Box::new(first),
                    length: Some(length),
                    start: None,
                    end: None,
                };
                return Some((kind, loan));
            }
        }
        let address = self.pointer_to(ty);
        let is_same = loan.held().is_some_and(|held| held.like() == address);
        let ty = if is_same { loan } else { address };
        Some((hir::ExprKind::Address(place.local, place.path()), ty))
    }

    /// Checks that no step to a place goes through a list or map, whose elements move.
    pub(super) fn has_address(&mut self, place: &Place, span: Span) -> Option<()> {
        let mut ty = place.local_type;
        for (_, next) in &place.steps {
            if matches!(ty, Type::List(_) | Type::Map(_)) {
                let shown = self.show(ty);
                self.diagnostics.push(
                    Diagnostic::error(span, format!("a part of `{shown}` has no lasting address"))
                        .with_help("its elements move when it changes"),
                );
                return None;
            }
            ty = *next;
        }
        Some(())
    }

    /// Checks `null`, whose type comes from what is around it.
    pub(super) fn null(
        &mut self,
        wanted: Option<Type>,
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        match wanted {
            Some(
                ty @ (Type::Pointer(_)
                | Type::Function(_)
                | Type::Owner(Held::One(_))
                | Type::Loan(Held::One(_), _)),
            ) => {
                return Some((hir::ExprKind::Null, ty));
            }
            Some(Type::Class(id) | Type::Optional(id)) => {
                return Some((hir::ExprKind::Null, Type::Optional(id)));
            }
            Some(ty) => {
                let ty = self.show(ty);
                self.error(span, format!("expected `{ty}`, found `null`"));
            }
            // The versions of the function for each type can know more.
            None if self.current.is_none() && !self.is_low() => {}
            None => self.diagnostics.push(
                Diagnostic::error(span, "nothing tells the type of this `null`").with_help(
                    if self.is_low() {
                        "write it, as in `null as *u8`"
                    } else {
                        "write it where the variable is declared, as in `node: Node? = null`"
                    },
                ),
            ),
        }
        None
    }

    /// Checks `p + 1` and `p - 1`.
    pub(super) fn offset(
        &mut self,
        pointer: hir::Expr,
        places: hir::Expr,
        backwards: bool,
        span: Span,
    ) -> (hir::ExprKind, Type) {
        self.needs_unsafe(span, "moving a pointer");
        let ty = pointer.ty;
        let index = Index {
            value: Box::new(places),
            from_end: false,
        };
        (
            hir::ExprKind::Offset(Box::new(pointer), index, backwards),
            ty,
        )
    }

    /// Checks `p as *u8`, `p as u64`, `address as *u8` and `view as *u8`. `None` if there is
    /// no pointer.
    pub(super) fn pointer_conversion(
        &mut self,
        value: &hir::Expr,
        target: Type,
        span: Span,
    ) -> Option<Option<(hir::ExprKind, Type)>> {
        const ADDRESS: Type = Type::unsigned(64);
        let kind = || hir::ExprKind::Convert(Box::new(value.clone()));
        Some(match (value.ty, target) {
            (from, to) if from == to && is_address(to) => Some((value.kind.clone(), to)),
            (Type::View(view), Type::Pointer(id)) if self.views[view.0] == self.pointers[id.0] => {
                Some((kind(), target))
            }
            (from, to) if is_address(from) && is_address(to) => {
                self.needs_unsafe(span, "changing the type of a pointer");
                Some((kind(), target))
            }
            (ADDRESS, to) if is_address(to) => {
                self.needs_unsafe(span, "making a pointer from an address");
                Some((kind(), target))
            }
            (from, ADDRESS) if is_address(from) => Some((kind(), target)),
            (from, to) if is_address(from) || is_address(to) => {
                let (from, to) = (self.show(value.ty), self.show(target));
                self.diagnostics.push(
                    Diagnostic::error(span, format!("cannot convert `{from}` to `{to}`"))
                        .with_help("the address of a pointer is a `u64`"),
                );
                None
            }
            _ => return None,
        })
    }
}

fn is_address(ty: Type) -> bool {
    matches!(ty, Type::Pointer(_) | Type::Function(_))
}
