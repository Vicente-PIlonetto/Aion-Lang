//! `type_name(value)` and `for field in fields(value)`, which the compiler resolves.

use super::*;

pub(super) const TYPE_NAME: &str = "type_name";
pub(super) const FIELDS: &str = "fields";
pub(super) const BUILD: &str = "build";
/// The variable that keeps what `build` reads from. No program can have a name with a space.
const SOURCE: &str = " source";
pub(super) const FIELD_NAME: &str = "name";
pub(super) const FIELD_VALUE: &str = "value";

/// The field that the variable of a `for` stands for in one round.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct FieldOf {
    /// The variable with the whole value.
    whole: LocalId,
    ty: Type,
    index: usize,
}

/// One round of `for field in fields(...)`. The variables that it declares have their own types
/// in each.
pub(super) struct Round<'a> {
    /// Which one it is, the same whenever the body is checked again.
    at: String,
    /// The variables that were there before it.
    outside: HashSet<&'a str>,
}

/// The name of a variable from what `Checker::name_in_round` gave.
pub(super) fn without_round(name: &str) -> &str {
    name.split(' ').next().unwrap_or(name)
}

impl<'a> Checker<'a> {
    /// What tells a variable from those of the same name in other rounds.
    pub(super) fn name_in_round(&self, name: &str) -> String {
        let inside = self
            .rounds
            .iter()
            .rposition(|round| !round.outside.contains(name));
        let rounds = &self.rounds[..inside.map_or(0, |inside| inside + 1)];
        rounds
            .iter()
            .fold(name.to_string(), |name, round| name + " " + &round.at)
    }

    /// Checks `type_name(value)`. The value is still evaluated if that does anything.
    pub(super) fn type_name(
        &mut self,
        args: &[ast::Arg],
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        let value = self.arguments(args, &[]).into_iter().next().flatten();
        self.expect_args(TYPE_NAME, 1, args.len(), span)?;
        let name = value.as_ref().map(|value| self.show(value.ty));
        let name = hir::ExprKind::Str(name.unwrap_or_default());
        let mut does_something = false;
        if let Some(value) = &value {
            value.visit(&mut |expr| {
                use hir::ExprKind::{Bool, Convert, Deref, Field, Float, Int, Local, Str};
                does_something |= !matches!(
                    expr.kind,
                    Bool(_)
                        | Convert(_)
                        | Deref(_)
                        | Field(..)
                        | Float(_)
                        | Int(_)
                        | Local(_)
                        | Str(_)
                );
            });
        }
        let Some(value) = value.filter(|_| does_something) else {
            return Some((name, Type::String));
        };
        let name = hir::Expr {
            kind: name,
            ty: Type::String,
            span,
        };
        let statements = vec![hir::Stmt::Expr(value)];
        Some((hir::ExprKind::Do(statements, Box::new(name)), Type::String))
    }

    /// Whether the code here can use all fields of a struct, and other files cannot. A function
    /// that gets such a type from here can then make values of it with `build`.
    pub(super) fn shares_hidden(&self, ty: Type) -> bool {
        let Type::Struct(id) = ty else { return false };
        let mut hidden = self.structs[id.0].fields.iter();
        let has_hidden = hidden.any(|field| !matches!(field.access, ast::Access::Public));
        has_hidden && self.can_build(id)
    }

    fn can_build(&self, id: StructId) -> bool {
        let ty = self.struct_type(id);
        let mut given = self.type_arguments.iter();
        let is_shared = self.shares_fields && given.any(|(_, given)| *given == Some(ty));
        let mut fields = self.structs[id.0].fields.iter();
        is_shared || fields.all(|field| self.can_use(field.access, field.owner))
    }

    /// Checks `build[User](source)`, which makes a struct with what the methods of `source`
    /// give for the name of each field. The method has the name of the type.
    pub(super) fn build(
        &mut self,
        ty: &ast::TypeRef,
        args: &[ast::Arg],
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        let made = self.value_type(ty);
        let source = self.arguments(args, &[]).into_iter().next().flatten();
        self.expect_args(BUILD, 1, args.len(), span)?;
        let (made, source) = (made?, source?);
        let shown = self.show(made);
        let id = match made {
            Type::Struct(id) => Some(id),
            _ => None,
        };
        let id = id.filter(|id| {
            let found = &self.structs[id.0];
            found.variants.is_none() && !found.is_tuple()
        });
        let Some(id) = id else {
            let message = format!("`{BUILD}` makes structs, not `{shown}`");
            self.error(ty.name.span, message);
            return None;
        };
        if !self.can_build(id) {
            let mut fields = self.structs[id.0].fields.iter();
            let hidden = fields.find(|field| !self.can_use(field.access, field.owner));
            let name = hidden.map(|field| field.name.text.clone())?;
            self.diagnostics.push(
                Diagnostic::error(
                    ty.name.span,
                    format!("field `{name}` of `{shown}` is private"),
                )
                .with_help("only the file that declares it can make one, or let others do it"),
            );
            return None;
        }
        let local = self.hidden(source.ty);
        let from = source.span;
        let binding = Binding {
            kind: LocalKind::Loop,
            local: Some((local, source.ty)),
            defined: None,
        };
        let outer = self.scope.insert(SOURCE, binding);
        let fields: Vec<_> = self.structs[id.0]
            .fields
            .iter()
            .map(|field| (field.name.text.clone(), field.ty))
            .collect();
        let mut values = Vec::new();
        let mut is_valid = true;
        for (index, (name, ty)) in fields.into_iter().enumerate() {
            let value = ty.and_then(|ty| self.read_field(&name, ty, from, span));
            is_valid &= value.is_some();
            values.extend(value.map(|value| (index, value)));
        }
        self.scope.remove(SOURCE);
        if let Some(outer) = outer {
            self.scope.insert(SOURCE, outer);
        }
        if !is_valid {
            return None;
        }
        let keep = hir::Stmt::Store {
            local,
            path: Vec::new(),
            value: source,
        };
        let whole = hir::Expr {
            kind: hir::ExprKind::Struct(values),
            ty: made,
            span,
        };
        Some((hir::ExprKind::Do(vec![keep], Box::new(whole)), made))
    }

    /// The value for a field, from the method with the name of its type.
    fn read_field(&mut self, name: &str, ty: Type, from: Span, span: Span) -> Option<hir::Expr> {
        let method = match ty {
            Type::Int(_) => "int",
            Type::Float(_) => "float",
            Type::Decimal => "decimal",
            Type::Bool => "bool",
            Type::String => "string",
            _ => {
                let shown = self.show(ty);
                let message = format!("`{BUILD}` cannot read a `{shown}`");
                let help = format!("field `{name}` can be a number, a `bool` or a string");
                self.diagnostics
                    .push(Diagnostic::error(span, message).with_help(help));
                return None;
            }
        };
        let base = ast::Expr {
            kind: ast::ExprKind::Name(SOURCE.to_string()),
            span: from,
        };
        let callee = ast::Name {
            text: method.to_string(),
            span,
        };
        let arg = ast::Arg {
            name: None,
            value: ast::Expr {
                kind: ast::ExprKind::Str(name.to_string()),
                span,
            },
        };
        let errors = self.diagnostics.len();
        let called = self.method(&base, &callee, &[arg], span, Some(ty));
        for error in &mut self.diagnostics[errors..] {
            error.help = Some(format!("it is needed for the field `{name}`"));
        }
        let (kind, found) = called?;
        let value = hir::Expr {
            kind,
            ty: found,
            span,
        };
        if matches!(
            (found, ty),
            (Type::Int(_), Type::Int(_)) | (Type::Float(_), Type::Float(_))
        ) {
            // It panics if the number does not fit.
            return Some(super::as_number(value, ty));
        }
        self.expect(Some(value), Some(ty))
    }

    /// The arguments of `fields(...)`, unless the program has a `fields` of its own.
    pub(super) fn fields_call<'e>(&self, expr: &'e ast::Expr) -> Option<&'e [ast::Arg]> {
        match &expr.kind {
            ast::ExprKind::Call {
                path, callee, args, ..
            } if path.is_empty()
                && callee.text == FIELDS
                && !self.scope.contains_key(FIELDS)
                && self.item_named(FIELDS).is_none() =>
            {
                Some(args)
            }
            _ => None,
        }
    }

    /// Checks `for field in fields(value)`. The body is checked once for each field, as its
    /// value has another type in each round, and the statements follow each other.
    pub(super) fn for_fields(
        &mut self,
        name: &'a ast::Name,
        args: &[ast::Arg],
        span: Span,
        body: Rounds<'_, 'a>,
    ) -> Option<hir::Stmt> {
        // These are for each round, and not for a loop in the value.
        let label = self.label.take();
        let has_else = std::mem::take(&mut self.has_else);
        let first = self.locals.len();
        let value = self.arguments(args, &[]).into_iter().next().flatten();
        let has_one = self.expect_args(FIELDS, 1, args.len(), span);
        let found = value.and_then(|value| Some((self.fields_in(&value)?, value)));
        let (indexes, value) = found.unzip();

        // A `break` leaves what is around all rounds, which is there already with an `else`.
        if !has_else {
            self.enter(LoopKind::WithElse);
        }
        let is_new = !self.is_declared(&name.text);
        let whole = value
            .as_ref()
            .map(|value| (self.hidden(value.ty), value.ty));
        let known = self.known.iter().filter(|(_, known)| known.is_some());
        let mut outside: HashSet<_> = known.map(|(name, _)| *name).collect();
        outside.extend(self.scope.keys());
        outside.insert(&name.text);
        let mut rounds = Vec::new();
        let mut is_valid = true;
        let fields = whole.zip(indexes.filter(|indexes| !indexes.is_empty()));
        if let Some(((whole, ty), indexes)) = fields {
            for index in indexes {
                self.label = label;
                self.has_else = true;
                let errors = self.diagnostics.len();
                let field = FieldOf { whole, ty, index };
                self.declare(name, LocalKind::Field(field), None);
                self.rounds.push(Round {
                    at: format!("{}.{index}", name.span.start),
                    outside: outside.clone(),
                });
                let body = body(self);
                self.rounds.pop();
                if is_new {
                    self.leave(name.text.as_str());
                }
                // What a round declares can have another type in the next one.
                for (name, known) in &mut self.known {
                    if !outside.contains(name) {
                        *known = None;
                    }
                }
                if self.diagnostics.len() > errors {
                    // The others would mostly say the same.
                    self.explain_field(&name.text, field, errors);
                    is_valid = false;
                    break;
                }
                // A loop with one round, which `continue` ends.
                let number = |number| hir::Expr {
                    kind: hir::ExprKind::Int(number),
                    ty: Type::INT,
                    span,
                };
                rounds.push(hir::Stmt::For {
                    variable: self.hidden(Type::INT),
                    start: number(0),
                    end: number(0),
                    inclusive: true,
                    body,
                });
            }
        } else {
            // Its mistakes that do not depend on the fields are still found.
            self.label = label;
            self.has_else = true;
            self.declare(name, LocalKind::Loop, None);
            body(self);
            if is_new {
                self.leave(name.text.as_str());
            }
        }
        self.has_else = has_else;
        self.label = label;
        if !has_else {
            self.loops.pop();
        }
        has_one?;
        let (local, _) = whole?;
        if !is_valid {
            return None;
        }
        rounds.insert(
            0,
            hir::Stmt::Store {
                local,
                path: Vec::new(),
                value: value?,
            },
        );
        let release = self.release_from(first);
        let mut statements = if has_else {
            rounds
        } else {
            vec![once(rounds, true)]
        };
        statements.extend(release);
        Some(hir::Stmt::Block(statements))
    }

    /// The indexes of the fields of a value that the code here can use.
    fn fields_in(&mut self, value: &hir::Expr) -> Option<Vec<usize>> {
        let id = match value.ty {
            Type::Struct(id) | Type::Class(id) | Type::Optional(id) => Some(id),
            _ => None,
        };
        let id = id.filter(|id| {
            let found = &self.structs[id.0];
            found.variants.is_none() && !found.is_tuple()
        });
        let shown = self.show(value.ty);
        let Some(id) = id else {
            let message = format!("`{shown}` has no fields");
            let help = "`fields` takes a struct or an object of a class";
            self.diagnostics
                .push(Diagnostic::error(value.span, message).with_help(help));
            return None;
        };
        let fields = &self.structs[id.0].fields;
        let usable = fields.iter().enumerate();
        let usable = usable.filter(|(_, field)| self.can_use(field.access, field.owner));
        let usable: Vec<_> = usable.map(|(index, _)| index).collect();
        if usable.is_empty() && !fields.is_empty() {
            let message = format!("no field of `{shown}` can be used here");
            let help = "write `public` before those that other files may see";
            self.diagnostics
                .push(Diagnostic::error(value.span, message).with_help(help));
            return None;
        }
        Some(usable)
    }

    /// Adds the field to the errors of its round.
    fn explain_field(&mut self, variable: &str, field: FieldOf, first: usize) {
        let Some((name, ty)) = self.field_info(field) else {
            return;
        };
        let mut here = format!("here `{variable}.name` is `{name}`");
        if let Some(ty) = ty {
            here += &format!(", of type `{}`", self.show(ty));
        }
        for error in &mut self.diagnostics[first..] {
            error.help = Some(match error.help.take() {
                Some(help) => format!("{help} ({here})"),
                None => here.clone(),
            });
        }
    }

    fn field_info(&self, field: FieldOf) -> Option<(String, Option<Type>)> {
        let (Type::Struct(id) | Type::Class(id) | Type::Optional(id)) = field.ty else {
            return None;
        };
        let found = &self.structs[id.0].fields[field.index];
        Some((found.name.text.clone(), found.ty))
    }

    pub(super) fn type_of_field(&self, field: FieldOf) -> Option<Type> {
        self.field_info(field)?.1
    }

    /// The field that a variable stands for.
    pub(super) fn field_named(&self, variable: &str) -> Option<FieldOf> {
        match self.scope.get(variable)?.kind {
            LocalKind::Field(field) => Some(field),
            _ => None,
        }
    }

    /// Checks `field.name` and `field.value`.
    pub(super) fn part_of_field(
        &mut self,
        field: FieldOf,
        part: &ast::Name,
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        let (name, ty) = self.field_info(field)?;
        match part.text.as_str() {
            FIELD_NAME => return Some((hir::ExprKind::Str(name), Type::String)),
            FIELD_VALUE => {}
            text => {
                let message = format!("a field has a `name` and a `value`, but no `{text}`");
                self.error(part.span, message);
                return None;
            }
        }
        let mut whole = hir::Expr {
            kind: hir::ExprKind::Local(field.whole),
            ty: field.ty,
            span,
        };
        if let Type::Class(id) | Type::Optional(id) = field.ty {
            whole = hir::Expr {
                kind: hir::ExprKind::Deref(Box::new(whole)),
                ty: Type::Struct(id),
                span,
            };
        }
        Some((hir::ExprKind::Field(Box::new(whole), field.index), ty?))
    }

    /// Reports the use of the variable itself.
    pub(super) fn field_alone(&mut self, name: &str, span: Span) {
        let message = format!("`{name}` is a field, and not a value");
        let help = format!("write `{name}.name` or `{name}.value`");
        self.diagnostics
            .push(Diagnostic::error(span, message).with_help(help));
    }
}
