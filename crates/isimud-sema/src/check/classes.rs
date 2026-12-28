//! Classes. An object is kept as a list with the struct of its fields, so it knows its own
//! class. The fields of the class that another one extends come first, which lets the same
//! code read them in objects of both.

use std::collections::{BTreeSet, HashSet};

use super::interfaces::{answer, choose, never};
use super::items::{Item, Signature};
use super::objects::{INIT, NOWHERE, OwnerKey, hidden_as};
use super::templates::Arguments;
use super::{Checker, SELF};
use crate::hir::{self, ExprKind, FunctionId, Local, LocalId, StructId, Type};
use isimud_ast::{self as ast, Access};
use isimud_diagnostics::{Diagnostic, Span};

/// The method that runs before an object is freed.
pub(super) const DROP: &str = "drop";

/// The class that another one extends.
#[derive(Clone, Copy)]
pub(super) struct Base<'a> {
    /// Its module and name.
    pub key: OwnerKey<'a>,
    /// The names of the types it takes.
    pub types: &'a [ast::Name],
    /// Those that it declares itself.
    pub fields: &'a [ast::Field],
    /// How the other class names it, with those types.
    pub written: &'a ast::TypeRef,
}

impl<'a> Checker<'a> {
    /// The type of the values of a struct, enum or class.
    pub(super) fn struct_type(&self, id: StructId) -> Type {
        if self.structs[id.0].is_class {
            Type::Class(id)
        } else {
            Type::Struct(id)
        }
    }

    /// The class that another one extends.
    pub(super) fn base_of(&self, ty: Type) -> Option<Type> {
        match ty {
            Type::Class(id) => self.structs[id.0].base.map(Type::Class),
            _ => None,
        }
    }

    /// A class and all that extend it, also through others.
    pub(super) fn descendants(&self, id: StructId) -> Vec<StructId> {
        let is_one = |found: &StructId| {
            let mut current = Some(*found);
            while let Some(class) = current {
                if class == id {
                    return true;
                }
                current = self.structs[class.0].base;
            }
            false
        };
        (0..self.structs.len())
            .map(StructId)
            .filter(is_one)
            .collect()
    }

    /// The classes that the program declares, with their module and name.
    pub(super) fn classes(&self) -> Vec<(OwnerKey<'a>, &'a ast::Struct)> {
        let mut found = Vec::new();
        for (index, module) in self.modules.iter().enumerate() {
            for declaration in &module.program.structs {
                let name = &declaration.name;
                // Of two items with one name, only the first counts.
                let is_it = match self.names[index].items.get(name.text.as_str()) {
                    Some(Item::Struct(id)) => self.structs[id.0].name.span == name.span,
                    Some(Item::Template(id)) => {
                        self.templates[id.0].declaration.name().span == name.span
                    }
                    _ => false,
                };
                if declaration.is_class && is_it {
                    found.push(((index, name.text.as_str()), declaration));
                }
            }
        }
        found
    }

    /// The struct, class, enum or interface that a type as written names, also if the types
    /// that it takes are not known.
    pub(super) fn item_written(&self, written: &ast::TypeRef) -> Option<Item> {
        if written.shape != ast::Shape::Named || written.pointers > 0 || written.is_optional {
            return None;
        }
        let name = written.name.text.as_str();
        match &written.module {
            Some(module) => {
                let module = self.module_named(&module.text)?;
                self.names[module].items.get(name).copied()
            }
            None if self.type_arguments.iter().any(|(other, _)| *other == name) => None,
            None => self.item_named(name),
        }
    }

    /// The class that a type as written names, also if the types it takes are not known.
    pub(super) fn class_named(&self, written: &ast::TypeRef) -> Option<Item> {
        let item = self.item_written(written)?;
        let is_class = match item {
            Item::Struct(id) => self.structs[id.0].is_class,
            Item::Template(id) => self.templates[id.0].declaration.noun() == "class",
            _ => false,
        };
        is_class.then_some(item)
    }

    /// Makes a class of the current module extend another one.
    pub(super) fn extend(&mut self, name: &'a ast::Name, base: Item, written: &'a ast::TypeRef) {
        let span = written.name.span;
        let errors = self.diagnostics.len();
        let ty = self.resolve_type(written);
        if self.diagnostics.len() > errors {
            return;
        }
        let (key, is_public) = match base {
            Item::Struct(id) => {
                let found = &self.structs[id.0];
                ((found.module, found.name.text.as_str()), found.is_public)
            }
            Item::Template(id) => {
                let found = &self.templates[id.0];
                let declaration = found.declaration;
                let name = declaration.name().text.as_str();
                ((found.module, name), declaration.is_public())
            }
            _ => return,
        };
        let own = (self.module, name.text.as_str());
        let classes = self.classes();
        let declaration = |key| classes.iter().find(|(own, _)| *own == key);
        let Some((_, declared)) = declaration(key) else {
            return;
        };
        let shown = key.1;
        let Some((_, declaration)) = declaration(own).filter(|(_, own)| own.name.span == name.span)
        else {
            let noun = match self.names[self.module].items.get(name.text.as_str()) {
                Some(Item::Struct(id)) => self.structs[id.0].noun(),
                Some(Item::Template(id)) => self.templates[id.0].declaration.noun(),
                _ => return,
            };
            if noun != "class" {
                let article = if noun == "enum" { "an" } else { "a" };
                let message = format!("{article} {noun} cannot extend the class `{shown}`");
                self.error(span, message);
            }
            return;
        };
        let mut current = Some(key);
        while let Some(class) = current {
            if class == own {
                self.error(span, format!("class `{}` extends itself", name.text));
                return;
            }
            current = self.base_key(class);
        }
        if declaration.is_public && !is_public {
            let message = format!("`{shown}` is not public, but `{}` is", name.text);
            self.diagnostics.push(
                Diagnostic::error(span, message)
                    .with_help(format!("declare it as `public class {shown}`")),
            );
        }
        let base = Base {
            key,
            types: &declared.types,
            fields: &declared.fields,
            written,
        };
        self.bases.insert(own, base);
        if let (Some(Item::Struct(id)), Some(Type::Class(base))) =
            (self.names[self.module].items.get(own.1), ty)
        {
            self.structs[id.0].base = Some(base);
        }
    }

    /// Finds the class that a version of a type extends, and its interfaces.
    pub(super) fn extend_version(&mut self, id: StructId, written: &'a [ast::TypeRef]) {
        for written in written {
            match self.resolve_type(written) {
                Some(Type::Interface(interface)) => {
                    self.structs[id.0].interfaces.push(interface);
                }
                Some(Type::Class(base)) if self.structs[id.0].is_class => {
                    let owner = self.owner_of(Type::Class(id));
                    // Without it, extending that one was an error.
                    let declared = owner.and_then(|owner| self.bases.get(&owner));
                    if declared.is_some_and(|base| std::ptr::eq(base.written, written)) {
                        self.structs[id.0].base = Some(base);
                    }
                }
                _ => {}
            }
        }
    }

    /// The classes that lead from one to another that it extends, or to the last.
    pub(super) fn path_to(&self, from: OwnerKey<'a>, to: OwnerKey) -> Vec<Base<'a>> {
        let mut path = Vec::new();
        let mut current = from;
        while let Some(base) = self.bases.get(&current).filter(|_| current != to) {
            path.push(*base);
            current = base.key;
        }
        path
    }

    /// Puts the fields of the classes that others extend before their own.
    pub(super) fn inherit_fields(&mut self) {
        for index in 0..self.structs.len() {
            let mut line = vec![StructId(index)];
            while let Some(base) = self.structs[line[line.len() - 1].0].base {
                line.push(base);
            }
            for id in line.into_iter().rev() {
                let Some(base) = self.structs[id.0].base else {
                    continue;
                };
                if std::mem::replace(&mut self.structs[id.0].has_inherited, true) {
                    continue;
                }
                let mut fields = self.structs[base.0].fields.clone();
                let own = std::mem::take(&mut self.structs[id.0].fields);
                let base_name = self.structs[base.0].name.text.clone();
                for field in own {
                    let text = &field.name.text;
                    let message = if fields.iter().any(|other| other.name.text == *text) {
                        format!("`{base_name}` already has a field `{text}`")
                    } else if self.method_of(Type::Class(base), text).is_some() {
                        format!("`{base_name}` already has a method `{text}`")
                    } else {
                        fields.push(field);
                        continue;
                    };
                    let error = Diagnostic::error(field.name.span, message);
                    self.report_once(field.module, error);
                }
                self.structs[id.0].fields = fields;
            }
        }
    }

    /// Finds the methods that other classes replace, which need a function that finds out
    /// the class of the object.
    pub(super) fn find_replaced(&mut self) {
        // Those that others extend come first, as their methods give types to the others.
        let mut classes = self.classes();
        classes.sort_by_key(|(own, _)| self.path_to(*own, NOWHERE).len());
        for (own, _) in classes {
            let Some(base) = self.base_key(own) else {
                continue;
            };
            let methods = self.methods.get(&own).cloned().unwrap_or_default();
            let mut methods: Vec<_> = methods.into_iter().collect();
            methods.sort_unstable_by_key(|(name, _)| *name);
            self.module = own.0;
            for (name, method) in methods {
                self.replace_field(own, name, method);
                if name == INIT {
                    continue;
                }
                if !self.function_of(method).takes_self() {
                    self.replace_function(base, name, method);
                    continue;
                }
                let method = self.with_types(own, name, method);
                if let Some(methods) = self.methods.get_mut(&own) {
                    methods.insert(name, method);
                }
                let mut current = Some(base);
                while let Some(class) = current {
                    self.replace_method(class, name, method);
                    current = self.base_key(class);
                }
            }
            let errors = std::mem::take(&mut self.diagnostics);
            for error in errors {
                self.report_once(own.0, error);
            }
        }
    }

    /// Reports each `drop` that could not run by itself.
    pub(super) fn check_drops(&mut self) {
        let mut found: Vec<_> = self
            .methods
            .iter()
            .filter_map(|(owner, methods)| Some((*owner, *methods.get(DROP)?)))
            .collect();
        found.sort_unstable_by_key(|(owner, _)| *owner);
        for ((module, owner), method) in found {
            let is_class = match self.names[module].items.get(owner) {
                Some(Item::Struct(id)) => self.structs[id.0].is_class,
                Some(Item::Template(id)) => self.templates[id.0].declaration.noun() == "class",
                _ => false,
            };
            let function = self.function_of(method);
            let gives = |ty: &ast::TypeRef| ty.name.text != "void";
            let item = self.names[module].items.get(owner);
            let is_interface = item.is_some_and(|item| self.is_interface(*item));
            let message = if is_interface {
                "an interface cannot have a `drop`, as nothing calls it"
            } else if !is_class {
                "only a class can have a `drop`, as other values are copied"
            } else if function.params.len() != 1 || !function.takes_self() {
                "`drop` takes only `self`, as nothing calls it"
            } else if function.result.as_ref().is_some_and(gives) {
                "`drop` cannot give a result, as nothing calls it"
            } else if function.throws {
                "`drop` cannot fail, as nothing can handle its error"
            } else if function.is_unsafe {
                "`drop` cannot be `unsafe`, as it runs by itself"
            } else {
                continue;
            };
            let error = Diagnostic::error(function.name.span, message);
            self.reported.push((module, error));
        }
    }

    /// Finds the functions to call before each object is freed. Those of classes that take
    /// types are made here.
    pub(super) fn find_drops(&mut self) {
        // It can add classes as it goes.
        let mut index = 0;
        while index < self.structs.len() {
            let mut drops = Vec::new();
            let mut current = self.structs[index].is_class.then_some(StructId(index));
            while let Some(class) = current {
                let owner = self.owner_of(Type::Class(class));
                let methods = owner.and_then(|owner| self.methods.get(&owner));
                let depth = self.depth(class);
                let drop = |function| hir::Drop { function, depth };
                match methods.and_then(|methods| methods.get(DROP).copied()) {
                    Some(Item::Function(id)) => drops.push(drop(id)),
                    Some(Item::Generic(id)) => {
                        let types = self.structs[class.0].arguments.clone();
                        let span = self.generics[id.0].body.function.name.span;
                        // Another number of types was reported already.
                        if types.len() == self.generics[id.0].body.function.types.len() {
                            let version = self.version(id, types, Vec::new(), span);
                            drops.extend(version.map(drop));
                        }
                    }
                    _ => {}
                }
                current = self.structs[class.0].base;
            }
            self.structs[index].drops = drops;
            index += 1;
        }
    }

    /// Reports each `drop` that turned out to give something.
    pub(super) fn check_drop_results(&mut self) {
        let drops = self.structs.iter().flat_map(|found| &found.drops);
        let drops: BTreeSet<usize> = drops.map(|drop| drop.function.0).collect();
        let mut is_reported = HashSet::new();
        for index in drops {
            let (body, signature) = (self.bodies[index], &self.signatures[index]);
            let is_written = body.function.result.is_some();
            if is_written || matches!(signature.result, None | Some(Type::Void)) {
                continue;
            }
            let span = body.function.name.span;
            if is_reported.insert((body.module, span.start)) {
                let message = "`drop` cannot give a result, as nothing calls it";
                self.reported
                    .push((body.module, Diagnostic::error(span, message)));
            }
        }
    }

    /// How many classes one extends, through others.
    pub(super) fn depth(&self, id: StructId) -> usize {
        let mut depth = 0;
        let mut current = self.structs[id.0].base;
        while let Some(class) = current {
            depth += 1;
            current = self.structs[class.0].base;
        }
        depth
    }

    /// A method whose parameters without a type have those of the method it replaces. In a
    /// class that takes types, each version finds them by itself.
    fn with_types(&mut self, own: OwnerKey<'a>, name: &str, method: Item) -> Item {
        let (Item::Generic(generic), Some(Item::Struct(id))) =
            (method, self.names[own.0].items.get(own.1).copied())
        else {
            return method;
        };
        let function = self.function_of(method);
        let Some(base) = self.base_of(self.struct_type(id)) else {
            return method;
        };
        let Some(replaced) = self.method_of(base, name) else {
            return method;
        };
        let params = match replaced {
            Item::Function(id) => self.signatures[id.0].params.clone(),
            _ => {
                let written = self.function_of(replaced);
                let types = self.types_of(self.declaring(base, replaced));
                let names = written.types.iter().map(|name| name.text.as_str());
                let names: Arguments = names.zip(types.into_iter().map(Some)).collect();
                let module = self.module_of(replaced);
                let params = written.params.iter().map(|param| {
                    let written = param.ty.as_ref()?;
                    self.type_in(module, names.clone(), written)
                });
                params.collect()
            }
        };
        if !function.types.is_empty() || params.len() != function.params.len() {
            return method;
        }
        let left_out = function.params.iter().zip(params);
        let left_out = left_out.filter(|(param, _)| param.ty.is_none());
        let left_out: Option<Vec<_>> = left_out.map(|(_, ty)| ty).collect();
        left_out
            .and_then(|types| self.version(generic, Vec::new(), types, function.name.span))
            .map_or(method, Item::Function)
    }

    /// Reports a method with the name of a field that the class inherits.
    fn replace_field(&mut self, own: OwnerKey<'a>, name: &str, method: Item) {
        for base in self.path_to(own, NOWHERE) {
            if base.fields.iter().any(|field| field.name.text == name) {
                let span = self.function_of(method).name.span;
                let message = format!("`{}` already has a field `{name}`", base.key.1);
                self.reported
                    .push((own.0, Diagnostic::error(span, message)));
                return;
            }
        }
    }

    /// Notes that a method stands for the one of the same name that a class declares.
    fn replace_method(&mut self, class: OwnerKey<'a>, name: &'a str, method: Item) {
        let base = self.methods.get(&class);
        let Some(&base) = base.and_then(|methods| methods.get(name)) else {
            return;
        };
        if name == DROP {
            // Both run.
            return;
        }
        let shown = class.1;
        let (access, own) = (self.function_of(base).access, self.function_of(method));
        let message = if !self.function_of(base).takes_self() {
            Some(format!(
                "`{name}` is a function of `{shown}`, so it cannot be a method here"
            ))
        } else if access == Access::Private {
            Some(format!(
                "`{name}` of `{shown}` is private, so it cannot be replaced"
            ))
        } else if matches!(own.access, Access::Private | Access::Protected) && access != own.access
        {
            let (hidden, wider) = (hidden_as(own.access), hidden_as(access));
            Some(match access {
                Access::Public => format!("`{name}` is {hidden} here, but public in `{shown}`"),
                Access::File => format!("`{name}` is {hidden} here, but not in `{shown}`"),
                _ => format!("`{name}` is {hidden} here, but {wider} in `{shown}`"),
            })
        } else {
            None
        };
        if let Some(message) = message {
            self.error(own.name.span, message);
            return;
        }
        let function = self.function_of(base);
        if matches!(base, Item::Generic(_))
            && (function.types.len() > self.owner_types(function)
                || function.params.iter().any(|param| param.ty.is_none()))
        {
            let span = own.name.span;
            let message = format!("`{name}` of `{shown}` cannot be replaced");
            self.diagnostics.push(
                Diagnostic::error(span, message)
                    .with_help("write the types of the parameters of that one"),
            );
            return;
        }
        self.compare_methods(method, base, shown);
        if function.is_unsafe {
            self.error(own.name.span, "an `unsafe` method cannot be replaced");
        }
        self.is_replaced.insert((class, name));
    }

    /// Reports a function of a class with the name of a method that it inherits.
    fn replace_function(&mut self, base: OwnerKey<'a>, name: &str, function: Item) {
        let Some(found) = self.method_by_name(base, name) else {
            return;
        };
        if self.function_of(found).takes_self() {
            let shown = base.1;
            let span = self.function_of(function).name.span;
            let message = format!("`{name}` is a method of `{shown}`, so here it takes `self` too");
            self.error(span, message);
        }
    }

    /// Makes those functions for the methods that have one version. The others get theirs
    /// with each version.
    pub(super) fn make_choosers(&mut self) {
        let mut found = Vec::new();
        for (own, _) in self.classes() {
            let Some(Item::Struct(id)) = self.names[own.0].items.get(own.1).copied() else {
                continue;
            };
            for item in self.methods.get(&own).into_iter().flatten() {
                if let Item::Function(method) = item.1 {
                    found.push((*method, id));
                }
            }
        }
        found.sort_unstable_by_key(|(method, _)| *method);
        for (method, class) in found {
            self.chooser_of(Type::Class(class), Item::Function(method), method);
        }
    }

    /// The function that finds out which method to call for an object of a class, if there
    /// can be several. `id` is the one that the class itself has.
    pub(super) fn chooser_of(
        &mut self,
        ty: Type,
        method: Item,
        id: FunctionId,
    ) -> Option<FunctionId> {
        if let Some(&chooser) = self.replaced.get(&id) {
            return Some(chooser);
        }
        let Type::Class(class) = self.declaring(ty, method) else {
            return None;
        };
        let function = self.function_of(method);
        let place = (self.declarer(method), function.name.text.as_str());
        if !function.is_abstract && !self.is_replaced.contains(&place) {
            return None;
        }
        let chooser = FunctionId(self.bodies.len());
        self.replaced.insert(id, chooser);
        self.bodies.push(self.bodies[id.0]);
        self.signatures.push(Signature {
            is_pending: false,
            ..self.signatures[id.0].clone()
        });
        self.choosers.insert(chooser, (class, id));
        Some(chooser)
    }

    /// The declaration of a method.
    pub(super) fn function_of(&self, method: Item) -> &'a ast::Function {
        match method {
            Item::Function(id) => self.bodies[id.0].function,
            Item::Generic(id) => self.generics[id.0].body.function,
            _ => unreachable!("methods are functions"),
        }
    }

    pub(super) fn module_of(&self, method: Item) -> usize {
        match method {
            Item::Function(id) => self.bodies[id.0].module,
            Item::Generic(id) => self.generics[id.0].body.module,
            _ => unreachable!("methods are functions"),
        }
    }

    /// Makes the function that calls the method of the class that an object is of.
    pub(super) fn chooser(
        &mut self,
        function: &'a ast::Function,
        class: StructId,
        own: FunctionId,
    ) -> hir::Function {
        let span = function.name.span;
        let signature = self.signatures[own.0].clone();
        let params: Vec<_> = signature.params.iter().copied().flatten().collect();
        let result = self.result_of(own, &function.name.text, span);
        let result = result.unwrap_or(Type::Void);
        let locals = function
            .params
            .iter()
            .zip(&params)
            .map(|(param, ty)| Local {
                name: param.name.text.clone(),
                ty: *ty,
                global: None,
            });
        let locals = locals.collect();
        let mut branches = Vec::new();
        for id in self.descendants(class) {
            let method = self.method_of(Type::Class(id), &function.name.text);
            if method.is_some_and(|method| self.function_of(method).is_abstract) {
                continue;
            }
            let call = self.call_own(Type::Class(id), function, &params, result);
            if let Some(call) =
                call.filter(|call| !matches!(call.kind, ExprKind::Call(id, _) if id == own))
            {
                branches.push((self.is_exactly(LocalId(0), id), answer(call)));
            }
        }
        let args = params.iter().enumerate().map(|(index, ty)| hir::Expr {
            kind: ExprKind::Local(LocalId(index)),
            ty: *ty,
            span,
        });
        let otherwise = if !function.is_abstract {
            answer(hir::Expr {
                kind: ExprKind::Call(own, args.collect()),
                ty: result,
                span,
            })
        } else {
            // There are no objects of other classes.
            branches.pop().map_or_else(never, |(_, body)| body)
        };
        hir::Function {
            module: self.module,
            // No name in Isimud has a `?`.
            name: format!(
                "{}.{}?",
                self.structs[class.0].name.text, function.name.text
            ),
            version: None,
            kept_result: None,
            name_span: span,
            locals,
            param_count: function.params.len(),
            result,
            throws: function.throws,
            is_native: false,
            linkage: ast::Linkage::Isimud,
            section: None,
            is_exported: false,
            body: choose(branches, otherwise),
        }
    }

    /// Whether what a variable holds is a value of this struct, or an object made of this
    /// class and not of one that extends it.
    pub(super) fn is_exactly(&mut self, local: LocalId, id: StructId) -> hir::Expr {
        let Type::List(list) = self.list_of(Type::Struct(id)) else {
            unreachable!("it makes lists");
        };
        hir::Expr {
            kind: ExprKind::IsError(local, list),
            ty: Type::Bool,
            span: Span::new(0, 0),
        }
    }

    /// Whether what a variable holds is an object of this class or of one that extends it.
    pub(super) fn is_instance(&mut self, local: LocalId, id: StructId) -> hir::Expr {
        let mut found = self.is_exactly(local, id);
        for class in self.descendants(id) {
            if class != id {
                let other = self.is_exactly(local, class);
                found = hir::Expr {
                    kind: ExprKind::Or(Box::new(found), Box::new(other)),
                    ty: Type::Bool,
                    span: Span::new(0, 0),
                };
            }
        }
        found
    }

    /// Reads what a variable of type `from` holds as a value of `ty`, once it is known to
    /// be one.
    pub(super) fn unboxed(&self, local: LocalId, from: Type, ty: Type, span: Span) -> hir::Expr {
        if !matches!(ty, Type::Class(_)) {
            return hir::Expr {
                kind: ExprKind::ErrorValue(local),
                ty,
                span,
            };
        }
        let object = hir::Expr {
            kind: ExprKind::Local(local),
            ty: from,
            span,
        };
        hir::Expr {
            kind: ExprKind::ToAny(Box::new(object)),
            ty,
            span,
        }
    }

    /// The object of the current method as one of the class that its own extends.
    pub(super) fn super_value(&mut self, span: Span) -> Option<hir::Expr> {
        if self.scope.get(SELF).is_some_and(|own| own.local.is_none()) {
            // Its type depends on the types that its class takes.
            if self
                .owner
                .is_some_and(|owner| self.bases.contains_key(&owner))
            {
                return None;
            }
        }
        let binding = self.scope.get(SELF).and_then(|binding| binding.local);
        let base = binding.and_then(|(local, ty)| Some((local, ty, self.base_of(ty)?)));
        let Some((local, ty, base)) = base else {
            self.error(
                span,
                "`super` is only for methods of a class that extends another",
            );
            return None;
        };
        Some(self.unboxed(local, ty, base, span))
    }

    /// Makes an object of the values of its fields.
    pub(super) fn object(&mut self, id: StructId, fields: ExprKind, span: Span) -> ExprKind {
        let ty = Type::Struct(id);
        let list = hir::Expr {
            ty: self.list_of(ty),
            kind: ExprKind::List(vec![hir::Expr {
                kind: fields,
                ty,
                span,
            }]),
            span,
        };
        ExprKind::ToAny(Box::new(list))
    }

    /// Whether an object of this class can lead back to itself, judging by the types of its
    /// fields. Other objects are freed without looking for that.
    pub(super) fn is_cyclic(&self, id: StructId) -> bool {
        if !self.structs[id.0].is_class {
            return false;
        }
        let mut seen = HashSet::from([id]);
        let mut open = vec![id];
        while let Some(next) = open.pop() {
            let fields = self.structs[next.0].fields.iter();
            let mut types: Vec<Type> = fields.filter_map(|field| field.ty).collect();
            while let Some(ty) = types.pop() {
                let found = match ty {
                    // These can hold an object of any class.
                    Type::Any | Type::Interface(_) | Type::Closure(_) | Type::Error => return true,
                    Type::Class(found) | Type::Optional(found) => self.descendants(found),
                    Type::Struct(found) => vec![found],
                    Type::List(list) => {
                        types.push(self.lists[list.0]);
                        continue;
                    }
                    Type::Map(map) => {
                        types.push(self.maps[map.0].1);
                        continue;
                    }
                    _ => continue,
                };
                if found.contains(&id) {
                    return true;
                }
                open.extend(found.into_iter().filter(|found| seen.insert(*found)));
            }
        }
        false
    }
}
