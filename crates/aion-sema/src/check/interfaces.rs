//! Interfaces. A value of one is kept with its own type, and each method is a function that
//! finds that type out and calls the method it has.

use super::classes::DROP;
use super::items::{Item, Signature};
use super::objects::INIT;
use super::results::Body;
use super::{Checker, Module};
use crate::hir::{self, ExprKind, FunctionId, InterfaceId, Local, LocalId, Stmt, StructId, Type};
use aion_ast as ast;
use aion_diagnostics::{Diagnostic, Span};

pub(super) struct Interface<'a> {
    pub module: usize,
    pub declaration: &'a ast::Interface,
}

impl<'a> Checker<'a> {
    pub(super) fn declare_interface(&mut self, declaration: &'a ast::Interface) -> Item {
        let id = InterfaceId(self.interfaces.len());
        self.interfaces.push(Interface {
            module: self.module,
            declaration,
        });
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
            if let Some(name) = method.types.first() {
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
            let function = FunctionId(self.bodies.len());
            self.bodies.push(Body {
                module: self.module,
                position: 0,
                function: method,
                version: None,
            });
            self.signatures.push(Signature::default());
            self.dispatchers.insert(function, id);
            self.declare_method(&declaration.name, &method.name, Item::Function(function));
        }
        if declaration.methods.is_empty() {
            self.error(
                declaration.name.span,
                "an interface needs at least one method",
            );
        }
        Item::Interface(id)
    }

    /// Whether a function is the method of an interface, which has no body.
    pub(super) fn is_dispatcher(&self, function: &ast::Function) -> bool {
        self.dispatchers
            .keys()
            .any(|id| std::ptr::eq(self.bodies[id.0].function, function))
    }

    /// Finds the interfaces that the structs and enums of a module say they have.
    pub(super) fn resolve_interfaces(&mut self, module: &'a Module) {
        for (name, written) in declarations(module) {
            let mut found = Vec::new();
            let mut has_base = false;
            for ty in written {
                match self.resolve_type(ty) {
                    Some(Type::Class(base)) => {
                        if has_base {
                            self.error(ty.name.span, "a class can extend only one other");
                        } else {
                            self.extend(name, base, ty);
                        }
                        has_base = true;
                    }
                    Some(Type::Interface(id)) if found.contains(&id) => {
                        let message = format!("`{}` is named twice", ty.name.text);
                        self.error(ty.name.span, message);
                    }
                    Some(Type::Interface(id)) => found.push(id),
                    Some(other) => {
                        let shown = self.show(other);
                        self.error(ty.name.span, format!("`{shown}` is not an interface"));
                    }
                    None => {}
                }
            }
            self.has_interfaces.insert((self.module, &name.text), found);
        }
    }

    /// Checks that the structs and enums of a module have the methods of their interfaces.
    pub(super) fn check_interfaces(&mut self, module: &'a Module) {
        for (name, written) in declarations(module) {
            let owner = (self.module, name.text.as_str());
            let found = self.has_interfaces.get(&owner).cloned().unwrap_or_default();
            let own_type = match self.names[self.module].items.get(name.text.as_str()) {
                Some(Item::Struct(id)) => Some(self.struct_type(*id)),
                _ => None,
            };
            for id in found {
                let span = self.interfaces[id.0].declaration.name.text.as_str();
                let written = written.iter().find(|ty| ty.name.text == span);
                let written = written.map_or(name, |ty| &ty.name);
                let interface = self.interfaces[id.0].declaration;
                for wanted in &interface.methods {
                    let ty = Type::Interface(id);
                    if wanted.name.text == DROP {
                        // Reported where the interface is.
                        continue;
                    }
                    let Some(Item::Function(function)) = self.method_of(ty, &wanted.name.text)
                    else {
                        continue;
                    };
                    let method = match own_type {
                        Some(ty) => self.method_of(ty, &wanted.name.text),
                        None => {
                            let methods = self.methods.get(&owner);
                            methods.and_then(|all| all.get(wanted.name.text.as_str()).copied())
                        }
                    };
                    let method = method.filter(|method| self.function_of(*method).takes_self());
                    if let Some(method) = method {
                        self.compare_methods(method, function, &interface.name.text);
                    } else {
                        let (own, method) = (&name.text, &wanted.name.text);
                        let interface = &written.text;
                        let message =
                            format!("`{own}` has no method `{method}`, which `{interface}` needs");
                        self.error(written.span, message);
                    }
                }
            }
        }
    }

    /// Checks that a method can stand for the one of an interface.
    pub(super) fn compare_methods(&mut self, method: Item, wanted: FunctionId, interface: &str) {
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
        let expected = self.signatures[wanted.0].clone();
        let declared = self.bodies[wanted.0].function;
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
    fn owner_types(&self, method: &ast::Function) -> usize {
        let ty = method.params.first().and_then(|param| param.ty.as_ref());
        ty.map_or(0, |ty| ty.args.len())
    }

    fn is_level_high(&self, function: FunctionId) -> bool {
        let module = self.bodies[function.0].module;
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
            Type::Interface(id) => match (ty, self.owner_of(ty)) {
                (Type::Struct(_) | Type::Class(_), Some(owner)) => {
                    let found = self.has_interfaces.get(&owner);
                    found.is_some_and(|found| found.contains(&id))
                }
                _ => false,
            },
            _ => false,
        }
    }

    /// How to give a struct or enum an interface.
    pub(super) fn lacks_interface(&self, interface: InterfaceId, ty: Type) -> String {
        let interface = &self.interfaces[interface.0].declaration.name.text;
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
            linkage: ast::Linkage::Aion,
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
        wanted: &ast::Function,
        params: &[Type],
        result: Type,
    ) -> Option<hir::Expr> {
        let span = wanted.name.span;
        let name = &wanted.name.text;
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
                let (Type::Struct(owner) | Type::Class(owner)) = ty else {
                    return None;
                };
                let arguments = self.structs[owner.0].arguments.clone();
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
            let interface = wanted.owner.as_ref().map_or("", |owner| &owner.text);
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

/// The structs and enums of a module, with the interfaces they name.
fn declarations(module: &Module) -> impl Iterator<Item = (&ast::Name, &[ast::TypeRef])> {
    let program = &module.program;
    let structs = program.structs.iter();
    let structs = structs.map(|found| (&found.name, found.interfaces.as_slice()));
    let enums = program.enums.iter();
    structs.chain(enums.map(|found| (&found.name, found.interfaces.as_slice())))
}
