//! What checking finds out about the main file and that is not written there, for changing the
//! level of the file. See ADR 0077.

use std::collections::{BTreeMap, HashMap, HashSet};

use super::templates::Arguments;
use super::uses::{Meaning, Uses};
use super::{Checker, Module};
use crate::hir::{self, FunctionId, Guest, Type};
use isimud_ast as ast;
use isimud_diagnostics::Span;

/// A part of a file, by its first byte and the one after its last.
pub type Place = (usize, usize);

/// The kinds of types that the levels treat in different ways.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Int,
    Float,
    Decimal,
    Bool,
    Char,
    String,
    List,
    Map,
    Tuple,
    /// An object, or null.
    Optional,
    /// A value of a language in a process of its own.
    Guest(Guest),
    /// A class, an `any`, an interface or something for threads, which variables share.
    Shared,
    Function,
    Void,
    Other,
}

impl Kind {
    /// The language that has the values of it.
    pub fn guest(self) -> Option<Guest> {
        match self {
            Self::Guest(guest) => Some(guest),
            _ => None,
        }
    }
}

/// A type that the checker found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Known {
    pub kind: Kind,
    /// How the file can write it. `None` if it cannot.
    pub text: Option<String>,
    /// The same with the names of the types that the function around it takes, as `T`.
    pub named: Option<String>,
}

/// A variable at a place that names it.
#[derive(Debug, Clone, PartialEq)]
pub struct Variable {
    /// Where the file declares it.
    pub declared: Place,
    /// One for each version of the function it is in.
    pub types: Vec<Known>,
}

/// A function as it was checked, once for each combination of types it was called with.
#[derive(Debug, Clone, PartialEq)]
pub struct Version {
    pub params: Vec<Known>,
    pub result: Known,
    pub throws: bool,
}

/// What was found out about the main file.
#[derive(Debug, Default)]
pub struct Facts {
    /// The types of each expression.
    pub types: HashMap<Place, Vec<Known>>,
    /// The numbers that become another type of number without the file saying so.
    pub conversions: HashMap<Place, Vec<Known>>,
    /// The whole numbers whose type nothing around them decides.
    pub undecided: HashSet<Place>,
    pub variables: HashMap<Place, Variable>,
    /// By where the name of each function starts.
    pub functions: HashMap<usize, Vec<Version>>,
}

/// What was found in the current version of a function.
#[derive(Default)]
struct Found<'a> {
    types: HashMap<Place, Known>,
    conversions: HashMap<Place, Known>,
    undecided: HashSet<Place>,
    /// The types that this version was called with, by their names.
    names: Arguments<'a>,
}

/// By the function being checked, whose body can be checked again with more known.
#[derive(Default)]
pub(super) struct Finding<'a>(BTreeMap<Option<FunctionId>, Found<'a>>);

/// Finds out what the first of these modules leaves out. The program has to be free of errors.
pub fn facts(modules: &[Module]) -> Facts {
    let mut checker = Checker::new(modules);
    checker.uses = Some(Uses::default());
    checker.finding = Some(Finding::default());
    checker.items();
    checker.check_globals();
    let mut functions = checker.check_functions();
    checker.check_failures(&mut functions);
    checker.facts_found(&functions)
}

fn place(span: Span) -> Place {
    (span.start, span.end)
}

fn add(all: &mut Vec<Known>, known: Known) {
    if !all.contains(&known) {
        all.push(known);
    }
}

impl<'a> Checker<'a> {
    fn finds(&mut self) -> Option<&mut Found<'a>> {
        if self.module != 0 {
            return None;
        }
        let function = self.current;
        Some(self.finding.as_mut()?.0.entry(function).or_default())
    }

    /// Forgets what an earlier check of the same body found.
    pub(super) fn forget_found(&mut self, function: Option<FunctionId>) {
        if let Some(finding) = &mut self.finding {
            let names = self.type_arguments.clone();
            finding.0.insert(
                function,
                Found {
                    names,
                    ..Found::default()
                },
            );
        }
    }

    pub(super) fn finds_type(&mut self, span: Span, ty: Type) {
        if self.finding.is_some() && self.module == 0 {
            let known = self.known_type(ty);
            self.finds()
                .map(|found| found.types.insert(place(span), known));
        }
    }

    pub(super) fn found_type(&mut self, span: Span) -> Option<Known> {
        self.finds()?.types.get(&place(span)).cloned()
    }

    /// Goes back to what was known of a place before something that the file does not have.
    pub(super) fn put_back_type(&mut self, span: Span, known: Option<Known>) {
        if let Some(found) = self.finds() {
            match known {
                Some(known) => found.types.insert(place(span), known),
                None => found.types.remove(&place(span)),
            };
        }
    }

    /// Notes that a number becomes another type of number.
    pub(super) fn finds_conversion(&mut self, value: &hir::Expr, ty: Type) {
        if self.finding.is_some() && self.module == 0 && value.ty != ty {
            let known = self.known_type(ty);
            self.finds()
                .map(|found| found.conversions.insert(place(value.span), known));
        }
    }

    pub(super) fn finds_undecided(&mut self, span: Span) {
        self.finds()
            .map(|found| found.undecided.insert(place(span)));
    }

    fn known_type(&self, ty: Type) -> Known {
        if let Some(language) = self.language_of(ty) {
            return Known {
                kind: Kind::Guest(language),
                text: self.written(ty, false),
                named: self.written(ty, true),
            };
        }
        let kind = match ty {
            Type::Int(_) => Kind::Int,
            Type::Float(_) => Kind::Float,
            Type::Decimal => Kind::Decimal,
            Type::Bool => Kind::Bool,
            Type::Char => Kind::Char,
            Type::String | Type::Error => Kind::String,
            Type::List(_) => Kind::List,
            Type::Map(_) => Kind::Map,
            Type::Struct(id) if self.structs[id.0].is_tuple() => Kind::Tuple,
            Type::Optional(_) => Kind::Optional,
            Type::Class(_) | Type::Any | Type::Interface(_) | Type::Sync(_) => Kind::Shared,
            Type::Closure(_) => Kind::Function,
            Type::Void => Kind::Void,
            _ => Kind::Other,
        };
        Known {
            kind,
            text: self.written(ty, false),
            named: self.written(ty, true),
        }
    }

    /// How the current file writes a type, if it can.
    fn written(&self, ty: Type, has_names: bool) -> Option<String> {
        let list = |types: &[Type]| -> Option<String> {
            let types = types.iter().map(|ty| self.written(*ty, has_names));
            Some(types.collect::<Option<Vec<_>>>()?.join(", "))
        };
        if has_names {
            let mut names = self.type_arguments.iter();
            if let Some((name, _)) = names.find(|(_, known)| *known == Some(ty)) {
                return Some(name.to_string());
            }
        }
        Some(match ty {
            Type::Void | Type::Error => return None,
            Type::List(id) => format!("list[{}]", list(&[self.lists[id.0]])?),
            Type::Map(id) => {
                let (key, value) = self.maps[id.0];
                format!("map[{}]", list(&[key, value])?)
            }
            Type::Optional(id) => format!("{}?", self.written(Type::Class(id), has_names)?),
            Type::Function(id) | Type::Closure(id) => {
                let (params, result) = &self.callables[id.0];
                let result = match result {
                    Type::Void => String::new(),
                    ty => format!(" {}", self.written(*ty, has_names)?),
                };
                format!("fn{result}({})", list(params)?)
            }
            Type::Sync(id) => {
                let (kind, value) = self.syncs[id.0];
                let value = if value == Type::Void {
                    "void".to_string()
                } else {
                    self.written(value, has_names)?
                };
                format!("{}[{value}]", kind.name())
            }
            Type::Struct(id) if self.structs[id.0].is_tuple() => {
                format!("({})", list(&self.structs[id.0].arguments)?)
            }
            Type::Struct(id) | Type::Class(id) => {
                let found = &self.structs[id.0];
                let name = self.reached(found.module, &found.name.text);
                // Such values come without this import, which `isimud convert` adds.
                let name = name.or_else(|| Some(self.language_of(ty)?.object().to_string()))?;
                if found.arguments.is_empty() {
                    name
                } else {
                    format!("{name}[{}]", list(&found.arguments)?)
                }
            }
            Type::Interface(id) => {
                let found = &self.interfaces[id.0];
                let name = self.reached(found.module, &found.declaration.name.text)?;
                if found.arguments.is_empty() {
                    name
                } else {
                    format!("{name}[{}]", list(&found.arguments)?)
                }
            }
            _ => self.show(ty),
        })
    }

    /// How the current file names something of a module, if it imports it.
    fn reached(&self, module: usize, name: &str) -> Option<String> {
        if module == self.module {
            return Some(name.to_string());
        }
        let from = &self.modules[self.module];
        let imports = from.program.imports.iter().zip(&from.imports);
        let mut imports = imports.filter(|(import, target)| {
            **target == module && self.imports_guest(import, module).is_none()
        });
        imports.find_map(|(import, _)| match &import.kind {
            ast::ImportKind::Module { name: module } => Some(format!("{}.{name}", module.text)),
            ast::ImportKind::Items(names) => {
                let mut names = names.iter();
                names
                    .any(|found| found.text == name)
                    .then(|| name.to_string())
            }
        })
    }

    fn facts_found(mut self, functions: &[hir::Function]) -> Facts {
        let mut facts = Facts::default();
        self.module = 0;
        self.type_arguments.clear();
        let finding = self.finding.take().unwrap_or_default().0;
        // Without the types of its parameters, a function is only checked for its errors.
        let mut names = HashMap::new();
        let (known, unknown): (Vec<_>, Vec<_>) =
            finding.into_iter().partition(|(id, _)| id.is_some());
        for (id, found) in known.into_iter().chain(unknown) {
            names.insert(id, found.names);
            for (place, ty) in found.types {
                let is_new = id.is_some() || !facts.types.contains_key(&place);
                if is_new {
                    add(facts.types.entry(place).or_default(), ty);
                }
            }
            for (place, ty) in found.conversions {
                add(facts.conversions.entry(place).or_default(), ty);
            }
            facts.undecided.extend(found.undecided);
        }
        for ((module, start, end), versions) in self.uses.take().unwrap_or_default().take_found() {
            if module != 0 {
                continue;
            }
            for (id, meaning) in &versions {
                let Meaning::Variable(_, declared, ty) = meaning else {
                    continue;
                };
                self.type_arguments = names.get(id).cloned().unwrap_or_default();
                let known = ty.map(|ty| self.known_type(ty));
                self.type_arguments.clear();
                let found = facts.variables.entry((start, end));
                let found = found.or_insert_with(|| Variable {
                    declared: place(*declared),
                    types: Vec::new(),
                });
                if let Some(known) = known {
                    add(&mut found.types, known);
                }
            }
            if let Some(found) = facts.variables.get_mut(&(start, end)) {
                // An `int` is only a `T` if it is one in all versions.
                let first = found.types.first().cloned();
                let is_same = |of: fn(&Known) -> &Option<String>| {
                    found
                        .types
                        .iter()
                        .all(|ty| Some(of(ty)) == first.as_ref().map(of))
                };
                if !is_same(|ty| &ty.named) && is_same(|ty| &ty.text) {
                    for ty in &mut found.types {
                        ty.named.clone_from(&ty.text);
                    }
                    found.types.truncate(1);
                }
            }
        }
        for function in functions.iter().filter(|function| function.module == 0) {
            let params = &function.locals[..function.param_count];
            let version = Version {
                params: params.iter().map(|p| self.known_type(p.ty)).collect(),
                result: self.known_type(function.result),
                throws: function.throws,
            };
            let versions = facts.functions.entry(function.name_span.start);
            let versions = versions.or_default();
            if !versions.contains(&version) {
                versions.push(version);
            }
        }
        facts
    }
}
