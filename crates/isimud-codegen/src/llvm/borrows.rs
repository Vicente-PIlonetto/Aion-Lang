//! Finds the variables that need no reference of their own, as something else keeps what they have
//! alive: parameters that a function only reads, which its caller holds, and the variables of loops
//! through a list, which the loop holds.

use std::collections::BTreeSet;

use isimud_sema::hir::{
    Expr, ExprKind, Function, FunctionId, Linkage, LocalId, Program, Step, Stmt, Type,
};

use super::expressions::is_still;
use super::moves::is_data;
use super::types::{in_memory, references};

/// For each function, which of its variables borrow what they have.
#[derive(Default)]
pub(super) struct Borrows {
    functions: Vec<Vec<bool>>,
    /// The variables that a pointer can lead to, in the same way.
    exposed: Vec<Vec<bool>>,
    /// Whether each function, with all that it calls, leaves every object as it is.
    quiet: Vec<bool>,
}

/// What a function does with one of its variables.
#[derive(Clone, Default)]
struct Uses {
    reads: usize,
    is_read_in_loop: bool,
    /// How often the variable as a whole gets a value.
    stores: usize,
    /// Whether something else changes the value, takes it out or has its address.
    is_changed: bool,
    has_address: bool,
    /// Whether a reference to the value goes on to somewhere else.
    is_given: bool,
    is_returned: bool,
    /// The parameters of other functions that get the value.
    passed: Vec<(FunctionId, usize)>,
}

impl Borrows {
    pub(super) fn of(program: &Program) -> Self {
        let uses: Vec<_> = program.functions.iter().map(uses_of).collect();
        let owners = owners(program);
        let mut functions = Vec::new();
        for (index, function) in program.functions.iter().enumerate() {
            let can_borrow = function.linkage == Linkage::Isimud
                && !function.is_native
                && !function.is_exported
                && !owners.contains(&index);
            let borrowed = function.locals.iter().zip(&uses[index]).enumerate();
            let borrowed = borrowed.map(|(at, (local, uses))| {
                at < function.param_count
                    && can_borrow
                    && uses.stores == 0
                    && !uses.is_changed
                    && !references(program, local.ty).is_empty()
            });
            functions.push(borrowed.collect::<Vec<_>>());
        }
        // Whether a value is better taken over can depend on the functions that get it next.
        loop {
            let mut owned = Vec::new();
            for (index, function) in program.functions.iter().enumerate() {
                for at in 0..function.param_count {
                    if functions[index][at]
                        && is_data(program, function.locals[at].ty)
                        && uses[index][at].is_better_owned(&functions)
                    {
                        owned.push((index, at));
                    }
                }
            }
            if owned.is_empty() {
                break;
            }
            for (index, at) in owned {
                functions[index][at] = false;
            }
        }
        // When an object is freed can be seen if it has a `drop`, which can also change others.
        let has_drops = program.structs.iter().any(|found| !found.drops.is_empty());
        let quiet = if has_drops {
            vec![false; program.functions.len()]
        } else {
            find_quiet(program)
        };
        if !has_drops {
            for (index, function) in program.functions.iter().enumerate() {
                find_loops(program, function, &uses[index], &mut functions[index]);
                find_lists(
                    program,
                    function,
                    &uses[index],
                    &quiet,
                    &mut functions[index],
                );
            }
        }
        let exposed = uses.iter();
        let exposed = exposed.map(|locals| locals.iter().map(|uses| uses.has_address).collect());
        Self {
            functions,
            exposed: exposed.collect(),
            quiet,
        }
    }

    pub(super) fn has(&self, function: usize, local: LocalId) -> bool {
        let function = self.functions.get(function);
        function
            .and_then(|locals| locals.get(local.0))
            .is_some_and(|found| *found)
    }

    /// Whether nothing can change what a part of a variable holds during the call that gets it,
    /// while `later` are evaluated before that call.
    pub(super) fn stays(
        &self,
        program: &Program,
        function: usize,
        place: &Expr,
        called: FunctionId,
        later: &[Expr],
    ) -> bool {
        let Some((local, has_object)) = place_of(place) else {
            return false;
        };
        program.functions[function].locals[local.0].global.is_none()
            && !self.exposed[function][local.0]
            && !later.iter().any(Expr::has_change)
            && (!has_object || (self.quiet[called.0] && !later.iter().any(Expr::has_call)))
    }
}

/// The variable that a place is in, and whether other variables can lead to objects on the way.
fn place_of(mut place: &Expr) -> Option<(LocalId, bool)> {
    let mut has_object = false;
    loop {
        place = match &place.kind {
            ExprKind::Local(local) => return Some((*local, has_object)),
            ExprKind::Field(base, _) => base,
            ExprKind::Deref(base) if matches!(base.ty, Type::Class(_) | Type::Optional(_)) => {
                has_object = true;
                base
            }
            ExprKind::Element(base, _) if matches!(base.ty, Type::List(_)) => base,
            _ => return None,
        };
    }
}

impl Uses {
    /// Whether the function can use up the value of a parameter, or give it back, without a copy.
    fn is_better_owned(&self, borrowed: &[Vec<bool>]) -> bool {
        let is_borrowed = |(id, at): &(FunctionId, usize)| borrowed[id.0][*at];
        let is_given = self.is_given || !self.passed.iter().all(is_borrowed);
        self.is_returned || (is_given && self.reads == 1 && !self.is_read_in_loop)
    }
}

/// Finds the functions that change no object, not even through what they call.
fn find_quiet(program: &Program) -> Vec<bool> {
    let mut calls = Vec::new();
    let mut quiet = Vec::new();
    for function in &program.functions {
        let mut called = Vec::new();
        // Those of the runtime know nothing about objects.
        let is_quiet = function.is_native
            || (function.linkage == Linkage::Isimud
                && function.body.iter().all(|one| is_quiet(one, &mut called)));
        calls.push(called);
        quiet.push(is_quiet);
    }
    loop {
        let mut has_changed = false;
        for (index, called) in calls.iter().enumerate() {
            if quiet[index] && !called.iter().all(|id| quiet[id.0]) {
                quiet[index] = false;
                has_changed = true;
            }
        }
        if !has_changed {
            return quiet;
        }
    }
}

/// Whether a statement itself changes no object. Adds the functions that it calls to `called`.
fn is_quiet(statement: &Stmt, called: &mut Vec<FunctionId>) -> bool {
    let mut is_quiet = !changes_objects(statement);
    statement.visit(&mut |expr| match &expr.kind {
        ExprKind::Call(id, _) => called.push(*id),
        ExprKind::Change { path, .. } => is_quiet &= !leads_away(path),
        ExprKind::Do(statements, _) => is_quiet &= !statements.iter().any(changes_objects),
        ExprKind::CallPointer(..)
        | ExprKind::Asm(_)
        | ExprKind::Memory(..)
        | ExprKind::Async(..)
        | ExprKind::Sync(..)
        | ExprKind::Next(..) => is_quiet = false,
        _ => {}
    });
    is_quiet
}

/// Whether a path can lead out of its variable, to what others lead to as well.
fn leads_away(path: &[Step]) -> bool {
    path.iter().any(|step| !matches!(step, Step::Field(_)))
}

fn changes_objects(statement: &Stmt) -> bool {
    let is_change = match statement {
        Stmt::Store { path, .. } | Stmt::Append { path, .. } => leads_away(path),
        Stmt::StoreAll(stores) => stores.iter().any(|(_, path, _)| leads_away(path)),
        _ => false,
    };
    is_change
        || statement
            .blocks()
            .into_iter()
            .flatten()
            .any(changes_objects)
}

/// The functions that something else than a `Call` calls, which always gives them references.
fn owners(program: &Program) -> BTreeSet<usize> {
    let mut found = BTreeSet::new();
    for function in &program.functions {
        for statement in &function.body {
            statement.visit(&mut |expr| {
                if let ExprKind::Async(id, _) | ExprKind::FunctionAddress(id) = &expr.kind {
                    found.insert(id.0);
                }
            });
        }
    }
    let values = program
        .globals
        .iter()
        .filter_map(|global| global.value.as_ref());
    for value in values {
        value.visit(&mut |expr| {
            if let ExprKind::FunctionAddress(id) = &expr.kind {
                found.insert(id.0);
            }
        });
    }
    let drops = program.structs.iter().flat_map(|found| &found.drops);
    found.extend(drops.map(|drop| drop.function.0));
    found
}

fn uses_of(function: &Function) -> Vec<Uses> {
    let mut finder = Finder {
        function,
        uses: vec![Uses::default(); function.locals.len()],
        in_loop: false,
    };
    finder.all(&function.body);
    finder.uses
}

struct Finder<'a> {
    function: &'a Function,
    uses: Vec<Uses>,
    in_loop: bool,
}

impl Finder<'_> {
    fn read(&mut self, local: LocalId) -> &mut Uses {
        let uses = &mut self.uses[local.0];
        uses.reads += 1;
        uses.is_read_in_loop |= self.in_loop;
        uses
    }

    /// A change of the part that `path` leads to.
    fn change(&mut self, local: LocalId, path: &[Step]) {
        let ty = self.function.locals[local.0].ty;
        let is_inside = matches!(ty, Type::Class(_) | Type::Optional(_) | Type::Pointer(_))
            && matches!(path.first(), Some(Step::Deref(_)));
        // What an object has can change without changing what leads to it.
        self.read(local).is_changed |= !is_inside;
    }

    fn store(&mut self, local: LocalId, path: &[Step]) {
        if path.is_empty() {
            self.uses[local.0].stores += 1;
        } else {
            self.change(local, path);
        }
    }

    fn all(&mut self, statements: &[Stmt]) {
        for statement in statements {
            self.statement(statement);
        }
    }

    fn statement(&mut self, statement: &Stmt) {
        match statement {
            Stmt::Store { local, path, .. } => self.store(*local, path),
            Stmt::StoreAll(stores) => {
                for (local, path, _) in stores {
                    self.store(*local, path);
                }
            }
            Stmt::Append { local, path, .. } => self.change(*local, path),
            Stmt::For { variable, .. } => self.uses[variable.0].stores += 1,
            Stmt::Try { error, .. } | Stmt::Finally { error, .. } | Stmt::PassOn(error) => {
                self.uses[error.0].is_changed = true;
            }
            Stmt::Finished(local, _) => {
                self.read(*local);
            }
            Stmt::Return(Some(value)) => {
                if let ExprKind::Local(local) = value.kind {
                    self.uses[local.0].is_returned = true;
                }
            }
            _ => {}
        }
        let around = self.in_loop;
        self.in_loop |= matches!(statement, Stmt::Loop { .. });
        for expr in statement.exprs() {
            self.expr(expr, false);
        }
        self.in_loop |= matches!(statement, Stmt::For { .. });
        for block in statement.blocks() {
            self.all(block);
        }
        self.in_loop = around;
    }

    /// `is_looked_at` is whether the value is not used once the expression around it is done.
    fn expr(&mut self, expr: &Expr, is_looked_at: bool) {
        match &expr.kind {
            ExprKind::Local(local) => self.read(*local).is_given |= !is_looked_at,
            ExprKind::Take(local) | ExprKind::Next(local, _) => {
                self.read(*local).is_changed = true;
            }
            ExprKind::Address(local, _) => {
                let uses = self.read(*local);
                uses.is_changed = true;
                uses.has_address = true;
            }
            ExprKind::Change { local, path, .. } => self.change(*local, path),
            ExprKind::IsError(local, _) | ExprKind::ErrorValue(local) => {
                self.read(*local);
            }
            ExprKind::Do(statements, _) => self.all(statements),
            ExprKind::Call(id, args) => {
                for (index, arg) in args.iter().enumerate() {
                    if let ExprKind::Local(local) = source(arg).kind {
                        self.read(local).passed.push((*id, index));
                    } else {
                        self.expr(arg, false);
                    }
                }
                return;
            }
            _ => {}
        }
        for (index, part) in expr.children().into_iter().enumerate() {
            let is_looked_at = match &expr.kind {
                ExprKind::Field(..)
                | ExprKind::Deref(_)
                | ExprKind::Element(..)
                | ExprKind::AtKey(..)
                | ExprKind::HasKey(..)
                | ExprKind::Get { .. }
                | ExprKind::Length(_)
                | ExprKind::Compare(..)
                | ExprKind::Print(..) => true,
                // The first one can grow in its place.
                ExprKind::Concat(_) => index > 0,
                ExprKind::ToAny(_) | ExprKind::NotNull(_) => is_looked_at,
                _ => false,
            };
            self.expr(part, is_looked_at);
        }
    }
}

/// What an argument is, without changes of its type that keep the reference as it is.
fn source(mut expr: &Expr) -> &Expr {
    while let ExprKind::ToAny(inner) | ExprKind::NotNull(inner) = &expr.kind {
        expr = inner;
    }
    expr
}

/// Finds the variables that only have elements of the lists that loops go through.
fn find_loops(program: &Program, function: &Function, uses: &[Uses], borrowed: &mut [bool]) {
    // For each variable, how many loops give it elements and how often it is read in them.
    let mut found = vec![(0, 0); function.locals.len()];
    for statement in &function.body {
        visit_loops(function, uses, statement, &mut found);
    }
    for (at, (loops, reads)) in found.into_iter().enumerate() {
        let (local, uses) = (&function.locals[at], &uses[at]);
        // Once the loop is over, its list can be gone.
        borrowed[at] |= loops > 0
            && at >= function.param_count
            && local.global.is_none()
            && uses.stores == loops
            && uses.reads == reads
            && !uses.is_changed
            && !in_memory(program, local.ty)
            && !references(program, local.ty).is_empty();
    }
}

fn visit_loops(
    function: &Function,
    uses: &[Uses],
    statement: &Stmt,
    found: &mut Vec<(usize, usize)>,
) {
    if let Some((variable, body)) = element_loop(function, uses, statement) {
        let mut inside = Finder {
            function,
            uses: vec![Uses::default(); function.locals.len()],
            in_loop: true,
        };
        inside.all(body);
        let inside = &inside.uses[variable.0];
        // Another loop in this one could give it something else.
        if inside.stores == 1 {
            found[variable.0].0 += 1;
            found[variable.0].1 += inside.reads;
        }
    }
    for expr in statement.exprs() {
        visit_loops_in(function, uses, expr, found);
    }
    for statement in statement.blocks().into_iter().flatten() {
        visit_loops(function, uses, statement, found);
    }
}

/// Finds the lists of loops that stay where they are until the loop is over.
fn find_lists(
    program: &Program,
    function: &Function,
    uses: &[Uses],
    quiet: &[bool],
    borrowed: &mut [bool],
) {
    each_block(&function.body, &mut |block| {
        for (at, statement) in block.iter().enumerate() {
            let Stmt::Store { local, path, value } = statement else {
                continue;
            };
            let Some(body) = block.get(at + 1).and_then(|next| list_loop(next, *local)) else {
                continue;
            };
            let Some((root, has_object)) = place_of(value).filter(|_| is_still(value)) else {
                continue;
            };
            let mut inside = Finder {
                function,
                uses: vec![Uses::default(); function.locals.len()],
                in_loop: true,
            };
            inside.all(body);
            let (inside, root) = (&inside.uses[root.0], root.0);
            let mut called = Vec::new();
            let mut is_quiet = || {
                body.iter().all(|one| is_quiet(one, &mut called))
                    && called.iter().all(|id| quiet[id.0])
            };
            // The loop can use up a list that nothing else reads.
            let is_moved = matches!(value.kind, ExprKind::Local(_))
                && uses[root].reads == 1
                && !borrowed[root]
                && is_data(program, value.ty);
            borrowed[local.0] |= path.is_empty()
                && function.locals[local.0].name.is_empty()
                // Before and after the loop.
                && uses[local.0].stores == 2
                && !uses[local.0].is_changed
                && function.locals[root].global.is_none()
                && !uses[root].has_address
                && !is_moved
                && inside.stores == 0
                && !inside.is_changed
                && (!has_object || is_quiet());
        }
    });
}

/// The body of a loop through the list in this variable.
fn list_loop(statement: &Stmt, whole: LocalId) -> Option<&[Stmt]> {
    let Stmt::For { end, body, .. } = statement else {
        return None;
    };
    let ExprKind::Length(list) = &end.kind else {
        return None;
    };
    (list.kind == ExprKind::Local(whole) && matches!(list.ty, Type::List(_))).then_some(body)
}

/// Visits a block and all in it, also those in expressions.
fn each_block<'a>(block: &'a [Stmt], visit: &mut dyn FnMut(&'a [Stmt])) {
    fn in_expr<'a>(expr: &'a Expr, visit: &mut dyn FnMut(&'a [Stmt])) {
        if let ExprKind::Do(statements, _) = &expr.kind {
            each_block(statements, visit);
        }
        for part in expr.children() {
            in_expr(part, visit);
        }
    }
    visit(block);
    for statement in block {
        for expr in statement.exprs() {
            in_expr(expr, visit);
        }
        for inner in statement.blocks() {
            each_block(inner, visit);
        }
    }
}

fn visit_loops_in(
    function: &Function,
    uses: &[Uses],
    expr: &Expr,
    found: &mut Vec<(usize, usize)>,
) {
    if let ExprKind::Do(statements, _) = &expr.kind {
        for statement in statements {
            visit_loops(function, uses, statement, found);
        }
    }
    for part in expr.children() {
        visit_loops_in(function, uses, part, found);
    }
}

/// The variable and the body of a loop that starts each round with an element of a list that only
/// the loop uses.
fn element_loop<'a>(
    function: &Function,
    uses: &[Uses],
    statement: &'a Stmt,
) -> Option<(LocalId, &'a [Stmt])> {
    let Stmt::For { variable, body, .. } = statement else {
        return None;
    };
    let Some(Stmt::Store { local, path, value }) = body.first() else {
        return None;
    };
    let ExprKind::Element(list, index) = &value.kind else {
        return None;
    };
    let (ExprKind::Local(list), Type::List(_)) = (&list.kind, list.ty) else {
        return None;
    };
    // The program cannot name such a variable, so it keeps its list during the loop.
    let is_hidden = function.locals[list.0].name.is_empty() && !uses[list.0].is_changed;
    let is_it = path.is_empty() && is_hidden && index.value.kind == ExprKind::Local(*variable);
    is_it.then_some((*local, body.as_slice()))
}
