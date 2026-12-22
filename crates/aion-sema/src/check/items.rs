//! What a program declares outside function bodies: functions, structs and
//! imports.

use std::collections::{HashMap, HashSet};

use super::{Checker, MAIN, Module, PRINT};
use crate::hir::{FunctionId, StructId, Type};
use aion_ast as ast;
use aion_diagnostics::Diagnostic;

/// How many values a struct may hold, counting those inside its fields. Structs
/// are copied whole, and nesting them multiplies their size.
const MAX_STRUCT_SIZE: usize = 1000;

#[derive(Clone, Copy)]
pub(super) enum Item {
    Function(FunctionId),
    Struct(StructId),
}

/// What names mean in a module, outside its functions.
#[derive(Default)]
pub(super) struct Names<'a> {
    /// The items it declares.
    items: HashMap<&'a str, Item>,
    /// The items it imports by name.
    imported: HashMap<&'a str, Item>,
    /// The indices of the modules it imports.
    modules: HashMap<&'a str, usize>,
}

/// A function's types. `None` stands for a type that is wrong and already
/// reported.
#[derive(Clone)]
pub(super) struct Signature {
    pub is_public: bool,
    pub params: Vec<Option<Type>>,
    pub result: Option<Type>,
}

pub(super) struct Struct<'a> {
    pub module: usize,
    pub is_public: bool,
    pub name: &'a ast::Name,
    pub fields: Vec<Field<'a>>,
    size: Size,
}

#[derive(Clone, Copy)]
pub(super) struct Field<'a> {
    pub is_public: bool,
    pub name: &'a ast::Name,
    /// `None` if the type is wrong and already reported.
    pub ty: Option<Type>,
}

#[derive(Clone, Copy)]
enum Size {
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
        let main = match self.names[0].items.get(MAIN) {
            Some(Item::Function(id)) => Some(*id),
            _ => None,
        };
        self.for_each_module(Self::resolve_imports);

        // Ids follow the order of declaration.
        let mut next = 0;
        self.for_each_module(|checker, module| {
            for declaration in &module.program.structs {
                checker.resolve_fields(StructId(next), declaration);
                next += 1;
            }
        });
        for index in 0..self.structs.len() {
            self.size_of(StructId(index), 0);
        }
        let mut next = 0;
        self.for_each_module(|checker, module| {
            for function in &module.program.functions {
                checker.resolve_signature(FunctionId(next), function);
                next += 1;
            }
        });
        main
    }

    fn declare_items(&mut self, module: &'a Module) {
        let mut items = Vec::new();
        for function in &module.program.functions {
            items.push((
                &function.name,
                Item::Function(FunctionId(self.signatures.len())),
            ));
            self.signatures.push(Signature {
                is_public: function.is_public,
                params: Vec::new(),
                result: None,
            });
        }
        for declaration in &module.program.structs {
            items.push((
                &declaration.name,
                Item::Struct(StructId(self.structs.len())),
            ));
            self.structs.push(Struct {
                module: self.module,
                is_public: declaration.is_public,
                name: &declaration.name,
                fields: Vec::new(),
                size: Size::Unknown,
            });
        }
        // Of two items with one name, the second is the mistake.
        items.sort_by_key(|(name, _)| name.span.start);
        for (name, item) in items {
            let text = name.text.as_str();
            if text == PRINT {
                self.error(
                    name.span,
                    "`print` is a built-in function and cannot be redefined",
                );
            } else if Type::from_name(text).is_some() {
                self.type_name_reused(name);
            } else if self.names[self.module].items.contains_key(text) {
                self.error(name.span, format!("`{text}` is already defined"));
            } else {
                self.names[self.module].items.insert(text, item);
            }
        }
    }

    fn resolve_imports(&mut self, module: &'a Module) {
        for (import, &target) in module.program.imports.iter().zip(&module.imports) {
            match &import.kind {
                ast::ImportKind::Module { name } => {
                    let names = &mut self.names[self.module];
                    if names.modules.contains_key(name.text.as_str()) {
                        let text = &name.text;
                        let path = &import.path;
                        self.diagnostics.push(
                            Diagnostic::error(
                                name.span,
                                format!("a module named `{text}` is already imported"),
                            )
                            .with_help(format!(
                                "give it another name, as in `import {path} as other`"
                            )),
                        );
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
        let Some(item) = self.item_of(target, name) else {
            return;
        };
        if self.item_named(&name.text).is_some() {
            let text = &name.text;
            self.error(
                name.span,
                format!("`{text}` is already defined or imported"),
            );
            return;
        }
        self.names[self.module].imported.insert(&name.text, item);
    }

    /// Finds an item of a module, which must be public unless the module is the
    /// current one.
    pub(super) fn item_of(&mut self, module: usize, name: &ast::Name) -> Option<Item> {
        let text = &name.text;
        let path = &self.modules[module].name;
        let Some(&item) = self.names[module].items.get(text.as_str()) else {
            self.error(name.span, format!("module `{path}` has no `{text}`"));
            return None;
        };
        let (is_public, keyword) = match item {
            Item::Function(id) => (self.signatures[id.0].is_public, "fn"),
            Item::Struct(id) => (self.structs[id.0].is_public, "struct"),
        };
        if !is_public && module != self.module {
            self.diagnostics.push(
                Diagnostic::error(
                    name.span,
                    format!("`{text}` of module `{path}` is not public"),
                )
                .with_help(format!("declare it as `public {keyword} {text}`")),
            );
            return None;
        }
        Some(item)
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

    fn resolve_fields(&mut self, id: StructId, declaration: &'a ast::Struct) {
        if declaration.fields.is_empty() {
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
            let ty = self.value_type(&field.ty);
            if declaration.is_public && field.is_public {
                self.reject_private(ty, &field.ty, "this field");
            }
            fields.push(Field {
                is_public: field.is_public,
                name: &field.name,
                ty,
            });
        }
        self.structs[id.0].fields = fields;
    }

    /// Counts the values in a struct, itself included, and reports structs that
    /// contain themselves or are too large. `depth` counts the structs around it.
    fn size_of(&mut self, id: StructId, depth: usize) -> usize {
        if let Size::Known(size) = self.structs[id.0].size {
            return size;
        }
        self.structs[id.0].size = Size::Pending;
        let mut total = 1usize;
        for index in 0..self.structs[id.0].fields.len() {
            let field = self.structs[id.0].fields[index];
            let Some(Type::Struct(inner)) = field.ty else {
                total = total.saturating_add(1);
                continue;
            };
            if matches!(self.structs[inner.0].size, Size::Pending) {
                let name = &self.structs[inner.0].name.text;
                let diagnostic =
                    Diagnostic::error(field.name.span, format!("struct `{name}` contains itself"))
                        .with_help(
                            "structs hold their fields directly, so this one would never end",
                        );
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
            let diagnostic =
                Diagnostic::error(name.span, format!("struct `{}` is too large", name.text))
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

    fn report_in_struct(&mut self, id: StructId, diagnostic: Diagnostic) {
        let module = self.structs[id.0].module;
        self.reported.push((module, diagnostic));
    }

    fn resolve_signature(&mut self, id: FunctionId, function: &ast::Function) {
        let params: Vec<_> = function
            .params
            .iter()
            .map(|param| self.value_type(&param.ty))
            .collect();
        let result = match &function.result {
            Some(ty) => self.resolve_type(ty),
            None => Some(Type::Void),
        };
        if function.is_public {
            let user = format!("function `{}`", function.name.text);
            for (param, ty) in function.params.iter().zip(&params) {
                self.reject_private(*ty, &param.ty, &user);
            }
            if let Some(written) = &function.result {
                self.reject_private(result, written, &user);
            }
        }
        let returns_value = result.is_some_and(|ty| ty != Type::Void);
        let is_main = self.module == 0 && function.name.text == MAIN;
        if is_main && (returns_value || !params.is_empty()) {
            self.error(
                function.name.span,
                "`main` cannot take parameters or return a value",
            );
        }
        let signature = &mut self.signatures[id.0];
        signature.params = params;
        signature.result = result;
    }

    /// Reports a struct that `user`, which is public, would give to files that
    /// cannot use it.
    fn reject_private(&mut self, ty: Option<Type>, written: &ast::TypeRef, user: &str) {
        let Some(Type::Struct(id)) = ty else {
            return;
        };
        if !self.structs[id.0].is_public {
            let name = &written.name.text;
            self.diagnostics.push(
                Diagnostic::error(
                    written.name.span,
                    format!("struct `{name}` is not public, but {user} is"),
                )
                .with_help(format!("declare it as `public struct {name}`")),
            );
        }
    }

    fn resolve_type(&mut self, ty: &ast::TypeRef) -> Option<Type> {
        let name = &ty.name;
        let item = if let Some(module) = &ty.module {
            let Some(target) = self.module_named(&module.text) else {
                self.unknown_module(module);
                return None;
            };
            self.item_of(target, name)?
        } else if let Some(ty) = Type::from_name(&name.text) {
            return Some(ty);
        } else if let Some(item) = self.item_named(&name.text) {
            item
        } else {
            self.error(name.span, format!("unknown type `{}`", name.text));
            return None;
        };
        match item {
            Item::Struct(id) => Some(Type::Struct(id)),
            Item::Function(_) => {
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
            Type::Int(int) => int.to_string(),
            Type::Float => "float".to_string(),
            Type::Bool => "bool".to_string(),
            Type::String => "string".to_string(),
            Type::Void => "void".to_string(),
            Type::Struct(id) => {
                let found = &self.structs[id.0];
                if found.module == self.module {
                    return found.name.text.clone();
                }
                format!("{}.{}", self.modules[found.module].name, found.name.text)
            }
        }
    }
}
