//! Functions that take types or leave out those of parameters. Each combination of types
//! such a function is called with makes a version of it, a function like any
//! other.

use std::collections::HashMap;

use super::Checker;
use super::items::Signature;
use super::results::Body;
use super::templates::{Inferred, Taker};
use crate::hir::{self, FunctionId, Type};
use isimud_ast as ast;
use isimud_diagnostics::{Diagnostic, Span};

/// Recursion that keeps changing the types of its arguments could otherwise make
/// more versions than fit in memory.
const MAX_VERSIONS: usize = 1000;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) struct GenericId(pub usize);

pub(super) struct Generic<'a> {
    pub body: Body<'a>,
    /// `None` also stands for the types left out.
    pub signature: Signature,
    /// By the types it takes and those of the parameters that leave them out, and by
    /// `shares_fields`.
    versions: HashMap<(Vec<Type>, bool), FunctionId>,
}

impl<'a> Generic<'a> {
    pub fn new(body: Body<'a>) -> Self {
        Self {
            body,
            signature: Signature::default(),
            versions: HashMap::new(),
        }
    }
}

pub(super) fn is_generic(function: &ast::Function) -> bool {
    !function.types.is_empty() || function.params.iter().any(|param| param.ty.is_none())
}

impl Checker<'_> {
    pub(super) fn call_generic(
        &mut self,
        id: GenericId,
        name: &str,
        given: Option<Vec<Type>>,
        args: &[ast::Arg],
        span: Span,
        wanted: Option<Type>,
    ) -> Option<(hir::ExprKind, Type)> {
        let body = self.generics[id.0].body;
        let function = body.function;
        if function.is_unsafe {
            self.needs_unsafe(span, &format!("calling `{name}`"));
        }
        let args = &self.with_defaults(function, name, args, span)?;
        if args.len() != function.params.len() || args.iter().any(|arg| arg.name.is_some()) {
            let params = self.generics[id.0].signature.params.clone();
            self.arguments(args, &params);
            self.expect_args(name, params.len(), args.len(), span)?;
            return None;
        }
        let mut hints = vec![None; function.types.len()];
        if let (Some(written), Some(wanted)) = (&function.result, wanted) {
            self.unify(
                &function.types,
                written,
                written.pointers,
                wanted,
                &mut hints,
            );
        }
        let taker = Taker {
            module: body.module,
            name,
            types: &function.types,
            params: function
                .params
                .iter()
                .map(|param| param.ty.as_ref().map(Into::into))
                .collect(),
            given: match given {
                // Those of its struct come first, and its own can be left out.
                Some(types) => {
                    let mut given: Vec<_> = types.into_iter().map(Some).collect();
                    given.resize(function.types.len(), None);
                    given
                }
                None => vec![None; function.types.len()],
            },
            hints,
        };
        let values: Vec<_> = args.iter().map(|arg| &arg.value).collect();
        let Inferred { types, values } = self.infer(taker, &values, span)?;
        let mut left_out = Vec::new();
        let mut args = Vec::new();
        for (param, value) in function.params.iter().zip(values) {
            args.push(if param.ty.is_none() {
                let value = self.storable(value);
                left_out.extend(value.as_ref().map(|value| value.ty));
                value
            } else {
                value
            });
        }
        if function
            .params
            .iter()
            .zip(&args)
            .any(|(param, arg)| param.ty.is_none() && arg.is_none())
        {
            return None;
        }
        let version = self.version(id, types, left_out, span)?;
        let params = self.signatures[version.0].params.clone();
        let args: Vec<_> = args.into_iter().zip(params).collect();
        let args = args.into_iter().map(|(arg, ty)| self.expect(arg, ty));
        let args = args
            .collect::<Vec<_>>()
            .into_iter()
            .collect::<Option<Vec<_>>>()?;
        let result = self.result_of(version, name, span)?;
        Some((hir::ExprKind::Call(version, args), result))
    }

    /// The version of a function for these types, which may be new.
    pub(super) fn version(
        &mut self,
        id: GenericId,
        arguments: Vec<Type>,
        left_out: Vec<Type>,
        span: Span,
    ) -> Option<FunctionId> {
        let mut given = arguments.iter().chain(&left_out);
        let held = given.find(|ty| matches!(ty, Type::Loan(..)) || self.owns(**ty));
        if let Some(ty) = held.copied() {
            let shown = self.show(ty);
            let message = format!("a function for any type cannot take `{shown}`");
            self.diagnostics.push(
                Diagnostic::error(span, message)
                    .with_help("write `own` or `ref` in the type of its parameter"),
            );
            return None;
        }
        let generic = &self.generics[id.0];
        let types: Vec<_> = arguments.iter().chain(&left_out).copied().collect();
        let shares_fields = arguments.iter().any(|ty| self.shares_hidden(*ty));
        let types = (types, shares_fields);
        if let Some(&version) = generic.versions.get(&types) {
            return Some(version);
        }
        let body = generic.body;
        let function = body.function;
        let name = &function.name.text;
        let names = &function.types;
        self.have_bounds(body.module, name, names, &function.bounds, &arguments, span)?;
        let generic = &self.generics[id.0];
        let number = generic.versions.len();
        if number == MAX_VERSIONS {
            // Once is enough, as each version would repeat it.
            if self.has_too_many_versions.insert(id) {
                let name = &generic.body.function.name.text;
                let message = format!("`{name}` is called with too many combinations of types");
                let mut error = Diagnostic::error(span, message);
                if arguments.is_empty() {
                    error = error.with_help("write the types of its parameters");
                }
                self.reported.push((self.module, error));
            }
            return None;
        }
        let version = FunctionId(self.bodies.len());
        self.bodies.push(Body {
            version: Some((id, number)),
            shares_fields,
            ..generic.body
        });
        self.signatures.push(generic.signature.clone());
        self.generics[id.0].versions.insert(types, version);
        self.resolve_version(version, arguments, left_out);
        if self.interface_methods.contains(&id) {
            if let Some(Some(Type::Interface(own))) = self.signatures[version.0].params.first() {
                self.dispatchers.insert(version, *own);
            }
        }
        Some(version)
    }

    /// Finds the types in the signature of a version.
    fn resolve_version(&mut self, id: FunctionId, arguments: Vec<Type>, left_out: Vec<Type>) {
        let body = self.bodies[id.0];
        let function = body.function;
        let module = std::mem::replace(&mut self.module, body.module);
        let names = function.types.iter().map(|name| name.text.as_str());
        let names = names.zip(arguments.iter().copied().map(Some)).collect();
        let known = std::mem::replace(&mut self.type_arguments, names);
        let outside = std::mem::take(&mut self.diagnostics);
        let mut left_out = left_out.into_iter();
        let params = function.params.iter().map(|param| match &param.ty {
            Some(written) => self.variable_type(written),
            None => left_out.next(),
        });
        let params = params.collect();
        let result = match &function.result {
            Some(written) => self.resolve_type(written),
            None => self.signatures[id.0].result,
        };
        let errors = std::mem::replace(&mut self.diagnostics, outside);
        let signature = &mut self.signatures[id.0];
        signature.params = params;
        signature.result = result;
        signature.arguments = arguments;
        for mut error in errors {
            self.name_types(id, &mut error);
            self.report_once(body.module, error);
        }
        self.type_arguments = known;
        self.module = module;
    }

    /// Adds to an error in a version what the types left out are in it.
    pub(super) fn name_types(&self, version: FunctionId, error: &mut Diagnostic) {
        let function = self.bodies[version.0].function;
        let signature = &self.signatures[version.0];
        let types = function.types.iter().zip(&signature.arguments);
        let mut names: Vec<_> = types.map(|(name, ty)| (name.text.as_str(), *ty)).collect();
        for (param, ty) in function.params.iter().zip(&signature.params) {
            if let (None, Some(ty)) = (&param.ty, ty) {
                names.push((param.name.text.as_str(), *ty));
            }
        }
        self.explain(error, names);
    }
}
