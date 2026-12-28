//! Arithmetic and conversions, with their checks.

use super::*;

impl Body<'_, '_> {
    /// Splits a number of 128 bits into arguments for the runtime, the low half first.
    /// How C takes the whole number differs between systems.
    pub(super) fn halves(&mut self, value: &str) -> String {
        let low = self.assign(&format!("trunc i128 {value} to i64"));
        let high = self.assign(&format!("lshr i128 {value}, 64"));
        let high = self.assign(&format!("trunc i128 {high} to i64"));
        format!("i64 {low}, i64 {high}")
    }

    /// Calls a function of the runtime that leaves its result of 128 bits in memory. Also
    /// returns the `i32` that it gives.
    pub(super) fn call_wide(
        &mut self,
        name: &str,
        arguments: &str,
        types: &str,
    ) -> (String, String) {
        // The memory is taken in a function of its own, since a loop would take it again
        // each time.
        let parameters: Vec<_> = types.split(", ").collect();
        let numbered: Vec<_> = (0..parameters.len())
            .map(|i| format!("{} %{i}", parameters[i]))
            .collect();
        let numbered = numbered.join(", ");
        self.module.intrinsics.insert(format!(
            "declare i32 @isimud_rt_{name}(ptr, {types})\n\
             define internal {{ i128, i32 }} @isimud.{name}({numbered}) {{\n  \
             %place = alloca i128, align 16\n  \
             %code = call i32 @isimud_rt_{name}(ptr %place, {numbered})\n  \
             %value = load i128, ptr %place, align 16\n  \
             %half = insertvalue {{ i128, i32 }} undef, i128 %value, 0\n  \
             %pair = insertvalue {{ i128, i32 }} %half, i32 %code, 1\n  \
             ret {{ i128, i32 }} %pair\n}}\n"
        ));
        let pair = self.assign(&format!("call {{ i128, i32 }} @isimud.{name}({arguments})"));
        (
            self.assign(&format!("extractvalue {{ i128, i32 }} {pair}, 0")),
            self.assign(&format!("extractvalue {{ i128, i32 }} {pair}, 1")),
        )
    }

    /// Splits a `decimal` into arguments for the runtime.
    pub(super) fn decimal_parts(&mut self, value: &str) -> String {
        let mut parts = Vec::new();
        for index in 0..3 {
            let part = self.assign(&format!("extractvalue %isimud.decimal {value}, {index}"));
            parts.push(format!("i64 {part}"));
        }
        parts.join(", ")
    }

    /// Calls a function of the runtime that makes a `decimal`. Also returns the `i32` that tells
    /// what went wrong.
    fn call_decimal(&mut self, name: &str, arguments: &str, types: &str) -> (String, String) {
        // As in `call_wide`.
        let numbered: Vec<_> = types
            .split(", ")
            .enumerate()
            .map(|(i, ty)| format!("{ty} %{i}"))
            .collect();
        let numbered = numbered.join(", ");
        self.module.intrinsics.insert(format!(
            "declare i32 @isimud_rt_{name}(ptr, {types})\n\
             define internal {{ %isimud.decimal, i32 }} @isimud.{name}({numbered}) {{\n  \
             %place = alloca %isimud.decimal, align 8\n  \
             store %isimud.decimal zeroinitializer, ptr %place, align 8\n  \
             %code = call i32 @isimud_rt_{name}(ptr %place, {numbered})\n  \
             %value = load %isimud.decimal, ptr %place, align 8\n  \
             %half = insertvalue {{ %isimud.decimal, i32 }} undef, %isimud.decimal %value, 0\n  \
             %pair = insertvalue {{ %isimud.decimal, i32 }} %half, i32 %code, 1\n  \
             ret {{ %isimud.decimal, i32 }} %pair\n}}\n"
        ));
        let pair = self.assign(&format!(
            "call {{ %isimud.decimal, i32 }} @isimud.{name}({arguments})"
        ));
        (
            self.assign(&format!(
                "extractvalue {{ %isimud.decimal, i32 }} {pair}, 0"
            )),
            self.assign(&format!(
                "extractvalue {{ %isimud.decimal, i32 }} {pair}, 1"
            )),
        )
    }

    pub(super) fn decimal_arith(
        &mut self,
        op: ArithOp,
        lhs: &str,
        rhs: &str,
        span: Span,
    ) -> String {
        let name = match op {
            ArithOp::Add => "add",
            ArithOp::Sub => "sub",
            ArithOp::Mul => "mul",
            ArithOp::Div => "div",
            ArithOp::Rem => "rem",
            ArithOp::FloorDiv => "floor_div",
            ArithOp::FloorRem => "floor_rem",
            _ => unreachable!("the checker rejects the others"),
        };
        let arguments = format!("{}, {}", self.decimal_parts(lhs), self.decimal_parts(rhs));
        let (value, code) = self.call_decimal(
            &format!("decimal_{name}"),
            &arguments,
            "i64, i64, i64, i64, i64, i64",
        );
        // As in `DECIMAL_OVERFLOW` and `DECIMAL_BY_ZERO` of the runtime.
        if !matches!(op, ArithOp::Add | ArithOp::Sub | ArithOp::Mul) {
            let by_zero = self.assign(&format!("icmp eq i32 {code}, 2"));
            self.panic_if(&by_zero, "division by zero", span);
        }
        let is_over = self.assign(&format!("icmp eq i32 {code}, 1"));
        self.panic_if(&is_over, "decimal overflow", span);
        value
    }

    /// Converts to or from a `decimal`.
    fn convert_decimal(&mut self, value: &str, from: Type, to: Type, span: Span) -> String {
        let (made, code) = match (from, to) {
            (Type::Decimal, Type::Decimal) => return value.to_string(),
            (Type::Decimal, Type::Float(bits)) => {
                let kind = if bits == 32 { "float" } else { "double" };
                let parts = self.decimal_parts(value);
                self.module.intrinsics.insert(format!(
                    "declare {kind} @isimud_rt_{kind}_from_decimal(i64, i64, i64)\n"
                ));
                return self.assign(&format!(
                    "call {kind} @isimud_rt_{kind}_from_decimal({parts})"
                ));
            }
            (Type::Decimal, _) => {
                let parts = self.decimal_parts(value);
                let (whole, _) = self.call_wide("whole_from_decimal", &parts, "i64, i64, i64");
                return self.convert(&whole, Type::signed(128), to, span);
            }
            (Type::String, _) => {
                let name = self.number_name(to);
                let constant = self.module.constant(&name);
                let arguments = format!("ptr {value}, ptr {constant}, i64 {}", name.len());
                let (number, _) =
                    self.call_decimal("decimal_from_string", &arguments, "ptr, ptr, i64");
                self.check_runtime_error(span);
                return number;
            }
            (Type::Float(32), _) => {
                self.call_decimal("decimal_from_f32", &format!("float {value}"), "float")
            }
            (Type::Float(_), _) => {
                self.call_decimal("decimal_from_double", &format!("double {value}"), "double")
            }
            (Type::Int(int), _) => {
                let whole = if int.bits == 128 {
                    value.to_string()
                } else {
                    self.convert(value, from, Type::signed(128), span)
                };
                let is_signed = i32::from(int.signed || int.bits < 128);
                let arguments = format!("{}, i32 {is_signed}", self.halves(&whole));
                self.call_decimal("decimal_from_whole", &arguments, "i64, i64, i32")
            }
            _ => unreachable!("only numbers and strings are converted"),
        };
        let has_no_room = self.assign(&format!("icmp ne i32 {code}, 0"));
        self.panic_if(&has_no_room, "value does not fit in `decimal`", span);
        made
    }

    pub(super) fn int_arith(
        &mut self,
        op: ArithOp,
        ty: IntType,
        lhs: &str,
        rhs: &str,
        span: Span,
    ) -> String {
        match op {
            ArithOp::Add => self.checked("add", ty, lhs, rhs, span),
            ArithOp::Sub => self.checked("sub", ty, lhs, rhs, span),
            ArithOp::Mul => self.checked("mul", ty, lhs, rhs, span),
            ArithOp::Div => self.divide("div", ty, lhs, rhs, span),
            ArithOp::Rem => self.divide("rem", ty, lhs, rhs, span),
            ArithOp::BitAnd | ArithOp::BitOr | ArithOp::BitXor => {
                let name = match op {
                    ArithOp::BitAnd => "and",
                    ArithOp::BitOr => "or",
                    _ => "xor",
                };
                let ty = llvm_type(Type::Int(ty));
                self.assign(&format!("{name} {ty} {lhs}, {rhs}"))
            }
            ArithOp::ShiftLeft | ArithOp::ShiftRight => {
                let name = match op {
                    ArithOp::ShiftLeft => "shl",
                    _ if ty.signed => "ashr",
                    _ => "lshr",
                };
                let bits = ty.bits;
                let ty = llvm_type(Type::Int(ty));
                let is_wrong = self.assign(&format!("icmp uge {ty} {rhs}, {bits}"));
                self.panic_if(&is_wrong, "shift by more bits than the number has", span);
                self.assign(&format!("{name} {ty} {lhs}, {rhs}"))
            }
            ArithOp::Pow => {
                let is_negative = self.assign(&format!("icmp slt i64 {rhs}, 0"));
                let message = "an integer to a negative power; use a `float`";
                self.panic_if(&is_negative, message, span);
                let fits = self.assign(&format!(
                    "call i32 @isimud_rt_power_fits(i64 {lhs}, i64 {rhs})"
                ));
                let overflows = self.assign(&format!("icmp eq i32 {fits}, 0"));
                self.panic_if(&overflows, "integer overflow", span);
                self.assign(&format!("call i64 @isimud_rt_power(i64 {lhs}, i64 {rhs})"))
            }
            ArithOp::FloorDiv | ArithOp::FloorRem => {
                let ty_name = llvm_type(Type::Int(ty));
                if !ty.signed {
                    let name = if op == ArithOp::FloorDiv {
                        "div"
                    } else {
                        "rem"
                    };
                    return self.divide(name, ty, lhs, rhs, span);
                }
                let quotient = if op == ArithOp::FloorDiv {
                    self.divide("div", ty, lhs, rhs, span)
                } else {
                    let is_zero = self.assign(&format!("icmp eq {ty_name} {rhs}, 0"));
                    self.panic_if(&is_zero, "division by zero", span);
                    String::new()
                };
                // The remainder of -1 is always zero, but LLVM leaves it undefined for
                // the smallest value. That of 1 is the same.
                let is_minus_one = self.assign(&format!("icmp eq {ty_name} {rhs}, -1"));
                let divisor = self.assign(&format!(
                    "select i1 {is_minus_one}, {ty_name} 1, {ty_name} {rhs}"
                ));
                let rest = self.raw_divide("rem", ty, lhs, &divisor);
                // Where the remainder has the other sign than the right side, the
                // result was cut off upwards.
                let signs = self.assign(&format!("xor {ty_name} {rest}, {rhs}"));
                let differs = self.assign(&format!("icmp slt {ty_name} {signs}, 0"));
                let has_rest = self.assign(&format!("icmp ne {ty_name} {rest}, 0"));
                let is_above = self.assign(&format!("and i1 {differs}, {has_rest}"));
                let (value, moved) = if op == ArithOp::FloorDiv {
                    let moved = self.assign(&format!("sub {ty_name} {quotient}, 1"));
                    (quotient, moved)
                } else {
                    let moved = self.assign(&format!("add {ty_name} {rest}, {rhs}"));
                    (rest, moved)
                };
                self.assign(&format!(
                    "select i1 {is_above}, {ty_name} {moved}, {ty_name} {value}"
                ))
            }
        }
    }

    /// Emits an operation through an overflow-reporting intrinsic.
    pub(super) fn checked(
        &mut self,
        operation: &str,
        ty: IntType,
        lhs: &str,
        rhs: &str,
        span: Span,
    ) -> String {
        let sign = sign_letter(ty);
        if ty.bits == 128 && operation == "mul" {
            let arguments = format!("{}, {}", self.halves(lhs), self.halves(rhs));
            let name = format!("{sign}mul");
            let (product, overflow) = self.call_wide(&name, &arguments, HALVES);
            let overflow = self.assign(&format!("icmp ne i32 {overflow}, 0"));
            self.panic_if(&overflow, "integer overflow", span);
            return product;
        }
        let ty = llvm_type(Type::Int(ty));
        let pair_type = format!("{{ {ty}, i1 }}");
        let intrinsic = format!("@llvm.{sign}{operation}.with.overflow.{ty}");
        self.module
            .intrinsics
            .insert(format!("declare {pair_type} {intrinsic}({ty}, {ty})\n"));

        let pair = self.assign(&format!(
            "call {pair_type} {intrinsic}({ty} {lhs}, {ty} {rhs})"
        ));
        let overflow = self.assign(&format!("extractvalue {pair_type} {pair}, 1"));
        self.panic_if(&overflow, "integer overflow", span);
        self.assign(&format!("extractvalue {pair_type} {pair}, 0"))
    }

    /// Emits a division or remainder, guarding the cases LLVM leaves undefined.
    pub(super) fn divide(
        &mut self,
        operation: &str,
        ty: IntType,
        lhs: &str,
        rhs: &str,
        span: Span,
    ) -> String {
        let int = ty;
        let min = ty.min();
        let is_signed = ty.signed;
        let ty = llvm_type(Type::Int(ty));
        let zero = self.assign(&format!("icmp eq {ty} {rhs}, 0"));
        self.panic_if(&zero, "division by zero", span);

        if is_signed {
            let lhs_is_min = self.assign(&format!("icmp eq {ty} {lhs}, {min}"));
            let rhs_is_minus_one = self.assign(&format!("icmp eq {ty} {rhs}, -1"));
            let overflow = self.assign(&format!("and i1 {lhs_is_min}, {rhs_is_minus_one}"));
            self.panic_if(&overflow, "integer overflow", span);
        }
        self.raw_divide(operation, int, lhs, rhs)
    }

    /// Emits a division or remainder of values that allow it. Not every system has the
    /// functions that LLVM would call for 128 bits.
    pub(super) fn raw_divide(
        &mut self,
        operation: &str,
        ty: IntType,
        lhs: &str,
        rhs: &str,
    ) -> String {
        let sign = sign_letter(ty);
        if ty.bits == 128 {
            let arguments = format!("{}, {}", self.halves(lhs), self.halves(rhs));
            return self
                .call_wide(&format!("{sign}{operation}"), &arguments, HALVES)
                .0;
        }
        let ty = llvm_type(Type::Int(ty));
        self.assign(&format!("{sign}{operation} {ty} {lhs}, {rhs}"))
    }

    /// The name of a type of number as the current file writes it.
    pub(super) fn number_name(&self, ty: Type) -> String {
        let program = self.module.program;
        let is_sized = program.names_sizes[program.functions[self.function].module];
        match ty {
            Type::Int(int) if is_sized => int.sized_name(),
            Type::Int(int) => int.to_string(),
            Type::Float(32) => "f32".to_string(),
            Type::Decimal => "decimal".to_string(),
            _ => if is_sized { "f64" } else { "float" }.to_string(),
        }
    }

    /// Emits a conversion between two number types, or from a string, with a panic if the
    /// value does not fit.
    pub(super) fn convert(&mut self, value: &str, from: Type, to: Type, span: Span) -> String {
        if from == Type::Decimal || to == Type::Decimal {
            return self.convert_decimal(value, from, to, span);
        }
        if from == Type::Char || to == Type::Char {
            return self.convert_char(value, from, to, span);
        }
        let (from_llvm, to_llvm) = (llvm_type(from), llvm_type(to));
        match (from, to) {
            (Type::View(_), _) => self.parts_of_view(value).0,
            (Type::Pointer(_) | Type::Function(_), Type::Pointer(_) | Type::Function(_)) => {
                value.to_string()
            }
            (Type::Pointer(_) | Type::Function(_), _) => {
                self.assign(&format!("ptrtoint ptr {value} to {to_llvm}"))
            }
            (_, Type::Pointer(_) | Type::Function(_)) => {
                self.assign(&format!("inttoptr {from_llvm} {value} to ptr"))
            }
            (Type::String, Type::Int(target)) if target.bits == 128 => {
                let name = self.number_name(to);
                let constant = self.module.constant(&name);
                let function = format!("{name}_from_string");
                let arguments = format!("ptr {value}, ptr {constant}, i64 {}", name.len());
                let (number, _) = self.call_wide(&function, &arguments, "ptr, ptr, i64");
                self.check_runtime_error(span);
                number
            }
            (Type::String, Type::Int(target)) => {
                // The limits are passed as 64 bits, whatever their sign.
                let name = self.number_name(to);
                let constant = self.module.constant(&name);
                let number = self.assign(&format!(
                    "call i64 @isimud_rt_int_from_string(ptr {value}, i64 {}, i64 {}, ptr {constant}, \
                     i64 {})",
                    target.min(),
                    target.max(),
                    name.len()
                ));
                self.check_runtime_error(span);
                if target.bits == 64 {
                    return number;
                }
                self.assign(&format!("trunc i64 {number} to {to_llvm}"))
            }
            (Type::String, _) => {
                let name = self.number_name(to);
                let constant = self.module.constant(&name);
                let kind = if to == Type::Float(32) {
                    "f32"
                } else {
                    "float"
                };
                let number = self.assign(&format!(
                    "call {to_llvm} @isimud_rt_{kind}_from_string(ptr {value}, ptr {constant}, i64 {})",
                    name.len()
                ));
                self.check_runtime_error(span);
                number
            }
            (Type::Int(source), Type::Int(target)) => {
                let name = self.number_name(to);
                let mut limits = Vec::new();
                if source.min() < target.min() {
                    limits.push((CompareOp::Lt, target.min().to_string()));
                }
                if source.max() > target.max() {
                    // Below the largest value of a type of at most 128 bits, so it fits.
                    limits.push((CompareOp::Gt, int_constant(target.max() as i128, from)));
                }
                for (op, limit) in limits {
                    let outside = self.compare(op, from, value, &limit);
                    self.panic_if(&outside, &format!("value does not fit in `{name}`"), span);
                }
                let instruction = match source.bits.cmp(&target.bits) {
                    std::cmp::Ordering::Equal => return value.to_string(),
                    std::cmp::Ordering::Greater => "trunc",
                    std::cmp::Ordering::Less if source.signed => "sext",
                    std::cmp::Ordering::Less => "zext",
                };
                self.assign(&format!("{instruction} {from_llvm} {value} to {to_llvm}"))
            }
            (Type::Int(source), _) if source.bits == 128 => {
                let name = format!("{to_llvm}_from_{}", source.sized_name());
                let halves = self.halves(value);
                self.module
                    .intrinsics
                    .insert(format!("declare {to_llvm} @isimud_rt_{name}(i64, i64)\n"));
                self.assign(&format!("call {to_llvm} @isimud_rt_{name}({halves})"))
            }
            (Type::Int(source), _) => {
                let sign = sign_letter(source);
                self.assign(&format!("{sign}itofp {from_llvm} {value} to {to_llvm}"))
            }
            (_, Type::Int(target)) => {
                // Cutting off the fraction first makes both limits exact: each
                // is zero or a power of two. NaN fails the comparisons.
                let value = self.convert(value, from, Type::FLOAT, span);
                let whole = self.truncate(&value);
                let min = float_constant(target.min() as f64);
                let end = float_constant(2f64.powi(if target.signed {
                    target.bits as i32 - 1
                } else {
                    target.bits as i32
                }));
                let above = self.compare(CompareOp::Ge, Type::FLOAT, &whole, &min);
                let below = self.compare(CompareOp::Lt, Type::FLOAT, &whole, &end);
                let fits = self.assign(&format!("and i1 {above}, {below}"));
                let outside = self.assign(&format!("xor i1 {fits}, true"));
                let name = self.number_name(to);
                self.panic_if(&outside, &format!("value does not fit in `{name}`"), span);
                let sign = sign_letter(target);
                if target.bits == 128 {
                    let name = format!("{}_from_double", target.sized_name());
                    return self
                        .call_wide(&name, &format!("double {whole}"), "double")
                        .0;
                }
                self.assign(&format!("fpto{sign}i double {whole} to {to_llvm}"))
            }
            (Type::Float(32), Type::Float(64)) => {
                self.assign(&format!("fpext float {value} to double"))
            }
            (Type::Float(64), Type::Float(32)) => {
                self.assign(&format!("fptrunc double {value} to float"))
            }
            _ => value.to_string(),
        }
    }

    /// The same if one of both is `char`, which is a number of 32 bits that has a character.
    fn convert_char(&mut self, value: &str, from: Type, to: Type, span: Span) -> String {
        let source = match from {
            Type::Int(source) => source,
            _ if to == Type::Char => return value.to_string(),
            _ => return self.convert(value, Type::unsigned(32), to, span),
        };
        let ty = llvm_type(from);
        let mut problems = Vec::new();
        if source.signed {
            problems.push(self.compare(CompareOp::Lt, from, value, "0"));
        }
        if source.max() > 0x10_FFFF {
            problems.push(self.compare(CompareOp::Gt, from, value, "1114111"));
        }
        if source.max() >= 0xD800 {
            // UTF-16 uses these in pairs, so no character has them.
            let first = int_constant(0xD800, from);
            let place = self.assign(&format!("sub {ty} {value}, {first}"));
            problems.push(self.assign(&format!("icmp ult {ty} {place}, 2048")));
        }
        if let Some(problem) = problems
            .into_iter()
            .reduce(|left, right| self.assign(&format!("or i1 {left}, {right}")))
        {
            self.panic_if(&problem, NO_CHAR, span);
        }
        match source.bits.cmp(&32) {
            std::cmp::Ordering::Equal => value.to_string(),
            std::cmp::Ordering::Greater => self.assign(&format!("trunc {ty} {value} to i32")),
            std::cmp::Ordering::Less => self.assign(&format!("zext {ty} {value} to i32")),
        }
    }

    /// Emits the removal of a `float`'s fraction.
    pub(super) fn truncate(&mut self, value: &str) -> String {
        self.module
            .intrinsics
            .insert("declare double @llvm.trunc.f64(double)\n".to_string());
        self.assign(&format!("call double @llvm.trunc.f64(double {value})"))
    }
}
