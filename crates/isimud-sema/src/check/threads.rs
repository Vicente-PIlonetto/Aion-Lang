//! Threads: `async`, `await`, and the types `Task`, `Shared` and `Channel`.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use super::shared::{Found, visit};
use super::{Checker, LocalKind};
use crate::hir::{
    self, Expr, ExprKind, FunctionId, Stmt, StructId, SyncId, SyncKind, SyncOp, Type,
};
use isimud_ast as ast;
use isimud_diagnostics::{Diagnostic, Span};

const KINDS: [SyncKind; 3] = [SyncKind::Task, SyncKind::Shared, SyncKind::Channel];

impl<'a> Checker<'a> {
    /// The type `Task`, `Shared` or `Channel` for values of this type.
    pub(super) fn sync_of(&mut self, kind: SyncKind, ty: Type) -> Type {
        if ty != Type::Void {
            // The runtime copies its value like the element of a list.
            self.list_of(ty);
        }
        let known = self.syncs.iter().position(|known| *known == (kind, ty));
        Type::Sync(SyncId(known.unwrap_or_else(|| {
            self.syncs.push((kind, ty));
            self.syncs.len() - 1
        })))
    }

    /// The kind of handle that a name stands for, unless a file gives it to something else.
    pub(super) fn sync_named(&self, name: &str) -> Option<SyncKind> {
        let kind = KINDS.into_iter().find(|kind| kind.name() == name)?;
        self.item_named(name).is_none().then_some(kind)
    }

    /// Resolves a type such as `Task[int]`.
    pub(super) fn sync_type(&mut self, kind: SyncKind, written: &ast::TypeRef) -> Option<Type> {
        let name = kind.name();
        let [inner] = written.args.as_slice() else {
            let example = self.show(self.default_int());
            self.diagnostics.push(
                Diagnostic::error(
                    written.name.span,
                    format!(
                        "`{name}` needs the type of its {}",
                        if kind == SyncKind::Task {
                            "result"
                        } else {
                            "value"
                        }
                    ),
                )
                .with_help(format!("write it in brackets, as in `{name}[{example}]`")),
            );
            return None;
        };
        let inner = if kind == SyncKind::Task {
            self.resolve_type(inner)?
        } else {
            self.value_type(inner)?
        };
        Some(self.sync_of(kind, inner))
    }

    /// The type of the value of a handle, if this is one of that kind.
    fn value_in(&self, ty: Type, kind: SyncKind) -> Option<Type> {
        match ty {
            Type::Sync(id) if self.syncs[id.0].0 == kind => Some(self.syncs[id.0].1),
            _ => None,
        }
    }

    /// How to get to the value of a handle, if this is one.
    pub(super) fn help_with_sync(&self, ty: Type) -> Option<&'static str> {
        let Type::Sync(id) = ty else {
            return None;
        };
        Some(match self.syncs[id.0].0 {
            SyncKind::Task => "write `await` before it, which gives the result",
            SyncKind::Shared => "write `.get()` after it, which gives the value",
            SyncKind::Channel => "write `.receive()` after it, which gives the next value",
        })
    }

    /// Checks `async f(x)`.
    pub(super) fn async_call(
        &mut self,
        operand: &ast::Expr,
        wanted: Option<Type>,
    ) -> Option<(ExprKind, Type)> {
        if !matches!(
            operand.kind,
            ast::ExprKind::Call { .. } | ast::ExprKind::Method { .. }
        ) {
            self.takes_a_call(operand.span);
            return None;
        }
        let wanted = wanted.and_then(|ty| self.value_in(ty, SyncKind::Task));
        let call = self.expr(operand, wanted)?;
        let task = self.sync_of(SyncKind::Task, call.ty);
        let call = self.in_thread(call, task)?;
        Some((call.kind, task))
    }

    fn takes_a_call(&mut self, span: Span) {
        self.diagnostics.push(
            Diagnostic::error(span, "`async` takes a call of a function or method")
                .with_help("put what the thread does in a function, as in `async load(path)`"),
        );
    }

    /// Makes a checked call run in another thread. Its arguments are still evaluated here.
    fn in_thread(&mut self, call: Expr, task: Type) -> Option<Expr> {
        let span = call.span;
        let kind = match call.kind {
            ExprKind::Do(statements, value) => {
                ExprKind::Do(statements, Box::new(self.in_thread(*value, task)?))
            }
            ExprKind::Call(id, args) => {
                let linkage = self.bodies[id.0].function.linkage;
                if matches!(linkage, ast::Linkage::Foreign { .. }) {
                    let name = &self.bodies[id.0].function.name.text;
                    let message = format!("`async` cannot call `{name}`, a function of C");
                    self.diagnostics
                        .push(Diagnostic::error(span, message).with_help(
                            "call it in a function of Isimud, and give that to `async`",
                        ));
                    return None;
                }
                ExprKind::Async(id, args)
            }
            _ => {
                self.takes_a_call(span);
                return None;
            }
        };
        Some(Expr {
            kind,
            ty: task,
            span,
        })
    }

    /// Checks `await task`.
    pub(super) fn await_task(
        &mut self,
        operand: &ast::Expr,
        wanted: Option<Type>,
    ) -> Option<(ExprKind, Type)> {
        let wanted = wanted.map(|ty| self.sync_of(SyncKind::Task, ty));
        let task = self.expr(operand, wanted)?;
        if let Some(result) = self.await_promise(&task) {
            let result = result?;
            return Some((result.kind, result.ty));
        }
        let Some(result) = self.value_in(task.ty, SyncKind::Task) else {
            let ty = self.show(task.ty);
            self.diagnostics.push(
                Diagnostic::error(task.span, format!("`await` takes a task, found `{ty}`"))
                    .with_help("a task is what `async` gives, as in `task = async load(path)`"),
            );
            return None;
        };
        Some((ExprKind::Sync(SyncOp::Await, vec![task]), result))
    }

    /// Checks `Shared(value)` and `Channel[int]()`. `given` is the type in brackets.
    pub(super) fn new_sync(
        &mut self,
        kind: SyncKind,
        given: Option<&ast::TypeRef>,
        args: &[ast::Arg],
        wanted: Option<Type>,
        span: Span,
    ) -> Option<(ExprKind, Type)> {
        let name = kind.name();
        let inner = match given {
            Some(written) => match self.value_type(written) {
                Some(ty) => Some(ty),
                None => {
                    self.unused_arguments(args);
                    return None;
                }
            },
            None => wanted.and_then(|ty| self.value_in(ty, kind)),
        };
        match kind {
            SyncKind::Task => {
                self.diagnostics.push(
                    Diagnostic::error(span, "only `async` makes a task")
                        .with_help("write it before a call, as in `task = async load(path)`"),
                );
                self.unused_arguments(args);
                None
            }
            SyncKind::Shared => {
                let mut values = self.arguments(args, &[inner]);
                self.expect_args(name, 1, args.len(), span)?;
                let mut value = values.remove(0);
                if inner.is_some() {
                    value = self.expect(value, inner);
                }
                let value = self.storable(value)?;
                let ty = self.sync_of(kind, value.ty);
                Some((ExprKind::Sync(SyncOp::New, vec![value]), ty))
            }
            SyncKind::Channel => {
                let room = if args.is_empty() {
                    Vec::new()
                } else {
                    self.typed_arguments(name, args, &[Some(Type::INT)], span)?
                };
                let Some(inner) = inner else {
                    let example = self.show(self.default_int());
                    self.diagnostics.push(
                        Diagnostic::error(span, "a `Channel` needs the type of its values")
                            .with_help(format!(
                                "write it in brackets, as in `Channel[{example}]()`"
                            )),
                    );
                    return None;
                };
                Some((ExprKind::Sync(SyncOp::New, room), self.sync_of(kind, inner)))
            }
        }
    }

    /// Checks a call of a method of a handle.
    pub(super) fn sync_method(
        &mut self,
        handle: Expr,
        name: &ast::Name,
        args: &[ast::Arg],
        span: Span,
    ) -> Option<(ExprKind, Type)> {
        let Type::Sync(id) = handle.ty else {
            unreachable!("the caller checks the type");
        };
        let (kind, inner) = self.syncs[id.0];
        let found = SYNC_METHODS
            .iter()
            .find(|(owner, method, ..)| *owner == kind && *method == name.text);
        let Some(&(_, _, op, takes_value, gives_value)) = found else {
            let shown = self.show(handle.ty);
            let mut error =
                Diagnostic::error(name.span, format!("`{shown}` has no `{}`", name.text));
            error = error.with_help(match kind {
                SyncKind::Task => "`await task` gives its result, which has more",
                SyncKind::Shared => "to use its value, write `lock value in shared` and a block",
                SyncKind::Channel => "it has `send`, `receive` and `close`",
            });
            self.diagnostics.push(error);
            self.unused_arguments(args);
            return None;
        };
        self.means_method(handle.ty, &name.text, name.span);
        let types: &[Option<Type>] = if takes_value { &[Some(inner)] } else { &[] };
        let values = self.typed_arguments(&name.text, args, types, span)?;
        let operands = std::iter::once(handle).chain(values).collect();
        let ty = if gives_value { inner } else { Type::Void };
        Some((ExprKind::Sync(op, operands), ty))
    }

    /// Checks `lock value in shared` and its block. Also returns whether it can end.
    pub(super) fn lock_statement(
        &mut self,
        name: &'a ast::Name,
        shared: &'a ast::Expr,
        body: &'a ast::Block,
    ) -> (Option<Stmt>, bool) {
        let shared = self.expr(shared, None);
        let inner = shared.as_ref().and_then(|shared| {
            let inner = self.value_in(shared.ty, SyncKind::Shared);
            if inner.is_none() {
                let ty = self.show(shared.ty);
                self.diagnostics.push(
                    Diagnostic::error(
                        shared.span,
                        format!("`lock` takes a `Shared`, found `{ty}`"),
                    )
                    .with_help("make one with `Shared(value)`"),
                );
            }
            inner
        });
        let is_new = !self.is_declared(&name.text);
        let was_known = self.known.contains_key(name.text.as_str());
        let variable = self.declare(name, LocalKind::Var, inner);
        let (body, completes, variables) = self.block_and_variables(body);
        if is_new {
            self.leave(name.text.as_str());
            if !was_known {
                // Another block can use the name for a value of another type.
                self.known.remove(name.text.as_str());
            }
        }
        let mut paths = super::Branches::default();
        if completes {
            paths.add(variables);
        }
        let completes = self.join(paths);
        let (Some(shared), Some(inner), Some(variable)) = (shared, inner, variable) else {
            return (None, completes);
        };

        let (handle_type, span) = (shared.ty, shared.span);
        let expr = |kind, ty| Expr { kind, ty, span };
        let handle = self.hidden(handle_type);
        let read = || expr(ExprKind::Local(handle), handle_type);
        let set = |local, value| Stmt::Store {
            local,
            path: Vec::new(),
            value,
        };
        // However the block ends, others can use the value then.
        self.has_finally = true;
        let value = expr(ExprKind::Take(variable), inner);
        let unlock = ExprKind::Sync(SyncOp::Unlock, vec![read(), value]);
        let statements = vec![
            set(handle, shared),
            set(
                variable,
                expr(ExprKind::Sync(SyncOp::Lock, vec![read()]), inner),
            ),
            Stmt::Finally {
                body,
                error: self.hidden(Type::Error),
                last: vec![Stmt::Expr(expr(unlock, Type::Void))],
            },
        ];
        (Some(Stmt::Block(statements)), completes)
    }

    /// Whether `for` can go through a value as a channel.
    pub(super) fn is_channel(&self, ty: Type) -> bool {
        self.value_in(ty, SyncKind::Channel).is_some()
    }

    /// Checks `for value in channel`, which ends once the channel is closed and empty.
    pub(super) fn for_channel(
        &mut self,
        name: &'a ast::Name,
        channel: Expr,
        body: &mut dyn FnMut(&mut Self) -> Vec<Stmt>,
    ) -> Option<Stmt> {
        let inner = self.value_in(channel.ty, SyncKind::Channel);
        let is_new = !self.is_declared(&name.text);
        let variable = self.declare(name, LocalKind::Loop, inner);
        let body = body(self);
        if is_new {
            self.leave(name.text.as_str());
        }
        let variable = variable?;
        let (ty, span) = (channel.ty, channel.span);
        let handle = self.hidden(ty);
        let expr = |kind, ty| Expr { kind, ty, span };
        let read = Box::new(expr(ExprKind::Local(handle), ty));
        Some(Stmt::Block(vec![
            Stmt::Store {
                local: handle,
                path: Vec::new(),
                value: channel,
            },
            Stmt::Loop {
                condition: Some(expr(ExprKind::Next(variable, read), Type::Bool)),
                body,
                step: Vec::new(),
            },
        ]))
    }

    /// Checks what threads get and use, once all functions are known.
    pub(super) fn check_threads(&mut self, functions: &[hir::Function], globals: &[hir::Global]) {
        let mut calls = Vec::new();
        for function in functions {
            each_expr(&function.body, &mut |expr| match &expr.kind {
                ExprKind::Async(id, args) => {
                    for arg in args {
                        self.can_move(function.module, arg.ty, arg.span);
                    }
                    self.can_move(function.module, functions[id.0].result, expr.span);
                    calls.push((function.module, *id, expr.span));
                }
                ExprKind::Sync(SyncOp::New, _) => {
                    if let Type::Sync(id) = expr.ty {
                        self.can_move(function.module, self.syncs[id.0].1, expr.span);
                    }
                }
                _ => {}
            });
        }
        if calls.is_empty() {
            return;
        }
        let steps: Vec<Steps> = functions.iter().map(|f| self.steps_of(f)).collect();
        let addressed: BTreeSet<usize> = steps.iter().flat_map(|s| &s.addressed).copied().collect();
        let safe = self.safe_globals(functions, globals);
        // Threads that run the same function have the same problem.
        let mut seen = HashSet::new();
        for (module, FunctionId(first), span) in calls {
            let mut open = vec![first];
            let mut reached = HashSet::from([first]);
            while let Some(next) = open.pop() {
                let found = &steps[next];
                for global in &found.globals {
                    if safe.contains(global) || !seen.insert((next, *global)) {
                        continue;
                    }
                    let name = &globals[*global].name;
                    let message = if next == first {
                        format!("this runs in another thread, which cannot use `{name}`")
                    } else {
                        let through = &functions[next].name;
                        format!(
                            "this runs in another thread, where `{through}` cannot use `{name}`"
                        )
                    };
                    let help = format!(
                        "give `{name}` to the function as a parameter, or let threads share it \
                         with `{name} = Shared(...)`"
                    );
                    let error = Diagnostic::error(span, message).with_help(help);
                    self.reported.push((module, error));
                }
                let pointed = addressed.iter().filter(|_| found.calls_pointer);
                for callee in found.calls.iter().chain(pointed) {
                    if reached.insert(*callee) {
                        open.push(*callee);
                    }
                }
            }
        }
    }

    /// The variables outside functions that threads can read without waiting: nothing changes
    /// them once the program gave them a value, and nothing counts references to them.
    fn safe_globals(
        &self,
        functions: &[hir::Function],
        globals: &[hir::Global],
    ) -> BTreeSet<usize> {
        // How often each gets its only value, and whether that needs no count.
        let mut given: BTreeMap<usize, (usize, bool)> = BTreeMap::new();
        for (id, function) in functions.iter().enumerate() {
            let is_script = self.bodies[id].function.is_script;
            let mut literals = HashSet::new();
            each_statement(&function.body, &mut |statement| {
                if let Stmt::Store { local, path, value } = statement {
                    if path.is_empty() && matches!(value.kind, ExprKind::Str(_)) {
                        literals.insert(local.0);
                    }
                }
            });
            for statement in &function.body {
                visit(statement, 0, &mut |found| {
                    let (local, is_first) = match found {
                        Found::Gives(local, depth) => (local, is_script && depth == 0),
                        Found::Changes(local) => (local, false),
                        Found::Uses(_) | Found::Calls(..) => return,
                    };
                    if let Some(global) = function.locals[local.0].global {
                        let entry = given.entry(global).or_default();
                        entry.0 += if is_first { 1 } else { 2 };
                        entry.1 = literals.contains(&local.0);
                    }
                });
            }
        }
        let is_safe = |(index, global): &(usize, &hir::Global)| {
            if global.value.is_some() {
                return !global.is_mutable;
            }
            let (count, is_literal) = given.get(index).copied().unwrap_or_default();
            let is_handle = matches!(global.ty, Type::Sync(_));
            count <= 1 && (is_literal || is_handle || !self.has_objects(global.ty))
        };
        let safe = globals.iter().enumerate().filter(is_safe);
        safe.map(|(index, _)| index).collect()
    }

    fn steps_of(&self, function: &hir::Function) -> Steps {
        let mut steps = Steps::default();
        for statement in &function.body {
            visit(statement, 0, &mut |found| match found {
                Found::Calls(id, _) => {
                    steps.calls.insert(id);
                }
                Found::Uses(local) | Found::Changes(local) | Found::Gives(local, _) => {
                    if let Some(global) = function.locals[local.0].global {
                        steps.globals.insert(global);
                    }
                }
            });
        }
        each_expr(&function.body, &mut |expr| match &expr.kind {
            ExprKind::CallPointer(..) => steps.calls_pointer = true,
            ExprKind::FunctionAddress(id) => {
                steps.addressed.insert(id.0);
            }
            // The object it makes goes in this thread, and its `drop` runs then.
            ExprKind::List(_) => {
                if let Type::List(id) = expr.ty {
                    if let Type::Struct(id) = self.lists[id.0] {
                        let drops = self.structs[id.0].drops.iter();
                        steps.calls.extend(drops.map(|drop| drop.function.0));
                    }
                }
            }
            _ => {}
        });
        steps
    }

    /// Reports a type whose values cannot go from one thread to another.
    fn can_move(&mut self, module: usize, ty: Type, span: Span) {
        let mut seen = HashSet::new();
        if let Some((message, help)) = self.stays(ty, &mut seen) {
            let error = Diagnostic::error(span, message).with_help(help);
            self.reported.push((module, error));
        }
    }

    /// Why a value of this type stays in its thread, if it does. What is in an `any` or only
    /// a class that extends another one has is found while the program runs.
    fn stays(&self, ty: Type, seen: &mut HashSet<StructId>) -> Option<(String, &'static str)> {
        match ty {
            Type::Owner(_) | Type::Loan(..) => {
                let shown = self.show(ty);
                let message = format!("`{shown}` cannot go to another thread");
                Some((message, "give an array or a list"))
            }
            Type::View(_) => {
                let shown = self.show(ty);
                let message = format!("a view such as `{shown}` cannot go to another thread");
                let help =
                    "it leads to memory that may be gone by then, so give an array or a list";
                Some((message, help))
            }
            Type::Class(id) | Type::Optional(id) | Type::Struct(id) => {
                if !seen.insert(id) {
                    return None;
                }
                if !self.structs[id.0].drops.is_empty() {
                    let shown = self.show(Type::Class(id));
                    let message = format!(
                        "an object of `{shown}` cannot go to another thread, as it has a `drop`"
                    );
                    let help = "threads get copies, and each would run it; make the object in the \
                                thread that uses it";
                    return Some((message, help));
                }
                let mut fields = self.structs[id.0].fields.iter();
                fields.find_map(|field| self.stays(field.ty?, seen))
            }
            Type::List(id) => self.stays(self.lists[id.0], seen),
            Type::Array(id) => self.stays(self.arrays[id.0].0, seen),
            Type::Map(id) => self.stays(self.maps[id.0].1, seen),
            Type::Closure(id) => {
                let kept = self.closures.structs(id);
                kept.into_iter()
                    .find_map(|own| self.stays(Type::Struct(own), seen))
            }
            // What is in a handle was checked where it was made.
            _ => None,
        }
    }
}

/// The methods of handles: whether they take a value, and whether they give one.
pub(super) const SYNC_METHODS: [(SyncKind, &str, SyncOp, bool, bool); 5] = [
    (SyncKind::Shared, "get", SyncOp::Get, false, true),
    (SyncKind::Shared, "set", SyncOp::Set, true, false),
    (SyncKind::Channel, "send", SyncOp::Send, true, false),
    (SyncKind::Channel, "receive", SyncOp::Receive, false, true),
    (SyncKind::Channel, "close", SyncOp::Close, false, false),
];

/// What a function does that matters to the thread it runs in.
#[derive(Default)]
struct Steps {
    calls: BTreeSet<usize>,
    globals: BTreeSet<usize>,
    /// The functions whose address it takes.
    addressed: BTreeSet<usize>,
    calls_pointer: bool,
}

/// Goes through all statements, also those inside others and inside expressions.
fn each_statement<'s>(statements: &'s [Stmt], tell: &mut dyn FnMut(&'s Stmt)) {
    walk(statements, tell, &mut |_| {});
}

/// Goes through all expressions.
fn each_expr<'s>(statements: &'s [Stmt], tell: &mut dyn FnMut(&'s Expr)) {
    walk(statements, &mut |_| {}, tell);
}

fn walk<'s>(
    statements: &'s [Stmt],
    statement: &mut dyn FnMut(&'s Stmt),
    expr: &mut dyn FnMut(&'s Expr),
) {
    for one in statements {
        statement(one);
        for part in one.exprs() {
            walk_expr(part, statement, expr);
        }
        for block in one.blocks() {
            walk(block, statement, expr);
        }
    }
}

fn walk_expr<'s>(
    one: &'s Expr,
    statement: &mut dyn FnMut(&'s Stmt),
    expr: &mut dyn FnMut(&'s Expr),
) {
    expr(one);
    if let ExprKind::Do(statements, _) = &one.kind {
        walk(statements, statement, expr);
    }
    for child in one.children() {
        walk_expr(child, statement, expr);
    }
}
