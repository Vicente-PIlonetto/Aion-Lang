//! Finds uses of a variable that was declared without a value and may not have got one, and
//! the same for the fields of the object that an `init` makes.

use std::collections::BTreeSet;

use crate::hir::{Expr, ExprKind, Function, FunctionId, LocalId, Step, Stmt};
use isimud_diagnostics::Span;

/// The variables that may have no value at a place, or `None` if nothing gets there.
type Missing = Option<BTreeSet<usize>>;

/// Returns each such variable once, with the place of its first use.
pub(super) fn uses_without_value(body: &[Stmt]) -> Vec<(LocalId, Span)> {
    let mut finder = Finder::new(None);
    finder.statements(body);
    finder.found
}

/// In an `init`, `self`.
const OBJECT: LocalId = LocalId(0);

/// Stands for the part of an object that the `init` of the class it extends makes. Fields
/// come after it, and all variables before.
const SUPER_PART: usize = 1 << 32;

/// What an `init` has to give a value.
pub(super) struct Making<'m> {
    /// The fields without one, by their place.
    pub missing: Vec<usize>,
    /// How many fields the class has from the one it extends.
    pub inherited: usize,
    /// Whether that one has an `init` to call.
    pub calls_super: bool,
    /// For an `init`, whether it uses its object as a whole. `None` for other functions.
    pub uses_whole: &'m dyn Fn(FunctionId) -> Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Gap {
    /// The part that `super.init(...)` makes.
    Super,
    Field(usize),
    /// A field that `super.init(...)` needs, as it uses the whole object.
    BeforeSuper(usize),
}

/// Returns what an `init` leaves without a value: at the end without a place, or where
/// something reads it before.
pub(super) fn gaps_in_init(body: &[Stmt], making: &Making) -> Vec<(Gap, Option<Span>)> {
    let mut finder = Finder::new(Some(making));
    let fields = making.missing.iter().map(|field| SUPER_PART + 1 + field);
    let part = making.calls_super.then_some(SUPER_PART);
    finder.missing = Some(fields.chain(part).collect());
    finder.statements(body);
    let ends = either(finder.ends.take(), finder.missing.take());
    let ends = ends.unwrap_or_default();
    let mut found = finder.gaps;
    if ends.contains(&SUPER_PART) {
        found.push((Gap::Super, None));
    }
    let start = if ends.contains(&SUPER_PART) {
        // The call gives the others.
        making.inherited
    } else {
        0
    };
    let fields = ends.range(SUPER_PART + 1 + start..);
    found.extend(fields.map(|key| (Gap::Field(key - SUPER_PART - 1), None)));
    found
}

/// Whether an `init` uses its object other than for its fields, as a method can do with
/// all of it.
pub(super) fn uses_whole_object(functions: &[Function], id: FunctionId) -> bool {
    let making = Making {
        missing: Vec::new(),
        inherited: 0,
        calls_super: false,
        uses_whole: &|other: FunctionId| {
            let name = &functions[other.0].name;
            name.ends_with(".init")
                .then(|| uses_whole_object(functions, other))
        },
    };
    let mut finder = Finder::new(Some(&making));
    finder.statements(&functions[id.0].body);
    finder.is_whole
}

struct Finder<'m> {
    making: Option<&'m Making<'m>>,
    gaps: Vec<(Gap, Option<Span>)>,
    /// What may be missing at a `return`.
    ends: Missing,
    is_whole: bool,
    missing: Missing,
    /// For each loop around, what may be missing where a `break` leaves it.
    breaks: Vec<Missing>,
    found: Vec<(LocalId, Span)>,
}

/// What may be missing after one of two ways.
fn either(left: Missing, right: Missing) -> Missing {
    match (left, right) {
        (Some(left), Some(right)) => Some(&left | &right),
        (left, right) => left.or(right),
    }
}

impl<'m> Finder<'m> {
    fn new(making: Option<&'m Making<'m>>) -> Self {
        Finder {
            making,
            gaps: Vec::new(),
            ends: None,
            is_whole: false,
            missing: Some(BTreeSet::new()),
            breaks: Vec::new(),
            found: Vec::new(),
        }
    }

    /// The object that an `init` makes is used as a whole.
    fn whole(&mut self, span: Span) {
        self.is_whole = true;
        let missing = self.missing.as_mut();
        if missing.is_some_and(|missing| missing.contains(&SUPER_PART)) {
            // The others come with it or after it.
            self.missing = Some(BTreeSet::new());
            self.gaps.push((Gap::Super, Some(span)));
        }
        self.needs(0, span, Gap::Field);
    }

    /// Something needs all fields from this one on.
    fn needs(&mut self, first: usize, span: Span, gap: fn(usize) -> Gap) {
        let Some(missing) = &mut self.missing else {
            return;
        };
        // One at a time is enough.
        if let Some(field) = missing.split_off(&(SUPER_PART + 1 + first)).first() {
            self.gaps.push((gap(field - SUPER_PART - 1), Some(span)));
        }
    }

    fn reads_field(&mut self, field: usize, span: Span) {
        let key = SUPER_PART + 1 + field;
        if self
            .missing
            .as_mut()
            .is_some_and(|missing| missing.remove(&key))
        {
            self.gaps.push((Gap::Field(field), Some(span)));
        }
    }

    /// Goes through a call of `super.init`, if this is one.
    fn super_call(&mut self, expr: &Expr) -> bool {
        let (Some(making), ExprKind::Call(id, args)) = (self.making, &expr.kind) else {
            return false;
        };
        let is_object = args.first().is_some_and(|object| {
            let mut found = object;
            // Once for each class on the way to the one that has the `init`.
            while let ExprKind::ToAny(object) = &found.kind {
                found = object;
            }
            !std::ptr::eq(found, object) && matches!(found.kind, ExprKind::Local(OBJECT))
        });
        let Some(uses_whole) = is_object.then(|| (making.uses_whole)(*id)).flatten() else {
            return false;
        };
        for arg in &args[1..] {
            self.expr(arg);
        }
        if uses_whole {
            // A method that this class replaces can read its own fields.
            self.is_whole = true;
            self.needs(making.inherited, expr.span, Gap::BeforeSuper);
        }
        if let Some(missing) = &mut self.missing {
            let own = missing.split_off(&(SUPER_PART + 1 + making.inherited));
            missing.split_off(&SUPER_PART);
            missing.extend(own);
        }
        true
    }

    fn statements(&mut self, statements: &[Stmt]) {
        for statement in statements {
            self.statement(statement);
        }
    }

    fn statement(&mut self, statement: &Stmt) {
        match statement {
            Stmt::Declare(local) => {
                if let Some(missing) = &mut self.missing {
                    missing.insert(local.0);
                }
            }
            Stmt::Store { local, path, value } => {
                self.expr(value);
                self.store(*local, path, value.span);
            }
            Stmt::StoreAll(stores) => {
                for (_, _, value) in stores {
                    self.expr(value);
                }
                for (local, path, value) in stores {
                    self.store(*local, path, value.span);
                }
            }
            Stmt::Append { local, path, value } => {
                self.expr(value);
                self.steps(path);
                self.changes(*local, path, value.span);
            }
            Stmt::Return(value) => {
                if let Some(value) = value {
                    self.expr(value);
                }
                self.ends = either(self.ends.take(), self.missing.take());
            }
            Stmt::Throw(error) => {
                self.expr(error);
                self.missing = None;
            }
            Stmt::PassOn(_) => self.missing = None,
            Stmt::If {
                branches,
                otherwise,
            } => {
                let mut after = None;
                for (condition, body) in branches {
                    self.expr(condition);
                    let before = self.missing.clone();
                    self.statements(body);
                    after = either(after, std::mem::replace(&mut self.missing, before));
                }
                self.statements(otherwise);
                self.missing = either(after, self.missing.take());
            }
            Stmt::Loop {
                condition,
                body,
                step,
            } => {
                if let Some(condition) = condition {
                    self.expr(condition);
                }
                let after = self.missing.clone().filter(|_| condition.is_some());
                self.round(body, step, after);
            }
            Stmt::For {
                start, end, body, ..
            } => {
                self.expr(start);
                self.expr(end);
                let after = self.missing.clone();
                self.round(body, &[], after);
            }
            Stmt::Try { body, handler, .. } => {
                // An error can come before anything in the body.
                let before = self.missing.clone();
                self.statements(body);
                let after = std::mem::replace(&mut self.missing, before);
                self.statements(handler);
                self.missing = either(after, self.missing.take());
            }
            Stmt::Finally { body, last, .. } => {
                let before = self.missing.clone();
                self.statements(body);
                let after = std::mem::replace(&mut self.missing, before.clone());
                self.statements(last);
                let given = match (before, &self.missing) {
                    (Some(before), Some(now)) => &before - now,
                    _ => BTreeSet::new(),
                };
                self.missing = after
                    .filter(|_| self.missing.is_some())
                    .map(|after| &after - &given);
            }
            Stmt::Block(statements) => self.statements(statements),
            Stmt::Release(_) | Stmt::Finished(..) | Stmt::At(_) => {}
            Stmt::Break(depth) => {
                let missing = self.missing.take();
                if let Some(breaks) = self.breaks.iter_mut().rev().nth(*depth) {
                    *breaks = either(breaks.take(), missing);
                }
            }
            Stmt::Continue(_) => self.missing = None,
            Stmt::Expr(expr) => self.expr(expr),
        }
    }

    /// Goes through a loop once. A later round has at least what this one starts with.
    fn round(&mut self, body: &[Stmt], step: &[Stmt], after: Missing) {
        self.breaks.push(None);
        let before = self.missing.clone();
        self.statements(body);
        // `continue` can lead here from anywhere in the body.
        self.missing = before;
        self.statements(step);
        self.missing = either(after, self.breaks.pop().flatten());
    }

    fn steps(&mut self, path: &[Step]) {
        for expr in path.iter().filter_map(Step::expr) {
            self.expr(expr);
        }
    }

    fn store(&mut self, local: LocalId, path: &[Step], span: Span) {
        self.steps(path);
        if let (Some(_), OBJECT, [Step::Deref(_), Step::Field(field), rest @ ..]) =
            (self.making, local, path)
        {
            if !rest.is_empty() {
                self.reads_field(*field, span);
            } else if let Some(missing) = &mut self.missing {
                missing.remove(&(SUPER_PART + 1 + field));
            }
            return;
        }
        if path.is_empty() {
            self.gives(local);
        } else {
            self.reads(local, span);
        }
    }

    fn gives(&mut self, local: LocalId) {
        if let Some(missing) = &mut self.missing {
            missing.remove(&local.0);
        }
    }

    fn changes(&mut self, local: LocalId, path: &[Step], span: Span) {
        match (self.making, local, path) {
            (Some(_), OBJECT, [Step::Deref(_), Step::Field(field), ..]) => {
                self.reads_field(*field, span);
            }
            _ => self.reads(local, span),
        }
    }

    fn reads(&mut self, local: LocalId, span: Span) {
        let is_missing = self.missing.as_ref();
        if is_missing.is_some_and(|missing| missing.contains(&local.0)) {
            self.found.push((local, span));
            self.gives(local);
        }
    }

    fn expr(&mut self, expr: &Expr) {
        if self.super_call(expr) {
            return;
        }
        match &expr.kind {
            ExprKind::Local(OBJECT) if self.making.is_some() => return self.whole(expr.span),
            ExprKind::Field(object, field) if self.making.is_some() => {
                if let ExprKind::Deref(object) = &object.kind {
                    if matches!(object.kind, ExprKind::Local(OBJECT)) {
                        return self.reads_field(*field, expr.span);
                    }
                }
            }
            ExprKind::Local(local) => return self.reads(*local, expr.span),
            // Whoever gets the address can give it a value, as `scanf` of C does.
            ExprKind::Address(local, path) if self.making.is_none() => {
                self.steps(path);
                return self.gives(*local);
            }
            ExprKind::And(left, right) | ExprKind::Or(left, right) => {
                self.expr(left);
                let before = self.missing.clone();
                self.expr(right);
                self.missing = before;
                return;
            }
            ExprKind::Do(statements, _) => self.statements(statements),
            _ => {}
        }
        for child in expr.children() {
            self.expr(child);
        }
        if let ExprKind::Next(local, _) = &expr.kind {
            self.gives(*local);
        }
        if let ExprKind::Change { local, path, .. } = &expr.kind {
            self.changes(*local, path, expr.span);
        }
    }
}
