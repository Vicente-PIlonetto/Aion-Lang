//! Writes the statements of a program as the other level does.

use isimud_ast::{BinaryOp, Block, Case, Expr, ExprKind, Function, Name, Place as Target, Stmt};
use isimud_diagnostics::Span;
use isimud_lexer::TokenKind;
use isimud_sema::{Kind, Place};

use crate::bounds::is_range;
use crate::layout::Form;
use crate::values::{Tight, is_simple, piece};
use crate::{Converter, Step, walk};

/// What a block belongs to, if that changes how it is written.
#[derive(Clone, Copy, PartialEq)]
pub enum Owner {
    /// It is followed by another part of the same statement, such as an `else`.
    Continues,
    /// It is the last of several parts, such as an `else`.
    Last,
    /// A case of a `match`.
    Case,
    /// A case of a `switch`.
    Switch,
}

fn place(span: Span) -> Place {
    (span.start, span.end)
}

impl<'a> Converter<'a> {
    /// Changes everything. Returns the text after the line with the level.
    pub fn file(&mut self, start: usize) -> String {
        let program = self.program;
        if self.source.step == Step::HighToMedium {
            self.declare();
        }
        if self.source.step == Step::MediumToHigh {
            self.without_semicolons();
        }
        for link in &program.links {
            self.stop(link.span, "other languages are only at the low level", None);
        }
        for function in &program.functions {
            if !function.is_script {
                self.function(function);
            }
        }
        for interface in &program.interfaces {
            for method in &interface.methods {
                self.function(method);
            }
            self.type_body(interface.name.span);
        }
        for found in &program.structs {
            for field in &found.fields {
                self.check_type(&field.ty);
                if let Some(value) = &field.default {
                    self.put(value, true);
                }
            }
            self.type_body(found.name.span);
        }
        for found in &program.enums {
            for value in found.variants.iter().flat_map(|variant| &variant.values) {
                self.check_type(&value.ty);
            }
            self.type_body(found.name.span);
        }
        for constant in &program.constants {
            if self.source.step == Step::MediumToLow && constant.ty.is_none() {
                let ty = self
                    .known(&constant.value)
                    .and_then(|known| known.text.clone());
                let ty = ty.or_else(|| literal_type(&constant.value).map(str::to_string));
                match ty {
                    Some(ty) => {
                        let at = constant.name.span.end;
                        self.edit(at, at, format!(": {}", crate::source::low_type(&ty)));
                    }
                    None => {
                        let message = "the type of this constant is not known";
                        self.stop(
                            constant.name.span,
                            message,
                            Some("write it, as in `const X: int = 1`"),
                        );
                    }
                }
            }
            if let Some(ty) = &constant.ty {
                self.check_type(ty);
            }
            self.put(&constant.value, true);
        }
        for prototype in &program.prototypes {
            if self.source.step == Step::MediumToHigh {
                let name = prototype.name.span.start;
                let items = &self.layout.items;
                let item = items.iter().find(|item| item.0 <= name && name < item.1);
                let start = item.map_or(name, |item| item.0);
                let line = self.source.line_start(start);
                self.edit(line, self.source.line_end(start), "");
            }
        }
        for statement in &program.variables {
            if let Stmt::Let { ty, value, .. } = statement {
                if let Some(ty) = ty {
                    self.check_type(ty);
                }
                self.put(value, true);
            }
        }
        let script = program.functions.iter().find(|function| function.is_script);
        if let Some(script) = script {
            let places = self.layout.info(&script.body).statements.clone();
            for (statement, place) in script.body.statements.iter().zip(&places) {
                self.statement(statement, *place);
            }
            if self.source.step == Step::MediumToLow {
                self.check_globals(script);
            }
            if self.source.step == Step::HighToMedium {
                return self.with_main(&places, start);
            }
        }
        if self.source.step == Step::MediumToHigh {
            return self.without_main(script.is_some(), start);
        }
        self.rendered((start, self.source.text.len()))
    }

    /// The `;` at the end of lines, which the high level does without.
    fn without_semicolons(&mut self) {
        for index in 0..self.source.tokens.len().saturating_sub(1) {
            let next = &self.source.tokens[index + 1];
            let ends =
                next.newline_before || matches!(next.kind, TokenKind::RBrace | TokenKind::Eof);
            if ends && *self.source.kind(index) == TokenKind::Semicolon {
                self.edit(self.source.start(index), self.source.end(index), "");
            }
        }
    }

    fn check_globals(&mut self, script: &'a Function) {
        for statement in &script.body.statements {
            if let Stmt::Let {
                name,
                mutable: true,
                ..
            } = statement
            {
                let message = "a variable outside functions needs `unsafe` at the low level";
                let help = "give it to the functions that use it, or make it a constant";
                self.stop(name.span, message, Some(help));
            }
        }
    }

    /// Puts the statements outside functions in a `main`, where the last ones are.
    fn with_main(&mut self, places: &[Place], start: usize) -> String {
        let end = self.source.text.len();
        let kept = self.declarations.kept;
        let mut groups: Vec<Place> = Vec::new();
        for (position, place) in places.iter().enumerate().skip(kept) {
            // What is right above belongs to it, unless a function comes between.
            let mut first = self.source.line_start(place.0);
            while first > start {
                let above = self.source.line_start(first - 1);
                if above < start || !self.source.text[above..first].trim_start().starts_with('#') {
                    break;
                }
                first = above;
            }
            let last = self.source.line_end(place.1);
            let previous = position.checked_sub(1).map(|before| places[before].1);
            let has_item = |from: usize| {
                let mut items = self.layout.items.iter();
                items.any(|item| item.0 >= from && item.0 < place.0)
            };
            match (groups.last_mut(), previous) {
                (Some(group), Some(previous)) if !has_item(previous) => group.1 = last,
                _ => groups.push((first, last)),
            }
        }
        let outside = self.declarations.outside.join("\n");
        let Some(at) = groups.last().copied() else {
            return self.rendered((start, end));
        };
        let mut body = String::new();
        let mut was_long = false;
        for group in &groups {
            let text = self.rendered(*group);
            let is_long = text.contains('\n');
            if !body.is_empty() {
                body.push_str(if is_long || was_long { "\n\n" } else { "\n" });
            }
            body.push_str(&text);
            was_long = is_long;
        }
        let mut out = String::new();
        let mut from = start;
        for group in &groups {
            let between = (from.min(group.0), group.0);
            let ends = if from == start {
                vec![group.0]
            } else {
                vec![from, group.0]
            };
            out.push_str(&self.rendered_without(between, &ends));
            from = group.1;
            if *group == at {
                if !outside.is_empty() {
                    out.push_str(&format!("{outside}\n\n"));
                }
                let script = self.program.functions.iter().find(|found| found.is_script);
                let throws = script.is_some_and(|script| {
                    let versions = self.facts.functions.get(&script.name.span.start);
                    versions.is_some_and(|versions| versions.iter().any(|found| found.throws))
                });
                let throws = if throws { " throws" } else { "" };
                out.push_str(&format!("fn main(){throws} {{\n{}\n}}", body));
            }
        }
        out.push_str(&self.rendered_without((from, end), &[from]));
        out
    }

    /// Takes the statements out of `main`, as a high-level file has them outside functions.
    fn without_main(&mut self, has_globals: bool, start: usize) -> String {
        let end = self.source.text.len();
        let is_main = |function: &&'a Function| {
            function.name.text == "main" && function.owner.is_none() && !function.is_script
        };
        let Some(main) = self.program.functions.iter().find(is_main) else {
            return self.rendered((start, end));
        };
        let mut returns = false;
        walk::statements(&main.body, &mut |statement| {
            returns |= matches!(statement, Stmt::Return { .. });
        });
        let info = self.layout.info(&main.body);
        let (open, close) = (info.start, info.end);
        if returns || main.body.statements.is_empty() {
            if !has_globals {
                return self.rendered((start, end));
            }
            let name = self.fresh("start");
            let out = self.rendered((start, end));
            let out = out.replacen("fn main(", &format!("fn {name}("), 1);
            return format!("{}\n\n{name}()\n", out.trim_end());
        }
        let items = self.layout.items.iter();
        let item = items.copied().find(|item| item.0 <= open && open < item.1);
        let item = item.unwrap_or((open, close));
        let body = self.rendered((open, close));
        let lines = body
            .trim_end()
            .lines()
            .skip_while(|line| line.trim().is_empty());
        let lines = lines.map(|line| line.strip_prefix("    ").unwrap_or(line).to_string());
        let body = lines.collect::<Vec<_>>().join("\n");
        let before = self.rendered((start, item.0));
        format!(
            "{before}{}{}",
            body.trim_start(),
            self.rendered((close, end))
        )
    }

    /// Writes a value in its place.
    fn put(&mut self, value: &'a Expr, is_decided: bool) {
        let before = std::mem::replace(&mut self.is_decided, is_decided);
        let (start, end, text) = piece(value, self.free(value));
        self.is_decided = before;
        self.edit(start, end, text);
    }

    fn put_condition(&mut self, value: &'a Expr) {
        let before = std::mem::replace(&mut self.is_decided, false);
        let text = self.condition(value);
        self.is_decided = before;
        self.edit(value.span.start, value.span.end, text);
    }

    pub fn block(&mut self, block: &'a Block, owner: Option<Owner>) {
        let info = self.layout.info(block);
        let (form, open, end) = (info.form, info.open, info.end);
        let places = info.statements.clone();
        self.open_block(block, owner, form, open, end);
        if self.source.step == Step::MediumToHigh && owner.is_none() {
            self.name_globals(block, &places);
        }
        for (statement, place) in block.statements.iter().zip(places) {
            self.statement(statement, place);
        }
        self.close_block(block, owner, form, open, end);
    }

    /// The `global` line of a function that changes variables outside it.
    fn name_globals(&mut self, block: &'a Block, places: &[Place]) {
        let is_body =
            self.program.functions.iter().any(|function| {
                !function.is_script && std::ptr::eq(&raw const function.body, block)
            });
        let Some(first) = places.first().filter(|_| is_body) else {
            return;
        };
        let info = self.layout.info(block);
        let (start, end) = (info.start, info.end);
        let mut names: Vec<&str> = Vec::new();
        walk::statements(block, &mut |statement| {
            let Stmt::Assign { target, .. } = statement else {
                return;
            };
            let name = &target.variable;
            let variable = self.facts.variables.get(&place(name.span));
            let is_outside = variable.is_some_and(|variable| {
                let at = variable.declared.0;
                let script = self.program.functions.iter().find(|found| found.is_script);
                let is_global = script.is_some_and(|script| {
                    let mut globals = script.body.statements.iter();
                    globals.any(
                        |global| matches!(global, Stmt::Let { name, .. } if name.span.start == at),
                    )
                });
                is_global && (at < start || at >= end)
            });
            if is_outside && target.steps.is_empty() && !names.contains(&name.text.as_str()) {
                names.push(&name.text);
            }
        });
        if names.is_empty() {
            return;
        }
        let is_inline = !self.source.is_multiline(start, first.0);
        let line = format!("global {}", names.join(", "));
        let after = if is_inline {
            "; ".to_string()
        } else {
            format!("\n{}", self.source.indentation(first.0))
        };
        self.edit(first.0, first.0, line + &after);
    }

    fn open_block(
        &mut self,
        block: &'a Block,
        owner: Option<Owner>,
        form: Form,
        open: usize,
        end: usize,
    ) {
        let (start, after) = (self.source.start(open), self.source.end(open));
        match self.source.step {
            Step::HighToMedium => match owner {
                Some(Owner::Switch) => {}
                Some(Owner::Case) if self.is_alone(block, form) => self.edit(start, after, " =>"),
                Some(Owner::Case) => self.edit(start, after, " => {"),
                Some(Owner::Continues | Owner::Last) if form == Form::Inline => {
                    // On lines of its own, as all the parts would be on one.
                    self.edit(start, after, " {\n");
                }
                _ => self.edit(start, after, " {"),
            },
            Step::MediumToHigh => {
                let arrow = open.checked_sub(1).filter(|before| {
                    form == Form::Braces && *self.source.kind(*before) == TokenKind::FatArrow
                });
                let start = arrow.map_or(start, |arrow| self.source.start(arrow));
                if form == Form::Case {
                    return;
                }
                if block.statements.is_empty() && form == Form::Braces {
                    let blanks = self.source.indentation(start).to_string();
                    let inside = self
                        .source
                        .part(after, self.source.start(self.source.index(end - 1)));
                    let inside = inside.trim_end().to_string();
                    let close = self.source.index(end - 1);
                    let text = format!(":{inside}\n{blanks}    pass");
                    if owner == Some(Owner::Continues) {
                        let next = self.source.start(close + 1);
                        self.edit(start, next, format!("{text}\n{blanks}"));
                    } else {
                        self.edit(start, end, text);
                    }
                    return;
                }
                self.edit(start, after, ":");
            }
            Step::MediumToLow | Step::LowToMedium => {}
        }
    }

    /// Whether the block of a case is a single short statement.
    fn is_alone(&self, block: &Block, form: Form) -> bool {
        form == Form::Inline && block.statements.len() == 1 && {
            let start = self.layout.info(block).statements[0].0;
            !self.declarations.before.contains_key(&start)
        }
    }

    fn close_block(
        &mut self,
        block: &'a Block,
        owner: Option<Owner>,
        form: Form,
        open: usize,
        end: usize,
    ) {
        let continues = owner == Some(Owner::Continues);
        match self.source.step {
            Step::HighToMedium => {
                if owner == Some(Owner::Switch)
                    || owner == Some(Owner::Case) && self.is_alone(block, form)
                {
                    return;
                }
                let is_part = matches!(owner, Some(Owner::Continues | Owner::Last));
                let (at, text) = if form == Form::Indented {
                    (self.source.line_end(end), "\n}")
                } else if is_part {
                    (end, "\n}")
                } else {
                    (end, " }")
                };
                let next = self.source.start(self.source.index(end));
                let is_next = continues && next >= at;
                if is_next && self.source.text[at..next].trim().is_empty() {
                    self.edit(at, next, format!("{text} "));
                } else {
                    self.edit(at, at, text);
                }
            }
            Step::MediumToHigh => {
                if form != Form::Braces || block.statements.is_empty() {
                    return;
                }
                let close = self.source.index(end - 1);
                let first = self.layout.info(block).statements[0].0;
                let is_inline = !self
                    .source
                    .is_multiline(self.source.end(open), first.max(end));
                let next = self.source.start(close + 1);
                if is_inline {
                    let last = self.source.end(close - 1);
                    if continues {
                        let blanks = self.source.indentation(self.source.start(open));
                        let text = format!("\n{blanks}");
                        self.edit(last, next, text);
                    } else {
                        self.edit(last, end, "");
                    }
                } else if continues {
                    self.edit(self.source.start(close), next, "");
                } else {
                    self.without_line(close);
                }
            }
            Step::MediumToLow | Step::LowToMedium => {}
        }
    }

    pub fn statement(&mut self, statement: &'a Stmt, at: Place) {
        let step = self.source.step;
        if let Some(lines) = self.declarations.before.get(&at.0) {
            let lines = lines.join("\n") + "\n";
            self.edit(at.0, at.0, lines);
        }
        match statement {
            Stmt::Let {
                name, ty, value, ..
            } => {
                if let Some(ty) = ty {
                    self.check_type(ty);
                }
                self.declaration(name, ty.is_some(), value, at);
                self.put(value, true);
            }
            Stmt::Declare { name, ty } => {
                self.check_type(ty);
                if step == Step::MediumToHigh {
                    let text = self.type_text(ty);
                    self.pending.insert(place(name.span), text);
                    self.remove(at);
                }
            }
            Stmt::Assign { target, op, value } => self.assign(target, *op, value, at),
            Stmt::Together(parts) => self.together(parts, at),
            Stmt::Unpack {
                parts,
                value,
                is_loop,
            } => {
                if !is_loop {
                    self.unpack(parts, value, at);
                }
            }
            Stmt::Return { value, .. } => {
                if let Some(value) = value {
                    self.put(value, false);
                }
            }
            Stmt::Throw { error, .. } => self.put(error, false),
            Stmt::Expr(value) => self.put(value, false),
            Stmt::Break(..) | Stmt::Continue(..) => {}
            Stmt::Global(_) => self.remove(at),
            Stmt::Labeled {
                statement: inside, ..
            } => {
                let start = self.source.start(self.source.index(at.0) + 2);
                self.statement(inside, (start, at.1));
            }
            Stmt::LoopElse { otherwise, .. } => {
                let span = Span::new(
                    self.source.start(self.layout.info(otherwise).open) - 1,
                    at.1,
                );
                let message = "a loop with an `else` is only at the high level";
                self.stop(
                    span,
                    message,
                    Some("note in a variable whether a `break` left the loop"),
                );
            }
            Stmt::Unsafe(body) => {
                if step == Step::LowToMedium {
                    let info = self.layout.info(body);
                    let (open, end) = (self.source.end(info.open), info.end);
                    let places = info.statements.clone();
                    self.edit(at.0, open, "");
                    let close = self.source.index(end - 1);
                    for (statement, place) in body.statements.iter().zip(places) {
                        self.statement(statement, place);
                    }
                    self.without_line(close);
                }
            }
            Stmt::Defer(_) => {
                let span = Span::new(at.0, at.1);
                self.stop(
                    span,
                    "`defer` is only at the low level",
                    Some("write a `try` with a `finally`"),
                );
            }
            Stmt::If {
                branches,
                otherwise,
            } => {
                for (position, branch) in branches.iter().enumerate() {
                    self.put_condition(&branch.condition);
                    let continues = position + 1 < branches.len() || otherwise.is_some();
                    let is_last = !continues && position > 0;
                    let owner = continues.then_some(Owner::Continues);
                    self.block(&branch.body, owner.or(is_last.then_some(Owner::Last)));
                }
                if let Some(block) = otherwise {
                    self.block(block, Some(Owner::Last));
                }
            }
            Stmt::While { condition, body } => {
                self.put_condition(condition);
                self.block(body, None);
            }
            Stmt::Loop { body } => self.block(body, None),
            Stmt::DoWhile { body, condition } => {
                self.block(body, Some(Owner::Continues));
                self.put_condition(condition);
            }
            Stmt::Lock { shared, body, .. } => {
                self.put(shared, false);
                self.block(body, None);
            }
            Stmt::For {
                start, end, body, ..
            } => {
                let text = self.start_of_range(start, end);
                self.edit(start.span.start, start.span.end, text);
                self.put(end, true);
                self.block(body, None);
            }
            Stmt::ForEach {
                name,
                second,
                list,
                body,
            } => self.for_each(name, second.as_ref(), list, body, at),
            Stmt::ForSteps {
                first,
                condition,
                step: steps,
                body,
            } => {
                let mut from = self.source.start(self.source.index(at.0) + 1);
                for part in first.iter().chain(steps) {
                    let start = part_start(part, from);
                    self.statement(part, (start, start));
                    from = start;
                }
                if let Some(condition) = condition {
                    self.put_condition(condition);
                }
                self.block(body, None);
            }
            Stmt::Match {
                subject,
                cases,
                otherwise,
                is_switch,
            } => self.cases(subject, cases, otherwise.as_ref(), *is_switch, at),
            Stmt::Try {
                body,
                handlers,
                last,
            } => {
                self.block(body, Some(Owner::Continues));
                for (position, handler) in handlers.iter().enumerate() {
                    let continues = position + 1 < handlers.len() || last.is_some();
                    let owner = continues.then_some(Owner::Continues);
                    self.block(&handler.body, owner.or(Some(Owner::Last)));
                }
                if let Some(block) = last {
                    self.block(block, Some(Owner::Last));
                }
            }
        }
    }

    /// Takes a statement away, with its line if nothing else is on it.
    fn remove(&mut self, at: Place) {
        let (start, end) = (self.source.line_start(at.0), self.source.line_end(at.1));
        let is_alone = self.source.text[start..at.0].trim().is_empty()
            && self.source.text[at.1..end].trim().is_empty();
        if is_alone {
            self.edit(start, (end + 1).min(self.source.text.len()), "");
        } else {
            let next = self.source.index(at.1);
            let is_ended = *self.source.kind(next) == TokenKind::Semicolon;
            let end = if is_ended {
                self.source.start(next + 1)
            } else {
                at.1
            };
            self.edit(at.0, end, "");
        }
    }

    /// The `let` of a variable that gets its first value.
    fn declaration(&mut self, name: &'a Name, is_typed: bool, value: &'a Expr, at: Place) {
        let own = place(name.span);
        match self.source.step {
            Step::HighToMedium => {
                let here = self.declarations.here.get(&own);
                let changes = here.is_none_or(|(changes, _)| *changes);
                let word = if changes { "var" } else { "let" };
                if here.is_some() {
                    self.edit(own.0, own.0, format!("{word} "));
                } else if is_typed {
                    // Something before this line needs it already.
                    let value = value.span.start;
                    self.edit(own.1, value, " = ");
                }
            }
            Step::MediumToHigh => self.edit(at.0, own.0, ""),
            Step::MediumToLow if !is_typed => self.write_type(name, Some(value)),
            Step::MediumToLow | Step::LowToMedium => {}
        }
    }

    /// Whether a value comes from something whose type the function around it takes.
    fn depends_on_types(&self, name: &Name, value: &Expr) -> bool {
        let at = name.span.start;
        let mut functions = self.program.functions.iter();
        let around = functions.find(|function| {
            self.layout.has(&function.body) && {
                let info = self.layout.info(&function.body);
                info.start <= at && at < info.end
            }
        });
        let Some(function) = around else {
            return false;
        };
        let mut depends = false;
        walk::deep(value, &mut |value| {
            let known = self.known(value);
            let is_generic = known.is_some_and(|known| known.named != known.text);
            let is_param = matches!(&value.kind, ExprKind::Name(name)
                if function.params.iter().any(|param| param.name.text == *name));
            let is_size = known.is_some_and(|known| known.kind == Kind::Int) && !is_param;
            depends |= is_generic && (!is_size || matches!(value.kind, ExprKind::Index { .. }));
        });
        depends
    }

    /// Writes the type of a variable after its name.
    fn write_type(&mut self, name: &Name, value: Option<&Expr>) {
        let variable = self.facts.variables.get(&place(name.span));
        let types = variable.map(|variable| &variable.types);
        let known = types.and_then(|types| types.first());
        // With a single version of a function, an `int` may be its `T` or any other `int`.
        let is_open = types.is_some_and(|types| types.len() == 1)
            && value.is_some_and(|value| !self.depends_on_types(name, value));
        let text =
            known.and_then(|known| if is_open { &known.text } else { &known.named }.as_ref());
        match (text, known.map(|known| known.kind)) {
            (_, Some(Kind::Function)) => {
                let message = "a variable cannot have a function without a name at the low level";
                self.stop(
                    name.span,
                    message,
                    Some("give the function a name with `fn`"),
                );
            }
            (Some(text), _) => {
                let text = format!(": {}", crate::source::low_type(text));
                self.edit(name.span.end, name.span.end, text);
            }
            _ => {
                let message = "the type of this variable has no name in this file";
                self.stop(name.span, message, None);
            }
        }
    }

    fn assign(&mut self, target: &'a Target, op: Option<BinaryOp>, value: &'a Expr, at: Place) {
        let name = place(target.variable.span);
        let step = self.source.step;
        self.target(target);
        if step == Step::HighToMedium {
            if let Some((changes, ty)) = self.declarations.here.get(&name) {
                if op.is_none() && target.steps.is_empty() {
                    let word = if *changes { "var" } else { "let" };
                    let ty = ty.as_ref().map(|ty| format!(": {ty}"));
                    self.edit(name.0, name.0, format!("{word} "));
                    if let Some(ty) = ty {
                        self.edit(name.1, name.1, ty);
                    }
                }
            }
        }
        if step == Step::MediumToHigh && op.is_none() && target.steps.is_empty() {
            let declared = self.facts.variables.get(&name).map(|found| found.declared);
            if let Some(ty) = declared.and_then(|declared| self.pending.remove(&declared)) {
                self.edit(name.1, name.1, format!(": {ty}"));
            }
        }
        if let Some(op) = op {
            if self.changed_by_division(target, op, value, at) {
                return;
            }
        }
        self.put(value, true);
    }

    /// `x //= y` and the like, if the other level divides in another way.
    fn changed_by_division(
        &mut self,
        target: &'a Target,
        op: BinaryOp,
        value: &'a Expr,
        at: Place,
    ) -> bool {
        let step = self.source.step;
        let name = place(target.variable.span);
        let is_int = self.type_of(value) == Some(Kind::Int) && {
            let known = self.facts.variables.get(&name);
            let kind = known
                .and_then(|known| known.types.first())
                .map(|known| known.kind);
            !target.steps.is_empty() || kind == Some(Kind::Int)
        };
        let guest = {
            let known = self.facts.variables.get(&name);
            let known = known.and_then(|known| known.types.first());
            known.and_then(|known| known.kind.guest())
        };
        if guest.is_some() && !(step == Step::HighToMedium && op == BinaryOp::FloorDiv) {
            return false;
        }
        let is_never_negative = target.steps.is_empty()
            && self.bounds.is_variable_never_negative(name)
            && self.bounds.is_never_negative(value);
        let function = match (step, op, is_int) {
            (Step::HighToMedium, BinaryOp::FloorDiv, true) => "floor_div",
            (Step::HighToMedium, BinaryOp::Rem, true) => "floor_mod",
            (Step::HighToMedium, BinaryOp::Rem, false) => "floor_rest",
            (Step::HighToMedium, BinaryOp::FloorDiv, false) => "",
            (Step::MediumToHigh, BinaryOp::Div, true) => "cut_div",
            (Step::MediumToHigh, BinaryOp::Rem, true) => "cut_mod",
            _ => return false,
        };
        let mut sign = self.source.index(at.0);
        while !matches!(
            self.source.kind(sign),
            TokenKind::SlashSlashEq | TokenKind::SlashEq | TokenKind::PercentEq | TokenKind::Eof
        ) {
            sign += 1;
        }
        let (start, end) = (self.source.start(sign), self.source.end(sign));
        if is_never_negative && !function.is_empty() {
            let symbol = match op {
                BinaryOp::Rem => "%=",
                _ if step == Step::HighToMedium => "/=",
                _ => "//=",
            };
            self.edit(start, end, symbol);
            return false;
        }
        let old = self.rendered((at.0, self.source.end(sign - 1)));
        let new = self.free(value);
        let text = if let Some(guest) = guest {
            let function = self.guest_function(guest, "operator", "floordiv");
            format!("{function}({old}, {new})")
        } else if function.is_empty() {
            self.imports.insert("math");
            let new = self.at(value, Tight::Unary);
            format!("float(math.floor({old} / {new}))")
        } else {
            format!("{}({old}, {new})", self.helper(function))
        };
        self.edit(start, value.span.end, format!("= {text}"));
        true
    }

    /// The indexes in what an assignment changes. Gives what it writes there.
    fn target(&mut self, target: &'a Target) -> String {
        let start = target.variable.span.start;
        let mut end = target.variable.span.end;
        let mut written = self.source.part(start, end);
        let mut is_same = true;
        for step in &target.steps {
            let next = match step {
                isimud_ast::Step::Index(index) => {
                    let found = self.facts.types.get(&(start, end));
                    let kind = found
                        .and_then(|types| types.first())
                        .map(|known| known.kind);
                    let kind = kind.or_else(|| self.kind_at((start, end)));
                    let before = std::mem::replace(&mut self.is_decided, true);
                    let text = if self.source.step == Step::HighToMedium {
                        self.position(kind, &written, is_same, index)
                    } else {
                        self.free(index)
                    };
                    self.is_decided = before;
                    is_same &= is_simple(index);
                    self.edit(index.span.start, index.span.end, text.clone());
                    let close = self.source.index(index.span.end);
                    written.push_str(&format!("[{text}]"));
                    self.source.end(close).max(index.span.end)
                }
                isimud_ast::Step::Deref(span) => {
                    if self.source.step == Step::LowToMedium {
                        self.stop(*span, "pointers are only at the low level", None);
                    }
                    span.end
                }
                isimud_ast::Step::Field(name) => {
                    written.push_str(&format!(".{}", name.text));
                    name.span.end
                }
            };
            end = match step {
                // The checker has the place up to the index.
                isimud_ast::Step::Index(index) => index.span.end,
                _ => next,
            };
        }
        written
    }

    /// `a, b = b, a`.
    fn together(&mut self, parts: &'a [Stmt], at: Place) {
        let has_steps =
            |part: &Stmt| matches!(part, Stmt::Assign { target, .. } if !target.steps.is_empty());
        if self.source.step == Step::HighToMedium && parts.iter().any(has_steps) {
            // Only variables take several values there.
            let mut lines = Vec::new();
            let mut names = Vec::new();
            let mut values = Vec::new();
            for part in parts {
                let Stmt::Assign { target, value, .. } = part else {
                    continue;
                };
                let new = self.fresh(&format!("new_{}", target.variable.text));
                let number = names
                    .iter()
                    .filter(|name: &&String| name.starts_with(&new))
                    .count();
                let new = if number == 0 {
                    new
                } else {
                    format!("{new}_{}", number + 1)
                };
                let place = place(target.variable.span);
                let here = self
                    .declarations
                    .here
                    .get(&place)
                    .filter(|_| target.steps.is_empty());
                let word = match here {
                    Some((true, _)) => "var ",
                    Some((false, _)) => "let ",
                    None => "",
                };
                lines.push(format!("{word}{} = {new}", self.target(target)));
                values.push(self.free(value));
                names.push(new);
            }
            let text = format!("let ({}) = ({})\n", names.join(", "), values.join(", "));
            self.edit(at.0, at.1, text + &lines.join("\n"));
            return;
        }
        self.declare_parts(parts, at);
        let mut values = Vec::new();
        for part in parts {
            if let Stmt::Assign { target, value, .. } = part {
                self.target(target);
                self.put(value, true);
                values.push(value.span);
            }
        }
        let is_high = self.source.step == Step::MediumToHigh;
        if let (Some(first), Some(last), false) = (values.first(), values.last(), is_high) {
            if self.source.step == Step::HighToMedium {
                self.edit(first.start, first.start, "(");
                self.edits.push(crate::Edit {
                    start: last.end,
                    end: last.end,
                    text: ")".to_string(),
                });
            }
        }
    }

    /// Declares the variables that get their first value together.
    fn declare_parts(&mut self, parts: &'a [Stmt], at: Place) {
        let names = parts.iter().filter_map(|part| match part {
            Stmt::Assign { target, .. } if target.steps.is_empty() => {
                Some(place(target.variable.span))
            }
            _ => None,
        });
        let names: Vec<_> = names.collect();
        let here = |name: &Place| self.declarations.here.get(name).cloned();
        let new: Vec<_> = names.iter().filter_map(here).collect();
        if new.len() == parts.len() {
            let changes = new.iter().any(|(changes, _)| *changes);
            let word = if changes { "var" } else { "let" };
            self.edit(at.0, at.0, format!("{word} ("));
            if let Some(last) = names.last() {
                self.edit(last.1, last.1, ")");
            }
            return;
        }
        let own: Vec<_> = names.iter().filter(|name| here(name).is_some()).collect();
        for name in own {
            let text = self.text_at(*name);
            let known = self.facts.variables.get(name);
            let ty = known.and_then(|known| known.types.first()?.named.clone());
            if let Some(ty) = ty {
                self.edit(at.0, at.0, format!("var {text}: {ty}\n"));
            }
        }
    }

    fn unpack(&mut self, parts: &'a [Stmt], value: &'a Expr, at: Place) {
        let is_declared = matches!(parts.first(), Some(Stmt::Let { .. }));
        match self.source.step {
            Step::HighToMedium => {
                self.declare_parts(parts, at);
                for part in parts {
                    if let Stmt::Assign { target, .. } = part {
                        self.target(target);
                    }
                }
            }
            Step::MediumToHigh if is_declared => {
                let names = parts.iter().filter_map(|part| match part {
                    Stmt::Let { name, .. } => Some(name.text.clone()),
                    _ => None,
                });
                let names = names.collect::<Vec<_>>().join(", ");
                self.edit(at.0, value.span.start, format!("{names} = "));
            }
            Step::MediumToLow => {
                for part in parts {
                    if let Stmt::Let { name, ty: None, .. } = part {
                        self.write_type(name, None);
                    }
                }
            }
            _ => {}
        }
        // The types of the variables decide nothing for the values of a tuple.
        self.put(value, self.source.step != Step::MediumToLow);
    }

    fn for_each(
        &mut self,
        name: &'a Name,
        second: Option<&'a Name>,
        list: &'a Expr,
        body: &'a Block,
        at: Place,
    ) {
        if self.source.step == Step::HighToMedium {
            if let Some(args) = is_range(list) {
                match self.range(args) {
                    Some(text) => self.edit(list.span.start, list.span.end, text),
                    None => self.steps(name, args, body, at),
                }
                self.block(body, None);
                return;
            }
        }
        let mut pieces = Vec::new();
        let text = self.items_of(list, name.span.start, second, &mut pieces);
        for (start, end, text) in pieces {
            self.edit(start, end, text);
        }
        self.edit(list.span.start, list.span.end, text);
        self.block(body, None);
    }

    /// `for i in range(a, b, c)`, as a `for` with three parts.
    fn steps(&mut self, name: &'a Name, args: &'a [isimud_ast::Arg], body: &'a Block, at: Place) {
        let [start, end, step] = args else {
            return;
        };
        let by = match &step.value.kind {
            ExprKind::Int(number) if *number > 0 => format!("+= {number}"),
            ExprKind::Unary {
                op: isimud_ast::UnaryOp::Neg,
                operand,
            } if matches!(operand.kind, ExprKind::Int(number) if number > 0) => {
                format!("-= {}", self.free(operand))
            }
            // One of 0 is an error, so that it goes up.
            _ if is_simple(&step.value) && self.bounds.is_never_negative(&step.value) => {
                format!("+= {}", self.free(&step.value))
            }
            _ => {
                let message = "it is not known here whether this range goes up or down";
                self.stop(step.value.span, message, Some("write a `while`"));
                return;
            }
        };
        let mut last = self.at(&end.value, Tight::BitOr);
        let mut changes = false;
        walk::statements(body, &mut |statement| {
            changes |= matches!(
                statement,
                Stmt::Assign { .. } | Stmt::Unpack { is_loop: false, .. } | Stmt::Together(_)
            );
            for value in walk::values(statement) {
                walk::deep(value, &mut |value| {
                    changes |=
                        matches!(&value.kind, ExprKind::Call { path, .. } if !path.is_empty());
                });
            }
        });
        let is_number = matches!(end.value.kind, ExprKind::Int(_));
        if !is_number && (changes || !is_simple(&end.value)) {
            // The range is calculated only once.
            let limit = self.fresh(&format!("{}_end", name.text));
            self.edit(at.0, at.0, format!("let {limit} = {last}\n"));
            last = limit;
        }
        let name = self
            .source
            .names
            .get(&place(name.span))
            .unwrap_or(&name.text)
            .clone();
        let compared = if by.starts_with('+') { "<" } else { ">" };
        let start = self.free(&start.value);
        let text = format!("for var {name} = {start}; {name} {compared} {last}; {name} {by}");
        let open = self.layout.info(body).open;
        self.edit(at.0, self.source.start(open), text);
    }

    fn cases(
        &mut self,
        subject: &'a Expr,
        cases: &'a [Case],
        otherwise: Option<&'a Block>,
        is_switch: bool,
        at: Place,
    ) {
        self.put(subject, false);
        let open = self.layout.cases_open(&self.source, subject.span.end);
        let (start, after) = (self.source.start(open), self.source.end(open));
        let owner = Some(if is_switch {
            Owner::Switch
        } else {
            Owner::Case
        });
        match self.source.step {
            Step::HighToMedium => self.edit(start, after, " {"),
            Step::MediumToHigh => self.edit(start, after, ":"),
            _ => {}
        }
        for case in cases {
            for (start, end, text) in self.patterns(case) {
                self.edit(start, end, text);
            }
            self.block(&case.body, owner);
        }
        if let Some(block) = otherwise {
            self.block(block, owner);
        }
        match self.source.step {
            Step::HighToMedium => {
                let end = self.source.line_end(at.1);
                self.edit(end, end, "\n}");
            }
            Step::MediumToHigh => {
                let close = self.source.closing(open);
                self.without_commas(open, close);
                self.without_line(close);
            }
            _ => {}
        }
    }
}

/// Where a part of a `for` with three parts starts, with its `var`.
fn part_start(part: &Stmt, from: usize) -> usize {
    match part {
        Stmt::Let { .. } => from,
        Stmt::Assign { target, .. } => target.variable.span.start,
        Stmt::Expr(value) => value.span.start,
        _ => from,
    }
}

fn literal_type(value: &Expr) -> Option<&'static str> {
    match &value.kind {
        ExprKind::Int(_) => Some("int"),
        ExprKind::Float(..) => Some("float"),
        ExprKind::Bool(_) => Some("bool"),
        ExprKind::Str(_) => Some("string"),
        ExprKind::Char(_) => Some("char"),
        ExprKind::Unary { operand, .. } => literal_type(operand),
        ExprKind::Binary { lhs, .. } => literal_type(lhs),
        _ => None,
    }
}
