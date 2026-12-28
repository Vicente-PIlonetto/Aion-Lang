//! Makes the blocks of a function from its HIR.

use isimud_diagnostics::Span;
use isimud_sema::hir::{
    Expr, ExprKind, Function, LocalId, Memory, Program, Step, Stmt, SyncOp, Type,
};

use crate::{Action, Block, BlockId, Body, Statement, Touch, Value};

/// A function whose blocks and variables multiply to more than this is not checked. Blocks of `defer`
/// inside each other have a copy for each way to leave them, which could be too many.
const MOST: usize = 1 << 22;

/// The most blocks of a function with owners, which has to be checked.
const MOST_BLOCKS: usize = 1 << 16;

/// The blocks of a function, unless it has no pointers or is too large.
pub(crate) fn body(program: &Program, function: &Function) -> Option<Body> {
    let mut followed: Vec<_> = function
        .locals
        .iter()
        .map(|local| is_pointer(local.ty) && local.global.is_none())
        .collect();
    let has_views = !program.views.is_empty() || !program.pointers.is_empty();
    if !has_views {
        return None;
    }
    let locals = function.locals.iter();
    let mut watched: Vec<_> = locals
        .map(|local| local.global.is_none() && (is_loan(local.ty) || owns(program, local.ty)))
        .collect();
    let mut has_owners = watched.contains(&true);
    let mut has_pointers = followed.contains(&true) || has_owners;
    for statement in &function.body {
        statement.visit(&mut |expr| {
            has_pointers |= is_pointer(expr.ty);
            if expr.ty.held().is_some() {
                has_owners = true;
                if let Some((local, _)) = lent_variable(expr) {
                    watched[local.0] |= function.locals[local.0].global.is_none();
                }
            }
            if let ExprKind::Address(local, path) = &expr.kind {
                if path.is_empty() {
                    followed[local.0] = false;
                }
            }
        });
    }
    if !has_pointers && !has_owners {
        return None;
    }
    let mut builder = Builder {
        program,
        function,
        body: Body {
            blocks: vec![Block::default()],
            locals: function.locals.len(),
            followed,
            has_owners,
            is_large: false,
            is_too_large: false,
        },
        watched,
        current: BlockId(0),
        at: function.name_span,
        frames: Vec::new(),
    };
    builder.statements(&function.body);
    (has_owners || !builder.body.is_too_large).then_some(builder.body)
}

fn is_pointer(ty: Type) -> bool {
    matches!(ty, Type::Pointer(_) | Type::View(_))
}

fn is_loan(ty: Type) -> bool {
    matches!(ty, Type::Loan(..))
}

fn owns(program: &Program, ty: Type) -> bool {
    match ty {
        Type::Owner(_) => true,
        Type::Struct(id) => {
            let fields = &program.structs[id.0].fields;
            fields.iter().any(|field| owns(program, *field))
        }
        _ => false,
    }
}

fn is_lent(expr: &Expr) -> bool {
    matches!(expr.kind, ExprKind::Lend(_))
}

/// Whether a value is a part of a variable or of what one has, and not one that was just made.
fn is_kept(expr: &Expr) -> bool {
    match &expr.kind {
        ExprKind::Local(_) => true,
        ExprKind::Lend(base) | ExprKind::Field(base, _) => is_kept(base),
        ExprKind::Deref(base) | ExprKind::Element(base, _) => is_lent(base),
        _ => false,
    }
}

/// The variable whose address a loan is, with the way to the part that is lent.
fn lent_variable(expr: &Expr) -> Option<(LocalId, &[Step])> {
    if !is_loan(expr.ty) {
        return None;
    }
    let address = match &expr.kind {
        ExprKind::View { base, .. } => &base.kind,
        kind => kind,
    };
    match address {
        ExprKind::Address(local, path) => Some((*local, path)),
        _ => None,
    }
}

/// A way to leave a block before its end.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Exit {
    Fail,
    Return,
    Break(usize),
    Continue(usize),
}

/// Something around the current statement that changes where an exit leads to.
enum Frame {
    Loop {
        after: BlockId,
        next: BlockId,
    },
    /// With the block of the handler.
    Try(BlockId),
    /// With a block for each exit that was taken, which begins with the last statements.
    Finally(Vec<(Exit, BlockId)>),
}

struct Builder<'a> {
    program: &'a Program,
    function: &'a Function,
    body: Body,
    current: BlockId,
    /// Where the current statement is.
    at: Span,
    frames: Vec<Frame>,
    /// The variables that can be moved or lent.
    watched: Vec<bool>,
}

impl Builder<'_> {
    fn block(&mut self) -> BlockId {
        self.body.blocks.push(Block::default());
        let blocks = self.body.blocks.len();
        let is_large = blocks * self.body.locals.max(1) > MOST;
        self.body.is_large |= is_large;
        self.body.is_too_large |= if self.body.has_owners {
            blocks > MOST_BLOCKS
        } else {
            is_large
        };
        BlockId(self.body.blocks.len() - 1)
    }

    fn act(&mut self, kind: Action, span: Span) {
        let statement = Statement { kind, span };
        self.body.blocks[self.current.0].statements.push(statement);
    }

    fn go(&mut self, to: BlockId) {
        self.body.blocks[self.current.0].next.push(to);
    }

    /// Goes to a block, and goes on in another one.
    fn go_and_start(&mut self, to: BlockId, next: BlockId) {
        self.go(to);
        self.current = next;
    }

    fn is_followed(&self, local: LocalId) -> bool {
        self.body.followed[local.0]
    }

    /// A variable for a value that is kept for a moment.
    fn temporary(&mut self) -> LocalId {
        self.body.followed.push(true);
        self.watched.push(false);
        self.body.locals += 1;
        LocalId(self.body.locals - 1)
    }

    fn is_watched(&self, local: LocalId) -> bool {
        self.watched[local.0]
    }

    fn touch(&mut self, local: LocalId, touch: Touch, span: Span) {
        if self.is_watched(local) {
            self.act(Action::Touch(local, touch), span);
        }
    }

    /// A loan of a variable, or of something that is always there.
    fn lend(&mut self, from: Option<LocalId>, can_change: bool, span: Span) -> Value {
        let to = self.temporary();
        self.body.followed[to.0] = false;
        self.watched[to.0] = true;
        let from = from.filter(|from| self.is_watched(*from));
        let kind = Action::Lend {
            to,
            from,
            can_change,
        };
        self.act(kind, span);
        Value::Lent(to)
    }

    /// Evaluates the way to something that is lent, and gives the variable that keeps it.
    fn keeper(&mut self, expr: &Expr) -> Option<LocalId> {
        match &expr.kind {
            ExprKind::Local(local) if self.is_watched(*local) => Some(*local),
            ExprKind::Lend(base) | ExprKind::Field(base, _) => self.keeper(base),
            ExprKind::Deref(base) if !is_pointer(base.ty) || is_lent(base) => self.keeper(base),
            ExprKind::Element(base, index) if !is_pointer(base.ty) || is_lent(base) => {
                let keeper = self.keeper(base);
                // The way there may be known before the index, which must leave it alone then.
                let held = index.value.has_call() || index.value.has_change();
                let held = held.then(|| self.lend(keeper, false, base.span));
                self.look(&index.value);
                if let Some(held) = held {
                    self.lead_at(held, index.value.span);
                }
                keeper
            }
            _ => match self.value(expr) {
                Value::Lent(loan) => Some(loan),
                value => {
                    self.lead_at(value, expr.span);
                    None
                }
            },
        }
    }

    /// Where an exit leads to from inside the first `depth` frames. `None` ends the function.
    fn target(&mut self, depth: usize, mut exit: Exit) -> Option<BlockId> {
        for index in (0..depth).rev() {
            match (&self.frames[index], exit) {
                (Frame::Loop { after, .. }, Exit::Break(0)) => return Some(*after),
                (Frame::Loop { next, .. }, Exit::Continue(0)) => return Some(*next),
                (Frame::Loop { .. }, Exit::Break(loops)) => exit = Exit::Break(loops - 1),
                (Frame::Loop { .. }, Exit::Continue(loops)) => exit = Exit::Continue(loops - 1),
                (Frame::Try(handler), Exit::Fail) => return Some(*handler),
                (Frame::Finally(exits), _) => {
                    if let Some((_, block)) = exits.iter().find(|(known, _)| *known == exit) {
                        return Some(*block);
                    }
                    let block = self.block();
                    if let Frame::Finally(exits) = &mut self.frames[index] {
                        exits.push((exit, block));
                    }
                    return Some(block);
                }
                _ => {}
            }
        }
        None
    }

    /// Leaves the current block. Nothing leads to what follows.
    fn leave(&mut self, exit: Exit) {
        if let Some(target) = self.target(self.frames.len(), exit) {
            self.go(target);
        }
        self.current = self.block();
    }

    /// Notes that what ran just now may have ended with an error.
    fn may_fail(&mut self) {
        // Nothing sees what the function has if it ends.
        if let Some(target) = self.target(self.frames.len(), Exit::Fail) {
            let next = self.block();
            self.go(target);
            self.go_and_start(next, next);
        }
    }

    fn statements(&mut self, statements: &[Stmt]) {
        for statement in statements {
            if self.body.is_too_large {
                return;
            }
            self.statement(statement);
        }
    }

    fn statement(&mut self, statement: &Stmt) {
        match statement {
            Stmt::At(span) => self.at = *span,
            Stmt::Store { local, path, value } => self.store(*local, path, value),
            Stmt::StoreAll(stores) => {
                // All values are there before the first is stored.
                let mut values = Vec::new();
                for (local, path, value) in stores {
                    if path.is_empty() && self.is_followed(*local) {
                        let kept = self.temporary();
                        let value_of = self.value(value);
                        self.act(Action::Assign(kept, value_of), value.span);
                        values.push(Some(kept));
                    } else {
                        self.give(value);
                        values.push(None);
                    }
                }
                for ((local, path, value), kept) in stores.iter().zip(values) {
                    match kept {
                        Some(kept) => {
                            self.act(Action::Assign(*local, Value::Same(kept)), value.span)
                        }
                        None => self.put(*local, path, Value::Other, value.span),
                    }
                }
            }
            Stmt::Append { local, path, value } => {
                self.give(value);
                self.put(*local, path, Value::Other, value.span);
            }
            Stmt::Return(value) => {
                if let Some(value) = value {
                    let found = self.value(value);
                    if is_pointer(value.ty) {
                        self.act(Action::Return(found), value.span);
                    }
                }
                self.leave(Exit::Return);
            }
            Stmt::If {
                branches,
                otherwise,
            } => {
                let after = self.block();
                for (condition, body) in branches {
                    self.look(condition);
                    let (then, next) = (self.block(), self.block());
                    self.go(then);
                    self.go_and_start(next, then);
                    self.statements(body);
                    self.go_and_start(after, next);
                }
                self.statements(otherwise);
                self.go_and_start(after, after);
            }
            Stmt::Loop {
                condition,
                body,
                step,
            } => {
                let condition = condition.as_ref();
                let condition = condition.filter(|found| found.kind != ExprKind::Bool(true));
                self.repeat(condition, body, step);
            }
            Stmt::For {
                start, end, body, ..
            } => {
                self.look(start);
                self.look(end);
                self.rounds(true, None, body, &[]);
            }
            Stmt::Throw(error) => {
                self.give(error);
                self.leave(Exit::Fail);
            }
            Stmt::PassOn(_) => self.leave(Exit::Fail),
            Stmt::Try { body, handler, .. } => {
                let (handling, after) = (self.block(), self.block());
                self.frames.push(Frame::Try(handling));
                self.statements(body);
                self.frames.pop();
                self.go_and_start(after, handling);
                self.statements(handler);
                self.go_and_start(after, after);
            }
            Stmt::Finally { body, last, .. } => {
                self.frames.push(Frame::Finally(Vec::new()));
                self.statements(body);
                let Some(Frame::Finally(exits)) = self.frames.pop() else {
                    unreachable!("each statement removes the frames it adds");
                };
                self.statements(last);
                let after = self.current;
                for (exit, block) in exits {
                    if self.body.is_too_large {
                        return;
                    }
                    self.current = block;
                    self.statements(last);
                    self.leave(exit);
                }
                self.current = after;
            }
            Stmt::Block(statements) => self.statements(statements),
            Stmt::Break(loops) => self.leave(Exit::Break(*loops)),
            Stmt::Continue(loops) => self.leave(Exit::Continue(*loops)),
            Stmt::Expr(expr) => self.look(expr),
            Stmt::Declare(local) => {
                if self.is_followed(*local) {
                    self.act(Action::Assign(*local, Value::Null), self.at);
                }
                self.touch(*local, Touch::Set, self.at);
            }
            Stmt::Release(locals) => {
                for local in locals.clone().map(LocalId) {
                    if !is_loan(self.function.locals[local.0].ty) {
                        self.touch(local, Touch::End, self.at);
                    }
                }
            }
            Stmt::Finished(..) => {}
        }
    }

    fn repeat(&mut self, condition: Option<&Expr>, body: &[Stmt], step: &[Stmt]) {
        self.rounds(condition.is_some(), condition, body, step);
    }

    /// A loop, which can end before each round if `ends`.
    fn rounds(&mut self, ends: bool, condition: Option<&Expr>, body: &[Stmt], step: &[Stmt]) {
        let (head, next, after) = (self.block(), self.block(), self.block());
        self.go_and_start(head, head);
        if let Some(condition) = condition {
            self.look(condition);
        }
        if ends {
            self.go(after);
        }
        let first = self.block();
        self.go_and_start(first, first);
        self.frames.push(Frame::Loop { after, next });
        self.statements(body);
        self.go_and_start(next, next);
        self.statements(step);
        self.go_and_start(head, after);
        self.frames.pop();
    }

    fn store(&mut self, local: LocalId, path: &[Step], value: &Expr) {
        let at = self.at;
        if path.is_empty() && self.is_followed(local) {
            let found = self.value(value);
            self.act(Action::Assign(local, found), value.span);
            self.touch(local, Touch::Set, value.span);
        } else {
            let found = self.value(value);
            if let Value::Same(other) = found {
                self.act(Action::Give(other), value.span);
            }
            self.at = at;
            self.put(local, path, found, value.span);
        }
    }

    /// Stores a value that is there already.
    fn put(&mut self, local: LocalId, path: &[Step], value: Value, span: Span) {
        if !path.is_empty() {
            self.place(local, path, true);
            self.touch(local, Touch::Change, self.at);
        } else if is_loan(self.function.locals[local.0].ty) {
            let value = match value {
                Value::Lent(value) => Some(value),
                _ => None,
            };
            self.act(Action::Keep { loan: local, value }, span);
        } else {
            self.touch(local, Touch::Set, self.at);
        }
    }

    /// Follows the way to a part of a variable, which is then read or changed if `is_used`, or only
    /// has its address taken. Gives where that address leads.
    fn place(&mut self, local: LocalId, path: &[Step], is_used: bool) -> Value {
        let mut ty = self.function.locals[local.0].ty;
        let mut found = Value::Variable(local);
        for (index, step) in path.iter().enumerate() {
            if let Some(expr) = step.expr() {
                self.look(expr);
            }
            let leads_out = !matches!(
                (step, ty),
                (Step::Field(_), _) | (Step::Index(_), Type::Array(_))
            );
            if leads_out {
                found = if index == 0 && self.is_followed(local) {
                    Value::Same(local)
                } else {
                    // What the pointer before leads to is read to get here.
                    self.lead(found);
                    Value::Other
                };
            }
            ty = self.after(ty, step);
        }
        if is_used {
            self.lead(found);
        }
        if self.function.locals[local.0].global.is_some() && found == Value::Variable(local) {
            return Value::Other;
        }
        found
    }

    /// The type of what a step leads to.
    fn after(&self, ty: Type, step: &Step) -> Type {
        match (step, ty) {
            (Step::Field(field), Type::Struct(id) | Type::Class(id) | Type::Optional(id)) => {
                self.program.structs[id.0].fields[*field]
            }
            (Step::Deref(_) | Step::Index(_), Type::Pointer(id)) => self.program.pointers[id.0],
            (Step::Index(_), Type::Array(id)) => self.program.arrays[id.0].0,
            (Step::Index(_), Type::View(id)) => self.program.views[id.0],
            (Step::Index(_), Type::List(id)) => self.program.lists[id.0],
            (Step::Key(_), Type::Map(id)) => self.program.maps[id.0].1,
            // The fields of an object, which has the same type.
            _ => ty,
        }
    }

    /// Reads or changes what a value leads to.
    fn lead(&mut self, value: Value) {
        self.lead_at(value, self.at);
    }

    fn lead_at(&mut self, value: Value, span: Span) {
        match value {
            Value::Same(local) => self.act(Action::Use(local), span),
            Value::Lent(loan) => self.act(Action::Touch(loan, Touch::Look), span),
            _ => {}
        }
    }

    /// Evaluates an expression whose value goes somewhere else.
    fn give(&mut self, expr: &Expr) {
        if let Value::Same(local) = self.value(expr) {
            self.act(Action::Give(local), expr.span);
        }
    }

    /// Evaluates an expression whose value is only looked at.
    fn look(&mut self, expr: &Expr) {
        let value = self.value(expr);
        // Those of a view are read to compare or print it.
        if matches!(expr.ty, Type::View(_)) {
            self.lead_at(value, expr.span);
        }
    }

    /// Evaluates an expression. Gives where the value leads if it is a pointer or view.
    fn value(&mut self, expr: &Expr) -> Value {
        if let (Some((local, path)), Type::Loan(_, can_change)) = (lent_variable(expr), expr.ty) {
            // What a pointer leads to is in nobody's hands.
            let found = self.place(local, path, false);
            let keeper =
                (found == Value::Variable(local) || !self.is_followed(local)).then_some(local);
            return self.lend(keeper, can_change, expr.span);
        }
        match &expr.kind {
            ExprKind::Lend(base) => {
                let keeper = self.keeper(base);
                let can_change = matches!(expr.ty, Type::Loan(_, true));
                return self.lend(keeper, can_change, expr.span);
            }
            ExprKind::Take(local) if self.is_watched(*local) => {
                self.touch(*local, Touch::Move, expr.span);
            }
            ExprKind::Local(local) if self.is_watched(*local) => {
                self.touch(*local, Touch::Look, expr.span);
                if self.is_followed(*local) {
                    return Value::Same(*local);
                }
            }
            ExprKind::Field(base, _) if is_kept(base) => {
                if let Some(keeper) = self.keeper(expr) {
                    self.touch(keeper, Touch::Look, expr.span);
                }
            }
            ExprKind::Local(local) | ExprKind::Take(local) if self.is_followed(*local) => {
                return Value::Same(*local);
            }
            ExprKind::Null => return Value::Null,
            ExprKind::Convert(from) => {
                let value = self.value(from);
                if from.ty == Type::String {
                    self.may_fail();
                }
                return if is_pointer(expr.ty) && is_pointer(from.ty) {
                    value
                } else {
                    Value::Other
                };
            }
            ExprKind::Offset(base, index, _) => {
                let value = self.value(base);
                self.look(&index.value);
                return value;
            }
            ExprKind::View {
                base, start, end, ..
            } => {
                let value = self.value(base);
                for end in [start, end].into_iter().flatten() {
                    self.look(&end.value);
                }
                return value;
            }
            ExprKind::Address(local, path) => {
                let found = self.place(*local, path, false);
                self.touch(*local, Touch::Look, expr.span);
                return found;
            }
            ExprKind::Do(statements, value) => {
                self.statements(statements);
                return self.value(value);
            }
            ExprKind::Element(base, index) if is_pointer(base.ty) => {
                let value = self.value(base);
                self.look(&index.value);
                self.lead_at(value, expr.span);
            }
            ExprKind::Deref(base) if is_pointer(base.ty) => {
                let value = self.value(base);
                self.lead_at(value, expr.span);
            }
            // The size of a view is known without what it leads to.
            ExprKind::Length(base) => {
                self.value(base);
            }
            ExprKind::Compare(_, left, right) => {
                let kept = self.value(left);
                if matches!(left.ty, Type::View(_)) {
                    self.lead_at(kept, left.span);
                }
                self.look(right);
                if let Value::Lent(_) = kept {
                    self.lead_at(kept, right.span);
                }
            }
            ExprKind::Print(Some(operand), _) | ExprKind::ToString(operand) => self.look(operand),
            ExprKind::And(left, right) | ExprKind::Or(left, right) => {
                self.look(left);
                let (more, after) = (self.block(), self.block());
                self.go(after);
                self.go_and_start(more, more);
                self.look(right);
                self.go_and_start(after, after);
            }
            ExprKind::Assert(condition, detail) => {
                self.look(condition);
                if let Some(detail) = detail {
                    // The program ends after it.
                    let (fails, after) = (self.block(), self.block());
                    self.go(after);
                    self.go_and_start(fails, fails);
                    self.look(detail);
                    self.current = after;
                }
            }
            ExprKind::Memory(memory, _, values) => return self.memory(*memory, values, expr.span),
            _ => {
                let mut lent = Vec::new();
                for child in expr.children() {
                    match self.value(child) {
                        Value::Same(local) => self.act(Action::Give(local), child.span),
                        Value::Lent(loan) => {
                            let can_change = matches!(child.ty, Type::Loan(_, true));
                            let touch = if can_change {
                                Touch::Change
                            } else {
                                Touch::Look
                            };
                            lent.push((loan, touch, child.span));
                        }
                        _ => {}
                    }
                }
                // All are there once the last is evaluated.
                let last = lent.last().map_or(expr.span, |(_, _, span)| *span);
                for (loan, touch, _) in lent {
                    self.act(Action::Touch(loan, touch), last);
                }
                let fails = match &expr.kind {
                    ExprKind::Call(callee, _) => self.program.functions[callee.0].throws,
                    ExprKind::Sync(op, _) => matches!(op, SyncOp::Await | SyncOp::Receive),
                    _ => false,
                };
                if fails {
                    self.may_fail();
                }
            }
        }
        Value::Other
    }

    /// Evaluates a function of `std.memory`.
    fn memory(&mut self, memory: Memory, values: &[Expr], span: Span) -> Value {
        if memory == Memory::WriteVolatile {
            let to = self.value(&values[0]);
            self.give(&values[1]);
            self.lead_at(to, span);
            return Value::Other;
        }
        if let (Memory::TakeOut, Some(ExprKind::Address(local, path))) =
            (memory, values.first().map(|value| &value.kind))
        {
            self.place(*local, path, true);
            self.touch(*local, Touch::Change, span);
            return Value::Other;
        }
        let found: Vec<_> = values.iter().map(|value| self.value(value)).collect();
        match (memory, found.as_slice()) {
            (Memory::Adopt, [Value::Same(local), ..]) => {
                self.act(Action::Give(*local), span);
            }
            (Memory::Alloc, _) => return Value::Alloc,
            (Memory::Free | Memory::Resize, [Value::Same(local), ..]) => {
                self.act(Action::Free(*local), span);
            }
            (Memory::Copy | Memory::ReadVolatile, _) => {
                for value in found {
                    self.lead_at(value, span);
                }
            }
            _ => {}
        }
        Value::Other
    }
}
