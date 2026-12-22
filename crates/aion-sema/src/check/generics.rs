//! Functions that leave out the types of parameters. Each combination of types
//! such a function is called with makes a version of it, a function like any
//! other.

use std::collections::HashMap;

use super::Checker;
use super::items::Signature;
use super::results::Body;
use crate::hir::{self, FunctionId, Type};
use aion_ast as ast;
use aion_diagnostics::{Diagnostic, Span};

/// Recursion that keeps changing the types of its arguments could otherwise make
/// more versions than fit in memory.
const MAX_VERSIONS: usize = 1000;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) struct GenericId(pub usize);

pub(super) struct Generic<'a> {
    pub body: Body<'a>,
    /// `None` also stands for the types left out.
    pub signature: Signature,
    /// By the types of all parameters.
    versions: HashMap<Vec<Type>, FunctionId>,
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
    function.params.iter().any(|param| param.ty.is_none())
}

impl Checker<'_> {
    pub(super) fn call_generic(
        &mut self,
        id: GenericId,
        name: &str,
        args: &[ast::Arg],
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        let params = self.generics[id.0].signature.params.clone();
        let function = self.generics[id.0].body.function;
        let args = &self.with_defaults(function, name, args, span)?;
        let args = self.arguments(args, &params);
        let declared = &self.generics[id.0].body.function.params;
        self.expect_args(name, declared.len(), args.len(), span)?;
        let args: Vec<Option<hir::Expr>> = args
            .into_iter()
            .zip(declared.iter().zip(&params))
            .map(|(arg, (param, ty))| match param.ty {
                Some(_) => self.expect(arg, *ty),
                None => self.storable(arg),
            })
            .collect();
        let args = args.into_iter().collect::<Option<Vec<_>>>()?;
        let types = args.iter().map(|arg| arg.ty).collect();
        let version = self.version(id, types, span)?;
        let result = self.result_of(version, name, span)?;
        Some((hir::ExprKind::Call(version, args), result))
    }

    /// The version of a function for these types, which may be new.
    fn version(&mut self, id: GenericId, types: Vec<Type>, span: Span) -> Option<FunctionId> {
        let generic = &mut self.generics[id.0];
        if let Some(&version) = generic.versions.get(&types) {
            return Some(version);
        }
        let number = generic.versions.len();
        if number == MAX_VERSIONS {
            // Once is enough, as each version would repeat it.
            if self.has_too_many_versions.insert(id) {
                let name = &generic.body.function.name.text;
                let message = format!("`{name}` is called with too many combinations of types");
                let help = "write the types of its parameters";
                let error = Diagnostic::error(span, message).with_help(help);
                self.reported.push((self.module, error));
            }
            return None;
        }
        let version = FunctionId(self.bodies.len());
        self.bodies.push(Body {
            version: Some((id, number)),
            ..generic.body
        });
        self.signatures.push(Signature {
            params: types.iter().copied().map(Some).collect(),
            ..generic.signature.clone()
        });
        generic.versions.insert(types, version);
        Some(version)
    }

    /// Adds to an error in a version what the types left out are in it.
    pub(super) fn name_types(&self, version: FunctionId, error: &mut Diagnostic) {
        let params = &self.bodies[version.0].function.params;
        let types = &self.signatures[version.0].params;
        let mut names = Vec::new();
        for (param, ty) in params.iter().zip(types) {
            if let (None, Some(ty)) = (&param.ty, ty) {
                names.push(format!("`{}` is `{}`", param.name.text, self.show(*ty)));
            }
        }
        let last = names.pop().unwrap_or_default();
        let names = if names.is_empty() {
            last
        } else {
            format!("{} and {last}", names.join(", "))
        };
        error.help = Some(match error.help.take() {
            Some(help) => format!("{help} (here {names})"),
            None => format!("here {names}"),
        });
    }
}
