//! Statements, and how a function is left.

use super::*;

impl Body<'_, '_> {
    /// Emits statements up to the first that no path reaches.
    pub(super) fn statements(&mut self, statements: &[Stmt]) {
        let scope = self.block_scope();
        self.scope.depth += 1;
        self.statements_here(statements);
        self.scope.depth -= 1;
        self.close_scope(scope);
    }

    /// The same without a scope for the variables declared in them.
    fn statements_here(&mut self, statements: &[Stmt]) {
        for statement in statements {
            if self.terminated {
                return;
            }
            self.statement(statement);
            match statement {
                Stmt::Store { local, .. } | Stmt::Declare(local) => self.declare_variable(*local),
                Stmt::StoreAll(stores) => {
                    for (local, ..) in stores {
                        self.declare_variable(*local);
                    }
                }
                _ => {}
            }
        }
    }

    pub(super) fn jump(&mut self, label: &str) {
        if !self.terminated {
            self.line(&format!("br label %{label}"));
            self.terminated = true;
        }
    }

    pub(super) fn if_statement(&mut self, branches: &[(Expr, Vec<Stmt>)], otherwise: &[Stmt]) {
        let end = self.label("endif");
        let mut reaches_end = false;
        for (condition, body) in branches {
            self.move_to(condition.span);
            let condition = self.value(condition);
            let then = self.label("then");
            let next = self.label("else");
            self.line(&format!("br i1 {condition}, label %{then}, label %{next}"));

            self.start_block(then);
            self.statements(body);
            reaches_end |= !self.terminated;
            self.jump(&end);
            self.start_block(next);
        }
        self.statements(otherwise);
        reaches_end |= !self.terminated;
        self.jump(&end);
        if reaches_end {
            self.start_block(end);
        }
    }

    pub(super) fn loop_statement(
        &mut self,
        condition: Option<&Expr>,
        body: &[Stmt],
        step: &[Stmt],
    ) {
        let next = self.label("loop");
        let again = if step.is_empty() {
            next.clone()
        } else {
            self.label("step")
        };
        let end = self.label("endloop");
        self.jump(&next);
        self.start_block(next.clone());
        if let Some(condition) = condition {
            self.move_to(condition.span);
            let condition = self.value(condition);
            let inside = self.label("body");
            self.line(&format!("br i1 {condition}, label %{inside}, label %{end}"));
            self.start_block(inside);
        }

        self.loops.push(LoopLabels {
            cleanups: self.cleanups.len(),
            next: again.clone(),
            end: end.clone(),
            has_break: false,
        });
        self.statements(body);
        self.jump(&again);
        if !step.is_empty() {
            self.start_block(again);
            self.statements(step);
            self.jump(&next);
        }
        let has_break = self.loops.pop().is_some_and(|labels| labels.has_break);
        if condition.is_some() || has_break {
            self.start_block(end);
        }
    }

    pub(super) fn for_statement(
        &mut self,
        variable: LocalId,
        start: &Expr,
        end: &Expr,
        inclusive: bool,
        body: &[Stmt],
    ) {
        let slot = format!("%v{}", variable.0);
        let int = start.ty;
        let (place, scope) = (start.span, self.block_scope());
        let ty = llvm_type(int);
        let start = self.value(start);
        let last = self.value(end);
        let head = self.label("for");
        let inside = self.label("body");
        let next = self.label("next");
        let end = self.label("endfor");

        self.line(&format!("store {ty} {start}, ptr {slot}"));
        self.jump(&head);
        self.start_block(head.clone());
        let current = self.assign(&format!("load {ty}, ptr {slot}"));
        let op = if inclusive {
            CompareOp::Le
        } else {
            CompareOp::Lt
        };
        let more = self.compare(op, int, &current, &last);
        self.line(&format!("br i1 {more}, label %{inside}, label %{end}"));

        self.start_block(inside);
        self.declare_variable(variable);
        self.loops.push(LoopLabels {
            cleanups: self.cleanups.len(),
            next: next.clone(),
            end: end.clone(),
            has_break: false,
        });
        self.statements(body);
        self.loops.pop();
        self.jump(&next);

        self.close_scope(scope);
        self.move_to(place);
        self.start_block(next);
        if inclusive {
            // Stop before adding, since the last value may be the largest of its type.
            let is_last = self.assign(&format!("icmp eq {ty} {current}, {last}"));
            let step = self.label("step");
            self.line(&format!("br i1 {is_last}, label %{end}, label %{step}"));
            self.start_block(step);
        }
        let following = self.assign(&format!("add {ty} {current}, 1"));
        self.line(&format!("store {ty} {following}, ptr {slot}"));
        self.jump(&head);
        self.start_block(end);
    }

    pub(super) fn statement(&mut self, statement: &Stmt) {
        match statement {
            Stmt::Store { local, path, value } if path.is_empty() && self.borrows(*local) => {
                // Only an empty list, which nothing counts, is not somewhere already.
                let held = self.look_at(value).unwrap_or_else(|| self.value(value));
                self.keep(&held, value.ty, &format!("%v{}", local.0));
            }
            Stmt::Store { local, path, value } => {
                let program = self.module.program;
                let moved = if path.is_empty() {
                    self.moves.call_for(program, *local, value)
                } else {
                    None
                };
                self.store(&Part::new(*local, path), moved.as_ref().unwrap_or(value));
            }
            Stmt::StoreAll(stores) => self.store_all(stores),
            Stmt::Append { local, path, value } => self.push(&Part::new(*local, path), value),
            Stmt::Return(None) => {
                self.leave(None);
            }
            Stmt::Return(Some(value)) => {
                let result = match value.kind {
                    // The variable ends here, unless a `finally` can still read it.
                    ExprKind::Local(local)
                        if self.cleanups.is_empty()
                            && !self.is_global(local)
                            && !self.borrows(local) =>
                    {
                        self.take_out(local, value.ty)
                    }
                    _ => self.value(value),
                };
                self.leave(Some((&result, value.ty)));
            }
            Stmt::If {
                branches,
                otherwise,
            } => self.if_statement(branches, otherwise),
            Stmt::Loop {
                condition,
                body,
                step,
            } => self.loop_statement(condition.as_ref(), body, step),
            Stmt::Declare(local) => {
                self.release_places(&(local.0..local.0 + 1));
                let ty = self.module.program.functions[self.function].locals[local.0].ty;
                self.clear(&format!("%v{}", local.0), ty);
            }
            Stmt::For {
                variable,
                start,
                end,
                inclusive,
                body,
            } => self.for_statement(*variable, start, end, *inclusive, body),
            Stmt::Throw(error) => {
                let mut value = self.value(error);
                if error.ty == Type::String {
                    value = self.assign(&format!("call ptr @isimud_rt_error(ptr {value})"));
                }
                self.note_place(error.span);
                self.fail(&value);
            }
            Stmt::PassOn(error) => {
                let error = self.take_out(*error, Type::Error);
                self.fail(&error);
            }
            Stmt::Try {
                body,
                error,
                handler,
                ..
            } => self.try_statement(body, *error, handler),
            Stmt::Finally { body, error, last } => self.finally_statement(body, *error, last),
            // Without that at the end, its variables are for what comes afterwards.
            Stmt::Block(statements) if matches!(statements.last(), Some(Stmt::Release(_))) => {
                self.statements(statements);
            }
            Stmt::Block(statements) => self.statements_here(statements),
            Stmt::At(span) => self.move_to(*span),
            Stmt::Release(locals) => self.release_block(locals),
            Stmt::Finished(local, classes) => self.finished(*local, *classes),
            Stmt::Break(depth) => {
                let target = self.loops.len() - 1 - depth;
                self.leave_loop(target, Exit::Break(target));
            }
            Stmt::Continue(depth) => {
                let target = self.loops.len() - 1 - depth;
                self.leave_loop(target, Exit::Continue(target));
            }
            Stmt::Expr(expr) => {
                let value = self.expr(expr);
                if let Some(value) = value {
                    self.release_all(&value, expr.ty, None);
                }
            }
        }
    }

    pub(super) fn leave_loop(&mut self, target: usize, exit: Exit) {
        let labels = &mut self.loops[target];
        if labels.cleanups < self.cleanups.len() {
            return self.clean_up(exit);
        }
        let is_break = matches!(exit, Exit::Break(_));
        labels.has_break |= is_break;
        let label = if is_break { &labels.end } else { &labels.next };
        let label = label.clone();
        self.jump(&label);
    }

    /// Goes to the last block of the innermost `Finally`, after which `exit` goes on.
    pub(super) fn clean_up(&mut self, exit: Exit) {
        let cleanup = self.cleanups.last_mut().expect("the caller checks it");
        cleanup.exits.insert(exit);
        let (label, slot) = (cleanup.label.clone(), cleanup.slot.clone());
        self.line(&format!("store i32 {}, ptr {slot}", exit.number()));
        self.jump(&label);
    }

    pub(super) fn finally_statement(&mut self, body: &[Stmt], error: LocalId, last: &[Stmt]) {
        let label = self.label("finally");
        let slot = format!("%{label}.exit");
        for (name, ty) in [("exit", "i32"), ("place", "ptr"), ("length", "i64")] {
            let _ = writeln!(self.slots, "  %{label}.{name} = alloca {ty}");
        }
        self.cleanups.push(Cleanup {
            label: label.clone(),
            error,
            slot: slot.clone(),
            exits: BTreeSet::new(),
        });
        self.statements(body);
        if !self.terminated {
            self.clean_up(Exit::End);
        }
        let exits = self.cleanups.pop().map(|cleanup| cleanup.exits);
        let exits = exits.unwrap_or_default();
        if exits.is_empty() {
            return;
        }
        self.start_block(label.clone());
        self.statements(last);
        if self.terminated {
            return;
        }

        let taken = self.assign(&format!("load i32, ptr {slot}"));
        let end = self.label("endfinally");
        for exit in exits.iter().copied().filter(|exit| *exit != Exit::End) {
            let is_this = self.assign(&format!("icmp eq i32 {taken}, {}", exit.number()));
            let (leaves, next) = (self.label("leaves"), self.label("next"));
            self.line(&format!("br i1 {is_this}, label %{leaves}, label %{next}"));
            self.start_block(leaves);
            match exit {
                Exit::End => {}
                Exit::Error => {
                    // Another error may have been raised and handled since.
                    let place = self.assign(&format!("load ptr, ptr %{label}.place"));
                    let length = self.assign(&format!("load i64, ptr %{label}.length"));
                    self.line(&format!(
                        "call void @isimud_rt_raised(ptr {place}, i64 {length})"
                    ));
                    let error = self.take_out(error, Type::Error);
                    self.fail(&error);
                }
                Exit::Return => {
                    let function = &self.module.program.functions[self.function];
                    let (kept, ty) = (function.kept_result, function.result);
                    match kept {
                        Some(kept) => {
                            let result = self.take_out(kept, ty);
                            self.leave(Some((&result, ty)));
                        }
                        None => self.leave(None),
                    }
                }
                Exit::Break(target) | Exit::Continue(target) => self.leave_loop(target, exit),
            }
            self.start_block(next);
        }
        if exits.contains(&Exit::End) {
            self.jump(&end);
            self.start_block(end);
        } else {
            self.line("unreachable");
            self.terminated = true;
        }
    }

    /// Whether something else keeps alive what a variable has.
    fn borrows(&self, local: LocalId) -> bool {
        self.module.borrows.has(self.function, local)
    }

    /// Whether a variable stands for one outside functions.
    fn is_global(&self, local: LocalId) -> bool {
        let function = &self.module.program.functions[self.function];
        function.locals[local.0].global.is_some()
    }

    pub(super) fn finished(&mut self, local: LocalId, classes: Option<usize>) {
        let program = self.module.program;
        let has_drops = match program.functions[self.function].locals[local.0].ty {
            Type::Class(id) => !program.structs[id.0].drops.is_empty(),
            _ => false,
        };
        if has_drops {
            let object = self.assign(&format!("load ptr, ptr %v{}", local.0));
            let place = self.assign(&format!(
                "getelementptr inbounds %isimud.list, ptr {object}, i32 0, i32 2"
            ));
            // As the runtime reads it.
            let kept = classes.map_or(1, |classes| -1 - classes as i64);
            self.line(&format!("store i64 {kept}, ptr {place}{HEADER_ACCESS}"));
        }
    }

    /// Takes the value out of a variable, which then has no references.
    pub(super) fn take_out(&mut self, local: LocalId, ty: Type) -> String {
        let slot = format!("%v{}", local.0);
        let value = self.load(&slot, ty);
        self.clear(&slot, ty);
        value
    }

    /// Puts a value in a variable that has none.
    pub(super) fn put_in(&mut self, local: LocalId, ty: Type, value: &str) {
        let held = self.take_out(local, ty);
        self.keep(value, ty, &format!("%v{}", local.0));
        self.release_all(&held, ty, None);
    }

    /// Releases the function's variables and returns a result, if it has one.
    pub(super) fn leave(&mut self, result: Option<(&str, Type)>) {
        if !self.cleanups.is_empty() {
            let kept = self.module.program.functions[self.function].kept_result;
            if let (Some(kept), Some((value, ty))) = (kept, result) {
                self.put_in(kept, ty, value);
            }
            return self.clean_up(Exit::Return);
        }
        self.release_variables();
        let function = &self.module.program.functions[self.function];
        let returned = returned_type(self.module.program, function);
        let result = result.filter(|(value, ty)| {
            let is_elsewhere = in_memory(self.module.program, *ty);
            if is_elsewhere {
                self.keep(value, *ty, "%result");
            }
            !is_elsewhere
        });
        let value = match result {
            None if function.throws => "null".to_string(),
            None => String::new(),
            // Without an error, its pointer is null.
            Some((value, ty)) if function.throws => {
                let ty = llvm_type(ty);
                self.assign(&format!(
                    "insertvalue {returned} zeroinitializer, {ty} {value}, 0"
                ))
            }
            Some((value, _)) => value.to_string(),
        };
        self.line(format!("ret {returned} {value}").trim_end());
        self.terminated = true;
    }

    /// Releases what the variables of a block have, which then have nothing. Without a
    /// `drop` or an owner it makes no difference when that happens, so the function does it at its end.
    pub(super) fn release_block(&mut self, locals: &Range<usize>) {
        let program = self.module.program;
        let has_owner = self.references.iter().any(|(place, kind)| {
            matches!(kind, Reference::Owner(_)) && locals.contains(&place.local)
        });
        if !has_owner && program.structs.iter().all(|found| found.drops.is_empty()) {
            return;
        }
        self.release_places(locals);
    }

    pub(super) fn release_places(&mut self, locals: &Range<usize>) {
        for (place, kind) in self.references.clone().into_iter().rev() {
            if locals.contains(&place.local) {
                let slot = self.address(&place);
                let whole = kind.llvm_type();
                let held = self.assign(&format!("load {whole}, ptr {slot}"));
                self.line(&format!("store {whole} zeroinitializer, ptr {slot}"));
                self.release(&held, kind);
            }
        }
    }

    /// The last ones first, as they can depend on those before them.
    pub(super) fn release_variables(&mut self) {
        for (place, kind) in self.references.clone().into_iter().rev() {
            let slot = self.address(&place);
            let held = self.assign(&format!("load {}, ptr {slot}", kind.llvm_type()));
            self.release(&held, kind);
        }
    }

    /// Goes to the handler of an error, whose reference it takes over, or returns it.
    pub(super) fn fail(&mut self, error: &str) {
        for (value, ty) in self.waiting.clone().into_iter().rev() {
            self.release_all(&value, ty, None);
        }
        let around = self.tries.last().map_or(0, |handler| handler.cleanups);
        if self.cleanups.len() > around {
            let cleanup = &self.cleanups[self.cleanups.len() - 1];
            let (label, kept) = (cleanup.label.clone(), cleanup.error);
            self.put_in(kept, Type::Error, error);
            self.line(&format!(
                "call void @isimud_rt_last_raised(ptr %{label}.place, ptr %{label}.length)"
            ));
            return self.clean_up(Exit::Error);
        }
        if let Some(handler) = self.tries.last() {
            let (label, slot) = (handler.label.clone(), format!("%v{}", handler.error.0));
            let held = self.assign(&format!("load ptr, ptr {slot}"));
            self.line(&format!("store ptr {error}, ptr {slot}"));
            self.release(&held, Reference::List);
            self.jump(&label);
            return;
        }
        self.release_variables();
        let function = &self.module.program.functions[self.function];
        let returned = returned_type(self.module.program, function);
        let value = if returned == "ptr" {
            error.to_string()
        } else {
            self.assign(&format!(
                "insertvalue {returned} zeroinitializer, ptr {error}, 1"
            ))
        };
        self.line(&format!("ret {returned} {value}"));
        self.terminated = true;
    }

    /// Leaves if there is an error. `raised` is where, if that was not noted yet.
    pub(super) fn check_error(&mut self, error: &str, raised: Option<Span>) {
        let failed = self.assign(&format!("icmp ne ptr {error}, null"));
        let (failure, ok) = (self.label("failed"), self.label("ok"));
        self.line(&format!("br i1 {failed}, label %{failure}, label %{ok}"));
        self.start_block(failure);
        if let Some(span) = raised {
            self.note_place(span);
        }
        self.fail(error);
        self.start_block(ok);
    }

    /// Leaves if the function of the runtime that was just called failed. Its result
    /// then has no references.
    pub(super) fn check_runtime_error(&mut self, span: Span) {
        let error = self.assign("call ptr @isimud_rt_take_error()");
        self.check_error(&error, Some(span));
    }

    /// Tells the runtime where an error was raised.
    pub(super) fn note_place(&mut self, span: Span) {
        let place = self.place_text(span);
        let constant = self.module.constant(&place);
        self.line(&format!(
            "call void @isimud_rt_raised(ptr {constant}, i64 {})",
            place.len()
        ));
    }

    pub(super) fn try_statement(&mut self, body: &[Stmt], error: LocalId, handler: &[Stmt]) {
        let label = self.label("catch");
        let end = self.label("endtry");
        self.tries.push(Handler {
            cleanups: self.cleanups.len(),
            label: label.clone(),
            error,
        });
        self.statements(body);
        self.tries.pop();
        let mut reaches_end = !self.terminated;
        self.jump(&end);
        self.start_block(label);
        let scope = self.block_scope();
        self.declare_variable(error);
        self.statements(handler);
        self.close_scope(scope);
        reaches_end |= !self.terminated;
        self.jump(&end);
        if reaches_end {
            self.start_block(end);
        }
    }
}
