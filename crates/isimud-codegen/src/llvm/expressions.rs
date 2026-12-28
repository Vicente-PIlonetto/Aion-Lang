//! Expressions and calls.

use super::*;

impl Body<'_, '_> {
    /// Emits an expression that is known not to be `void`.
    pub(super) fn value(&mut self, expr: &Expr) -> String {
        self.expr(expr)
            .expect("type checking rejects using `void` as a value")
    }

    /// Emits an expression and returns its value as an LLVM operand of type
    /// `llvm_type(expr.ty)`, or `None` if it is `void`.
    pub(super) fn expr(&mut self, expr: &Expr) -> Option<String> {
        match expr.kind {
            ExprKind::Local(local) if self.moves.is_read_once(local) => {
                return Some(self.take_out(local, expr.ty));
            }
            _ => {}
        }
        if let Some(part) = Part::of(expr) {
            return Some(self.read(&part, expr.ty));
        }
        Some(match &expr.kind {
            ExprKind::Int(value) => int_constant(*value, expr.ty),
            ExprKind::Float(value) => float_constant(*value),
            ExprKind::Decimal(digits, scale) => decimal_constant(*digits, *scale),
            ExprKind::Bool(value) => value.to_string(),
            ExprKind::Str(text) => self.module.string(text),
            ExprKind::Local(_) => unreachable!("a variable is a part of itself"),
            ExprKind::Struct(fields) if in_memory(self.module.program, expr.ty) => {
                let whole = self.room_for(expr.ty);
                // The fields still missing are null.
                self.clear(&whole, expr.ty);
                for (index, field) in fields {
                    self.hold(&whole, expr.ty);
                    let value = self.value(field);
                    self.waiting.pop();
                    let slot = self.assign(&format!(
                        "getelementptr inbounds {}, ptr {whole}, i32 0, i32 {index}",
                        llvm_type(expr.ty)
                    ));
                    self.keep(&value, field.ty, &slot);
                }
                whole
            }
            ExprKind::Array(values) if values.iter().all(|v| is_fixed(self.module.program, v)) => {
                self.module.table(expr)
            }
            ExprKind::Array(values) => {
                let whole = self.room_for(expr.ty);
                for (index, value) in values.iter().enumerate() {
                    let new = self.value(value);
                    let slot = self.moved(&whole, value.ty, &index.to_string());
                    self.keep(&new, value.ty, &slot);
                }
                whole
            }
            ExprKind::Repeat(value) => self.repeat(value, expr.ty),
            ExprKind::Bytes(bytes) => self.module.bytes(bytes),
            ExprKind::View {
                base,
                length,
                start,
                end,
            } => self.view(base, *length, start.as_ref(), end.as_ref(), expr.span),
            ExprKind::Struct(fields) => {
                let ty = llvm_type(expr.ty);
                let mut whole = "zeroinitializer".to_string();
                for (index, field) in fields {
                    // The fields still missing are null.
                    self.hold(&whole, expr.ty);
                    let value = self.value(field);
                    self.waiting.pop();
                    let field = llvm_type(field.ty);
                    whole = self.assign(&format!(
                        "insertvalue {ty} {whole}, {field} {value}, {index}"
                    ));
                }
                whole
            }
            ExprKind::Field(base, index) => {
                let whole = self.value(base);
                let field = self.extract(&whole, base.ty, &[*index]);
                self.release_all(&whole, base.ty, Some(*index));
                field
            }
            ExprKind::List(values) => {
                if values.is_empty() {
                    return Some("@isimud_rt_empty_list".to_string());
                }
                // The runtime copies it before the first change.
                if is_fixed(self.module.program, expr) {
                    return Some(self.module.table(expr));
                }
                let list = self.reserve("@isimud_rt_empty_list", expr.ty, values.len());
                for (index, value) in values.iter().enumerate() {
                    self.hold(&list, expr.ty);
                    let new = self.value(value);
                    self.waiting.pop();
                    let slot = self.element(&list, value.ty, &index.to_string());
                    self.keep(&new, value.ty, &slot);
                    // Always up to date, in case an error releases the list.
                    self.set_length(&list, &(index + 1).to_string());
                }
                let element = [values[0].ty];
                if is_tracked(self.module.program, &element) {
                    self.line(&format!("call void @isimud_rt_track(ptr {list})"));
                }
                list
            }
            ExprKind::Null => "null".to_string(),
            ExprKind::FunctionAddress(id) => {
                let program = self.module.program;
                symbol(program, &program.functions[id.0])
            }
            ExprKind::CallPointer(function, args) => {
                let pointer = self.value(function);
                let values: Vec<_> = args.iter().map(|a| (self.value(a), a.ty)).collect();
                self.needs_target(&pointer, expr.span);
                let Type::Function(CallableId(id)) = function.ty else {
                    unreachable!("only pointers to functions are called");
                };
                let program = self.module.program;
                return self.call_c(&pointer, &program.callables[id].0, false, &values, expr.ty);
            }
            ExprKind::Asm(asm) => return self.asm(asm, expr.ty),
            ExprKind::Memory(action, ty, args) => {
                return self.memory(*action, *ty, args, expr.span);
            }
            ExprKind::Address(local, path) => self.locate(&Part::new(*local, path), false),
            ExprKind::Deref(base) if matches!(base.ty, Type::Class(_) | Type::Optional(_)) => {
                let object = self.value(base);
                self.needs_object(&object, base.ty, expr.span);
                let slot = self.element(&object, expr.ty, "0");
                let fields = self.load(&slot, expr.ty);
                self.retain_all(&fields, expr.ty);
                self.release(&object, Reference::List);
                fields
            }
            ExprKind::Deref(base) => {
                let pointer = self.value(base);
                self.needs_target(&pointer, expr.span);
                self.load(&pointer, expr.ty)
            }
            ExprKind::Offset(base, index, is_backwards) => {
                let pointer = self.value(base);
                let mut places = self.index(index);
                if *is_backwards {
                    places = self.assign(&format!("sub i64 0, {places}"));
                }
                self.moved(
                    &pointer,
                    element_type(self.module.program, base.ty),
                    &places,
                )
            }
            ExprKind::Do(statements, value) => {
                self.statements(statements);
                return self.expr(value);
            }
            ExprKind::Element(base, index) if base.ty == Type::String => {
                let text = self.value(base);
                self.hold(&text, base.ty);
                let value = self.index(index);
                self.waiting.pop();
                let length = self.assign(&format!("call i64 @isimud_rt_string_count(ptr {text})"));
                let start = self.position_in(&length, index, &value);
                let end = self.assign(&format!("add i64 {start}, 1"));
                let part = self.assign(&format!(
                    "call ptr @isimud_rt_string_part(ptr {text}, i64 {start}, i64 {end})"
                ));
                self.release(&text, Reference::String);
                part
            }
            ExprKind::Length(text) if text.ty == Type::String => {
                let value = self.value(text);
                let length = self.assign(&format!("call i64 @isimud_rt_string_count(ptr {value})"));
                self.release(&value, Reference::String);
                length
            }
            ExprKind::Element(base, index) if matches!(base.ty, Type::Pointer(_)) => {
                let pointer = self.value(base);
                let places = self.index(index);
                self.needs_target(&pointer, index.value.span);
                let slot = self.moved(&pointer, expr.ty, &places);
                self.load(&slot, expr.ty)
            }
            ExprKind::Element(base, index) if matches!(base.ty, Type::Array(_) | Type::View(_)) => {
                let value = self.value(base);
                let at = self.index(index);
                let (first, length, _) = self.items(&value, base.ty);
                let position = self.position_in(&length, index, &at);
                let slot = self.moved(&first, expr.ty, &position);
                self.load(&slot, expr.ty)
            }
            ExprKind::Element(base, index) => {
                let list = self.value(base);
                self.hold(&list, base.ty);
                let at = self.index(index);
                let position = self.position(&list, index, &at);
                self.waiting.pop();
                let slot = self.element(&list, expr.ty, &position);
                let value = self.load(&slot, expr.ty);
                self.retain_all(&value, expr.ty);
                self.release(&list, Reference::List);
                value
            }
            ExprKind::Map(pairs) => {
                let mut map = "@isimud_rt_empty_list".to_string();
                for (key, value) in pairs {
                    self.hold(&map, expr.ty);
                    let new_key = self.value(key);
                    self.hold(&new_key, key.ty);
                    let new = self.value(value);
                    self.waiting.pop();
                    self.waiting.pop();
                    map = self.add_to_map(&map, expr.ty, &new_key);
                    let slot = self.added_value(&map, expr.ty);
                    self.replace(&slot, &new, value.ty);
                }
                map
            }
            ExprKind::AtKey(base, key) => {
                let (map, wanted, owned) = self.look_at_both(base, key);
                let position = self.find_key(&map, base.ty, key.ty, &wanted);
                self.needs_key(&position, key.span);
                let slot = self.map_value(&map, base.ty, &position);
                let value = self.load(&slot, expr.ty);
                self.retain_all(&value, expr.ty);
                self.release_owned(&owned);
                value
            }
            ExprKind::HasKey(map, key) => {
                let (held, wanted, owned) = self.look_at_both(map, key);
                let position = self.find_key(&held, map.ty, key.ty, &wanted);
                self.release_owned(&owned);
                self.assign(&format!("icmp sge i64 {position}, 0"))
            }
            ExprKind::Get {
                map,
                key,
                otherwise,
            } => self.get(map, key, otherwise),
            ExprKind::Times(list, count) => {
                let value = self.value(list);
                self.hold(&value, list.ty);
                let count = self.value(count);
                self.waiting.pop();
                self.assign(&format!(
                    "call ptr @isimud_rt_list_times(ptr {value}, i64 {count})"
                ))
            }
            ExprKind::Entries(map, part) => {
                let value = self.value(map);
                let Type::List(ListId(id)) = expr.ty else {
                    unreachable!("the parts of a map are in a list");
                };
                let name = match part {
                    MapPart::Keys => "keys",
                    MapPart::Values => "values",
                };
                self.assign(&format!(
                    "call ptr @isimud_rt_map_{name}(ptr {value}, ptr @isimud.list.{id})"
                ))
            }
            ExprKind::Slice { list, start, end } => self.slice(list, start.as_ref(), end.as_ref()),
            ExprKind::Find(list, wanted) => {
                let value = self.value(list);
                self.hold(&value, list.ty);
                let wanted = self.value(wanted);
                self.waiting.pop();
                let position = self.find(&value, &wanted);
                self.release(&value, Reference::List);
                self.release(&wanted, Reference::List);
                position
            }
            ExprKind::Change {
                local,
                path,
                change,
            } => return self.change(&Part::new(*local, path), change, expr.span),
            ExprKind::Length(base) if matches!(base.ty, Type::Array(_) | Type::View(_)) => {
                if let (Some(part), Type::Array(_)) = (Part::of(base), base.ty) {
                    // Finding it checks the indexes on the way, without a copy.
                    self.locate(&part, false);
                    return Some(array_length(self.module.program, base.ty));
                }
                let value = self.value(base);
                self.items(&value, base.ty).1
            }
            ExprKind::Length(list) => {
                if let Some(part) = Part::of(list) {
                    let slot = self.locate(&part, false);
                    let list = self.assign(&format!("load ptr, ptr {slot}"));
                    return Some(self.length(&list));
                }
                let list = self.value(list);
                let length = self.length(&list);
                self.release(&list, Reference::List);
                length
            }
            ExprKind::Neg(operand) => {
                let value = self.value(operand);
                match expr.ty {
                    Type::Int(int) => self.checked("sub", int, "0", &value, expr.span),
                    Type::Decimal => {
                        let zero = decimal_constant(0, 0);
                        self.decimal_arith(ArithOp::Sub, &zero, &value, expr.span)
                    }
                    ty => self.assign(&format!("fneg {} {value}", llvm_type(ty))),
                }
            }
            ExprKind::Not(operand) => {
                let operand = self.value(operand);
                self.assign(&format!("xor i1 {operand}, true"))
            }
            ExprKind::Quotient(lhs, rhs) => {
                let left = self.value(lhs);
                let right = self.value(rhs);
                if matches!(rhs.ty, Type::Int(_)) {
                    let is_zero = self.compare(CompareOp::Eq, rhs.ty, &right, "0");
                    self.panic_if(&is_zero, "division by zero", expr.span);
                }
                let left = self.convert(&left, lhs.ty, Type::FLOAT, expr.span);
                let right = self.convert(&right, rhs.ty, Type::FLOAT, expr.span);
                self.assign(&format!("fdiv double {left}, {right}"))
            }
            ExprKind::Arith(op, lhs, rhs) => {
                let lhs = self.value(lhs);
                let rhs = self.value(rhs);
                self.arith(*op, expr.ty, &lhs, &rhs, expr.span)
            }
            ExprKind::Convert(operand) => {
                let value = self.value(operand);
                self.convert(&value, operand.ty, expr.ty, expr.span)
            }
            ExprKind::Compare(op, lhs, rhs) => {
                let ty = lhs.ty;
                let (lhs, rhs, owned) = self.look_at_both(lhs, rhs);
                if ty == Type::String && !matches!(op, CompareOp::Eq | CompareOp::Ne) {
                    let order = self.assign(&format!(
                        "call i32 @isimud_rt_string_compare(ptr {lhs}, ptr {rhs})"
                    ));
                    self.release_owned(&owned);
                    return Some(self.compare(*op, Type::signed(32), &order, "0"));
                }
                let is_equality = matches!(op, CompareOp::Eq | CompareOp::Ne);
                if let (Type::Struct(_), false) = (ty, is_equality) {
                    // `a <= b` is the opposite of `b < a`.
                    let is_swapped = matches!(op, CompareOp::Gt | CompareOp::Le);
                    let mut result = if is_swapped {
                        self.goes_before(&rhs, &lhs, ty, false)
                    } else {
                        self.goes_before(&lhs, &rhs, ty, false)
                    };
                    if matches!(op, CompareOp::Le | CompareOp::Ge) {
                        result = self.assign(&format!("xor i1 {result}, true"));
                    }
                    self.release_owned(&owned);
                    return Some(result);
                }
                if matches!(
                    ty,
                    Type::String
                        | Type::List(_)
                        | Type::Map(_)
                        | Type::Struct(_)
                        | Type::Array(_)
                        | Type::View(_)
                        | Type::Any
                        | Type::Interface(_)
                        | Type::Closure(_)
                        | Type::Class(_)
                        | Type::Optional(_)
                ) {
                    let equal = self.equals(&lhs, &rhs, ty);
                    self.release_owned(&owned);
                    if *op == CompareOp::Eq {
                        return Some(equal);
                    }
                    return Some(self.assign(&format!("xor i1 {equal}, true")));
                }
                self.compare(*op, ty, &lhs, &rhs)
            }
            ExprKind::And(lhs, rhs) => self.short_circuit(lhs, rhs, false),
            ExprKind::Or(lhs, rhs) => self.short_circuit(lhs, rhs, true),
            ExprKind::Call(id, args) => {
                let count = self.waiting.len();
                let (mut values, mut operands) = (Vec::new(), Vec::new());
                // What this function still has to release after the call.
                let mut lent = Vec::new();
                for (index, arg) in args.iter().enumerate() {
                    let is_lent = self.module.borrows.has(id.0, LocalId(index));
                    let seen = if is_lent {
                        self.lend(arg, *id, &args[index + 1..])
                    } else {
                        None
                    };
                    let value = if let Some(value) = seen {
                        value
                    } else {
                        let value = self.value(arg);
                        self.hold(&value, arg.ty);
                        if is_lent {
                            lent.push((value.clone(), arg.ty));
                        }
                        value
                    };
                    let program = self.module.program;
                    let ty = if program.functions[id.0].is_native {
                        c_type(arg.ty)
                    } else {
                        operand_type(program, arg.ty)
                    };
                    values.push(format!("{ty} {value}"));
                    operands.push((value, arg.ty));
                }
                self.waiting.truncate(count);
                self.waiting.extend(lent);
                let program = self.module.program;
                let function = &program.functions[id.0];
                let symbol = symbol(program, function);
                if function.linkage != Linkage::Isimud {
                    let fixed = &function.locals[..function.param_count];
                    let fixed: Vec<_> = fixed.iter().map(|param| param.ty).collect();
                    return self.call_c(&symbol, &fixed, is_variadic(function), &operands, expr.ty);
                }
                if function.is_native {
                    let ty = llvm_type(expr.ty);
                    let call = format!("call {ty} {symbol}({})", values.join(", "));
                    let result = if expr.ty == Type::Void {
                        self.line(&call);
                        None
                    } else {
                        Some(self.assign(&call))
                    };
                    if function.throws {
                        self.check_runtime_error(expr.span);
                    }
                    return result;
                }
                let returned = returned_type(program, function);
                let room = in_memory(program, expr.ty).then(|| self.room_for(expr.ty));
                if let Some(room) = &room {
                    values.insert(0, format!("ptr {room}"));
                }
                let has_value = expr.ty != Type::Void && room.is_none();
                let call = format!("call {returned} {symbol}({})", values.join(", "));
                if !function.throws {
                    let result = if has_value {
                        Some(self.assign(&call))
                    } else {
                        self.line(&call);
                        room
                    };
                    self.take_back(count);
                    return result;
                }
                let result = self.assign(&call);
                let error = if !has_value {
                    result.clone()
                } else {
                    self.assign(&format!("extractvalue {returned} {result}, 1"))
                };
                self.check_error(&error, None);
                self.take_back(count);
                if !has_value {
                    return room;
                }
                self.assign(&format!("extractvalue {returned} {result}, 0"))
            }
            ExprKind::Async(id, args) => self.start_task(*id, args, expr),
            ExprKind::Sync(op, operands) => return self.sync(*op, operands, expr),
            ExprKind::Next(local, channel) => {
                let ty = self.module.program.functions[self.function].locals[local.0].ty;
                let handle = self.value(channel);
                let room = self.room_for(ty);
                let found = self.assign(&format!(
                    "call i32 @isimud_rt_channel_next(ptr {handle}, ptr {room})"
                ));
                let is_found = self.assign(&format!("icmp ne i32 {found}, 0"));
                let (given, done) = (self.label("given"), self.label("done"));
                self.line(&format!("br i1 {is_found}, label %{given}, label %{done}"));
                self.start_block(given);
                let value = self.load(&room, ty);
                self.replace(&format!("%v{}", local.0), &value, ty);
                self.line(&format!("br label %{done}"));
                self.start_block(done);
                is_found
            }
            ExprKind::ToString(operand) => {
                let value = self.value(operand);
                self.text_of(&value, operand.ty, false)
            }
            ExprKind::ToAny(list) => self.value(list),
            ExprKind::NotNull(value) => {
                let object = self.value(value);
                self.needs_object(&object, value.ty, expr.span);
                object
            }
            ExprKind::Take(local) => self.take_out(*local, expr.ty),
            ExprKind::Lend(value) => self.value(value),
            ExprKind::ErrorValue(error) => {
                let error = self.assign(&format!("load ptr, ptr %v{}", error.0));
                let slot = self.assign(&format!("getelementptr %isimud.list, ptr {error}, i64 1"));
                let value = self.load(&slot, expr.ty);
                self.retain_all(&value, expr.ty);
                value
            }
            ExprKind::Described(ListId(id)) => {
                format!("ptrtoint (ptr @isimud.list.{id} to i64)")
            }
            ExprKind::IsError(error, ListId(id)) => {
                let error = self.assign(&format!("load ptr, ptr %v{}", error.0));
                let slot = self.assign(&format!(
                    "getelementptr %isimud.list, ptr {error}, i32 0, i32 3"
                ));
                let element = self.assign(&format!("load ptr, ptr {slot}{HEADER_ACCESS}"));
                self.assign(&format!("icmp eq ptr {element}, @isimud.list.{id}"))
            }
            ExprKind::Concat(parts) => {
                let mut parts = parts.iter();
                let first = parts.next().expect("there is something to join");
                let mut joined = self.value(first);
                for part in parts {
                    self.hold(&joined, expr.ty);
                    let part = self.value(part);
                    self.waiting.pop();
                    joined = self.append(&joined, &part, expr.ty);
                }
                joined
            }
            ExprKind::Assert(condition, detail) => {
                self.assert(condition, detail.as_deref(), expr.span);
                return None;
            }
            ExprKind::Print(arg, ends_line) => {
                // Together with the end of the line, so that threads do not mix their lines.
                let is_locked = arg.is_some() && self.module.program.has_threads();
                if let Some(arg) = arg {
                    self.print(arg);
                }
                let end = if *ends_line { "end_line" } else { "show" };
                self.line(&format!("call void @isimud_rt_{end}()"));
                if is_locked {
                    self.line("call void @isimud_rt_unlock_output()");
                }
                return None;
            }
        })
    }

    fn assert(&mut self, condition: &Expr, detail: Option<&Expr>, span: Span) {
        let is_true = self.value(condition);
        let (failed, ok) = (self.label("failed"), self.label("ok"));
        self.line(&format!("br i1 {is_true}, label %{ok}, label %{failed}"));
        self.start_block(failed);
        let source =
            &self.module.sources[self.file].text()[condition.span.start..condition.span.end];
        let source: Vec<_> = source.split_whitespace().collect();
        let start = format!("assertion failed: {}", source.join(" "));
        let end = self.place_text(span);
        let detail = detail.map_or("null".to_string(), |detail| self.value(detail));
        let (first, last) = (self.module.constant(&start), self.module.constant(&end));
        self.line(&format!(
            "call void @isimud_rt_failed_assert(ptr {first}, i64 {}, ptr {detail}, ptr {last}, i64 {})",
            start.len(),
            end.len()
        ));
        self.line("unreachable");
        self.start_block(ok);
    }

    pub(super) fn asm(&mut self, asm: &Asm, result: Type) -> Option<String> {
        let mut constraints = Vec::new();
        let mut results = Vec::new();
        if let Some(register) = &asm.output {
            constraints.push(format!("={{{register}}}"));
            results.push(llvm_type(result).to_string());
        }
        let mut values = Vec::new();
        let mut last = Vec::new();
        for (register, value) in &asm.inputs {
            let ty = llvm_type(value.ty);
            // LLVM trusts that a register it filled stays the same, unless it is a result.
            if asm.changes.contains(register) {
                constraints.push(format!("={{{register}}}"));
                results.push(ty.to_string());
            }
            last.push(format!("{{{register}}}"));
            values.push(format!("{ty} {}", self.value(value)));
        }
        let is_input = |name: &String| asm.inputs.iter().any(|(register, _)| register == name);
        for register in asm.changes.iter().filter(|name| !is_input(name)) {
            last.push(format!("~{{{register}}}"));
        }
        last.push("~{memory}".to_string());
        let dialect = if self.module.target.is_x86() {
            last.extend(["~{dirflag}", "~{fpsr}", "~{flags}"].map(String::from));
            " inteldialect"
        } else {
            last.push("~{cc}".to_string());
            ""
        };
        constraints.extend(last);
        let ty = match &results[..] {
            [] => "void".to_string(),
            [ty] => ty.clone(),
            _ => format!("{{ {} }}", results.join(", ")),
        };
        // A `$` stands for a value there.
        let text = escape(asm.text.replace('$', "$$").as_bytes());
        let call = format!(
            "call {ty} asm sideeffect{dialect} \"{text}\", \"{}\"({})",
            constraints.join(","),
            values.join(", ")
        );
        if results.is_empty() {
            self.line(&call);
            return None;
        }
        let value = self.assign(&call);
        asm.output.as_ref()?;
        if results.len() == 1 {
            return Some(value);
        }
        Some(self.assign(&format!("extractvalue {ty} {value}, 0")))
    }

    /// Calls a function the way C does. It has parameters of the types in `fixed`, and takes
    /// more values if it `is_variadic`.
    pub(super) fn call_c(
        &mut self,
        function: &str,
        fixed: &[Type],
        is_variadic: bool,
        args: &[(String, Type)],
        result: Type,
    ) -> Option<String> {
        let mut values = Vec::new();
        for (index, (value, ty)) in args.iter().enumerate() {
            let (mut value, mut ty) = (value.clone(), *ty);
            if index >= fixed.len() {
                // C passes small numbers on as larger ones where the type is not known.
                let wide = match ty {
                    Type::Bool => Type::signed(32),
                    Type::Int(int) if int.bits < 32 => Type::signed(32),
                    Type::Float(32) => Type::FLOAT,
                    _ => ty,
                };
                if wide != ty {
                    let instruction = match ty {
                        Type::Float(_) => "fpext",
                        Type::Int(int) if int.signed => "sext",
                        _ => "zext",
                    };
                    let (from, to) = (llvm_type(ty), llvm_type(wide));
                    value = self.assign(&format!("{instruction} {from} {value} to {to}"));
                    ty = wide;
                }
            }
            values.push(format!("{} {value}", c_type(ty)));
        }
        let mut types = String::new();
        if is_variadic {
            let fixed: Vec<_> = fixed.iter().map(|ty| llvm_type(*ty)).collect();
            let comma = if fixed.is_empty() { "" } else { ", " };
            types = format!(" ({}{comma}...)", fixed.join(", "));
        }
        let call = format!(
            "call {}{types} {function}({})",
            c_result(result),
            values.join(", ")
        );
        if result == Type::Void {
            self.line(&call);
            return None;
        }
        Some(self.assign(&call))
    }

    /// Writes a value. The parts of a joined text are written one by one, without
    /// joining them in memory, but only once all of them are known.
    pub(super) fn print(&mut self, arg: &Expr) {
        let parts = match &arg.kind {
            ExprKind::Concat(parts) => parts.as_slice(),
            _ => std::slice::from_ref(arg),
        };
        let count = self.waiting.len();
        let mut values = Vec::new();
        for part in parts {
            let part = match &part.kind {
                ExprKind::ToString(operand)
                    if !matches!(
                        operand.ty,
                        Type::List(_)
                            | Type::Map(_)
                            | Type::Struct(_)
                            | Type::Array(_)
                            | Type::View(_)
                            | Type::Error
                            | Type::Any
                            | Type::Interface(_)
                            | Type::Closure(_)
                            | Type::Class(_)
                            | Type::Optional(_)
                    ) =>
                {
                    operand
                }
                _ => part,
            };
            let value = self.value(part);
            self.hold(&value, part.ty);
            values.push((value, part.ty));
        }
        self.waiting.truncate(count);
        if self.module.program.has_threads() {
            self.line("call void @isimud_rt_lock_output()");
        }
        for (value, ty) in values {
            let (kind, argument) = self.typed_argument(&value, ty);
            self.line(&format!("call void @isimud_rt_print_{kind}({argument})"));
        }
    }

    /// The text of a value, which it takes over. With `is_inside`, it is a part of another
    /// value, where strings have quotes.
    pub(super) fn text_of(&mut self, value: &str, ty: Type, is_inside: bool) -> String {
        let ty = seen(ty);
        if let Type::Sync(id) = ty {
            // Only an `any` can lead here.
            self.release(value, Reference::Handle);
            return self.module.string(self.module.program.syncs[id.0].0.name());
        }
        if let Type::Struct(StructId(id)) = ty {
            let ty = operand_type(self.module.program, ty);
            return self.assign(&format!("call ptr @isimud.text.{id}({ty} {value})"));
        }
        if matches!(ty, Type::Array(_) | Type::View(_)) {
            let (first, length, element) = self.items(value, ty);
            return self.assign(&format!(
                "call ptr @isimud_rt_string_from_items(ptr {first}, i64 {length}, ptr {element})"
            ));
        }
        let (kind, argument) = self.typed_argument(value, ty);
        self.assign(&if ty.is_boxed() && is_inside
            || matches!(ty, Type::Class(_) | Type::Optional(_))
        {
            format!("call ptr @isimud_rt_string_from_any({argument})")
        } else if ty == Type::String && is_inside {
            format!("call ptr @isimud_rt_string_quote({argument})")
        } else if ty == Type::Char && is_inside {
            format!("call ptr @isimud_rt_string_quote_char({argument})")
        } else {
            format!("call ptr @isimud_rt_string_from_{kind}({argument})")
        })
    }

    pub(super) fn typed_argument(&mut self, value: &str, ty: Type) -> (&'static str, String) {
        match ty {
            Type::Int(int) if int.bits == 128 => {
                let kind = if int.signed { "i128" } else { "u128" };
                (kind, self.halves(value))
            }
            Type::Int(int) => {
                let (kind, extend) = if int.signed {
                    ("int", "sext")
                } else {
                    ("uint", "zext")
                };
                let wide = if int.bits == 64 {
                    value.to_string()
                } else {
                    let narrow = llvm_type(ty);
                    self.assign(&format!("{extend} {narrow} {value} to i64"))
                };
                (kind, format!("i64 {wide}"))
            }
            Type::Float(32) => ("f32", format!("float {value}")),
            Type::Float(_) => ("float", format!("double {value}")),
            Type::Decimal => ("decimal", self.decimal_parts(value)),
            Type::Bool => {
                let wide = self.assign(&format!("zext i1 {value} to i32"));
                ("bool", format!("i32 {wide}"))
            }
            Type::Char => ("char", format!("i32 {value}")),
            Type::String => ("string", format!("ptr {value}")),
            Type::List(_) => ("list", format!("ptr {value}")),
            Type::Map(_) => ("map", format!("ptr {value}")),
            Type::Error
            | Type::Any
            | Type::Interface(_)
            | Type::Closure(_)
            | Type::Class(_)
            | Type::Optional(_) => ("error", format!("ptr {value}")),
            Type::Pointer(_) | Type::Function(_) => ("pointer", format!("ptr {value}")),
            Type::Struct(_)
            | Type::Array(_)
            | Type::View(_)
            | Type::Sync(_)
            | Type::Owner(_)
            | Type::Loan(..)
            | Type::Void => {
                unreachable!("these are turned into text first, and `void` has no values")
            }
        }
    }

    /// Emits `&&` or `||`. `decisive` is the left value that settles the
    /// result without evaluating the right side.
    pub(super) fn short_circuit(&mut self, lhs: &Expr, rhs: &Expr, decisive: bool) -> String {
        let lhs = self.value(lhs);
        let from_lhs = self.block.clone();
        let right = self.label("rhs");
        let done = self.label("done");
        if decisive {
            self.line(&format!("br i1 {lhs}, label %{done}, label %{right}"));
        } else {
            self.line(&format!("br i1 {lhs}, label %{right}, label %{done}"));
        }

        self.start_block(right);
        let rhs = self.value(rhs);
        // Evaluating the right side may itself have started new blocks.
        let from_rhs = self.block.clone();
        self.line(&format!("br label %{done}"));

        self.start_block(done);
        self.assign(&format!(
            "phi i1 [ {decisive}, %{from_lhs} ], [ {rhs}, %{from_rhs} ]"
        ))
    }

    /// Whether two values, which it borrows, are equal.
    pub(super) fn equals(&mut self, left: &str, right: &str, ty: Type) -> String {
        let ty = seen(ty);
        if matches!(ty, Type::Array(_) | Type::View(_)) {
            let (left, count, element) = self.items(left, ty);
            let (right, other, _) = self.items(right, ty);
            let equal = self.assign(&format!(
                "call i32 @isimud_rt_items_equal(ptr {left}, i64 {count}, ptr {right}, \
                 i64 {other}, ptr {element})"
            ));
            return self.assign(&format!("icmp ne i32 {equal}, 0"));
        }
        let name = match ty {
            Type::String => "isimud_rt_string_equals".to_string(),
            Type::List(_) => "isimud_rt_list_equals".to_string(),
            Type::Map(_) => "isimud_rt_map_equals".to_string(),
            Type::Any | Type::Interface(_) | Type::Closure(_) => "isimud_rt_any_equals".to_string(),
            Type::Struct(StructId(id)) => format!("isimud.equal.{id}"),
            _ => return self.compare(CompareOp::Eq, ty, left, right),
        };
        let ty = operand_type(self.module.program, ty);
        let equal = self.assign(&format!("call i32 @{name}({ty} {left}, {ty} {right})"));
        self.assign(&format!("icmp ne i32 {equal}, 0"))
    }

    /// Calculates with two numbers of a type.
    pub(super) fn arith(
        &mut self,
        op: ArithOp,
        ty: Type,
        lhs: &str,
        rhs: &str,
        span: Span,
    ) -> String {
        match ty {
            Type::Int(int) => self.int_arith(op, int, lhs, rhs, span),
            Type::Decimal => self.decimal_arith(op, lhs, rhs, span),
            ty => {
                let llvm = llvm_type(ty);
                let instruction = match op {
                    ArithOp::FloorDiv => "call double @isimud_rt_floor_div(",
                    ArithOp::FloorRem => "call double @isimud_rt_floor_rem(",
                    ArithOp::Pow => "call double @isimud_rt_float_power(",
                    ArithOp::Add => "fadd",
                    ArithOp::Sub => "fsub",
                    ArithOp::Mul => "fmul",
                    ArithOp::Div => "fdiv",
                    ArithOp::Rem => "frem",
                    ArithOp::BitAnd
                    | ArithOp::BitOr
                    | ArithOp::BitXor
                    | ArithOp::ShiftLeft
                    | ArithOp::ShiftRight => unreachable!("only integers have bits"),
                };
                if instruction.ends_with('(') {
                    // For `f32` too: rounding the more exact result once more
                    // gives the nearest value.
                    let lhs = self.convert(lhs, ty, Type::FLOAT, span);
                    let rhs = self.convert(rhs, ty, Type::FLOAT, span);
                    let result = self.assign(&format!("{instruction}double {lhs}, double {rhs})"));
                    self.convert(&result, Type::FLOAT, ty, span)
                } else {
                    self.assign(&format!("{instruction} {llvm} {lhs}, {rhs}"))
                }
            }
        }
    }

    /// Evaluates two values that are only looked at. Those that stay where they are meanwhile need
    /// no reference of their own. The others are in the last part, for `release_owned`.
    fn look_at_both(&mut self, lhs: &Expr, rhs: &Expr) -> (String, String, Vec<(String, Type)>) {
        let mut owned = Vec::new();
        let looked = if is_still(rhs) {
            self.look_at(lhs)
        } else {
            None
        };
        let left = looked.unwrap_or_else(|| {
            let value = self.value(lhs);
            owned.push((value.clone(), lhs.ty));
            value
        });
        let count = self.waiting.len();
        self.waiting.extend(owned.iter().cloned());
        let right = self.look_at(rhs).unwrap_or_else(|| {
            let value = self.value(rhs);
            owned.push((value.clone(), rhs.ty));
            value
        });
        self.waiting.truncate(count);
        (left, right, owned)
    }

    /// Reads a part of a variable without a reference of its own.
    pub(super) fn look_at(&mut self, expr: &Expr) -> Option<String> {
        if in_memory(self.module.program, expr.ty) || !is_still(expr) {
            return None;
        }
        let slot = self.locate(&Part::of(expr)?, false);
        Some(self.load(&slot, expr.ty))
    }

    /// Reads an argument that its variable holds until the call is over, so that it needs no
    /// reference of its own. `later` are the arguments after it in the call of `called`.
    fn lend(&mut self, arg: &Expr, called: FunctionId, later: &[Expr]) -> Option<String> {
        match &arg.kind {
            ExprKind::Str(text) => return Some(self.module.string(text)),
            // These keep the reference as it is.
            ExprKind::ToAny(inner) => return self.lend(inner, called, later),
            ExprKind::NotNull(inner) => {
                let object = self.lend(inner, called, later)?;
                self.needs_object(&object, inner.ty, arg.span);
                return Some(object);
            }
            // The call is all that needs it, so it can be freed right afterwards.
            ExprKind::Local(local) if self.moves.is_read_once(*local) => return None,
            _ => {}
        }
        let program = self.module.program;
        if !self
            .module
            .borrows
            .stays(program, self.function, arg, called, later)
        {
            return None;
        }
        self.look_at(arg)
    }

    /// Releases what waited for a call to end, from this position on.
    fn take_back(&mut self, start: usize) {
        for (value, ty) in self.waiting.split_off(start).into_iter().rev() {
            self.release_all(&value, ty, None);
        }
    }

    fn release_owned(&mut self, owned: &[(String, Type)]) {
        for (value, ty) in owned {
            self.release_all(value, *ty, None);
        }
    }

    /// Whether a value comes before another one. For tuples the first values that differ
    /// decide. Takes over neither. To sort, NaN comes last, while `<` is false for it.
    pub(super) fn goes_before(&mut self, left: &str, right: &str, ty: Type, sorts: bool) -> String {
        let id = match ty {
            Type::Struct(id) => id,
            Type::String => {
                let order = self.assign(&format!(
                    "call i32 @isimud_rt_string_compare(ptr {left}, ptr {right})"
                ));
                return self.compare(CompareOp::Lt, Type::signed(32), &order, "0");
            }
            Type::Float(_) if sorts => {
                let ty = llvm_type(ty);
                let is_less = self.assign(&format!("fcmp olt {ty} {left}, {right}"));
                let is_number = self.assign(&format!("fcmp ord {ty} {left}, {left}"));
                let is_nan = self.assign(&format!("fcmp uno {ty} {right}, {right}"));
                let is_last = self.assign(&format!("and i1 {is_number}, {is_nan}"));
                return self.assign(&format!("or i1 {is_less}, {is_last}"));
            }
            _ => return self.compare(CompareOp::Lt, ty, left, right),
        };
        let fields = self.module.program.structs[id.0].fields.clone();
        let mut result = "false".to_string();
        for (index, field) in fields.into_iter().enumerate().rev() {
            let a = self.extract(left, ty, &[index]);
            let b = self.extract(right, ty, &[index]);
            let is_less = self.goes_before(&a, &b, field, sorts);
            let is_equal = if sorts {
                self.sorts_alike(&a, &b, field)
            } else {
                self.equals(&a, &b, field)
            };
            let rest = self.assign(&format!("and i1 {is_equal}, {result}"));
            result = self.assign(&format!("or i1 {is_less}, {rest}"));
        }
        result
    }

    /// Whether two values have the same place in a sorted list, which all NaN share.
    pub(super) fn sorts_alike(&mut self, left: &str, right: &str, ty: Type) -> String {
        match ty {
            Type::Float(_) => {
                let equal = self.compare(CompareOp::Eq, ty, left, right);
                let ty = llvm_type(ty);
                let left = self.assign(&format!("fcmp uno {ty} {left}, {left}"));
                let right = self.assign(&format!("fcmp uno {ty} {right}, {right}"));
                let are_nan = self.assign(&format!("and i1 {left}, {right}"));
                self.assign(&format!("or i1 {equal}, {are_nan}"))
            }
            Type::Struct(id) => {
                let fields = self.module.program.structs[id.0].fields.clone();
                let mut result = "true".to_string();
                for (index, field) in fields.into_iter().enumerate() {
                    let a = self.extract(left, ty, &[index]);
                    let b = self.extract(right, ty, &[index]);
                    let alike = self.sorts_alike(&a, &b, field);
                    result = self.assign(&format!("and i1 {result}, {alike}"));
                }
                result
            }
            _ => self.equals(left, right, ty),
        }
    }

    pub(super) fn compare(&mut self, op: CompareOp, ty: Type, lhs: &str, rhs: &str) -> String {
        let name = match op {
            CompareOp::Eq => "eq",
            CompareOp::Ne => "ne",
            CompareOp::Lt => "lt",
            CompareOp::Le => "le",
            CompareOp::Gt => "gt",
            CompareOp::Ge => "ge",
        };
        if ty == Type::Decimal {
            let (left, right) = (self.decimal_parts(lhs), self.decimal_parts(rhs));
            self.module.intrinsics.insert(
                "declare i32 @isimud_rt_decimal_compare(i64, i64, i64, i64, i64, i64)\n"
                    .to_string(),
            );
            let order = self.assign(&format!(
                "call i32 @isimud_rt_decimal_compare({left}, {right})"
            ));
            return self.compare(op, Type::signed(32), &order, "0");
        }
        let is_equality = matches!(op, CompareOp::Eq | CompareOp::Ne);
        let (instruction, prefix) = match ty {
            // Every comparison with NaN is false, except `!=`.
            Type::Float(_) if op == CompareOp::Ne => ("fcmp", "u"),
            Type::Float(_) => ("fcmp", "o"),
            _ if is_equality => ("icmp", ""),
            Type::Int(IntType { signed: false, .. }) => ("icmp", "u"),
            _ => ("icmp", "s"),
        };
        let ty = llvm_type(ty);
        self.assign(&format!("{instruction} {prefix}{name} {ty} {lhs}, {rhs}"))
    }
}

/// Whether evaluating this changes and frees nothing.
pub(super) fn is_still(expr: &Expr) -> bool {
    match &expr.kind {
        ExprKind::Int(_)
        | ExprKind::Float(_)
        | ExprKind::Decimal(..)
        | ExprKind::Bool(_)
        | ExprKind::Str(_)
        | ExprKind::Null
        | ExprKind::Local(_) => true,
        ExprKind::Field(..) | ExprKind::Deref(_) | ExprKind::Element(..) | ExprKind::AtKey(..) => {
            expr.children().into_iter().all(is_still)
        }
        _ => false,
    }
}
