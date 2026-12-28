//! Runs functions while compiling, for the values of constants. All results are the same as those
//! of the program: what cannot promise that is rejected by `check_can_run`. See ADR 0053.

use super::Checker;
use super::constants::Known;
use crate::hir::{
    self, ArithOp, CompareOp, ExprKind, FunctionId, Index, IntType, ListChange, LocalId, MapPart,
    Step, Stmt, Type,
};
use isimud_diagnostics::{Diagnostic, Span};
use std::cmp::Ordering;
use std::rc::Rc;

/// How many steps the value of a constant can take. Copying counts too, which also limits the
/// memory that it needs.
const MAX_STEPS: u64 = 20_000_000;
/// How deep calls can go. The stack of the compiler has room for more.
const MAX_CALLS: usize = 256;

const OUT_OF_RANGE: &str = "index out of range";
const NO_CHAR: &str = "no `char` has this number";
const NO_KEY: &str = "the map does not have this key";
const OVERFLOW: &str = "integer overflow";
const DIVISION: &str = "division by zero";

#[derive(Debug, Clone)]
pub(super) enum Value {
    /// As in `ExprKind::Int`, so large `u128` are negative here.
    Int(i128),
    /// Also an `f32`, already rounded to one.
    Float(f64),
    /// As in `ExprKind::Decimal`.
    Decimal(i128, u32),
    Bool(bool),
    Str(Rc<str>),
    /// The fields of a struct, or the elements of a list or array.
    List(Rc<Vec<Value>>),
    /// In the order in which the keys were added.
    Map(Rc<Vec<(Value, Value)>>),
    /// What has no value: a field of another variant, or a variable before its first one.
    Nothing,
}

impl Value {
    fn list(values: Vec<Value>) -> Value {
        Value::List(Rc::new(values))
    }

    fn text(text: impl Into<Rc<str>>) -> Value {
        Value::Str(text.into())
    }

    fn int(&self) -> i128 {
        match self {
            Value::Int(value) => *value,
            _ => unreachable!("the types were checked"),
        }
    }

    fn float(&self) -> f64 {
        match self {
            Value::Float(value) => *value,
            _ => unreachable!("the types were checked"),
        }
    }

    fn bool(&self) -> bool {
        match self {
            Value::Bool(value) => *value,
            _ => unreachable!("the types were checked"),
        }
    }

    fn str(&self) -> &Rc<str> {
        match self {
            Value::Str(value) => value,
            _ => unreachable!("the types were checked"),
        }
    }

    fn elements(&self) -> &Rc<Vec<Value>> {
        match self {
            Value::List(values) => values,
            _ => unreachable!("the types were checked"),
        }
    }

    fn entries(&self) -> &Rc<Vec<(Value, Value)>> {
        match self {
            Value::Map(entries) => entries,
            _ => unreachable!("the types were checked"),
        }
    }

    /// How many values are in it, counted up to about `limit`.
    pub fn count(&self, limit: usize) -> usize {
        let mut total = 1;
        let mut add = |value: &Value| {
            if total <= limit {
                total += value.count(limit - total);
            }
        };
        match self {
            // The program has these only once.
            Value::List(values) if all_equal(values) => values.iter().take(1).for_each(add),
            Value::List(values) => values.iter().for_each(add),
            Value::Map(entries) => entries.iter().for_each(|(key, value)| {
                add(key);
                add(value);
            }),
            _ => {}
        }
        total
    }
}

/// Whether all are the same number or `bool`, down to the bits.
fn all_equal(values: &[Value]) -> bool {
    values.windows(2).all(|pair| match (&pair[0], &pair[1]) {
        (Value::Int(left), Value::Int(right)) => left == right,
        (Value::Float(left), Value::Float(right)) => left.to_bits() == right.to_bits(),
        (Value::Bool(left), Value::Bool(right)) => left == right,
        _ => false,
    })
}

/// Why a value could not be found.
pub(super) enum Stop {
    /// It needs a constant whose value is not known yet.
    Waits,
    /// A function has errors of its own.
    Failed,
    Error {
        module: usize,
        span: Span,
        message: String,
    },
}

type Run<T> = Result<T, Stop>;

/// How a statement ends.
enum Flow {
    Next,
    /// Leaves so many loops and then the one around them.
    Break(usize),
    Continue(usize),
    Return(Value),
}

/// The function that runs.
struct Frame {
    module: usize,
    /// Where it is declared.
    span: Span,
    values: Vec<Value>,
}

impl Frame {
    fn error<T>(&self, span: Span, message: impl Into<String>) -> Run<T> {
        Err(Stop::Error {
            module: self.module,
            span,
            message: message.into(),
        })
    }
}

/// A step to a part of a value, with its index or key already evaluated.
enum Place {
    Field(usize),
    /// The index, whether it counts from the end if negative, and where it is written.
    Index(i128, bool, Span),
    Key(Value, Span),
}

/// Takes the value out of a shared one to change it, and counts a copy as steps.
fn own<'v, T: Clone>(values: &'v mut Rc<Vec<T>>, steps: &mut u64) -> &'v mut Vec<T> {
    if Rc::strong_count(values) > 1 {
        *steps += values.len() as u64;
    }
    Rc::make_mut(values)
}

fn position(index: i128, from_end: bool, length: usize) -> Option<usize> {
    let index = if index < 0 && from_end {
        index + length as i128
    } else {
        index
    };
    usize::try_from(index).ok().filter(|index| *index < length)
}

fn equal(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Int(left), Value::Int(right)) => left == right,
        (Value::Float(left), Value::Float(right)) => left == right,
        (Value::Decimal(left, a), Value::Decimal(right, b)) => {
            shortest(*left, *a) == shortest(*right, *b)
        }
        (Value::Bool(left), Value::Bool(right)) => left == right,
        (Value::Str(left), Value::Str(right)) => left == right,
        (Value::List(left), Value::List(right)) => {
            left.len() == right.len() && left.iter().zip(&**right).all(|(l, r)| equal(l, r))
        }
        (Value::Map(left), Value::Map(right)) => {
            left.len() == right.len()
                && left.iter().all(|(key, value)| {
                    find(right, key).is_some_and(|index| equal(value, &right[index].1))
                })
        }
        (Value::Nothing, Value::Nothing) => true,
        _ => false,
    }
}

/// The digits without the zeros at their end, which do not change a number.
fn shortest(mut digits: i128, mut scale: u32) -> (i128, u32) {
    while scale > 0 && digits % 10 == 0 {
        digits /= 10;
        scale -= 1;
    }
    (digits, scale)
}

fn find(entries: &[(Value, Value)], key: &Value) -> Option<usize> {
    entries.iter().position(|(other, _)| equal(other, key))
}

fn set_key(entries: &mut Vec<(Value, Value)>, key: Value, value: Value) {
    match find(entries, &key) {
        Some(index) => entries[index].1 = value,
        None => entries.push((key, value)),
    }
}

/// An integer in the form that `Value::Int` has, if it fits.
fn fit(value: Option<i128>, int: IntType) -> Option<i128> {
    value.filter(|value| *value >= int.min() && (int.bits == 128 || *value <= int.max() as i128))
}

/// Keeps the bits that an integer has room for.
fn wrap(value: i128, int: IntType) -> i128 {
    let unused = 128 - int.bits;
    if int.signed {
        value << unused >> unused
    } else {
        ((value as u128) << unused >> unused) as i128
    }
}

fn round_float(value: f64, ty: Type) -> f64 {
    if ty == Type::Float(32) {
        f64::from(value as f32)
    } else {
        value
    }
}

fn int_arith(op: ArithOp, left: i128, right: i128, int: IntType) -> Result<i128, &'static str> {
    let is_wide = int.bits == 128 && !int.signed;
    let (wide_left, wide_right) = (left as u128, right as u128);
    let zero = right == 0;
    let found = match op {
        ArithOp::Add if is_wide => wide_left.checked_add(wide_right).map(|v| v as i128),
        ArithOp::Sub if is_wide => wide_left.checked_sub(wide_right).map(|v| v as i128),
        ArithOp::Mul if is_wide => wide_left.checked_mul(wide_right).map(|v| v as i128),
        ArithOp::Add => fit(left.checked_add(right), int),
        ArithOp::Sub => fit(left.checked_sub(right), int),
        ArithOp::Mul => fit(left.checked_mul(right), int),
        ArithOp::Div | ArithOp::Rem | ArithOp::FloorDiv | ArithOp::FloorRem if zero => {
            return Err(DIVISION);
        }
        ArithOp::Div | ArithOp::FloorDiv if is_wide => Some((wide_left / wide_right) as i128),
        ArithOp::Rem | ArithOp::FloorRem if is_wide => Some((wide_left % wide_right) as i128),
        ArithOp::Div => fit(left.checked_div(right), int),
        // The program stops here as well, as it does for the quotient.
        ArithOp::Rem if int.signed && left == int.min() && right == -1 => None,
        ArithOp::Rem => Some(left % right),
        ArithOp::FloorDiv => fit(left.checked_div(right), int).map(|quotient| {
            let rest = left % right;
            let is_above = rest != 0 && (rest < 0) != (right < 0);
            quotient - i128::from(is_above)
        }),
        ArithOp::FloorRem => {
            let rest = left.checked_rem(right).unwrap_or(0);
            let is_above = rest != 0 && (rest < 0) != (right < 0);
            Some(if is_above { rest + right } else { rest })
        }
        ArithOp::BitAnd => Some(left & right),
        ArithOp::BitOr => Some(left | right),
        ArithOp::BitXor => Some(left ^ right),
        ArithOp::ShiftLeft | ArithOp::ShiftRight => {
            if wide_right >= u128::from(int.bits) {
                return Err("shift by more bits than the number has");
            }
            Some(match op {
                ArithOp::ShiftLeft => wrap(left << right, int),
                _ if is_wide => (wide_left >> right) as i128,
                _ => left >> right,
            })
        }
        ArithOp::Pow => {
            if right < 0 {
                return Err("an integer to a negative power; use a `float`");
            }
            power(left, right, int)
        }
    };
    found.ok_or(OVERFLOW)
}

fn power(mut base: i128, mut exponent: i128, int: IntType) -> Option<i128> {
    let mut product = 1;
    while exponent > 0 {
        if exponent & 1 != 0 {
            product = fit(i128::checked_mul(product, base), int)?;
        }
        exponent >>= 1;
        if exponent > 0 {
            base = fit(base.checked_mul(base), int)?;
        }
    }
    Some(product)
}

/// As the runtime does it, in `isimud_rt_floor_rem` and `isimud_rt_floor_div`.
fn float_arith(op: ArithOp, left: f64, right: f64) -> f64 {
    let rest = left % right;
    let is_above = (rest < 0.0) != (right < 0.0);
    match op {
        ArithOp::Add => left + right,
        ArithOp::Sub => left - right,
        ArithOp::Mul => left * right,
        ArithOp::Div => left / right,
        ArithOp::Rem => rest,
        ArithOp::FloorRem if rest == 0.0 => 0f64.copysign(right),
        ArithOp::FloorRem if is_above => rest + right,
        ArithOp::FloorRem => rest,
        ArithOp::FloorDiv if right == 0.0 => left / right,
        ArithOp::FloorDiv => {
            let mut quotient = (left - rest) / right;
            if rest != 0.0 && is_above {
                quotient -= 1.0;
            }
            if quotient == 0.0 {
                return 0f64.copysign(left / right);
            }
            let whole = quotient.floor();
            if quotient - whole > 0.5 {
                whole + 1.0
            } else {
                whole
            }
        }
        _ => unreachable!("`check_can_run` rejects the others"),
    }
}

fn is_true(op: CompareOp, order: Option<Ordering>) -> bool {
    match op {
        CompareOp::Eq => order == Some(Ordering::Equal),
        CompareOp::Ne => order != Some(Ordering::Equal),
        CompareOp::Lt => order == Some(Ordering::Less),
        CompareOp::Le => matches!(order, Some(Ordering::Less | Ordering::Equal)),
        CompareOp::Gt => order == Some(Ordering::Greater),
        CompareOp::Ge => matches!(order, Some(Ordering::Greater | Ordering::Equal)),
    }
}

fn order(left: &Value, right: &Value, ty: Type) -> Option<Ordering> {
    match (left, right) {
        (Value::Int(left), Value::Int(right)) => Some(match ty {
            Type::Int(int) if !int.signed => (*left as u128).cmp(&(*right as u128)),
            _ => left.cmp(right),
        }),
        (Value::Float(left), Value::Float(right)) => left.partial_cmp(right),
        (Value::Str(left), Value::Str(right)) => Some(left.as_bytes().cmp(right.as_bytes())),
        (Value::Bool(left), Value::Bool(right)) => Some(left.cmp(right)),
        _ => unreachable!("only numbers and strings have an order here"),
    }
}

impl Checker<'_> {
    fn step(&mut self, frame: &Frame, count: usize, span: Span) -> Run<()> {
        self.steps += 1 + count as u64;
        if self.steps > MAX_STEPS {
            return frame.error(span, "finding a value while compiling takes too long here");
        }
        Ok(())
    }

    /// Runs an expression outside functions.
    pub(super) fn run_alone(
        &mut self,
        module: usize,
        value: &hir::Expr,
        locals: usize,
    ) -> Run<Value> {
        let mut frame = Frame {
            module,
            span: value.span,
            values: vec![Value::Nothing; locals],
        };
        self.calls = 0;
        self.run_expr(&mut frame, value)
    }

    fn run_call(
        &mut self,
        frame: &Frame,
        id: FunctionId,
        args: Vec<Value>,
        span: Span,
    ) -> Run<Value> {
        let function = match self.known_function(id) {
            Known::Function(function) => function,
            Known::Waits => return Err(Stop::Waits),
            Known::Failed => return Err(Stop::Failed),
            Known::Cannot(module, error) => {
                return Err(Stop::Error {
                    module,
                    span: error.span,
                    message: error.message,
                });
            }
        };
        if self.calls == MAX_CALLS {
            let message = format!("`{}` calls itself too deeply", function.name);
            return frame.error(span, message);
        }
        let mut inner = Frame {
            module: function.module,
            span: function.name_span,
            values: args,
        };
        inner.values.resize(function.locals.len(), Value::Nothing);
        self.calls += 1;
        let flow = self.run_block(&mut inner, &function.body);
        self.calls -= 1;
        Ok(match flow? {
            Flow::Return(value) => value,
            _ => Value::Nothing,
        })
    }

    fn run_block(&mut self, frame: &mut Frame, statements: &[Stmt]) -> Run<Flow> {
        for statement in statements {
            match self.run_statement(frame, statement)? {
                Flow::Next => {}
                flow => return Ok(flow),
            }
        }
        Ok(Flow::Next)
    }

    fn run_statement(&mut self, frame: &mut Frame, statement: &Stmt) -> Run<Flow> {
        match statement {
            Stmt::Store { local, path, value } => {
                let value = self.run_expr(frame, value)?;
                let path = self.run_path(frame, path)?;
                self.store(frame, *local, path, value)?;
            }
            Stmt::StoreAll(stores) => {
                let mut values = Vec::new();
                for (_, _, value) in stores {
                    values.push(self.run_expr(frame, value)?);
                }
                for ((local, path, _), value) in stores.iter().zip(values) {
                    let path = self.run_path(frame, path)?;
                    self.store(frame, *local, path, value)?;
                }
            }
            Stmt::Append { local, path, value } => {
                let value = self.run_expr(frame, value)?;
                let path = self.run_path(frame, path)?;
                self.list_at(frame, *local, path)?.push(value);
            }
            Stmt::Return(None) => return Ok(Flow::Return(Value::Nothing)),
            Stmt::Return(Some(value)) => {
                return Ok(Flow::Return(self.run_expr(frame, value)?));
            }
            Stmt::If {
                branches,
                otherwise,
            } => {
                for (condition, body) in branches {
                    if self.run_expr(frame, condition)?.bool() {
                        return self.run_block(frame, body);
                    }
                }
                return self.run_block(frame, otherwise);
            }
            Stmt::Loop {
                condition,
                body,
                step,
            } => return self.run_loop(frame, condition.as_ref(), body, step),
            Stmt::For {
                variable,
                start,
                end,
                inclusive,
                body,
            } => {
                let span = start.span;
                let ty = start.ty;
                let mut next = self.run_expr(frame, start)?;
                let end = self.run_expr(frame, end)?;
                loop {
                    let order = order(&next, &end, ty);
                    let is_last = order == Some(Ordering::Equal);
                    if order == Some(Ordering::Greater) || is_last && !inclusive {
                        break;
                    }
                    self.step(frame, 0, span)?;
                    frame.values[variable.0] = next.clone();
                    match self.run_block(frame, body)? {
                        Flow::Next | Flow::Continue(0) => {}
                        Flow::Break(0) => break,
                        flow => return Ok(outer(flow)),
                    }
                    if is_last {
                        break;
                    }
                    // Below `end`, so that it never overflows.
                    next = Value::Int(next.int().wrapping_add(1));
                }
            }
            Stmt::Throw(value) => {
                let span = value.span;
                let value = self.run_expr(frame, value)?;
                let message = match &value {
                    Value::Str(text) => format!("this ends with an error: {text}"),
                    _ => "this ends with an error".to_string(),
                };
                return frame.error(span, message);
            }
            Stmt::Declare(local) => frame.values[local.0] = Value::Nothing,
            Stmt::Block(statements) => return self.run_block(frame, statements),
            Stmt::Release(_) | Stmt::At(_) => {}
            Stmt::Break(depth) => return Ok(Flow::Break(*depth)),
            Stmt::Continue(depth) => return Ok(Flow::Continue(*depth)),
            Stmt::Expr(value) => {
                self.run_expr(frame, value)?;
            }
            Stmt::PassOn(_) | Stmt::Try { .. } | Stmt::Finally { .. } | Stmt::Finished(..) => {
                unreachable!("`check_can_run` rejects these")
            }
        }
        Ok(Flow::Next)
    }

    fn run_loop(
        &mut self,
        frame: &mut Frame,
        condition: Option<&hir::Expr>,
        body: &[Stmt],
        step: &[Stmt],
    ) -> Run<Flow> {
        loop {
            let span = condition.map_or(frame.span, |condition| condition.span);
            self.step(frame, 0, span)?;
            if let Some(condition) = condition {
                if !self.run_expr(frame, condition)?.bool() {
                    return Ok(Flow::Next);
                }
            }
            for part in [body, step] {
                match self.run_block(frame, part)? {
                    Flow::Next | Flow::Continue(0) => {}
                    Flow::Break(0) => return Ok(Flow::Next),
                    flow => return Ok(outer(flow)),
                }
            }
        }
    }

    // Parts of variables

    fn run_path(&mut self, frame: &mut Frame, path: &[Step]) -> Run<Vec<Place>> {
        path.iter()
            .map(|step| {
                Ok(match step {
                    Step::Field(index) => Place::Field(*index),
                    Step::Index(index) => {
                        let value = self.run_index(frame, index)?;
                        Place::Index(value, index.from_end, index.value.span)
                    }
                    Step::Key(key) => Place::Key(self.run_expr(frame, key)?, key.span),
                    Step::Deref(_) => unreachable!("`check_can_run` rejects these"),
                })
            })
            .collect()
    }

    /// An index, where one too large for the type of a list stays out of range.
    fn run_index(&mut self, frame: &mut Frame, index: &Index) -> Run<i128> {
        let value = self.run_expr(frame, &index.value)?.int();
        let is_signed = matches!(index.value.ty, Type::Int(int) if int.signed);
        Ok(if value < 0 && !is_signed {
            i128::MAX
        } else {
            value
        })
    }

    fn store(
        &mut self,
        frame: &mut Frame,
        local: LocalId,
        mut path: Vec<Place>,
        value: Value,
    ) -> Run<()> {
        if let Some(Place::Key(..)) = path.last() {
            let Some(Place::Key(key, span)) = path.pop() else {
                unreachable!("it was just seen");
            };
            let Value::Map(entries) = self.part_at(frame, local, path)? else {
                unreachable!("only maps have keys");
            };
            let count = entries.len();
            let mut steps = 0;
            set_key(own(entries, &mut steps), key, value);
            return self.step(frame, count + steps as usize, span);
        }
        *self.part_at(frame, local, path)? = value;
        Ok(())
    }

    fn list_at<'v>(
        &mut self,
        frame: &'v mut Frame,
        local: LocalId,
        path: Vec<Place>,
    ) -> Run<&'v mut Vec<Value>> {
        let Value::List(values) = self.part_at(frame, local, path)? else {
            unreachable!("the types were checked");
        };
        Ok(own(values, &mut self.steps))
    }

    fn part_at<'v>(
        &mut self,
        frame: &'v mut Frame,
        local: LocalId,
        path: Vec<Place>,
    ) -> Run<&'v mut Value> {
        let module = frame.module;
        let error = |span, message: &str| {
            Err(Stop::Error {
                module,
                span,
                message: message.to_string(),
            })
        };
        let mut part = &mut frame.values[local.0];
        for place in path {
            part = match (place, part) {
                (Place::Field(index), Value::List(values)) => {
                    &mut own(values, &mut self.steps)[index]
                }
                (Place::Index(index, from_end, span), Value::List(values)) => {
                    let Some(index) = position(index, from_end, values.len()) else {
                        return error(span, OUT_OF_RANGE);
                    };
                    &mut own(values, &mut self.steps)[index]
                }
                (Place::Key(key, span), Value::Map(entries)) => {
                    self.steps += entries.len() as u64;
                    let Some(index) = find(entries, &key) else {
                        return error(span, NO_KEY);
                    };
                    &mut own(entries, &mut self.steps)[index].1
                }
                _ => unreachable!("the types were checked, and it has a value"),
            };
        }
        Ok(part)
    }

    // Expressions

    fn run_all(&mut self, frame: &mut Frame, values: &[hir::Expr]) -> Run<Vec<Value>> {
        values
            .iter()
            .map(|value| self.run_expr(frame, value))
            .collect()
    }

    fn run_expr(&mut self, frame: &mut Frame, expr: &hir::Expr) -> Run<Value> {
        self.step(frame, 0, expr.span)?;
        Ok(match &expr.kind {
            ExprKind::Int(value) => Value::Int(*value),
            ExprKind::Float(value) => Value::Float(round_float(*value, expr.ty)),
            ExprKind::Decimal(digits, scale) => Value::Decimal(*digits, *scale),
            ExprKind::Bool(value) => Value::Bool(*value),
            ExprKind::Str(text) => Value::text(text.as_str()),
            ExprKind::Local(local) => frame.values[local.0].clone(),
            ExprKind::Take(local) => std::mem::replace(&mut frame.values[local.0], Value::Nothing),
            ExprKind::Do(statements, value) => {
                self.run_block(frame, statements)?;
                self.run_expr(frame, value)?
            }
            ExprKind::Not(operand) => Value::Bool(!self.run_expr(frame, operand)?.bool()),
            ExprKind::And(lhs, rhs) => {
                let is_true = self.run_expr(frame, lhs)?.bool();
                Value::Bool(is_true && self.run_expr(frame, rhs)?.bool())
            }
            ExprKind::Or(lhs, rhs) => {
                let is_true = self.run_expr(frame, lhs)?.bool();
                Value::Bool(is_true || self.run_expr(frame, rhs)?.bool())
            }
            ExprKind::Call(id, args) => {
                let args = self.run_all(frame, args)?;
                self.run_call(frame, *id, args, expr.span)?
            }
            ExprKind::Neg(..)
            | ExprKind::Arith(..)
            | ExprKind::Quotient(..)
            | ExprKind::Compare(..)
            | ExprKind::Convert(_)
            | ExprKind::ToString(_) => self.run_number(frame, expr)?,
            _ => self.run_collection(frame, expr)?,
        })
    }

    fn run_number(&mut self, frame: &mut Frame, expr: &hir::Expr) -> Run<Value> {
        let span = expr.span;
        Ok(match &expr.kind {
            ExprKind::Neg(operand) => match (self.run_expr(frame, operand)?, expr.ty) {
                (Value::Int(value), Type::Int(int)) => {
                    match int_arith(ArithOp::Sub, 0, value, int) {
                        Ok(value) => Value::Int(value),
                        Err(message) => return frame.error(span, message),
                    }
                }
                (value, _) => Value::Float(-value.float()),
            },
            ExprKind::Arith(op, lhs, rhs) => {
                let left = self.run_expr(frame, lhs)?;
                let right = self.run_expr(frame, rhs)?;
                match expr.ty {
                    Type::Int(int) => match int_arith(*op, left.int(), right.int(), int) {
                        Ok(value) => Value::Int(value),
                        Err(message) => return frame.error(span, message),
                    },
                    ty => {
                        let value = float_arith(*op, left.float(), right.float());
                        Value::Float(round_float(value, ty))
                    }
                }
            }
            ExprKind::Quotient(lhs, rhs) => {
                let left = self.run_expr(frame, lhs)?;
                let right = self.run_expr(frame, rhs)?;
                if matches!(right, Value::Int(0)) {
                    return frame.error(span, DIVISION);
                }
                Value::Float(to_float(&left, lhs.ty) / to_float(&right, rhs.ty))
            }
            ExprKind::Compare(op, lhs, rhs) => {
                let left = self.run_expr(frame, lhs)?;
                let right = self.run_expr(frame, rhs)?;
                Value::Bool(match op {
                    CompareOp::Eq => equal(&left, &right),
                    CompareOp::Ne => !equal(&left, &right),
                    _ => is_true(*op, order(&left, &right, lhs.ty)),
                })
            }
            ExprKind::Convert(operand) => {
                let value = self.run_expr(frame, operand)?;
                match self.convert_value(&value, operand.ty, expr.ty) {
                    Some(value) => value,
                    None if expr.ty == Type::Char => return frame.error(span, NO_CHAR),
                    None => {
                        self.module = frame.module;
                        let name = self.show(expr.ty);
                        return frame.error(span, format!("value does not fit in `{name}`"));
                    }
                }
            }
            ExprKind::ToString(operand) => match self.run_expr(frame, operand)? {
                Value::Int(value) if matches!(operand.ty, Type::Int(int) if !int.signed) => {
                    Value::text((value as u128).to_string())
                }
                Value::Int(value) if operand.ty == Type::Char => {
                    let c = u32::try_from(value).ok().and_then(char::from_u32);
                    Value::text(c.unwrap_or_default().to_string())
                }
                Value::Int(value) => Value::text(value.to_string()),
                Value::Bool(value) => Value::text(value.to_string()),
                text => text,
            },
            _ => unreachable!("only called for these"),
        })
    }

    fn convert_value(&self, value: &Value, from: Type, to: Type) -> Option<Value> {
        if to == Type::Char {
            let number = u32::try_from(value.int()).ok()?;
            return char::from_u32(number).map(|_| value.clone());
        }
        let from = if from == Type::Char {
            Type::unsigned(32)
        } else {
            from
        };
        let (Type::Int(int), value) = (to, value) else {
            // Whole numbers of 32 bits are rounded only once.
            let found = match (value, from) {
                (Value::Int(value), Type::Int(source)) if to == Type::Float(32) => {
                    f64::from(if source.signed {
                        *value as f32
                    } else {
                        *value as u128 as f32
                    })
                }
                _ => round_float(to_float(value, from), to),
            };
            return Some(Value::Float(found));
        };
        let is_wide = int.bits == 128 && !int.signed;
        match (value, from) {
            (Value::Int(value), Type::Int(source)) => {
                let is_wide_source = source.bits == 128 && !source.signed;
                let fits = match (is_wide_source, is_wide) {
                    (true, true) => true,
                    // It does not even fit in an `i128`.
                    (true, false) => *value >= 0 && fit(Some(*value), int).is_some(),
                    (false, true) => *value >= 0,
                    (false, false) => fit(Some(*value), int).is_some(),
                };
                fits.then_some(Value::Int(*value))
            }
            _ => {
                let whole = value.float().trunc();
                let bits = int.bits as i32 - i32::from(int.signed);
                let fits = whole >= int.min() as f64 && whole < 2f64.powi(bits);
                let found = if is_wide {
                    whole as u128 as i128
                } else {
                    whole as i128
                };
                fits.then_some(Value::Int(found))
            }
        }
    }

    fn run_collection(&mut self, frame: &mut Frame, expr: &hir::Expr) -> Run<Value> {
        let span = expr.span;
        Ok(match &expr.kind {
            ExprKind::Struct(fields) => {
                let Type::Struct(id) = expr.ty else {
                    unreachable!("`check_can_run` rejects objects");
                };
                let count = self.structs[id.0].lower().fields.len();
                let mut values = vec![Value::Nothing; count];
                for (index, value) in fields {
                    values[*index] = self.run_expr(frame, value)?;
                }
                Value::list(values)
            }
            ExprKind::List(values) | ExprKind::Array(values) => {
                Value::list(self.run_all(frame, values)?)
            }
            ExprKind::Repeat(value) => {
                let Type::Array(id) = expr.ty else {
                    unreachable!("only arrays are made this way");
                };
                let count = self.arrays[id.0].1 as usize;
                let value = self.run_expr(frame, value)?;
                self.step(frame, count, span)?;
                Value::list(vec![value; count])
            }
            ExprKind::Map(pairs) => {
                let mut entries = Vec::new();
                for (key, value) in pairs {
                    let key = self.run_expr(frame, key)?;
                    let value = self.run_expr(frame, value)?;
                    self.step(frame, entries.len(), span)?;
                    set_key(&mut entries, key, value);
                }
                Value::Map(Rc::new(entries))
            }
            ExprKind::Field(base, index) => self.run_expr(frame, base)?.elements()[*index].clone(),
            ExprKind::Element(base, index) => {
                let base = self.run_expr(frame, base)?;
                let at = self.run_index(frame, index)?;
                let found = match &base {
                    Value::Str(text) => {
                        self.step(frame, text.len(), span)?;
                        let place = position(at, index.from_end, text.chars().count());
                        let found = place.and_then(|place| text.chars().nth(place));
                        found.map(|found| Value::text(found.to_string()))
                    }
                    list => {
                        let values = list.elements();
                        let place = position(at, index.from_end, values.len());
                        place.map(|place| values[place].clone())
                    }
                };
                match found {
                    Some(found) => found,
                    None => return frame.error(index.value.span, OUT_OF_RANGE),
                }
            }
            ExprKind::AtKey(map, key) => {
                let map = self.run_expr(frame, map)?;
                let wanted = self.run_expr(frame, key)?;
                self.step(frame, map.entries().len(), span)?;
                match find(map.entries(), &wanted) {
                    Some(index) => map.entries()[index].1.clone(),
                    None => return frame.error(key.span, NO_KEY),
                }
            }
            ExprKind::HasKey(map, key) => {
                let map = self.run_expr(frame, map)?;
                let key = self.run_expr(frame, key)?;
                self.step(frame, map.entries().len(), span)?;
                Value::Bool(find(map.entries(), &key).is_some())
            }
            ExprKind::Get {
                map,
                key,
                otherwise,
            } => {
                let map = self.run_expr(frame, map)?;
                let key = self.run_expr(frame, key)?;
                let other = self.run_expr(frame, otherwise)?;
                self.step(frame, map.entries().len(), span)?;
                let found = find(map.entries(), &key);
                found.map_or(other, |index| map.entries()[index].1.clone())
            }
            ExprKind::Entries(map, part) => {
                let map = self.run_expr(frame, map)?;
                self.step(frame, map.entries().len(), span)?;
                let parts = map.entries().iter().map(|(key, value)| match part {
                    MapPart::Keys => key.clone(),
                    MapPart::Values => value.clone(),
                });
                Value::list(parts.collect())
            }
            ExprKind::Slice { list, start, end } => {
                self.run_slice(frame, list, [start.as_ref(), end.as_ref()], span)?
            }
            ExprKind::Find(list, item) => {
                let list = self.run_expr(frame, list)?;
                let item = self.run_expr(frame, item)?;
                self.step(frame, list.elements().len(), span)?;
                let mut values = list.elements().iter();
                let found = values.position(|value| equal(value, &item.elements()[0]));
                Value::Int(found.map_or(-1, |found| found as i128))
            }
            ExprKind::Change {
                local,
                path,
                change,
            } => self.run_change(frame, *local, path, change, span)?,
            ExprKind::Length(base) => {
                let length = match (self.run_expr(frame, base)?, base.ty) {
                    (_, Type::Array(id)) => self.arrays[id.0].1 as usize,
                    (Value::Str(text), _) => {
                        self.step(frame, text.len(), span)?;
                        text.chars().count()
                    }
                    (Value::Map(entries), _) => entries.len(),
                    (list, _) => list.elements().len(),
                };
                Value::Int(length as i128)
            }
            ExprKind::Times(list, count) => {
                let list = self.run_expr(frame, list)?;
                let count = self.run_expr(frame, count)?.int().max(0);
                let values = list.elements();
                let total = usize::try_from(count).ok();
                let total = total.and_then(|count| count.checked_mul(values.len()));
                self.step(frame, total.unwrap_or(usize::MAX >> 1), span)?;
                let copies = std::iter::repeat_n(values, count as usize);
                Value::list(copies.flat_map(|values| values.iter().cloned()).collect())
            }
            ExprKind::Concat(parts) => {
                let parts = self.run_all(frame, parts)?;
                if expr.ty == Type::String {
                    let length = parts.iter().map(|part| part.str().len()).sum();
                    self.step(frame, length, span)?;
                    let text: String = parts.iter().map(|part| &**part.str()).collect();
                    Value::text(text)
                } else {
                    let length = parts.iter().map(|part| part.elements().len()).sum();
                    self.step(frame, length, span)?;
                    let values = parts
                        .iter()
                        .flat_map(|part| part.elements().iter().cloned());
                    Value::list(values.collect())
                }
            }
            _ => unreachable!("`check_can_run` rejects the others"),
        })
    }

    fn run_slice(
        &mut self,
        frame: &mut Frame,
        list: &hir::Expr,
        ends: [Option<&Index>; 2],
        span: Span,
    ) -> Run<Value> {
        let list = self.run_expr(frame, list)?;
        let length = match &list {
            Value::Str(text) => text.chars().count(),
            list => list.elements().len(),
        };
        let mut places = [0, length];
        let mut found = [None, None];
        for (found, end) in found.iter_mut().zip(ends) {
            if let Some(end) = end {
                *found = Some((self.run_index(frame, end)?, end));
            }
        }
        for (place, found) in places.iter_mut().zip(&found) {
            let Some((at, end)) = found else {
                continue;
            };
            *place = if end.from_end {
                let at = if *at < 0 { at + length as i128 } else { *at };
                at.clamp(0, length as i128) as usize
            } else {
                match usize::try_from(*at).ok().filter(|at| *at <= length) {
                    Some(at) => at,
                    None => return frame.error(end.value.span, OUT_OF_RANGE),
                }
            };
        }
        let [first, last] = places;
        if first > last {
            if let Some((_, start)) = found[0].filter(|(_, start)| !start.from_end) {
                return frame.error(start.value.span, OUT_OF_RANGE);
            }
        }
        let count = last.saturating_sub(first);
        self.step(frame, count, span)?;
        Ok(match &list {
            Value::Str(text) => {
                let part: String = text.chars().skip(first).take(count).collect();
                Value::text(part)
            }
            list => Value::list(list.elements()[first..first + count].to_vec()),
        })
    }

    fn run_change(
        &mut self,
        frame: &mut Frame,
        local: LocalId,
        path: &[Step],
        change: &ListChange,
        span: Span,
    ) -> Run<Value> {
        let path = self.run_path(frame, path)?;
        let mut at = None;
        let mut value = Value::Nothing;
        match change {
            ListChange::Insert(index, new) => {
                at = Some((self.run_index(frame, index)?, index));
                value = self.run_expr(frame, new)?;
            }
            ListChange::Pop(Some(index)) => at = Some((self.run_index(frame, index)?, index)),
            ListChange::Remove(other) => {
                value = self.run_expr(frame, other)?.elements()[0].clone();
            }
            ListChange::RemoveKey(key) => value = self.run_expr(frame, key)?,
            _ => {}
        }
        let module = frame.module;
        let error = |span, message: &str| {
            Err(Stop::Error {
                module,
                span,
                message: message.to_string(),
            })
        };
        let part = self.part_at(frame, local, path)?;
        let count;
        let mut result = Value::Nothing;
        match part {
            Value::Map(entries) => {
                count = entries.len();
                let entries = own(entries, &mut self.steps);
                match change {
                    ListChange::RemoveKey(key) => match find(entries, &value) {
                        Some(index) => {
                            entries.remove(index);
                        }
                        None => return error(key.span, NO_KEY),
                    },
                    _ => entries.clear(),
                }
            }
            Value::List(values) => {
                count = values.len();
                let values = own(values, &mut self.steps);
                match change {
                    ListChange::Insert(..) => {
                        let (at, index) = at.expect("it was evaluated");
                        // Also after the last one, and as in Python at an end if outside.
                        let length = count as i128;
                        let place = if index.from_end {
                            let at = if at < 0 { at + length } else { at };
                            at.clamp(0, length)
                        } else if (0..=length).contains(&at) {
                            at
                        } else {
                            return error(index.value.span, OUT_OF_RANGE);
                        };
                        values.insert(place as usize, value);
                    }
                    ListChange::Pop(_) if count == 0 && at.is_none() => {
                        return error(span, "cannot take an element from an empty list");
                    }
                    ListChange::Pop(_) => {
                        let place = match at {
                            Some((at, index)) => match position(at, index.from_end, count) {
                                Some(place) => place,
                                None => return error(index.value.span, OUT_OF_RANGE),
                            },
                            None => count - 1,
                        };
                        result = values.remove(place);
                    }
                    ListChange::Remove(_) => {
                        match values.iter().position(|other| equal(other, &value)) {
                            Some(place) => {
                                values.remove(place);
                            }
                            None => return error(span, "the list does not have this value"),
                        }
                    }
                    ListChange::Sort => values.sort_by(sorted_order),
                    ListChange::Reverse => values.reverse(),
                    ListChange::Clear | ListChange::RemoveKey(_) => values.clear(),
                }
            }
            _ => unreachable!("the types were checked"),
        }
        let count = match change {
            ListChange::Sort => count * (usize::BITS - count.leading_zeros()) as usize,
            _ => count,
        };
        self.step(frame, count, span)?;
        Ok(result)
    }

    // Results

    /// A value as an expression that is the same in every place.
    pub(super) fn literal(&self, value: &Value, ty: Type, span: Span) -> hir::Expr {
        let kind = match (value, ty) {
            (Value::Int(value), _) => ExprKind::Int(*value),
            (Value::Float(value), _) => ExprKind::Float(*value),
            (Value::Decimal(digits, scale), _) => ExprKind::Decimal(*digits, *scale),
            (Value::Bool(value), _) => ExprKind::Bool(*value),
            (Value::Str(text), _) => ExprKind::Str(text.to_string()),
            (Value::List(values), Type::Struct(id)) => {
                let fields = self.structs[id.0].lower().fields;
                let values = values.iter().zip(fields).enumerate();
                let values = values.filter(|(_, (value, _))| !matches!(value, Value::Nothing));
                let values =
                    values.map(|(index, (value, ty))| (index, self.literal(value, ty, span)));
                ExprKind::Struct(values.collect())
            }
            (Value::List(values), Type::Array(id)) => {
                let element = self.arrays[id.0].0;
                if values.len() > 1 && all_equal(values) {
                    ExprKind::Repeat(Box::new(self.literal(&values[0], element, span)))
                } else {
                    let values = values.iter();
                    ExprKind::Array(values.map(|v| self.literal(v, element, span)).collect())
                }
            }
            (Value::List(values), Type::List(id)) => {
                let element = self.lists[id.0];
                let values = values.iter();
                ExprKind::List(values.map(|v| self.literal(v, element, span)).collect())
            }
            (Value::Map(entries), Type::Map(id)) => {
                let (key, value) = self.maps[id.0];
                let entries = entries
                    .iter()
                    .map(|(k, v)| (self.literal(k, key, span), self.literal(v, value, span)));
                ExprKind::Map(entries.collect())
            }
            _ => unreachable!("only values of types that a constant can have are kept"),
        };
        hir::Expr { kind, ty, span }
    }

    // What can run

    /// Whether values of a type can exist while compiling.
    fn can_be_known(&self, ty: Type) -> bool {
        match ty {
            Type::Int(_)
            | Type::Float(_)
            | Type::Decimal
            | Type::Bool
            | Type::Char
            | Type::String
            | Type::Void => true,
            Type::Struct(id) => {
                let mut fields = self.structs[id.0].fields.iter();
                fields.all(|field| field.ty.is_none_or(|ty| self.can_be_known(ty)))
            }
            // Those that lead back to themselves do it through a list.
            Type::List(id) => self.is_known_element(self.lists[id.0]),
            Type::Map(id) => self.is_known_element(self.maps[id.0].1),
            Type::Array(id) => self.can_be_known(self.arrays[id.0].0),
            _ => false,
        }
    }

    fn is_known_element(&self, ty: Type) -> bool {
        // What is inside a struct is seen where its fields are used.
        matches!(ty, Type::Struct(_)) || self.can_be_known(ty)
    }

    /// Checks that nothing in the body of a function, or in the value of a constant, needs the
    /// program to run.
    pub(super) fn check_can_run(
        &self,
        body: &[Stmt],
        value: Option<&hir::Expr>,
        locals: &[hir::Local],
    ) -> Result<(), Diagnostic> {
        if let Some(value) = value {
            self.check_known_expr(value, locals)?;
        }
        for statement in body {
            let what = match statement {
                Stmt::Try { body, .. } => Some(("`try`", body)),
                Stmt::Finally { body, .. } => Some(("`finally` or `defer`", body)),
                _ => None,
            };
            if let Some((what, body)) = what {
                // The first place in it that has one.
                let span = body
                    .iter()
                    .flat_map(Stmt::exprs)
                    .next()
                    .map(|expr| expr.span);
                let message = format!("{what} cannot run while compiling");
                return Err(Diagnostic::error(span.unwrap_or(Span::new(0, 0)), message));
            }
            for expr in statement.exprs() {
                self.check_known_expr(expr, locals)?;
            }
            for block in statement.blocks() {
                self.check_can_run(block, None, locals)?;
            }
        }
        Ok(())
    }

    fn check_known_expr(&self, expr: &hir::Expr, locals: &[hir::Local]) -> Result<(), Diagnostic> {
        let cannot = |what: &str| {
            let message = format!("{what} cannot run while compiling");
            Err(Diagnostic::error(expr.span, message))
        };
        match &expr.kind {
            ExprKind::Local(local) | ExprKind::Take(local) if locals[local.0].global.is_some() => {
                let name = &locals[local.0].name;
                let message = format!(
                    "`{name}` is a variable outside functions, which has no value while compiling"
                );
                return Err(Diagnostic::error(expr.span, message)
                    .with_help("give it to the function, or make it a `const`"));
            }
            ExprKind::Call(id, _) | ExprKind::Async(id, _) => {
                let body = self.bodies[id.0];
                if !body.function.is_const {
                    let name = &body.function.name.text;
                    let message =
                        format!("`{name}` is not a `const fn`, so it cannot run while compiling");
                    let error = Diagnostic::error(expr.span, message);
                    let is_library = self.modules[body.module].name.starts_with("std.");
                    return Err(if is_library {
                        error
                    } else {
                        error.with_help(format!("declare it as `const fn {name}`"))
                    });
                }
                if matches!(expr.kind, ExprKind::Async(..)) {
                    return cannot("`async`");
                }
            }
            ExprKind::Print(_, true) => return cannot("`println`"),
            ExprKind::Print(_, false) => return cannot("`print`"),
            ExprKind::Assert(..) => return cannot("`assert`"),
            ExprKind::Neg(value) | ExprKind::Convert(value) | ExprKind::Arith(_, value, _)
                if value.ty == Type::Decimal || expr.ty == Type::Decimal =>
            {
                return cannot("calculating with a `decimal`");
            }
            ExprKind::Compare(op, lhs, _)
                if lhs.ty == Type::Decimal && !matches!(op, CompareOp::Eq | CompareOp::Ne) =>
            {
                return cannot("comparing the order of a `decimal`");
            }
            ExprKind::Convert(value) if value.ty == Type::String => {
                return cannot("turning text into a number");
            }
            ExprKind::ToString(value)
                if !matches!(
                    value.ty,
                    Type::Int(_) | Type::Bool | Type::Char | Type::String
                ) =>
            {
                let ty = self.show(value.ty);
                return cannot(&format!("turning a `{ty}` into text"));
            }
            // The library of each system rounds these in its own way.
            ExprKind::Arith(ArithOp::Pow, ..) if matches!(expr.ty, Type::Float(_)) => {
                return cannot("`**` with a `float`");
            }
            ExprKind::Compare(op, lhs, _)
                if matches!(lhs.ty, Type::Struct(_) | Type::List(_))
                    && !matches!(op, CompareOp::Eq | CompareOp::Ne) =>
            {
                return cannot("comparing the order of tuples");
            }
            ExprKind::Change {
                change,
                local,
                path,
            } if matches!(**change, ListChange::Sort) => {
                let list = self.type_at(locals[local.0].ty, path);
                let is_simple = |ty: Type| {
                    matches!(
                        ty,
                        Type::Int(_) | Type::Float(_) | Type::Char | Type::String
                    )
                };
                if !list.is_some_and(is_simple) {
                    return cannot("sorting anything but numbers and strings");
                }
            }
            ExprKind::Deref(_)
            | ExprKind::Null
            | ExprKind::Address(..)
            | ExprKind::Memory(..)
            | ExprKind::Asm(_)
            | ExprKind::Offset(..)
            | ExprKind::View { .. }
            | ExprKind::Bytes(_)
            | ExprKind::CallPointer(..)
            | ExprKind::FunctionAddress(_)
            | ExprKind::Sync(..)
            | ExprKind::Next(..)
            | ExprKind::ToAny(_)
            | ExprKind::NotNull(_)
            | ExprKind::IsError(..)
            | ExprKind::ErrorValue(_) => {
                // What is inside may say more.
                for child in expr.children() {
                    self.check_known_expr(child, locals)?;
                }
                if self.can_be_known(expr.ty) {
                    let ty = self.show(expr.ty);
                    return cannot(&format!("this use of `{ty}`"));
                }
            }
            _ => {}
        }
        if let ExprKind::Do(statements, _) = &expr.kind {
            self.check_can_run(statements, None, locals)?;
        }
        for child in expr.children() {
            self.check_known_expr(child, locals)?;
        }
        if !self.can_be_known(expr.ty) {
            let ty = self.show(expr.ty);
            return Err(Diagnostic::error(expr.span, format!("a `{ty}` cannot exist while compiling"))
                .with_help("numbers, `bool`, strings, and tuples, structs, enums, lists, maps and arrays of them can"));
        }
        Ok(())
    }

    /// The type of the elements of the list that a path leads to.
    fn type_at(&self, mut ty: Type, path: &[Step]) -> Option<Type> {
        for step in path {
            ty = match (step, ty) {
                (Step::Field(index), Type::Struct(id)) => {
                    *self.structs[id.0].lower().fields.get(*index)?
                }
                (Step::Key(_), Type::Map(id)) => self.maps[id.0].1,
                (Step::Index(_), ty) => self.elements_of(ty)?,
                _ => return None,
            };
        }
        self.elements_of(ty)
    }
}

/// The loop that a jump leaves is one less far away in the one around it.
fn outer(flow: Flow) -> Flow {
    match flow {
        Flow::Break(depth) => Flow::Break(depth - 1),
        Flow::Continue(depth) => Flow::Continue(depth - 1),
        flow => flow,
    }
}

fn to_float(value: &Value, ty: Type) -> f64 {
    match (value, ty) {
        (Value::Int(value), Type::Int(int)) if !int.signed => *value as u128 as f64,
        (Value::Int(value), _) => *value as f64,
        (value, _) => value.float(),
    }
}

/// As the program sorts: NaN comes last.
fn sorted_order(left: &Value, right: &Value) -> Ordering {
    match (left, right) {
        (Value::Float(left), Value::Float(right)) => left
            .partial_cmp(right)
            .unwrap_or_else(|| left.is_nan().cmp(&right.is_nan())),
        (Value::Int(left), Value::Int(right)) => left.cmp(right),
        (Value::Str(left), Value::Str(right)) => left.as_bytes().cmp(right.as_bytes()),
        _ => unreachable!("`check_can_run` rejects the others"),
    }
}
