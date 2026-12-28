//! Functions as values: those without a name, such as `fn(x): x + step`, and those with one.
//!
//! Each is a function like any other, whose first parameters are the variables it uses. Its
//! value is a struct with copies of them, kept as in an `any`. For each type of function there
//! is one that finds out which of these it was given, and calls it. So all that is found out
//! about calls, such as which can fail, holds for these too.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use super::interfaces::{answer, choose, never};
use super::items::{Item, Signature};
use super::objects::OwnerKey;
use super::results::Body;
use super::structs::Place;
use super::templates::Arguments;
use super::{Binding, Checker, LocalKind, MARKER};
use crate::hir::{self, CallableId, ExprKind, FunctionId, Local, LocalId, StructId, Type};
use isimud_ast as ast;
use isimud_diagnostics::{Diagnostic, Span};

/// What tells one function without a name from another.
#[derive(Clone, PartialEq, Eq, Hash)]
enum Key {
    /// Its module and place there, the types that the names of types around it stand for, those of
    /// its copies and parameters, and that of its result if its place tells it.
    Closure(
        (usize, usize),
        Vec<Option<Type>>,
        Vec<Type>,
        Vec<Type>,
        Option<Type>,
    ),
    Named(FunctionId),
}

/// A variable that a function without a name uses.
#[derive(Clone, Copy)]
pub(super) struct Copy<'a> {
    name: &'a str,
    ty: Type,
    defined: Option<Span>,
}

#[derive(Clone)]
pub(super) struct Closure<'a> {
    pub copies: Vec<Copy<'a>>,
    pub type_arguments: Arguments<'a>,
    /// The type whose method it is in.
    pub owner: Option<OwnerKey<'a>>,
}

#[derive(Default)]
pub(super) struct Closures<'a> {
    /// Without the struct of its value while its result is not known.
    known: HashMap<Key, (Option<StructId>, FunctionId)>,
    bodies: HashMap<FunctionId, Closure<'a>>,
    /// The functions that find out which one to call.
    callers: HashMap<CallableId, FunctionId>,
    called: HashMap<FunctionId, CallableId>,
    /// The values of each type, in the order they were found.
    values: HashMap<CallableId, Vec<(StructId, FunctionId, usize)>>,
    /// Which functions the program really has. Others were made while less was known.
    used: HashSet<FunctionId>,
}

impl<'a> Closures<'a> {
    pub fn body(&self, id: FunctionId) -> Option<&Closure<'a>> {
        self.bodies.get(&id)
    }

    /// The type of the functions that this one calls, if it is there for that.
    pub fn calls(&self, id: FunctionId) -> Option<CallableId> {
        self.called.get(&id).copied()
    }

    /// Whether this is a function without a name, or one that calls what it is given. Neither
    /// says whether it can fail.
    pub fn is_made_for(&self, id: FunctionId) -> bool {
        self.bodies.contains_key(&id) || self.called.contains_key(&id)
    }

    pub fn forget_uses(&mut self) {
        self.used.clear();
    }

    pub fn is_used(&self, id: FunctionId) -> bool {
        self.used.contains(&id)
    }

    /// The structs with the variables that the functions of a type use.
    pub fn structs(&self, id: CallableId) -> Vec<StructId> {
        let values = self.values.get(&id).into_iter().flatten();
        values.map(|(own, ..)| *own).collect()
    }

    pub fn symbol(&self, id: Option<FunctionId>) -> String {
        // No name in Isimud has a space.
        format!("fn {}", id.map_or(0, |id| id.0))
    }
}

impl<'a> Checker<'a> {
    /// Resolves `fn T(A, B)` where it is not a pointer.
    pub(super) fn closure_type(&mut self, ty: &ast::TypeRef) -> Option<Type> {
        let params: Vec<_> = ty.params.iter().map(|ty| self.value_type(ty)).collect();
        let result = match &ty.element {
            None => Type::Void,
            Some(written) => self.resolve_type(written)?,
        };
        let params = params.into_iter().collect::<Option<Vec<_>>>()?;
        Some(Type::Closure(self.callable_of(params, result)))
    }

    pub(super) fn closure(
        &mut self,
        index: usize,
        wanted: Option<Type>,
        span: Span,
    ) -> Option<(ExprKind, Type)> {
        match wanted {
            Some(Type::Closure(id)) => {
                let (params, result) = self.callables[id.0].clone();
                let params: Vec<_> = params.into_iter().map(Some).collect();
                self.closure_with(index, Some(&params), Some(result), span)
            }
            Some(Type::Function(_)) => {
                self.diagnostics.push(
                    Diagnostic::error(span, "a function without a name has no address")
                        .with_help("declare one with a name and `extern`, and give its address"),
                );
                None
            }
            _ => self.closure_with(index, None, None, span),
        }
    }

    /// Checks a function without a name. `wanted` has the types of its parameters that its place
    /// tells.
    pub(super) fn closure_with(
        &mut self,
        index: usize,
        wanted: Option<&[Option<Type>]>,
        result: Option<Type>,
        span: Span,
    ) -> Option<(ExprKind, Type)> {
        let modules = self.modules;
        let ast::Closure { function, names } = &modules[self.module].program.closures[index];
        if let Some(wanted) = wanted {
            if wanted.len() != function.params.len() {
                self.wrong_count(wanted.len(), function.params.len(), span);
                return None;
            }
        }
        let mut params = Vec::new();
        for (index, param) in function.params.iter().enumerate() {
            let known = wanted.and_then(|wanted| wanted[index]);
            params.push(match &param.ty {
                Some(written) => self.value_type(written),
                None if known.is_none() && self.current.is_some() => {
                    let name = &param.name.text;
                    self.diagnostics.push(
                        Diagnostic::error(
                            param.name.span,
                            format!("nothing tells the type of `{name}`"),
                        )
                        .with_help(format!("write it, as in `fn({name}: int)`")),
                    );
                    None
                }
                None => known,
            });
        }
        let params = params.into_iter().collect::<Option<Vec<_>>>()?;
        // Without all types, only the versions of the function around it have this one.
        self.current?;
        let mut copies = Vec::new();
        let mut values = Vec::new();
        // An editor asks for all that could be there.
        let every: Vec<ast::Name>;
        let names = if names.iter().any(|name| name.text == MARKER) {
            let visible = self.scope.keys().filter(|name| !name.starts_with(' '));
            every = visible
                .filter(|name| {
                    !function
                        .params
                        .iter()
                        .any(|param| param.name.text == **name)
                })
                .map(|name| ast::Name {
                    text: name.to_string(),
                    span,
                })
                .collect();
            &every
        } else {
            names
        };
        for name in names {
            let Some((&own, &binding)) = self.scope.get_key_value(name.text.as_str()) else {
                continue;
            };
            if matches!(binding.kind, LocalKind::Global { .. } | LocalKind::Field(_)) {
                continue;
            }
            let (local, ty) = binding.local?;
            self.means_variable(&name.text, name.span);
            if matches!(ty, Type::Loan(..)) || self.owns(ty) {
                let text = &name.text;
                let message = format!("a function without a name cannot use `{text}`");
                self.diagnostics.push(
                    Diagnostic::error(name.span, message)
                        .with_help("it has copies of what it uses, and an owner is never copied"),
                );
                return None;
            }
            copies.push(Copy {
                name: own,
                ty,
                defined: binding.defined,
            });
            values.push(hir::Expr {
                kind: ExprKind::Local(local),
                ty,
                span: name.span,
            });
        }
        let types: Vec<_> = copies.iter().map(|copy| copy.ty).collect();
        let key = Key::Closure(
            (self.module, index),
            self.type_arguments.iter().map(|(_, ty)| *ty).collect(),
            types.clone(),
            params.clone(),
            result,
        );
        let id = match self.closures.known.get(&key) {
            Some((_, id)) => *id,
            None => {
                let id = FunctionId(self.bodies.len());
                let position = self
                    .current
                    .map_or(0, |current| self.bodies[current.0].position);
                self.bodies.push(Body {
                    module: self.module,
                    position,
                    function,
                    version: None,
                    shares_fields: self.shares_fields,
                });
                self.signatures.push(Signature {
                    params: types.iter().chain(&params).copied().map(Some).collect(),
                    result,
                    is_pending: result.is_none(),
                    arguments: Vec::new(),
                });
                let closure = Closure {
                    copies,
                    type_arguments: self.type_arguments.clone(),
                    owner: self.owner,
                };
                self.closures.bodies.insert(id, closure);
                id
            }
        };
        self.closures.used.insert(id);
        let found = self.result_of(id, "fn", span);
        if found.is_none() {
            // The next time, this one is known.
            self.closures.known.entry(key).or_insert((None, id));
            return None;
        }
        self.closure_value(key, id, params, found?, values, span)
    }

    fn wrong_count(&mut self, wanted: usize, found: usize, span: Span) {
        let noun = if wanted == 1 {
            "parameter"
        } else {
            "parameters"
        };
        let message = format!("expected a function with {wanted} {noun}, found one with {found}");
        self.error(span, message);
    }

    /// Makes the value of a function from the variables it uses.
    fn closure_value(
        &mut self,
        key: Key,
        id: FunctionId,
        params: Vec<Type>,
        result: Type,
        mut values: Vec<hir::Expr>,
        span: Span,
    ) -> Option<(ExprKind, Type)> {
        let count = values.len();
        let callable = self.callable_of(params, result);
        let own = match self.closures.known.get(&key) {
            Some((Some(own), _)) => *own,
            _ => {
                let mut types: Vec<_> = values.iter().map(|value| value.ty).collect();
                if types.is_empty() {
                    types.push(Type::Bool);
                }
                let own = self.nameless_struct(types);
                self.closures.known.insert(key, (Some(own), id));
                own
            }
        };
        let known = self.closures.values.entry(callable).or_default();
        if !known.contains(&(own, id, count)) {
            known.push((own, id, count));
        }
        if values.is_empty() {
            // No struct is empty.
            values.push(hir::Expr {
                kind: ExprKind::Bool(false),
                ty: Type::Bool,
                span,
            });
        }
        let fields = ExprKind::Struct(values.into_iter().enumerate().collect());
        Some((self.object(own, fields, span), Type::Closure(callable)))
    }

    /// The value of a function with a name. `None` if there is no such function, or if only a
    /// call of it is possible.
    pub(super) fn function_value(
        &mut self,
        name: &str,
        wanted: Option<Type>,
        span: Span,
    ) -> Option<Option<(ExprKind, Type)>> {
        let wanted = match wanted {
            Some(Type::Closure(id)) => {
                let params = self.callables[id.0].0.iter();
                Some(params.copied().map(Some).collect::<Vec<_>>())
            }
            _ if self.is_low() => return None,
            _ => None,
        };
        self.function_value_with(name, wanted.as_deref(), span)
    }

    pub(super) fn function_value_with(
        &mut self,
        name: &str,
        wanted: Option<&[Option<Type>]>,
        span: Span,
    ) -> Option<Option<(ExprKind, Type)>> {
        let item = self.item_named(name)?;
        let function = match item {
            Item::Function(id) => self.bodies[id.0].function,
            Item::Generic(id) => self.generics[id.0].body.function,
            _ => return None,
        };
        if function.is_unsafe || function.linkage != ast::Linkage::Isimud {
            return None;
        }
        if let Some(wanted) = wanted {
            if wanted.len() != function.params.len() {
                self.wrong_count(wanted.len(), function.params.len(), span);
                return Some(None);
            }
        }
        let id = match item {
            Item::Function(id) => id,
            Item::Generic(id) => {
                let wanted: Vec<Type> = wanted?.iter().copied().collect::<Option<_>>()?;
                let mut types = vec![None; function.types.len()];
                let mut left_out = Vec::new();
                for (param, ty) in function.params.iter().zip(wanted) {
                    match &param.ty {
                        Some(written) => {
                            self.unify(&function.types, written, written.pointers, ty, &mut types)
                        }
                        None => left_out.push(ty),
                    }
                }
                let types = types.into_iter().collect::<Option<Vec<_>>>()?;
                let Some(id) = self.version(id, types, left_out, span) else {
                    return Some(None);
                };
                id
            }
            _ => unreachable!("only functions are left"),
        };
        self.means(span, super::uses::Meaning::Item(item));
        let params = self.signatures[id.0].params.clone();
        let value = || {
            let params = params.into_iter().collect::<Option<Vec<_>>>()?;
            let result = self.result_of(id, name, span)?;
            self.closure_value(Key::Named(id), id, params, result, Vec::new(), span)
        };
        Some(value())
    }

    /// Lets a function without a name use the copy of a variable.
    pub(super) fn declare_copy(&mut self, copy: &Copy<'a>) {
        let local = LocalId(self.locals.len());
        self.locals.push(Local {
            name: copy.name.to_string(),
            ty: copy.ty,
            global: None,
        });
        let binding = Binding {
            kind: LocalKind::Copied,
            local: Some((local, copy.ty)),
            defined: copy.defined,
        };
        self.scope.insert(copy.name, binding);
    }

    /// Checks a call of the function that a value is.
    pub(super) fn call_closure(
        &mut self,
        id: CallableId,
        function: hir::Expr,
        args: &[ast::Arg],
        span: Span,
    ) -> Option<(ExprKind, Type)> {
        let (params, result) = self.callables[id.0].clone();
        let wanted: Vec<_> = params.iter().copied().map(Some).collect();
        let args = self.typed_arguments("this function", args, &wanted, span)?;
        let caller = match self.closures.callers.get(&id) {
            Some(caller) => *caller,
            None => {
                let caller = FunctionId(self.bodies.len());
                self.bodies.push(Body {
                    module: self.module,
                    position: 0,
                    function: &MADE,
                    version: None,
                    shares_fields: false,
                });
                self.signatures.push(Signature {
                    params: std::iter::once(Type::Closure(id))
                        .chain(params)
                        .map(Some)
                        .collect(),
                    result: Some(result),
                    ..Signature::default()
                });
                self.closures.callers.insert(id, caller);
                self.closures.called.insert(caller, id);
                caller
            }
        };
        let args = std::iter::once(function).chain(args).collect();
        Some((ExprKind::Call(caller, args), result))
    }

    /// Makes the function that calls the one it is given.
    pub(super) fn closure_caller(
        &mut self,
        callable: CallableId,
        place: &ast::Function,
    ) -> hir::Function {
        let (params, result) = self.callables[callable.0].clone();
        let span = place.name.span;
        let types = std::iter::once(Type::Closure(callable)).chain(params);
        let locals: Vec<_> = types
            .map(|ty| Local {
                name: "value".to_string(),
                ty,
                global: None,
            })
            .collect();
        let values = self.closures.values.get(&callable);
        let mut branches = Vec::new();
        for (own, id, count) in values.cloned().unwrap_or_default() {
            if self.closures.bodies.contains_key(&id) && !self.closures.is_used(id) {
                continue;
            }
            let copies = &self.signatures[id.0].params[..count];
            let copies = copies.iter().copied().flatten().enumerate();
            let copies = copies.map(|(index, ty)| hir::Expr {
                kind: ExprKind::Field(
                    Box::new(hir::Expr {
                        kind: ExprKind::ErrorValue(LocalId(0)),
                        ty: Type::Struct(own),
                        span,
                    }),
                    index,
                ),
                ty,
                span,
            });
            let given = locals.iter().enumerate().skip(1);
            let given = given.map(|(index, local)| hir::Expr {
                kind: ExprKind::Local(LocalId(index)),
                ty: local.ty,
                span,
            });
            let call = hir::Expr {
                kind: ExprKind::Call(id, copies.chain(given).collect()),
                ty: result,
                span,
            };
            branches.push((self.is_exactly(LocalId(0), own), answer(call)));
        }
        // There are no other values.
        let otherwise = branches.pop().map_or_else(never, |(_, body)| body);
        hir::Function {
            module: self.module,
            name: format!("call {}", callable.0),
            version: None,
            kept_result: None,
            name_span: span,
            param_count: locals.len(),
            locals,
            result,
            throws: false,
            is_native: false,
            linkage: ast::Linkage::Isimud,
            section: None,
            is_exported: false,
            body: choose(branches, otherwise),
        }
    }
}

/// What stands for the functions that call others. Only its place is ever used.
static MADE: LazyLock<ast::Function> = LazyLock::new(|| {
    let span = Span::new(0, 0);
    ast::Function {
        is_public: false,
        access: ast::Access::File,
        is_abstract: false,
        is_const: false,
        is_unsafe: false,
        owner: None,
        name: ast::Name {
            text: String::new(),
            span,
        },
        types: Vec::new(),
        bounds: Vec::new(),
        params: Vec::new(),
        result: None,
        throws: false,
        body: ast::Block {
            statements: Vec::new(),
            close: span,
        },
        is_native: false,
        linkage: ast::Linkage::Isimud,
        section: None,
        is_script: false,
    }
});

/// The name of what tells how to sort.
pub(super) const BY: &str = "by";

impl Checker<'_> {
    /// Checks a function that is written or named where one with these parameters goes. `None` if
    /// it is something else.
    pub(super) fn function_argument(
        &mut self,
        value: &ast::Expr,
        wanted: &[Option<Type>],
    ) -> Option<Option<hir::Expr>> {
        let span = value.span;
        let found = match &value.kind {
            ast::ExprKind::Function(index) => self.closure_with(*index, Some(wanted), None, span),
            ast::ExprKind::Name(name) if !self.scope.contains_key(name.as_str()) => {
                self.function_value_with(name, Some(wanted), span)?
            }
            _ => return None,
        };
        Some(found.map(|(kind, ty)| hir::Expr { kind, ty, span }))
    }

    /// Checks what tells how to sort elements of a type: a function that gives something with an
    /// order for each.
    pub(super) fn sort_key(&mut self, key: &ast::Expr, element: Type) -> Option<hir::Expr> {
        let span = key.span;
        let wanted = [Some(element)];
        let key = match self.function_argument(key, &wanted) {
            Some(found) => found?,
            None => self.expr(key, None)?,
        };
        let shown = self.show(element);
        let result = match key.ty {
            Type::Closure(id) if self.callables[id.0].0 == [element] => self.callables[id.0].1,
            ty => {
                let found = self.show(ty);
                let message = format!("expected a function that takes `{shown}`, found `{found}`");
                self.diagnostics.push(
                    Diagnostic::error(span, message)
                        .with_help("give one, as in `by: fn(item): item.name`"),
                );
                return None;
            }
        };
        if !self.is_ordered(result) {
            let shown = self.show(result);
            self.diagnostics.push(
                Diagnostic::error(span, format!("cannot sort by values of type `{shown}`"))
                    .with_help("only numbers, strings and tuples of them have an order"),
            );
            return None;
        }
        Some(key)
    }

    /// Checks `items.sort(by: key)`.
    pub(super) fn sort_by(
        &mut self,
        mut place: Place,
        element: Type,
        key: &ast::Expr,
        span: Span,
    ) -> Option<(ExprKind, Type)> {
        let key = self.sort_key(key, element)?;
        // The way to the list is taken twice, but what it calls runs once.
        let mut statements = Vec::new();
        for (step, _) in &mut place.steps {
            let value = match step {
                hir::Step::Index(index) => &mut *index.value,
                hir::Step::Key(key) => key,
                hir::Step::Field(_) | hir::Step::Deref(_) => continue,
            };
            let (statement, read) = self.keep(value.clone());
            statements.push(statement);
            *value = read;
        }
        let sorted = self.library_call("sorted_by", vec![place.read(), key], span)?;
        statements.push(place.store(sorted));
        // It gives no value.
        let is_true = hir::Expr {
            kind: ExprKind::Bool(true),
            ty: Type::Bool,
            span,
        };
        let nothing = hir::Expr {
            kind: ExprKind::Assert(Box::new(is_true), None),
            ty: Type::Void,
            span,
        };
        Some((ExprKind::Do(statements, Box::new(nothing)), Type::Void))
    }
}
