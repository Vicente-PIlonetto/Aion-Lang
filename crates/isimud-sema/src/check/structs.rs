//! Creating structs and using their fields.

use super::objects::hidden_as;
use super::uses::Meaning;
use super::{Checker, LocalKind, MARKER, SELF};
use crate::hir::{self, LocalId, Step, StructId, Type};
use isimud_ast as ast;
use isimud_diagnostics::{Diagnostic, Span};

/// The part of a variable that an assignment changes.
pub(super) struct Place {
    pub local: LocalId,
    pub local_type: Type,
    /// The way there, with the type of what each step leads to.
    pub steps: Vec<(Step, Type)>,
    pub span: Span,
}

/// `ast::Step` for places that are part of an expression.
pub(super) enum StepRef<'e> {
    Field(&'e ast::Name),
    Index(&'e ast::Expr),
    Deref(Span),
}

impl<'e> From<&'e ast::Step> for StepRef<'e> {
    fn from(step: &'e ast::Step) -> Self {
        match step {
            ast::Step::Field(name) => StepRef::Field(name),
            ast::Step::Index(index) => StepRef::Index(index),
            ast::Step::Deref(span) => StepRef::Deref(*span),
        }
    }
}

impl Place {
    pub fn ty(&self) -> Type {
        self.steps.last().map_or(self.local_type, |(_, ty)| *ty)
    }

    /// The expression that reads it.
    pub fn read(&self) -> hir::Expr {
        let mut expr = hir::Expr {
            kind: hir::ExprKind::Local(self.local),
            ty: self.local_type,
            span: self.span,
        };
        for (step, ty) in &self.steps {
            // What an owner has is only looked at.
            if let (Some(held), Step::Index(_) | Step::Deref(_)) = (expr.ty.held(), step) {
                expr = hir::Expr {
                    span: expr.span,
                    ty: held.like(),
                    kind: hir::ExprKind::Lend(Box::new(expr)),
                };
            }
            let base = Box::new(expr);
            expr = hir::Expr {
                kind: match step {
                    Step::Field(index) => hir::ExprKind::Field(base, *index),
                    Step::Index(index) => hir::ExprKind::Element(base, index.clone()),
                    Step::Key(key) => hir::ExprKind::AtKey(base, Box::new(key.clone())),
                    Step::Deref(_) => hir::ExprKind::Deref(base),
                },
                ty: *ty,
                span: match step {
                    Step::Deref(span) => *span,
                    _ => self.span,
                },
            };
        }
        expr
    }

    pub fn path(self) -> Vec<Step> {
        self.steps.into_iter().map(|(step, _)| step).collect()
    }

    pub fn store(self, value: hir::Expr) -> hir::Stmt {
        hir::Stmt::Store {
            local: self.local,
            path: self.path(),
            value,
        }
    }
}

impl Checker<'_> {
    /// Checks a call such as `Point(x: 1, y: 2)`. `checked` has the values of the arguments
    /// if finding the types of the struct has already checked them.
    pub(super) fn construct(
        &mut self,
        id: StructId,
        args: &[ast::Arg],
        mut checked: Option<Vec<Option<hir::Expr>>>,
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        let ty = self.struct_type(id);
        let shown = self.show(ty);
        if let Some(variants) = &self.structs[id.0].variants {
            let example = variants.first().map(|variant| variant.name.text.as_str());
            self.needs_variant(&shown, example.unwrap_or("..."), args, span);
            return None;
        }
        if self.reject_abstract(id, span) {
            self.unused_arguments(args);
            return None;
        }
        if let Some(init) = self.init_of(id) {
            return self.create(id, init, args, checked, span);
        }
        let count = self.structs[id.0].fields.len();
        let mut given = vec![false; count];
        let mut is_unnamed = false;
        let mut values = Vec::new();
        for (place, arg) in args.iter().enumerate() {
            let Some(name) = &arg.name else {
                if !is_unnamed {
                    let first = self.structs[id.0].fields.first();
                    let example = first.map_or("name", |field| &field.name.text);
                    let example = example.to_string();
                    self.needs_field_name(&shown, &example, arg.value.span);
                }
                is_unnamed = true;
                if matches!(&arg.value.kind, ast::ExprKind::Name(name) if name == MARKER) {
                    self.complete_fields(id);
                    values.push(None);
                    continue;
                }
                self.expr(&arg.value, None);
                values.push(None);
                continue;
            };
            let index = self.field_index(id, name);
            let wanted = index.and_then(|index| self.structs[id.0].fields[index].ty);
            let value = match &mut checked {
                Some(values) => values[place].take(),
                None => self.expr(&arg.value, wanted),
            };
            let value = self.expect(value, wanted);
            if let Some(index) = index {
                if given[index] {
                    self.error(name.span, format!("field `{}` is given twice", name.text));
                }
                given[index] = true;
                let field = self.structs[id.0].fields[index];
                if !self.can_use(field.access, field.owner) {
                    let hidden = hidden_as(field.access);
                    let message = format!("field `{}` of `{shown}` is {hidden}", name.text);
                    self.error(name.span, message);
                }
            }
            values.push(index.zip(value));
        }

        let info = &self.structs[id.0];
        let mut fields = info.fields.iter().zip(&given);
        let hidden = fields.find(|(field, given)| {
            !**given && !field.can_be_left_out() && !self.can_use(field.access, field.owner)
        });
        if let Some((private, _)) = hidden {
            let name = &private.name.text;
            let hidden = hidden_as(private.access);
            let message =
                format!("`{shown}` cannot be created here, as its field `{name}` is {hidden}");
            self.diagnostics.push(
                Diagnostic::error(span, message)
                    .with_help("use a function of its module that creates it"),
            );
            return None;
        }
        let missing: Vec<&str> = info
            .fields
            .iter()
            .zip(&given)
            .filter(|(field, given)| !**given && !field.can_be_left_out())
            .map(|(field, _)| field.name.text.as_str())
            .collect();
        if !missing.is_empty() && !is_unnamed {
            self.missing_fields(&shown, &missing, span);
            return None;
        }
        let mut values = values.into_iter().collect::<Option<Vec<_>>>()?;
        values.extend(self.defaults(id, &given, span));
        let mut made = hir::ExprKind::Struct(values);
        if matches!(ty, Type::Class(_)) {
            made = self.object(id, made, span);
        }
        Some((made, ty))
    }

    pub(super) fn needs_variant(
        &mut self,
        shown: &str,
        example: &str,
        args: &[ast::Arg],
        span: Span,
    ) {
        let help = format!("write one, as in `{shown}.{example}`");
        let message = format!("`{shown}` is an enum, so one of its variants must be named");
        self.diagnostics
            .push(Diagnostic::error(span, message).with_help(help));
        self.unused_arguments(args);
    }

    pub(super) fn needs_field_name(&mut self, shown: &str, example: &str, span: Span) {
        let message = format!("the fields of `{shown}` must be given by name");
        let help = format!("write the names, as in `{example}: ...`");
        self.diagnostics
            .push(Diagnostic::error(span, message).with_help(help));
    }

    pub(super) fn missing_fields(&mut self, shown: &str, missing: &[&str], span: Span) {
        let (noun, verb) = if missing.len() == 1 {
            ("field", "has")
        } else {
            ("fields", "have")
        };
        let missing = missing.join("`, `");
        let message = format!("{noun} `{missing}` of `{shown}` {verb} no value");
        self.error(span, message);
    }

    pub(super) fn no_field(&mut self, noun: &str, shown: &str, name: &ast::Name) {
        let message = format!("{noun} `{shown}` has no field `{}`", name.text);
        self.error(name.span, message);
    }

    /// Checks an expression such as `point.x`.
    pub(super) fn field(
        &mut self,
        base: &ast::Expr,
        name: &ast::Name,
        span: Span,
        wanted: Option<Type>,
    ) -> Option<(hir::ExprKind, Type)> {
        if name.text == MARKER {
            self.complete_member(base);
        }
        if let ast::ExprKind::Name(variable) = &base.kind {
            if let Some(field) = self.field_named(variable) {
                return self.part_of_field(field, name, span);
            }
        }
        if let Some(ty) = self.type_before(base) {
            return self.variant_of(ty, name, None, span, wanted);
        }
        if let ast::ExprKind::Name(module) = &base.kind {
            let target = self.module_named(module);
            if let Some(target) = target.filter(|_| !self.scope.contains_key(module.as_str())) {
                self.means(base.span, Meaning::Module(target));
                if let Some(found) = self.module_constant(target, name) {
                    return found;
                }
                if name.text != MARKER && self.constants.contains_key(&(target, "")) {
                    if self.item_of(target, name).is_some() {
                        let message = format!("function `{}` must be called", name.text);
                        self.error(name.span, message);
                    }
                    return None;
                }
            }
        }
        let path = match &base.kind {
            ast::ExprKind::Name(text) => Some((None, text)),
            ast::ExprKind::Field { base, name } => match &base.kind {
                ast::ExprKind::Name(module) => Some((Some((module, base.span)), &name.text)),
                _ => None,
            },
            _ => None,
        };
        if let Some((module, text)) = path {
            let owner = ast::Name {
                text: text.clone(),
                span: base.span,
            };
            let module = module.map(|(text, span)| ast::Name {
                text: text.clone(),
                span,
            });
            let path: Vec<_> = module.iter().chain([&owner]).collect();
            if let Some(variant) = self.variant(&path, name, None, span, wanted) {
                return variant;
            }
        }
        let mut base = self.expr(base, None)?;
        if self.is_guest(base.ty) {
            base = self.not_null(base);
            let value = self.guest_field(base, name)?;
            return Some((value.kind, value.ty));
        }
        // `p.x` means `(*p).x`.
        if let Some(pointee) = self.pointed_struct(base.ty) {
            self.uses_pointee(base.ty, span);
            base = self.through(base)?;
            base = hir::Expr {
                span: base.span,
                kind: hir::ExprKind::Deref(Box::new(base)),
                ty: pointee,
            };
        }
        if let Type::Class(id) | Type::Optional(id) = base.ty {
            base = hir::Expr {
                span: base.span,
                kind: hir::ExprKind::Deref(Box::new(base)),
                ty: Type::Struct(id),
            };
        }
        let (index, ty) = self.field_of(base.ty, name)?;
        Some((hir::ExprKind::Field(Box::new(base), index), ty))
    }

    /// Finds a field that the current module can use.
    fn field_of(&mut self, ty: Type, name: &ast::Name) -> Option<(usize, Type)> {
        let shown = self.show(ty);
        if let Type::Struct(id) = ty {
            let whole = self.struct_type(id);
            if let Some(error) = self.member_of_type(whole, &name.text) {
                self.diagnostics.push(Diagnostic {
                    span: name.span,
                    ..error
                });
                return None;
            }
            let is_field = self.structs[id.0].variants.is_none()
                && self.structs[id.0]
                    .fields
                    .iter()
                    .any(|field| field.name.text == name.text);
            if !is_field && self.method_of(self.struct_type(id), &name.text).is_some() {
                let text = &name.text;
                self.diagnostics.push(
                    Diagnostic::error(name.span, format!("`{text}` is a method of `{shown}`"))
                        .with_help(format!("call it, as in `{text}(...)`")),
                );
                return None;
            }
        }
        let id = match ty {
            Type::Struct(id)
                if self.structs[id.0].variants.is_none() && !self.structs[id.0].is_tuple() =>
            {
                id
            }
            _ => {
                let mut diagnostic =
                    Diagnostic::error(name.span, format!("`{shown}` has no fields"));
                if self.is_tuple(ty) {
                    diagnostic = diagnostic.with_help("its values are `[0]`, `[1]` and so on");
                } else if matches!(ty, Type::Struct(_)) {
                    diagnostic = diagnostic.with_help("use `match` to get the values of an enum");
                }
                self.diagnostics.push(diagnostic);
                return None;
            }
        };
        let index = self.field_index(id, name)?;
        let info = &self.structs[id.0];
        let field = info.fields[index];
        if !self.can_use(field.access, field.owner) {
            let name_text = &name.text;
            let hidden = hidden_as(field.access);
            self.error(
                name.span,
                format!("field `{name_text}` of `{shown}` is {hidden}"),
            );
            return None;
        }
        Some((index, field.ty?))
    }

    fn field_index(&mut self, id: StructId, name: &ast::Name) -> Option<usize> {
        let mut fields = self.structs[id.0].fields.iter();
        let index = fields.position(|field| field.name.text == name.text);
        if index.is_none() {
            let shown = self.show(self.struct_type(id));
            let noun = self.structs[id.0].noun();
            self.no_field(noun, &shown, name);
        }
        if let Some(index) = index {
            self.means(name.span, Meaning::Field(id, index));
        }
        index
    }

    /// Finds what an assignment changes.
    pub(super) fn place<'e>(
        &mut self,
        variable: &ast::Name,
        steps: impl IntoIterator<Item = StepRef<'e>>,
    ) -> Option<Place> {
        self.find_place(variable, steps, true)
    }

    /// The same, or only finds what is read if it does not change.
    pub(super) fn find_place<'e>(
        &mut self,
        variable: &ast::Name,
        steps: impl IntoIterator<Item = StepRef<'e>>,
        changes: bool,
    ) -> Option<Place> {
        let steps: Vec<_> = steps.into_iter().collect();
        self.means_variable(&variable.text, variable.span);
        let binding = self.scope.get(variable.text.as_str()).copied();
        // What a pointer leads to can change, even if the pointer cannot.
        let is_global = binding.is_some_and(|b| matches!(b.kind, LocalKind::Global { .. }));
        let is_elsewhere = |ty| {
            let ty = if is_global {
                self.innermost_pointee(ty)
            } else {
                ty
            };
            self.goes_through_pointer(ty, &steps)
        };
        let found = binding.and_then(|binding| binding.local);
        if variable.text == SELF && binding.is_some() && found.is_none() {
            // The versions for each type know what it is.
            return None;
        }
        let (local, local_type) = match found.filter(|(_, ty)| is_elsewhere(*ty)) {
            Some(found) => found,
            None => self.assignable(variable)?,
        };
        let mut place = Place {
            local,
            local_type,
            steps: Vec::new(),
            span: variable.span,
        };
        if let Some(LocalKind::Global { is_mutable }) = binding.map(|binding| binding.kind) {
            let ty = self.innermost_pointee(local_type);
            if is_mutable || self.has_view(ty) {
                self.needs_unsafe_for_global(&variable.text, variable.span);
            }
            place.steps.push((Step::Deref(variable.span), ty));
        }
        for step in steps {
            if matches!(step, StepRef::Index(_)) {
                self.finds_type(place.span, place.ty());
            }
            if let (Type::Loan(_, false), true) = (place.ty(), changes) {
                self.cannot_change(place.ty(), place.span);
                return None;
            }
            let (step, span) = match step {
                StepRef::Field(name) if name.text == MARKER => {
                    self.complete_value(place.ty(), true);
                    return None;
                }
                StepRef::Deref(span) => {
                    let ty = self.pointee(place.ty(), span)?;
                    ((Step::Deref(span), ty), span)
                }
                StepRef::Field(name) => {
                    if let Some(pointee) = self.pointed_struct(place.ty()) {
                        self.uses_pointee(place.ty(), name.span);
                        place.steps.push((Step::Deref(place.span), pointee));
                    } else if let Type::Class(id) | Type::Optional(id) = place.ty() {
                        place
                            .steps
                            .push((Step::Deref(place.span), Type::Struct(id)));
                    }
                    let (index, ty) = self.field_of(place.ty(), name)?;
                    ((Step::Field(index), ty), name.span)
                }
                StepRef::Index(index) if matches!(place.ty(), Type::Map(_)) => {
                    let Type::Map(id) = place.ty() else {
                        unreachable!("the pattern tells that it is a map");
                    };
                    let (key, value) = self.maps[id.0];
                    let found = self.key(index, key);
                    ((Step::Key(found?), value), index.span)
                }
                StepRef::Index(index) if self.is_tuple(place.ty()) => {
                    let (field, ty) = self.tuple_index(place.ty(), index)?;
                    ((Step::Field(field), ty), index.span)
                }
                StepRef::Index(index) => {
                    let ty = self.element_of(place.ty(), place.span);
                    let found = self.index(index);
                    ((Step::Index(found?), ty?), index.span)
                }
            };
            place.steps.push(step);
            place.span = place.span.to(span);
        }
        Some(place)
    }
}
