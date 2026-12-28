//! Where the blocks and statements of a file begin and end, which the syntax tree leaves out.

use std::collections::HashMap;

use isimud_ast::{Block, Case, Program, Stmt};
use isimud_lexer::TokenKind;
use isimud_sema::Place;

use crate::Step;
use crate::source::Source;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Form {
    /// Between `{` and `}`.
    Braces,
    /// Lines after a `:`.
    Indented,
    /// After a `:` on the same line.
    Inline,
    /// The only statement after a `=>`.
    Single,
    /// What follows the `case 1:` of a `switch` between braces.
    Case,
    /// The statements outside functions.
    Script,
}

#[derive(Debug)]
pub struct Info {
    pub form: Form,
    /// The token that opens it.
    pub open: usize,
    pub start: usize,
    /// Where it ends, with its `}`.
    pub end: usize,
    pub statements: Vec<Place>,
    /// The block and statement around it.
    pub parent: Option<(usize, usize)>,
}

#[derive(Default)]
pub struct Layout {
    pub blocks: Vec<Info>,
    by_block: HashMap<usize, usize>,
    /// The functions and types, from the first word to the end.
    pub items: Vec<Place>,
}

fn key(block: &Block) -> usize {
    std::ptr::from_ref(block) as usize
}

impl Layout {
    pub fn of(source: &Source, program: &Program) -> Self {
        let mut layout = Layout::default();
        layout.find_items(source, program);
        for function in &program.functions {
            if function.is_script {
                continue;
            }
            // Those of interfaces have none.
            if function.is_abstract || function.is_native || program.has_no_body(function) {
                continue;
            }
            let params = source.next(function.name.span.end, &[TokenKind::LParen]);
            let after = source.end(source.closing(params));
            layout.block(source, &function.body, after, None, false);
        }
        if let Some(script) = program.functions.iter().find(|function| function.is_script) {
            layout.script(source, &script.body, after_imports(source));
        }
        if source.step != Step::HighToMedium {
            for closure in &program.closures {
                let params = source.next(closure.function.name.span.start, &[TokenKind::LParen]);
                let after = source.end(source.closing(params));
                layout.block(source, &closure.function.body, after, None, false);
            }
        }
        layout
    }

    pub fn id(&self, block: &Block) -> usize {
        self.by_block[&key(block)]
    }

    pub fn has(&self, block: &Block) -> bool {
        self.by_block.contains_key(&key(block))
    }

    pub fn info(&self, block: &Block) -> &Info {
        &self.blocks[self.id(block)]
    }

    /// The innermost block with a place and those around it, each with the statement that has
    /// it. The outermost comes first.
    pub fn path(&self, at: usize) -> Vec<(usize, usize)> {
        let has = |place: &Place| place.0 <= at && at < place.1;
        let inside = self.blocks.iter().enumerate().filter_map(|(id, block)| {
            if at < block.start || at >= block.end {
                return None;
            }
            let statement = block.statements.iter().position(has)?;
            Some((block.end - block.start, id, statement))
        });
        let mut path = Vec::new();
        let mut next = inside
            .min_by_key(|(length, id, _)| (*length, usize::MAX - *id))
            .map(|(_, id, statement)| (id, statement));
        while let Some((id, statement)) = next {
            path.push((id, statement));
            next = self.blocks[id].parent;
        }
        path.reverse();
        path
    }

    fn find_items(&mut self, source: &Source, program: &Program) {
        let mut add = |name: usize, end: usize| {
            let mut first = source.index(name);
            while first > 0 && begins_item(source.kind(first - 1)) {
                first -= 1;
            }
            // The type of the result is before the name.
            let mut word = source.index(name);
            while word > 0
                && *source.kind(word) != TokenKind::Fn
                && !source.tokens[word].newline_before
            {
                word -= 1;
            }
            if *source.kind(word) == TokenKind::Fn && word < first {
                first = word;
                while first > 0 && begins_item(source.kind(first - 1)) {
                    first -= 1;
                }
            }
            self.items.push((source.start(first), end));
        };
        for function in program.functions.iter().chain(&program.prototypes) {
            if !function.is_script && function.owner.is_none() {
                add(function.name.span.start, function.body.close.end);
            }
        }
        let types = program.structs.iter().map(|found| &found.name);
        let types = types.chain(program.enums.iter().map(|found| &found.name));
        let types = types.chain(program.interfaces.iter().map(|found| &found.name));
        for name in types {
            let open = open_of_type(source, name.span.end);
            add(name.span.start, end_of(source, open));
        }
        for constant in &program.constants {
            if constant.owner.text.is_empty() {
                add(constant.name.span.start, constant.value.span.end);
            }
        }
        self.items.sort_unstable();
    }

    fn script(&mut self, source: &Source, body: &Block, first: usize) {
        let id = self.blocks.len();
        self.by_block.insert(key(body), id);
        self.blocks.push(Info {
            form: Form::Script,
            open: 0,
            start: 0,
            end: source.text.len(),
            statements: Vec::new(),
            parent: None,
        });
        let mut at = first;
        for statement in &body.statements {
            let mut start = self.next_start(source, at);
            while let Some(item) = self.items.iter().find(|item| item.0 == start) {
                start = self.next_start(source, item.1);
            }
            at = self.statement(source, statement, start, (id, self.count(id)));
            self.blocks[id].statements.push((start, at));
        }
    }

    fn count(&self, id: usize) -> usize {
        self.blocks[id].statements.len()
    }

    /// The first token of a statement after a place.
    fn next_start(&self, source: &Source, at: usize) -> usize {
        let mut index = source.index(at);
        while matches!(source.kind(index), TokenKind::Semicolon | TokenKind::Pass) {
            index += 1;
        }
        source.start(index)
    }

    /// Adds a block that opens after a place. Returns where it ends.
    fn block(
        &mut self,
        source: &Source,
        block: &Block,
        after: usize,
        parent: Option<(usize, usize)>,
        is_switch: bool,
    ) -> usize {
        let is_high = source.step == Step::HighToMedium;
        let mut open = if is_high || is_switch {
            source.next(after, &[TokenKind::Colon])
        } else {
            let mut open = source.index(after);
            while !matches!(
                source.kind(open),
                TokenKind::LBrace | TokenKind::FatArrow | TokenKind::Eof
            ) {
                open += 1;
            }
            open
        };
        let (form, end) = if is_high {
            match source.indented_end(open) {
                Some(end) => (Form::Indented, end),
                None => (Form::Inline, block.close.end),
            }
        } else if *source.kind(open) != TokenKind::LBrace
            && *source.kind(open + 1) == TokenKind::LBrace
            && block.close.start >= source.start(source.closing(open + 1))
        {
            open += 1;
            (Form::Braces, source.end(source.closing(open)))
        } else if is_switch {
            (Form::Case, block.close.end)
        } else if *source.kind(open) == TokenKind::LBrace {
            (Form::Braces, source.end(source.closing(open)))
        } else {
            (Form::Single, block.close.end)
        };
        let id = self.blocks.len();
        self.by_block.insert(key(block), id);
        self.blocks.push(Info {
            form,
            open,
            start: source.end(open),
            end,
            statements: Vec::new(),
            parent,
        });
        let mut at = source.end(open);
        for statement in &block.statements {
            let start = self.next_start(source, at);
            if matches!(statement, Stmt::Unpack { is_loop: true, .. }) {
                // It stands for the names in front of the block.
                self.blocks[id].statements.push((start, start));
                continue;
            }
            at = self.statement(source, statement, start, (id, self.count(id)));
            self.blocks[id].statements.push((start, at));
        }
        end
    }

    /// Finds the blocks in a statement. Returns where it ends.
    fn statement(
        &mut self,
        source: &Source,
        statement: &Stmt,
        start: usize,
        around: (usize, usize),
    ) -> usize {
        let own = around;
        let around = Some(around);
        match statement {
            Stmt::Let { value, .. } | Stmt::Assign { value, .. } | Stmt::Expr(value) => {
                value.span.end
            }
            Stmt::Throw { error, .. } => error.span.end,
            Stmt::Return {
                value: Some(value), ..
            } => value.span.end,
            Stmt::Unpack { value, .. } => value.span.end,
            Stmt::Together(parts) => match parts.last() {
                Some(Stmt::Assign { value, .. }) => value.span.end,
                _ => start,
            },
            Stmt::Declare { .. }
            | Stmt::Return { .. }
            | Stmt::Break(..)
            | Stmt::Continue(..)
            | Stmt::Global(_) => {
                let mut index = source.index(start);
                loop {
                    if matches!(
                        source.kind(index),
                        TokenKind::LParen | TokenKind::LBracket | TokenKind::LBrace
                    ) {
                        index = source.closing(index);
                    }
                    let next = &source.tokens[(index + 1).min(source.tokens.len() - 1)];
                    let ends = next.newline_before
                        || matches!(
                            next.kind,
                            TokenKind::Semicolon
                                | TokenKind::RBrace
                                | TokenKind::Comma
                                | TokenKind::Eof
                        ) && !matches!(statement, Stmt::Global(_))
                        || matches!(next.kind, TokenKind::Semicolon | TokenKind::Eof);
                    if ends {
                        return source.end(index);
                    }
                    index += 1;
                }
            }
            Stmt::ForSteps {
                first,
                condition,
                step,
                body,
            } => {
                let mut after = start;
                for part in first.iter().chain(step) {
                    after = after.max(self.statement(source, part, after, own));
                }
                after = after.max(condition.as_ref().map_or(0, |value| value.span.end));
                self.block(source, body, after, around, false)
            }
            Stmt::If {
                branches,
                otherwise,
            } => {
                let mut end = start;
                for branch in branches {
                    end = self.block(
                        source,
                        &branch.body,
                        branch.condition.span.end,
                        around,
                        false,
                    );
                }
                match otherwise {
                    Some(block) => self.block(source, block, end, around, false),
                    None => end,
                }
            }
            Stmt::While { condition, body } => {
                self.block(source, body, condition.span.end, around, false)
            }
            Stmt::Loop { body } | Stmt::Unsafe(body) | Stmt::Defer(body) => {
                let is_block = source.step != Step::HighToMedium
                    && *source.kind(source.index(start) + 1) != TokenKind::LBrace;
                if is_block {
                    // `defer` with a single statement.
                    let first = source.start(source.index(start) + 1);
                    let id = self.blocks.len();
                    self.by_block.insert(key(body), id);
                    self.blocks.push(Info {
                        form: Form::Single,
                        open: source.index(start),
                        start: first,
                        end: body.close.end,
                        statements: vec![(first, body.close.end)],
                        parent: around,
                    });
                    return body.close.end;
                }
                self.block(source, body, start, around, false)
            }
            Stmt::DoWhile { body, condition } => {
                self.block(source, body, start, around, false);
                condition.span.end
            }
            Stmt::Labeled { statement, .. } => {
                let after = source.start(source.index(start) + 2);
                self.statement(source, statement, after, own)
            }
            Stmt::LoopElse {
                statement,
                otherwise,
            } => {
                let end = self.statement(source, statement, start, own);
                self.block(source, otherwise, end, around, false)
            }
            Stmt::For { end, body, .. } => self.block(source, body, end.span.end, around, false),
            Stmt::ForEach { list, body, .. } => {
                self.block(source, body, list.span.end, around, false)
            }
            Stmt::Lock { shared, body, .. } => {
                self.block(source, body, shared.span.end, around, false)
            }
            Stmt::Match {
                subject,
                cases,
                otherwise,
                is_switch,
            } => {
                let open = self.cases_open(source, subject.span.end);
                self.cases(source, cases, otherwise.as_ref(), open, around, *is_switch);
                end_of(source, open)
            }
            Stmt::Try {
                body,
                handlers,
                last,
            } => {
                let mut end = self.block(source, body, start, around, false);
                for handler in handlers {
                    end = self.block(
                        source,
                        &handler.body,
                        end.max(handler.span.start),
                        around,
                        false,
                    );
                }
                match last {
                    Some(block) => self.block(source, block, end, around, false),
                    None => end,
                }
            }
        }
    }

    /// The token that opens the cases of a `match`.
    pub fn cases_open(&self, source: &Source, after: usize) -> usize {
        source.next(after, &[open_kind(source)])
    }

    fn cases(
        &mut self,
        source: &Source,
        cases: &[Case],
        otherwise: Option<&Block>,
        open: usize,
        around: Option<(usize, usize)>,
        is_switch: bool,
    ) {
        let mut end = source.end(open);
        for case in cases {
            end = self.block(source, &case.body, end, around, is_switch);
        }
        if let Some(block) = otherwise {
            self.block(source, block, end, around, is_switch);
        }
    }
}

/// Where the lines with imports end, which also choose the language of the reserved words.
fn after_imports(source: &Source) -> usize {
    let mut index = 0;
    while matches!(
        source.kind(index),
        TokenKind::Import | TokenKind::Namespace | TokenKind::Semicolon
    ) {
        index += 1;
        while !source.tokens[index].newline_before
            && !matches!(source.kind(index), TokenKind::Semicolon | TokenKind::Eof)
        {
            index += 1;
        }
    }
    source.start(index)
}

fn open_kind(source: &Source) -> TokenKind {
    if source.step == Step::HighToMedium {
        TokenKind::Colon
    } else {
        TokenKind::LBrace
    }
}

/// The token that opens what a type has.
pub fn open_of_type(source: &Source, after: usize) -> usize {
    source.next(after, &[open_kind(source)])
}

/// Where what a token opens ends.
pub fn end_of(source: &Source, open: usize) -> usize {
    match source.indented_end(open) {
        Some(end) => end,
        None if *source.kind(open) == TokenKind::LBrace => source.end(source.closing(open)),
        None => source.end(open),
    }
}

fn begins_item(kind: &TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Public
            | TokenKind::Private
            | TokenKind::Protected
            | TokenKind::Const
            | TokenKind::Abstract
            | TokenKind::Unsafe
            | TokenKind::Fn
            | TokenKind::Struct
            | TokenKind::Class
            | TokenKind::Enum
            | TokenKind::Interface
    )
}

/// Whether a function is one of an interface, which has no body.
pub trait HasNoBody {
    fn has_no_body(&self, function: &isimud_ast::Function) -> bool;
}

impl HasNoBody for Program {
    fn has_no_body(&self, function: &isimud_ast::Function) -> bool {
        matches!(function.linkage, isimud_ast::Linkage::Foreign { .. })
    }
}
