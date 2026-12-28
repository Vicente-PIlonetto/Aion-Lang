//! What each name of a program means, for editors.
//!
//! It is noted where checking finds it out, so that editors and the compiler never disagree.

use std::collections::{BTreeMap, HashMap};

use super::choices::is_builtin;
use super::complete::{KNOWN_FUNCTIONS, KNOWN_TYPES, show_literal};
use super::items::Item;
use super::objects::OwnerKey;
use super::templates::TemplateId;
use super::{Checker, Module};
use crate::hir::{FunctionId, StructId, Type};
use isimud_ast as ast;
use isimud_diagnostics::Span;

/// A name in a program.
#[derive(Debug, Clone, PartialEq)]
pub struct Use {
    /// The file it is in, and where.
    pub module: usize,
    pub span: Span,
    /// Where what it stands for gets its name, which can be here. Modules are at the start of
    /// their files. `None` for what the language itself has.
    pub definition: Option<(usize, Span)>,
    /// How that is declared, or its type. Something for values of any type has one for each
    /// type it was used with.
    pub details: Vec<String>,
    /// What it does, for some of what the language has.
    pub note: &'static str,
}

/// What a name stands for. Its types are looked at once all are known.
pub(super) enum Meaning<'a> {
    /// A variable, with its name and the place that declares it.
    Variable(&'a str, Span, Option<Type>),
    Item(Item),
    Field(StructId, usize),
    Variant(StructId, usize),
    /// A variant of an enum that takes types, before they are known.
    AnyVariant(TemplateId, usize),
    /// A constant and where it is.
    Constant(OwnerKey<'a>, &'a ast::Constant),
    Module(usize),
    /// A function or type of the language, and what it does.
    Known(&'static str, &'static str),
    /// A method that the language gives to a type, as it would be declared.
    Method(String),
}

/// What was found about the names, by file and place and then by function.
pub(super) type Meanings<'a> =
    HashMap<(usize, usize, usize), BTreeMap<Option<FunctionId>, Meaning<'a>>>;

#[derive(Default)]
pub(super) struct Uses<'a> {
    /// By file and place, and then by the function being checked. A function without types of
    /// parameters has a version for each use, and a body can be checked again with more known.
    found: Meanings<'a>,
    pub function: Option<FunctionId>,
}

impl<'a> Uses<'a> {
    pub fn take_found(self) -> Meanings<'a> {
        self.found
    }
}

/// Lists the names of a program, in order. The modules may have errors, and names that mean
/// nothing are left out.
pub fn uses(modules: &[Module]) -> Vec<Use> {
    let mut checker = Checker::new(modules);
    checker.uses = Some(Uses::default());
    checker.items();
    checker.check_globals();
    checker.check_functions();
    checker.uses_found()
}

impl<'a> Checker<'a> {
    /// Notes what a name of the current file means, if that is asked for.
    pub(super) fn means(&mut self, span: Span, meaning: Meaning<'a>) {
        if let Some(uses) = &mut self.uses {
            let place = (self.module, span.start, span.end);
            let versions = uses.found.entry(place).or_default();
            versions.insert(uses.function, meaning);
        }
    }

    /// Notes the use of a variable in scope.
    pub(super) fn means_variable(&mut self, name: &str, span: Span) {
        if self.uses.is_none() {
            return;
        }
        if let Some((&name, &binding)) = self.scope.get_key_value(name) {
            let ty = binding.local.map(|(_, ty)| match binding.kind {
                super::LocalKind::Global { .. } => self.innermost_pointee(ty),
                _ => ty,
            });
            if let Some(defined) = binding.defined {
                self.means(span, Meaning::Variable(name, defined, ty));
            }
        }
    }

    /// Notes the use of a constant that has a name of its own in this file.
    pub(super) fn means_constant(&mut self, owner: OwnerKey<'a>, name: &str, span: Span) {
        let mut found = self.constants.get(&owner).into_iter().flatten();
        let found = found.find(|found| found.declaration.name.text == name);
        if let Some(declaration) = found.map(|found| found.declaration) {
            self.means(span, Meaning::Constant(owner, declaration));
        }
    }

    /// Notes the use of a function or type of the language.
    pub(super) fn means_known(&mut self, name: &str, span: Span) {
        if self.uses.is_none() {
            return;
        }
        let known = KNOWN_FUNCTIONS.iter().chain(KNOWN_TYPES);
        let known = known.chain(
            is_builtin(name)
                .then_some(BUILTIN_NOTES)
                .into_iter()
                .flatten(),
        );
        if let Some((name, note)) = known.copied().find(|(known, _)| *known == name) {
            self.means(span, Meaning::Known(name, note));
        }
    }

    /// Notes the use of a method that the language gives to a type.
    pub(super) fn means_method(&mut self, ty: Type, name: &str, span: Span) {
        if self.uses.is_none() {
            return;
        }
        let before = self.completions.replace(Vec::new());
        self.complete_value(ty, true);
        let found = std::mem::replace(&mut self.completions, before);
        let found = found
            .into_iter()
            .flatten()
            .find(|found| found.label == name);
        if let Some(found) = found {
            self.means(span, Meaning::Method(format!("fn {}", found.detail)));
        }
    }

    fn uses_found(mut self) -> Vec<Use> {
        let found = self.uses.take().unwrap_or_default().found;
        let mut uses = Vec::new();
        for ((module, start, end), versions) in found {
            self.module = module;
            let mut definition = None;
            let mut note = "";
            let mut details = Vec::new();
            for meaning in versions.values() {
                let Some((place, detail)) = self.told(meaning) else {
                    continue;
                };
                definition = definition.or(place);
                if let Meaning::Known(_, text) = meaning {
                    note = text;
                }
                if !detail.is_empty() && !details.contains(&detail) {
                    details.push(detail);
                }
            }
            if definition.is_some() || !details.is_empty() {
                uses.push(Use {
                    module,
                    span: Span::new(start, end),
                    definition,
                    details,
                    note,
                });
            }
        }
        self.declared_names(&mut uses);
        uses.sort_by_key(|found| (found.module, found.span.start, found.span.end));
        // A name can be noted where it is used and as a declaration.
        uses.dedup_by_key(|found| (found.module, found.span.start));
        uses
    }

    /// The names of what the files declare outside functions.
    fn declared_names(&mut self, uses: &mut Vec<Use>) {
        for (index, module) in self.modules.iter().enumerate() {
            self.module = index;
            let program = &module.program;
            let mut add = |name: &ast::Name, detail: String| {
                uses.push(Use {
                    module: index,
                    span: name.span,
                    definition: Some((index, name.span)),
                    details: vec![detail],
                    note: "",
                });
            };
            let items = &self.names[index].items;
            let types = program.structs.iter().map(|found| &found.name);
            let types = types.chain(program.enums.iter().map(|found| &found.name));
            let types = types.chain(program.interfaces.iter().map(|found| &found.name));
            for name in types {
                if let Some(item) = items.get(name.text.as_str()) {
                    add(name, self.describe(&name.text, *item).detail);
                }
            }
            let methods = program.interfaces.iter().flat_map(|found| &found.methods);
            for function in program.functions.iter().chain(methods) {
                let text = function.name.text.as_str();
                let (item, shown) = match &function.owner {
                    None => (items.get(text), text.to_string()),
                    Some(owner) => {
                        let methods = self.methods.get(&(index, owner.text.as_str()));
                        let item = methods.and_then(|methods| methods.get(text));
                        (item, format!("{}.{text}", owner.text))
                    }
                };
                if let (Some(item), false) = (item, function.is_script) {
                    add(&function.name, self.describe(&shown, *item).detail);
                }
            }
            for found in &program.structs {
                for field in &found.fields {
                    let detail = format!("{}.{}: {}", found.name.text, field.name.text, field.ty);
                    add(&field.name, detail);
                }
            }
            for found in &program.enums {
                for variant in &found.variants {
                    add(&variant.name, show_variant(&found.name.text, variant));
                    for value in &variant.values {
                        let (owner, variant) = (&found.name.text, &variant.name.text);
                        let (name, ty) = (&value.name, &value.ty);
                        add(name, format!("{owner}.{variant}.{}: {ty}", name.text));
                    }
                }
            }
            let globals = self.globals.iter().map(|g| (g.module, g.name, g.ty));
            let shared = self.shared.iter().map(|s| (s.module, s.name, s.ty));
            for (_, name, ty) in globals.chain(shared).filter(|found| found.0 == index) {
                if let Some(ty) = ty {
                    add(name, format!("{}: {}", name.text, self.show(ty)));
                }
            }
            for constant in &program.constants {
                let owner = (index, constant.owner.text.as_str());
                add(&constant.name, self.show_constant(owner, constant));
            }
        }
    }

    /// Where something is declared, and how. `None` for what the compiler made.
    fn told(&self, meaning: &Meaning<'a>) -> Option<(Option<(usize, Span)>, String)> {
        let (place, detail) = match meaning {
            Meaning::Known(name, _) => return Some((None, name.to_string())),
            Meaning::Method(detail) => return Some((None, detail.clone())),
            Meaning::Variable(name, defined, ty) => {
                let ty = ty.map(|ty| format!("{name}: {}", self.show(ty)));
                ((self.module, *defined), ty.unwrap_or_default())
            }
            Meaning::Item(item) => {
                let (module, name) = self.name_of(*item);
                let owner = match item {
                    Item::Function(_) | Item::Generic(_) => &self.function_of(*item).owner,
                    _ => &None,
                };
                let shown = match owner {
                    Some(owner) => format!("{}.{}", owner.text, name.text),
                    None => name.text.clone(),
                };
                ((module, name.span), self.describe(&shown, *item).detail)
            }
            Meaning::Field(id, index) => {
                let info = &self.structs[id.0];
                let field = &info.fields[*index];
                let ty = field.ty.map(|ty| self.show(ty)).unwrap_or_default();
                let detail = format!("{}.{}: {ty}", field.owner.1, field.name.text);
                ((field.module, field.name.span), detail)
            }
            Meaning::Variant(id, index) => {
                let info = &self.structs[id.0];
                let variant = &info.variants.as_ref()?[*index];
                let values = info.fields[variant.values.clone()].iter().map(|value| {
                    let ty = value.ty.map(|ty| self.show(ty)).unwrap_or_default();
                    format!("{}: {ty}", value.name.text)
                });
                let values: Vec<_> = values.collect();
                let mut detail = format!("{}.{}", info.name.text, variant.name.text);
                if !values.is_empty() {
                    detail += &format!("({})", values.join(", "));
                }
                ((info.module, variant.name.span), detail)
            }
            Meaning::AnyVariant(id, index) => {
                let template = &self.templates[id.0];
                let super::templates::Declaration::Enum(declaration) = template.declaration else {
                    return None;
                };
                let variant = &declaration.variants[*index];
                let detail = show_variant(&declaration.name.text, variant);
                ((template.module, variant.name.span), detail)
            }
            Meaning::Constant(owner, constant) => {
                let detail = self.show_constant(*owner, constant);
                ((owner.0, constant.name.span), detail)
            }
            Meaning::Module(index) => {
                let detail = format!("module {}", self.modules[*index].name);
                ((*index, Span::new(0, 0)), detail)
            }
        };
        Some((Some(place), detail))
    }

    /// The name of an item where it is declared, and the file of that.
    fn name_of(&self, item: Item) -> (usize, &'a ast::Name) {
        match item {
            Item::Function(id) => {
                let body = &self.bodies[id.0];
                (body.module, &body.function.name)
            }
            Item::Generic(id) => {
                let body = &self.generics[id.0].body;
                (body.module, &body.function.name)
            }
            Item::Memory(module, position) => {
                let function = &self.modules[module].program.functions[position];
                (module, &function.name)
            }
            Item::Struct(id) => (self.structs[id.0].module, self.structs[id.0].name),
            Item::Template(id) => {
                let template = &self.templates[id.0];
                (template.module, template.declaration.name())
            }
            Item::Interface(id) => {
                let interface = &self.interfaces[id.0];
                (interface.module, &interface.declaration.name)
            }
        }
    }

    fn show_constant(&self, owner: OwnerKey<'a>, constant: &ast::Constant) -> String {
        let mut shown = "const ".to_string();
        if !owner.1.is_empty() {
            shown += &format!("{}.", owner.1);
        }
        shown += &constant.name.text;
        let mut known = self.constants.get(&owner).into_iter().flatten();
        let known = known.find(|found| found.declaration.name.span == constant.name.span);
        if let Some((_, ty)) = known.and_then(|found| found.value.as_ref()) {
            shown += &format!(": {}", self.show(*ty));
        }
        let value = show_literal(&constant.value);
        if !value.contains("...") {
            shown += &format!(" = {value}");
        }
        shown
    }
}

/// What the functions of `BUILTIN_FUNCTIONS` do.
const BUILTIN_NOTES: &[(&str, &str)] = &[
    ("abs", "How far a number is from zero"),
    ("chr", "The character with a code"),
    (
        "enumerate",
        "Goes through a list with the index of each value",
    ),
    (
        "list",
        "A list of the values of something, or of the characters of a text",
    ),
    ("max", "The largest of some values, or of a list"),
    ("min", "The smallest of some values, or of a list"),
    ("ord", "The code of a character"),
    (
        "reversed",
        "The values of a list from the last to the first",
    ),
    (
        "round",
        "The nearest whole number, or the nearest one with some digits after the point",
    ),
    ("sorted", "The values of a list in order, in a new list"),
    ("sum", "All the numbers of a list added"),
    ("zip", "Goes through several lists together"),
];

/// A variant as the program declares it.
fn show_variant(owner: &str, variant: &ast::Variant) -> String {
    let name = &variant.name.text;
    if variant.values.is_empty() {
        return format!("{owner}.{name}");
    }
    let values = variant.values.iter();
    let values = values.map(|value| format!("{}: {}", value.name.text, value.ty));
    let values: Vec<_> = values.collect();
    format!("{owner}.{name}({})", values.join(", "))
}
