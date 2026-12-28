//! Structs and enums that take types, as in `struct Box[T]`. Each combination of types
//! makes a version of them, a struct like any other. Also finds the types that a call
//! leaves out.

use std::collections::HashMap;

use super::classes::Base;
use super::interfaces::Interface;
use super::items::{Item, Size, Struct};
use super::objects::{INIT, NOWHERE};
use super::uses::Meaning;
use super::{Checker, literal_type};
use crate::hir::{self, InterfaceId, StructId, Type};
use isimud_ast as ast;
use isimud_diagnostics::{Diagnostic, Span};

/// Types that hold themselves inside other types would otherwise make versions without end.
const MAX_VERSIONS: usize = 1000;

/// How many names of types a type can have in it, for the same reason.
const MAX_NAMES: usize = 1000;

/// How many versions can wait for the bounds of others to be checked, for the same reason.
const MAX_BOUNDS: usize = 50;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct TemplateId(pub usize);

#[derive(Clone, Copy)]
pub(super) enum Declaration<'a> {
    Struct(&'a ast::Struct),
    Enum(&'a ast::Enum),
    Interface(&'a ast::Interface),
}

impl<'a> Declaration<'a> {
    pub fn name(self) -> &'a ast::Name {
        match self {
            Self::Struct(declaration) => &declaration.name,
            Self::Enum(declaration) => &declaration.name,
            Self::Interface(declaration) => &declaration.name,
        }
    }

    pub fn types(self) -> &'a [ast::Name] {
        match self {
            Self::Struct(declaration) => &declaration.types,
            Self::Enum(declaration) => &declaration.types,
            Self::Interface(declaration) => &declaration.types,
        }
    }

    pub fn bounds(self) -> &'a [ast::Bound] {
        match self {
            Self::Struct(declaration) => &declaration.bounds,
            Self::Enum(declaration) => &declaration.bounds,
            Self::Interface(declaration) => &declaration.bounds,
        }
    }

    pub fn is_public(self) -> bool {
        match self {
            Self::Struct(declaration) => declaration.is_public,
            Self::Enum(declaration) => declaration.is_public,
            Self::Interface(declaration) => declaration.is_public,
        }
    }

    pub fn is_abstract(self) -> bool {
        matches!(self, Self::Struct(declaration) if declaration.is_abstract)
    }

    pub fn noun(self) -> &'static str {
        match self {
            Self::Struct(declaration) if declaration.is_class => "class",
            Self::Struct(_) => "struct",
            Self::Enum(_) => "enum",
            Self::Interface(_) => "interface",
        }
    }
}

pub(super) struct Template<'a> {
    pub module: usize,
    pub declaration: Declaration<'a>,
    versions: HashMap<Vec<Type>, Type>,
    has_too_many: bool,
}

/// What the names of types mean while something that takes them is checked. `None` is for
/// a type that is not known.
pub(super) type Arguments<'a> = Vec<(&'a str, Option<Type>)>;

/// The types that a call leaves out, and its arguments, already checked.
pub(super) struct Inferred {
    pub types: Vec<Type>,
    pub values: Vec<Option<hir::Expr>>,
}

/// The type of a value of a call, as written.
#[derive(Clone)]
pub(super) struct Param<'a> {
    pub written: &'a ast::TypeRef,
    /// The classes that lead to the one where it is written, if it is inherited.
    pub path: Vec<Base<'a>>,
}

impl<'a> From<&'a ast::TypeRef> for Param<'a> {
    fn from(written: &'a ast::TypeRef) -> Self {
        Self {
            written,
            path: Vec::new(),
        }
    }
}

/// Something that takes types, for a call that leaves them out.
pub(super) struct Taker<'a, 'w> {
    pub module: usize,
    pub name: &'w str,
    pub types: &'a [ast::Name],
    /// The type of each value of the call, `None` if it is left out.
    pub params: Vec<Option<Param<'a>>>,
    /// The types that are known, if any.
    pub given: Vec<Option<Type>>,
    /// Those that the place of the call calls for. They only decide what the values do not.
    pub hints: Vec<Option<Type>>,
}

impl<'a> Checker<'a> {
    pub(super) fn declare_template(&mut self, declaration: Declaration<'a>) -> Item {
        self.check_type_names(declaration.types());
        self.templates.push(Template {
            module: self.module,
            declaration,
            versions: HashMap::new(),
            has_too_many: false,
        });
        Item::Template(TemplateId(self.templates.len() - 1))
    }

    /// Checks the names of the types that something takes.
    pub(super) fn check_type_names(&mut self, names: &'a [ast::Name]) {
        for (index, name) in names.iter().enumerate() {
            let text = &name.text;
            if self.basic_type(text).is_some() {
                self.type_name_reused(name);
            } else if names[..index].iter().any(|other| other.text == *text) {
                self.error(name.span, format!("type `{text}` is already declared"));
            }
        }
    }

    /// Checks what does not depend on the types, even if nothing uses a template.
    pub(super) fn check_templates(&mut self) {
        for index in 0..self.templates.len() {
            let Template {
                module,
                declaration,
                ..
            } = self.templates[index];
            self.module = module;
            let names = declaration.types().iter();
            self.type_arguments = names.map(|name| (name.text.as_str(), None)).collect();
            match declaration {
                Declaration::Struct(declaration) => drop(self.fields(declaration)),
                Declaration::Enum(declaration) => drop(self.variants(declaration)),
                Declaration::Interface(_) => {}
            }
            self.check_bounds(declaration.bounds());
            self.type_arguments.clear();
            let errors = self.diagnostics.drain(..);
            self.reported.extend(errors.map(|error| (module, error)));
        }
    }

    /// The version of a template for these types, which may be new.
    pub(super) fn instantiate(
        &mut self,
        id: TemplateId,
        types: Vec<Type>,
        span: Span,
    ) -> Option<Type> {
        if self.has_fields {
            // Also for a version that exists, as the bound itself can have made it.
            self.fits_bounds(id, &types, span)?;
        }
        let template = &self.templates[id.0];
        if let Some(&version) = template.versions.get(&types) {
            return Some(version);
        }
        let weight = types
            .iter()
            .fold(1usize, |sum, ty| sum.saturating_add(self.weight(*ty)));
        if template.versions.len() == MAX_VERSIONS || weight > MAX_NAMES {
            // Once is enough, as each version would repeat it.
            if !std::mem::replace(&mut self.templates[id.0].has_too_many, true) {
                let name = &self.templates[id.0].declaration.name().text;
                let message = format!("`{name}` is used with too many combinations of types");
                let error = Diagnostic::error(span, message)
                    .with_help("each one seems to need another, without end");
                self.reported.push((self.module, error));
            }
            return None;
        }
        if !self.has_fields {
            let waiting = (self.module, span, id, types.clone());
            self.unchecked_bounds.push(waiting);
        }
        let template = &self.templates[id.0];
        if let Declaration::Interface(declaration) = template.declaration {
            let version = Type::Interface(InterfaceId(self.interfaces.len()));
            self.interfaces.push(Interface {
                module: template.module,
                declaration,
                arguments: types.clone(),
                weight,
            });
            self.templates[id.0].versions.insert(types, version);
            return Some(version);
        }
        let version = StructId(self.structs.len());
        self.structs.push(Struct {
            module: template.module,
            is_public: template.declaration.is_public(),
            name: template.declaration.name(),
            fields: Vec::new(),
            variants: matches!(template.declaration, Declaration::Enum(_)).then(Vec::new),
            size: Size::Unknown,
            is_class: template.declaration.noun() == "class",
            is_abstract: template.declaration.is_abstract(),
            base: None,
            has_inherited: false,
            interfaces: Vec::new(),
            drops: Vec::new(),
            template: Some(id),
            arguments: types.clone(),
            weight,
        });
        let ty = self.struct_type(version);
        self.templates[id.0].versions.insert(types, ty);
        self.unresolved.push(version);
        // Until all items are declared, and while others are resolved, it has to wait.
        if self.has_fields {
            self.finish_structs();
        }
        Some(ty)
    }

    /// Checks what the types that something takes have to be, as far as they are known.
    pub(super) fn check_bounds(&mut self, bounds: &'a [ast::Bound]) {
        for bound in bounds {
            let written = &bound.wanted;
            let found = self.resolve_type(written);
            let is_template = self
                .item_written(written)
                .is_some_and(|item| self.is_interface(item) || self.class_named(written).is_some());
            if matches!(found, Some(Type::Interface(_) | Type::Class(_)))
                || found.is_none() && is_template
            {
                continue;
            }
            let name = &written.name.text;
            let is_taken = self.type_arguments.iter().any(|(other, _)| other == name);
            if found.is_some() || is_taken {
                let message = format!("`{}` has to be an interface or a class here", written);
                self.diagnostics.push(
                    Diagnostic::error(written.name.span, message)
                        .with_help("name what the type has to have, as in `[T: Named]`"),
                );
            }
        }
    }

    /// Whether the types for a version of a template are what it asks for. Reports it if not.
    fn fits_bounds(&mut self, id: TemplateId, types: &[Type], span: Span) -> Option<()> {
        let Template {
            module,
            declaration,
            ..
        } = self.templates[id.0];
        let version = (id, types.to_vec());
        if declaration.bounds().is_empty() || self.open_bounds.contains(&version) {
            return Some(());
        }
        if self.open_bounds.len() == MAX_BOUNDS {
            let name = &declaration.name().text;
            let message = format!("the types that `{name}` takes need others without end");
            let error = Diagnostic::error(declaration.bounds()[0].wanted.name.span, message);
            self.report_once(module, error);
            return None;
        }
        self.open_bounds.push(version);
        let name = &declaration.name().text;
        let names = declaration.types();
        let found = self.have_bounds(module, name, names, declaration.bounds(), types, span);
        self.open_bounds.pop();
        found
    }

    /// The same for anything that takes types.
    pub(super) fn have_bounds(
        &mut self,
        module: usize,
        name: &str,
        names: &'a [ast::Name],
        bounds: &'a [ast::Bound],
        types: &[Type],
        span: Span,
    ) -> Option<()> {
        for bound in bounds {
            let known = names.iter().zip(types);
            let known = known.map(|(name, ty)| (name.text.as_str(), Some(*ty)));
            let known: Arguments = known.collect();
            let mut given = names.iter().zip(types);
            let given = given.find(|(name, _)| name.text == bound.name.text);
            // What is wrong was reported where it is declared.
            let (_, &ty) = given?;
            let wanted = self.type_in(module, known, &bound.wanted)?;
            if ty == wanted || self.fits_in(ty, wanted) {
                continue;
            }
            let (own, wanted_name) = (self.show(ty), self.show(wanted));
            let taken = &bound.name.text;
            let error = if let Type::Interface(interface) = wanted {
                let message = format!(
                    "`{own}` does not have the interface `{wanted_name}`, which `{taken}` of `{name}` needs"
                );
                let error = Diagnostic::error(span, message);
                match ty {
                    Type::Struct(id) if self.structs[id.0].is_tuple() => error,
                    Type::Struct(_) | Type::Class(_) => {
                        error.with_help(self.lacks_interface(interface, ty))
                    }
                    _ => error,
                }
            } else {
                let message = format!(
                    "`{own}` does not extend the class `{wanted_name}`, which `{taken}` of `{name}` needs"
                );
                Diagnostic::error(span, message)
            };
            self.diagnostics.push(error);
            return None;
        }
        Some(())
    }

    /// How many names of types a type has in it.
    pub(super) fn weight(&self, ty: Type) -> usize {
        let inner = match ty {
            Type::Struct(id) | Type::Class(id) | Type::Optional(id) => {
                return self.structs[id.0].weight;
            }
            Type::Interface(id) => return self.interfaces[id.0].weight,
            Type::Map(id) => self.maps[id.0].1,
            Type::List(id) => self.lists[id.0],
            Type::Pointer(id) => self.pointers[id.0],
            Type::Array(id) => self.arrays[id.0].0,
            Type::View(id) => self.views[id.0],
            Type::Owner(held) | Type::Loan(held, _) => held.like(),
            Type::Sync(id) => self.syncs[id.0].1,
            Type::Function(id) | Type::Closure(id) => {
                let (params, result) = &self.callables[id.0];
                let types = params.iter().chain([result]);
                return types.fold(1, |sum, ty| sum.saturating_add(self.weight(*ty)));
            }
            _ => return 1,
        };
        self.weight(inner).saturating_add(1)
    }

    /// Resolves the fields of the versions that have none yet, and checks what depends on
    /// the fields of all structs.
    pub(super) fn finish_structs(&mut self) {
        self.has_fields = false;
        let module = self.module;
        let arguments = std::mem::take(&mut self.type_arguments);
        let outside = std::mem::take(&mut self.diagnostics);
        while let Some(id) = self.unresolved.pop() {
            let found = &self.structs[id.0];
            let Some(template) = found.template else {
                continue;
            };
            let declaration = self.templates[template.0].declaration;
            self.module = found.module;
            let types = found.arguments.iter().copied().map(Some);
            let names = declaration.types().iter().map(|name| name.text.as_str());
            self.type_arguments = names.zip(types).collect();
            match declaration {
                Declaration::Struct(declaration) => {
                    self.structs[id.0].fields = self.fields(declaration);
                    self.extend_version(id, &declaration.interfaces);
                }
                Declaration::Enum(declaration) => {
                    let (fields, variants) = self.variants(declaration);
                    self.structs[id.0].fields = fields;
                    self.structs[id.0].variants = Some(variants);
                    self.extend_version(id, &declaration.interfaces);
                }
                Declaration::Interface(_) => {}
            }
            for error in std::mem::take(&mut self.diagnostics) {
                self.report_in_struct(id, error);
            }
        }
        self.type_arguments.clear();
        self.inherit_fields();
        for index in 0..self.structs.len() {
            self.size_of(StructId(index), 0);
        }
        self.has_fields = true;
        for (module, span, id, types) in std::mem::take(&mut self.unchecked_bounds) {
            self.module = module;
            self.fits_bounds(id, &types, span);
            for error in std::mem::take(&mut self.diagnostics) {
                self.report_once(module, error);
            }
        }
        for (module, span, ty) in std::mem::take(&mut self.unchecked_pointers) {
            self.module = module;
            self.check_pointee(ty, span);
            for error in std::mem::take(&mut self.diagnostics) {
                self.report_once(module, error);
            }
        }
        for (module, span, ty) in std::mem::take(&mut self.unchecked_holders) {
            self.module = module;
            self.check_holder(ty, span);
            for error in std::mem::take(&mut self.diagnostics) {
                self.report_once(module, error);
            }
        }
        if self.has_owners {
            for index in 0..self.structs.len() {
                let found = &self.structs[index];
                if !found.is_tuple() {
                    self.module = found.module;
                    let span = found.name.span;
                    self.check_holder(self.struct_type(StructId(index)), span);
                }
                for error in std::mem::take(&mut self.diagnostics) {
                    self.report_once(self.module, error);
                }
            }
        }
        self.module = module;
        self.type_arguments = arguments;
        self.diagnostics = outside;
    }

    /// Reports an error unless there is one at the same place, which another version or
    /// what does not depend on the types has shown.
    pub(super) fn report_once(&mut self, module: usize, error: Diagnostic) {
        let mut reported = self.reported.iter();
        if !reported.any(|(other, found)| *other == module && found.span == error.span) {
            self.reported.push((module, error));
        }
    }

    /// Reports an error in the declaration of a struct.
    pub(super) fn report_in_struct(&mut self, id: StructId, mut error: Diagnostic) {
        let found = &self.structs[id.0];
        let module = found.module;
        let Some(template) = found.template else {
            self.reported.push((module, error));
            return;
        };
        let names = self.templates[template.0].declaration.types();
        let names = names.iter().zip(&found.arguments);
        let names = names.map(|(name, ty)| (name.text.as_str(), *ty)).collect();
        self.explain(&mut error, names);
        self.report_once(module, error);
    }

    /// Adds to an error what some names are in this version.
    pub(super) fn explain(&self, error: &mut Diagnostic, names: Vec<(&str, Type)>) {
        let names = names
            .iter()
            .map(|(name, ty)| format!("`{name}` is `{}`", self.show(*ty)));
        let mut names: Vec<_> = names.collect();
        let last = names.pop().unwrap_or_default();
        let names = if names.is_empty() {
            last
        } else {
            format!("{} and {last}", names.join(", "))
        };
        error.help = Some(match error.help.take() {
            Some(help) => format!("{help} (here {names})"),
            None => format!("here {names}"),
        });
    }

    /// Resolves the types in brackets after a name, if there are as many as it takes.
    pub(super) fn given_types(
        &mut self,
        name: &ast::Name,
        names: &[ast::Name],
        written: &[ast::TypeRef],
    ) -> Option<Vec<Type>> {
        let types: Vec<_> = written.iter().map(|ty| self.value_type(ty)).collect();
        if names.len() == written.len() {
            return types.into_iter().collect();
        }
        let text = &name.text;
        let example: Vec<_> = names
            .iter()
            .map(|_| self.show(self.default_int()))
            .collect();
        let example = format!("as in `{text}[{}]`", example.join(", "));
        let error = if written.is_empty() {
            let shown: Vec<_> = names.iter().map(|name| name.text.as_str()).collect();
            let noun = if names.len() == 1 { "type" } else { "types" };
            Diagnostic::error(
                name.span,
                format!("`{text}` needs the {noun} for `{}`", shown.join(", ")),
            )
            .with_help(
                format!("write them in brackets, {example}")
                    .replace("them", if names.len() == 1 { "it" } else { "them" }),
            )
        } else {
            let noun = if names.len() == 1 { "type" } else { "types" };
            let verb = if written.len() == 1 { "was" } else { "were" };
            let message = format!(
                "`{text}` takes {} {noun}, but {} {verb} given",
                names.len(),
                written.len()
            );
            Diagnostic::error(name.span, message).with_help(example)
        };
        self.diagnostics.push(error);
        None
    }

    /// Resolves a type written in `module`, where names of types mean `arguments`. Errors
    /// are left for the version of the function or struct.
    pub(super) fn type_in(
        &mut self,
        module: usize,
        arguments: Arguments<'a>,
        written: &ast::TypeRef,
    ) -> Option<Type> {
        let outside = std::mem::replace(&mut self.module, module);
        let known = std::mem::replace(&mut self.type_arguments, arguments);
        let errors = self.diagnostics.len();
        let ty = self.value_type(written);
        self.diagnostics.truncate(errors);
        self.type_arguments = known;
        self.module = outside;
        ty
    }

    /// Finds the types that a call leaves out from its values. What only the place of the
    /// call tells comes last, since a conversion may be around it.
    pub(super) fn infer(
        &mut self,
        taker: Taker<'a, '_>,
        args: &[&ast::Expr],
        span: Span,
    ) -> Option<Inferred> {
        let Taker {
            module,
            name,
            types,
            params,
            given,
            hints,
        } = taker;
        let mut found = given;
        let mut values: Vec<Option<hir::Expr>> = args.iter().map(|_| None).collect();
        // A literal takes the type that the other values decide.
        let is_high = self.is_high();
        // Functions come last, as the other values tell the types of their parameters.
        let round_of = |arg: &&ast::Expr| match &arg.kind {
            ast::ExprKind::Function(_) => 2,
            ast::ExprKind::Name(name) if !self.scope.contains_key(name.as_str()) => 2,
            _ => usize::from(adapts(arg, is_high)),
        };
        let rounds: Vec<_> = args.iter().map(round_of).collect();
        for round in 0..3 {
            for (index, arg) in args.iter().enumerate() {
                if rounds[index] != round {
                    continue;
                }
                let param = params.get(index).and_then(Option::as_ref);
                // The parameters of a function can be known before what it gives.
                if let Some(param) = param.filter(|param| {
                    param.written.shape == ast::Shape::Function
                        && self.modules[module].program.level != ast::Level::Low
                }) {
                    let mut wanted = Vec::new();
                    for written in &param.written.params {
                        let path = param.path.clone();
                        let known = found.iter().zip(&hints).map(|(ty, hint)| ty.or(*hint));
                        let part = Param { written, path };
                        wanted.push(self.type_of_param(module, types, known.collect(), &part));
                    }
                    if let Some(value) = self.function_argument(arg, &wanted) {
                        if let Some(value) = &value {
                            let written = param.written;
                            self.learn(types, &param.path, written, value.ty, &mut found);
                        }
                        values[index] = value;
                        continue;
                    }
                }
                let wanted = param.and_then(|param| {
                    let known = found.iter().zip(&hints).map(|(ty, hint)| ty.or(*hint));
                    self.type_of_param(module, types, known.collect(), param)
                });
                let value = self.expr(arg, wanted);
                if let (Some(param), Some(value)) = (param, &value) {
                    self.learn(types, &param.path, param.written, value.ty, &mut found);
                }
                values[index] = value;
            }
        }
        for (ty, hint) in found.iter_mut().zip(hints) {
            *ty = ty.or(hint);
        }
        if let Some(index) = found.iter().position(Option::is_none) {
            if values.iter().all(Option::is_some) {
                let missing = &types[index].text;
                let example = self.show(self.default_int());
                let example = vec![example; types.len()].join(", ");
                let message = format!("nothing tells the type `{missing}` of `{name}`");
                let example = match name.split_once('.') {
                    Some((owner, function)) => format!("{owner}[{example}].{function}"),
                    None => format!("{name}[{example}]"),
                };
                self.diagnostics.push(
                    Diagnostic::error(span, message)
                        .with_help(format!("write it, as in `{example}`")),
                );
            }
            return None;
        }
        let types = found.into_iter().collect::<Option<Vec<_>>>()?;
        Some(Inferred { types, values })
    }

    /// The type of a value of a call, with what is known about the types it takes.
    fn type_of_param(
        &mut self,
        mut module: usize,
        types: &'a [ast::Name],
        mut known: Vec<Option<Type>>,
        param: &Param<'a>,
    ) -> Option<Type> {
        let arguments = |types: &'a [ast::Name], known: Vec<Option<Type>>| {
            let names = types.iter().map(|name| name.text.as_str());
            names.zip(known).collect::<Arguments>()
        };
        let mut names = types;
        for base in &param.path {
            let given = base.written.args.iter();
            known = given
                .map(|written| self.type_in(module, arguments(names, known.clone()), written))
                .collect();
            (module, names) = (base.key.0, base.types);
        }
        self.type_in(module, arguments(names, known), param.written)
    }

    /// Like `unify`, for a type that is written in a class which `path` leads to.
    fn learn(
        &self,
        names: &[ast::Name],
        path: &[Base],
        written: &ast::TypeRef,
        ty: Type,
        found: &mut [Option<Type>],
    ) {
        let [base, rest @ ..] = path else {
            self.unify(names, written, written.pointers, ty, found);
            return;
        };
        let mut inner = vec![None; base.types.len()];
        self.learn(base.types, rest, written, ty, &mut inner);
        for (written, ty) in base.written.args.iter().zip(inner) {
            if let Some(ty) = ty {
                self.unify(names, written, written.pointers, ty, found);
            }
        }
    }

    /// Learns what names of types stand for, from a type as written and what it is.
    /// `pointers` counts the `*` still before it.
    pub(super) fn unify(
        &self,
        names: &[ast::Name],
        written: &ast::TypeRef,
        pointers: usize,
        ty: Type,
        found: &mut [Option<Type>],
    ) {
        let ty = match ty.held() {
            Some(held) if written.holding != ast::Holding::Plain => held.like(),
            _ => ty,
        };
        if pointers > 0 {
            if let Type::Pointer(id) = ty {
                self.unify(names, written, pointers - 1, self.pointers[id.0], found);
            }
            return;
        }
        let is_alone = written.module.is_none() && written.args.is_empty();
        let position = names.iter().position(|name| name.text == written.name.text);
        if let (true, Some(position)) = (is_alone, position) {
            let ty = match ty {
                Type::Optional(id) if written.is_optional => Type::Class(id),
                _ => ty,
            };
            found[position].get_or_insert(ty);
            return;
        }
        let element = written.element.iter().map(|element| &**element);
        let (parts, types): (Vec<&ast::TypeRef>, Vec<Type>) = match (&written.shape, ty) {
            (ast::Shape::Array(_), Type::Array(id)) => {
                (element.collect(), vec![self.arrays[id.0].0])
            }
            (ast::Shape::View, Type::View(id)) => (element.collect(), vec![self.views[id.0]]),
            (ast::Shape::Function, Type::Function(id) | Type::Closure(id)) => {
                let (params, result) = &self.callables[id.0];
                if params.len() != written.params.len() {
                    return;
                }
                let types = params.iter().copied().chain([*result]);
                (
                    written.params.iter().chain(element).collect(),
                    types.collect(),
                )
            }
            (ast::Shape::Tuple, Type::Struct(id)) if self.structs[id.0].is_tuple() => {
                let types = self.structs[id.0].arguments.clone();
                if types.len() != written.args.len() {
                    return;
                }
                (written.args.iter().collect(), types)
            }
            (ast::Shape::Named, Type::List(id)) => {
                (written.args.iter().collect(), vec![self.lists[id.0]])
            }
            (ast::Shape::Named, Type::Sync(id))
                if self.syncs[id.0].0.name() == written.name.text =>
            {
                (written.args.iter().collect(), vec![self.syncs[id.0].1])
            }
            (ast::Shape::Named, Type::Interface(id))
                if self.interfaces[id.0].declaration.name.text == written.name.text =>
            {
                let types = self.interfaces[id.0].arguments.clone();
                (written.args.iter().collect(), types)
            }
            (ast::Shape::Named, Type::Map(id)) => {
                let (key, value) = self.maps[id.0];
                (written.args.iter().collect(), vec![key, value])
            }
            (ast::Shape::Named, Type::Struct(id) | Type::Class(id) | Type::Optional(id)) => {
                // An object also is one of the classes that its own extends.
                let mut current = Some(id);
                while let Some(id) = current {
                    if self.structs[id.0].name.text == written.name.text {
                        break;
                    }
                    for interface in &self.structs[id.0].interfaces {
                        let one = &self.interfaces[interface.0];
                        if one.declaration.name.text == written.name.text {
                            let ty = Type::Interface(*interface);
                            self.unify(names, written, pointers, ty, found);
                            return;
                        }
                    }
                    current = self.structs[id.0].base;
                }
                let Some(id) = current else {
                    return;
                };
                let types = self.structs[id.0].arguments.clone();
                (written.args.iter().collect(), types)
            }
            _ => return,
        };
        for (part, ty) in parts.into_iter().zip(types) {
            self.unify(names, part, part.pointers, ty, found);
        }
    }

    /// The version that the place of a call calls for, if it is of this template.
    fn wanted_version(&self, id: TemplateId, wanted: Option<Type>) -> Option<StructId> {
        match wanted {
            Some(Type::Struct(version) | Type::Class(version) | Type::Optional(version))
                if self.structs[version.0].template == Some(id) =>
            {
                Some(version)
            }
            _ => None,
        }
    }

    /// Checks a call such as `Box(value: 5)`, which leaves out the types.
    pub(super) fn construct_template(
        &mut self,
        id: TemplateId,
        args: &[ast::Arg],
        span: Span,
        wanted: Option<Type>,
    ) -> Option<(hir::ExprKind, Type)> {
        if let Some(version) = self.wanted_version(id, wanted) {
            return self.construct(version, args, None, span);
        }
        let Template {
            module,
            declaration,
            ..
        } = self.templates[id.0];
        let shown = &declaration.name().text;
        let declaration = match declaration {
            Declaration::Struct(declaration) => declaration,
            Declaration::Enum(declaration) => {
                let first = declaration.variants.first();
                let example = first.map_or("...", |variant| &variant.name.text);
                self.needs_variant(shown, example, args, span);
                return None;
            }
            Declaration::Interface(_) => {
                self.not_a_value(shown, args, span);
                return None;
            }
        };
        let owner = (module, shown.as_str());
        let is_class = declaration.is_class;
        if let Some(init) = self.method_by_name(owner, INIT).filter(|_| is_class) {
            let function = self.function_of(init);
            let path = self.path_to(owner, self.declarer(init));
            let taken = path
                .last()
                .map_or(&declaration.types[..], |base| base.types);
            if function.types.len() != taken.len() || !function.takes_self() {
                return None;
            }
            let ordered;
            let args = if args.iter().any(|arg| arg.name.is_some()) {
                ordered = self.in_order(&function.params[1..], shown, args, span)?;
                &ordered
            } else {
                args
            };
            if !self.fits_method(function, shown, args, span) {
                return None;
            }
            let params = function.params.iter().skip(1).take(args.len());
            return self.construct_inferred(
                id,
                &declaration.types,
                params
                    .map(|param| {
                        let written = param.ty.as_ref()?;
                        let path = path.clone();
                        Some(Param { written, path })
                    })
                    .collect(),
                args,
                span,
            );
        }
        // Those of the classes that it extends come first.
        let mut fields: Vec<(&ast::Field, Vec<Base>)> = Vec::new();
        let mut path = self.path_to(owner, NOWHERE);
        while let Some(base) = path.last() {
            let inherited = base.fields.iter().map(|field| (field, path.clone()));
            fields.extend(inherited);
            path.pop();
        }
        fields.extend(declaration.fields.iter().map(|field| (field, Vec::new())));
        let mut params = Vec::new();
        for arg in args {
            let Some(name) = &arg.name else {
                let first = fields.first();
                let example = first.map_or("name", |(field, _)| &field.name.text);
                self.needs_field_name(shown, example, arg.value.span);
                self.unused_arguments(args);
                return None;
            };
            let field = fields.iter().find(|(f, _)| f.name.text == name.text);
            if field.is_none() {
                self.no_field(self.templates[id.0].declaration.noun(), shown, name);
            }
            params.push(field.map(|(field, path)| Param {
                written: &field.ty,
                path: path.clone(),
            }));
        }
        let missing = fields.iter().filter(|(field, _)| {
            let mut names = args.iter().filter_map(|arg| arg.name.as_ref());
            !names.any(|name| name.text == field.name.text)
                && field.default.is_none()
                && !field.ty.is_optional
        });
        let missing: Vec<_> = missing.map(|(field, _)| field.name.text.as_str()).collect();
        let is_unknown = params.iter().any(Option::is_none);
        if !missing.is_empty() || is_unknown {
            if !is_unknown {
                self.missing_fields(shown, &missing, span);
            }
            self.unused_arguments(args);
            return None;
        }
        self.construct_inferred(id, &declaration.types, params, args, span)
    }

    /// Creates a value of the version of a template that the arguments call for.
    fn construct_inferred(
        &mut self,
        id: TemplateId,
        types: &'a [ast::Name],
        params: Vec<Option<Param<'a>>>,
        args: &[ast::Arg],
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        let Template {
            module,
            declaration,
            ..
        } = self.templates[id.0];
        let taker = Taker {
            module,
            name: &declaration.name().text,
            types,
            params,
            given: vec![None; types.len()],
            hints: vec![None; types.len()],
        };
        let values: Vec<_> = args.iter().map(|arg| &arg.value).collect();
        let Inferred { types, values } = self.infer(taker, &values, span)?;
        let (Type::Struct(version) | Type::Class(version)) = self.instantiate(id, types, span)?
        else {
            return None;
        };
        self.construct(version, args, Some(values), span)
    }

    /// Checks `Maybe.Some(5)` or `Maybe.None`, which leave out the types.
    pub(super) fn template_variant(
        &mut self,
        id: TemplateId,
        name: &ast::Name,
        args: Option<&[ast::Arg]>,
        span: Span,
        wanted: Option<Type>,
    ) -> Option<(hir::ExprKind, Type)> {
        let given = args.unwrap_or_default();
        if let Some(version) = self.wanted_version(id, wanted) {
            let Some(index) = self.variant_index(version, name) else {
                self.unused_arguments(given);
                return None;
            };
            return self.create_variant(version, index, args, None, span);
        }
        let Template {
            module,
            declaration,
            ..
        } = self.templates[id.0];
        let shown = &declaration.name().text;
        let Declaration::Enum(declaration) = declaration else {
            let noun = self.templates[id.0].declaration.noun();
            let text = &name.text;
            let message = format!("{noun} `{shown}` has no function or constant `{text}`");
            self.error(name.span, message);
            self.unused_arguments(given);
            return None;
        };
        let mut variants = declaration.variants.iter();
        let Some(index) = variants.position(|variant| variant.name.text == name.text) else {
            let text = &name.text;
            self.error(name.span, format!("enum `{shown}` has no variant `{text}`"));
            self.unused_arguments(given);
            return None;
        };
        self.means(name.span, Meaning::AnyVariant(id, index));
        let variant = &declaration.variants[index];
        if !self.fits_variant(shown, variant, args, span) {
            return None;
        }
        let taker = Taker {
            module,
            name: shown,
            types: &declaration.types,
            params: variant
                .values
                .iter()
                .map(|v| Some((&v.ty).into()))
                .collect(),
            given: vec![None; declaration.types.len()],
            hints: vec![None; declaration.types.len()],
        };
        let values: Vec<_> = given.iter().map(|arg| &arg.value).collect();
        let Inferred { types, values } = self.infer(taker, &values, span)?;
        let (Type::Struct(version) | Type::Class(version)) = self.instantiate(id, types, span)?
        else {
            return None;
        };
        self.create_variant(version, index, args, Some(values), span)
    }

    /// Whether a variant of a template gets as many values as it holds. Reports it if not.
    fn fits_variant(
        &mut self,
        shown: &str,
        variant: &ast::Variant,
        args: Option<&[ast::Arg]>,
        span: Span,
    ) -> bool {
        let count = variant.values.len();
        let name = &variant.name.text;
        let Some(args) = args else {
            if count > 0 {
                let values = variant.values.iter().map(|value| value.name.text.as_str());
                let values: Vec<_> = values.collect();
                self.needs_values(name, shown, &values.join(", "), span);
            }
            return count == 0;
        };
        if count == 0 {
            self.no_values(name, shown, span);
        } else if args.len() == count && args.iter().all(|arg| arg.name.is_none()) {
            return true;
        } else {
            self.arguments(args, &[]);
            self.expect_args(name, count, args.len(), span);
            return false;
        }
        self.unused_arguments(args);
        false
    }

    /// The type that the brackets of `Maybe[int].None` name. The outer `None` means that
    /// it is an element of a value.
    pub(super) fn type_before(&mut self, base: &ast::Expr) -> Option<Option<Type>> {
        if !matches!(base.kind, ast::ExprKind::Index { .. }) {
            return None;
        }
        let ty = ast::TypeRef::from_expr(base)?;
        let first = ty.module.as_ref().unwrap_or(&ty.name);
        if self.scope.contains_key(first.text.as_str()) {
            return None;
        }
        let item = match &ty.module {
            None => self.item_named(&ty.name.text)?,
            Some(module) => {
                let target = self.module_named(&module.text)?;
                *self.names[target].items.get(ty.name.text.as_str())?
            }
        };
        matches!(item, Item::Struct(_) | Item::Template(_)).then(|| self.value_type(&ty))
    }
}

/// Whether a value takes the type its place calls for, so that it tells little itself.
fn adapts(value: &ast::Expr, is_high: bool) -> bool {
    match &value.kind {
        ast::ExprKind::List(elements) | ast::ExprKind::Tuple(elements) => {
            elements.iter().all(|value| adapts(value, is_high))
        }
        ast::ExprKind::Map { values, .. } => values.iter().all(|value| adapts(value, is_high)),
        ast::ExprKind::Null => true,
        _ => literal_type(value, is_high).is_some(),
    }
}
