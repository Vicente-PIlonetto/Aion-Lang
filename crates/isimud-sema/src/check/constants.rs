//! Constants, whose values are found before any function is checked. See ADR 0053.

use super::objects::OwnerKey;
use super::run::{Stop, Value};
use super::{Checker, Module};
use crate::hir::{self, ExprKind, FunctionId, Type};
use isimud_ast::{self as ast, Access};
use isimud_diagnostics::{Diagnostic, Span};
use std::collections::BTreeSet;
use std::rc::Rc;

pub(super) struct Constant<'a> {
    pub declaration: &'a ast::Constant,
    /// `None` if it is not known yet, or wrong and already reported.
    pub value: Option<(Value, Type)>,
    /// Whether it is known, or never will be.
    pub is_done: bool,
}

/// What a function is to one that runs while compiling.
pub(super) enum Known {
    Function(Rc<hir::Function>),
    /// It uses a constant whose value is not known yet.
    Waits,
    /// It has errors, which are reported when all functions are checked.
    Failed,
    /// It takes types, and with these it does something that needs the program to run.
    Cannot(usize, Diagnostic),
}

/// A constant whose value is still to be found, with its module.
type Waiting<'a> = (usize, &'a ast::Constant);

impl<'a> Checker<'a> {
    pub(super) fn declare_constants(&mut self, module: &'a Module) {
        for declaration in &module.program.constants {
            let owner = (self.module, declaration.owner.text.as_str());
            let name = declaration.name.text.as_str();
            let is_alone = owner.1.is_empty();
            if is_alone && self.basic_type(name).is_some() {
                self.type_name_reused(&declaration.name);
                continue;
            }
            let is_method = self
                .methods
                .get(&owner)
                .is_some_and(|found| found.contains_key(name));
            let is_item = is_alone && self.item_named(name).is_some();
            let known = self.constants.entry(owner).or_default();
            let is_known = known
                .iter()
                .any(|other| other.declaration.name.text == name);
            if is_item || is_alone && is_known {
                self.error(
                    declaration.name.span,
                    format!("`{name}` is already defined"),
                );
                continue;
            }
            if is_method || is_known {
                let message = format!("`{}` already has a `{name}`", owner.1);
                self.error(declaration.name.span, message);
                continue;
            }
            known.push(Constant {
                declaration,
                value: None,
                is_done: false,
            });
        }
    }

    /// Finds the values of all constants, in an order in which none needs a later one.
    pub(super) fn find_constants(&mut self) {
        let mut waiting: Vec<Waiting> = Vec::new();
        for (index, module) in self.modules.iter().enumerate() {
            let constants = module.program.constants.iter();
            waiting.extend(constants.map(|declaration| (index, declaration)));
        }
        while !waiting.is_empty() {
            let count = waiting.len();
            waiting.retain(|(module, declaration)| !self.find_constant(*module, declaration));
            if waiting.len() == count {
                for (module, declaration) in std::mem::take(&mut waiting) {
                    let name = &declaration.name;
                    let message = format!("the value of `{}` depends on itself", name.text);
                    self.reported
                        .push((module, Diagnostic::error(name.span, message)));
                    self.settle_constant(module, declaration, None);
                }
            }
        }
        self.owner = None;
    }

    fn settle_constant(
        &mut self,
        module: usize,
        declaration: &'a ast::Constant,
        value: Option<(Value, Type)>,
    ) {
        let owner = (module, declaration.owner.text.as_str());
        let mut found = self.constants.get_mut(&owner).into_iter().flatten();
        let is_it = |one: &&mut Constant| std::ptr::eq(one.declaration, declaration);
        if let Some(found) = found.find(is_it) {
            found.value = value;
            found.is_done = true;
        }
    }

    /// Finds the value of a constant. Returns false if it needs one that is not known yet.
    fn find_constant(&mut self, module: usize, declaration: &'a ast::Constant) -> bool {
        let value = loop {
            self.enter_constant(module, declaration);
            let ty = declaration.ty.as_ref().map(|ty| self.value_type(ty));
            let value = match ty {
                Some(None) => None,
                Some(ty) => {
                    let value = self.expr(&declaration.value, ty);
                    self.expect(value, ty)
                }
                None => {
                    let value = self.expr(&declaration.value, None);
                    self.storable(value)
                }
            };
            if self.misses_constant {
                self.diagnostics.clear();
                return false;
            }
            // Functions that leave out the type of their result tell it once they are checked.
            let needed = std::mem::take(&mut self.waits_for);
            let is_pending = |checker: &Self, id: &FunctionId| checker.signatures[id.0].is_pending;
            let pending: Vec<_> = needed
                .into_iter()
                .filter(|id| is_pending(self, id))
                .collect();
            if pending.is_empty() {
                break value;
            }
            for id in &pending {
                if let Known::Waits = self.known_function(*id) {
                    self.diagnostics.clear();
                    return false;
                }
            }
            if pending.iter().any(|id| is_pending(self, id)) {
                self.note_unknown(module, declaration);
                break None;
            }
        };
        let errors = std::mem::take(&mut self.diagnostics);
        let is_valid = errors.is_empty();
        self.reported
            .extend(errors.into_iter().map(|error| (module, error)));
        let found = value.filter(|_| is_valid).and_then(|value| {
            let locals = self.locals.clone();
            if let Err(error) = self.check_can_run(&[], Some(&value), &locals) {
                self.reported.push((module, error));
                return None;
            }
            self.steps = 0;
            Some((self.run_alone(module, &value, locals.len()), value.ty))
        });
        let found = match found {
            Some((Ok(value), ty)) => self.check_constant_type(module, declaration, value, ty),
            Some((Err(Stop::Waits), _)) => return false,
            Some((Err(Stop::Failed), _)) => {
                self.note_unknown(module, declaration);
                None
            }
            Some((
                Err(Stop::Error {
                    module: at,
                    span,
                    message,
                }),
                _,
            )) => {
                // The place in the library where something went wrong says little.
                let is_ours = self.modules[at].name.starts_with("std.") && at != module;
                let (at, span) = if is_ours {
                    (module, declaration.value.span)
                } else {
                    (at, span)
                };
                let name = &declaration.name.text;
                let help = format!("this runs while compiling, to find the value of `{name}`");
                self.reported
                    .push((at, Diagnostic::error(span, message).with_help(help)));
                None
            }
            None => None,
        };
        self.settle_constant(module, declaration, found);
        true
    }

    /// Forgets the function that was checked last.
    fn enter_constant(&mut self, module: usize, declaration: &'a ast::Constant) {
        self.module = module;
        let owner = declaration.owner.text.as_str();
        self.owner = (!owner.is_empty()).then_some((module, owner));
        self.scope.clear();
        self.outside.clear();
        self.known.clear();
        self.declared.clear();
        self.untyped.clear();
        self.locals.clear();
        self.errors.clear();
        self.empty_lists.forget();
        self.type_arguments.clear();
        self.waits_for.clear();
        self.function = "";
        self.current = None;
        self.is_script = false;
        self.in_unsafe = false;
        self.misses_constant = false;
    }

    /// Keeps the place of a constant without a value, in case nothing else is wrong.
    fn note_unknown(&mut self, module: usize, declaration: &ast::Constant) {
        let name = &declaration.name;
        let message = format!("the value of `{}` cannot be found", name.text);
        self.unknown_constants
            .push((module, Diagnostic::error(name.span, message)));
    }

    fn check_constant_type(
        &mut self,
        module: usize,
        declaration: &ast::Constant,
        value: Value,
        ty: Type,
    ) -> Option<(Value, Type)> {
        const MAX_VALUES: usize = 1 << 16;
        let is_too_large = value.count(MAX_VALUES) > MAX_VALUES;
        if !is_too_large {
            return Some((value, ty));
        }
        let message = format!("a constant has at most {MAX_VALUES} values in it");
        self.reported
            .push((module, Diagnostic::error(declaration.value.span, message)));
        None
    }

    /// The checked body of a function that runs while compiling.
    pub(super) fn known_function(&mut self, id: FunctionId) -> Known {
        if let Some(found) = self.known_functions.get(&id) {
            return Known::Function(found.clone());
        }
        if self.open_functions.contains(&id) {
            return Known::Failed;
        }
        self.open_functions.push(id);
        let module = self.module;
        let owner = self.owner;
        let diagnostics = std::mem::take(&mut self.diagnostics);
        let found = self.check_known(id);
        self.diagnostics = diagnostics;
        self.module = module;
        self.owner = owner;
        self.open_functions.pop();
        if let Known::Function(found) = &found {
            self.known_functions.insert(id, found.clone());
        }
        found
    }

    fn check_known(&mut self, id: FunctionId) -> Known {
        loop {
            self.waits_for.clear();
            self.misses_constant = false;
            self.leaves_out = false;
            let function = self.check_function(id);
            let is_whole = !self.leaves_out;
            let errors = std::mem::take(&mut self.diagnostics);
            if self.misses_constant {
                return Known::Waits;
            }
            let needed = std::mem::take(&mut self.waits_for);
            let mut has_found = false;
            for other in needed {
                if other == id || !self.signatures[other.0].is_pending {
                    has_found |= !self.signatures[other.0].is_pending;
                    continue;
                }
                if let Known::Waits = self.known_function(other) {
                    return Known::Waits;
                }
                if self.signatures[other.0].is_pending {
                    return Known::Failed;
                }
                has_found = true;
            }
            if has_found {
                continue;
            }
            let is_valid = errors.is_empty() && is_whole && !self.signatures[id.0].is_pending;
            let can_run = self.check_can_run(&function.body, None, &function.locals);
            let body = self.bodies[id.0];
            if let (Err(error), Some(_), true) = (&can_run, body.version, is_valid) {
                return Known::Cannot(body.module, error.clone());
            }
            return if is_valid && can_run.is_ok() {
                Known::Function(Rc::new(function))
            } else {
                Known::Failed
            };
        }
    }

    /// Checks that functions with `const` only do what can run while compiling.
    pub(super) fn check_const_functions(&mut self, functions: &[hir::Function]) {
        for (index, function) in functions.iter().enumerate() {
            let body = self.bodies[index];
            // Those that take types may still run with others.
            if !body.function.is_const || body.version.is_some() {
                continue;
            }
            self.module = body.module;
            if let Err(error) = self.check_can_run(&function.body, None, &function.locals) {
                self.reported.push((body.module, error));
            }
        }
    }

    /// Those of the functions with `const` that nothing in the program calls.
    pub(super) fn left_out(
        &self,
        functions: &[hir::Function],
        structs: &[hir::Struct],
    ) -> BTreeSet<FunctionId> {
        let mut left_out = BTreeSet::new();
        let mut stack = Vec::new();
        for index in 0..functions.len() {
            if self.bodies[index].function.is_const {
                left_out.insert(FunctionId(index));
            } else {
                stack.push(FunctionId(index));
            }
        }
        for found in structs.iter().flat_map(|found| &found.drops) {
            if left_out.remove(&found.function) {
                stack.push(found.function);
            }
        }
        while let Some(FunctionId(index)) = stack.pop() {
            let mut visit = |expr: &hir::Expr| {
                if let ExprKind::Call(id, _)
                | ExprKind::Async(id, _)
                | ExprKind::FunctionAddress(id) = &expr.kind
                {
                    if left_out.remove(id) {
                        stack.push(*id);
                    }
                }
            };
            for statement in &functions[index].body {
                statement.visit(&mut visit);
            }
        }
        left_out
    }

    // Uses

    /// The module that declares the constant which a name stands for in the current file.
    pub(super) fn constant_named(&self, name: &str) -> Option<usize> {
        let mut own = self.constants.get(&(self.module, "")).into_iter().flatten();
        if own.any(|found| found.declaration.name.text == name) {
            return Some(self.module);
        }
        let imported = &self.names[self.module].imported_constants;
        imported.get(name).copied()
    }

    /// Reads a constant by its name alone. The outer `None` means that there is none.
    pub(super) fn read_constant(&mut self, name: &str, span: Span) -> Option<Option<hir::Expr>> {
        let module = self.constant_named(name)?;
        self.means_constant((module, ""), name, span);
        Some(self.constant_value((module, ""), name, span))
    }

    pub(super) fn constant_value(
        &mut self,
        owner: OwnerKey<'a>,
        name: &str,
        span: Span,
    ) -> Option<hir::Expr> {
        let mut known = self.constants.get(&owner)?.iter();
        let found = known.find(|found| found.declaration.name.text == name)?;
        self.misses_constant |= !found.is_done;
        let (value, ty) = found.value.as_ref()?;
        Some(self.literal(value, *ty, span))
    }

    /// A constant of a type or of one that it extends, with the type that declares it.
    pub(super) fn constant_of(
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

    /// The value of a constant of another module, as in `math.PI`. The outer `None` means that
    /// it has none of this name.
    pub(super) fn module_constant(
        &mut self,
        module: usize,
        name: &ast::Name,
    ) -> Option<Option<(ExprKind, Type)>> {
        let text = name.text.as_str();
        let known = self.constants.get(&(module, ""))?.iter();
        let is_library = self.modules[module].name.starts_with("std.");
        let mut similar = known.filter(|found| {
            let other = found.declaration.name.text.as_str();
            other == text || is_library && other.eq_ignore_ascii_case(text)
        });
        let right = similar.next()?.declaration.name.text.as_str();
        if right != text {
            let path = &self.modules[module].name;
            let short = path.rsplit('.').next().unwrap_or(path);
            let help = format!("write `{short}.{right}`");
            let message = format!("module `{path}` has no `{text}`");
            self.diagnostics
                .push(Diagnostic::error(name.span, message).with_help(help));
            return Some(None);
        }
        if !self.can_import_constant(module, name) {
            return Some(None);
        }
        self.means_constant((module, ""), text, name.span);
        let value = self.constant_value((module, ""), text, name.span);
        Some(value.map(|value| (value.kind, value.ty)))
    }

    /// Whether a module has a constant that the current one can use. Reports it if it is hidden.
    pub(super) fn can_import_constant(&mut self, module: usize, name: &ast::Name) -> bool {
        let text = &name.text;
        let mut known = self.constants.get(&(module, "")).into_iter().flatten();
        let Some(found) = known.find(|found| found.declaration.name.text == *text) else {
            return false;
        };
        if found.declaration.access == Access::Public || module == self.module {
            return true;
        }
        let path = &self.modules[module].name;
        let message = format!("`{text}` of module `{path}` is not public");
        let help = format!("declare it as `public const {text}`");
        self.diagnostics
            .push(Diagnostic::error(name.span, message).with_help(help));
        false
    }

    /// How many elements an array has.
    pub(super) fn length_of(&mut self, length: &ast::Length) -> Option<u64> {
        let name = match length {
            ast::Length::Number(number) => return Some(*number),
            ast::Length::Constant(name) => name,
        };
        let text = name.text.as_str();
        let Some(module) = self.constant_named(text) else {
            self.diagnostics.push(
                Diagnostic::error(name.span, format!("`{text}` is not a constant")).with_help(
                    format!("an array has a fixed length: a number, or `const {text}: i32 = 8` outside functions"),
                ),
            );
            return None;
        };
        self.means_constant((module, ""), text, name.span);
        let found = match self.known_number(module, text, 0) {
            Ok(found) => found?,
            Err(()) => {
                let message = format!("the value of `{text}` is found too late for this");
                self.diagnostics
                    .push(Diagnostic::error(name.span, message).with_help(
                        "outside functions, a length can use numbers and other constants, but call no function",
                    ));
                return None;
            }
        };
        let limit = ast::MAX_ARRAY;
        let length = u64::try_from(found).ok();
        let length = length.filter(|length| (1..=limit).contains(length));
        if length.is_none() {
            let message =
                format!("an array has from 1 to {limit} elements, but `{text}` is {found}");
            self.error(name.span, message);
        }
        length
    }

    /// The value of a constant that is a whole number, also before the values of all are
    /// found. `None` if it is wrong and reported, and an error if finding it needs more.
    fn known_number(&self, module: usize, name: &str, depth: usize) -> Result<Option<i128>, ()> {
        let mut known = self.constants.get(&(module, "")).into_iter().flatten();
        let found = known
            .find(|found| found.declaration.name.text == name)
            .ok_or(())?;
        match &found.value {
            Some((Value::Int(value), _)) => return Ok(Some(*value)),
            Some(_) => return Err(()),
            None if found.is_done => return Ok(None),
            None => {}
        }
        if depth > 32 {
            return Err(());
        }
        self.number_in(module, &found.declaration.value, depth + 1)
    }

    fn number_in(
        &self,
        module: usize,
        value: &ast::Expr,
        depth: usize,
    ) -> Result<Option<i128>, ()> {
        match &value.kind {
            ast::ExprKind::Int(value) => i128::try_from(*value).map(Some).map_err(|_| ()),
            ast::ExprKind::Name(name) => self.known_number(module, name, depth),
            ast::ExprKind::Binary { op, lhs, rhs } => {
                let lhs = self.number_in(module, lhs, depth)?;
                let rhs = self.number_in(module, rhs, depth)?;
                let Some((lhs, rhs)) = lhs.zip(rhs) else {
                    return Ok(None);
                };
                let found = match op {
                    ast::BinaryOp::Add => lhs.checked_add(rhs),
                    ast::BinaryOp::Sub => lhs.checked_sub(rhs),
                    ast::BinaryOp::Mul => lhs.checked_mul(rhs),
                    _ => None,
                };
                found.map(Some).ok_or(())
            }
            _ => Err(()),
        }
    }
}
