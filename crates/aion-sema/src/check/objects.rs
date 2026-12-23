//! What the members of a type have besides fields and methods: where they can be used,
//! constants, functions of the type itself, and the `init` that makes objects.

use std::collections::BTreeSet;

use super::classes::DROP;
use super::given::{Gap, Making, gaps_in_init, uses_whole_object};
use super::items::Item;
use super::{Checker, Module, SELF};
use crate::hir::{self, ExprKind, Function, FunctionId, Stmt, StructId, Type};
use aion_ast::{self as ast, Access};
use aion_diagnostics::{Diagnostic, Span};

/// The method that gives a new object its values.
pub(super) const INIT: &str = "init";

/// A place where nothing is declared, for the way through all classes that one extends.
pub(super) const NOWHERE: OwnerKey = (usize::MAX, "");

/// A constant of a type.
pub(super) struct Constant<'a> {
    pub declaration: &'a ast::Constant,
    /// `None` if it is wrong and already reported.
    pub value: Option<hir::Expr>,
}

/// A type that can have members, by its module and name.
pub(super) type OwnerKey<'a> = (usize, &'a str);

/// What to call a member that cannot be used in a place.
pub(super) fn hidden_as(access: Access) -> &'static str {
    match access {
        Access::Private => "private",
        Access::Protected => "protected",
        Access::File | Access::Public => "not public",
    }
}

impl<'a> Checker<'a> {
    // Access

    /// Whether the function being checked can use a member that `owner` declares.
    pub(super) fn can_use(&self, access: Access, owner: OwnerKey) -> bool {
        match access {
            Access::Public => true,
            Access::File => owner.0 == self.module,
            Access::Private => self.owner == Some(owner),
            Access::Protected => {
                let mut current = self.owner;
                while let Some(class) = current {
                    if class == owner {
                        return true;
                    }
                    current = self.base_key(class);
                }
                false
            }
        }
    }

    pub(super) fn base_key(&self, class: OwnerKey) -> Option<OwnerKey<'a>> {
        self.bases.get(&class).map(|base| base.key)
    }

    /// The type that declares a method or function of a type.
    pub(super) fn declarer(&self, item: Item) -> OwnerKey<'a> {
        let owner = self.function_of(item).owner.as_ref();
        (
            self.module_of(item),
            owner.map_or("", |owner| owner.text.as_str()),
        )
    }

    pub(super) fn can_use_item(&self, item: Item) -> bool {
        self.can_use(self.function_of(item).access, self.declarer(item))
    }

    // Constants

    pub(super) fn declare_constants(&mut self, module: &'a Module) {
        for declaration in &module.program.constants {
            let owner = (self.module, declaration.owner.text.as_str());
            let name = declaration.name.text.as_str();
            let is_method = self
                .methods
                .get(&owner)
                .is_some_and(|found| found.contains_key(name));
            let known = self.constants.entry(owner).or_default();
            if is_method
                || known
                    .iter()
                    .any(|other| other.declaration.name.text == name)
            {
                let message = format!("`{}` already has a `{name}`", owner.1);
                self.error(declaration.name.span, message);
                continue;
            }
            known.push(Constant {
                declaration,
                value: None,
            });
        }
    }

    /// Finds the values of the constants of a module, once its types are known.
    pub(super) fn check_constants(&mut self, module: &'a Module) {
        for declaration in &module.program.constants {
            let ty = declaration.ty.as_ref().map(|ty| self.value_type(ty));
            // Those of a module are only in the library.
            let is_ours = declaration.owner.text.is_empty();
            let value = if is_ours || is_plain(&declaration.value) {
                match ty {
                    Some(None) => None,
                    Some(ty) => {
                        let value = self.expr(&declaration.value, ty);
                        self.expect(value, ty)
                    }
                    None => self.expr(&declaration.value, None),
                }
            } else {
                self.needs_plain("a constant", declaration.value.span);
                None
            };
            let owner = (self.module, declaration.owner.text.as_str());
            let mut found = self.constants.get_mut(&owner).into_iter().flatten();
            let is_it = |one: &&mut Constant| std::ptr::eq(one.declaration, declaration);
            if let Some(found) = found.find(is_it) {
                found.value = value;
            }
        }
    }

    pub(super) fn needs_plain(&mut self, what: &str, span: Span) {
        self.diagnostics.push(
            Diagnostic::error(span, format!("{what} has to be a plain value"))
                .with_help("write a number, `true`, `false`, a string or a list of them"),
        );
    }

    /// A constant of a type or of one that it extends, with the type that declares it.
    fn constant_of(
        &self,
        owner: OwnerKey<'a>,
        name: &str,
    ) -> Option<(OwnerKey<'a>, &Constant<'a>)> {
        let mut current = Some(owner);
        while let Some(owner) = current {
            let mut found = self.constants.get(&owner).into_iter().flatten();
            if let Some(found) = found.find(|found| found.declaration.name.text == name) {
                return Some((owner, found));
            }
            current = self.base_key(owner);
        }
        None
    }

    /// How to reach a constant or function of a type, for a value that has no such member.
    pub(super) fn member_of_type(&self, ty: Type, name: &str) -> Option<Diagnostic> {
        let owner = self.owner_of(ty)?;
        let shown = self.show(ty);
        let here = Span::new(0, 0);
        if self.constant_of(owner, name).is_some() {
            let error = Diagnostic::error(here, format!("`{name}` is a constant of `{shown}`"));
            return Some(error.with_help(format!("write `{shown}.{name}`")));
        }
        let function = self.function_of(self.method_of(ty, name)?);
        (!function.takes_self()).then(|| {
            let message = format!("`{name}` is a function of `{shown}`, not of its values");
            Diagnostic::error(here, message).with_help(format!("call it as `{shown}.{name}(...)`"))
        })
    }

    /// The value of a constant of a module, as in `math.PI`. The outer `None` means that it has
    /// none of this name.
    pub(super) fn module_constant(
        &mut self,
        module: usize,
        name: &ast::Name,
    ) -> Option<Option<(ExprKind, Type)>> {
        let known = self.constants.get(&(module, ""))?;
        let text = name.text.as_str();
        let found = known
            .iter()
            .find(|found| found.declaration.name.text.eq_ignore_ascii_case(text))?;
        let right = &found.declaration.name.text;
        if right != text {
            let path = &self.modules[module].name;
            let short = path.rsplit('.').next().unwrap_or(path);
            let help = format!("write `{short}.{right}`");
            let message = format!("module `{path}` has no `{text}`");
            self.diagnostics
                .push(Diagnostic::error(name.span, message).with_help(help));
            return Some(None);
        }
        let value = found.value.clone();
        Some(value.map(|value| (value.kind, value.ty)))
    }

    // Functions of a type

    /// Checks `Counter.create("x")` or `Counter.MAX`. `ty` is the type before the dot, unless
    /// the types it takes are left out. The outer `None` means that there is no such member.
    pub(super) fn type_member(
        &mut self,
        owner: OwnerKey<'a>,
        ty: Option<Type>,
        name: &ast::Name,
        args: Option<&[ast::Arg]>,
        span: Span,
        wanted: Option<Type>,
    ) -> Option<Option<(ExprKind, Type)>> {
        let text = name.text.as_str();
        let shown = ty.map_or(owner.1.to_string(), |ty| self.show(ty));
        if let Some((declarer, found)) = self.constant_of(owner, text) {
            let (access, value) = (found.declaration.access, found.value.clone());
            if !self.can_use(access, declarer) {
                let hidden = hidden_as(access);
                let message = format!("constant `{text}` of `{shown}` is {hidden}");
                self.error(name.span, message);
            }
            if let Some(args) = args {
                let message = format!("`{text}` of `{shown}` is a constant, not a function");
                self.error(name.span, message);
                self.unused_arguments(args);
                return Some(None);
            }
            return Some(value.map(|value| (value.kind, value.ty)));
        }
        let item = match ty {
            Some(ty) => self.method_of(ty, text),
            None => self.method_by_name(owner, text),
        }?;
        let function = self.function_of(item);
        if function.takes_self() {
            let message = format!("`{text}` of `{shown}` is a method, which needs a value");
            self.diagnostics.push(
                Diagnostic::error(name.span, message)
                    .with_help(format!("call it on one, as in `value.{text}(...)`")),
            );
            self.unused_arguments(args.unwrap_or_default());
            return Some(None);
        }
        if !self.can_use_item(item) {
            let hidden = hidden_as(function.access);
            let message = format!("function `{text}` of `{shown}` is {hidden}");
            self.error(name.span, message);
            self.unused_arguments(args.unwrap_or_default());
            return Some(None);
        }
        let Some(args) = args else {
            let message = format!("`{text}` is a function of `{shown}`");
            self.diagnostics.push(
                Diagnostic::error(name.span, message)
                    .with_help(format!("call it, as in `{shown}.{text}(...)`")),
            );
            return Some(None);
        };
        if let (Some(ty), Item::Generic(generic)) = (ty, item) {
            let arguments = self.types_of(self.declaring(ty, item));
            if !arguments.is_empty() {
                return Some(self.call_generic(generic, text, Some(arguments), args, span, wanted));
            }
        }
        if ty.is_none() {
            // The message about types that nothing tells names both.
            let name = format!("{shown}.{text}");
            return Some(self.call_item(item, &name, args, span, wanted));
        }
        Some(self.call_item(item, text, args, span, wanted))
    }

    // `init`

    /// The `init` that makes objects of a class, which can be that of one it extends.
    pub(super) fn init_of(&self, id: StructId) -> Option<Item> {
        let is_class = self.structs[id.0].is_class;
        self.method_of(self.struct_type(id), INIT)
            .filter(|_| is_class)
    }

    /// Whether a type is abstract, which is then reported as it has no objects.
    pub(super) fn reject_abstract(&mut self, id: StructId, span: Span) -> bool {
        if !self.structs[id.0].is_abstract {
            return false;
        }
        let shown = self.show(Type::Class(id));
        self.diagnostics.push(
            Diagnostic::error(
                span,
                format!("`{shown}` is abstract, so it has no objects of its own"),
            )
            .with_help("create one of a class that extends it"),
        );
        true
    }

    /// The values that the fields of a new struct or object have if none is given, apart
    /// from those in `given`.
    pub(super) fn defaults(
        &mut self,
        id: StructId,
        given: &[bool],
        span: Span,
    ) -> Vec<(usize, hir::Expr)> {
        let mut values = Vec::new();
        for (index, is_given) in given.iter().enumerate() {
            let field = self.structs[id.0].fields[index];
            // One that is not plain was reported, and could need this same type.
            let Some(default) = field.default.filter(|value| !is_given && is_plain(value)) else {
                continue;
            };
            let errors = self.diagnostics.len();
            let module = std::mem::replace(&mut self.module, field.module);
            let mut default = default.clone();
            // Errors about it belong to this place.
            default.span = span;
            let value = self.expr(&default, field.ty);
            let value = self.expect(value, field.ty);
            self.module = module;
            if self.structs[id.0].template.is_none() {
                // They were reported where the field is.
                self.diagnostics.truncate(errors);
            }
            values.extend(value.map(|value| (index, value)));
        }
        values
    }

    /// Checks a call such as `Counter("x")` for a class with an `init`. `checked` has the
    /// values of the arguments if finding the types of the class has already checked them.
    pub(super) fn create(
        &mut self,
        id: StructId,
        item: Item,
        args: &[ast::Arg],
        mut checked: Option<Vec<Option<hir::Expr>>>,
        span: Span,
    ) -> Option<(ExprKind, Type)> {
        let ty = Type::Class(id);
        let shown = self.show(ty);
        let function = self.function_of(item);
        if !self.can_use_item(item) {
            let hidden = hidden_as(function.access);
            let message = format!("`{shown}` cannot be created here, as its `init` is {hidden}");
            self.diagnostics.push(
                Diagnostic::error(span, message)
                    .with_help("use a function of the class that creates it"),
            );
            self.unused_arguments(args);
            return None;
        }
        if let Some(name) = args.iter().find_map(|arg| arg.name.as_ref()) {
            let params = function.params.iter().skip(1);
            let params: Vec<_> = params.map(|param| param.name.text.as_str()).collect();
            let message = format!("`{shown}` has an `init`, whose values are given in order");
            self.diagnostics.push(
                Diagnostic::error(name.span, message)
                    .with_help(format!("write `{shown}({})`", params.join(", "))),
            );
            self.unused_arguments(args);
            return None;
        }
        if !self.fits_method(function, &shown, args, span) {
            return None;
        }
        let arguments = self.types_of(self.declaring(ty, item));
        if function.types.len() != arguments.len() {
            // Reported where it is declared.
            self.unused_arguments(args);
            return None;
        }
        let (module, _) = self.declarer(item);
        let mut values = Vec::new();
        let mut left_out = Vec::new();
        for (place, param) in function.params.iter().enumerate().skip(1) {
            let wanted = match item {
                Item::Function(id) => self.signatures[id.0].params[place],
                _ => param.ty.as_ref().and_then(|written| {
                    let names = function.types.iter().map(|name| name.text.as_str());
                    let known = arguments.iter().copied().map(Some);
                    self.type_in(module, names.zip(known).collect(), written)
                }),
            };
            let mut value = match (args.get(place - 1), &mut checked) {
                (Some(_), Some(checked)) => checked[place - 1].take(),
                (Some(arg), None) => self.expr(&arg.value, wanted),
                (None, _) => {
                    // Any other was reported, and could need this same call.
                    let default = param.default.as_ref();
                    let mut default = default
                        .filter(|value| super::items::is_literal(value))?
                        .clone();
                    default.span = span;
                    self.expr(&default, wanted)
                }
            };
            if param.ty.is_none() {
                value = self.storable(value);
                left_out.extend(value.as_ref().map(|value| value.ty));
            }
            values.push(value);
        }
        let values = values.into_iter().collect::<Option<Vec<_>>>()?;
        let init = match item {
            Item::Generic(generic) => self.version(generic, arguments, left_out, span)?,
            Item::Function(id) => id,
            _ => unreachable!("methods are functions"),
        };
        let given = vec![false; self.structs[id.0].fields.len()];
        let fields = self.defaults(id, &given, span);
        let object = self.object(id, ExprKind::Struct(fields), span);
        let local = self.hidden(ty);
        let expr = |kind, ty| hir::Expr { kind, ty, span };
        let params = self.signatures[init.0].params.clone();
        let own = expr(ExprKind::Local(local), ty);
        let values = std::iter::once(own).chain(values).zip(params);
        let values = values.map(|(value, ty)| self.expect(Some(value), ty));
        let values: Vec<_> = values.collect();
        let values = values.into_iter().collect::<Option<Vec<_>>>()?;
        let result = self.result_of(init, INIT, span)?;
        let statements = vec![
            Stmt::Store {
                local,
                path: Vec::new(),
                value: expr(object, ty),
            },
            Stmt::Finished(local, Some(self.made_by_defaults(id))),
            Stmt::Expr(expr(ExprKind::Call(init, values), result)),
            Stmt::Finished(local, None),
        ];
        let taken = Box::new(expr(ExprKind::Take(local), ty));
        Some((ExprKind::Do(statements, taken), ty))
    }

    /// How many classes, from the last one that a class extends, have all their values before
    /// any `init` runs, as they have none and every field has a default.
    fn made_by_defaults(&self, id: StructId) -> usize {
        let mut line = Vec::new();
        let mut current = self.structs[id.0].base;
        while let Some(class) = current {
            line.push(class);
            current = self.structs[class.0].base;
        }
        let is_made = |class: &StructId| {
            let mut fields = self.structs[class.0].fields.iter();
            self.init_of(*class).is_none() && fields.all(|field| field.can_be_left_out())
        };
        line.iter().rev().take_while(|class| is_made(class)).count()
    }

    /// Whether a method gets as many values as it takes. Reports it if not.
    pub(super) fn fits_method(
        &mut self,
        function: &ast::Function,
        name: &str,
        args: &[ast::Arg],
        span: Span,
    ) -> bool {
        // `self` is not one of the arguments that messages count.
        let params = &function.params[1..];
        let most = params.len();
        let needed = params
            .iter()
            .filter(|param| param.default.is_none())
            .count();
        if (needed..=most).contains(&args.len()) {
            return true;
        }
        self.unused_arguments(args);
        if needed == most {
            self.expect_args(name, most, args.len(), span);
        } else {
            let given = args.len();
            let verb = if given == 1 { "was" } else { "were" };
            let message =
                format!("`{name}` takes {needed} to {most} arguments, but {given} {verb} given");
            self.error(span, message);
        }
        false
    }

    /// After `super.init(...)`, notes how much of the object has its values.
    pub(super) fn after_super(&self, called: &ast::Expr, call: Stmt) -> Stmt {
        let is_super = match &called.kind {
            ast::ExprKind::Call { path, callee, .. } => {
                matches!(path.as_slice(), [name] if name.text == super::methods::SUPER)
                    && callee.text == INIT
            }
            _ => false,
        };
        let own = self.scope.get(SELF).and_then(|binding| binding.local);
        match own {
            Some((local, Type::Class(id))) if is_super => {
                // The object is of a class that extends it, so there is one more.
                let done = self.depth(id);
                Stmt::Block(vec![call, Stmt::Finished(local, Some(done))])
            }
            _ => call,
        }
    }

    /// Checks how each `init` is declared, and the default values of fields.
    pub(super) fn check_members(&mut self, module: &'a Module) {
        for function in &module.program.functions {
            let Some(owner) = &function.owner else {
                continue;
            };
            let name = &function.name;
            if function.is_abstract {
                self.check_abstract(function);
            }
            if name.text != INIT || !function.takes_self() {
                if name.text == INIT {
                    let message = "`init` takes `self` first, which is the new object";
                    self.error(name.span, message);
                }
                continue;
            }
            let item = self.names[self.module].items.get(owner.text.as_str());
            let (is_class, own_types) = match item {
                Some(Item::Struct(id)) => (self.structs[id.0].is_class, 0),
                Some(Item::Template(id)) => {
                    let declaration = self.templates[id.0].declaration;
                    (declaration.noun() == "class", declaration.types().len())
                }
                _ => (false, 0),
            };
            let gives = |ty: &ast::TypeRef| ty.name.text != "void";
            let message = if !is_class {
                self.diagnostics.push(
                    Diagnostic::error(name.span, "only a class can have an `init`")
                        .with_help("write a function without `self` that gives a new value"),
                );
                continue;
            } else if function.result.as_ref().is_some_and(gives) {
                "`init` cannot give a result, as the call gives the object"
            } else if function.is_unsafe {
                "`init` cannot be `unsafe`"
            } else if function.is_abstract {
                "`init` cannot be `abstract`"
            } else if function.types.len() != own_types {
                "`init` cannot take types of its own"
            } else {
                continue;
            };
            self.error(name.span, message);
        }
    }

    fn check_abstract(&mut self, function: &ast::Function) {
        let name = &function.name;
        if name.text == DROP {
            self.error(name.span, "`drop` cannot be `abstract`");
        }
        if !function.takes_self() {
            self.error(name.span, "an `abstract` method takes `self` first");
        }
        if function.access == Access::Private {
            let message = "an `abstract` method cannot be `private`";
            self.diagnostics.push(
                Diagnostic::error(name.span, message)
                    .with_help("the classes that write it have to see it, so use `protected`"),
            );
        }
        for param in function.params.iter().filter(|param| param.ty.is_none()) {
            let message = "the parameters of an `abstract` method need a type";
            self.diagnostics.push(
                Diagnostic::error(param.name.span, message)
                    .with_help(format!("write it, as in `{}: int`", param.name.text)),
            );
        }
    }

    /// Checks the defaults of the fields that the types of a module declare.
    pub(super) fn check_field_defaults(&mut self, module: &'a Module) {
        for declaration in &module.program.structs {
            let id = match self.names[self.module]
                .items
                .get(declaration.name.text.as_str())
            {
                Some(Item::Struct(id)) => Some(*id),
                _ => None,
            };
            for field in &declaration.fields {
                let Some(default) = &field.default else {
                    continue;
                };
                if !is_plain(default) {
                    self.needs_plain("a default", default.span);
                    continue;
                }
                let own = id.and_then(|id| {
                    let mut fields = self.structs[id.0].fields.iter();
                    fields.find(|own| std::ptr::eq(own.name, &field.name))
                });
                if let Some(ty) = own.and_then(|own| own.ty) {
                    let value = self.expr(default, Some(ty));
                    self.expect(value, Some(ty));
                }
            }
        }
    }

    /// Checks that each class has the methods that those it extends leave to it, and an
    /// `init` if it needs one.
    pub(super) fn check_extended(&mut self) {
        for (own, declaration) in self.classes() {
            let Some(base) = self.base_key(own) else {
                continue;
            };
            let (module, name) = (own.0, &declaration.name);
            for base in self.path_to(own, NOWHERE) {
                for field in &declaration.fields {
                    let text = &field.name.text;
                    if base.fields.iter().any(|other| other.name.text == *text) {
                        let message = format!("`{}` already has a field `{text}`", base.key.1);
                        self.report_once(module, Diagnostic::error(field.name.span, message));
                    }
                }
            }
            if !declaration.is_abstract {
                for (class, method) in self.unwritten(own) {
                    let (own, class) = (own.1, class.1);
                    let message =
                        format!("`{own}` has no method `{method}`, which `{class}` leaves to it");
                    let error = Diagnostic::error(name.span, message)
                        .with_help(format!("write it, or declare an `abstract class {own}`"));
                    self.reported.push((module, error));
                }
            }
            let has_own = self
                .methods
                .get(&own)
                .is_some_and(|methods| methods.contains_key(INIT));
            if !has_own && self.method_by_name(base, INIT).is_some() {
                let mut fields = declaration.fields.iter();
                let missing = fields.find(|field| field.default.is_none() && !field.ty.is_optional);
                if let Some(field) = missing {
                    let (own, base, field) = (own.1, base.1, &field.name.text);
                    let message = format!(
                        "`{own}` needs an `init`, as that of `{base}` gives `{field}` no value"
                    );
                    let error = Diagnostic::error(name.span, message)
                        .with_help(format!("write one, or a default for `{field}`"));
                    self.reported.push((module, error));
                }
            }
        }
    }

    /// The abstract methods that a class does not write, with the class that has each.
    fn unwritten(&self, own: OwnerKey<'a>) -> Vec<(OwnerKey<'a>, &'a str)> {
        let mut found = Vec::new();
        let mut current = self.base_key(own);
        while let Some(class) = current {
            for (name, item) in self.methods.get(&class).into_iter().flatten() {
                let written = self.method_by_name(own, name);
                let is_left = written.is_some_and(|own| self.function_of(own).is_abstract);
                if self.function_of(*item).is_abstract && is_left {
                    found.push((class, *name));
                }
            }
            current = self.base_key(class);
        }
        found.sort_unstable_by_key(|(_, name)| *name);
        found.dedup_by_key(|(_, name)| *name);
        found
    }

    /// Checks that each `init` gives all fields a value before anything can read them.
    pub(super) fn check_inits(&mut self, functions: &[Function]) {
        let mut reported = BTreeSet::new();
        for (index, function) in functions.iter().enumerate() {
            let body = self.bodies[index];
            if body.function.name.text != INIT || !body.function.takes_self() {
                continue;
            }
            let Some(Type::Class(id)) = self.signatures[index].params[0] else {
                continue;
            };
            let base = self.structs[id.0].base;
            let has_base_init = base.is_some_and(|base| self.init_of(base).is_some());
            let fields = &self.structs[id.0].fields;
            let inherited = base.map_or(0, |base| self.structs[base.0].fields.len());
            let is_left_out = |field: &super::items::Field| field.can_be_left_out();
            let making = Making {
                missing: (0..fields.len())
                    .filter(|index| !is_left_out(&fields[*index]))
                    .collect(),
                inherited,
                calls_super: has_base_init,
                uses_whole: &|id: FunctionId| {
                    let is_init = self.bodies[id.0].function.name.text == INIT;
                    is_init.then(|| uses_whole_object(functions, id))
                },
            };
            let shown = self.show(Type::Class(id));
            let mut errors = Vec::new();
            for (gap, span) in gaps_in_init(&function.body, &making) {
                let base = base.map(|base| self.show(Type::Class(base)));
                let base = base.unwrap_or_default();
                let place = span.unwrap_or(body.function.name.span);
                let error = match gap {
                    Gap::Super if span.is_none() => Diagnostic::error(
                        place,
                        format!("this has to call `super.init(...)`, as `{base}` has an `init`"),
                    ),
                    Gap::Super => {
                        let message = "`self` is used before `super.init(...)` made its part";
                        Diagnostic::error(place, message)
                            .with_help("call `super.init(...)` before this")
                    }
                    Gap::BeforeSuper(field) => {
                        let name = &fields[field].name.text;
                        let message = format!(
                            "the `init` of `{base}` uses the whole object, but `{name}` has no value yet"
                        );
                        Diagnostic::error(place, message).with_help(format!(
                            "write `self.{name} = ...` before `super.init(...)`"
                        ))
                    }
                    Gap::Field(field) => {
                        let name = &fields[field].name.text;
                        let message = if span.is_none() {
                            format!("`init` can end without a value for `{name}` of `{shown}`")
                        } else {
                            format!("`{name}` of `{shown}` may not have a value yet")
                        };
                        let help = if span.is_none() {
                            format!("write `self.{name} = ...` on every way through it")
                        } else {
                            format!("write `self.{name} = ...` before this")
                        };
                        Diagnostic::error(place, message).with_help(help)
                    }
                };
                errors.push(error);
            }
            for error in errors {
                // Each version of an `init` would repeat it.
                if reported.insert((body.module, error.span.start, error.message.clone())) {
                    self.reported.push((body.module, error));
                }
            }
        }
    }
}

/// Whether a value needs nothing to run, so that it can be written outside functions.
pub(super) fn is_plain(value: &ast::Expr) -> bool {
    match &value.kind {
        ast::ExprKind::List(elements) | ast::ExprKind::Tuple(elements) => {
            elements.iter().all(is_plain)
        }
        ast::ExprKind::Map { keys, values } => keys.iter().chain(values).all(is_plain),
        _ => super::items::is_literal(value),
    }
}
