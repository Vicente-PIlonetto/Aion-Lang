//! What a program declares outside function bodies: functions, structs and
//! imports.

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use super::enums::TAG;
use super::generics::{Generic, GenericId, is_generic};
use super::objects::{INIT, OwnerKey};
use super::results::Body;
use super::templates::{Declaration, TemplateId};
use super::uses::Meaning;
use super::{Checker, MAIN, MARKER, Module, SELF, is_print};

use crate::hir::{self, FunctionId, InterfaceId, StructId, Type};
use isimud_ast as ast;
use isimud_diagnostics::{Diagnostic, Span};

/// The name of the type of lists, unless a file gives it to something else.
const LIST: &str = "list";

/// The same for maps.
const MAP: &str = "map";

/// How many values a struct may hold, counting those inside its fields. Structs
/// are copied whole, and nesting them multiplies their size.
const MAX_STRUCT_SIZE: usize = 1000;

#[derive(Clone, Copy)]
pub(super) enum Item {
    Function(FunctionId),
    /// A function that leaves out the type of a parameter.
    Generic(GenericId),
    /// A function of the library that takes a type, by its place there.
    Memory(usize, usize),
    Struct(StructId),
    /// A struct or enum that takes types.
    Template(TemplateId),
    Interface(InterfaceId),
}

/// What names mean in a module, outside its functions.
#[derive(Default)]
pub(super) struct Names<'a> {
    /// The items it declares.
    pub items: HashMap<&'a str, Item>,
    /// The items it imports by name.
    pub imported: HashMap<&'a str, Item>,
    /// The module of each constant it imports by name.
    pub imported_constants: HashMap<&'a str, usize>,
    /// The indices of the modules it imports.
    pub modules: HashMap<&'a str, usize>,
    /// What it imports from languages in processes of their own.
    pub guests: HashMap<&'a str, super::guests::Imported>,
}

/// A function's types. `None` stands for a type that is wrong and already
/// reported.
#[derive(Clone, Default)]
pub(super) struct Signature {
    pub params: Vec<Option<Type>>,
    pub result: Option<Type>,
    /// Whether the result type was left out and is not known yet.
    pub is_pending: bool,
    /// In a version of a function that takes types, those types.
    pub arguments: Vec<Type>,
}

/// A struct or an enum.
pub(super) struct Struct<'a> {
    pub module: usize,
    pub is_public: bool,
    pub name: &'a ast::Name,
    /// For an enum, the values of all its variants.
    pub fields: Vec<Field<'a>>,
    /// Only for enums.
    pub variants: Option<Vec<Variant<'a>>>,
    pub size: Size,
    pub is_class: bool,
    /// Whether it has no objects of its own.
    pub is_abstract: bool,
    /// The class that this one extends, whose fields come first.
    pub base: Option<StructId>,
    /// Whether `fields` has those of that class too.
    pub has_inherited: bool,
    /// Those that it names itself.
    pub interfaces: Vec<InterfaceId>,
    /// Its own `drop` and those that it inherits.
    pub drops: Vec<hir::Drop>,
    /// Set for a version of a struct that takes types, with those types.
    pub template: Option<TemplateId>,
    pub arguments: Vec<Type>,
    /// How many names of types it has in its own name.
    pub weight: usize,
}

pub(super) struct Variant<'a> {
    pub name: &'a ast::Name,
    /// Its values among the fields of the enum.
    pub values: Range<usize>,
}

impl Struct<'_> {
    /// Whether it holds the values of a tuple, whose types are `arguments`.
    pub fn is_tuple(&self) -> bool {
        self.name.text.is_empty()
    }

    pub fn noun(&self) -> &'static str {
        if self.variants.is_some() {
            "enum"
        } else if self.is_class {
            "class"
        } else {
            "struct"
        }
    }

    pub fn lower(&self) -> hir::Struct {
        let tag = self.variants.is_some().then_some(TAG);
        let fields = self.fields.iter().filter_map(|field| field.ty);
        let shape = |name: &ast::Name, values: Range<usize>| hir::Shape {
            name: name.text.clone(),
            fields: values
                .map(|index| {
                    let place = index + usize::from(tag.is_some());
                    (place, self.fields[index].name.text.clone())
                })
                .collect(),
        };
        let mut fields: Vec<_> = tag.into_iter().chain(fields).collect();
        if fields.is_empty() {
            // A class can have none, but a struct has to.
            fields.push(Type::Bool);
        }
        hir::Struct {
            is_cyclic: false,
            fields,
            shapes: match &self.variants {
                Some(variants) => variants
                    .iter()
                    .map(|variant| shape(variant.name, variant.values.clone()))
                    .collect(),
                None => vec![shape(self.name, 0..self.fields.len())],
            },
            is_enum: tag.is_some(),
            is_tuple: self.is_tuple(),
            is_class: self.is_class,
            is_ordered: false,
            drops: self.drops.clone(),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Field<'a> {
    pub access: ast::Access,
    /// Where it is declared, which for one of a class can be elsewhere.
    pub module: usize,
    /// The type that declares it, with the same module.
    pub owner: OwnerKey<'a>,
    /// The value it has if none is given.
    pub default: Option<&'a ast::Expr>,
    pub name: &'a ast::Name,
    /// `None` if the type is wrong and already reported.
    pub ty: Option<Type>,
}

impl Field<'_> {
    /// Whether it has a value even if none is given.
    pub fn can_be_left_out(&self) -> bool {
        self.default.is_some() || matches!(self.ty, Some(Type::Optional(_)))
    }
}

#[derive(Clone, Copy)]
pub(super) enum Size {
    Unknown,
    /// Being computed, so finding it again means the struct contains itself.
    Pending,
    Known(usize),
}

impl<'a> Checker<'a> {
    /// Declares, resolves and checks all items, before any function body.
    /// Returns the `main` function of the program.
    pub(super) fn items(&mut self) -> Option<FunctionId> {
        self.for_each_module(Self::declare_items);
        self.for_each_module(Self::declare_constants);
        self.for_each_module(Self::declare_shared);
        self.order_starts();
        let main = match self.names[0].items.get(MAIN) {
            Some(Item::Function(id)) => Some(*id),
            // The error about its parameters is enough.
            Some(Item::Generic(_)) => Some(FunctionId(0)),
            _ => None,
        };
        self.find_guest();
        self.for_each_module(Self::resolve_imports);
        self.for_each_module(Self::resolve_interfaces);
        self.check_templates();

        // Ids follow the order of declaration.
        let mut next = 0;
        self.for_each_module(|checker, module| {
            let structs = module.program.structs.iter();
            for declaration in structs.filter(|declaration| declaration.types.is_empty()) {
                checker.structs[next].fields = checker.fields(declaration);
                next += 1;
            }
            let enums = module.program.enums.iter();
            for declaration in enums.filter(|declaration| declaration.types.is_empty()) {
                let (fields, variants) = checker.variants(declaration);
                checker.structs[next].fields = fields;
                checker.structs[next].variants = Some(variants);
                next += 1;
            }
        });
        self.finish_structs();
        for index in 0..self.bodies.len() {
            self.signatures[index] = self.resolve_signature(self.bodies[index]);
        }
        for index in 0..self.generics.len() {
            self.generics[index].signature = self.resolve_signature(self.generics[index].body);
        }
        self.for_each_module(Self::check_interfaces);
        self.for_each_module(Self::check_prototypes);
        self.for_each_module(Self::check_members);
        self.for_each_module(Self::check_field_defaults);
        self.find_replaced();
        self.make_choosers();
        self.check_extended();
        self.check_drops();
        self.find_constants();
        main
    }

    fn declare_items(&mut self, module: &'a Module) {
        let mut items = Vec::new();
        for (position, function) in module.program.functions.iter().enumerate() {
            let body = Body {
                module: self.module,
                position,
                function,
                version: None,
                shares_fields: false,
            };
            // The compiler itself defines those of `std.memory`.
            let item = if module.name == "std.memory" && !function.types.is_empty() {
                Item::Memory(self.module, position)
            } else if is_generic(function) {
                self.check_type_names(&function.types);
                self.generics.push(Generic::new(body));
                Item::Generic(GenericId(self.generics.len() - 1))
            } else {
                self.bodies.push(body);
                self.signatures.push(Signature::default());
                Item::Function(FunctionId(self.bodies.len() - 1))
            };
            if let Some(owner) = &function.owner {
                self.declare_method(owner, &function.name, item);
                continue;
            }
            if let (true, Item::Function(id)) = (self.starts_file(function), item) {
                self.starts.push(id);
                continue;
            }
            items.push((&function.name, item));
            if function.is_script && self.module != 0 {
                self.diagnostics.push(
                    Diagnostic::error(
                        function.name.span,
                        "only the main file can have statements other than `name = value` outside functions",
                    )
                    .with_help("move them into a function"),
                );
            }
        }
        for declaration in &module.program.structs {
            let item = if declaration.types.is_empty() {
                let item = self.declare_type(declaration.is_public, &declaration.name, None);
                if let Some(found) = self.structs.last_mut() {
                    found.is_class = declaration.is_class;
                    found.is_abstract = declaration.is_abstract;
                }
                item
            } else {
                self.declare_template(Declaration::Struct(declaration))
            };
            items.push((&declaration.name, item));
        }
        for declaration in &module.program.enums {
            let variants = Some(Vec::new());
            let item = if declaration.types.is_empty() {
                self.declare_type(declaration.is_public, &declaration.name, variants)
            } else {
                self.declare_template(Declaration::Enum(declaration))
            };
            items.push((&declaration.name, item));
        }
        for declaration in &module.program.interfaces {
            let item = if declaration.types.is_empty() {
                self.declare_interface(declaration)
            } else {
                self.declare_template(Declaration::Interface(declaration))
            };
            self.declare_interface_methods(declaration, item);
            items.push((&declaration.name, item));
        }
        // Of two items with one name, the second is the mistake.
        items.sort_by_key(|(name, _)| name.span.start);
        for (name, item) in items {
            let text = name.text.as_str();
            if is_print(text) {
                self.error(
                    name.span,
                    format!("`{text}` is a built-in function and cannot be redefined"),
                );
            } else if self.basic_type(text).is_some() {
                self.type_name_reused(name);
            } else if self.names[self.module].items.contains_key(text) {
                self.error(name.span, format!("`{text}` is already defined"));
            } else {
                self.names[self.module].items.insert(text, item);
            }
        }
    }

    fn declare_type(
        &mut self,
        is_public: bool,
        name: &'a ast::Name,
        variants: Option<Vec<Variant<'a>>>,
    ) -> Item {
        self.structs.push(Struct {
            module: self.module,
            is_public,
            name,
            fields: Vec::new(),
            variants,
            size: Size::Unknown,
            is_class: false,
            is_abstract: false,
            base: None,
            has_inherited: false,
            interfaces: Vec::new(),
            drops: Vec::new(),
            template: None,
            arguments: Vec::new(),
            weight: 1,
        });
        Item::Struct(StructId(self.structs.len() - 1))
    }

    /// Whether an item could be confused with a module, as `name.x` can be a
    /// variant.
    fn is_enum(&self, item: Option<Item>) -> bool {
        match item {
            Some(Item::Struct(id)) => self.structs[id.0].variants.is_some(),
            Some(Item::Template(id)) => {
                matches!(self.templates[id.0].declaration, Declaration::Enum(_))
            }
            _ => false,
        }
    }

    fn resolve_imports(&mut self, module: &'a Module) {
        for (import, &target) in module.program.imports.iter().zip(&module.imports) {
            self.means(import.path.span, Meaning::Module(target));
            if let ast::ImportKind::Module { name } = &import.kind {
                if name.span.start >= import.path.span.end {
                    self.means(name.span, Meaning::Module(target));
                }
            }
            if let Some(language) = self.imports_guest(import, target) {
                self.import_guest(import, target, language);
                continue;
            }
            match &import.kind {
                ast::ImportKind::Module { name } if self.is_enum(self.item_named(&name.text)) => {
                    self.already_defined(name);
                }
                ast::ImportKind::Module { name } => {
                    let names = &mut self.names[self.module];
                    let text = name.text.as_str();
                    if names.modules.contains_key(text) || names.guests.contains_key(text) {
                        self.already_imported(name, &import.path);
                    } else {
                        names.modules.insert(&name.text, target);
                    }
                }
                ast::ImportKind::Items(names) => {
                    for name in names {
                        self.import_item(target, name);
                    }
                }
            }
        }
    }

    fn import_item(&mut self, target: usize, name: &'a ast::Name) {
        let mut constants = self.constants.get(&(target, "")).into_iter().flatten();
        if constants.any(|found| found.declaration.name.text == name.text) {
            if self.item_named(&name.text).is_some() || self.constant_named(&name.text).is_some() {
                self.already_defined(name);
            } else if self.can_import_constant(target, name) {
                let names = &mut self.names[self.module];
                names.imported_constants.insert(&name.text, target);
                self.means_constant((target, ""), &name.text, name.span);
            }
            return;
        }
        let Some(item) = self.item_of(target, name) else {
            return;
        };
        let is_module = self.module_named(&name.text).is_some();
        let is_constant = self.constant_named(&name.text).is_some();
        if is_constant
            || self.item_named(&name.text).is_some()
            || self.names[self.module]
                .guests
                .contains_key(name.text.as_str())
            || is_module && self.is_enum(Some(item))
        {
            self.already_defined(name);
            return;
        }
        self.names[self.module].imported.insert(&name.text, item);
    }

    /// Compares the functions declared without a body with those that have one.
    fn check_prototypes(&mut self, module: &'a Module) {
        for wanted in &module.program.prototypes {
            let name = &wanted.name.text;
            let item = self.names[self.module].items.get(name.as_str()).copied();
            let Some(item @ (Item::Function(_) | Item::Generic(_))) = item else {
                let message = format!("`{name}` is declared here, but nothing defines it");
                self.diagnostics.push(
                    Diagnostic::error(wanted.name.span, message)
                        .with_help("write the function with its body in this file"),
                );
                continue;
            };
            let found = self.function_of(item);
            let shown = |function: &ast::Function| {
                let types = function.params.iter().map(|param| {
                    let ty = param.ty.as_ref();
                    ty.map_or("any".to_string(), |ty| ty.to_string())
                });
                let types: Vec<_> = types.collect();
                let result = function.result.as_ref();
                let result = result.map_or("void".to_string(), |ty| ty.to_string());
                let end = if function.throws { " throws" } else { "" };
                format!("fn {result} {name}({}){end}", types.join(", "))
            };
            let (wanted_text, found_text) = (shown(wanted), shown(found));
            if wanted_text != found_text {
                let message =
                    format!("`{name}` is defined in another way than it is declared here");
                self.diagnostics.push(
                    Diagnostic::error(wanted.name.span, message)
                        .with_help(format!("it is `{found_text}`, but this is `{wanted_text}`")),
                );
            }
        }
    }

    pub(super) fn already_imported(&mut self, name: &ast::Name, path: &ast::Path) {
        let message = format!("a module named `{}` is already imported", name.text);
        self.diagnostics
            .push(Diagnostic::error(name.span, message).with_help(format!(
                "give it another name, as in `import {path} as other`"
            )));
    }

    pub(super) fn already_defined(&mut self, name: &ast::Name) {
        let text = &name.text;
        self.error(
            name.span,
            format!("`{text}` is already defined or imported"),
        );
    }

    /// Finds an item of a module, which must be public unless the module is the
    /// current one.
    pub(super) fn item_of(&mut self, module: usize, name: &ast::Name) -> Option<Item> {
        let text = &name.text;
        let path = &self.modules[module].name;
        let Some(&item) = self.names[module].items.get(text.as_str()) else {
            let mut constants = self.constants.get(&(module, "")).into_iter().flatten();
            if constants.any(|found| found.declaration.name.text == *text) {
                self.error(name.span, format!("`{text}` is a constant, not a function"));
                return None;
            }
            self.error(name.span, format!("module `{path}` has no `{text}`"));
            return None;
        };
        if !self.is_public(item) && module != self.module {
            let keyword = match item {
                Item::Struct(id) => self.structs[id.0].noun(),
                Item::Template(id) => self.templates[id.0].declaration.noun(),
                Item::Interface(_) => "interface",
                _ => "fn",
            };
            self.diagnostics.push(
                Diagnostic::error(
                    name.span,
                    format!("`{text}` of module `{path}` is not public"),
                )
                .with_help(format!("declare it as `public {keyword} {text}`")),
            );
            return None;
        }
        self.means(name.span, Meaning::Item(item));
        Some(item)
    }

    pub(super) fn is_public(&self, item: Item) -> bool {
        match item {
            Item::Function(id) => self.bodies[id.0].function.is_public,
            Item::Generic(id) => self.generics[id.0].body.function.is_public,
            Item::Memory(..) => true,
            Item::Struct(id) => self.structs[id.0].is_public,
            Item::Template(id) => self.templates[id.0].declaration.is_public(),
            Item::Interface(id) => self.interfaces[id.0].declaration.is_public,
        }
    }

    /// Finds an item the current module can use without naming a module.
    pub(super) fn item_named(&self, name: &str) -> Option<Item> {
        let names = &self.names[self.module];
        names
            .items
            .get(name)
            .or_else(|| names.imported.get(name))
            .copied()
    }

    /// The index of a module the current one imports.
    pub(super) fn module_named(&self, name: &str) -> Option<usize> {
        self.names[self.module].modules.get(name).copied()
    }

    pub(super) fn type_name_reused(&mut self, name: &ast::Name) {
        let text = &name.text;
        self.error(
            name.span,
            format!("`{text}` is a built-in type and cannot be redefined"),
        );
    }

    // Types

    pub(super) fn fields(&mut self, declaration: &'a ast::Struct) -> Vec<Field<'a>> {
        if declaration.fields.is_empty() && !declaration.is_class {
            self.error(declaration.name.span, "a struct needs at least one field");
        }
        let mut fields: Vec<Field> = Vec::new();
        let mut seen = HashSet::new();
        for field in &declaration.fields {
            let name = field.name.text.as_str();
            if !seen.insert(name) {
                self.error(
                    field.name.span,
                    format!("field `{name}` is already declared"),
                );
                continue;
            }
            let owner = (self.module, declaration.name.text.as_str());
            if self
                .methods
                .get(&owner)
                .is_some_and(|methods| methods.contains_key(name))
            {
                let message = format!("`{name}` is already the name of a method");
                self.error(field.name.span, message);
            }
            let ty = self.value_type(&field.ty);
            let is_seen = matches!(field.access, ast::Access::Public | ast::Access::Protected);
            if declaration.is_public && is_seen {
                self.reject_private(ty, &field.ty, "this field");
            }
            fields.push(Field {
                access: field.access,
                module: self.module,
                owner,
                default: field.default.as_ref(),
                name: &field.name,
                ty,
            });
        }
        fields
    }

    /// The values of all variants, and the variants.
    pub(super) fn variants(
        &mut self,
        declaration: &'a ast::Enum,
    ) -> (Vec<Field<'a>>, Vec<Variant<'a>>) {
        if declaration.variants.is_empty() {
            self.error(declaration.name.span, "an enum needs at least one variant");
        }
        let mut fields: Vec<Field> = Vec::new();
        let mut variants = Vec::new();
        let mut seen = HashSet::new();
        for variant in &declaration.variants {
            let name = variant.name.text.as_str();
            if !seen.insert(name) {
                self.error(
                    variant.name.span,
                    format!("variant `{name}` is already declared"),
                );
            }
            let start = fields.len();
            let mut seen_values = HashSet::new();
            for value in &variant.values {
                let text = value.name.text.as_str();
                if !seen_values.insert(text) {
                    self.error(
                        value.name.span,
                        format!("value `{text}` is already declared"),
                    );
                }
                let ty = self.value_type(&value.ty);
                if declaration.is_public {
                    self.reject_private(ty, &value.ty, &format!("variant `{name}`"));
                }
                fields.push(Field {
                    access: ast::Access::Public,
                    module: self.module,
                    owner: (self.module, &declaration.name.text),
                    default: None,
                    name: &value.name,
                    ty,
                });
            }
            variants.push(Variant {
                name: &variant.name,
                values: start..fields.len(),
            });
        }
        (fields, variants)
    }

    /// Counts the values in a struct, itself included, and reports structs that
    /// contain themselves or are too large. `depth` counts the structs around it.
    pub(super) fn size_of(&mut self, id: StructId, depth: usize) -> usize {
        if let Size::Known(size) = self.structs[id.0].size {
            return size;
        }
        self.structs[id.0].size = Size::Pending;
        let mut total = 1usize;
        for index in 0..self.structs[id.0].fields.len() {
            let field = self.structs[id.0].fields[index];
            let Some(Type::Struct(inner)) = field.ty.map(|ty| self.repeated(ty)) else {
                total = total.saturating_add(1);
                continue;
            };
            if matches!(self.structs[inner.0].size, Size::Pending) {
                let found = &self.structs[inner.0];
                let (noun, name) = (found.noun(), &found.name.text);
                let diagnostic =
                    Diagnostic::error(field.name.span, format!("{noun} `{name}` contains itself"))
                        .with_help("its values are held directly, so it would never end");
                self.report_in_struct(id, diagnostic);
                self.structs[id.0].fields[index].ty = None;
            } else if depth < MAX_STRUCT_SIZE {
                total = total.saturating_add(self.size_of(inner, depth + 1));
            } else {
                total = usize::MAX;
            }
        }
        if total > MAX_STRUCT_SIZE {
            let name = self.structs[id.0].name;
            let noun = self.structs[id.0].noun();
            let diagnostic =
                Diagnostic::error(name.span, format!("{noun} `{}` is too large", name.text))
                    .with_help(format!(
                        "it can hold {MAX_STRUCT_SIZE} values, counting those inside its fields"
                    ));
            self.report_in_struct(id, diagnostic);
            // Structs that hold this one would only repeat the error.
            total = 1;
        }
        self.structs[id.0].size = Size::Known(total);
        total
    }

    fn resolve_signature(&mut self, body: Body<'a>) -> Signature {
        let function = body.function;
        self.module = body.module;
        let names = function.types.iter();
        self.type_arguments = names.map(|name| (name.text.as_str(), None)).collect();
        let params: Vec<_> = function
            .params
            .iter()
            .map(|param| self.variable_type(param.ty.as_ref()?))
            .collect();
        self.check_defaults(function, &params);
        let result = match &function.result {
            Some(ty) => self.resolve_type(ty),
            None => Some(Type::Void),
        };
        self.check_linkage(function, &params, result);
        let is_main = self.module == 0 && function.name.text == MAIN && function.owner.is_none();
        // High-level functions may leave the type for `check_functions` to find.
        let is_init = function.name.text == INIT && function.takes_self();
        let is_pending = self.is_high()
            && function.result.is_none()
            && !is_main
            && !function.is_abstract
            && !is_init
            && !self.is_dispatcher(function);
        if function.is_public {
            let user = format!("function `{}`", function.name.text);
            for (param, ty) in function.params.iter().zip(&params) {
                if let Some(written) = param.ty.as_ref().filter(|_| param.name.text != SELF) {
                    self.reject_private(*ty, written, &user);
                }
            }
            if let Some(written) = &function.result {
                self.reject_private(result, written, &user);
            }
        }
        self.check_bounds(&function.bounds);
        self.type_arguments.clear();
        if function.linkage != ast::Linkage::Isimud && !function.types.is_empty() {
            let message = "a function that takes types has no name for C";
            self.error(function.types[0].span, message);
        }
        let returns_value = result.is_some_and(|ty| ty != Type::Void);
        if is_main && !function.types.is_empty() {
            self.error(function.types[0].span, "`main` cannot take types");
        } else if is_main && (returns_value || !params.is_empty()) {
            self.error(
                function.name.span,
                "`main` cannot take parameters or return a value",
            );
        }
        let errors = self.diagnostics.drain(..);
        self.reported
            .extend(errors.map(|error| (body.module, error)));
        Signature {
            params,
            result: result.filter(|_| !is_pending),
            is_pending,
            arguments: Vec::new(),
        }
    }

    /// Checks the values that parameters take when a call leaves them out.
    fn check_defaults(&mut self, function: &ast::Function, params: &[Option<Type>]) {
        let mut had_default = false;
        for (param, ty) in function.params.iter().zip(params) {
            let Some(default) = &param.default else {
                if had_default {
                    let message = format!(
                        "`{}` needs a default too, since the parameter before it has one",
                        param.name.text
                    );
                    self.error(param.name.span, message);
                }
                continue;
            };
            had_default = true;
            if !super::objects::is_plain(default) {
                self.needs_plain("a default", default.span);
                continue;
            }
            // Without its own type, the parameter takes that of the default.
            let value = self.expr(default, *ty);
            if ty.is_some() {
                self.expect(value, *ty);
            }
        }
    }

    /// Reports a struct that `user`, which is public, would give to files that
    /// cannot use it.
    fn reject_private(&mut self, ty: Option<Type>, written: &ast::TypeRef, user: &str) {
        for part in written.args.iter().chain(written.element.as_deref()) {
            // Its errors are those of the whole type.
            let errors = self.diagnostics.len();
            let ty = self.resolve_type(part);
            self.diagnostics.truncate(errors);
            self.reject_private(ty, part, user);
        }
        let (found, is_public, noun) = match ty.map(|ty| self.innermost(ty)) {
            Some(Type::Struct(id) | Type::Class(id) | Type::Optional(id)) => {
                let found = &self.structs[id.0];
                (found.name, found.is_public, found.noun())
            }
            Some(Type::Interface(id)) => {
                let found = self.interfaces[id.0].declaration;
                (&found.name, found.is_public, "interface")
            }
            _ => return,
        };
        let name = &written.name.text;
        if found.text == *name && !is_public {
            self.diagnostics.push(
                Diagnostic::error(
                    written.name.span,
                    format!("`{name}` is not public, but {user} is"),
                )
                .with_help(format!("declare it as `public {noun} {name}`")),
            );
        }
    }

    pub(super) fn resolve_type(&mut self, ty: &ast::TypeRef) -> Option<Type> {
        let can_be_loan = std::mem::take(&mut self.can_be_loan);
        if ty.holding != ast::Holding::Plain {
            if ty.holding != ast::Holding::Own && !can_be_loan {
                let message = "a loan can only be a parameter or a variable of a function";
                self.diagnostics.push(
                    Diagnostic::error(ty.name.span, message)
                        .with_help("have an owner there, or a pointer"),
                );
                return None;
            }
            let like = self.resolve_type(&ast::TypeRef {
                holding: ast::Holding::Plain,
                ..ty.clone()
            })?;
            return Some(self.held_type(ty.holding, like));
        }
        if ty.pointers == 0 {
            let found = self.resolve_direct(ty)?;
            self.check_holder_later(found, ty.name.span)?;
            return match found {
                Type::Class(id) if ty.is_optional => Some(Type::Optional(id)),
                Type::Optional(_) => Some(found),
                _ if ty.is_optional => {
                    let shown = self.show(found);
                    let message = format!("`{shown}` cannot be `null`");
                    self.diagnostics.push(
                        Diagnostic::error(ty.name.span, message)
                            .with_help("only objects of classes can, so remove the `?`"),
                    );
                    None
                }
                _ => Some(found),
            };
        }
        let mut found = self.value_type(&ast::TypeRef {
            pointers: 0,
            ..ty.clone()
        })?;
        self.check_later(found, ty.name.span)?;
        for _ in 0..ty.pointers {
            found = self.pointer_to(found);
        }
        Some(found)
    }

    /// Checks that a type can be in plain memory, once the fields of structs are known.
    fn check_later(&mut self, ty: Type, span: Span) -> Option<()> {
        if self.has_fields {
            return self.check_pointee(ty, span);
        }
        // A struct may point to one whose fields are not known yet, such as itself.
        self.unchecked_pointers.push((self.module, span, ty));
        Some(())
    }

    fn check_holder_later(&mut self, ty: Type, span: Span) -> Option<()> {
        if !matches!(
            ty,
            Type::List(_)
                | Type::Map(_)
                | Type::Sync(_)
                | Type::Array(_)
                | Type::Closure(_)
                | Type::Function(_)
                | Type::Struct(_)
        ) {
            return Some(());
        }
        if self.has_fields {
            return self.check_holder(ty, span);
        }
        self.unchecked_holders.push((self.module, span, ty));
        Some(())
    }

    /// The type of a parameter or variable of a function, which can be a loan.
    pub(super) fn variable_type(&mut self, written: &ast::TypeRef) -> Option<Type> {
        self.can_be_loan = true;
        self.value_type(written)
    }

    /// Resolves a type without looking at the `*` before it.
    fn resolve_direct(&mut self, ty: &ast::TypeRef) -> Option<Type> {
        if ty.shape == ast::Shape::Function {
            return self.function_type(ty);
        }
        if ty.shape == ast::Shape::Tuple {
            let types: Vec<_> = ty.args.iter().map(|ty| self.value_type(ty)).collect();
            return Some(self.tuple_of(types.into_iter().collect::<Option<_>>()?));
        }
        if let (Some(element), true) = (&ty.element, ty.shape != ast::Shape::Named) {
            let found = self.value_type(element)?;
            let ty = match &ty.shape {
                ast::Shape::Array(length) => {
                    let length = self.length_of(length)?;
                    self.array_of(found, length)
                }
                _ => self.view_of(found),
            };
            self.check_later(ty, element.name.span)?;
            return Some(ty);
        }
        let name = &ty.name;
        if ty.module.is_none() {
            let mut arguments = self.type_arguments.iter();
            if let Some(&(_, given)) = arguments.find(|(other, _)| *other == name.text) {
                if !ty.args.is_empty() {
                    self.error(name.span, format!("`{}` takes no types", name.text));
                    return None;
                }
                return given;
            }
        }
        if name.text == MARKER {
            self.complete_types(ty.module.as_ref());
        }
        let is_list = name.text == LIST && ty.module.is_none() && self.item_named(LIST).is_none();
        let is_map = name.text == MAP && ty.module.is_none() && self.item_named(MAP).is_none();
        if is_map {
            let [key, value] = ty.args.as_slice() else {
                self.diagnostics.push(
                    Diagnostic::error(name.span, "a `map` needs the types of its keys and values")
                        .with_help("write them in brackets, as in `map[string, bool]`"),
                );
                return None;
            };
            let key_span = key.name.span;
            let (key, value) = (self.value_type(key), self.value_type(value));
            let key = self.valid_key(key?, key_span)?;
            return Some(self.map_of(key, value?));
        }
        if is_list {
            if let [element] = ty.args.as_slice() {
                let element = self.value_type(element)?;
                return Some(self.list_of(element));
            }
            if !ty.args.is_empty() {
                self.error(name.span, "a `list` has a single type of elements");
                return None;
            }
            let example = self.show(self.default_int());
            self.diagnostics.push(
                Diagnostic::error(name.span, "a `list` needs the type of its elements")
                    .with_help(format!("write it in brackets, as in `list[{example}]`")),
            );
            return None;
        }
        if let (Some(kind), None) = (self.sync_named(&name.text), &ty.module) {
            return self.sync_type(kind, ty);
        }
        let item = if let Some(module) = &ty.module {
            let Some(target) = self.module_named(&module.text) else {
                self.unknown_module(module);
                return None;
            };
            self.means(module.span, Meaning::Module(target));
            self.item_of(target, name)?
        } else if let (Some(_), false) = (self.basic_type(&name.text), ty.args.is_empty()) {
            self.error(name.span, format!("`{}` takes no types", name.text));
            return None;
        } else if let Some(ty) = self.basic_type(&name.text) {
            if ty == Type::String {
                self.uses_string(name.span);
            }
            if self.is_low() && matches!(name.text.as_str(), "int" | "uint" | "float") {
                let (text, sized) = (&name.text, self.show(ty));
                self.diagnostics.push(
                    Diagnostic::error(name.span, format!("there is no `{text}` at the low level"))
                        .with_help(format!(
                            "name the size, as in `{sized}`, which is the same type"
                        )),
                );
                return None;
            }
            return Some(ty);
        } else if let Some(item) = self.item_named(&name.text) {
            self.means(name.span, Meaning::Item(item));
            item
        } else if name.text == "char" {
            self.diagnostics.push(
                Diagnostic::error(name.span, "there is no `char` at the high level")
                    .with_help("use `string`, which can have a single character"),
            );
            return None;
        } else {
            let mut error = Diagnostic::error(name.span, format!("unknown type `{}`", name.text));
            if matches!(name.text.as_str(), "tuple" | "Tuple") {
                error = error.with_help("the type of a tuple is written `(int, string)`");
            }
            self.diagnostics.push(error);
            return None;
        };
        match item {
            Item::Struct(_) | Item::Interface(_) if !ty.args.is_empty() => {
                self.error(name.span, format!("`{}` takes no types", name.text));
                None
            }
            Item::Struct(id) => Some(self.struct_type(id)),
            Item::Interface(id) => Some(Type::Interface(id)),
            Item::Template(id) => {
                let names = self.templates[id.0].declaration.types();
                let types = self.given_types(name, names, &ty.args)?;
                self.instantiate(id, types, name.span)
            }
            Item::Function(_) | Item::Generic(_) | Item::Memory(..) => {
                self.error(
                    name.span,
                    format!("`{}` is a function, not a type", name.text),
                );
                None
            }
        }
    }

    pub(super) fn unknown_module(&mut self, name: &ast::Name) {
        self.error(name.span, format!("unknown module `{}`", name.text));
    }

    /// Resolves the type of a variable, parameter or field.
    pub(super) fn value_type(&mut self, written: &ast::TypeRef) -> Option<Type> {
        let ty = self.resolve_type(written)?;
        if ty == Type::Void {
            self.error(
                written.name.span,
                "`void` can only be used as a result type",
            );
            return None;
        }
        Some(ty)
    }

    /// How messages name a type. Structs of other modules are qualified, as two
    /// modules may use the same name.
    pub(super) fn show(&self, ty: Type) -> String {
        match ty {
            Type::Int(int) if self.is_low() => int.sized_name(),
            Type::Int(int) => int.to_string(),
            Type::Float(32) => "f32".to_string(),
            Type::Float(_) if self.is_low() => "f64".to_string(),
            Type::Float(_) => "float".to_string(),
            Type::Decimal => "decimal".to_string(),
            Type::Bool => "bool".to_string(),
            Type::String => "string".to_string(),
            Type::Char => "char".to_string(),
            Type::Error => "error".to_string(),
            Type::Any => "any".to_string(),
            Type::Interface(id) => {
                let found = &self.interfaces[id.0];
                let mut shown = found.declaration.name.text.clone();
                if found.module != self.module {
                    shown = format!("{}.{shown}", self.modules[found.module].name);
                }
                if !found.arguments.is_empty() {
                    let types = found.arguments.iter().map(|ty| self.show(*ty));
                    let types: Vec<_> = types.collect();
                    shown = format!("{shown}[{}]", types.join(", "));
                }
                shown
            }
            Type::Void => "void".to_string(),
            Type::List(id) => format!("{LIST}[{}]", self.show(self.lists[id.0])),
            Type::Map(id) => {
                let (key, value) = self.maps[id.0];
                format!("{MAP}[{}, {}]", self.show(key), self.show(value))
            }
            Type::Pointer(id) => format!("*{}", self.show(self.pointers[id.0])),
            Type::Owner(held) => format!("own {}", self.show(held.like())),
            Type::Loan(held, false) => format!("ref {}", self.show(held.like())),
            Type::Loan(held, true) => format!("ref var {}", self.show(held.like())),
            Type::Array(id) => {
                let (element, length) = self.arrays[id.0];
                format!("[{}; {length}]", self.show(element))
            }
            Type::View(id) => format!("[]{}", self.show(self.views[id.0])),
            Type::Function(id) | Type::Closure(id) => {
                let (params, result) = &self.callables[id.0];
                let result = match result {
                    Type::Void => String::new(),
                    ty => format!(" {}", self.show(*ty)),
                };
                let params: Vec<_> = params.iter().map(|ty| self.show(*ty)).collect();
                format!("fn{result}({})", params.join(", "))
            }
            Type::Sync(id) => {
                let (kind, value) = self.syncs[id.0];
                format!("{}[{}]", kind.name(), self.show(value))
            }
            Type::Optional(id) => format!("{}?", self.show(Type::Class(id))),
            Type::Struct(id) if self.structs[id.0].is_tuple() => {
                let types = self.structs[id.0].arguments.iter();
                let types: Vec<_> = types.map(|ty| self.show(*ty)).collect();
                format!("({})", types.join(", "))
            }
            Type::Struct(id) | Type::Class(id) => {
                let found = &self.structs[id.0];
                let mut shown = found.name.text.clone();
                if found.module != self.module {
                    shown = format!("{}.{shown}", self.modules[found.module].name);
                }
                if !found.arguments.is_empty() {
                    let types: Vec<_> = found.arguments.iter().map(|ty| self.show(*ty)).collect();
                    shown += &format!("[{}]", types.join(", "));
                }
                shown
            }
        }
    }
}

/// Whether a value is the same wherever it is written.
pub(super) fn is_literal(value: &ast::Expr) -> bool {
    match &value.kind {
        ast::ExprKind::Int(_)
        | ast::ExprKind::Float(..)
        | ast::ExprKind::Bool(_)
        | ast::ExprKind::Null
        | ast::ExprKind::Str(_)
        | ast::ExprKind::Char(_)
        | ast::ExprKind::Bytes(_) => true,
        ast::ExprKind::Unary {
            op: ast::UnaryOp::Neg,
            operand,
        } => matches!(
            operand.kind,
            ast::ExprKind::Int(_) | ast::ExprKind::Float(..)
        ),
        _ => false,
    }
}
