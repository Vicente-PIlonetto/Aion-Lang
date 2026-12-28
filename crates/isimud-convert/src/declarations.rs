//! Where the variables of a high-level file are declared at the medium level, as they belong to a
//! block there and to the whole function in the file.

use std::collections::{BTreeMap, HashMap, HashSet};

use isimud_ast::{Block, Expr, ExprKind, Function, Name, Stmt};
use isimud_diagnostics::Span;
use isimud_sema::{Kind, Known, Place};

use crate::{Converter, walk};

/// The methods that change what they are called on.
const CHANGING: [&str; 8] = [
    "append", "clear", "extend", "insert", "pop", "remove", "reverse", "sort",
];

#[derive(Default)]
pub struct Declarations {
    /// What to write before a statement, by where it starts.
    pub before: BTreeMap<usize, Vec<String>>,
    /// The variables whose first value is also where they are declared: whether they change
    /// later, and their type if the value does not tell it.
    pub here: HashMap<Place, (bool, Option<String>)>,
    /// How many of the statements outside functions stay there.
    pub kept: usize,
    /// The variables that go outside functions without their value.
    pub outside: Vec<String>,
}

fn place(span: Span) -> Place {
    (span.start, span.end)
}

/// Something that gives a variable a value.
struct Change<'a> {
    name: Place,
    /// The first value, unless it only changes the one it has.
    value: Option<&'a Expr>,
    is_first: bool,
}

#[derive(Default)]
struct Found<'a> {
    changes: BTreeMap<Place, Vec<Change<'a>>>,
    /// The blocks where the variables of loops, handlers and parameters are.
    bodies: HashMap<Place, usize>,
    /// The variables of `lock`, which can change.
    locked: HashSet<Place>,
}

impl<'a> Converter<'a> {
    pub fn declare(&mut self) {
        let mut found = Found::default();
        let program = self.program;
        for function in &program.functions {
            if !function.is_script && self.has_body(function) {
                let body = self.layout.id(&function.body);
                for param in &function.params {
                    found.bodies.insert(place(param.name.span), body);
                }
            }
            if function.is_script || self.has_body(function) {
                self.changes_in(&function.body, &mut found);
            }
        }
        let script = program.functions.iter().find(|function| function.is_script);
        let script_id = script.map(|script| self.layout.id(&script.body));

        let mut uses: BTreeMap<Place, Vec<Place>> = BTreeMap::new();
        for (at, variable) in &self.facts.variables {
            uses.entry(variable.declared).or_default().push(*at);
        }
        let mut globals = HashSet::new();
        let mut shared = Vec::new();
        for (declared, uses) in &uses {
            let path = self.layout.path(declared.0);
            let is_script = path.first().map(|(id, _)| Some(*id)) == Some(script_id);
            let is_used_elsewhere = uses.iter().any(|place| {
                let path = self.layout.path(place.0);
                path.first().is_some_and(|(id, _)| Some(*id) != script_id)
            });
            if is_script && is_used_elsewhere && found.changes.contains_key(declared) {
                shared.push(*declared);
                globals.insert(self.text_at(*declared));
            }
        }
        if let Some(script) = script {
            self.keep_outside(script, &shared);
        }
        for (declared, uses) in &uses {
            let changes = found.changes.get(declared).map_or(&[][..], Vec::as_slice);
            let is_first = |change: &Change| change.name == *declared && change.is_first;
            let first = changes.iter().find(|change| is_first(change));
            let name = self.text_at(*declared);
            if globals.contains(name) && !shared.contains(declared) {
                // The medium level does not let two variables in reach have the same name.
                let new = self.fresh(&format!("own_{name}"));
                for place in uses {
                    self.source.names.insert(*place, new.clone());
                }
            }
            match first {
                None if changes.is_empty() || name == "self" || found.locked.contains(declared) => {
                }
                None => self.copy(*declared, uses, &found),
                Some(_) if shared.contains(declared) => {
                    let is_kept = script_id.is_some_and(|id| {
                        let path = self.layout.path(declared.0);
                        path.len() == 1 && path[0].0 == id && path[0].1 < self.declarations.kept
                    });
                    let known = self.variable_type(*declared);
                    if is_kept {
                        let ty = first.and_then(|change| self.missing_type(change, known));
                        self.declarations
                            .here
                            .insert(*declared, (changes.len() > 1, ty));
                    } else if let Some(line) = self.empty_variable(*declared, known) {
                        self.declarations.outside.push(line);
                    }
                }
                Some(change) => self.place(change, changes.len() > 1, *declared, uses),
            }
        }
    }

    pub fn has_body(&self, function: &Function) -> bool {
        let is_in_interface = function.owner.is_some()
            && self.program.interfaces.iter().any(|interface| {
                let owner = function.owner.as_ref().map(|owner| &owner.text);
                Some(&interface.name.text) == owner
            });
        !function.is_abstract
            && !function.is_native
            && !is_in_interface
            && !matches!(function.linkage, isimud_ast::Linkage::Foreign { .. })
    }

    pub fn text_at(&self, place: Place) -> &'a str {
        &self.source.text[place.0..place.1]
    }

    fn variable_type(&self, place: Place) -> Option<&'a Known> {
        self.facts.variables.get(&place)?.types.first()
    }

    /// Finds what gives variables values in a block.
    fn changes_in(&self, block: &'a Block, found: &mut Found<'a>) {
        walk::statements(block, &mut |statement| {
            let mut body = |name: &Name, block: &Block| {
                found.bodies.insert(place(name.span), self.layout.id(block));
            };
            match statement {
                Stmt::For {
                    name, body: block, ..
                } => body(name, block),
                Stmt::ForEach {
                    name,
                    second,
                    body: block,
                    ..
                } => {
                    body(name, block);
                    if let Some(name) = second {
                        body(name, block);
                    }
                }
                // It can change, as it stands for what is locked.
                Stmt::Lock { name, .. } => {
                    found.locked.insert(place(name.span));
                }
                Stmt::Try { handlers, .. } => {
                    for handler in handlers {
                        if let Some(name) = &handler.name {
                            body(name, &handler.body);
                        }
                    }
                }
                _ => {}
            }
            let mut add = |name: &Name, change: Change<'a>| {
                let variable = self.facts.variables.get(&place(name.span));
                if let Some(variable) = variable {
                    found
                        .changes
                        .entry(variable.declared)
                        .or_default()
                        .push(change);
                }
            };
            match statement {
                Stmt::Let { name, value, .. } => add(
                    name,
                    Change {
                        name: place(name.span),
                        value: Some(value),
                        is_first: true,
                    },
                ),
                Stmt::Assign { target, op, value } => {
                    let name = place(target.variable.span);
                    let is_whole = target.steps.is_empty();
                    // Objects change without their variable.
                    let is_shared = self
                        .variable_type(name)
                        .is_some_and(|known| matches!(known.kind, Kind::Shared | Kind::Optional));
                    if is_whole || !is_shared {
                        add(
                            &target.variable,
                            Change {
                                name,
                                value: Some(value),
                                is_first: is_whole && op.is_none(),
                            },
                        );
                    }
                }
                _ => {}
            }
            for value in walk::values(statement) {
                walk::deep(value, &mut |value| {
                    if let ExprKind::Call { path, callee, .. } = &value.kind {
                        let Some(name) = path.first() else {
                            return;
                        };
                        let known = self.variable_type(place(name.span));
                        let is_copied = known.is_some_and(|known| {
                            !matches!(known.kind, Kind::Shared | Kind::Optional | Kind::String)
                        });
                        if is_copied && CHANGING.contains(&callee.text.as_str()) {
                            add(
                                name,
                                Change {
                                    name: place(name.span),
                                    value: None,
                                    is_first: false,
                                },
                            );
                        }
                    }
                });
            }
        });
    }

    /// Decides which statements outside functions stay there: the first ones, if they only
    /// declare variables, up to the last that a function uses.
    fn keep_outside(&mut self, script: &'a Function, shared: &[Place]) {
        let versions = self.facts.functions.get(&script.name.span.start);
        let can_fail = versions.is_some_and(|versions| versions.iter().any(|found| found.throws));
        let mut kept = 0;
        let statements = &script.body.statements;
        for (position, statement) in statements.iter().enumerate() {
            let (name, value) = match statement {
                Stmt::Let { name, value, .. } => (place(name.span), value),
                Stmt::Assign {
                    target,
                    op: None,
                    value,
                } if target.steps.is_empty() => (place(target.variable.span), value),
                _ => break,
            };
            // Nothing handles an error there.
            let mut calls = false;
            walk::deep(value, &mut |value| {
                calls |= matches!(value.kind, ExprKind::Call { .. } | ExprKind::Method { .. });
            });
            if can_fail && calls {
                break;
            }
            let variable = self.facts.variables.get(&name);
            if variable.is_none_or(|variable| variable.declared != name) {
                break;
            }
            // A file that others import has nothing else.
            if shared.contains(&name) || position + 1 == statements.len() {
                kept = position + 1;
            }
        }
        self.declarations.kept = kept;
    }

    /// The type to write for a variable, unless its first value has the same.
    fn missing_type(&self, change: &Change, known: Option<&Known>) -> Option<String> {
        let known = known?;
        let value = change.value?;
        let mut is_empty = false;
        walk::deep(value, &mut |value| {
            is_empty |= match &value.kind {
                ExprKind::List(values) => values.is_empty(),
                ExprKind::Map { keys, .. } => keys.is_empty(),
                ExprKind::Null => true,
                _ => false,
            };
        });
        let place = place(value.span);
        let converted = self.facts.conversions.get(&place);
        let own = converted.or_else(|| self.facts.types.get(&place));
        let own = own.and_then(|types| types.first());
        let is_same = own.is_none_or(|own| own.text == known.text);
        (is_empty || !is_same)
            .then(|| known.named.clone())
            .flatten()
    }

    /// A variable outside functions that has no value of its own yet.
    fn empty_variable(&mut self, declared: Place, known: Option<&'a Known>) -> Option<String> {
        let name = self.text_at(declared);
        let value = match known.map(|known| known.kind)? {
            Kind::Int => "0",
            Kind::Float => "0.0",
            Kind::Decimal => "0",
            Kind::Bool => "false",
            Kind::String => "\"\"",
            Kind::List => "[]",
            Kind::Map => "{}",
            Kind::Optional => "null",
            _ => {
                let span = Span::new(declared.0, declared.1);
                let message =
                    "functions use this variable, which has no value before the lines above it ran";
                self.stop(
                    span,
                    message,
                    Some("give it to the functions as a parameter"),
                );
                return None;
            }
        };
        let ty = known?.text.as_ref()?;
        Some(format!("var {name}: {ty} = {value}"))
    }

    /// What cannot change at the medium level, such as a parameter, gets a copy that can.
    fn copy(&mut self, declared: Place, uses: &[Place], found: &Found) {
        let Some(body) = found.bodies.get(&declared) else {
            let span = Span::new(declared.0, declared.1);
            self.stop(
                span,
                "this variable cannot change at the medium level",
                None,
            );
            return;
        };
        let Some(first) = self.layout.blocks[*body].statements.first() else {
            return;
        };
        let old = self.text_at(declared);
        let name = self.source.names.get(&declared).cloned();
        let name = name.unwrap_or_else(|| old.to_string());
        let new = self.fresh(&format!("current_{old}"));
        let line = format!("var {new} = {name}");
        self.declarations
            .before
            .entry(first.0)
            .or_default()
            .push(line);
        for place in uses.iter().filter(|place| **place != declared) {
            self.source.names.insert(*place, new.clone());
        }
    }

    /// Declares a variable in the innermost block that has all its uses.
    fn place(&mut self, change: &Change<'a>, changes: bool, declared: Place, uses: &[Place]) {
        let paths = uses.iter().map(|place| self.layout.path(place.0));
        let paths: Vec<_> = paths.filter(|path| !path.is_empty()).collect();
        let own = self.layout.path(declared.0);
        let mut depth = 0;
        while paths
            .iter()
            .all(|path| path.len() > depth + 1 && path[depth] == paths[0][depth])
            && paths
                .iter()
                .all(|path| path[depth + 1].0 == paths[0][depth + 1].0)
        {
            depth += 1;
        }
        let Some(first) = paths.iter().map(|path| path[depth].1).min() else {
            return;
        };
        let block = paths[0][depth].0;
        let known = self.variable_type(declared);
        if own.len() == depth + 1 && own[depth] == (block, first) {
            let ty = self.missing_type(change, known);
            self.declarations.here.insert(declared, (changes, ty));
            return;
        }
        let name = self.source.names.get(&declared).cloned();
        let name = name.unwrap_or_else(|| self.text_at(declared).to_string());
        let Some(ty) = known.and_then(|known| known.named.clone()) else {
            let span = Span::new(declared.0, declared.1);
            self.stop(
                span,
                "the type of this variable has no name in this file",
                None,
            );
            return;
        };
        let start = self.layout.blocks[block].statements[first].0;
        let line = format!("var {name}: {ty}");
        self.declarations
            .before
            .entry(start)
            .or_default()
            .push(line);
    }

    /// A name that nothing in the file has.
    pub fn fresh(&self, name: &str) -> String {
        let is_free = |name: &str| {
            let mut tokens = self.source.tokens.iter();
            let is_it = |kind: &isimud_lexer::TokenKind| matches!(kind, isimud_lexer::TokenKind::Ident(found) if found == name);
            !tokens.any(|token| is_it(&token.kind))
        };
        if is_free(name) {
            return name.to_string();
        }
        let mut names = (2..).map(|number| format!("{name}_{number}"));
        names.find(|name| is_free(name)).unwrap_or_default()
    }
}
