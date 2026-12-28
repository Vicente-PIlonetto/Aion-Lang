//! Tasks, and the values that threads share.

use super::*;

impl Body<'_, '_> {
    /// Makes each reference in the value at an address ready for another thread.
    pub(super) fn move_all(&mut self, slot: &str, ty: Type) {
        for (path, kind) in references(self.module.program, ty) {
            if let Reference::Owner(_) = kind {
                unreachable!("the checker keeps owners in their thread");
            }
            let mut place = slot.to_string();
            if !path.is_empty() {
                let mut instruction = format!(
                    "getelementptr inbounds {}, ptr {slot}, i32 0",
                    llvm_type(ty)
                );
                for index in path {
                    let _ = write!(instruction, ", i32 {index}");
                }
                place = self.assign(&instruction);
            }
            let kind = kind.name();
            self.line(&format!("call void @isimud_rt_{kind}_move(ptr {place})"));
        }
    }

    /// Runs a function in another thread and gives its task.
    pub(super) fn start_task(&mut self, id: FunctionId, args: &[Expr], call: &Expr) -> String {
        let program = self.module.program;
        let function = &program.functions[id.0];
        let types: Vec<_> = args.iter().map(|arg| llvm_type(arg.ty)).collect();
        let whole = format!("{{ {} }}", types.join(", "));
        let room = format!("%{}", self.label("arguments"));
        self.room += args
            .iter()
            .map(|arg| most_bytes(program, arg.ty))
            .sum::<u64>();
        let _ = writeln!(self.slots, "  {room} = alloca {whole}");
        let count = self.waiting.len();
        let mut values = Vec::new();
        for arg in args {
            let value = self.value(arg);
            self.hold(&value, arg.ty);
            values.push(value);
        }
        self.waiting.truncate(count);
        for (index, (value, arg)) in values.iter().zip(args).enumerate() {
            let slot = self.assign(&format!(
                "getelementptr inbounds {whole}, ptr {room}, i32 0, i32 {index}"
            ));
            self.keep(value, arg.ty, &slot);
        }

        let name = format!("@isimud.task.{}", self.module.task_count);
        self.module.task_count += 1;
        let file = self.file;
        let mut body = Body::new(&mut *self.module);
        body.file = file;
        let mut slots = Vec::new();
        for index in 0..args.len() {
            slots.push(body.assign(&format!(
                "getelementptr inbounds {whole}, ptr %arguments, i32 0, i32 {index}"
            )));
        }
        let mut operands = Vec::new();
        let is_elsewhere = in_memory(program, function.result);
        if is_elsewhere {
            operands.push("ptr %result".to_string());
        }
        for (slot, arg) in slots.iter().zip(args) {
            let value = body.load(slot, arg.ty);
            let ty = if function.is_native {
                c_type(arg.ty)
            } else {
                operand_type(program, arg.ty)
            };
            operands.push(format!("{ty} {value}"));
        }
        let symbol = symbol(program, function);
        let returned = if function.is_native {
            llvm_type(function.result)
        } else {
            returned_type(program, function)
        };
        let has_value = function.result != Type::Void && !is_elsewhere;
        let instruction = format!("call {returned} {symbol}({})", operands.join(", "));
        let mut error = "null".to_string();
        let mut value = None;
        if returned == "void" {
            body.line(&instruction);
        } else {
            let given = body.assign(&instruction);
            if !function.throws || function.is_native {
                value = Some(given);
            } else if has_value {
                error = body.assign(&format!("extractvalue {returned} {given}, 1"));
                value = Some(body.assign(&format!("extractvalue {returned} {given}, 0")));
            } else {
                error = given;
            }
        }
        if let Some(value) = value.filter(|_| has_value) {
            body.keep(&value, function.result, "%result");
        }
        if function.is_native && function.throws {
            body.note_place(call.span);
            error = body.assign("call ptr @isimud_rt_take_error()");
        }
        body.line(&format!("ret ptr {error}"));
        let run = format!(
            "\ndefine internal ptr {name}(ptr %arguments, ptr %result) {{\nentry:\n{}{}}}\n",
            body.slots, body.code
        );
        self.module.tasks.push_str(&run);

        let mut moving = "null".to_string();
        if args
            .iter()
            .any(|arg| !references(program, arg.ty).is_empty())
        {
            let mut body = Body::new(&mut *self.module);
            for (index, arg) in args.iter().enumerate() {
                let slot = body.assign(&format!(
                    "getelementptr inbounds {whole}, ptr %arguments, i32 0, i32 {index}"
                ));
                body.move_all(&slot, arg.ty);
            }
            body.line("ret void");
            moving = format!("{name}.move");
            let code = format!(
                "\ndefine internal void {moving}(ptr %arguments) {{\nentry:\n{}{}}}\n",
                body.slots, body.code
            );
            self.module.tasks.push_str(&code);
        }
        let size = if args.is_empty() {
            "0".to_string()
        } else {
            format!("ptrtoint (ptr getelementptr ({whole}, ptr null, i32 1) to i64)")
        };
        let element = self.element_of(function.result);
        self.assign(&format!(
            "call ptr @isimud_rt_task_start(ptr {room}, i64 {size}, ptr {moving}, ptr {name}, \
             ptr {element})"
        ))
    }

    /// What the runtime knows about values of a type, as the elements of a list.
    pub(super) fn element_of(&self, ty: Type) -> String {
        if ty == Type::Void {
            return "null".to_string();
        }
        let mut lists = self.module.program.lists.iter();
        let index = lists.position(|element| *element == ty);
        let index = index.expect("there is a type of list for the value of each handle");
        format!("@isimud.list.{index}")
    }

    /// Does something with a `Task`, `Shared` or `Channel`.
    pub(super) fn sync(&mut self, op: SyncOp, operands: &[Expr], expr: &Expr) -> Option<String> {
        let count = self.waiting.len();
        let mut values = Vec::new();
        for operand in operands {
            let value = self.value(operand);
            self.hold(&value, operand.ty);
            values.push(value);
        }
        self.waiting.truncate(count);
        if op == SyncOp::New {
            let Type::Sync(id) = expr.ty else {
                unreachable!("it makes a handle");
            };
            let (kind, ty) = self.module.program.syncs[id.0];
            let element = self.element_of(ty);
            return Some(if kind == SyncKind::Channel {
                let room = values.first().map_or("-1", String::as_str);
                self.assign(&format!(
                    "call ptr @isimud_rt_channel_new(i64 {room}, ptr {element})"
                ))
            } else {
                let slot = self.room_for(ty);
                self.keep(&values[0], ty, &slot);
                self.assign(&format!(
                    "call ptr @isimud_rt_shared_new(ptr {slot}, ptr {element})"
                ))
            });
        }
        let handle = &values[0];
        if op == SyncOp::Close {
            self.line(&format!("call void @isimud_rt_channel_close(ptr {handle})"));
            return None;
        }
        if let Some(value) = values.get(1) {
            let slot = self.room_for(operands[1].ty);
            self.keep(value, operands[1].ty, &slot);
            let name = match op {
                SyncOp::Set => "shared_set",
                SyncOp::Unlock => "shared_unlock",
                _ => "channel_send",
            };
            self.line(&format!(
                "call void @isimud_rt_{name}(ptr {handle}, ptr {slot})"
            ));
            return None;
        }
        let slot = if expr.ty == Type::Void {
            "null".to_string()
        } else {
            self.room_for(expr.ty)
        };
        match op {
            SyncOp::Get => self.line(&format!(
                "call void @isimud_rt_shared_get(ptr {handle}, ptr {slot})"
            )),
            SyncOp::Lock => self.line(&format!(
                "call void @isimud_rt_shared_lock(ptr {handle}, ptr {slot})"
            )),
            SyncOp::Receive => {
                let error = self.assign(&format!(
                    "call ptr @isimud_rt_channel_receive(ptr {handle}, ptr {slot})"
                ));
                self.check_error(&error, Some(expr.span));
            }
            _ => {
                let error = self.assign(&format!(
                    "call ptr @isimud_rt_task_await(ptr {handle}, ptr {slot})"
                ));
                self.check_error(&error, None);
            }
        }
        (expr.ty != Type::Void).then(|| self.load(&slot, expr.ty))
    }
}
