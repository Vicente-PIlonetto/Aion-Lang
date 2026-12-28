//! What could be written at one place of a program, for editors.
//!
//! The place holds the name `MARKER`. Where checking comes across it, everything that is
//! needed to tell what else could be there is known.

use super::assert::ASSERT;
use super::classes::DROP;
use super::constants::Constant;
use super::items::{Item, Signature};
use super::lists::parts;
use super::objects::{INIT, OwnerKey};
use super::reflection::{BUILD, FIELD_NAME, FIELD_VALUE, FIELDS, TYPE_NAME};
use super::templates::{Declaration, TemplateId};
use super::threads::SYNC_METHODS;
use super::{Checker, LEN, LocalKind, Module, PRINT, PRINTLN, SELF};
use crate::hir::{StructId, Type};
use isimud_ast as ast;

/// The name that stands for what is being written.
pub const MARKER: &str = "isimud__completes__this";

/// What is said about `fields`, which only goes after the `in` of a `for`.
pub const FIELDS_DETAIL: &str = "The fields of a value, for a `for`";

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Completion {
    pub label: String,
    /// One of `variable`, `function`, `method`, `struct`, `class`, `enum`, `interface`, `variant`, `field`,
    /// `module`, `type` and `keyword`.
    pub kind: &'static str,
    /// Its type or how it is declared. May be empty.
    pub detail: String,
    /// For what is called: whether it takes values.
    pub takes_values: Option<bool>,
}

impl Completion {
    pub fn new(label: impl Into<String>, kind: &'static str, detail: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            kind,
            detail: detail.into(),
            takes_values: None,
        }
    }

    fn called(mut self, takes_values: bool) -> Self {
        self.takes_values = Some(takes_values);
        self
    }
}

/// Lists what could stand in place of `MARKER`, by name. Keywords are left out, as they
/// do not depend on what the program means. Empty if checking did not come across the
/// marker. The modules may have errors.
pub fn complete(modules: &[Module]) -> Vec<Completion> {
    let mut checker = Checker::new(modules);
    checker.completions = Some(Vec::new());
    checker.items();
    checker.check_functions();
    // What functions give is known only now.
    checker.for_each_module(|checker, module| {
        for (import, target) in module.program.imports.iter().zip(&module.imports) {
            let names = match &import.kind {
                ast::ImportKind::Items(names) => names.as_slice(),
                ast::ImportKind::Module { .. } => &[],
            };
            if names.iter().any(|name| name.text == MARKER) {
                checker.complete_module(*target);
            }
        }
    });
    let mut found = checker.completions.unwrap_or_default();
    found.retain(|item| item.label != MARKER);
    found.sort();
    found.dedup_by(|a, b| a.label == b.label);
    found
}

/// The functions that need no import at any level, and what they do.
pub(super) const KNOWN_FUNCTIONS: &[(&str, &str)] = &[
    (PRINT, "Writes a value"),
    (PRINTLN, "Writes a value and ends the line"),
    (ASSERT, "Stops the program if a condition is false"),
    (LEN, "How many elements a list has"),
    (TYPE_NAME, "The name of the type of a value"),
    (FIELDS, FIELDS_DETAIL),
    (BUILD, "Makes a struct, reading each field by its name"),
];

/// The types that a program creates values of by their name.
pub(super) const KNOWN_TYPES: &[(&str, &str)] = &[
    ("Shared", "Holds a value that threads use one at a time"),
    ("Channel", "Takes values from one thread to another"),
];

const NUMBERS: &[&str] = &[
    "i8", "i16", "i32", "i64", "i128", "u8", "u16", "u32", "u64", "u128", "f32", "f64",
];
const SHORT_NUMBERS: &[&str] = &["int", "uint", "float"];

impl<'a> Checker<'a> {
    /// Keeps what was found. A body can be checked more than once, each time with more
    /// known about it.
    fn offer(&mut self, found: Vec<Completion>) {
        if let Some(best) = &mut self.completions {
            if found.len() >= best.len() {
                *best = found;
            }
        }
    }

    /// Offers what an expression or statement can begin with.
    pub(super) fn complete_names(&mut self) {
        let mut found = Vec::new();
        for (name, binding) in &self.scope {
            // Those of the compiler begin with a space.
            if name.starts_with(' ') {
                continue;
            }
            let is_global = matches!(binding.kind, LocalKind::Global { .. });
            let ty = binding.local.map(|(_, ty)| match ty {
                ty if is_global => self.show(self.innermost_pointee(ty)),
                ty => self.show(ty),
            });
            found.push(Completion::new(*name, "variable", ty.unwrap_or_default()));
        }
        // What comes first wins over later items of the same name.
        let is_new = |found: &[Completion], name: &str| !found.iter().any(|c| c.label == name);
        let names = &self.names[self.module];
        for (name, item) in names.items.iter().chain(&names.imported) {
            // The statements outside functions are one, but nothing can call it.
            if *name != super::MAIN && is_new(&found, name) {
                found.push(self.describe(name, *item));
            }
        }
        let own = self.constants.get(&(self.module, "")).into_iter().flatten();
        let imported = names.imported_constants.iter().flat_map(|(name, module)| {
            let all = self.constants.get(&(*module, "")).into_iter().flatten();
            all.filter(|found| found.declaration.name.text == *name)
        });
        for constant in own.chain(imported) {
            if is_new(&found, &constant.declaration.name.text) {
                found.push(self.describe_constant(constant));
            }
        }
        for name in names.modules.keys() {
            if is_new(&found, name) {
                found.push(Completion::new(*name, "module", ""));
            }
        }
        for (name, detail) in KNOWN_FUNCTIONS {
            if is_new(&found, name) {
                found.push(Completion::new(*name, "function", *detail).called(true));
            }
        }
        for (name, detail) in KNOWN_TYPES {
            if is_new(&found, name) {
                found.push(Completion::new(*name, "type", *detail).called(true));
            }
        }
        if !self.is_low() {
            for name in NUMBERS
                .iter()
                .chain(SHORT_NUMBERS)
                .chain(&["decimal", "string"])
            {
                let detail = format!("Converts to `{name}`");
                found.push(Completion::new(*name, "type", detail).called(true));
            }
        }
        if !self.is_low() && !self.is_high() {
            let detail = "Converts to `char`";
            found.push(Completion::new("char", "type", detail).called(true));
        }
        self.offer(found);
    }

    /// Offers types: those of a module, or all that need none before them.
    pub(super) fn complete_types(&mut self, module: Option<&ast::Name>) {
        if let Some(module) = module {
            if let Some(target) = self.module_named(&module.text) {
                let mut found = self.public_items(target);
                found.retain(|item| matches!(item.kind, "struct" | "class" | "enum" | "interface"));
                self.offer(found);
            }
            return;
        }
        let mut found = self.own_types();
        let short: &[&str] = if self.is_low() { &[] } else { SHORT_NUMBERS };
        for name in NUMBERS.iter().chain(short) {
            found.push(Completion::new(*name, "type", ""));
        }
        for name in ["decimal", "bool", "string", "void", "any", "list", "map"] {
            found.push(Completion::new(name, "type", ""));
        }
        if !self.is_high() {
            found.push(Completion::new("char", "type", ""));
        }
        for name in ["Task", "Shared", "Channel"] {
            if self.sync_named(name).is_some() {
                found.push(Completion::new(name, "type", ""));
            }
        }
        self.offer(found);
    }

    /// Offers what can be after `catch` or `except`, besides a new name.
    pub(super) fn complete_errors(&mut self) {
        let found = self.own_types();
        self.offer(found);
    }

    /// The structs and enums that a file can use, and the modules that have others.
    fn own_types(&self) -> Vec<Completion> {
        let names = &self.names[self.module];
        let mut found: Vec<_> = names
            .items
            .iter()
            .chain(&names.imported)
            .filter(|(_, item)| {
                matches!(
                    item,
                    Item::Struct(_) | Item::Template(_) | Item::Interface(_)
                )
            })
            .map(|(name, item)| self.describe(name, *item))
            .collect();
        for item in &mut found {
            item.takes_values = None;
        }
        for (name, _) in &self.type_arguments {
            found.push(Completion::new(*name, "type", ""));
        }
        for name in names.modules.keys() {
            found.push(Completion::new(*name, "module", ""));
        }
        found
    }

    /// Offers what other modules can use of a module.
    pub(super) fn complete_module(&mut self, target: usize) {
        let mut found = self.public_items(target);
        let constants = self.constants.get(&(target, "")).into_iter().flatten();
        let constants = constants.filter(|found| found.declaration.access == ast::Access::Public);
        found.extend(constants.map(|found| self.describe_constant(found)));
        self.offer(found);
    }

    fn describe_constant(&self, constant: &Constant) -> Completion {
        let ty = constant.value.as_ref().map(|(_, ty)| self.show(*ty));
        let name = &constant.declaration.name.text;
        Completion::new(name, "constant", ty.unwrap_or_default())
    }

    fn public_items(&self, target: usize) -> Vec<Completion> {
        let items = self.names[target].items.iter();
        items
            .filter(|(_, item)| self.is_public(**item))
            .map(|(name, item)| self.describe(name, *item))
            .collect()
    }

    /// Offers what can follow `base.`.
    pub(super) fn complete_member(&mut self, base: &ast::Expr) {
        if self.completions.is_none() {
            return;
        }
        if let ast::ExprKind::Name(name) = &base.kind {
            if let Some(field) = self.field_named(name) {
                let ty = self.type_of_field(field);
                let ty = ty.map(|ty| self.show(ty)).unwrap_or_default();
                return self.offer(vec![
                    Completion::new(FIELD_NAME, "field", "string"),
                    Completion::new(FIELD_VALUE, "field", ty),
                ]);
            }
        }
        // A variable hides a module or type of the same name.
        let item = match &base.kind {
            ast::ExprKind::Name(name) if !self.scope.contains_key(name.as_str()) => {
                if let Some(target) = self.module_named(name) {
                    return self.complete_module(target);
                }
                self.item_named(name)
            }
            ast::ExprKind::Field { base, name } => match &base.kind {
                ast::ExprKind::Name(module) if !self.scope.contains_key(module.as_str()) => {
                    let target = self.module_named(module);
                    target.and_then(|target| self.item_of(target, name))
                }
                _ => None,
            },
            _ => None,
        };
        if let Some(Item::Struct(id)) = item {
            return self.complete_variants(id);
        }
        if let Some(Item::Template(id)) = item {
            return self.complete_template(id);
        }
        if let Some(ty) = self.type_before(base) {
            if let Some(Type::Struct(id) | Type::Class(id) | Type::Optional(id)) = ty {
                self.complete_variants(id);
            }
            return;
        }
        // The same condition as in `Checker::assignable`, which would report an error.
        let can_change = parts(base).is_some_and(|(variable, _)| {
            let binding = self.scope.get(variable.text.as_str());
            binding.is_some_and(|binding| {
                matches!(
                    binding.kind,
                    LocalKind::Var | LocalKind::Global { is_mutable: true }
                )
            })
        });
        if let Some(value) = self.expr(base, None) {
            self.complete_value(value.ty, can_change);
        }
    }

    /// Offers what can follow the `.` after a value, which may be part of a variable that
    /// can change.
    pub(super) fn complete_value(&mut self, ty: Type, can_change: bool) {
        match ty {
            // The program names none of its values.
            _ if self.is_tuple(ty) => {}
            Type::Struct(id) if self.structs[id.0].variants.is_none() => self.complete_fields(id),
            Type::Class(id) | Type::Optional(id) => self.complete_fields(id),
            Type::Struct(_) | Type::Interface(_) => self.complete_methods(ty),
            Type::List(id) => {
                let element = self.lists[id.0];
                let shown = self.show(element);
                let index = self.show(Type::INT);
                let mut methods = vec![
                    ("append", format!("(value: {shown})"), true),
                    ("clear", "()".to_string(), false),
                    ("contains", format!("(value: {shown}) -> bool"), true),
                    ("find", format!("(value: {shown}) -> {index}"), true),
                    ("insert", format!("(index: {index}, value: {shown})"), true),
                    ("pop", format!("() -> {shown}"), false),
                    ("remove", format!("(value: {shown})"), true),
                    ("reverse", "()".to_string(), false),
                ];
                if self.is_high() {
                    methods.push(("count", format!("(value: {shown}) -> {index}"), true));
                    methods.push(("index", format!("(value: {shown}) -> {index}"), true));
                }
                if self.is_ordered(element) {
                    methods.push(("sort", "()".to_string(), false));
                }
                let reads = ["contains", "count", "find", "index"];
                methods.retain(|(name, ..)| can_change || reads.contains(name));
                let methods = methods.iter().map(|(name, detail, takes_values)| {
                    self.method_named(name, detail, *takes_values)
                });
                let methods = methods.collect();
                self.offer(methods);
            }
            Type::Map(id) => {
                let (key, value) = self.maps[id.0];
                let keys = self.list_of(key);
                let values = self.list_of(value);
                let [key, value, keys, values] = [key, value, keys, values].map(|ty| self.show(ty));
                let methods = [
                    ("clear", "()".to_string(), false),
                    ("contains", format!("(key: {key}) -> bool"), true),
                    (
                        "get",
                        format!("(key: {key}, otherwise: {value}) -> {value}"),
                        true,
                    ),
                    ("keys", format!("() -> {keys}"), false),
                    ("remove", format!("(key: {key})"), true),
                    ("values", format!("() -> {values}"), false),
                ];
                let methods = methods
                    .iter()
                    .filter(|(name, ..)| can_change || !matches!(*name, "clear" | "remove"))
                    .map(|(name, detail, takes_values)| {
                        self.method_named(name, detail, *takes_values)
                    });
                let methods = methods.collect();
                self.offer(methods);
            }
            Type::Sync(id) => {
                let (kind, value) = self.syncs[id.0];
                let value = self.show(value);
                let methods = SYNC_METHODS.iter().filter(|(owner, ..)| *owner == kind);
                let methods = methods.map(|(_, name, _, takes_value, gives_value)| {
                    let params = if *takes_value {
                        format!("(value: {value})")
                    } else {
                        "()".to_string()
                    };
                    let result = gives_value.then_some(value.as_str());
                    let detail = self.declared(name, &params, result);
                    Completion::new(*name, "method", detail).called(*takes_value)
                });
                let methods = methods.collect();
                self.offer(methods);
            }
            Type::Pointer(_) => {
                if let Some(ty) = self.pointed_struct(ty) {
                    self.complete_value(ty, can_change);
                }
            }
            Type::String if self.is_high() => {
                let methods = [
                    ("contains", "(part: string) -> bool", true),
                    ("ends_with", "(part: string) -> bool", true),
                    ("find", "(part: string) -> int", true),
                    ("join", "(parts: list[string]) -> string", true),
                    ("length", "() -> int", false),
                    ("lower", "() -> string", false),
                    ("replace", "(old: string, new: string) -> string", true),
                    ("slice", "(start: int, end: int) -> string", true),
                    ("split", "(separator: string) -> list[string]", true),
                    ("starts_with", "(part: string) -> bool", true),
                    ("trim", "() -> string", false),
                    ("upper", "() -> string", false),
                ];
                let methods = methods.iter().map(|(name, detail, takes_values)| {
                    self.method_named(name, detail, *takes_values)
                });
                let methods = methods.collect();
                self.offer(methods);
            }
            Type::String if self.is_low() => {
                let detail = "parse::<T>()";
                self.offer(vec![Completion::new("parse", "method", detail)]);
            }
            _ => {}
        }
    }

    /// Offers the fields of a struct that the current module can use.
    pub(super) fn complete_fields(&mut self, id: StructId) {
        let info = &self.structs[id.0];
        let fields = info.fields.iter();
        let fields = fields.filter(|field| self.can_use(field.access, field.owner));
        let fields = fields.map(|field| {
            let ty = field.ty.map(|ty| self.show(ty)).unwrap_or_default();
            Completion::new(&field.name.text, "field", ty)
        });
        let fields = fields.collect();
        self.offer(fields);
        self.complete_methods(self.struct_type(id));
    }

    /// Offers the methods of a struct or enum that the current module can use.
    fn complete_methods(&mut self, ty: Type) {
        if let Some(base) = self.base_of(ty) {
            self.complete_methods(base);
        }
        let Some(owner) = self.owner_of(ty) else {
            return;
        };
        let Some(methods) = self.methods.get(&owner) else {
            return;
        };
        let methods = methods.iter().filter(|(name, item)| {
            ![DROP, INIT].contains(*name)
                && self.function_of(**item).takes_self()
                && self.can_use_item(**item)
        });
        let methods = methods.map(|(name, item)| {
            let mut method = self.describe(name, *item);
            method.kind = "method";
            method
        });
        let methods = methods.collect();
        self.offer(methods);
    }

    /// Offers the functions and constants of a type.
    fn complete_type(&mut self, owner: OwnerKey<'a>) {
        let mut current = Some(owner);
        while let Some(owner) = current {
            let functions = self.methods.get(&owner).into_iter().flatten();
            let functions = functions.filter(|(_, item)| {
                !self.function_of(**item).takes_self() && self.can_use_item(**item)
            });
            let mut found: Vec<_> = functions
                .map(|(name, item)| self.describe(name, *item))
                .collect();
            let constants = self.constants.get(&owner).into_iter().flatten();
            let constants = constants.filter(|found| self.can_use(found.declaration.access, owner));
            found.extend(constants.map(|found| self.describe_constant(found)));
            self.offer(found);
            current = self.base_key(owner);
        }
    }

    /// Offers what follows the name of a type that takes types.
    fn complete_template(&mut self, id: TemplateId) {
        let template = &self.templates[id.0];
        self.complete_type((template.module, &template.declaration.name().text));
        let Declaration::Enum(declaration) = self.templates[id.0].declaration else {
            return;
        };
        let variants = declaration.variants.iter().map(|variant| {
            let name = &variant.name.text;
            if variant.values.is_empty() {
                return Completion::new(name, "variant", "");
            }
            let values = variant.values.iter();
            let values: Vec<_> = values
                .map(|value| format!("{}: {}", value.name.text, value.ty))
                .collect();
            let detail = format!("{name}({})", values.join(", "));
            Completion::new(name, "variant", detail).called(true)
        });
        self.offer(variants.collect());
    }

    /// Offers the variants of an enum.
    pub(super) fn complete_variants(&mut self, id: StructId) {
        if let Some(owner) = self.owner_of(self.struct_type(id)) {
            self.complete_type(owner);
        }
        let info = &self.structs[id.0];
        let variants = info.variants.iter().flatten().map(|variant| {
            let values: Vec<_> = info.fields[variant.values.clone()]
                .iter()
                .map(|value| {
                    let ty = value.ty.map(|ty| self.show(ty)).unwrap_or_default();
                    format!("{}: {ty}", value.name.text)
                })
                .collect();
            let name = &variant.name.text;
            if values.is_empty() {
                return Completion::new(name, "variant", "");
            }
            let detail = format!("{name}({})", values.join(", "));
            Completion::new(name, "variant", detail).called(true)
        });
        let variants = variants.collect();
        self.offer(variants);
    }

    pub(super) fn describe(&self, name: &str, item: Item) -> Completion {
        if let Item::Memory(module, position) = item {
            let function = &self.modules[module].program.functions[position];
            let params = function.params.iter().map(|param| {
                let ty = param.ty.as_ref().map(ToString::to_string);
                format!("{}: {}", param.name.text, ty.unwrap_or_default())
            });
            let params: Vec<_> = params.collect();
            let result = function.result.as_ref().map(ToString::to_string);
            let result = result.filter(|ty| ty != "void");
            let params = format!("<{}>({})", function.types[0].text, params.join(", "));
            let detail = format!("fn {}", self.declared(name, &params, result.as_deref()));
            return Completion::new(name, "function", detail).called(!function.params.is_empty());
        }
        let (function, signature) = match item {
            Item::Function(id) => (self.bodies[id.0].function, &self.signatures[id.0]),
            Item::Generic(id) => {
                let generic = &self.generics[id.0];
                (generic.body.function, &generic.signature)
            }
            Item::Memory(..) => unreachable!("described above"),
            Item::Template(id) => {
                let declaration = self.templates[id.0].declaration;
                let noun = declaration.noun();
                let types = declaration.types().iter().map(|name| name.text.as_str());
                let types: Vec<_> = types.collect();
                let detail = format!("{noun} {name}[{}]", types.join(", "));
                let item = Completion::new(name, noun, detail);
                return if noun != "enum" && noun != "interface" {
                    item.called(true)
                } else {
                    item
                };
            }
            Item::Interface(_) => {
                return Completion::new(name, "interface", format!("interface {name}"));
            }
            Item::Struct(id) => {
                let noun = self.structs[id.0].noun();
                let item = Completion::new(name, noun, format!("{noun} {name}"));
                // An enum is not called itself, but its variants are.
                return if noun != "enum" {
                    item.called(true)
                } else {
                    item
                };
            }
        };
        let detail = self.signature(name, function, signature);
        Completion::new(name, "function", detail)
            .called(function.params.iter().any(|param| param.name.text != SELF))
    }

    /// How a file of this level declares a function.
    fn signature(&self, name: &str, function: &ast::Function, signature: &Signature) -> String {
        let types = signature.params.iter().chain(std::iter::repeat(&None));
        let params: Vec<_> = function
            .params
            .iter()
            .zip(types)
            .filter(|(param, _)| param.name.text != SELF)
            .map(|(param, ty)| {
                let mut shown = param.name.text.clone();
                if let Some(ty) = ty {
                    shown += &format!(": {}", self.show(*ty));
                }
                if let Some(default) = &param.default {
                    shown += &format!(" = {}", show_literal(default));
                }
                shown
            })
            .collect();
        let params = format!("({})", params.join(", "));
        let result = signature.result.filter(|ty| *ty != Type::Void);
        let result = result.map(|ty| self.show(ty));
        format!("fn {}", self.declared(name, &params, result.as_deref()))
    }

    /// Puts the type of a result where this level writes it.
    fn declared(&self, name: &str, params: &str, result: Option<&str>) -> String {
        match result {
            None => format!("{name}{params}"),
            Some(ty) if self.is_high() => format!("{name}{params} -> {ty}"),
            Some(ty) => format!("{ty} {name}{params}"),
        }
    }

    /// A method, from its name and `(parameters)` or `(parameters) -> result`.
    fn method_named(&self, name: &str, detail: &str, takes_values: bool) -> Completion {
        let detail = match detail.split_once(" -> ") {
            Some((params, result)) => self.declared(name, params, Some(result)),
            None => self.declared(name, detail, None),
        };
        Completion::new(name, "method", detail).called(takes_values)
    }
}

/// The default of a parameter, as it is written.
pub(super) fn show_literal(value: &ast::Expr) -> String {
    match &value.kind {
        ast::ExprKind::Int(value) => value.to_string(),
        ast::ExprKind::Float(value, _) => format!("{value:?}"),
        ast::ExprKind::Bool(value) => value.to_string(),
        ast::ExprKind::Str(value) => format!("{value:?}"),
        ast::ExprKind::Char(value) => super::show_char(i128::from(u32::from(*value))),
        ast::ExprKind::Unary { operand, .. } => format!("-{}", show_literal(operand)),
        _ => "...".to_string(),
    }
}
