//! Writes the values of a program as the other level does. What is the same at both stays as the
//! file has it, with its line breaks and comments.

use isimud_ast::{
    Arg, BinaryOp, Case, Clause, Expr, ExprKind, Name, Pattern, Stmt, TemplatePart, TypeRef,
    UnaryOp,
};
use isimud_lexer::TokenKind;
use isimud_sema::hir::Guest;
use isimud_sema::{Kind, Known, Place, STRING_METHODS};

use crate::bounds::is_range;
use crate::{Converter, Step, walk};

/// How tight what is written binds. Larger is tighter.
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub enum Tight {
    Loose,
    Or,
    And,
    /// `not x`, which binds less than a comparison.
    Not,
    Comparison,
    BitOr,
    BitXor,
    BitAnd,
    Shift,
    Sum,
    Product,
    As,
    Unary,
    Whole,
}

#[derive(Clone, Debug)]
pub struct Written {
    pub text: String,
    pub tight: Tight,
}

impl Written {
    fn whole(text: String) -> Self {
        Self {
            text,
            tight: Tight::Whole,
        }
    }

    fn new(text: String, tight: Tight) -> Self {
        Self { text, tight }
    }

    /// In parentheses if it binds less than this.
    fn at(self, tight: Tight) -> String {
        if self.tight < tight {
            format!("({})", self.text)
        } else {
            self.text
        }
    }
}

/// The types that a call of their name converts to, at the high and medium levels.
fn is_number_type(name: &str) -> bool {
    matches!(
        name,
        "int"
            | "uint"
            | "float"
            | "decimal"
            | "i8"
            | "i16"
            | "i32"
            | "i64"
            | "i128"
            | "u8"
            | "u16"
            | "u32"
            | "u64"
            | "u128"
            | "f32"
            | "f64"
            | "char"
    )
}

/// A part of the file and what takes its place.
pub type Piece = (usize, usize, String);

impl<'a> Converter<'a> {
    pub fn known(&self, value: &Expr) -> Option<&'a Known> {
        let place = (value.span.start, value.span.end);
        if let Some(found) = self.facts.types.get(&place) {
            return found.first();
        }
        self.facts.variables.get(&place)?.types.first()
    }

    pub fn type_of(&self, value: &Expr) -> Option<Kind> {
        self.known(value).map(|known| known.kind)
    }

    pub fn kind_at(&self, place: Place) -> Option<Kind> {
        let of_variable = self.facts.variables.get(&place).map(|found| &found.types);
        let types = self.facts.types.get(&place).or(of_variable)?;
        types.first().map(|known| known.kind)
    }

    /// The place without the parentheses around the whole value.
    fn bare(&self, value: &Expr) -> Place {
        let (mut first, mut last) = (
            self.source.index(value.span.start),
            self.source.index(value.span.end.max(1) - 1),
        );
        if self.source.start(last) >= value.span.end {
            last -= 1;
        }
        while first < last
            && *self.source.kind(first) == TokenKind::LParen
            && self.source.closing(first) == last
        {
            // The parentheses of a tuple are its own.
            if matches!(value.kind, ExprKind::Tuple(_)) && !self.is_wrapped(first + 1, last - 1) {
                break;
            }
            first += 1;
            last -= 1;
        }
        (self.source.start(first), self.source.end(last))
    }

    fn is_wrapped(&self, first: usize, last: usize) -> bool {
        first < last
            && *self.source.kind(first) == TokenKind::LParen
            && self.source.closing(first) == last
    }

    fn is_bracketed(&self, value: &Expr) -> bool {
        self.bare(value) != (value.span.start, value.span.end)
    }

    /// How tight a value binds in the file.
    fn tight(&self, value: &Expr) -> Tight {
        if self.is_bracketed(value) {
            return Tight::Whole;
        }
        let is_high = self.source.step == Step::HighToMedium;
        match &value.kind {
            ExprKind::Conditional { .. } | ExprKind::Match { .. } | ExprKind::Function(_) => {
                Tight::Loose
            }
            ExprKind::Unary {
                op: UnaryOp::Not, ..
            } if is_high => Tight::Not,
            ExprKind::Unary { .. } => Tight::Unary,
            ExprKind::Binary { op, .. } => of_operator(*op),
            ExprKind::Chain { .. } => Tight::Comparison,
            ExprKind::Convert {
                is_parse: false, ..
            } => Tight::As,
            ExprKind::Method { base, args, .. } if self.is_in(value, base, args) => {
                Tight::Comparison
            }
            ExprKind::Call { path, args, .. } if self.is_in_path(value, path, args) => {
                Tight::Comparison
            }
            _ => Tight::Whole,
        }
    }

    /// Whether this is an `item in items`, which the tree has as a call.
    fn is_in(&self, value: &Expr, base: &Expr, args: &[Arg]) -> bool {
        args.len() == 1 && value.span.start < base.span.start && {
            args[0].value.span.end <= base.span.start
        }
    }

    fn is_in_path(&self, value: &Expr, path: &[Name], args: &[Arg]) -> bool {
        let first = path.first().map(|name| name.span.start);
        args.len() == 1
            && first
                .is_some_and(|first| value.span.start < first && args[0].value.span.end <= first)
    }

    /// The text of a part of the file where these pieces took the place of what was there.
    pub fn pieces(&self, place: Place, mut pieces: Vec<Piece>) -> String {
        pieces.sort_by_key(|(start, end, _)| (*start, *end));
        let mut out = String::new();
        let mut at = place.0;
        for (start, end, text) in pieces {
            if start >= at {
                out.push_str(&self.source.part(at, start));
                out.push_str(&text);
                at = end;
            }
        }
        if at < place.1 {
            out.push_str(&self.source.part(at, place.1));
        }
        out
    }

    /// Writes a value that nothing around it can pull apart.
    pub fn free(&mut self, value: &'a Expr) -> String {
        self.converted(value).text
    }

    /// Writes a value where only what binds at least so tight can be.
    pub fn at(&mut self, value: &'a Expr, tight: Tight) -> String {
        let was = self.tight(value);
        let written = self.converted(value);
        // It had its place already, so that only what now binds less needs parentheses.
        if written.tight < was {
            written.at(tight)
        } else {
            written.text
        }
    }

    /// The same with the conversions that the high level does by itself.
    fn converted(&mut self, value: &'a Expr) -> Written {
        let written = self.value(value);
        if self.source.step != Step::HighToMedium {
            return written;
        }
        let place = (value.span.start, value.span.end);
        let Some(to) = self.facts.conversions.get(&place).and_then(|to| to.first()) else {
            return written;
        };
        let Some(name) = &to.text else {
            return written;
        };
        if let Some(number) = whole_number(value) {
            // A number that is written fits any type.
            let is_float = to.kind == Kind::Float;
            let text = if is_float {
                format!("{number}.0")
            } else {
                number
            };
            return Written::new(text, written.tight);
        }
        Written::whole(format!("{name}({})", written.text))
    }

    /// Writes a value as the one of an `if`, where the high level takes any type.
    pub fn condition(&mut self, value: &'a Expr) -> String {
        self.truth(value, false).text
    }

    fn truth(&mut self, value: &'a Expr, is_negated: bool) -> Written {
        let is_high = self.source.step == Step::HighToMedium;
        let kind = self.type_of(value).filter(|_| is_high);
        let compared = |to: &str| {
            let op = if is_negated { "==" } else { "!=" };
            format!(" {op} {to}")
        };
        let end = match kind {
            Some(Kind::Int) => compared("0"),
            Some(Kind::Float) => compared("0.0"),
            Some(Kind::Decimal) => compared("0"),
            Some(Kind::String) => compared("\"\""),
            Some(Kind::Optional) => compared("null"),
            Some(Kind::List | Kind::Map) => {
                let op = if is_negated { "==" } else { ">" };
                let written = self.value(value).text;
                return Written::new(format!("len({written}) {op} 0"), Tight::Comparison);
            }
            _ => {
                let written = self.value(value);
                if !is_negated {
                    return written;
                }
                return if self.source.step == Step::MediumToHigh {
                    let text = written.at(Tight::Not);
                    Written::new(format!("not {text}"), Tight::Not)
                } else {
                    Written::new(format!("!{}", written.at(Tight::Unary)), Tight::Unary)
                };
            }
        };
        let text = self.value(value).at(Tight::BitOr);
        Written::new(text + &end, Tight::Comparison)
    }

    fn value(&mut self, value: &'a Expr) -> Written {
        let whole = (value.span.start, value.span.end);
        let bare = self.bare(value);
        let written = self.inner(value, bare);
        if bare == whole {
            return written;
        }
        Written::whole(self.pieces(whole, vec![(bare.0, bare.1, written.text)]))
    }

    fn inner(&mut self, value: &'a Expr, place: Place) -> Written {
        let step = self.source.step;
        let tight = {
            let bare = self.tight(value);
            if place == (value.span.start, value.span.end) {
                bare
            } else {
                self.tight_inside(value)
            }
        };
        match &value.kind {
            ExprKind::Int(_)
            | ExprKind::Unary {
                op: UnaryOp::Neg, ..
            } if self.must_be_cast(value) => {
                let text = self.source.part(place.0, place.1);
                return Written::new(format!("{text} as i64"), Tight::As);
            }
            ExprKind::Null | ExprKind::Int(_) | ExprKind::Bool(_) | ExprKind::Name(_) => {}
            ExprKind::Bytes(_) => self.stop(value.span, "bytes are only at the low level", None),
            ExprKind::Unary { op, operand } => return self.unary(*op, operand, place),
            ExprKind::Binary { op, lhs, rhs } => {
                return self.binary(*op, lhs, rhs, value, place, tight);
            }
            ExprKind::Chain { first, rest } => return self.chain(first, rest, value),
            ExprKind::Call {
                path, callee, args, ..
            } => {
                if let Some(written) = self.call(value, path, callee, args, place) {
                    return written;
                }
            }
            ExprKind::Method {
                base, name, args, ..
            } => {
                let base_place = (base.span.start, base.span.end);
                if self.is_in(value, base, args) {
                    return self.contains(&args[0].value, Some(base), base_place, false);
                }
                if let Some(written) = self.method(value, base_place, Some(base), name, args) {
                    return written;
                }
            }
            ExprKind::Index { base, index } if step == Step::HighToMedium => {
                return self.index(value, base, index, place);
            }
            ExprKind::Slice {
                base,
                start,
                end,
                step: by,
            } => {
                if let Some(written) =
                    self.slice(value, base, start.as_deref(), end.as_deref(), by.as_deref())
                {
                    return written;
                }
            }
            ExprKind::Conditional {
                condition,
                value: first,
                otherwise,
            } => {
                let pieces = vec![
                    piece(first, self.at(first, Tight::Or)),
                    piece(condition, {
                        let written = self.truth(condition, false);
                        written.at(Tight::Or)
                    }),
                    piece(otherwise, self.at(otherwise, Tight::Loose)),
                ];
                return Written::new(self.pieces(place, pieces), Tight::Loose);
            }
            ExprKind::Match {
                subject,
                cases,
                otherwise,
            } => {
                let last = otherwise.as_ref().map(|block| match &block.statements[0] {
                    Stmt::Expr(value) => value,
                    _ => unreachable!("a `match` that gives a value has only values"),
                });
                return Written::new(self.choice(subject, cases, last, place), Tight::Loose);
            }
            ExprKind::Comprehension {
                key,
                value: item,
                clauses,
            } => {
                let mut pieces = Vec::new();
                if let Some(key) = key {
                    pieces.push(piece(key, self.free(key)));
                }
                pieces.push(piece(item, self.free(item)));
                for clause in clauses {
                    self.clause(clause, &mut pieces);
                }
                let text = self.pieces(place, pieces);
                // One that is the only argument of a call has no brackets of its own.
                let is_open = !matches!(
                    self.source.kind(self.source.index(place.0)),
                    TokenKind::LBracket | TokenKind::LBrace
                );
                return Written::whole(if is_open && step == Step::HighToMedium {
                    format!("[{text}]")
                } else {
                    text
                });
            }
            ExprKind::Function(index) => return self.closure(*index, place),
            ExprKind::Tuple(values) => {
                let pieces = values.iter().map(|value| piece(value, self.free(value)));
                let pieces = pieces.collect();
                let text = self.pieces(place, pieces);
                let first = self.source.index(place.0);
                let is_whole = *self.source.kind(first) == TokenKind::LParen
                    && self.source.end(self.source.closing(first)) == place.1;
                return Written::whole(if is_whole { text } else { format!("({text})") });
            }
            ExprKind::Convert {
                value: from,
                ty,
                is_parse,
            } => {
                if step == Step::LowToMedium {
                    let to = self.low_type_text(ty);
                    if to == "int" && !is_parse && self.is_undecided(from) {
                        return self.value(from);
                    }
                    let text = self.free(from);
                    return Written::whole(format!("{to}({text})"));
                }
            }
            ExprKind::Template(parts) => {
                let mut pieces = Vec::new();
                for part in parts {
                    if let TemplatePart::Value(value) = part {
                        pieces.push(piece(value, self.free(value)));
                    }
                }
                return Written::whole(self.pieces(place, pieces));
            }
            _ => {}
        }
        if let (ExprKind::List(values), true) = (&value.kind, self.keeps_size(value)) {
            let mut pieces: Vec<_> = values
                .iter()
                .map(|value| piece(value, self.free(value)))
                .collect();
            // The others take the type of the first.
            let first = format!("i32({})", pieces[0].2);
            pieces[0].2 = first;
            return Written::whole(self.pieces(place, pieces));
        }
        let mut pieces = Vec::new();
        let has_base = matches!(
            value.kind,
            ExprKind::Field { .. } | ExprKind::Index { .. } | ExprKind::Slice { .. }
        );
        for (position, inside) in walk::inside(value).into_iter().enumerate() {
            let is_base = has_base && position == 0;
            let tight = if is_base { Tight::Whole } else { Tight::Loose };
            let before = self.is_decided;
            // A position has a type of its own.
            self.is_decided |= has_base && !is_base;
            pieces.push(piece(inside, self.at(inside, tight)));
            self.is_decided = before;
        }
        Written::new(self.pieces(place, pieces), tight)
    }

    /// Whether this is a list of numbers to keep as `i32`, which the low level chose.
    fn keeps_size(&self, value: &Expr) -> bool {
        let ExprKind::List(values) = &value.kind else {
            return false;
        };
        self.is_exact
            && self.source.step == Step::LowToMedium
            && !values.is_empty()
            && values.iter().all(|value| self.is_undecided(value))
    }

    /// How tight a value in parentheses binds inside them.
    fn tight_inside(&self, value: &Expr) -> Tight {
        match &value.kind {
            ExprKind::Binary { op, .. } => of_operator(*op),
            ExprKind::Convert {
                is_parse: false, ..
            } => Tight::As,
            ExprKind::Unary { .. } => Tight::Unary,
            _ => Tight::Whole,
        }
    }

    fn unary(&mut self, op: UnaryOp, operand: &'a Expr, place: Place) -> Written {
        match op {
            UnaryOp::Not => {
                // `item not in items` has no `not` before it.
                let negated = match &operand.kind {
                    ExprKind::Method { base, args, .. } if self.is_in(operand, base, args) => {
                        let base_place = (base.span.start, base.span.end);
                        Some((&args[0].value, Some(&**base), base_place))
                    }
                    ExprKind::Call { path, args, .. } if self.is_in_path(operand, path, args) => {
                        Some((&args[0].value, None, path_place(path)))
                    }
                    _ => None,
                };
                if let (Some((item, base, place)), false) = (negated, self.is_bracketed(operand)) {
                    return self.contains(item, base, place, true);
                }
                self.truth(operand, true)
            }
            UnaryOp::Deref | UnaryOp::Address => {
                let span = isimud_diagnostics::Span::new(place.0, place.1);
                self.stop(span, "pointers are only at the low level", None);
                Written::whole(String::new())
            }
            UnaryOp::Neg | UnaryOp::Flip | UnaryOp::Async | UnaryOp::Await => {
                let text = self.at(operand, Tight::Unary);
                let text = self.pieces(place, vec![piece(operand, text)]);
                Written::new(text, Tight::Unary)
            }
        }
    }

    /// `items.contains(item)`, for `item in items`.
    fn contains(
        &mut self,
        item: &'a Expr,
        base: Option<&'a Expr>,
        place: Place,
        is_negated: bool,
    ) -> Written {
        let kind = self.kind_at(place);
        if let Some(Kind::Guest(guest)) = kind {
            let not = if is_negated { "!" } else { "" };
            let is_python = guest == Guest::Python;
            let around = if is_python { Tight::Whole } else { Tight::Or };
            let base = match base {
                Some(base) => self.at(base, around),
                None => self.source.part(place.0, place.1),
            };
            let item = self.free(item);
            let text = if is_python {
                format!("{not}{base}.__contains__({item})")
            } else {
                let function = self.guest_function(guest, "", "has");
                format!("{not}{function}({base}, {item})")
            };
            let tight = if is_negated {
                Tight::Unary
            } else {
                Tight::Whole
            };
            return Written::new(text, tight);
        }
        let base = match base {
            Some(base) => self.at(base, Tight::Whole),
            None => self.source.part(place.0, place.1),
        };
        let item = self.free(item);
        let not = if is_negated { "!" } else { "" };
        let text = if kind == Some(Kind::String) {
            self.imports.insert("string");
            format!("{not}string.contains({base}, {item})")
        } else {
            format!("{not}{base}.contains({item})")
        };
        let tight = if is_negated {
            Tight::Unary
        } else {
            Tight::Whole
        };
        Written::new(text, tight)
    }

    fn binary(
        &mut self,
        op: BinaryOp,
        lhs: &'a Expr,
        rhs: &'a Expr,
        value: &'a Expr,
        place: Place,
        tight: Tight,
    ) -> Written {
        let step = self.source.step;
        let kinds = (self.type_of(lhs), self.type_of(rhs));
        let guest = [kinds.0, kinds.1].into_iter().flatten();
        let guest = guest.filter_map(Kind::guest).next();
        let function = match (step, op) {
            (Step::HighToMedium, BinaryOp::FloorDiv) => "floordiv",
            (Step::MediumToLow, BinaryOp::Pow) => "pow",
            _ => "",
        };
        if let (Some(guest), false) = (guest, function.is_empty()) {
            return self.guest_call(guest, "operator", function, &[lhs, rhs]);
        }
        let (left, right) = match (step, op) {
            (_, BinaryOp::And | BinaryOp::Or) => {
                let left = self.truth(lhs, false);
                let right = self.truth(rhs, false);
                let above = if op == BinaryOp::Or {
                    Tight::And
                } else {
                    Tight::Not
                };
                // The same operator on the left needs none.
                let same = of_operator(op);
                let is_same = left.tight == same;
                let left = if is_same { left.text } else { left.at(above) };
                (left, right.at(above))
            }
            (Step::HighToMedium, BinaryOp::Div) if kinds == (Some(Kind::Int), Some(Kind::Int)) => {
                (self.as_float(lhs), self.as_float(rhs))
            }
            (Step::HighToMedium, BinaryOp::Div)
                if kinds == (Some(Kind::Int), Some(Kind::Float)) =>
            {
                (self.as_float(lhs), self.at(rhs, Tight::Unary))
            }
            (Step::HighToMedium, BinaryOp::Div)
                if kinds == (Some(Kind::Float), Some(Kind::Int)) =>
            {
                (self.at(lhs, Tight::Product), self.as_float(rhs))
            }
            (Step::HighToMedium, BinaryOp::FloorDiv | BinaryOp::Rem) if guest.is_none() => {
                if let Some(written) = self.rounded_down(op, lhs, rhs, value) {
                    return written;
                }
                (self.at(lhs, Tight::Product), self.at(rhs, Tight::Unary))
            }
            (Step::MediumToHigh, BinaryOp::Div) => {
                if let (Some(left), Some(right)) = (self.was_int(lhs), self.was_int(rhs)) {
                    // The high level converts them by itself.
                    (left, right)
                } else if self.type_of(value) == Some(Kind::Int) {
                    return self.cut_off(op, lhs, rhs);
                } else {
                    (self.at(lhs, Tight::Product), self.at(rhs, Tight::Unary))
                }
            }
            (Step::MediumToHigh, BinaryOp::Rem)
                if self.type_of(value) == Some(Kind::Int) && !self.divides_evenly(value) =>
            {
                return self.cut_off(op, lhs, rhs);
            }
            (Step::HighToMedium, BinaryOp::Mul)
                if matches!(kinds.0, Some(Kind::String | Kind::List)) =>
            {
                return self.times(lhs, rhs, kinds.0);
            }
            (Step::HighToMedium, BinaryOp::Mul)
                if matches!(kinds.1, Some(Kind::String | Kind::List)) =>
            {
                return self.times(rhs, lhs, kinds.1);
            }
            (Step::MediumToLow, BinaryOp::Pow) => return self.power(lhs, rhs, value),
            (Step::MediumToLow, _) => {
                // One side has the type of the other.
                let is_decided = !(self.is_undecided(lhs) && self.is_undecided(rhs));
                let before = self.is_decided;
                self.is_decided |= is_decided;
                let left = self.at(lhs, tight);
                self.is_decided = true;
                let right = self.at(rhs, above(tight));
                self.is_decided = before;
                (left, right)
            }
            (_, BinaryOp::Pow) => (self.at(lhs, Tight::Whole), self.at(rhs, Tight::Unary)),
            _ => {
                if matches!(op, BinaryOp::Eq | BinaryOp::Ne) {
                    self.compared.extend(
                        [rem_place(lhs, rhs), rem_place(rhs, lhs)]
                            .into_iter()
                            .flatten(),
                    );
                }
                (self.at(lhs, tight), self.at(rhs, above(tight)))
            }
        };
        let mut pieces = vec![piece(lhs, left), piece(rhs, right)];
        // The level of the file decides what `/` and `//` are.
        if let Some(symbol) = self.other_symbol(op, value) {
            let mut at = self.source.index(lhs.span.end);
            while !matches!(
                self.source.kind(at),
                TokenKind::Slash | TokenKind::SlashSlash | TokenKind::Eof
            ) {
                at += 1;
            }
            pieces.push((
                self.source.start(at),
                self.source.end(at),
                symbol.to_string(),
            ));
        }
        Written::new(self.pieces(place, pieces), of_operator(op))
    }

    /// The function of another language for what only the high level has an operator or name. Those
    /// for JavaScript are in the module of the library for it.
    pub fn guest_function(&mut self, guest: Guest, module: &'static str, name: &str) -> String {
        if guest == Guest::Python {
            self.python.insert(module);
            return format!("{module}.{name}");
        }
        self.imports.insert(guest.first());
        let name = match name {
            "floordiv" => "floor_divide",
            "pow" => "power",
            "list" => "to_list",
            _ => name,
        };
        format!("{}.{name}", guest.first())
    }

    fn guest_call(
        &mut self,
        guest: Guest,
        module: &'static str,
        name: &str,
        values: &[&'a Expr],
    ) -> Written {
        let function = self.guest_function(guest, module, name);
        let mut given: Vec<_> = values.iter().map(|value| self.free(value)).collect();
        if guest == Guest::JavaScript {
            // Its functions have one way to be called.
            match (name, values.len()) {
                ("round", 1) => given.push("0".to_string()),
                ("max" | "min", 2..) => given = vec![format!("[{}]", given.join(", "))],
                _ => {}
            }
        }
        Written::whole(format!("{function}({})", given.join(", ")))
    }

    fn other_symbol(&self, op: BinaryOp, value: &Expr) -> Option<&'static str> {
        match (self.source.step, op) {
            (Step::HighToMedium, BinaryOp::FloorDiv) => Some("/"),
            (Step::MediumToHigh, BinaryOp::Div) if self.type_of(value) == Some(Kind::Int) => {
                Some("//")
            }
            _ => None,
        }
    }

    /// Whether a rest is only compared with 0, which is the same for every way to divide.
    fn divides_evenly(&self, value: &Expr) -> bool {
        self.compared.contains(&(value.span.start, value.span.end))
    }

    fn as_float(&mut self, value: &'a Expr) -> String {
        if let Some(number) = whole_number(value) {
            return format!("{number}.0");
        }
        format!("float({})", self.argument(value))
    }

    /// Writes a value between parentheses, without those of its own.
    fn argument(&mut self, value: &'a Expr) -> String {
        let written = self.converted(value).text;
        let is_wrapped = self.is_bracketed(value)
            && !matches!(value.kind, ExprKind::Tuple(_))
            && written.starts_with('(')
            && written.ends_with(')');
        if is_wrapped {
            written[1..written.len() - 1].to_string()
        } else {
            written
        }
    }

    /// What `float(x)` or `2.0` had inside, if that was an `int`.
    fn was_int(&mut self, value: &'a Expr) -> Option<String> {
        match &value.kind {
            ExprKind::Call {
                path, callee, args, ..
            } if path.is_empty()
                && callee.text == "float"
                && args.len() == 1
                && self.type_of(&args[0].value) == Some(Kind::Int)
                && whole_number(&args[0].value).is_none() =>
            {
                let written = self.value(&args[0].value);
                Some(written.at(Tight::Unary))
            }
            ExprKind::Float(..) => {
                let text = &self.source.text[value.span.start..value.span.end];
                let number = text.strip_suffix(".0")?;
                let is_plain = number.chars().all(|c| c.is_ascii_digit());
                is_plain.then(|| number.to_string())
            }
            _ => None,
        }
    }

    /// `//` and `%`, which round down at the high level.
    fn rounded_down(
        &mut self,
        op: BinaryOp,
        lhs: &'a Expr,
        rhs: &'a Expr,
        value: &'a Expr,
    ) -> Option<Written> {
        let is_never_negative =
            self.bounds.is_never_negative(lhs) && self.bounds.is_never_negative(rhs);
        let is_int = self.type_of(value) == Some(Kind::Int);
        if op == BinaryOp::Rem && (is_never_negative || is_int && self.divides_evenly(value)) {
            return None;
        }
        if op == BinaryOp::FloorDiv && is_int && is_never_negative {
            return None;
        }
        let (left, right) = (self.argument(lhs), self.argument(rhs));
        Some(Written::whole(match (op, is_int) {
            (BinaryOp::FloorDiv, true) => {
                format!("{}({left}, {right})", self.helper("floor_div"))
            }
            (BinaryOp::FloorDiv, false) => {
                self.imports.insert("math");
                let left = self.at(lhs, Tight::Product);
                let right = self.at(rhs, Tight::Unary);
                format!("float(math.floor({left} / {right}))")
            }
            (_, true) => format!("{}({left}, {right})", self.helper("floor_mod")),
            (_, false) => format!("{}({left}, {right})", self.helper("floor_rest")),
        }))
    }

    /// `/` and `%` of whole numbers, which leave out what is after the point.
    fn cut_off(&mut self, op: BinaryOp, lhs: &'a Expr, rhs: &'a Expr) -> Written {
        if self.bounds.is_never_negative(lhs) && self.bounds.is_never_negative(rhs) {
            let left = self.at(lhs, Tight::Product);
            let right = self.at(rhs, Tight::Unary);
            let symbol = if op == BinaryOp::Div { "//" } else { "%" };
            return Written::new(format!("{left} {symbol} {right}"), Tight::Product);
        }
        let (left, right) = (self.argument(lhs), self.argument(rhs));
        let name = if op == BinaryOp::Div {
            "cut_div"
        } else {
            "cut_mod"
        };
        Written::whole(format!("{}({left}, {right})", self.helper(name)))
    }

    fn times(&mut self, value: &'a Expr, times: &'a Expr, kind: Option<Kind>) -> Written {
        let (value, times) = (self.argument(value), self.argument(times));
        Written::whole(if kind == Some(Kind::String) {
            self.imports.insert("string");
            let times = if times.chars().all(|c| c.is_ascii_digit()) {
                times
            } else {
                // A negative number gives nothing at the high level.
                format!("{}({times})", self.helper("at_least_zero"))
            };
            format!("string.repeat({value}, {times})")
        } else {
            format!("{}({value}, {times})", self.helper("repeated"))
        })
    }

    fn power(&mut self, lhs: &'a Expr, rhs: &'a Expr, value: &'a Expr) -> Written {
        let is_int = self.type_of(value) == Some(Kind::Int);
        let before = std::mem::replace(&mut self.is_decided, true);
        let (left, right) = (self.argument(lhs), self.argument(rhs));
        self.is_decided = before;
        if is_int {
            return Written::whole(format!("{}({left}, {right})", self.helper("power")));
        }
        self.imports.insert("math");
        Written::whole(format!("math.pow({left}, {right})"))
    }

    /// `0 <= x < 10`, which only the high level has.
    fn chain(&mut self, first: &'a Expr, rest: &'a [(BinaryOp, Expr)], value: &Expr) -> Written {
        let mut parts = Vec::new();
        let mut before = first;
        for (position, (op, next)) in rest.iter().enumerate() {
            let is_last = position + 1 == rest.len();
            if !is_last && !is_simple(next) {
                let message = "a value in the middle of two comparisons would be calculated twice";
                let help = "put it in a variable first, and compare that";
                self.stop(next.span, message, Some(help));
            }
            let left = self.at(before, Tight::BitOr);
            let right = self.at(next, Tight::BitOr);
            parts.push(format!("{left} {} {right}", op.symbol()));
            before = next;
        }
        let text = parts.join(" && ");
        let _ = value;
        Written::new(text, Tight::And)
    }

    fn call(
        &mut self,
        value: &'a Expr,
        path: &'a [Name],
        callee: &'a Name,
        args: &'a [Arg],
        place: Place,
    ) -> Option<Written> {
        let name = callee.text.as_str();
        if !path.is_empty() {
            let base = path_place(path);
            if self.is_in_path(value, path, args) {
                return Some(self.contains(&args[0].value, None, base, false));
            }
            return self.method(value, base, None, callee, args);
        }
        let is_own = self.functions.contains(name)
            || self
                .facts
                .variables
                .contains_key(&(callee.span.start, callee.span.end));
        if is_own {
            return self.call_with_types(value, callee, args, place);
        }
        match self.source.step {
            Step::HighToMedium => self.high_call(callee, args, place),
            Step::MediumToLow if is_number_type(name) && args.len() == 1 => {
                let to = crate::source::low_type(name);
                let arg = &args[0].value;
                if self.type_of(arg) == Some(Kind::String) {
                    let text = self.at(arg, Tight::Whole);
                    return Some(Written::whole(format!("{text}.parse::<{to}>()")));
                }
                let before = std::mem::replace(&mut self.is_decided, true);
                let text = self.converted(arg).at(Tight::As);
                self.is_decided = before;
                Some(Written::new(format!("{text} as {to}"), Tight::As))
            }
            _ => self.call_with_types(value, callee, args, place),
        }
    }

    /// A call that only differs in how it gives types.
    fn call_with_types(
        &mut self,
        value: &'a Expr,
        callee: &Name,
        args: &'a [Arg],
        place: Place,
    ) -> Option<Written> {
        let ExprKind::Call { types, .. } = &value.kind else {
            return None;
        };
        let mut pieces = self.args(args, matches!(callee.text.as_str(), "print" | "println"));
        pieces.extend(self.given_types(callee, types));
        Some(Written::whole(self.pieces(place, pieces)))
    }

    /// The types that a call gives, as in `f[int](x)`.
    fn given_types(&self, callee: &Name, types: &[TypeRef]) -> Option<Piece> {
        if types.is_empty() {
            return None;
        }
        let open = self.source.index(callee.span.end);
        let params = self.source.next(callee.span.end, &[TokenKind::LParen]);
        let given = types.iter().map(|ty| self.type_text(ty));
        let given = given.collect::<Vec<_>>().join(", ");
        // Those of a type, as in `Stack[int]()`, are the same at every level.
        let is_type = self
            .program
            .structs
            .iter()
            .any(|found| found.name.text == callee.text);
        let text = match self.source.step {
            Step::MediumToLow if !is_type => format!("::<{given}>"),
            Step::MediumToLow | Step::LowToMedium => format!("[{given}]"),
            _ => return None,
        };
        Some((self.source.start(open), self.source.start(params), text))
    }

    fn args(&mut self, args: &'a [Arg], prints: bool) -> Vec<Piece> {
        let before = std::mem::replace(&mut self.is_decided, false);
        let mut pieces = Vec::new();
        for arg in args {
            // Printing a number needs no type, unless it is a large one.
            let is_small =
                prints && matches!(arg.value.kind, ExprKind::Int(number) if number < 1 << 31);
            self.is_decided = is_small;
            pieces.push(piece(&arg.value, self.free(&arg.value)));
        }
        self.is_decided = before;
        pieces
    }

    /// The functions that only the high level has without an import.
    fn high_call(&mut self, callee: &'a Name, args: &'a [Arg], place: Place) -> Option<Written> {
        let builtins = isimud_sema::BUILTIN_FUNCTIONS;
        let known = builtins.into_iter().find(|known| *known == callee.text);
        let name = known.unwrap_or(callee.text.as_str());
        let first = args.first().map(|arg| &arg.value);
        let kind = first.and_then(|value| self.type_of(value));
        let guest = |arg: &Arg| self.type_of(&arg.value).and_then(Kind::guest);
        if let (Some(_), Some(guest)) = (known, args.iter().find_map(guest)) {
            let values: Vec<_> = args.iter().map(|arg| &arg.value).collect();
            return Some(self.guest_call(guest, "builtins", name, &values));
        }
        let written = match name {
            "print" | "println" if args.len() > 1 => {
                let parts: Vec<_> = args.iter().map(|arg| self.in_text(&arg.value)).collect();
                format!("{name}(\"{}\")", parts.join(" "))
            }
            "str" => {
                let arg = self.free(first?);
                format!("string({arg})")
            }
            "list" => {
                let value = first?;
                if let Some(args) = is_range(value) {
                    let range = self.range(args)?;
                    return Some(Written::whole(format!("[i for i in {range}]")));
                }
                let arg = self.free(value);
                match kind {
                    Some(Kind::String) => {
                        self.imports.insert("string");
                        format!("string.split({arg}, \"\")")
                    }
                    Some(Kind::Map) => format!("[key for key, _ in {arg}]"),
                    _ => return Some(Written::whole(arg)),
                }
            }
            "min" | "max" if args.len() > 1 => {
                let name = self.helper(known?);
                let args: Vec<_> = args.iter().map(|arg| self.free(&arg.value)).collect();
                format!("{name}([{}])", args.join(", "))
            }
            "round" => {
                let mut args: Vec<_> = args.iter().map(|arg| self.free(&arg.value)).collect();
                match (kind, args.len()) {
                    (Some(Kind::Decimal), count) => {
                        self.imports.insert("math");
                        if count == 1 {
                            args.push("0".to_string());
                        }
                        format!("math.round_to({})", args.join(", "))
                    }
                    (Some(Kind::Int), 1) => return Some(Written::whole(args.remove(0))),
                    (_, 1) => format!("{}({})", self.helper("round"), args[0]),
                    (kind, _) => {
                        self.helper("round");
                        if kind == Some(Kind::Int) {
                            args[0] = format!("float({})", args[0]);
                        }
                        format!("{}({})", self.helper("round_to"), args.join(", "))
                    }
                }
            }
            "abs" | "chr" | "enumerate" | "max" | "min" | "ord" | "reversed" | "sorted" | "sum"
            | "zip" => {
                // With a second argument, it is what to sort by.
                let known = if name == "sorted" && args.len() == 2 {
                    "sorted_by"
                } else {
                    known?
                };
                let name = self.helper(known);
                let args: Vec<_> = args.iter().map(|arg| self.free(&arg.value)).collect();
                format!("{name}({})", args.join(", "))
            }
            _ => {
                let pieces = self.args(args, false);
                self.pieces(place, pieces)
            }
        };
        Some(Written::whole(written))
    }

    /// A value as part of a string.
    fn in_text(&mut self, value: &'a Expr) -> String {
        let text = self.free(value);
        match &value.kind {
            ExprKind::Str(_) | ExprKind::Template(_) if text.starts_with('"') => {
                text[1..text.len() - 1].to_string()
            }
            _ => format!("{{{}}}", text.replace('\n', " ")),
        }
    }

    /// A call after a `.`, on a value or on a module.
    fn method(
        &mut self,
        value: &'a Expr,
        base_place: Place,
        base: Option<&'a Expr>,
        name: &'a Name,
        args: &'a [Arg],
    ) -> Option<Written> {
        let kind = self.kind_at(base_place);
        let method = name.text.as_str();
        let is_high = self.source.step == Step::HighToMedium;
        let mut position = None;
        if is_high && matches!(kind, Some(Kind::List | Kind::Map)) {
            let function = match (kind, method) {
                (Some(Kind::List), "index") => Some("index_of"),
                (Some(Kind::List), "count") => Some("count_of"),
                (Some(Kind::Map), "items") => Some("entries"),
                _ => None,
            };
            if let Some(function) = function {
                let mut all = vec![self.receiver(base, base_place)];
                all.extend(args.iter().map(|arg| self.free(&arg.value)));
                let function = self.helper(function);
                return Some(Written::whole(format!("{function}({})", all.join(", "))));
            }
            if matches!(method, "pop" | "insert") && !args.is_empty() {
                let list = self.receiver(base, base_place);
                let at = &args[0].value;
                position = Some(piece(
                    at,
                    self.position(kind, &list, base.is_none_or(is_simple), at),
                ));
            }
        }
        if is_high && kind == Some(Kind::String) && STRING_METHODS.contains(&method) {
            self.imports.insert("string");
            let mut all: Vec<_> = args.iter().map(|arg| self.free(&arg.value)).collect();
            let text = self.receiver(base, base_place);
            // `join` takes the separator last.
            all.insert(if method == "join" { all.len() } else { 0 }, text);
            return Some(Written::whole(format!(
                "string.{method}({})",
                all.join(", ")
            )));
        }
        let mut pieces = self.args(args, false);
        if let Some(position) = position {
            pieces[0] = position;
        }
        if let ExprKind::Call { types, .. } | ExprKind::Method { types, .. } = &value.kind {
            pieces.extend(self.given_types(name, types));
        }
        if let Some(base) = base {
            pieces.push(piece(base, self.at(base, Tight::Whole)));
        }
        let place = self.bare(value);
        Some(Written::whole(self.pieces(place, pieces)))
    }

    fn receiver(&mut self, base: Option<&'a Expr>, place: Place) -> String {
        match base {
            Some(base) => self.free(base),
            None => self.source.part(place.0, place.1),
        }
    }

    fn index(&mut self, value: &'a Expr, base: &'a Expr, index: &'a Expr, place: Place) -> Written {
        let _ = value;
        let text = self.at(base, Tight::Whole);
        let mut pieces = vec![piece(base, text.clone())];
        let kind = self.type_of(base);
        pieces.push(piece(
            index,
            self.position(kind, &text, is_simple(base), index),
        ));
        Written::whole(self.pieces(place, pieces))
    }

    /// The position of an element, counted from the start.
    pub fn position(
        &mut self,
        kind: Option<Kind>,
        base: &str,
        is_simple: bool,
        index: &'a Expr,
    ) -> String {
        let written = self.free(index);
        let is_list = matches!(kind, Some(Kind::List | Kind::String));
        if !is_list || self.bounds.is_never_negative(index) {
            return written;
        }
        if !is_simple {
            let message = "this position counts from the end, and the list would be made twice";
            let help = "put the list in a variable first";
            self.stop(index.span, message, Some(help));
            return written;
        }
        if let ExprKind::Unary {
            op: UnaryOp::Neg,
            operand,
        } = &index.kind
        {
            if let ExprKind::Int(number) = operand.kind {
                return format!("len({base}) - {number}");
            }
        }
        format!("{}({written}, len({base}))", self.helper("position"))
    }

    fn slice(
        &mut self,
        value: &'a Expr,
        base: &'a Expr,
        start: Option<&'a Expr>,
        end: Option<&'a Expr>,
        by: Option<&'a Expr>,
    ) -> Option<Written> {
        if self.source.step != Step::HighToMedium {
            return None;
        }
        let kind = self.type_of(base);
        let list = self.free(base);
        if let Some(Kind::Guest(guest)) = kind {
            let list = self.at(base, Tight::Whole);
            let [first, last, by] = [start, end, by].map(|end| end.map(|end| self.free(end)));
            if by.is_none() {
                let ends = [first, last].map(Option::unwrap_or_default);
                return Some(Written::whole(format!("{list}[{}]", ends.join(".."))));
            }
            let ends = [first, last, by].map(|end| end.unwrap_or("null".to_string()));
            let ends = ends.join(", ");
            if guest == Guest::JavaScript {
                let list = self.free(base);
                let function = self.guest_function(guest, "", "part");
                return Some(Written::whole(format!("{function}({list}, {ends})")));
            }
            self.python.insert("builtins");
            return Some(Written::whole(format!("{list}[builtins.slice({ends})]")));
        }
        if let Some(by) = by {
            if kind != Some(Kind::List) || start.is_some() || end.is_some() {
                let message = "a part that skips elements has no short form at this level";
                self.stop(value.span, message, Some("write a loop"));
            }
            let by = self.free(by);
            let every = self.helper("every");
            return Some(Written::whole(format!("{every}({list}, {by})")));
        }
        let first = start.map_or("0".to_string(), |start| self.free(start));
        let is_string = kind == Some(Kind::String);
        let from = if is_string {
            "text_part_from"
        } else {
            "part_from"
        };
        Some(Written::whole(match end {
            None if first == "0" => list,
            None => format!("{}({list}, {first})", self.helper(from)),
            Some(end) => {
                let end = self.free(end);
                let name = if is_string { "text_part" } else { "part" };
                format!("{}({list}, {first}, {end})", self.helper(name))
            }
        }))
    }

    /// The text of `0..n` for `range(n)`. `None` if it goes on by more than 1.
    pub fn range(&mut self, args: &'a [Arg]) -> Option<String> {
        let (start, end) = match args {
            [end] => ("0".to_string(), end),
            [start, end] => (self.free(&start.value), end),
            _ => return None,
        };
        Some(format!("{start}..{}", self.free(&end.value)))
    }

    fn clause(&mut self, clause: &'a Clause, pieces: &mut Vec<Piece>) {
        let list = &clause.list;
        let text = match is_range(list) {
            Some(args) if self.source.step == Step::HighToMedium => {
                self.range(args).unwrap_or_else(|| {
                    let message = "a range that goes on by more than 1 has no short form here";
                    self.stop(list.span, message, Some("write a loop"));
                    String::new()
                })
            }
            _ => self.items_of(list, clause.name.span.start, clause.second.as_ref(), pieces),
        };
        if let Some((end, _)) = &clause.end {
            let text = self.start_of_range(list, end);
            pieces.push(piece(list, text));
            pieces.push(piece(end, self.at(end, Tight::Or)));
        } else {
            pieces.push(piece(list, text));
        }
        for condition in &clause.conditions {
            let text = self.truth(condition, false).at(Tight::Or);
            pieces.push(piece(condition, text));
        }
    }

    /// The start of `a..b`, which decides the type of both if they are only numbers.
    pub fn start_of_range(&mut self, start: &'a Expr, end: &'a Expr) -> String {
        let is_open = self.is_undecided(start) && self.is_undecided(end);
        let before = std::mem::replace(&mut self.is_decided, !is_open);
        let text = self.at(start, Tight::Or);
        self.is_decided = before;
        if is_open && self.source.step == Step::LowToMedium && self.is_exact {
            return format!("i32({text})");
        }
        text
    }

    /// What a `for` goes through, with the names before it if they have to change.
    pub fn items_of(
        &mut self,
        list: &'a Expr,
        names: usize,
        second: Option<&'a Name>,
        pieces: &mut Vec<Piece>,
    ) -> String {
        let kind = self.type_of(list);
        let Some(second) = second else {
            self.tuple_names(names, list.span.start, pieces);
            return self.at(list, Tight::Or);
        };
        match self.source.step {
            Step::HighToMedium => {
                if let ExprKind::Call {
                    path, callee, args, ..
                } = &list.kind
                {
                    let is_own = self.functions.contains(callee.text.as_str());
                    if path.is_empty() && callee.text == "enumerate" && !is_own && args.len() == 1 {
                        // Positions come by themselves.
                        return self.at(&args[0].value, Tight::Or);
                    }
                }
                // What only loops take, such as `zip(a, b)`, has no type.
                let gives_pairs = match &list.kind {
                    ExprKind::Call { path, callee, .. } => {
                        !path.is_empty() && callee.text == "items"
                    }
                    _ => false,
                };
                if matches!(kind, Some(Kind::List) | None)
                    || matches!(kind, Some(Kind::Guest(_))) && !gives_pairs
                {
                    let both = self.source.part(names, second.span.end);
                    pieces.push((names, second.span.end, format!("({both})")));
                }
                self.at(list, Tight::Or)
            }
            Step::MediumToHigh
                if matches!(&list.kind, ExprKind::Call { path, callee, .. }
                    if !path.is_empty() && callee.text == "items") =>
            {
                self.at(list, Tight::Or)
            }
            Step::MediumToHigh
                if matches!(kind, Some(Kind::List | Kind::String | Kind::Guest(_))) =>
            {
                let text = self.free(list);
                let is_text = kind == Some(Kind::String);
                let text = if is_text {
                    format!("list({text})")
                } else {
                    text
                };
                format!("enumerate({text})")
            }
            _ => self.at(list, Tight::Or),
        }
    }

    /// The names for the values of a tuple, which only the high level takes without parentheses.
    fn tuple_names(&self, start: usize, list: usize, pieces: &mut Vec<Piece>) {
        let first = self.source.index(start);
        let is_open = *self.source.kind(first) == TokenKind::LParen;
        match self.source.step {
            Step::HighToMedium if !is_open => {
                let word = self.source.next(start, &[TokenKind::In]);
                let end = self.source.end(word - 1);
                if word > first + 1 && end < list {
                    let names = self.source.part(start, end);
                    pieces.push((start, end, format!("({names})")));
                }
            }
            Step::MediumToHigh if is_open => {
                let last = self.source.closing(first);
                pieces.push((
                    self.source.start(first),
                    self.source.end(first),
                    String::new(),
                ));
                pieces.push((
                    self.source.start(last),
                    self.source.end(last),
                    String::new(),
                ));
            }
            _ => {}
        }
    }

    /// `match x: ...` as a value.
    fn choice(
        &mut self,
        subject: &'a Expr,
        cases: &'a [Case],
        last: Option<&'a Expr>,
        place: Place,
    ) -> String {
        let step = self.source.step;
        if !matches!(step, Step::HighToMedium | Step::MediumToHigh) {
            let mut pieces = vec![piece(subject, self.free(subject))];
            for case in cases {
                pieces.extend(self.patterns(case));
                if let Stmt::Expr(value) = &case.body.statements[0] {
                    pieces.push(piece(value, self.free(value)));
                }
            }
            pieces.extend(last.map(|value| piece(value, self.free(value))));
            return self.pieces(place, pieces);
        }
        let is_high = step == Step::HighToMedium;
        let arrow = if is_high { " =>" } else { ":" };
        let outer = self.source.indentation(place.0);
        let mut out = format!("match {}", self.free(subject));
        out.push_str(if is_high { " {" } else { ":" });
        let open = self.layout.cases_open(&self.source, subject.span.end);
        let mut at = self.source.end(open);
        let mut line = |converter: &mut Self, start: usize, head: String, value: &'a Expr| {
            let before = converter.source.part(at, start);
            let comments = before
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty() && *line != ",");
            for comment in comments {
                out.push_str(&format!("\n{outer}    {comment}"));
            }
            let text = converter.free(value);
            out.push_str(&format!("\n{outer}    {head}{arrow} {text}"));
            at = value.span.end;
        };
        for case in cases {
            let Stmt::Expr(value) = &case.body.statements[0] else {
                continue;
            };
            let colon = [if is_high {
                TokenKind::Colon
            } else {
                TokenKind::FatArrow
            }];
            let (start, first) = self.start_of_case(case);
            let end = self.source.start(self.source.next(first, &colon));
            let pieces = self.patterns(case);
            let head = self.pieces((start, end), pieces);
            line(self, start, head.trim_end().to_string(), value);
        }
        if let Some(value) = last {
            let mut index = self.source.index(value.span.start);
            while *self.source.kind(index) != TokenKind::Else {
                index -= 1;
            }
            let start = self.source.start(index);
            line(self, start, "else".to_string(), value);
        }
        if is_high {
            out.push_str(&format!("\n{outer}}}"));
        }
        out
    }

    /// Where the patterns of a case start, twice: also what is after their own `:`.
    fn start_of_case(&self, case: &Case) -> (usize, usize) {
        let place = match &case.patterns[0] {
            Pattern::Variant { name, .. } => name.span.start,
            Pattern::Literal(value) => value.span.start,
            Pattern::Range { start, .. } => start.span.start,
            Pattern::Type { ty, .. } => ty
                .module
                .as_ref()
                .map_or(ty.name.span.start, |module| module.span.start),
        };
        (place, place)
    }

    /// The values in the patterns of a case.
    pub fn patterns(&mut self, case: &'a Case) -> Vec<Piece> {
        let mut pieces = Vec::new();
        let before = std::mem::replace(&mut self.is_decided, true);
        for pattern in &case.patterns {
            match pattern {
                Pattern::Literal(value) => pieces.push(piece(value, self.free(value))),
                Pattern::Range { start, end, .. } => {
                    pieces.push(piece(start, self.free(start)));
                    pieces.push(piece(end, self.free(end)));
                }
                Pattern::Variant { .. } | Pattern::Type { .. } => {}
            }
        }
        self.is_decided = before;
        if let Some(guard) = &case.guard {
            pieces.push(piece(guard, self.condition(guard)));
        }
        pieces
    }

    /// `fn(x): x + 1`
    fn closure(&mut self, index: usize, place: Place) -> Written {
        let function = &self.program.closures[index].function;
        let params = self
            .source
            .next(function.name.span.start, &[TokenKind::LParen]);
        let head = self
            .source
            .part(place.0, self.source.end(self.source.closing(params)));
        match self.source.step {
            Step::HighToMedium => {
                if let [statement @ Stmt::Assign { target, value, .. }] =
                    function.body.statements.as_slice()
                {
                    let text = self.closure_assignment(statement, target, value);
                    return Written::whole(format!("{head} {{ {text} }}"));
                }
                let Some(Stmt::Return {
                    value: Some(value), ..
                }) = function.body.statements.first()
                else {
                    return Written::whole(head);
                };
                let versions = self.facts.functions.get(&function.name.span.start);
                let gives = versions
                    .and_then(|versions| versions.first())
                    .is_none_or(|version| version.result.kind != Kind::Void);
                let text = self.free(value);
                let word = if gives { "return " } else { "" };
                Written::whole(format!("{head} {{ {word}{text} }}"))
            }
            Step::MediumToHigh => match function.body.statements.as_slice() {
                [
                    Stmt::Return {
                        value: Some(value), ..
                    },
                ]
                | [Stmt::Expr(value)] => {
                    let text = self.free(value);
                    Written::new(format!("{head}: {text}"), Tight::Loose)
                }
                [statement @ Stmt::Assign { target, value, .. }] => {
                    let text = self.closure_assignment(statement, target, value);
                    Written::new(format!("{head}: {text}"), Tight::Loose)
                }
                _ => {
                    let message = "a function without a name has only a value at the high level";
                    let help = "give it a name first, and pass that name";
                    self.stop(function.name.span, message, Some(help));
                    Written::whole(head)
                }
            },
            Step::MediumToLow | Step::LowToMedium => {
                // Its statements change like those of any other function.
                self.block(&function.body, None);
                Written::whole(self.rendered(place))
            }
        }
    }

    /// The assignment that is all of a function without a name.
    fn closure_assignment(
        &mut self,
        statement: &'a Stmt,
        target: &isimud_ast::Place,
        value: &Expr,
    ) -> String {
        let at = (target.variable.span.start, value.span.end);
        self.statement(statement, at);
        self.rendered(at)
    }

    pub fn is_undecided(&self, value: &Expr) -> bool {
        match &value.kind {
            ExprKind::Int(_) => {
                let place = (value.span.start, value.span.end);
                self.facts.undecided.contains(&place)
            }
            ExprKind::Unary {
                op: UnaryOp::Neg | UnaryOp::Flip,
                operand,
            } => {
                let place = (value.span.start, value.span.end);
                self.facts.undecided.contains(&place) || self.is_undecided(operand)
            }
            ExprKind::Binary { op, lhs, rhs } if of_operator(*op) > Tight::Comparison => {
                self.is_undecided(lhs) && self.is_undecided(rhs)
            }
            _ => false,
        }
    }

    /// Whether the low level would take a number for an `i32`.
    fn must_be_cast(&self, value: &Expr) -> bool {
        let digits = whole_number(value).is_some();
        let is_low = self.source.step == Step::MediumToLow;
        is_low && digits && !self.is_decided && self.is_undecided(value)
    }
}

pub fn piece(value: &Expr, text: String) -> Piece {
    (value.span.start, value.span.end, text)
}

fn path_place(path: &[Name]) -> Place {
    (
        path.first().map_or(0, |name| name.span.start),
        path.last().map_or(0, |name| name.span.end),
    )
}

/// The digits of a number that is written, also after a `-`.
fn whole_number(value: &Expr) -> Option<String> {
    match &value.kind {
        ExprKind::Int(number) => Some(number.to_string()),
        ExprKind::Unary {
            op: UnaryOp::Neg,
            operand,
        } => match operand.kind {
            ExprKind::Int(number) => Some(format!("-{number}")),
            _ => None,
        },
        _ => None,
    }
}

/// Whether to calculate a value twice gives the same, and is not much work.
pub fn is_simple(value: &Expr) -> bool {
    match &value.kind {
        ExprKind::Name(_)
        | ExprKind::Int(_)
        | ExprKind::Float(..)
        | ExprKind::Str(_)
        | ExprKind::Char(_)
        | ExprKind::Bool(_)
        | ExprKind::Null => true,
        ExprKind::Field { base, .. } => is_simple(base),
        ExprKind::Index { base, index } => is_simple(base) && is_simple(index),
        ExprKind::Unary { op, operand } => *op == UnaryOp::Neg && is_simple(operand),
        ExprKind::Binary { op, lhs, rhs } => {
            matches!(op, BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul)
                && is_simple(lhs)
                && is_simple(rhs)
        }
        ExprKind::Call {
            path, callee, args, ..
        } => {
            path.is_empty() && callee.text == "len" && args.iter().all(|arg| is_simple(&arg.value))
        }
        _ => false,
    }
}

/// The place of a rest that is compared with 0.
fn rem_place(value: &Expr, other: &Expr) -> Option<Place> {
    let is_rest = matches!(
        value.kind,
        ExprKind::Binary {
            op: BinaryOp::Rem,
            ..
        }
    );
    let is_zero = matches!(other.kind, ExprKind::Int(0));
    (is_rest && is_zero).then_some((value.span.start, value.span.end))
}

fn of_operator(op: BinaryOp) -> Tight {
    match op {
        BinaryOp::Or => Tight::Or,
        BinaryOp::And => Tight::And,
        BinaryOp::Eq | BinaryOp::Ne | BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge => {
            Tight::Comparison
        }
        BinaryOp::BitOr => Tight::BitOr,
        BinaryOp::BitXor => Tight::BitXor,
        BinaryOp::BitAnd => Tight::BitAnd,
        BinaryOp::ShiftLeft | BinaryOp::ShiftRight => Tight::Shift,
        BinaryOp::Add | BinaryOp::Sub => Tight::Sum,
        BinaryOp::Mul | BinaryOp::Div | BinaryOp::FloorDiv | BinaryOp::Rem => Tight::Product,
        BinaryOp::Pow => Tight::Unary,
    }
}

/// What the right side of an operator needs, as they all go from left to right.
fn above(tight: Tight) -> Tight {
    match tight {
        Tight::Loose => Tight::Or,
        Tight::Or => Tight::And,
        Tight::And => Tight::Not,
        Tight::Not => Tight::Comparison,
        Tight::Comparison => Tight::BitOr,
        Tight::BitOr => Tight::BitXor,
        Tight::BitXor => Tight::BitAnd,
        Tight::BitAnd => Tight::Shift,
        Tight::Shift => Tight::Sum,
        Tight::Sum => Tight::Product,
        Tight::Product => Tight::As,
        Tight::As => Tight::Unary,
        Tight::Unary | Tight::Whole => Tight::Whole,
    }
}
