//! Interfaces. A value of one is kept with its own type, and each method is a function that
//! finds that type out and calls the method it has.

use super::classes::DROP;
use super::generics::{Generic, GenericId};
use super::items::{Item, Signature};
use super::objects::{INIT, OwnerKey};
use super::results::Body;
use super::templates::Declaration;
use super::{Checker, Module};
use crate::hir::{self, ExprKind, FunctionId, InterfaceId, Local, LocalId, Stmt, StructId, Type};
use isimud_ast as ast;
use isimud_diagnostics::{Diagnostic, Span};

pub(super) struct Interface<'a> {
    pub module: usize,
    pub declaration: &'a ast::Interface,
    /// For a version of one that takes types, those types.
    pub arguments: Vec<Type>,
    /// How many names of types it has in it.
    pub weight: usize,
}

impl<'a> Checker<'a> {
    pub(super) fn declare_interface(&mut self, declaration: &'a ast::Interface) -> Item {
        let id = InterfaceId(self.interfaces.len());
        self.interfaces.push(Interface {
            module: self.module,
            declaration,
            arguments: Vec::new(),
            weight: 1,
        });
        Item::Interface(id)
    }

    /// Declares the methods of an interface of the current module.
    pub(super) fn declare_interface_methods(
        &mut self,
        declaration: &'a ast::Interface,
        item: Item,
    ) {
        for method in &declaration.methods {
            let mut is_complete = true;
            for param in method.params.iter().filter(|param| param.ty.is_none()) {
                let message = "the parameters of an interface need a type";
                self.diagnostics.push(
                    Diagnostic::error(param.name.span, message)
                        .with_help(format!("write it, as in `{}: int`", param.name.text)),
                );
                is_complete = false;
            }
            if let Some(name) = method.types.get(declaration.types.len()) {
                self.error(name.span, "a method of an interface cannot take types");
                is_complete = false;
            }
            if method.name.text == INIT {
                let message = "an interface cannot have an `init`, as it has no objects";
                self.error(method.name.span, message);
            }
            if method.is_unsafe {
                self.error(
                    method.name.span,
                    "a method of an interface cannot be `unsafe`",
                );
            }
            if !is_complete {
                continue;
            }
            let body = Body {
                module: self.module,
                position: 0,
                function: method,
                version: None,
                shares_fields: false,
            };
            let own = if let Item::Interface(id) = item {
                let function = FunctionId(self.bodies.len());
                self.bodies.push(body);
                self.signatures.push(Signature::default());
                self.dispatchers.insert(function, id);
                Item::Function(function)
            } else {
                // Each version gets a function of its own.
                let function = GenericId(self.generics.len());
                self.generics.push(Generic::new(body));
                self.interface_methods.insert(function);
                Item::Generic(function)
            };
            self.declare_method(&declaration.name, &method.name, own);
        }
        if declaration.methods.is_empty() {
            self.error(
                declaration.name.span,
                "an interface needs at least one method",
            );
        }
    }

    pub(super) fn is_interface(&self, item: Item) -> bool {
        match item {
            Item::Interface(_) => true,
            Item::Template(id) => self.templates[id.0].declaration.noun() == "interface",
            _ => false,
        }
    }

    /// Reports a call of an interface.
    pub(super) fn not_a_value(&mut self, name: &str, args: &[ast::Arg], span: Span) {
        self.unused_arguments(args);
        self.diagnostics.push(
            Diagnostic::error(span, format!("`{name}` is an interface, not a value"))
                .with_help("make a value of a type that has it"),
        );
    }

    /// Whether a function is the method of an interface, which has no body.
    pub(super) fn is_dispatcher(&self, function: &ast::Function) -> bool {
        let mut plain = self.dispatchers.keys().map(|id| self.bodies[id.0]);
        let mut others = self.interface_methods.iter();
        plain.any(|body| std::ptr::eq(body.function, function))
            || others.any(|id| std::ptr::eq(self.generics[id.0].body.function, function))
    }

    /// Finds the interfaces that the structs and enums of a module say they have.
    pub(super) fn resolve_interfaces(&mut self, module: &'a Module) {
        for (name, types, written) in declarations(module) {
            // What they stand for is not known yet.
            let types = types.iter().map(|name| (name.text.as_str(), None));
            self.type_arguments = types.collect();
            let mut found = Vec::new();
            let mut seen = Vec::new();
            let mut has_base = false;
            for ty in written {
                if let Some(base) = self.class_named(ty) {
                    if has_base {
                        self.error(ty.name.span, "a class can extend only one other");
                    } else {
                        self.extend(name, base, ty);
                    }
                    has_base = true;
                    continue;
                }
                let errors = self.diagnostics.len();
                let resolved = self.resolve_type(ty);
                if self.diagnostics.len() > errors {
                    continue;
                }
                let key = self.interface_written(ty).map(|(key, _)| key);
                if key.is_none() {
                    let shown = resolved.map_or(ty.to_string(), |ty| self.show(ty));
                    self.error(ty.name.span, format!("`{shown}` is not an interface"));
                } else if seen.contains(&key) {
                    let message = format!("`{}` is named twice", ty.name.text);
                    self.error(ty.name.span, message);
                } else if let Some(Type::Interface(id)) = resolved {
                    found.push(id);
                }
                seen.push(key);
            }
            // The versions of those that take types find their own.
            if let Some(Item::Struct(id)) = self.names[self.module].items.get(name.text.as_str()) {
                self.structs[id.0].interfaces = found;
            }
        }
        self.type_arguments.clear();
    }

    /// The interface that a type as written names, also if the types it takes are not known,
    /// by its module and name.
    fn interface_written(
        &self,
        written: &ast::TypeRef,
    ) -> Option<(OwnerKey<'a>, &'a ast::Interface)> {
        let (module, declaration) = match self.item_written(written)? {
            Item::Interface(id) => {
                let found = &self.interfaces[id.0];
                (found.module, found.declaration)
            }
            Item::Template(id) => match self.templates[id.0].declaration {
                Declaration::Interface(declaration) => (self.templates[id.0].module, declaration),
                _ => return None,
            },
            _ => return None,
        };
        Some(((module, &declaration.name.text), declaration))
    }

    /// Checks that the structs and enums of a module have the methods of their interfaces.
    pub(super) fn check_interfaces(&mut self, module: &'a Module) {
        for (name, types, written) in declarations(module) {
            let owner = (self.module, name.text.as_str());
            for written in written {
                let taken = types.iter().map(|name| (name.text.as_str(), None));
                self.type_arguments = taken.collect();
                let found = self.interface_written(written);
                self.type_arguments.clear();
                let Some((key, interface)) = found else {
                    continue;
                };
                for wanted in &interface.methods {
                    let text = &wanted.name.text;
                    if text == DROP {
                        // Reported where the interface is.
                        continue;
                    }
                    let Some(function) = self.method_by_name(key, text) else {
                        continue;
                    };
                    let method = self.method_by_name(owner, text);
                    let method = method.filter(|method| self.function_of(*method).takes_self());
                    if let Some(method) = method {
                        let function = self.exact_method(owner, key, function);
                        self.compare_methods(method, function, &interface.name.text);
                    } else {
                        let (own, method) = (&name.text, &wanted.name.text);
                        let interface = &written.name.text;
                        let message =
                            format!("`{own}` has no method `{method}`, which `{interface}` needs");
                        let mut error = Diagnostic::error(written.name.span, message);
                        let mut classes = module.program.structs.iter();
                        if classes.any(|class| class.is_abstract && class.name.span == name.span) {
                            let help = format!(
                                "write it, or leave it to others as `abstract fn {method}`"
                            );
                            error = error.with_help(help);
                        }
                        self.diagnostics.push(error);
                    }
                }
            }
        }
    }

    /// The method of an interface with the types that `owner` names it with, if they are known.
    fn exact_method(&mut self, owner: OwnerKey<'a>, interface: OwnerKey, method: Item) -> Item {
        let (Item::Generic(generic), Some(Item::Struct(id))) =
            (method, self.names[owner.0].items.get(owner.1))
        else {
            return method;
        };
        let mut found = self.structs[id.0].interfaces.iter();
        let found = found.find(|id| self.owner_of(Type::Interface(**id)) == Some(interface));
        let Some(types) = found.map(|id| self.interfaces[id.0].arguments.clone()) else {
            return method;
        };
        let span = self.function_of(method).name.span;
        let version = self.version(generic, types, Vec::new(), span);
        version.map_or(method, Item::Function)
    }

    /// Checks that a method can stand for the one of an interface.
    pub(super) fn compare_methods(&mut self, method: Item, wanted: Item, interface: &str) {
        let (body, signature) = match method {
            Item::Function(id) => (self.bodies[id.0], self.signatures[id.0].clone()),
            Item::Generic(id) => {
                let generic = &self.generics[id.0];
                (generic.body, generic.signature.clone())
            }
            _ => unreachable!("methods are functions"),
        };
        let function = body.function;
        let name = &function.name.text;
        let expected = match wanted {
            Item::Function(id) => self.signatures[id.0].clone(),
            Item::Generic(id) => self.generics[id.0].signature.clone(),
            _ => unreachable!("methods are functions"),
        };
        let declared = self.function_of(wanted);
        let own_types = function.types.len() - self.owner_types(function);
        if own_types > 0 || function.is_unsafe {
            let what = if function.is_unsafe {
                "be `unsafe`"
            } else {
                "take types"
            };
            let message = format!("`{name}` cannot {what}, as `{interface}` has it without");
            self.error(function.name.span, message);
            return;
        }
        if signature.params.len() != expected.params.len() {
            let (own, wanted) = (signature.params.len() - 1, expected.params.len() - 1);
            let noun = if wanted == 1 {
                "parameter"
            } else {
                "parameters"
            };
            let message =
                format!("`{name}` takes {own}, but {wanted} {noun} after `self` in `{interface}`");
            self.error(function.name.span, message);
            return;
        }
        let params = function.params.iter().zip(&signature.params).skip(1);
        for ((param, own), wanted) in params.zip(&expected.params[1..]) {
            if let (Some(own), Some(wanted)) = (*own, *wanted) {
                let span = param.ty.as_ref().map_or(param.name.span, |ty| ty.name.span);
                self.same_type(&param.name.text, own, wanted, interface, span);
            }
        }
        let is_known = !signature.is_pending && signature.result.is_some();
        if let (true, Some(own), Some(wanted)) = (is_known, signature.result, expected.result) {
            let written = function.result.as_ref();
            let span = written.map_or(function.name.span, |ty| ty.name.span);
            self.same_type(name, own, wanted, interface, span);
        }
        if function.throws && !declared.throws && !self.is_level_high(wanted) {
            let message = format!("`{name}` can fail, but not in `{interface}`");
            self.diagnostics.push(
                Diagnostic::error(function.name.span, message)
                    .with_help("write `throws` after the method of the interface too"),
            );
        }
    }

    /// How many of the types that a method takes are those of its struct.
    pub(super) fn owner_types(&self, method: &ast::Function) -> usize {
        let ty = method.params.first().and_then(|param| param.ty.as_ref());
        ty.map_or(0, |ty| ty.args.len())
    }

    fn is_level_high(&self, function: Item) -> bool {
        let module = self.module_of(function);
        self.modules[module].program.level == ast::Level::High
    }

    fn same_type(&mut self, name: &str, own: Type, wanted: Type, interface: &str, span: Span) {
        if own != wanted {
            let (own, wanted) = (self.show(own), self.show(wanted));
            let message = format!("`{name}` is `{own}` here, but `{wanted}` in `{interface}`");
            self.error(span, message);
        }
    }

    /// Whether a value can become one of an `any` or interface.
    pub(super) fn fits_in(&self, ty: Type, wanted: Type) -> bool {
        match (ty, wanted) {
            (Type::Class(own) | Type::Optional(own), Type::Optional(id)) => {
                let is_class = matches!(ty, Type::Class(_));
                return is_class && own == id || self.fits_in(Type::Class(own), Type::Class(id));
            }
            // First it has to be found out that it is not `null`.
            (Type::Optional(_), _) => return false,
            _ => {}
        }
        if let (Type::Class(_), Some(base)) = (ty, self.base_of(ty)) {
            if base == wanted || self.fits_in(base, wanted) {
                return true;
            }
        }
        match wanted {
            Type::Any => !matches!(ty, Type::Any | Type::Void),
            Type::Interface(id) => match ty {
                Type::Struct(own) | Type::Class(own) => {
                    self.structs[own.0].interfaces.contains(&id)
                }
                _ => false,
            },
            _ => false,
        }
    }

    /// How to give a struct or enum an interface.
    pub(super) fn lacks_interface(&self, interface: InterfaceId, ty: Type) -> String {
        let interface = self.show(Type::Interface(interface));
        let (Type::Struct(id) | Type::Class(id)) = ty else {
            unreachable!("only structs and enums have interfaces");
        };
        let found = &self.structs[id.0];
        let (noun, name) = (found.noun(), &found.name.text);
        format!("to give it the interface, declare it as `{noun} {name}({interface})`")
    }

    /// Makes the function that stands for a method of an interface.
    pub(super) fn dispatcher(
        &mut self,
        function: &'a ast::Function,
        interface: InterfaceId,
        signature: &Signature,
    ) -> hir::Function {
        let result = signature.result.unwrap_or(Type::Void);
        let params: Vec<_> = signature.params.iter().copied().flatten().collect();
        let span = function.name.span;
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
        let boxed: Vec<_> = self
            .boxed_types
            .range((interface, 0)..=(interface, usize::MAX))
            .map(|(_, id)| StructId(*id))
            .collect();
        let mut branches = Vec::new();
        for id in boxed {
            let ty = self.struct_type(id);
            let Some(call) = self.call_own(ty, function, &params, result) else {
                continue;
            };
            branches.push((self.is_exactly(LocalId(0), id), answer(call)));
        }
        // There are no values of other types.
        let otherwise = branches.pop().map_or_else(never, |(_, body)| body);
        let body = choose(branches, otherwise);
        let owner = &self.interfaces[interface.0].declaration.name.text;
        hir::Function {
            module: self.module,
            name: format!("{owner}.{}", function.name.text),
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
            body,
        }
    }

    /// Calls the method that a type has for one of an interface, with the parameters of
    /// that one.
    pub(super) fn call_own(
        &mut self,
        ty: Type,
        wanted_function: &ast::Function,
        params: &[Type],
        result: Type,
    ) -> Option<hir::Expr> {
        let span = wanted_function.name.span;
        let name = &wanted_function.name.text;
        let id = match self.method_of(ty, name)? {
            Item::Function(id) => id,
            Item::Generic(id) => {
                let function = self.generics[id.0].body.function;
                if function.params.len() != params.len() {
                    return None;
                }
                let left_out = function.params.iter().zip(params);
                let left_out = left_out.filter(|(param, _)| param.ty.is_none());
                let left_out = left_out.map(|(_, ty)| *ty).collect();
                let arguments = self.types_of(self.declaring(ty, Item::Generic(id)));
                if arguments.len() != function.types.len() {
                    return None;
                }
                self.version(id, arguments, left_out, span)?
            }
            _ => return None,
        };
        let method = self.bodies[id.0].function;
        let found = self.result_of(id, name, span)?;
        if found != result {
            let interface = wanted_function
                .owner
                .as_ref()
                .map_or("", |owner| &owner.text);
            let module = std::mem::replace(&mut self.module, self.bodies[id.0].module);
            let (own, wanted) = (self.show(found), self.show(result));
            let message = format!("`{name}` gives `{own}`, but `{wanted}` in `{interface}`");
            let module = std::mem::replace(&mut self.module, module);
            let place = method
                .result
                .as_ref()
                .map_or(method.name.span, |ty| ty.name.span);
            self.report_once(module, Diagnostic::error(place, message));
            return None;
        }
        // The one it inherits takes an object of the class it is from.
        let own = self.signatures[id.0].params.first().copied().flatten()?;
        let types = self.signatures[id.0].params.clone();
        for (index, (own, wanted)) in types.into_iter().zip(params).enumerate().skip(1) {
            if own? != *wanted {
                let interface = wanted_function
                    .owner
                    .as_ref()
                    .map_or("", |owner| &owner.text);
                let param = &method.params[index];
                let place = param.ty.as_ref().map_or(param.name.span, |ty| ty.name.span);
                let module = std::mem::replace(&mut self.module, self.bodies[id.0].module);
                let (own, wanted) = (self.show(own?), self.show(*wanted));
                let module = std::mem::replace(&mut self.module, module);
                let name = &param.name.text;
                let message = format!("`{name}` is `{own}` here, but `{wanted}` in `{interface}`");
                self.report_once(module, Diagnostic::error(place, message));
                return None;
            }
        }
        let args = params.iter().enumerate().map(|(index, param)| {
            if index == 0 {
                self.unboxed(LocalId(0), params[0], own, span)
            } else {
                hir::Expr {
                    kind: ExprKind::Local(LocalId(index)),
                    ty: *param,
                    span,
                }
            }
        });
        Some(hir::Expr {
            kind: ExprKind::Call(id, args.collect()),
            ty: result,
            span,
        })
    }
}

/// What runs where nothing can lead.
pub(super) fn never() -> Vec<Stmt> {
    vec![Stmt::Loop {
        condition: None,
        step: Vec::new(),
        body: Vec::new(),
    }]
}

/// Runs the first of the branches whose condition is true.
pub(super) fn choose(branches: Vec<(hir::Expr, Vec<Stmt>)>, otherwise: Vec<Stmt>) -> Vec<Stmt> {
    if branches.is_empty() {
        otherwise
    } else {
        vec![Stmt::If {
            branches,
            otherwise,
        }]
    }
}

/// Ends a function with the result of a call.
pub(super) fn answer(call: hir::Expr) -> Vec<Stmt> {
    if call.ty == Type::Void {
        vec![Stmt::Expr(call), Stmt::Return(None)]
    } else {
        vec![Stmt::Return(Some(call))]
    }
}

/// The structs and enums of a module, with the types they take and the interfaces they name.
fn declarations(
    module: &Module,
) -> impl Iterator<Item = (&ast::Name, &[ast::Name], &[ast::TypeRef])> {
    let program = &module.program;
    let structs = program.structs.iter();
    let structs = structs.map(|found| (&found.name, &found.types[..], &found.interfaces[..]));
    let enums = program.enums.iter();
    structs.chain(enums.map(|found| (&found.name, &found.types[..], &found.interfaces[..])))
}
