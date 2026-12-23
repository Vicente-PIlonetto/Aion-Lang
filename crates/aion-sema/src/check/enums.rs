//! Creating enums and taking them apart with `match`.
//!
//! In the HIR an enum is a struct: first the number of its variant, then the
//! values of every variant, side by side. Those of other variants are zero.

use std::collections::HashSet;

use super::items::Item;
use super::templates::TemplateId;
use super::{Branches, Checker, LocalKind, MARKER};
use crate::hir::{self, CompareOp, Local, LocalId, StructId, Type};
use aion_ast as ast;
use aion_diagnostics::{Diagnostic, Span};

/// The type of the number that tells variants apart.
pub(super) const TAG: Type = Type::unsigned(32);

/// What a name before a dot refers to, as far as types go.
enum Owner {
    Type(StructId),
    Template(TemplateId),
    NotAType,
    /// Wrong and already reported.
    Invalid,
}

/// A case that a `match` already has.
#[derive(PartialEq, Eq, Hash)]
enum Covered {
    Variant(usize),
    Int(i128),
    Bool(bool),
    Str(String),
    Type(Type),
}

/// The value of a `match`, kept in a variable of its own.
#[derive(Clone, Copy)]
struct Subject {
    local: LocalId,
    ty: Type,
}

/// Whether a `match` on a value of this type finds out the one it was made with.
fn tells_types(ty: Type) -> bool {
    ty.is_boxed() || matches!(ty, Type::Class(_))
}

impl<'a> Checker<'a> {
    /// Checks `Shape.Empty` or `Shape.Circle(1.0)`, where `path` is what comes
    /// before the last dot. The outer `None` means that it names no type.
    pub(super) fn variant(
        &mut self,
        path: &[&ast::Name],
        name: &ast::Name,
        args: Option<&[ast::Arg]>,
        span: Span,
        wanted: Option<Type>,
    ) -> Option<Option<(hir::ExprKind, Type)>> {
        let owner = self.owner(path);
        let found = match owner {
            Owner::Type(id) => {
                let ty = self.struct_type(id);
                self.owner_of(ty).map(|key| (key, Some(ty)))
            }
            Owner::Template(id) => {
                let template = &self.templates[id.0];
                Some(((template.module, &*template.declaration.name().text), None))
            }
            _ => None,
        };
        if let Some((key, ty)) = found {
            if let Some(member) = self.type_member(key, ty, name, args, span, wanted) {
                return Some(member);
            }
        }
        let checked = match owner {
            Owner::NotAType => return None,
            Owner::Template(id) => {
                return Some(self.template_variant(id, name, args, span, wanted));
            }
            Owner::Invalid => None,
            Owner::Type(id) => self.variant_index(id, name).map(|index| (id, index)),
        };
        let Some((id, index)) = checked else {
            self.unused_arguments(args.unwrap_or_default());
            return Some(None);
        };
        Some(self.create_variant(id, index, args, None, span))
    }

    /// Checks `Maybe[int].None`, where `ty` is what is before the last dot, if it is right.
    pub(super) fn variant_of(
        &mut self,
        ty: Option<Type>,
        name: &ast::Name,
        args: Option<&[ast::Arg]>,
        span: Span,
        wanted: Option<Type>,
    ) -> Option<(hir::ExprKind, Type)> {
        if let Some(key) = ty.and_then(|ty| self.owner_of(ty)) {
            if let Some(member) = self.type_member(key, ty, name, args, span, wanted) {
                return member;
            }
        }
        let found = match ty {
            Some(Type::Struct(id) | Type::Class(id)) => {
                self.variant_index(id, name).map(|index| (id, index))
            }
            _ => None,
        };
        let Some((id, index)) = found else {
            self.unused_arguments(args.unwrap_or_default());
            return None;
        };
        self.create_variant(id, index, args, None, span)
    }

    fn owner(&mut self, path: &[&ast::Name]) -> Owner {
        if self.scope.contains_key(path[0].text.as_str()) {
            return Owner::NotAType;
        }
        let item = match path {
            [name] => self.item_named(&name.text),
            [module, name] => {
                let Some(target) = self.module_named(&module.text) else {
                    return Owner::NotAType;
                };
                let Some(item) = self.item_of(target, name) else {
                    return Owner::Invalid;
                };
                Some(item)
            }
            _ => None,
        };
        match item {
            Some(Item::Struct(id)) => Owner::Type(id),
            Some(Item::Template(id)) => Owner::Template(id),
            _ => Owner::NotAType,
        }
    }

    pub(super) fn variant_index(&mut self, id: StructId, name: &ast::Name) -> Option<usize> {
        let shown = self.show(Type::Struct(id));
        let noun = self.structs[id.0].noun();
        let Some(variants) = &self.structs[id.0].variants else {
            let text = &name.text;
            let message = format!("{noun} `{shown}` has no function or constant `{text}`");
            self.error(name.span, message);
            return None;
        };
        let index = variants
            .iter()
            .position(|variant| variant.name.text == name.text);
        if index.is_none() {
            self.error(
                name.span,
                format!("enum `{shown}` has no variant `{}`", name.text),
            );
        }
        index
    }

    /// The types of the values of a variant.
    fn variant_types(&self, id: StructId, index: usize) -> Vec<Option<Type>> {
        let info = &self.structs[id.0];
        let values = info
            .variants
            .as_ref()
            .map_or(0..0, |variants| variants[index].values.clone());
        info.fields[values].iter().map(|field| field.ty).collect()
    }

    /// The name of a variant and those of its values.
    fn variant_names(&self, id: StructId, index: usize) -> (String, String) {
        let info = &self.structs[id.0];
        let Some(variant) = info.variants.as_ref().map(|variants| &variants[index]) else {
            return Default::default();
        };
        let values: Vec<_> = info.fields[variant.values.clone()]
            .iter()
            .map(|field| field.name.text.as_str())
            .collect();
        (variant.name.text.clone(), values.join(", "))
    }

    /// Where a variant's values start among the fields of the HIR struct.
    fn first_value(&self, id: StructId, index: usize) -> usize {
        let variants = self.structs[id.0].variants.as_ref();
        1 + variants.map_or(0, |variants| variants[index].values.start)
    }

    /// `checked` has the values of the arguments if finding the types of the enum has
    /// already checked them.
    pub(super) fn create_variant(
        &mut self,
        id: StructId,
        index: usize,
        args: Option<&[ast::Arg]>,
        checked: Option<Vec<Option<hir::Expr>>>,
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        let ty = Type::Struct(id);
        let shown = self.show(ty);
        let types = self.variant_types(id, index);
        let (name, values) = self.variant_names(id, index);
        let args = match args {
            None if !types.is_empty() => {
                self.needs_values(&name, &shown, &values, span);
                return None;
            }
            Some(args) if types.is_empty() => {
                self.no_values(&name, &shown, span);
                self.unused_arguments(args);
                return None;
            }
            args => args.unwrap_or_default(),
        };
        let values = match checked {
            None => self.typed_arguments(&name, args, &types, span)?,
            Some(checked) => {
                let values = checked.into_iter().zip(types);
                let values: Vec<_> = values.map(|(value, ty)| self.expect(value, ty)).collect();
                values.into_iter().collect::<Option<Vec<_>>>()?
            }
        };
        let first = self.first_value(id, index);
        let tag = hir::Expr {
            kind: hir::ExprKind::Int(index as i128),
            ty: TAG,
            span,
        };
        let mut fields = vec![(0, tag)];
        fields.extend(
            values
                .into_iter()
                .enumerate()
                .map(|(i, value)| (first + i, value)),
        );
        Some((hir::ExprKind::Struct(fields), ty))
    }

    pub(super) fn needs_values(&mut self, name: &str, shown: &str, values: &str, span: Span) {
        self.diagnostics.push(
            Diagnostic::error(
                span,
                format!("variant `{name}` of `{shown}` needs its values"),
            )
            .with_help(format!("write them, as in `{name}({values})`")),
        );
    }

    pub(super) fn no_values(&mut self, name: &str, shown: &str, span: Span) {
        self.diagnostics.push(
            Diagnostic::error(
                span,
                format!("variant `{name}` of `{shown}` holds no values"),
            )
            .with_help(format!("write `{name}` without parentheses")),
        );
    }

    // `match`

    /// Checks a `match`. Also returns whether running it can continue with the
    /// statement after it.
    pub(super) fn match_statement(
        &mut self,
        subject: &ast::Expr,
        cases: &'a [ast::Case],
        otherwise: Option<&'a ast::Block>,
    ) -> (Option<hir::Stmt>, bool) {
        let value = self.expr(subject, None);
        let value = self.matchable(value);
        // The value is kept, as it is looked at more than once.
        let kept = value.as_ref().map(|value| {
            let local = LocalId(self.locals.len());
            self.locals.push(Local {
                name: String::new(),
                ty: value.ty,
                global: None,
            });
            Subject {
                local,
                ty: value.ty,
            }
        });

        let errors_before = self.diagnostics.len();
        let mut covered = HashSet::new();
        let mut patterns_are_valid = true;
        let mut branches = Vec::new();
        let mut paths = Branches::default();
        for case in cases {
            let mut conditions = Vec::new();
            let mut body = Vec::new();
            let mut declared = Vec::new();
            for pattern in &case.patterns {
                let is_only = case.patterns.len() == 1;
                let before = self.diagnostics.len();
                let is_any = kept.is_some_and(|kept| tells_types(kept.ty));
                let alone;
                let written = match pattern {
                    ast::Pattern::Type { ty, name } => Some((ty, name.as_ref())),
                    ast::Pattern::Variant { name, values: None } if is_any => {
                        alone = ast::TypeRef::named(name.clone());
                        Some((&alone, None))
                    }
                    _ => None,
                };
                if let Some((ty, name)) = written {
                    let ty = self.type_pattern(kept, ty, &mut covered);
                    if let Some(name) = name {
                        if !self.is_declared(&name.text) {
                            declared.push(name.text.as_str());
                        }
                        body.extend(self.name_value(kept.zip(ty), name, is_only));
                    }
                    conditions.extend(kept.zip(ty).map(|(kept, ty)| self.has_type(kept, ty)));
                    patterns_are_valid &= self.diagnostics.len() == before;
                    continue;
                }
                conditions.extend(match pattern {
                    ast::Pattern::Variant { name, values } => {
                        if let Some(Type::Struct(id)) = kept.map(|kept| kept.ty) {
                            if name.text == MARKER {
                                self.complete_variants(id);
                            }
                        }
                        let values = values.as_deref();
                        let index = self.variant_pattern(kept, name, values, &mut covered);
                        for (i, name) in values.unwrap_or_default().iter().enumerate() {
                            if !self.is_declared(&name.text) {
                                declared.push(name.text.as_str());
                            }
                            body.extend(self.pattern_name(kept.zip(index), i, name, is_only));
                        }
                        kept.zip(index)
                            .map(|(kept, index)| variant_condition(kept, index, name.span))
                    }
                    ast::Pattern::Type { .. } => unreachable!("handled above"),
                    ast::Pattern::Literal(literal) => {
                        self.literal_pattern(kept, literal, &mut covered)
                    }
                });
                patterns_are_valid &= self.diagnostics.len() == before;
            }
            let statements = self.branch(&case.body, &mut paths);
            for name in declared {
                self.leave(name);
            }
            body.extend(statements);
            branches.extend(any_of(conditions).map(|condition| (condition, body)));
        }

        let otherwise = match otherwise {
            Some(block) => self.branch(block, &mut paths),
            None => {
                if let Some(kept) = kept.filter(|_| patterns_are_valid) {
                    self.require_all(kept.ty, &covered, subject.span);
                }
                // Every case is covered, so the last one needs no condition.
                branches.pop().map_or(Vec::new(), |(_, body)| body)
            }
        };
        let is_valid = self.diagnostics.len() == errors_before;
        let statement = kept.zip(value).filter(|_| is_valid).map(|(kept, value)| {
            hir::Stmt::Block(vec![
                hir::Stmt::Store {
                    local: kept.local,
                    path: Vec::new(),
                    value,
                },
                hir::Stmt::If {
                    branches,
                    otherwise,
                },
            ])
        });
        (statement, self.join(paths))
    }

    fn matchable(&mut self, value: Option<hir::Expr>) -> Option<hir::Expr> {
        let value = self.not_null(value?);
        let is_allowed = match value.ty {
            Type::Int(_)
            | Type::Bool
            | Type::String
            | Type::Any
            | Type::Interface(_)
            | Type::Class(_) => true,
            Type::Struct(id) => self.structs[id.0].variants.is_some(),
            Type::Float(_)
            | Type::Optional(_)
            | Type::List(_)
            | Type::Map(_)
            | Type::Pointer(_)
            | Type::Array(_)
            | Type::View(_)
            | Type::Function(_)
            | Type::Sync(_)
            | Type::Error
            | Type::Void => false,
        };
        if !is_allowed {
            let ty = self.show(value.ty);
            self.diagnostics.push(
                Diagnostic::error(value.span, format!("a `match` cannot be on `{ty}`"))
                    .with_help("it works on enums, integers, `bool`, `string` and `any`"),
            );
            return None;
        }
        if value.ty == Type::String {
            self.uses_string(value.span);
        }
        Some(value)
    }

    /// Finds the variant a pattern names and checks how many values it lists.
    fn variant_pattern(
        &mut self,
        kept: Option<Subject>,
        name: &ast::Name,
        values: Option<&[ast::Name]>,
        covered: &mut HashSet<Covered>,
    ) -> Option<usize> {
        let ty = kept?.ty;
        let shown = self.show(ty);
        let Type::Struct(id) = ty else {
            let text = &name.text;
            self.error(
                name.span,
                format!("`{text}` is a variant of an enum, but this `match` is on `{shown}`"),
            );
            return None;
        };
        let index = self.variant_index(id, name)?;
        self.cover(covered, Covered::Variant(index), &name.text, name.span);

        let count = self.variant_types(id, index).len();
        let given = values.map_or(0, <[_]>::len);
        let text = &name.text;
        if count == 0 && values.is_some() {
            self.no_values(text, &shown, name.span);
            return None;
        }
        if given != count {
            let noun = if count == 1 { "value" } else { "values" };
            let blanks = vec!["_"; count].join(", ");
            self.diagnostics.push(
                Diagnostic::error(
                    name.span,
                    format!(
                        "variant `{text}` of `{shown}` holds {count} {noun}, but the pattern has {given}"
                    ),
                )
                .with_help(format!("use `_` for what you do not need, as in `{text}({blanks})`")),
            );
            return None;
        }
        Some(index)
    }

    /// Declares the variable for the value at `position` of a variant. Returns
    /// the statement that fills it.
    fn pattern_name(
        &mut self,
        variant: Option<(Subject, usize)>,
        position: usize,
        name: &'a ast::Name,
        is_only: bool,
    ) -> Option<hir::Stmt> {
        if name.text == "_" {
            return None;
        }
        if !is_only {
            self.several_patterns(name.span);
        }
        let value = variant.and_then(|(kept, index)| {
            let Type::Struct(id) = kept.ty else {
                return None;
            };
            let ty = self.variant_types(id, index)[position]?;
            let at = self.first_value(id, index) + position;
            Some(field(kept, at, ty, name.span))
        });
        let ty = value.as_ref().map(|value| value.ty);
        let local = self.declare(name, LocalKind::Pattern, ty)?;
        Some(hir::Stmt::Store {
            local,
            path: Vec::new(),
            value: value?,
        })
    }

    /// Checks a type as the pattern of a `match` on an `any`.
    fn type_pattern(
        &mut self,
        kept: Option<Subject>,
        written: &ast::TypeRef,
        covered: &mut HashSet<Covered>,
    ) -> Option<Type> {
        let ty = self.value_type(written);
        let span = written.name.span;
        let kept = kept?;
        let is_object = matches!(kept.ty, Type::Class(_));
        let is_always =
            is_object && ty.is_some_and(|ty| ty == kept.ty || self.fits_in(kept.ty, ty));
        if !tells_types(kept.ty) || is_always {
            let shown = self.show(ty.filter(|_| is_always).unwrap_or(kept.ty));
            let message = format!("this value is always `{shown}`, so its type is no pattern");
            self.error(span, message);
            return None;
        }
        let ty = ty?;
        if kept.ty != Type::Any && !self.fits_in(ty, kept.ty) {
            let (shown, interface) = (self.show(ty), self.show(kept.ty));
            self.error(span, format!("a `{interface}` is never `{shown}`"));
            return None;
        }
        if ty == Type::Any {
            self.diagnostics.push(
                Diagnostic::error(span, "the value in an `any` has a type of its own")
                    .with_help("use `else` for the types that are left"),
            );
            return None;
        }
        let shown = self.show(ty);
        self.cover(covered, Covered::Type(ty), &shown, span);
        Some(ty)
    }

    /// Whether the value in an `any` has this type.
    fn has_type(&mut self, kept: Subject, ty: Type) -> hir::Expr {
        if let Type::Class(id) = ty {
            return self.is_instance(kept.local, id);
        }
        let Type::List(list) = self.list_of(ty) else {
            unreachable!("it makes lists");
        };
        hir::Expr {
            kind: hir::ExprKind::IsError(kept.local, list),
            ty: Type::Bool,
            span: Span::new(0, 0),
        }
    }

    /// Gives a name to the value in an `any`, once its type is known.
    fn name_value(
        &mut self,
        value: Option<(Subject, Type)>,
        name: &'a ast::Name,
        is_only: bool,
    ) -> Option<hir::Stmt> {
        if name.text == "_" {
            return None;
        }
        if !is_only {
            self.several_patterns(name.span);
        }
        let local = self.declare(name, LocalKind::Pattern, value.map(|(_, ty)| ty))?;
        let (kept, ty) = value?;
        Some(hir::Stmt::Store {
            local,
            path: Vec::new(),
            value: self.unboxed(kept.local, kept.ty, ty, name.span),
        })
    }

    fn several_patterns(&mut self, span: Span) {
        self.diagnostics.push(
            Diagnostic::error(span, "a case with several patterns cannot name values")
                .with_help("use `_`, or split the case"),
        );
    }

    fn literal_pattern(
        &mut self,
        kept: Option<Subject>,
        literal: &ast::Expr,
        covered: &mut HashSet<Covered>,
    ) -> Option<hir::Expr> {
        let kept = kept?;
        if tells_types(kept.ty) {
            let shown = self.show(kept.ty);
            let message = format!("a `match` on `{shown}` tells types apart");
            self.diagnostics.push(
                Diagnostic::error(literal.span, message)
                    .with_help("write a type, as in `int as n`, and look at the value inside"),
            );
            return None;
        }
        let is_literal = match &literal.kind {
            ast::ExprKind::Unary {
                op: ast::UnaryOp::Neg,
                operand,
            } => matches!(operand.kind, ast::ExprKind::Int(_)),
            kind => matches!(
                kind,
                ast::ExprKind::Int(_) | ast::ExprKind::Bool(_) | ast::ExprKind::Str(_)
            ),
        };
        if !is_literal {
            self.diagnostics.push(
                Diagnostic::error(literal.span, "a pattern must be a variant or a literal")
                    .with_help("a literal is an integer, `true`, `false` or a plain string"),
            );
            return None;
        }
        let value = self.expr(literal, Some(kept.ty));
        let value = self.expect(value, Some(kept.ty))?;
        let (case, text) = match &value.kind {
            hir::ExprKind::Int(value) => {
                let is_signed = matches!(kept.ty, Type::Int(int) if int.signed);
                let text = if is_signed {
                    value.to_string()
                } else {
                    (*value as u128).to_string()
                };
                (Covered::Int(*value), text)
            }
            hir::ExprKind::Bool(value) => (Covered::Bool(*value), value.to_string()),
            hir::ExprKind::Str(value) => (Covered::Str(value.clone()), format!("{value:?}")),
            _ => unreachable!("literals of the allowed types have these kinds"),
        };
        self.cover(covered, case, &text, literal.span);
        Some(equals(whole(kept, literal.span), value))
    }

    fn cover(&mut self, covered: &mut HashSet<Covered>, case: Covered, text: &str, span: Span) {
        if !covered.insert(case) {
            self.error(span, format!("`{text}` is already covered"));
        }
    }

    /// Reports the cases that a `match` without `else` leaves out.
    fn require_all(&mut self, ty: Type, covered: &HashSet<Covered>, span: Span) {
        let missing: Vec<String> = match ty {
            Type::Struct(id) => {
                let variants = self.structs[id.0].variants.iter().flatten();
                variants
                    .enumerate()
                    .filter(|(index, _)| !covered.contains(&Covered::Variant(*index)))
                    .map(|(_, variant)| format!("`{}`", variant.name.text))
                    .collect()
            }
            Type::Bool => [true, false]
                .into_iter()
                .filter(|value| !covered.contains(&Covered::Bool(*value)))
                .map(|value| format!("`{value}`"))
                .collect(),
            _ => {
                let ty = self.show(ty);
                self.error(span, format!("a `match` on `{ty}` needs an `else`"));
                return;
            }
        };
        let list = match missing.as_slice() {
            [] => return,
            [only] => only.clone(),
            [first @ .., last] => format!("{} and {last}", first.join(", ")),
        };
        self.diagnostics.push(
            Diagnostic::error(span, format!("this `match` does not cover {list}"))
                .with_help("add what is missing, or an `else`"),
        );
    }
}

/// The expression that reads the value of a `match`.
fn whole(kept: Subject, span: Span) -> hir::Expr {
    hir::Expr {
        kind: hir::ExprKind::Local(kept.local),
        ty: kept.ty,
        span,
    }
}

fn field(kept: Subject, index: usize, ty: Type, span: Span) -> hir::Expr {
    hir::Expr {
        kind: hir::ExprKind::Field(Box::new(whole(kept, span)), index),
        ty,
        span,
    }
}

fn variant_condition(kept: Subject, index: usize, span: Span) -> hir::Expr {
    let wanted = hir::Expr {
        kind: hir::ExprKind::Int(index as i128),
        ty: TAG,
        span,
    };
    equals(field(kept, 0, TAG, span), wanted)
}

fn equals(left: hir::Expr, right: hir::Expr) -> hir::Expr {
    hir::Expr {
        span: right.span,
        kind: hir::ExprKind::Compare(CompareOp::Eq, Box::new(left), Box::new(right)),
        ty: Type::Bool,
    }
}

/// Joins conditions with `||`. The tree is balanced, so that later stages can
/// recurse over it however many there are.
fn any_of(mut conditions: Vec<hir::Expr>) -> Option<hir::Expr> {
    if conditions.len() < 2 {
        return conditions.pop();
    }
    let right = any_of(conditions.split_off(conditions.len() / 2))?;
    let left = any_of(conditions)?;
    Some(hir::Expr {
        span: left.span,
        kind: hir::ExprKind::Or(Box::new(left), Box::new(right)),
        ty: Type::Bool,
    })
}
