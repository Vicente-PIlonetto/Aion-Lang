//! Variables outside the functions of medium- and high-level files. They get their values
//! while the program runs, so nothing may use one before. In a high-level file, a function
//! that assigns to a name has a variable of its own, unless it says `global name`.

use std::collections::{BTreeSet, HashSet};

use super::results::Body;
use super::{Binding, Checker, LocalKind, MAIN, Shared};
use crate::hir::{self, Expr, ExprKind, FunctionId, Local, LocalId, Step, Stmt, Type};
use isimud_ast as ast;
use isimud_diagnostics::{Diagnostic, Span};

impl<'a> Checker<'a> {
    /// Whether a function only gives the variables of a file their first values.
    pub(super) fn starts_file(&self, function: &ast::Function) -> bool {
        let only_assigns = |statement: &ast::Stmt| match statement {
            ast::Stmt::Let { .. } | ast::Stmt::Together(_) | ast::Stmt::Unpack { .. } => true,
            ast::Stmt::Assign { target, op, .. } => target.steps.is_empty() && op.is_none(),
            _ => false,
        };
        function.is_script
            && (function.name.text != MAIN
                || self.module != 0 && function.body.statements.iter().all(only_assigns))
    }

    pub(super) fn declare_shared(&mut self, module: &'a super::Module) {
        let scripts = module.program.functions.iter().filter(|f| f.is_script);
        for statement in scripts.flat_map(|script| &script.body.statements) {
            let all = match statement {
                ast::Stmt::Together(all) | ast::Stmt::Unpack { parts: all, .. } => all.as_slice(),
                _ => std::slice::from_ref(statement),
            };
            for statement in all {
                let (name, is_mutable) = match statement {
                    ast::Stmt::Let { name, mutable, .. } => (name, *mutable),
                    ast::Stmt::Assign {
                        target, op: None, ..
                    } if target.steps.is_empty() => (&target.variable, true),
                    _ => continue,
                };
                if self.shared_named(&name.text).is_none() {
                    self.shared.push(Shared {
                        module: self.module,
                        name,
                        is_mutable,
                        ty: None,
                    });
                }
            }
        }
    }

    /// Files get their values after those they import.
    pub(super) fn order_starts(&mut self) {
        let mut order = Vec::new();
        let mut seen = HashSet::new();
        // Each with whether those it imports are done.
        let mut waiting = vec![(0, false)];
        while let Some((module, is_ready)) = waiting.pop() {
            if is_ready {
                order.push(module);
            } else if seen.insert(module) {
                waiting.push((module, true));
                let imports = self.modules[module].imports.iter().rev();
                waiting.extend(imports.map(|import| (*import, false)));
            }
        }
        let place = |id: &FunctionId| {
            let module = self.bodies[id.0].module;
            order.iter().position(|other| *other == module)
        };
        let mut starts = std::mem::take(&mut self.starts);
        starts.sort_by_key(place);
        self.starts = starts;
    }

    /// The one with this name in the current file.
    fn shared_named(&self, name: &str) -> Option<usize> {
        let mut shared = self.shared.iter();
        shared.position(|shared| shared.module == self.module && shared.name.text == name)
    }

    /// How many variables come before them in the checked program.
    fn before_shared(&self) -> usize {
        let modules = self.modules.iter();
        modules.map(|module| module.program.variables.len()).sum()
    }

    /// Whether a function gives a type to variables that have none yet.
    pub(super) fn lacks_shared(&self, body: Body<'a>) -> bool {
        body.function.is_script
            && self
                .shared
                .iter()
                .any(|shared| shared.module == body.module && shared.ty.is_none())
    }

    pub(super) fn count_shared(&self) -> usize {
        let typed = self.shared.iter().filter(|shared| shared.ty.is_some());
        typed.count()
    }

    /// Reports the variables whose type depends on itself.
    pub(super) fn untyped_shared(&self) -> Option<((usize, usize), Vec<Diagnostic>)> {
        let shared = self.shared.iter().find(|shared| shared.ty.is_none())?;
        let name = &shared.name.text;
        let message = format!("the type of `{name}` depends on itself");
        let error = Diagnostic::error(shared.name.span, message)
            .with_help(format!("write it, as in `{name}: int = ...`"));
        Some(((shared.module, usize::MAX), vec![error]))
    }

    /// Lets the function being checked use the variables of its file.
    pub(super) fn add_shared(&mut self, function: &'a ast::Function) {
        if function.is_script {
            return;
        }
        let mut own = Names::default();
        if self.is_high() {
            own.block(&function.body);
        }
        let before = self.before_shared();
        for index in 0..self.shared.len() {
            let shared = &self.shared[index];
            let defined = Some(shared.name.span);
            let name = shared.name.text.as_str();
            let is_own = own.assigned.contains(name) && !own.global.contains(name);
            if shared.module != self.module || self.scope.contains_key(name) || is_own {
                continue;
            }
            self.misses_shared |= shared.ty.is_none() && !self.ignores_shared;
            let kind = if shared.is_mutable {
                LocalKind::Var
            } else {
                LocalKind::Let
            };
            let local = shared.ty.map(|ty| {
                self.locals.push(Local {
                    name: name.to_string(),
                    ty,
                    global: Some(before + index),
                });
                (LocalId(self.locals.len() - 1), ty)
            });
            let binding = Binding {
                kind,
                local,
                defined,
            };
            self.scope.insert(name, binding);
            self.outside.insert(name, binding);
        }
    }

    /// Whether the current function has a variable of its own with this name in scope.
    pub(super) fn is_declared(&self, name: &str) -> bool {
        match (self.scope.get(name), self.outside.get(name)) {
            (Some(own), Some(outside)) => own.local != outside.local,
            (own, _) => own.is_some(),
        }
    }

    /// Ends the scope of a variable of the current function. Returns whether it was in scope.
    pub(super) fn leave(&mut self, name: &'a str) -> bool {
        let is_known = self.scope.remove(name).is_some();
        if let Some(outside) = self.outside.get(name) {
            self.scope.insert(name, *outside);
        }
        is_known
    }

    /// If this is a variable outside functions that now gets its type, returns its index in
    /// the checked program.
    pub(super) fn gives_shared(&mut self, name: &str, kind: LocalKind, ty: Type) -> Option<usize> {
        if !self.is_script || !matches!(kind, LocalKind::Var | LocalKind::Let) {
            return None;
        }
        let index = self.shared_named(name)?;
        self.shared[index].ty = Some(ty);
        Some(self.before_shared() + index)
    }

    pub(super) fn help_with_shared(&self, name: &str) -> Option<String> {
        if self.is_script {
            return None;
        }
        if self.shared_named(name).is_some() {
            return Some(format!(
                "the function gives `{name}` a value, which makes it a variable of its own; to \
                 use the one outside, write `global {name}` first"
            ));
        }
        let functions = &self.modules[self.module].program.functions;
        let mut inside = Names::default();
        for script in functions.iter().filter(|function| function.is_script) {
            inside.block(&script.body);
        }
        inside.assigned.contains(name).then(|| {
            format!(
                "functions only see `{name}` if it gets its first value outside of blocks \
                 such as `if` and `for`"
            )
        })
    }

    /// Checks `global a, b`.
    pub(super) fn global_statement(&mut self, names: &[ast::Name]) {
        for name in names {
            let text = &name.text;
            if self.is_script {
                let error = Diagnostic::error(name.span, "`global` is only for functions");
                let help = format!("`{text}` already is a variable outside them");
                self.diagnostics.push(error.with_help(help));
            } else if self.shared_named(text).is_none() {
                let message = format!("there is no variable `{text}` outside functions");
                self.diagnostics.push(
                    Diagnostic::error(name.span, message)
                        .with_help(format!("give it a value there, as in `{text} = 0`")),
                );
            } else if !self.outside.contains_key(text.as_str()) {
                let message = format!("`{text}` is also a parameter of this function");
                self.error(name.span, message);
            }
        }
    }

    /// Checks that nothing uses a variable before it has a value, and keeps those that no
    /// function shares inside the function that gives them one.
    pub(super) fn finish_shared(
        &mut self,
        mut globals: Vec<hir::Global>,
        functions: &mut [hir::Function],
    ) -> Vec<hir::Global> {
        if !self.reported.is_empty() || self.shared.is_empty() {
            return globals;
        }
        let before = globals.len();
        let uses: Vec<Uses> = functions.iter().map(Uses::of).collect();
        let reached: Vec<BTreeSet<usize>> = reached(&uses);
        self.check_shared_in_drops(before, &reached);

        let is_script = |id: usize| self.bodies[id].function.is_script;
        let mut scripts = self.starts.clone();
        let main = (0..functions.len())
            .find(|id| self.bodies[*id].module == 0 && self.bodies[*id].function.is_script);
        scripts.extend(main.map(FunctionId).filter(|id| !scripts.contains(id)));
        let mut given = BTreeSet::new();
        for FunctionId(id) in scripts {
            let function = &functions[id];
            let mut steps = Vec::new();
            for statement in &function.body {
                visit(statement, 0, &mut |step| steps.push(step));
            }
            for step in steps {
                match step {
                    Found::Calls(callee, span) => {
                        // Those before are of files at other levels, and always have a value.
                        let mut missing = reached[callee]
                            .iter()
                            .filter(|g| **g >= before && !given.contains(*g));
                        let Some(global) = missing.next() else {
                            continue;
                        };
                        let name = &self.shared[global - before].name.text;
                        let callee = &functions[callee].name;
                        let message =
                            format!("`{callee}` uses `{name}`, which has no value here yet");
                        let help = format!("give `{name}` its first value before this line");
                        let error = Diagnostic::error(span, message).with_help(help);
                        self.reported.push((function.module, error));
                    }
                    Found::Gives(local, 0) => given.extend(function.locals[local.0].global),
                    Found::Gives(..) | Found::Uses(_) | Found::Changes(_) => {}
                }
            }
        }

        let used: BTreeSet<usize> = (0..functions.len())
            .filter(|id| !is_script(*id))
            .flat_map(|id| uses[id].globals.iter().copied())
            .collect();
        let mut indexes = vec![None; before + self.shared.len()];
        for (index, shared) in self.shared.iter().enumerate() {
            let Some(ty) = shared.ty.filter(|_| used.contains(&(before + index))) else {
                continue;
            };
            indexes[before + index] = Some(globals.len());
            globals.push(hir::Global {
                module: shared.module,
                name: shared.name.text.clone(),
                is_mutable: true,
                ty,
                value: None,
            });
        }
        for local in functions.iter_mut().flat_map(|f| &mut f.locals) {
            local.global = match local.global {
                Some(index) if index >= before => indexes[index],
                other => other,
            };
        }
        globals
    }

    /// The last objects go when the program ends, and the variables outside functions too.
    fn check_shared_in_drops(&mut self, before: usize, reached: &[BTreeSet<usize>]) {
        let drops = self.structs.iter().flat_map(|found| &found.drops);
        let drops: BTreeSet<usize> = drops.map(|drop| drop.function.0).collect();
        for id in drops {
            let mut globals = reached[id]
                .iter()
                .map(|global| &self.shared[global - before]);
            let is_object = |shared: &&Shared| shared.ty.is_some_and(|ty| self.has_objects(ty));
            if let Some(shared) = globals.find(is_object) {
                let name = &shared.name.text;
                let message = format!("`drop` uses `{name}`, which may be gone by then");
                let help = "it can only use numbers, and what else needs no memory of its own, \
                            outside functions";
                let body = self.bodies[id];
                let error = Diagnostic::error(body.function.name.span, message).with_help(help);
                self.reported.push((body.module, error));
            }
        }
    }

    /// Whether values of a type hold memory that is released after their last use.
    pub(super) fn has_objects(&self, ty: Type) -> bool {
        match ty {
            Type::String
            | Type::List(_)
            | Type::Map(_)
            | Type::Error
            | Type::Any
            | Type::Interface(_)
            | Type::Closure(_)
            | Type::Class(_)
            | Type::Optional(_)
            | Type::Sync(_) => true,
            Type::Struct(id) => {
                let mut fields = self.structs[id.0].fields.iter();
                fields.any(|field| field.ty.is_some_and(|ty| self.has_objects(ty)))
            }
            _ => false,
        }
    }
}

/// The names that a function gives values to.
#[derive(Default)]
struct Names<'a> {
    assigned: HashSet<&'a str>,
    global: HashSet<&'a str>,
}

impl<'a> Names<'a> {
    fn block(&mut self, block: &'a ast::Block) {
        for statement in &block.statements {
            self.statement(statement);
        }
    }

    fn statement(&mut self, statement: &'a ast::Stmt) {
        match statement {
            ast::Stmt::Let { name, .. } | ast::Stmt::Declare { name, .. } => {
                self.assigned.insert(&name.text);
            }
            ast::Stmt::Assign { target, .. } => {
                if target.steps.is_empty() {
                    self.assigned.insert(&target.variable.text);
                }
            }
            ast::Stmt::Together(all) | ast::Stmt::Unpack { parts: all, .. } => {
                all.iter().for_each(|one| self.statement(one))
            }
            ast::Stmt::Global(names) => {
                self.global
                    .extend(names.iter().map(|name| name.text.as_str()));
            }
            ast::Stmt::ForSteps {
                first, step, body, ..
            } => {
                first.iter().chain(step).for_each(|one| self.statement(one));
                self.block(body);
            }
            ast::Stmt::If {
                branches,
                otherwise,
            } => {
                for branch in branches {
                    self.block(&branch.body);
                }
                otherwise.iter().for_each(|block| self.block(block));
            }
            ast::Stmt::While { body, .. }
            | ast::Stmt::Loop { body }
            | ast::Stmt::DoWhile { body, .. }
            | ast::Stmt::Unsafe(body)
            | ast::Stmt::Defer(body) => self.block(body),
            ast::Stmt::Labeled { statement, .. } => self.statement(statement),
            ast::Stmt::LoopElse {
                statement,
                otherwise,
            } => {
                self.statement(statement);
                self.block(otherwise);
            }
            ast::Stmt::For { name, body, .. } => {
                self.assigned.insert(&name.text);
                self.block(body);
            }
            ast::Stmt::ForEach {
                name, second, body, ..
            } => {
                let names = std::iter::once(name).chain(second);
                self.assigned.extend(names.map(|name| name.text.as_str()));
                self.block(body);
            }
            ast::Stmt::Lock { name, body, .. } => {
                self.assigned.insert(&name.text);
                self.block(body);
            }
            ast::Stmt::Match {
                cases, otherwise, ..
            } => {
                for case in cases {
                    self.block(&case.body);
                }
                otherwise.iter().for_each(|block| self.block(block));
            }
            ast::Stmt::Try {
                body,
                handlers,
                last,
            } => {
                self.block(body);
                for handler in handlers {
                    self.block(&handler.body);
                }
                last.iter().for_each(|block| self.block(block));
            }
            ast::Stmt::Return { .. }
            | ast::Stmt::Throw { .. }
            | ast::Stmt::Break(..)
            | ast::Stmt::Continue(..)
            | ast::Stmt::Expr(_) => {}
        }
    }
}

/// What a function does with variables and other functions.
#[derive(Clone, Copy)]
pub(super) enum Found {
    /// It calls this one, or takes its address.
    Calls(usize, Span),
    /// Reads a variable.
    Uses(LocalId),
    /// Changes a part of a variable, or can do so later through its address.
    Changes(LocalId),
    /// Gives a variable a value, in so many blocks.
    Gives(LocalId, usize),
}

struct Uses {
    calls: BTreeSet<usize>,
    globals: BTreeSet<usize>,
}

impl Uses {
    fn of(function: &hir::Function) -> Self {
        let mut uses = Self {
            calls: BTreeSet::new(),
            globals: BTreeSet::new(),
        };
        for statement in &function.body {
            visit(statement, 0, &mut |found| match found {
                Found::Calls(id, _) => {
                    uses.calls.insert(id);
                }
                Found::Uses(local) | Found::Changes(local) | Found::Gives(local, _) => {
                    uses.globals.extend(function.locals[local.0].global);
                }
            });
        }
        uses
    }
}

/// The variables outside functions that each function uses, also through those it calls.
fn reached(uses: &[Uses]) -> Vec<BTreeSet<usize>> {
    let mut callers = vec![Vec::new(); uses.len()];
    for (index, found) in uses.iter().enumerate() {
        for callee in &found.calls {
            callers[*callee].push(index);
        }
    }
    let mut reached: Vec<_> = uses.iter().map(|found| found.globals.clone()).collect();
    let mut changed: Vec<usize> = (0..uses.len()).collect();
    while let Some(index) = changed.pop() {
        if reached[index].is_empty() {
            continue;
        }
        let new = reached[index].clone();
        for &caller in &callers[index] {
            let count = reached[caller].len();
            reached[caller].extend(&new);
            if reached[caller].len() > count {
                changed.push(caller);
            }
        }
    }
    reached
}

/// Tells what a statement does, in the order in which it runs. `depth` is the number of
/// blocks around it, which may not run.
pub(super) fn visit(statement: &Stmt, depth: usize, tell: &mut dyn FnMut(Found)) {
    let store = |local: LocalId, path: &[Step], tell: &mut dyn FnMut(Found)| {
        for expr in path.iter().filter_map(Step::expr) {
            visit_expr(expr, depth, tell);
        }
        tell(if path.is_empty() {
            Found::Gives(local, depth)
        } else {
            Found::Changes(local)
        });
    };
    let block = |body: &[Stmt], tell: &mut dyn FnMut(Found)| {
        for statement in body {
            visit(statement, depth + 1, tell);
        }
    };
    match statement {
        Stmt::Store { local, path, value } => {
            visit_expr(value, depth, tell);
            store(*local, path, tell);
        }
        Stmt::StoreAll(stores) => {
            for (_, _, value) in stores {
                visit_expr(value, depth, tell);
            }
            for (local, path, _) in stores {
                store(*local, path, tell);
            }
        }
        Stmt::Append { local, path, value } => {
            visit_expr(value, depth, tell);
            store(*local, path, tell);
            tell(Found::Changes(*local));
        }
        Stmt::Return(value) => {
            if let Some(value) = value {
                visit_expr(value, depth, tell);
            }
        }
        Stmt::If {
            branches,
            otherwise,
        } => {
            for (condition, body) in branches {
                visit_expr(condition, depth, tell);
                block(body, tell);
            }
            block(otherwise, tell);
        }
        Stmt::Loop {
            condition,
            body,
            step,
        } => {
            if let Some(condition) = condition {
                visit_expr(condition, depth, tell);
            }
            block(body, tell);
            block(step, tell);
        }
        Stmt::For {
            start, end, body, ..
        } => {
            visit_expr(start, depth, tell);
            visit_expr(end, depth, tell);
            block(body, tell);
        }
        Stmt::Try { body, handler, .. } => {
            block(body, tell);
            block(handler, tell);
        }
        Stmt::Finally { body, last, .. } => {
            block(body, tell);
            block(last, tell);
        }
        Stmt::Block(body) => {
            for statement in body {
                visit(statement, depth, tell);
            }
        }
        Stmt::Throw(value) | Stmt::Expr(value) => visit_expr(value, depth, tell),
        Stmt::PassOn(_)
        | Stmt::Declare(_)
        | Stmt::Release(_)
        | Stmt::At(_)
        | Stmt::Finished(..)
        | Stmt::Break(_)
        | Stmt::Continue(_) => {}
    }
}

fn visit_expr(expr: &Expr, depth: usize, tell: &mut dyn FnMut(Found)) {
    if let ExprKind::Do(statements, _) = &expr.kind {
        for statement in statements {
            visit(statement, depth + 1, tell);
        }
    }
    for child in expr.children() {
        visit_expr(child, depth, tell);
    }
    match &expr.kind {
        ExprKind::Local(local) => tell(Found::Uses(*local)),
        ExprKind::Address(local, _) | ExprKind::Change { local, .. } | ExprKind::Next(local, _) => {
            tell(Found::Changes(*local));
        }
        ExprKind::Call(id, _) | ExprKind::Async(id, _) | ExprKind::FunctionAddress(id) => {
            tell(Found::Calls(id.0, expr.span));
        }
        _ => {}
    }
}
