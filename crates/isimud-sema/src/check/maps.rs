//! Maps: creating them, looking keys up, and what changes them.

use super::structs::Place;
use super::{Checker, MARKER};
use crate::hir::{self, MapId, MapPart, Type};
use isimud_ast as ast;
use isimud_diagnostics::{Diagnostic, Span};

impl Checker<'_> {
    /// The type of a map with keys and values of these types.
    pub(super) fn map_of(&mut self, key: Type, value: Type) -> Type {
        let ty = (key, value);
        let known = self.maps.iter().position(|known| *known == ty);
        Type::Map(MapId(known.unwrap_or_else(|| {
            self.maps.push(ty);
            self.maps.len() - 1
        })))
    }

    /// Reports a type that cannot be the one of keys.
    pub(super) fn valid_key(&mut self, ty: Type, span: Span) -> Option<Type> {
        if self.can_be_key(ty) {
            return Some(ty);
        }
        let ty = self.show(ty);
        self.diagnostics.push(
            Diagnostic::error(span, format!("the keys of a map cannot be `{ty}`"))
                .with_help("they can be integers, `bool`, `string`, or tuples of these"),
        );
        None
    }

    fn can_be_key(&self, ty: Type) -> bool {
        match ty {
            Type::Int(_) | Type::Bool | Type::Char | Type::String => true,
            Type::Struct(id) if self.structs[id.0].is_tuple() => {
                let types = &self.structs[id.0].arguments;
                types.iter().all(|ty| self.can_be_key(*ty))
            }
            _ => false,
        }
    }

    /// Checks a map between braces.
    pub(super) fn map(
        &mut self,
        keys: &[ast::Expr],
        values: &[ast::Expr],
        wanted: Option<Type>,
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        let wanted = match wanted {
            Some(Type::Map(id)) => Some(self.maps[id.0]),
            _ => None,
        };
        if keys.is_empty() {
            let Some((key, value)) = wanted else {
                self.diagnostics.push(unknown_types(span, "this map"));
                return None;
            };
            return Some((hir::ExprKind::Map(Vec::new()), self.map_of(key, value)));
        }
        // Each side finds its type like the elements of a list.
        let wanted_keys = wanted.map(|(key, _)| self.list_of(key));
        let wanted_values = wanted.map(|(_, value)| self.list_of(value));
        let keys_checked = self.list(keys, wanted_keys, span);
        let values_checked = self.list(values, wanted_values, span);
        let (hir::ExprKind::List(keys_checked), Type::List(key)) = keys_checked? else {
            return None;
        };
        let (hir::ExprKind::List(values_checked), Type::List(value)) = values_checked? else {
            return None;
        };
        let key = self.valid_key(self.lists[key.0], keys[0].span)?;
        let value = self.lists[value.0];
        let pairs = keys_checked.into_iter().zip(values_checked).collect();
        Some((hir::ExprKind::Map(pairs), self.map_of(key, value)))
    }

    /// Checks the key in `ages["ana"]`, whose map has keys of type `ty`.
    pub(super) fn key(&mut self, key: &ast::Expr, ty: Type) -> Option<hir::Expr> {
        let key = self.expr(key, Some(ty));
        let key = self.expect(key, Some(ty))?;
        if ty == Type::String {
            self.uses_string(key.span);
        }
        Some(key)
    }

    /// Checks a call that only reads a map.
    pub(super) fn read_map(
        &mut self,
        map: hir::Expr,
        name: &ast::Name,
        args: &[ast::Arg],
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        if matches!(map.ty, Type::Sync(_)) {
            return self.sync_method(map, name, args, span);
        }
        let Type::Map(id) = map.ty else {
            let ty = self.show(map.ty);
            self.error(name.span, format!("`{ty}` has no `{}`", name.text));
            self.unused_arguments(args);
            return None;
        };
        self.means_method(map.ty, &name.text, name.span);
        let (key, value) = self.maps[id.0];
        let map = Box::new(map);
        match name.text.as_str() {
            "contains" => {
                let mut args = self.typed_arguments(&name.text, args, &[Some(key)], span)?;
                let key = Box::new(args.remove(0));
                Some((hir::ExprKind::HasKey(map, key), Type::Bool))
            }
            "get" => {
                let types = [Some(key), Some(value)];
                let mut args = self.typed_arguments(&name.text, args, &types, span)?;
                let otherwise = Box::new(args.remove(1));
                let key = Box::new(args.remove(0));
                let kind = hir::ExprKind::Get {
                    map,
                    key,
                    otherwise,
                };
                Some((kind, value))
            }
            "items" if self.is_high() => {
                self.typed_arguments(&name.text, args, &[], span)?;
                let call = self.library_call("entries", vec![*map], span)?;
                Some((call.kind, call.ty))
            }
            "keys" | "values" => {
                self.typed_arguments(&name.text, args, &[], span)?;
                let (part, ty) = if name.text == "keys" {
                    (MapPart::Keys, key)
                } else {
                    (MapPart::Values, value)
                };
                Some((hir::ExprKind::Entries(map, part), self.list_of(ty)))
            }
            text => {
                if text != MARKER {
                    let ty = self.show(map.ty);
                    self.error(name.span, format!("`{ty}` has no `{text}`"));
                }
                self.unused_arguments(args);
                None
            }
        }
    }

    /// Checks `ages.remove("ana")` and `ages.clear()`.
    pub(super) fn change_map(
        &mut self,
        place: Place,
        key: Type,
        name: &ast::Name,
        args: &[ast::Arg],
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        self.means_method(place.ty(), &name.text, name.span);
        let change = match name.text.as_str() {
            "remove" => {
                let mut args = self.typed_arguments(&name.text, args, &[Some(key)], span)?;
                hir::ListChange::RemoveKey(args.remove(0))
            }
            "clear" => {
                self.typed_arguments(&name.text, args, &[], span)?;
                hir::ListChange::Clear
            }
            text => {
                let ty = self.show(place.ty());
                self.error(name.span, format!("`{ty}` has no `{text}`"));
                self.unused_arguments(args);
                return None;
            }
        };
        let kind = hir::ExprKind::Change {
            local: place.local,
            path: place.path(),
            change: Box::new(change),
        };
        Some((kind, Type::Void))
    }

    /// Whether a value holds strings that a program can reach.
    pub(super) fn has_strings(&self, ty: Type) -> bool {
        match ty {
            Type::Map(id) => {
                let (key, value) = self.maps[id.0];
                key == Type::String || self.has_strings(value)
            }
            Type::List(id) => self.has_strings(self.lists[id.0]),
            Type::Struct(id) if self.structs[id.0].is_tuple() => {
                let types = &self.structs[id.0].arguments;
                types.iter().any(|ty| self.has_strings(*ty))
            }
            _ => ty == Type::String,
        }
    }

    /// Learns the type of a variable created as `{}` from a key and a value, as in
    /// `ages["ana"] = 30` and `ages.get("ana", 0)`.
    pub(super) fn settle_map(&mut self, name: &str, key: &ast::Expr, value: &ast::Expr) {
        let key = self.expr(key, None);
        let value = self.expr(value, None);
        let value = self.storable(value);
        let ty = key.zip(value).and_then(|(key, value)| {
            let ty = self.valid_key(key.ty, key.span)?;
            Some(self.map_of(ty, value.ty))
        });
        self.settle(name, ty);
    }
}

pub(super) fn unknown_types(span: Span, what: &str) -> Diagnostic {
    let message = format!("nothing tells the types of the keys and values of {what}");
    Diagnostic::error(span, message).with_help("write them, as in `ages: map[string, int] = {}`")
}
