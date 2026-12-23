//! Classes. An object is kept as a list with the struct of its fields, so it knows its own
//! class. The fields of the class that another one extends come first, which lets the same
//! code read them in objects of both.

use std::collections::hash_map::Entry;
use std::collections::{BTreeSet, HashSet};

use super::interfaces::{answer, choose, never};
use super::items::{Item, Signature};
use super::objects::{INIT, hidden_as};
use super::{Checker, SELF};
use crate::hir::{self, ExprKind, FunctionId, Local, LocalId, StructId, Type};
use aion_ast::{self as ast, Access};
use aion_diagnostics::{Diagnostic, Span};

/// The method that runs before an object is freed.
pub(super) const DROP: &str = "drop";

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

    /// Makes a class of the current module extend another one.
    pub(super) fn extend(&mut self, name: &ast::Name, base: StructId, written: &ast::TypeRef) {
        let span = written.name.span;
        let shown = self.show(Type::Class(base));
        let id = match self.names[self.module].items.get(name.text.as_str()) {
            Some(Item::Struct(id)) if self.structs[id.0].name.span == name.span => *id,
            Some(Item::Template(_)) => {
                self.error(
                    span,
                    "a class that takes types cannot extend another one yet",
                );
                return;
            }
            _ => return,
        };
        if !self.structs[id.0].is_class {
            let noun = self.structs[id.0].noun();
            let article = if noun == "enum" { "an" } else { "a" };
            let message = format!("{article} {noun} cannot extend the class `{shown}`");
            self.error(span, message);
        } else if self.structs[base.0].template.is_some() {
            self.error(span, "a class that takes types cannot be extended yet");
        } else if self.descendants(id).contains(&base) {
            self.error(span, format!("class `{}` extends itself", name.text));
        } else {
            if self.structs[id.0].is_public && !self.structs[base.0].is_public {
                let message = format!("`{shown}` is not public, but `{}` is", name.text);
                self.diagnostics.push(
                    Diagnostic::error(span, message)
                        .with_help(format!("declare it as `public class {shown}`")),
                );
            }
            self.structs[id.0].base = Some(base);
        }
    }

    /// Puts the fields of the classes that others extend before their own.
    pub(super) fn inherit_fields(&mut self) {
        let mut is_done = HashSet::new();
        for index in 0..self.structs.len() {
            let mut line = vec![StructId(index)];
            while let Some(base) = self.structs[line[line.len() - 1].0].base {
                line.push(base);
            }
            for id in line.into_iter().rev() {
                let base = self.structs[id.0].base;
                let Some(base) = base.filter(|_| is_done.insert(id)) else {
                    continue;
                };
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
                    self.reported.push((field.module, error));
                }
                self.structs[id.0].fields = fields;
            }
        }
    }

    /// Finds the methods that other classes replace, which need a function that finds out
    /// the class of the object.
    pub(super) fn find_replaced(&mut self) {
        // Those that others extend come first, as their methods give types to the others.
        let mut classes: Vec<_> = (0..self.structs.len()).map(StructId).collect();
        classes.sort_by_key(|id| self.depth(*id));
        for id in classes {
            let Some(base) = self.structs[id.0].base else {
                continue;
            };
            let Some(owner) = self.owner_of(Type::Class(id)) else {
                continue;
            };
            let methods = self.methods.get(&owner).cloned().unwrap_or_default();
            let mut methods: Vec<_> = methods.into_iter().collect();
            methods.sort_unstable_by_key(|(name, _)| *name);
            self.module = owner.0;
            for (name, method) in methods {
                self.replace_field(id, base, name, method);
                if name == INIT {
                    continue;
                }
                if !self.function_of(method).takes_self() {
                    self.replace_function(base, name, method);
                    continue;
                }
                let method = self.with_types(base, name, method);
                if let Some(methods) = self.methods.get_mut(&owner) {
                    methods.insert(name, method);
                }
                let mut current = Some(base);
                while let Some(class) = current {
                    self.replace_method(class, name, method);
                    current = self.structs[class.0].base;
                }
            }
            let errors = std::mem::take(&mut self.diagnostics);
            for error in errors {
                self.report_once(owner.0, error);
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
            let is_interface = matches!(
                self.names[module].items.get(owner),
                Some(Item::Interface(_))
            );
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

    /// A method whose parameters without a type have those of the method it replaces.
    fn with_types(&mut self, base: StructId, name: &str, method: Item) -> Item {
        let Item::Generic(generic) = method else {
            return method;
        };
        let function = self.function_of(method);
        let Some(Item::Function(replaced)) = self.method_of(Type::Class(base), name) else {
            return method;
        };
        let params = self.signatures[replaced.0].params.clone();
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
    fn replace_field(&mut self, id: StructId, base: StructId, name: &str, method: Item) {
        let mut fields = self.structs[base.0].fields.iter();
        if fields.any(|field| field.name.text == name) {
            let base = self.show(Type::Class(base));
            let span = self.function_of(method).name.span;
            let message = format!("`{base}` already has a field `{name}`");
            let own = self.structs[id.0].module;
            self.reported.push((own, Diagnostic::error(span, message)));
        }
    }

    /// Notes that a method stands for the one of the same name that a class declares.
    fn replace_method(&mut self, class: StructId, name: &str, method: Item) {
        let Some(owner) = self.owner_of(Type::Class(class)) else {
            return;
        };
        let base = self.methods.get(&owner);
        let Some(&base) = base.and_then(|methods| methods.get(name)) else {
            return;
        };
        if name == DROP {
            // Both run.
            return;
        }
        let shown = self.show(Type::Class(class));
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
        let Item::Function(id) = base else {
            let span = self.function_of(method).name.span;
            let message = format!("`{name}` of `{shown}` cannot be replaced");
            self.diagnostics.push(
                Diagnostic::error(span, message)
                    .with_help("write the types of the parameters of that one"),
            );
            return;
        };
        self.compare_methods(method, id, &shown);
        if self.function_of(base).is_unsafe {
            let span = self.function_of(method).name.span;
            self.error(span, "an `unsafe` method cannot be replaced");
        }
        self.add_chooser(class, id);
    }

    /// Reports a function of a class with the name of a method that it inherits.
    fn replace_function(&mut self, base: StructId, name: &str, function: Item) {
        let Some(found) = self.method_of(Type::Class(base), name) else {
            return;
        };
        if self.function_of(found).takes_self() {
            let shown = self.show(Type::Class(base));
            let span = self.function_of(function).name.span;
            let message = format!("`{name}` is a method of `{shown}`, so here it takes `self` too");
            self.error(span, message);
        }
    }

    /// Makes the functions that stand for the abstract methods, which nothing else is.
    pub(super) fn choose_abstract(&mut self) {
        for index in 0..self.structs.len() {
            let Some(owner) = self.owner_of(self.struct_type(StructId(index))) else {
                continue;
            };
            let methods = self.methods.get(&owner).into_iter().flatten();
            let mut found: Vec<_> = methods
                .filter_map(|(_, item)| match item {
                    Item::Function(id) if self.function_of(*item).is_abstract => Some(*id),
                    _ => None,
                })
                .collect();
            found.sort_unstable();
            for id in found {
                self.add_chooser(StructId(index), id);
            }
        }
    }

    fn add_chooser(&mut self, class: StructId, id: FunctionId) {
        if let Entry::Vacant(entry) = self.replaced.entry(id) {
            let chooser = FunctionId(self.bodies.len());
            entry.insert(chooser);
            self.bodies.push(self.bodies[id.0]);
            self.signatures.push(Signature {
                is_pending: false,
                ..self.signatures[id.0].clone()
            });
            self.choosers.insert(chooser, (class, id));
        }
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
            if matches!(method, Some(Item::Function(found)) if found == own)
                || method.is_some_and(|method| self.function_of(method).is_abstract)
            {
                continue;
            }
            if let Some(call) = self.call_own(Type::Class(id), function, &params, result) {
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
            // No name in AION has a `?`.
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
            linkage: ast::Linkage::Aion,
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
}
