//! Blocks and statements.

use super::*;

impl Parser<'_> {
    pub(super) fn block(&mut self) -> Parse<Block> {
        self.block_ending_at(&[])
    }

    /// Parses a block. A statement cannot start with any of `followers`, tokens that
    /// may come after the block, so finding it means the `}` is missing.
    pub(super) fn block_ending_at(&mut self, followers: &[TokenKind]) -> Parse<Block> {
        if self.is_high() && self.at(&TokenKind::Colon) {
            let next = &self.tokens[self.pos + 1];
            if !next.newline_before && next.kind != TokenKind::Eof {
                self.bump();
                return self.inline_block();
            }
        }
        self.in_block(|parser, open| parser.block_after(open, followers))
    }

    /// Parses the statements after a `:` on the same line.
    pub(super) fn inline_block(&mut self) -> Parse<Block> {
        let mut statements = Vec::new();
        loop {
            let token = self.peek();
            let has_block = matches!(
                token.kind,
                TokenKind::If
                    | TokenKind::While
                    | TokenKind::Loop
                    | TokenKind::For
                    | TokenKind::Match
                    | TokenKind::Try
            );
            if has_block || self.at_switch(0) || self.at_do(0) || self.at_label() {
                return Err(Diagnostic::error(
                    token.span,
                    "a block on the same line can only hold simple statements",
                )
                .with_help("put it on the next line, with more indentation"));
            }
            self.unended_statement(&mut statements)?;
            let continues = self.at(&TokenKind::Semicolon)
                && !self.tokens[self.pos + 1].newline_before
                && self.tokens[self.pos + 1].kind != TokenKind::Eof;
            if !continues {
                let close = self.tokens[self.pos - 1].span;
                return Ok(Block { statements, close });
            }
            self.bump();
        }
    }

    /// Runs `parse` at the start of a block, after its `{` or its indentation.
    /// `parse` receives the span of what opened it and consumes what closes it.
    pub(super) fn in_block<T>(
        &mut self,
        parse: impl FnOnce(&mut Self, Span) -> Parse<T>,
    ) -> Parse<T> {
        let open = if self.is_high() {
            if self.at(&TokenKind::LBrace) {
                self.stopped = true;
                return Err(Diagnostic::error(
                    self.peek().span,
                    "blocks are written with `:` and indentation in high-level files",
                )
                .with_help("to use braces, make `levelDefine: medium` the first line"));
            }
            let colon = self.expect(&TokenKind::Colon)?.span;
            if !self.at(&TokenKind::Indent) {
                return Err(
                    Diagnostic::error(self.peek().span, "expected an indented block")
                        .with_help("indent the lines of the block, or write `pass` if it is empty"),
                );
            }
            colon
        } else {
            if !self.at(&TokenKind::LBrace) {
                return Err(self.unexpected(&TokenKind::LBrace.describe()));
            }
            self.peek().span
        };
        if self.blocks == MAX_BLOCKS {
            return Err(
                Diagnostic::error(self.peek().span, "blocks are nested too deeply")
                    .with_help("move the inner blocks to a function"),
            );
        }
        self.bump();
        self.blocks += 1;
        let parsed = parse(self, open);
        self.blocks -= 1;
        parsed
    }

    /// Handles a file that ends inside braces. Only the innermost ones are
    /// reported, as the rest is a consequence.
    pub(super) fn unclosed(&mut self, open: Span) -> Parse<()> {
        if self.unclosed_block {
            return Ok(());
        }
        self.unclosed_block = true;
        Err(Diagnostic::error(open, "this block is never closed"))
    }

    /// Parses a block whose opening brace was just consumed.
    pub(super) fn block_after(&mut self, open: Span, followers: &[TokenKind]) -> Parse<Block> {
        let mut statements = Vec::new();
        loop {
            while self.eat(&TokenKind::Semicolon) {}
            if self.at_close() {
                let close = self.bump().span;
                return Ok(Block { statements, close });
            }
            if followers.iter().any(|follower| self.at(follower)) {
                let token = self.peek();
                let found = token.kind.describe();
                self.diagnostics.push(Diagnostic::error(
                    token.span,
                    format!("expected `}}` before {found}"),
                ));
                return Ok(Block {
                    statements,
                    close: token.span,
                });
            }
            if self.at(&TokenKind::Eof) {
                self.unclosed(open)?;
                let close = self.peek().span;
                return Ok(Block { statements, close });
            }
            let start = self.pos;
            if let Err(diagnostic) = self.statement(&mut statements) {
                self.diagnostics.push(diagnostic);
                self.recover_to_statement(start);
            }
        }
    }

    /// Parses a statement and adds it to `statements`. `pass` adds nothing.
    pub(super) fn statement(&mut self, statements: &mut Vec<Stmt>) -> Parse<()> {
        let first = &self.peek().kind;
        self.unended_statement(statements)?;
        self.end_of_line().map_err(|diagnostic| match first {
            TokenKind::Ident(name) if name == "def" => {
                diagnostic.with_help("functions are declared with `fn`")
            }
            _ => diagnostic,
        })
    }

    /// Parses a statement without checking what follows it.
    pub(super) fn unended_statement(&mut self, statements: &mut Vec<Stmt>) -> Parse<()> {
        let token = self.peek();
        let statement = match token.kind {
            TokenKind::Pass if self.is_high() => {
                self.bump();
                return Ok(());
            }
            TokenKind::Indent => Err(Diagnostic::error(token.span, "unexpected indentation")
                .with_help("only the lines of a block, after a `:`, have more indentation")),
            TokenKind::Let | TokenKind::Var if self.is_high() => Err(self.no_declaration()),
            _ if self.at_level() => Err(misplaced_level(token.span)),
            TokenKind::Let => self.declaration(false),
            TokenKind::Var => self.declaration(true),
            TokenKind::Return => self.return_statement(),
            TokenKind::If => self.if_statement(),
            TokenKind::While => self.while_statement(),
            TokenKind::Loop => self.loop_statement(),
            TokenKind::For => self
                .for_statement()
                .and_then(|statement| self.loop_else(statement)),
            TokenKind::Break | TokenKind::Continue => self.jump_statement(),
            TokenKind::Match => self.match_statement(),
            TokenKind::Try => self.try_statement(),
            TokenKind::Throw | TokenKind::Raise => self.throw_statement(),
            TokenKind::Unsafe => self.unsafe_statement(),
            TokenKind::Defer => self.defer_statement(),
            _ if self.at_label() => self.labeled_statement(),
            _ if self.at_switch(0) => self.switch_statement(),
            _ if self.at_do(0) => self.do_statement(),
            _ if self.at_global() => self.global_statement(),
            _ if self.at_lock() => self.lock_statement(),
            _ => self.assignment_or_expression(),
        };
        statements.push(statement?);
        Ok(())
    }

    /// Whether `global` comes next with a name after it. It is no keyword elsewhere.
    pub(super) fn at_global(&self) -> bool {
        let next = &self.tokens[self.pos + 1..];
        self.is_high()
            && matches!(&self.peek().kind, TokenKind::Ident(name) if name == "global")
            && next.first().is_some_and(|next| {
                matches!(next.kind, TokenKind::Ident(_)) && !next.newline_before
            })
    }

    /// Whether `lock value in` comes next. `lock` is no keyword elsewhere.
    pub(super) fn at_lock(&self) -> bool {
        matches!(
            &self.tokens[self.pos..],
            [lock, name, after, ..]
                if matches!(&lock.kind, TokenKind::Ident(word) if word == "lock")
                    && matches!(name.kind, TokenKind::Ident(_))
                    && !name.newline_before
                    && after.kind == TokenKind::In
        )
    }

    pub(super) fn lock_statement(&mut self) -> Parse<Stmt> {
        self.bump();
        let name = self.name("a variable name")?;
        self.expect(&TokenKind::In)?;
        Ok(Stmt::Lock {
            name,
            shared: self.head()?,
            body: self.block()?,
        })
    }

    pub(super) fn global_statement(&mut self) -> Parse<Stmt> {
        self.bump();
        let mut names = vec![self.name("a variable name")?];
        while self.eat(&TokenKind::Comma) {
            names.push(self.name("a variable name")?);
        }
        Ok(Stmt::Global(names))
    }

    // Blocks nest through `unended_statement`, so what each statement needs on the
    // stack is kept out of it.

    /// Parses the expression before the block of a statement. If it is missing, the `{` of
    /// the block would look like a map, which only goes there in parentheses.
    pub(super) fn head(&mut self) -> Parse<Expr> {
        if !self.is_high() && self.at(&TokenKind::LBrace) {
            return Err(self.expected_expression());
        }
        self.expression()
    }

    pub(super) fn unsafe_statement(&mut self) -> Parse<Stmt> {
        let span = self.bump().span;
        self.low_only(span, "`unsafe` exists")?;
        Ok(Stmt::Unsafe(self.block()?))
    }

    pub(super) fn defer_statement(&mut self) -> Parse<Stmt> {
        let span = self.bump().span;
        self.low_only(span, "`defer` exists")?;
        Ok(Stmt::Defer(self.block_or_statement()?))
    }

    pub(super) fn while_statement(&mut self) -> Parse<Stmt> {
        self.bump();
        let statement = Stmt::While {
            condition: self.head()?,
            body: self.block()?,
        };
        self.loop_else(statement)
    }

    // `switch`, `case`, `default`, `do` and labels are names everywhere else, so programs can
    // have variables that are called like that.

    fn at_word_after(&self, offset: usize, word: &str) -> bool {
        let token = self.tokens.get(self.pos + offset);
        token.is_some_and(|token| matches!(&token.kind, TokenKind::Ident(name) if name == word))
    }

    /// Whether a value begins there, after a word on the same line.
    fn at_value(&self, offset: usize) -> bool {
        self.tokens.get(self.pos + offset).is_some_and(|token| {
            !token.newline_before
                && matches!(
                    token.kind,
                    TokenKind::Ident(_)
                        | TokenKind::Int(_)
                        | TokenKind::Str(_)
                        | TokenKind::StrStart(_)
                        | TokenKind::True
                        | TokenKind::False
                        | TokenKind::Minus
                )
        })
    }

    /// Whether `switch value` is there. `switch (value)` could be a call, if no block follows.
    fn at_switch(&self, offset: usize) -> bool {
        if !self.at_word_after(offset, "switch") {
            return false;
        }
        let start = self.pos + offset + 1;
        if self.tokens[start].kind != TokenKind::LParen {
            return self.at_value(offset + 1) && self.tokens[start].kind != TokenKind::Minus;
        }
        let mut depth = 0usize;
        for (index, token) in self.tokens.iter().enumerate().skip(start) {
            match token.kind {
                TokenKind::LParen => depth += 1,
                TokenKind::RParen => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                let after = self.tokens.get(index + 1).map(|token| &token.kind);
                return after
                    == Some(if self.is_high() {
                        &TokenKind::Colon
                    } else {
                        &TokenKind::LBrace
                    });
            }
        }
        false
    }

    fn at_do(&self, offset: usize) -> bool {
        let next = |more: usize| {
            self.tokens
                .get(self.pos + offset + more)
                .map(|token| &token.kind)
        };
        self.at_word_after(offset, "do")
            && if self.is_high() {
                next(1) == Some(&TokenKind::Colon) && next(2) == Some(&TokenKind::Indent)
            } else {
                next(1) == Some(&TokenKind::LBrace)
            }
    }

    /// Whether `name:` comes next with a loop or `switch` after it.
    fn at_label(&self) -> bool {
        let next = |more: usize| self.tokens.get(self.pos + more).map(|token| &token.kind);
        matches!(next(0), Some(TokenKind::Ident(_)))
            && next(1) == Some(&TokenKind::Colon)
            && (matches!(
                next(2),
                Some(TokenKind::For | TokenKind::While | TokenKind::Loop)
            ) || self.at_switch(2)
                || self.at_do(2))
    }

    fn labeled_statement(&mut self) -> Parse<Stmt> {
        let label = self.name("a label")?;
        self.expect(&TokenKind::Colon)?;
        let mut statements = Vec::new();
        self.unended_statement(&mut statements)?;
        let statement = statements.pop().expect("a loop is a statement");
        Ok(Stmt::Labeled {
            label,
            statement: Box::new(statement),
        })
    }

    fn jump_statement(&mut self) -> Parse<Stmt> {
        let token = self.bump();
        let next = self.peek();
        let has_label = matches!(next.kind, TokenKind::Ident(_)) && !next.newline_before;
        let label = if has_label {
            Some(self.name("a label")?)
        } else {
            None
        };
        Ok(if token.kind == TokenKind::Break {
            Stmt::Break(token.span, label)
        } else {
            Stmt::Continue(token.span, label)
        })
    }

    /// Adds the `else` after a loop, if there is one.
    fn loop_else(&mut self, statement: Stmt) -> Parse<Stmt> {
        if !self.at(&TokenKind::Else) {
            return Ok(statement);
        }
        if !self.is_high() {
            return Err(Diagnostic::error(
                self.peek().span,
                "only high-level files have an `else` after a loop",
            ));
        }
        self.bump();
        Ok(Stmt::LoopElse {
            statement: Box::new(statement),
            otherwise: self.block()?,
        })
    }

    fn do_statement(&mut self) -> Parse<Stmt> {
        self.bump();
        let body = self.block()?;
        if !self.eat(&TokenKind::While) {
            return Err(self.unexpected("`while` after the block of `do`"));
        }
        let condition = self.expression()?;
        self.loop_else(Stmt::DoWhile { body, condition })
    }

    fn switch_statement(&mut self) -> Parse<Stmt> {
        self.bump();
        let subject = self.head()?;
        let (cases, otherwise) = self.in_block(Self::switch_cases)?;
        Ok(Stmt::Match {
            subject,
            cases,
            otherwise,
            is_switch: true,
        })
    }

    fn at_case(&self) -> bool {
        self.at_word_after(0, "case") && self.at_value(1)
    }

    fn at_default(&self) -> bool {
        self.at_word_after(0, "default") && self.tokens[self.pos + 1].kind == TokenKind::Colon
    }

    /// Parses the cases of a `switch`, whose opening brace was just consumed.
    fn switch_cases(&mut self, open: Span) -> Parse<(Vec<Case>, Option<Block>)> {
        let mut cases = Vec::new();
        let mut otherwise = None;
        loop {
            while self.eat(&TokenKind::Semicolon) {}
            if self.at_close() {
                self.bump();
                return Ok((cases, otherwise));
            }
            if self.at(&TokenKind::Eof) {
                self.unclosed(open)?;
                return Ok((cases, otherwise));
            }
            if otherwise.is_some() {
                return Err(Diagnostic::error(
                    self.peek().span,
                    "`default` must be the last case of a `switch`",
                ));
            }
            let start = self.peek().span;
            if self.at_default() {
                self.bump();
                otherwise = Some(self.switch_body(start)?);
            } else if self.at_case() {
                self.bump();
                let (patterns, guard) = self.patterns(true)?;
                let body = self.switch_body(start)?;
                cases.push(Case {
                    patterns,
                    guard,
                    body,
                });
            } else {
                return Err(self.unexpected("`case` or `default`"));
            }
        }
    }

    /// Parses the statements of a case, up to the next one. A `break` at the end is a habit
    /// from C, and changes nothing.
    fn switch_body(&mut self, start: Span) -> Parse<Block> {
        let is_block = self.is_high() || self.tokens[self.pos + 1].kind == TokenKind::LBrace;
        let mut body = if self.is_high() {
            self.block()?
        } else {
            self.expect(&TokenKind::Colon)?;
            if is_block {
                self.block()?
            } else {
                Block {
                    statements: Vec::new(),
                    close: start,
                }
            }
        };
        if !self.is_high() {
            let first = self.pos;
            loop {
                while self.eat(&TokenKind::Semicolon) {}
                let ends = self.at_close()
                    || self.at(&TokenKind::Eof)
                    || self.at_case()
                    || self.at_default();
                if ends {
                    break;
                }
                let start = self.pos;
                if let Err(diagnostic) = self.statement(&mut body.statements) {
                    self.diagnostics.push(diagnostic);
                    self.recover_to_statement(start);
                }
            }
            if self.pos == first && !is_block {
                return Err(
                    Diagnostic::error(start, "this case does nothing").with_help(
                        "a case never goes on with the next one: write `case 1, 2:` for several \
                     values, or `break` to do nothing",
                    ),
                );
            }
            body.close = self.tokens[self.pos - 1].span;
        }
        if matches!(body.statements.last(), Some(Stmt::Break(_, None))) {
            body.statements.pop();
        }
        Ok(body)
    }

    pub(super) fn loop_statement(&mut self) -> Parse<Stmt> {
        self.bump();
        Ok(Stmt::Loop {
            body: self.block()?,
        })
    }

    pub(super) fn return_statement(&mut self) -> Parse<Stmt> {
        let span = self.bump().span;
        let next = self.peek();
        let is_bare = next.newline_before
            || matches!(
                next.kind,
                TokenKind::Semicolon | TokenKind::RBrace | TokenKind::Eof
            );
        Ok(Stmt::Return {
            span,
            value: if is_bare { None } else { Some(self.values()?) },
        })
    }

    pub(super) fn throw_statement(&mut self) -> Parse<Stmt> {
        Ok(Stmt::Throw {
            span: self.bump().span,
            error: self.expression()?,
        })
    }

    pub(super) fn try_statement(&mut self) -> Parse<Stmt> {
        self.bump();
        let keyword = if self.is_high() {
            TokenKind::Except
        } else {
            TokenKind::Catch
        };
        let body = self.block_ending_at(&[keyword.clone(), TokenKind::Finally])?;
        if !self.at(&keyword) && !self.at(&TokenKind::Finally) {
            let keyword = keyword.describe();
            return Err(self.unexpected(&format!("{keyword} after the block of `try`")));
        }
        let mut handlers = Vec::new();
        while self.at(&keyword) {
            handlers.push(self.handler(&keyword)?);
        }
        let last = if self.eat(&TokenKind::Finally) {
            Some(self.block()?)
        } else {
            None
        };
        Ok(Stmt::Try {
            body,
            handlers,
            last,
        })
    }

    pub(super) fn handler(&mut self, keyword: &TokenKind) -> Parse<Handler> {
        let mut span = self.bump().span;
        let (mut ty, mut name) = (None, None);
        if matches!(self.peek().kind, TokenKind::Ident(_)) {
            let written = self.type_ref()?;
            if self.eat(&TokenKind::As) {
                ty = Some(written);
                name = Some(self.name("a name for the error")?);
            } else if written.module.is_none() && written.args.is_empty() {
                name = Some(written.name);
            } else {
                ty = Some(written);
            }
            span = span.to(self.tokens[self.pos - 1].span);
        }
        let body = self.block_ending_at(&[keyword.clone(), TokenKind::Finally])?;
        Ok(Handler {
            span,
            ty,
            name,
            body,
        })
    }

    pub(super) fn match_statement(&mut self) -> Parse<Stmt> {
        self.bump();
        let subject = self.head()?;
        let (cases, otherwise) = self.in_block(|parser, open| parser.cases(open, true))?;
        Ok(Stmt::Match {
            subject,
            cases,
            otherwise,
            is_switch: false,
        })
    }

    /// Parses a `match` that gives a value.
    pub(super) fn match_value(&mut self) -> Parse<Expr> {
        let start = self.peek().span;
        if self.nesting == MAX_NESTING {
            return Err(too_complex(start));
        }
        self.bump();
        self.nesting += 1;
        // Lines count again, also between parentheses.
        let parens = std::mem::take(&mut self.parens);
        if !self.is_high() && self.at(&TokenKind::LBrace) {
            return Err(self.expected_expression());
        }
        let subject = Box::new(self.whole_expr()?);
        let (cases, otherwise) = self.in_block(|parser, open| parser.cases(open, false))?;
        self.parens = parens;
        self.nesting -= 1;
        Ok(Expr {
            kind: ExprKind::Match {
                subject,
                cases,
                otherwise,
            },
            span: start.to(self.tokens[self.pos - 1].span),
        })
    }

    /// Parses the patterns of a case and the condition after them. In a statement, each is an
    /// expression of its own, and otherwise part of the one around the `match`.
    fn patterns(&mut self, is_statement: bool) -> Parse<(Vec<Pattern>, Option<Expr>)> {
        let mut patterns = Vec::new();
        loop {
            self.start_part(is_statement);
            patterns.push(self.pattern()?);
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        let guard = if self.eat(&TokenKind::If) {
            self.start_part(is_statement);
            Some(self.expr(0)?)
        } else {
            None
        };
        Ok((patterns, guard))
    }

    fn start_part(&mut self, is_statement: bool) {
        if is_statement {
            self.nesting = 0;
            self.operators = 0;
            self.parens = 0;
        }
    }

    /// Parses the cases of a `match`, whose opening brace was just consumed. They hold
    /// statements, or each a value.
    pub(super) fn cases(
        &mut self,
        open: Span,
        is_statement: bool,
    ) -> Parse<(Vec<Case>, Option<Block>)> {
        let mut cases = Vec::new();
        let mut otherwise = None;
        loop {
            while self.eat(&TokenKind::Semicolon) {}
            if self.at_close() {
                self.bump();
                return Ok((cases, otherwise));
            }
            if self.at(&TokenKind::Eof) {
                self.unclosed(open)?;
                return Ok((cases, otherwise));
            }
            if otherwise.is_some() {
                return Err(Diagnostic::error(
                    self.peek().span,
                    "`else` must be the last case of a `match`",
                ));
            }
            if self.eat(&TokenKind::Else) {
                otherwise = Some(self.case_body(is_statement)?);
            } else {
                let (patterns, guard) = self.patterns(is_statement)?;
                let body = self.case_body(is_statement)?;
                cases.push(Case {
                    patterns,
                    guard,
                    body,
                });
            }
            self.end_of_entry()?;
        }
    }

    /// Parses `=>` and the block or single statement after it. In high-level
    /// files, a case has a block like any other.
    pub(super) fn case_body(&mut self, is_statement: bool) -> Parse<Block> {
        if !is_statement {
            self.expect(if self.is_high() {
                &TokenKind::Colon
            } else {
                &TokenKind::FatArrow
            })?;
            let value = self.whole_expr()?;
            return Ok(Block {
                close: value.span,
                statements: vec![Stmt::Expr(value)],
            });
        }
        if self.is_high() {
            return self.block();
        }
        self.expect(&TokenKind::FatArrow)?;
        self.block_or_statement()
    }

    pub(super) fn block_or_statement(&mut self) -> Parse<Block> {
        if self.at(&TokenKind::LBrace) {
            return self.block();
        }
        let mut statements = Vec::new();
        self.unended_statement(&mut statements)?;
        let close = self.tokens[self.pos - 1].span;
        Ok(Block { statements, close })
    }

    /// Parses a type that is a pattern, if there is one that can be nothing else.
    pub(super) fn type_pattern(&mut self) -> Parse<Option<Pattern>> {
        let (pos, nesting, errors) = (self.pos, self.nesting, self.diagnostics.len());
        if let Ok(ty) = self.type_ref() {
            if self.eat(&TokenKind::As) {
                let name = Some(self.name("a name for the value")?);
                return Ok(Some(Pattern::Type { ty, name }));
            }
            if !ty.args.is_empty() || ty.shape != Shape::Named {
                return Ok(Some(Pattern::Type { ty, name: None }));
            }
        }
        self.pos = pos;
        self.nesting = nesting;
        self.diagnostics.truncate(errors);
        Ok(None)
    }

    pub(super) fn pattern(&mut self) -> Parse<Pattern> {
        if let Some(pattern) = self.type_pattern()? {
            return Ok(pattern);
        }
        if !matches!(self.peek().kind, TokenKind::Ident(_)) {
            let start = self.expr(0)?;
            if !self.at(&TokenKind::DotDot) && !self.at(&TokenKind::DotDotEq) {
                return Ok(Pattern::Literal(start));
            }
            let inclusive = self.bump().kind == TokenKind::DotDotEq;
            return Ok(Pattern::Range {
                start,
                end: self.expr(0)?,
                inclusive,
            });
        }
        let name = self.name("a variant name")?;
        if self.at(&TokenKind::Dot) {
            return Err(Diagnostic::error(
                name.span,
                "the variants of a `match` are written without the name of the enum",
            ));
        }
        let mut values = None;
        if self.eat(&TokenKind::LParen) {
            let mut names = Vec::new();
            while !self.at(&TokenKind::RParen) {
                names.push(self.name("a name")?);
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
            self.expect_list_end()?;
            values = Some(names);
        }
        Ok(Pattern::Variant { name, values })
    }

    /// Parses the block of an `if` that may be followed by `else`.
    pub(super) fn branch_body(&mut self) -> Parse<Block> {
        self.block_ending_at(&[TokenKind::Else])
    }

    pub(super) fn if_statement(&mut self) -> Parse<Stmt> {
        let mut branches = Vec::new();
        let mut otherwise = None;
        while self.eat(&TokenKind::If) || self.eat(&TokenKind::Elif) {
            branches.push(Branch {
                condition: self.head()?,
                body: self.branch_body()?,
            });
            if self.is_high() && self.at(&TokenKind::Elif) {
                continue;
            }
            if !self.eat(&TokenKind::Else) {
                break;
            }
            if self.is_high() && self.at(&TokenKind::If) {
                return Err(Diagnostic::error(
                    self.tokens[self.pos - 1].span.to(self.peek().span),
                    "`else if` is written `elif` in high-level files",
                ));
            }
            if !self.at(&TokenKind::If) {
                otherwise = Some(self.block()?);
                break;
            }
        }
        Ok(Stmt::If {
            branches,
            otherwise,
        })
    }

    /// Parses the rest of a statement that starts with `let` or `var`.
    pub(super) fn declaration(&mut self, mutable: bool) -> Parse<Stmt> {
        self.bump();
        if self.at(&TokenKind::LParen) {
            return self.unpacking_declaration(mutable);
        }
        let name = self.name("a variable name")?;
        let ty = if self.eat(&TokenKind::Colon) {
            Some(self.type_ref()?)
        } else {
            None
        };
        if let (Some(written), false) = (&ty, self.at(&TokenKind::Assign)) {
            let token = self.peek();
            let ends = token.newline_before
                || matches!(token.kind, TokenKind::Semicolon | TokenKind::RBrace);
            if ends && !mutable {
                let message = format!("`{}` never gets a value", name.text);
                return Err(Diagnostic::error(name.span, message)
                    .with_help("give it one here, or declare it with `var` to do so later"));
            }
            if ends {
                let ty = written.clone();
                return Ok(Stmt::Declare { name, ty });
            }
        }
        self.expect(&TokenKind::Assign)?;
        Ok(Stmt::Let {
            name,
            mutable,
            ty,
            value: self.expression()?,
        })
    }

    /// Parses the rest of `let (a, b) = f()`, or `let (a: i32, b: i32) = f()`.
    pub(super) fn unpacking_declaration(&mut self, mutable: bool) -> Parse<Stmt> {
        let start = self.bump().span;
        let mut parts = Vec::new();
        while !self.at(&TokenKind::RParen) {
            let name = self.name("a variable name")?;
            let ty = if self.eat(&TokenKind::Colon) {
                Some(self.type_ref()?)
            } else {
                None
            };
            parts.push(Stmt::Let {
                value: part(parts.len(), name.span),
                name,
                mutable,
                ty,
            });
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        let close = self.expect(&TokenKind::RParen)?.span;
        fits_tuple(parts.len(), start.to(close))?;
        self.expect(&TokenKind::Assign)?;
        Ok(Stmt::Unpack {
            parts,
            value: self.expression()?,
            is_loop: false,
        })
    }

    /// Parses an expression, or in high-level files several with commas, which are a tuple.
    pub(super) fn values(&mut self) -> Parse<Expr> {
        let first = self.expression()?;
        let is_one = !self.is_high() || self.in_steps || !self.at(&TokenKind::Comma);
        if is_one || self.peek().newline_before {
            return Ok(first);
        }
        let mut values = vec![first];
        while self.eat(&TokenKind::Comma) {
            values.push(self.expression()?);
        }
        tuple(values)
    }

    /// Whether `for` is followed by what it does first, as in C, and not by `in`.
    pub(super) fn at_steps(&self) -> bool {
        if self.at_parens_before(&|kind| *kind == TokenKind::In) {
            return false;
        }
        let next = |after: usize| self.tokens.get(self.pos + after).map(|token| &token.kind);
        if self.is_high() && matches!(next(0), Some(TokenKind::Ident(_))) {
            // Several variables can come first, as in `for a, b = 0, 1; ...`.
            let mut rest = self.tokens[self.pos..].iter().map(|token| &token.kind);
            let after = rest.find(|kind| !matches!(kind, TokenKind::Ident(_) | TokenKind::Comma));
            return matches!(
                after,
                Some(TokenKind::Assign | TokenKind::Colon | TokenKind::Semicolon)
            );
        }
        match next(0) {
            Some(TokenKind::Var | TokenKind::Let | TokenKind::Semicolon | TokenKind::LParen) => {
                true
            }
            Some(TokenKind::Ident(_)) => matches!(
                next(1),
                Some(TokenKind::Assign | TokenKind::Colon | TokenKind::Semicolon)
            ),
            _ => false,
        }
    }

    /// Parses one of the statements that commas separate in a `for` as in C.
    pub(super) fn step(&mut self) -> Parse<Stmt> {
        self.in_steps = true;
        let parsed = self.assignment_or_expression();
        self.in_steps = false;
        parsed
    }

    /// Parses `for i = 0; i < 10; i += 1 { }`, after `for`.
    pub(super) fn for_steps(&mut self) -> Parse<Stmt> {
        let start = self.pos;
        let has_parens = self.eat(&TokenKind::LParen);
        let mut first = Vec::new();
        let has_keyword = matches!(self.peek().kind, TokenKind::Var | TokenKind::Let);
        if has_keyword && self.is_high() {
            let error = self.no_declaration();
            self.diagnostics.push(error);
            self.bump();
        }
        let is_declared = has_keyword && !self.is_high();
        if self.at(&TokenKind::Let) {
            let message = "the variable of this `for` has to change";
            let error = Diagnostic::error(self.peek().span, message);
            self.diagnostics.push(error.with_help("use `var`"));
        }
        if is_declared {
            first.push(self.declaration(true)?);
        }
        while !self.at(&TokenKind::Semicolon) {
            if !first.is_empty() {
                if self.is_high() && !self.at(&TokenKind::Comma) {
                    return Err(self.not_steps(start));
                }
                self.expect(&TokenKind::Comma)?;
            }
            let has_type = !self.is_high() && self.tokens[self.pos + 1].kind == TokenKind::Colon;
            first.push(if is_declared || has_type {
                self.pos -= 1;
                self.declaration(true)?
            } else {
                self.step()?
            });
            // `i = 0, 1` would be a tuple anywhere else.
            if let (true, Some(Stmt::Expr(value))) = (self.is_high(), first.last()) {
                if !matches!(value.kind, ExprKind::Call { .. }) {
                    let message = "expected `;` or something such as `i = 0`";
                    let error = Diagnostic::error(value.span, message);
                    self.diagnostics.push(error);
                }
            }
        }
        self.expect(&TokenKind::Semicolon)?;
        let condition = if self.at(&TokenKind::Semicolon) {
            None
        } else {
            Some(self.expression()?)
        };
        self.expect(&TokenKind::Semicolon)?;
        let mut step = Vec::new();
        while !matches!(
            self.peek().kind,
            TokenKind::LBrace | TokenKind::RParen | TokenKind::Colon
        ) {
            if !step.is_empty() {
                if self.is_high() && !self.at(&TokenKind::Comma) {
                    return Err(self.unexpected(&TokenKind::Colon.describe()));
                }
                self.expect(&TokenKind::Comma)?;
            }
            step.push(self.step()?);
        }
        if has_parens {
            self.expect(&TokenKind::RParen)?;
        }
        Ok(Stmt::ForSteps {
            first,
            condition,
            step,
            body: self.block()?,
        })
    }

    /// The error for a `for` in a high-level file that goes neither through something nor on
    /// as in C. Its first part starts at `start`.
    pub(super) fn not_steps(&self, start: usize) -> Diagnostic {
        let error = self.unexpected("`;`");
        match &self.tokens[start].kind {
            TokenKind::Ident(name) => error.with_help(format!(
                "to count, write `for {name} in range(10)` or `for {name} = 0; {name} < 10; {name}++`"
            )),
            _ => error,
        }
    }

    /// The error for a `let` or `var`, which comes next, in a high-level file.
    pub(super) fn no_declaration(&self) -> Diagnostic {
        let token = self.peek();
        let keyword = token.kind.describe();
        Diagnostic::error(
            token.span,
            "variables are declared by giving them a value in high-level files",
        )
        .with_help(format!("remove {keyword}"))
    }

    /// Whether `++` or `--` comes next, and nothing after it that it could be a part of.
    pub(super) fn at_increment(&self) -> bool {
        let [first, second, after, ..] = &self.tokens[self.pos..] else {
            return false;
        };
        let is_pair = matches!(
            (&first.kind, &second.kind),
            (TokenKind::Plus, TokenKind::Plus) | (TokenKind::Minus, TokenKind::Minus)
        );
        let ends = matches!(
            after.kind,
            TokenKind::Semicolon
                | TokenKind::Comma
                | TokenKind::LBrace
                | TokenKind::RBrace
                | TokenKind::RParen
                | TokenKind::Colon
                | TokenKind::Eof
        );
        is_pair
            && !first.newline_before
            && first.span.end == second.span.start
            && (after.newline_before || ends)
    }

    /// The operator of an assignment that comes next, and how many tokens it has.
    pub(super) fn assignment(&self) -> Option<(Option<BinaryOp>, usize)> {
        let token = self.peek();
        if token.newline_before {
            return None;
        }
        if let Some(next) = self.tokens.get(self.pos + 1) {
            let shift = match (&token.kind, &next.kind) {
                (TokenKind::Lt, TokenKind::LtEq) => Some(BinaryOp::ShiftLeft),
                (TokenKind::Gt, TokenKind::GtEq) => Some(BinaryOp::ShiftRight),
                _ => None,
            };
            if shift.is_some() && token.span.end == next.span.start {
                return Some((shift, 2));
            }
        }
        assignment_operator(token).map(|op| (op, 1))
    }

    /// The binary operator that comes next, how tight it binds, and how many tokens it has.
    pub(super) fn binary_operator(&self) -> Option<(BinaryOp, u8, usize)> {
        let token = self.peek();
        if let Some(next) = self.tokens.get(self.pos + 1) {
            if token.span.end == next.span.start {
                match (&token.kind, &next.kind) {
                    (TokenKind::Lt, TokenKind::Lt) => return Some((BinaryOp::ShiftLeft, 7, 2)),
                    (TokenKind::Gt, TokenKind::Gt) => return Some((BinaryOp::ShiftRight, 7, 2)),
                    (TokenKind::Lt, TokenKind::LtEq) | (TokenKind::Gt, TokenKind::GtEq) => {
                        return None;
                    }
                    _ => {}
                }
            }
        }
        binary_op(&token.kind).map(|(op, power)| (op, power, 1))
    }

    /// Parses the rest of `a, b = b, a`, after the first variable.
    pub(super) fn together(&mut self, first: Place) -> Parse<Stmt> {
        let comma = self.peek().span;
        let only_high = Diagnostic::error(
            comma,
            "several variables get values at once only in high-level files",
        )
        .with_help("write one assignment for each");
        let mut targets = vec![first];
        while self.eat(&TokenKind::Comma) {
            let starts_with_name = matches!(self.peek().kind, TokenKind::Ident(_));
            targets.push(assigned(self.expression()?, starts_with_name)?);
        }
        if !matches!(assignment_operator(self.peek()), Some(None)) {
            return Err(self.unexpected("`=` after the variables"));
        }
        self.bump();
        let mut values = vec![self.expression()?];
        if !self.is_high() && self.at(&TokenKind::Comma) {
            return Err(only_high);
        }
        while self.eat(&TokenKind::Comma) {
            values.push(self.expression()?);
        }
        if let ([_], None) = (values.as_slice(), literal_of(&values[0])) {
            let parts = targets.into_iter().enumerate();
            let parts = parts.map(|(index, target)| Stmt::Assign {
                op: None,
                value: part(index, target.variable.span),
                target,
            });
            return Ok(Stmt::Unpack {
                parts: parts.collect(),
                value: values.remove(0),
                is_loop: false,
            });
        }
        if targets.len() != values.len() {
            let span = values[0].span.to(values[values.len() - 1].span);
            let (wanted, found) = (targets.len(), values.len());
            let noun = if found == 1 { "value" } else { "values" };
            return Err(
                Diagnostic::error(span, format!("{wanted} variables, but {found} {noun}"))
                    .with_help("give each variable its own value, as in `a, b = 0, 1`"),
            );
        }
        let pairs = targets.into_iter().zip(values);
        Ok(Stmt::Together(
            pairs
                .map(|(target, value)| Stmt::Assign {
                    target,
                    op: None,
                    value,
                })
                .collect(),
        ))
    }

    pub(super) fn assignment_or_expression(&mut self) -> Parse<Stmt> {
        let starts_with_name = matches!(self.peek().kind, TokenKind::Ident(_));
        let expr = self.expression()?;
        if self.at_increment() {
            let sign = self.bump();
            let (op, span) = match sign.kind {
                TokenKind::Plus => (BinaryOp::Add, sign.span),
                _ => (BinaryOp::Sub, sign.span),
            };
            let end = self.bump().span;
            return Ok(Stmt::Assign {
                target: assigned(expr, starts_with_name)?,
                op: Some(op),
                value: Expr {
                    kind: ExprKind::Int(1),
                    span: span.to(end),
                },
            });
        }
        let is_typed = self.is_high() && self.at(&TokenKind::Colon) && !self.peek().newline_before;
        if let (true, ExprKind::Name(text)) = (is_typed, &expr.kind) {
            let name = Name {
                text: text.clone(),
                span: expr.span,
            };
            self.bump();
            let ty = self.type_ref()?;
            if self.peek().newline_before {
                return Ok(Stmt::Declare { name, ty });
            }
            let ty = Some(ty);
            self.expect(&TokenKind::Assign)?;
            return Ok(Stmt::Let {
                name,
                mutable: true,
                ty,
                value: self.expression()?,
            });
        }
        // At the other levels, a comma also ends a case of a `match`.
        let is_second = |tokens: &[Token]| {
            matches!(
                tokens,
                [_, name, equals, ..]
                    if matches!(name.kind, TokenKind::Ident(_)) && equals.kind == TokenKind::Assign
            )
        };
        if self.at(&TokenKind::Comma)
            && !self.peek().newline_before
            && (self.is_high() || is_second(&self.tokens[self.pos..]))
        {
            let first = assigned(expr, starts_with_name)?;
            return self.together(first);
        }
        let Some((op, length)) = self.assignment() else {
            return Ok(Stmt::Expr(expr));
        };
        let target = assigned(expr, starts_with_name)?;
        self.pos += length;
        let value = if op.is_none() {
            self.values()?
        } else {
            self.expression()?
        };
        Ok(Stmt::Assign { target, op, value })
    }

    /// Parses a `for` statement.
    pub(super) fn for_statement(&mut self) -> Parse<Stmt> {
        self.bump();
        if self.at_steps() {
            return self.for_steps();
        }
        let start = self.peek().span;
        let mut names = vec![self.target()?];
        while self.eat(&TokenKind::Comma) {
            names.push(self.target()?);
        }
        if names.len() > 2 {
            let span = start.to(self.tokens[self.pos - 1].span);
            if !self.is_high() {
                let message = "a `for` has one or two variables";
                return Err(Diagnostic::error(span, message)
                    .with_help("to take tuples apart, write `for (a, b, c) in items`"));
            }
            fits_tuple(names.len(), span)?;
            names = vec![Target::Tuple(names, span)];
        }
        let mut unpacks = Vec::new();
        let mut names = names.into_iter();
        let mut next = || Some(self.named(names.next()?, &mut unpacks));
        let (Some(name), second) = (next(), next()) else {
            unreachable!("there is at least one");
        };
        self.expect(&TokenKind::In)?;
        let start = self.head()?;
        let inclusive = self.at(&TokenKind::DotDotEq);
        if second.is_some() || !inclusive && !self.at(&TokenKind::DotDot) {
            return Ok(Stmt::ForEach {
                name,
                second,
                list: start,
                body: self.unpacking_block(unpacks)?,
            });
        }
        self.bump();
        Ok(Stmt::For {
            name,
            start,
            end: self.expression()?,
            inclusive,
            body: self.unpacking_block(unpacks)?,
        })
    }

    pub(super) fn unpacking_block(&mut self, mut statements: Vec<Stmt>) -> Parse<Block> {
        let mut body = self.block()?;
        statements.append(&mut body.statements);
        body.statements = statements;
        Ok(body)
    }
}
