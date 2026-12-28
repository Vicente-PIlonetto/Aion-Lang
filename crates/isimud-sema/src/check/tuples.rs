//! Tuples, as in `(1, "a")`. Each combination of types has a struct without a name, so they
//! are copied, compared and released like any other.

use std::sync::LazyLock;

use super::items::{Field, Size, Struct};
use super::{Checker, literal_type};
use crate::hir::{self, LocalId, StructId, Type};
use isimud_ast as ast;
use isimud_diagnostics::Span;

/// The name of all tuples and of what they hold, which the program cannot write.
static NO_NAME: LazyLock<ast::Name> = LazyLock::new(|| ast::Name {
    text: String::new(),
    span: Span::new(0, 0),
});

/// The tuple that a statement takes apart.
pub(super) struct Unpacked {
    /// Its variable and the types of its values, unless something is wrong with it.
    pub tuple: Option<(LocalId, Type, Vec<Type>)>,
    pub is_loop: bool,
}

impl<'a> Checker<'a> {
    pub(super) fn tuple_of(&mut self, types: Vec<Type>) -> Type {
        if let Some(id) = self.tuples.get(&types) {
            return Type::Struct(*id);
        }
        let id = self.nameless_struct(types.clone());
        self.tuples.insert(types, id);
        Type::Struct(id)
    }

    /// Makes a new struct that the program cannot name, with fields of these types.
    pub(super) fn nameless_struct(&mut self, types: Vec<Type>) -> StructId {
        let id = StructId(self.structs.len());
        let fields = types.iter().map(|ty| Field {
            access: ast::Access::Public,
            module: 0,
            owner: (0, ""),
            default: None,
            name: &NO_NAME,
            ty: Some(*ty),
        });
        let weights = types.iter().map(|ty| self.weight(*ty));
        self.structs.push(Struct {
            module: 0,
            is_public: true,
            name: &NO_NAME,
            fields: fields.collect(),
            variants: None,
            size: Size::Unknown,
            is_class: false,
            is_abstract: false,
            base: None,
            has_inherited: false,
            interfaces: Vec::new(),
            drops: Vec::new(),
            template: None,
            arguments: types.clone(),
            weight: weights.fold(1, usize::saturating_add),
        });
        if self.has_fields {
            self.finish_structs();
        }
        id
    }

    pub(super) fn is_tuple(&self, ty: Type) -> bool {
        matches!(ty, Type::Struct(id) if self.structs[id.0].is_tuple())
    }

    /// Whether the values of a type come one after another.
    pub(super) fn is_ordered(&self, ty: Type) -> bool {
        ty.is_number() || matches!(ty, Type::String | Type::Char) || self.is_ordered_tuple(ty)
    }

    /// Tuples compare their first values, and then the next if those are equal.
    pub(super) fn is_ordered_tuple(&self, ty: Type) -> bool {
        match ty {
            Type::Struct(id) if self.structs[id.0].is_tuple() => {
                let types = &self.structs[id.0].arguments;
                types.iter().all(|ty| self.is_ordered(*ty))
            }
            _ => false,
        }
    }

    pub(super) fn tuple(
        &mut self,
        values: &[ast::Expr],
        wanted: Option<Type>,
    ) -> Option<(hir::ExprKind, Type)> {
        let wanted = match wanted {
            Some(Type::Struct(id)) if self.structs[id.0].is_tuple() => {
                let types = &self.structs[id.0].arguments;
                (types.len() == values.len()).then(|| types.clone())
            }
            _ => None,
        };
        let mut checked = Vec::new();
        for (index, value) in values.iter().enumerate() {
            let ty = wanted.as_ref().map(|types| types[index]);
            let is_high = self.is_high();
            let found = self.expr(value, ty);
            checked.push(match (ty, &found) {
                // What does not fit is an error of the whole, which shows both types.
                (Some(ty), Some(found_value))
                    if found_value.ty == ty
                        || self.fits_in(found_value.ty, ty)
                        || literal_type(value, is_high).is_some() =>
                {
                    self.expect(found, Some(ty))
                }
                _ => self.storable(found),
            });
        }
        let checked = checked.into_iter().collect::<Option<Vec<_>>>()?;
        let ty = self.tuple_of(checked.iter().map(|value| value.ty).collect());
        let fields = checked.into_iter().enumerate().collect();
        Some((hir::ExprKind::Struct(fields), ty))
    }

    /// Finds the value that `pair[0]` stands for. As each can have a type of its own, only a
    /// number that is written there can choose it.
    pub(super) fn tuple_index(&mut self, ty: Type, index: &ast::Expr) -> Option<(usize, Type)> {
        let Type::Struct(id) = ty else {
            unreachable!("the caller found a tuple");
        };
        let types = &self.structs[id.0].arguments;
        let count = types.len();
        let found = match &index.kind {
            ast::ExprKind::Int(value) => usize::try_from(*value).ok(),
            ast::ExprKind::Unary {
                op: ast::UnaryOp::Neg,
                operand,
            } if self.is_high() => match operand.kind {
                ast::ExprKind::Int(value) if value > 0 => usize::try_from(value)
                    .ok()
                    .and_then(|value| count.checked_sub(value)),
                _ => None,
            },
            _ => {
                let message = "the place of a value in a tuple has to be a plain number";
                self.error(index.span, message);
                return None;
            }
        };
        if let Some(index) = found.filter(|index| *index < count) {
            return Some((index, types[index]));
        }
        let message = format!("`{}` has only {count} values", self.show(ty));
        self.error(index.span, message);
        None
    }

    /// Checks `a, b = f()`.
    pub(super) fn unpack(
        &mut self,
        parts: &'a [ast::Stmt],
        value: &ast::Expr,
        is_loop: bool,
    ) -> Option<hir::Stmt> {
        let span = value.span;
        let mut value = self.expr(value, None);
        if self.is_guest_value(&value) {
            value = self.guest_tuple(value?, parts.len());
        }
        let mut statements = Vec::new();
        let mut tuple = None;
        if let Some(value) = value {
            match value.ty {
                Type::Struct(id)
                    if self.is_tuple(value.ty)
                        && self.structs[id.0].arguments.len() == parts.len() =>
                {
                    let local = self.hidden(value.ty);
                    tuple = Some((local, value.ty, self.structs[id.0].arguments.clone()));
                    statements.push(hir::Stmt::Store {
                        local,
                        path: Vec::new(),
                        value,
                    });
                }
                ty => {
                    let (count, shown) = (parts.len(), self.show(ty));
                    let message = format!("expected a tuple of {count} values, found `{shown}`");
                    self.error(span, message);
                }
            }
        }
        let is_right = tuple.is_some();
        let outer = self.unpacked.replace(Unpacked { tuple, is_loop });
        for part in parts {
            statements.extend(self.simple_statement(part));
        }
        self.unpacked = outer;
        is_right.then_some(hir::Stmt::Block(statements))
    }

    pub(super) fn part(&mut self, index: usize, span: Span) -> Option<(hir::ExprKind, Type)> {
        let (local, ty, types) = self.unpacked.as_ref()?.tuple.as_ref()?;
        let tuple = Box::new(hir::Expr {
            kind: hir::ExprKind::Local(*local),
            ty: *ty,
            span,
        });
        Some((hir::ExprKind::Field(tuple, index), types[index]))
    }
}
