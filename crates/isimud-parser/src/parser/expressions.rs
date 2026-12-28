//! Expressions, from the loosest operators to the tightest.

use super::*;

impl Parser<'_> {
    /// Parses an expression that is not part of another one.
    pub(super) fn expression(&mut self) -> Parse<Expr> {
        self.nesting = 0;
        self.operators = 0;
        self.parens = 0;
        self.whole_expr()
    }

    /// Parses an expression with the `if` and `else` that may follow it.
    pub(super) fn whole_expr(&mut self) -> Parse<Expr> {
        let value = self.expr(0)?;
        if self.continues_with(&TokenKind::If) {
            // On its own, so that nested expressions without it take less stack.
            return self.conditional(value);
        }
        Ok(value)
    }

    pub(super) fn conditional(&mut self, value: Expr) -> Parse<Expr> {
        self.operators += 1;
        if self.operators > MAX_OPERATORS {
            return Err(too_complex(self.peek().span));
        }
        self.bump();
        let condition = self.expr(0)?;
        if !self.continues_with(&TokenKind::Else) {
            return Err(self.unexpected("`else`").with_help(
                "a value chosen with `if` needs one for both cases, as in `a if ready else b`",
            ));
        }
        self.bump();
        let otherwise = self.whole_expr()?;
        Ok(Expr {
            span: value.span.to(otherwise.span),
            kind: ExprKind::Conditional {
                condition: Box::new(condition),
                value: Box::new(value),
                otherwise: Box::new(otherwise),
            },
        })
    }

    /// Parses what follows the value in `[value for x in items if condition]`.
    pub(super) fn clauses(&mut self) -> Parse<Vec<Clause>> {
        let mut clauses = Vec::new();
        while self.eat(&TokenKind::For) {
            self.operators += 1;
            if self.operators > MAX_OPERATORS {
                return Err(too_complex(self.peek().span));
            }
            let name = self.name("a variable name")?;
            let second = if self.eat(&TokenKind::Comma) {
                Some(self.name("a variable name")?)
            } else {
                None
            };
            self.expect(&TokenKind::In)?;
            let list = self.expr(0)?;
            let end = match self.peek().kind {
                TokenKind::DotDot | TokenKind::DotDotEq => {
                    let is_inclusive = self.bump().kind == TokenKind::DotDotEq;
                    Some((self.expr(0)?, is_inclusive))
                }
                _ => None,
            };
            let mut conditions = Vec::new();
            while self.eat(&TokenKind::If) {
                conditions.push(self.expr(0)?);
            }
            clauses.push(Clause {
                name,
                second,
                list,
                end,
                conditions,
            });
        }
        Ok(clauses)
    }

    /// Parses `not` and its operand, which reaches to the next `and` or `or`.
    pub(super) fn negation(&mut self) -> Parse<Expr> {
        if self.nesting == MAX_NESTING {
            return Err(too_complex(self.peek().span));
        }
        self.nesting += 1;
        let start = self.bump().span;
        let operand = self.expr(COMPARISON)?;
        self.nesting -= 1;
        Ok(Expr {
            span: start.to(operand.span),
            kind: ExprKind::Unary {
                op: UnaryOp::Not,
                operand: Box::new(operand),
            },
        })
    }

    /// Pratt parser: parses operators that bind at least as tightly as `min`.
    pub(super) fn expr(&mut self, min: u8) -> Parse<Expr> {
        let mut lhs = if self.at(&TokenKind::Not) && min <= COMPARISON {
            self.negation()?
        } else {
            self.converted()?
        };
        let mut after_comparison = false;
        loop {
            let token = self.peek();
            if token.newline_before && self.parens == 0 {
                return Ok(lhs);
            }
            let is_not_in = token.kind == TokenKind::Not && *self.kind_after(1) == TokenKind::In;
            let is_in = self.is_high() && (is_not_in || token.kind == TokenKind::In);
            if self.at_increment() {
                return Ok(lhs);
            }
            let operator = self.binary_operator();
            let Some((op, power, length)) = operator.or(is_in.then_some(IS_IN)) else {
                return Ok(lhs);
            };
            if power < min {
                return Ok(lhs);
            }
            if power == COMPARISON && after_comparison && self.is_high() && !is_in {
                if let Some(chained) = self.chain(&mut lhs, op, length)? {
                    lhs = chained;
                    continue;
                }
            }
            if power == COMPARISON && after_comparison {
                return Err(self.not_a_chain());
            }
            after_comparison = power == COMPARISON;

            self.operators += 1;
            if self.operators > MAX_OPERATORS {
                return Err(too_complex(token.span));
            }
            let operator = token.span;
            self.pos += if is_not_in { 2 } else { length };
            let rhs = self.expr(power + 1)?;
            lhs = if is_in {
                is_in_list(lhs, rhs, operator, is_not_in)
            } else {
                binary(op, lhs, rhs)
            };
        }
    }

    pub(super) fn not_a_chain(&self) -> Diagnostic {
        Diagnostic::error(self.peek().span, "comparison operators cannot be chained").with_help(
            format!(
                "group them with parentheses or join them with {}",
                if self.is_high() { "`and`" } else { "`&&`" }
            ),
        )
    }

    /// Adds a comparison to the one before, as in `0 <= x < 10`.
    pub(super) fn chain(
        &mut self,
        before: &mut Expr,
        op: BinaryOp,
        length: usize,
    ) -> Parse<Option<Expr>> {
        let span = before.span;
        let (first, mut rest) = match &before.kind {
            ExprKind::Binary { op, lhs, rhs } => (lhs.clone(), vec![(*op, (**rhs).clone())]),
            ExprKind::Chain { first, rest } => (first.clone(), rest.clone()),
            // After `in`.
            _ => return Ok(None),
        };
        self.operators += 1;
        if self.operators > MAX_OPERATORS {
            return Err(too_complex(self.peek().span));
        }
        self.pos += length;
        rest.push((op, self.expr(COMPARISON + 1)?));
        Ok(Some(Expr {
            span: span.to(self.tokens[self.pos - 1].span),
            kind: ExprKind::Chain { first, rest },
        }))
    }

    /// Parses an operand with the `as` conversions after it, which bind tighter than
    /// binary operators.
    pub(super) fn converted(&mut self) -> Parse<Expr> {
        let mut expr = self.unary()?;
        while self.continues_with(&TokenKind::As) {
            let span = self.bump().span;
            if self.level != Level::Low {
                return Err(
                    Diagnostic::error(span, "`as` converts numbers only at the low level")
                        .with_help("call the type instead, as in `u8(x)`"),
                );
            }
            self.operators += 1;
            if self.operators > MAX_OPERATORS {
                return Err(too_complex(span));
            }
            let ty = self.type_ref()?;
            expr = Expr {
                span: expr.span.to(self.tokens[self.pos - 1].span),
                kind: ExprKind::Convert {
                    value: Box::new(expr),
                    ty,
                    is_parse: false,
                },
            };
        }
        Ok(expr)
    }

    /// Parses the rest of `text.parse::<i32>()`, from its `::`.
    pub(super) fn parse_call(&mut self, value: Expr) -> Parse<Expr> {
        self.bump();
        self.expect(&TokenKind::Colon)?;
        self.expect(&TokenKind::Lt)?;
        let ty = self.type_ref()?;
        self.expect(&TokenKind::Gt)?;
        self.expect(&TokenKind::LParen)?;
        let close = self.expect(&TokenKind::RParen)?;
        Ok(Expr {
            span: value.span.to(close.span),
            kind: ExprKind::Convert {
                value: Box::new(value),
                ty,
                is_parse: true,
            },
        })
    }

    pub(super) fn unary(&mut self) -> Parse<Expr> {
        // Every recursive path through the expression grammar passes here.
        if self.nesting == MAX_NESTING {
            return Err(too_complex(self.peek().span));
        }
        self.nesting += 1;
        let token = self.peek();
        let op = match token.kind {
            TokenKind::Minus => Some(UnaryOp::Neg),
            TokenKind::Bang => Some(UnaryOp::Not),
            TokenKind::Star => Some(UnaryOp::Deref),
            TokenKind::Amp => Some(UnaryOp::Address),
            TokenKind::Tilde => Some(UnaryOp::Flip),
            _ => None,
        };
        if matches!(op, Some(UnaryOp::Deref | UnaryOp::Address)) {
            self.low_only(token.span, "pointers exist")?;
        }
        let expr = match op {
            Some(op) => {
                self.bump();
                let operand = self.unary()?;
                Expr {
                    span: token.span.to(operand.span),
                    kind: ExprKind::Unary {
                        op,
                        operand: Box::new(operand),
                    },
                }
            }
            None => {
                let base = self.threaded()?;
                if self.at_power() {
                    self.pos += 2;
                    // `2 ** 3 ** 2` is `2 ** (3 ** 2)`, and `-2 ** 2` is `-(2 ** 2)`.
                    let exponent = self.unary()?;
                    binary(BinaryOp::Pow, base, exponent)
                } else {
                    base
                }
            }
        };
        self.nesting -= 1;
        Ok(expr)
    }

    /// Parses `async f(x)` and `await task`, which bind tighter than every operator but
    /// those of `postfix`.
    pub(super) fn threaded(&mut self) -> Parse<Expr> {
        let mut words = Vec::new();
        loop {
            let token = self.peek();
            let op = match token.kind {
                TokenKind::Async => UnaryOp::Async,
                TokenKind::Await => UnaryOp::Await,
                _ => break,
            };
            // Each adds a level to the tree, like an operator.
            self.operators += 1;
            if self.operators > MAX_OPERATORS {
                return Err(too_complex(token.span));
            }
            words.push((op, token.span));
            self.bump();
        }
        let mut expr = self.postfix()?;
        for (op, span) in words.into_iter().rev() {
            expr = Expr {
                span: span.to(expr.span),
                kind: ExprKind::Unary {
                    op,
                    operand: Box::new(expr),
                },
            };
        }
        Ok(expr)
    }

    /// Whether `**` comes next. At the low level, it follows pointers.
    pub(super) fn at_power(&self) -> bool {
        self.level != Level::Low
            && self.continues_with(&TokenKind::Star)
            && *self.kind_after(1) == TokenKind::Star
            && self.peek().span.end == self.tokens[self.pos + 1].span.start
    }

    pub(super) fn template(&mut self) -> Parse<Expr> {
        let start = self.peek().span;
        let mut parts = Vec::new();
        loop {
            let token = self.peek();
            let (text, is_end) = match &token.kind {
                TokenKind::StrStart(text) | TokenKind::StrMiddle(text) => (text, false),
                TokenKind::StrEnd(text) => (text, true),
                _ => return Err(self.unexpected("`}`")),
            };
            if !text.is_empty() {
                parts.push(TemplatePart::Text(text.clone()));
            }
            let span = start.to(token.span);
            self.bump();
            if is_end {
                return Ok(Expr {
                    kind: ExprKind::Template(parts),
                    span,
                });
            }
            parts.push(TemplatePart::Value(self.whole_expr()?));
        }
    }

    pub(super) fn primary(&mut self) -> Parse<Expr> {
        let token = self.peek();
        let kind = match &token.kind {
            TokenKind::Int(value) => ExprKind::Int(*value),
            TokenKind::Float(value, exact) => ExprKind::Float(*value, *exact),
            TokenKind::Str(value) => ExprKind::Str(value.clone()),
            TokenKind::Char(value) => ExprKind::Char(*value),
            TokenKind::Bytes(value) => {
                self.low_only(token.span, "text as bytes exists")?;
                ExprKind::Bytes(value.clone())
            }
            TokenKind::True => ExprKind::Bool(true),
            TokenKind::False => ExprKind::Bool(false),
            TokenKind::Null => ExprKind::Null,
            TokenKind::StrStart(_) => return self.template(),
            TokenKind::Ident(_) => return self.name_or_call(),
            TokenKind::LParen => {
                self.bump();
                self.parens += 1;
                let inner = self.whole_expr()?;
                if self.at(&TokenKind::Comma) {
                    let values = self.list_after(vec![inner], Self::whole_expr)?;
                    self.parens -= 1;
                    let span = token.span.to(self.tokens[self.pos - 1].span);
                    return tuple(values).map(|value| Expr { span, ..value });
                }
                let close = self.expect(&TokenKind::RParen)?;
                self.parens -= 1;
                return Ok(Expr {
                    span: token.span.to(close.span),
                    kind: inner.kind,
                });
            }
            TokenKind::Fn => return self.closure(),
            TokenKind::Match => return self.match_value(),
            TokenKind::LBracket => return self.list(),
            TokenKind::LBrace => return self.map(),
            _ => return Err(self.expected_expression()),
        };
        self.bump();
        Ok(Expr {
            kind,
            span: token.span,
        })
    }

    /// Parses `fn(x): x + 1`, `fn(x): self.x = x`, or `fn(x) { return x + 1 }` where blocks have braces.
    fn closure(&mut self) -> Parse<Expr> {
        let start = self.bump().span;
        self.expect(&TokenKind::LParen)?;
        let params = self.list_after(Vec::new(), Self::closure_param)?;
        let first = self.pos;
        let parens = self.parens;
        let body = if self.is_high() {
            self.expect(&TokenKind::Colon)?;
            let starts_block = self.at(&TokenKind::Indent) || self.at(&TokenKind::Return);
            if starts_block || self.peek().newline_before && parens == 0 {
                let message = "a function without a name has only an expression";
                return Err(Diagnostic::error(start, message)
                    .with_help("give it a name to write more, and pass that name"));
            }
            let starts_with_name = matches!(self.peek().kind, TokenKind::Ident(_));
            let value = self.whole_expr()?;
            if let Some((op, length)) = self.assignment() {
                let target = assigned(value, starts_with_name)?;
                self.pos += length;
                let value = self.whole_expr()?;
                Block {
                    close: value.span,
                    statements: vec![Stmt::Assign { target, op, value }],
                }
            } else {
                Block {
                    close: value.span,
                    statements: vec![Stmt::Return {
                        span: value.span,
                        value: Some(value),
                    }],
                }
            }
        } else {
            // Line breaks end statements again.
            self.parens = 0;
            let operators = std::mem::take(&mut self.operators);
            let nesting = self.nesting;
            let body = self.block();
            self.operators = operators;
            self.nesting = nesting;
            self.parens = parens;
            body?
        };
        let mut names: Vec<Name> = Vec::new();
        for at in first..self.pos {
            // After a dot it is a field or method.
            if let (TokenKind::Ident(name), false) = (
                &self.tokens[at].kind,
                self.tokens[at - 1].kind == TokenKind::Dot,
            ) {
                let is_param = params.iter().any(|param| param.name.text == *name);
                if !is_param && !names.iter().any(|known| known.text == *name) {
                    names.push(Name {
                        text: name.clone(),
                        span: self.tokens[at].span,
                    });
                }
            }
        }
        let span = start.to(self.tokens[self.pos - 1].span);
        self.closures.push(Closure {
            names,
            function: Function {
                is_public: false,
                access: Access::File,
                is_abstract: false,
                is_const: false,
                is_unsafe: false,
                owner: None,
                name: Name {
                    text: String::new(),
                    span: start,
                },
                types: Vec::new(),
                bounds: Vec::new(),
                params,
                result: None,
                throws: false,
                body,
                is_native: false,
                linkage: Linkage::Isimud,
                section: None,
                is_script: false,
            },
        });
        Ok(Expr {
            kind: ExprKind::Function(self.closures.len() - 1),
            span,
        })
    }

    /// Its type can be left out at any level, as the place of the function tells it.
    fn closure_param(&mut self) -> Parse<Param> {
        let name = self.name("a parameter name")?;
        let ty = if self.eat(&TokenKind::Colon) {
            Some(self.type_ref()?)
        } else {
            None
        };
        Ok(Param {
            name,
            ty,
            default: None,
        })
    }

    pub(super) fn expected_expression(&self) -> Diagnostic {
        let diagnostic = self.unexpected("an expression");
        let token = self.peek();
        if self.is_high() && token.kind == TokenKind::Indent {
            diagnostic.with_help("to continue on the next line, put the expression in parentheses")
        } else if token.newline_before && self.parens == 0 && binary_op(&token.kind).is_some() {
            diagnostic.with_help(
                "to continue an expression, put the operator at the end of the previous line",
            )
        } else {
            diagnostic
        }
    }

    /// Whether `kind` comes next and belongs to the expression so far, which a
    /// line break ends unless it is in parentheses.
    pub(super) fn continues_with(&self, kind: &TokenKind) -> bool {
        self.at(kind) && (self.parens > 0 || !self.peek().newline_before)
    }

    pub(super) fn name_or_call(&mut self) -> Parse<Expr> {
        let name = self.name("a name")?;
        if self.continues_with(&TokenKind::LParen) || self.at_type_arguments() {
            return self.call(Vec::new(), name);
        }
        Ok(Expr {
            span: name.span,
            kind: ExprKind::Name(name.text),
        })
    }

    /// Parses a primary expression and the fields or call after it.
    pub(super) fn postfix(&mut self) -> Parse<Expr> {
        let mut expr = self.primary()?;
        while self.continues_with(&TokenKind::Dot) || self.continues_with(&TokenKind::LBracket) {
            // Each field adds a level to the tree, like an operator.
            self.operators += 1;
            if self.operators > MAX_OPERATORS {
                return Err(too_complex(self.peek().span));
            }
            let is_index = self.bump().kind == TokenKind::LBracket;
            if is_index {
                expr = self.index(expr)?;
                if self.continues_with(&TokenKind::LParen) {
                    expr = self.typed_call(expr)?;
                }
                continue;
            }
            let name = self.member()?;
            if !self.is_high() && name.text == "parse" && self.at(&TokenKind::Colon) {
                expr = self.parse_call(expr)?;
                continue;
            }
            if self.continues_with(&TokenKind::LParen) || self.at_type_arguments() {
                if let Some(path) = short_path(&expr) {
                    expr = self.call(path, name)?;
                    continue;
                }
                let types = self.type_arguments()?;
                expr = self.method_call(expr, name, types)?;
            } else {
                expr = Expr {
                    span: expr.span.to(name.span),
                    kind: ExprKind::Field {
                        base: Box::new(expr),
                        name,
                    },
                };
            }
        }
        Ok(expr)
    }

    /// Parses an index or slice, after its `[`.
    pub(super) fn index(&mut self, base: Expr) -> Parse<Expr> {
        self.parens += 1;
        if let Some(types) = self.types_in_brackets() {
            let close = self.expect(&TokenKind::RBracket)?.span;
            self.parens -= 1;
            let index = Expr {
                span: types[0].name.span,
                kind: ExprKind::Types(types),
            };
            return Ok(Expr {
                span: base.span.to(close),
                kind: ExprKind::Index {
                    base: Box::new(base),
                    index: Box::new(index),
                },
            });
        }
        let start = if self.at_slice() {
            None
        } else {
            Some(Box::new(self.whole_expr()?))
        };
        let base = Box::new(base);
        let start_span = base.span;
        let kind = if self.at_slice() {
            self.bump();
            let is_end = |parser: &Self| {
                parser.at(&TokenKind::RBracket) || parser.is_high() && parser.at(&TokenKind::Colon)
            };
            let end = if is_end(self) {
                None
            } else {
                Some(Box::new(self.whole_expr()?))
            };
            let step = if self.is_high() && self.eat(&TokenKind::Colon) && !is_end(self) {
                Some(Box::new(self.whole_expr()?))
            } else {
                None
            };
            ExprKind::Slice {
                base,
                start,
                end,
                step,
            }
        } else {
            let mut index = start.expect("only a slice may have no start");
            if self.at(&TokenKind::Comma) {
                // One of several parts, as in `matrix[0, 1]`.
                let first = index.span;
                let mut values = vec![*index];
                while self.eat(&TokenKind::Comma) && !self.at(&TokenKind::RBracket) {
                    values.push(self.whole_expr()?);
                }
                let span = first.to(self.tokens[self.pos - 1].span);
                fits_tuple(values.len(), span)?;
                index = Box::new(Expr {
                    kind: ExprKind::Tuple(values),
                    span,
                });
            }
            ExprKind::Index { base, index }
        };
        let close = self.expect(&TokenKind::RBracket)?;
        self.parens -= 1;
        Ok(Expr {
            span: start_span.to(close.span),
            kind,
        })
    }

    /// Parses the types before a `]` if they cannot be an index: several, or one such as
    /// `[]u8`. Otherwise, nothing is consumed. `(a, b)` can be the key of a map.
    pub(super) fn types_in_brackets(&mut self) -> Option<Vec<TypeRef>> {
        let (pos, nesting, errors) = (self.pos, self.nesting, self.diagnostics.len());
        let mut types = Vec::new();
        while let Ok(ty) = self.type_ref() {
            types.push(ty);
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        let is_index = types.len() == 1 && can_be_value(&types[0]);
        if !types.is_empty() && !is_index && self.at(&TokenKind::RBracket) {
            return Some(types);
        }
        self.pos = pos;
        self.nesting = nesting;
        self.diagnostics.truncate(errors);
        None
    }

    /// Whether the ends of a slice are separated here. High-level files may write
    /// `:` for it, as in Python.
    pub(super) fn at_slice(&self) -> bool {
        self.at(&TokenKind::DotDot) || self.is_high() && self.at(&TokenKind::Colon)
    }

    /// Whether the types given to a function come next, as in `alloc::<u8>(4)`.
    pub(super) fn at_type_arguments(&self) -> bool {
        let mut next = self.tokens[self.pos..].iter().map(|token| &token.kind);
        self.level == Level::Low
            && [TokenKind::Colon, TokenKind::Colon, TokenKind::Lt]
                .iter()
                .all(|kind| next.next() == Some(kind))
    }

    /// Parses the types and arguments of a call, from its `::` or `(`.
    pub(super) fn call(&mut self, path: Vec<Name>, callee: Name) -> Parse<Expr> {
        let types = self.type_arguments()?;
        self.call_with(path, callee, types)
    }

    /// Parses `::<int>`, if a call has it.
    fn type_arguments(&mut self) -> Parse<Vec<TypeRef>> {
        let mut types = Vec::new();
        if self.at_type_arguments() {
            self.pos += 3;
            types.push(self.type_ref()?);
            self.expect(&TokenKind::Gt)?;
            if !self.at(&TokenKind::LParen) {
                return Err(self.unexpected("`(`"));
            }
        }
        Ok(types)
    }

    /// Parses the arguments after something in brackets, if that can be types. Its own function
    /// keeps the stack small for expressions inside each other.
    #[inline(never)]
    fn typed_call(&mut self, expr: Expr) -> Parse<Expr> {
        if let Some((path, callee, types)) = callee_with_types(&expr) {
            return self.call_with(path, callee, types);
        }
        match method_with_types(&expr) {
            Some((base, name, types)) => self.method_call(base, name, types),
            None => Ok(expr),
        }
    }

    /// Parses the arguments of a method.
    #[inline(never)]
    fn method_call(&mut self, base: Expr, name: Name, types: Vec<TypeRef>) -> Parse<Expr> {
        let (args, end) = self.arguments()?;
        Ok(Expr {
            span: base.span.to(end),
            kind: ExprKind::Method {
                base: Box::new(base),
                name,
                types,
                args,
            },
        })
    }

    /// Parses the arguments of a call.
    pub(super) fn call_with(
        &mut self,
        path: Vec<Name>,
        callee: Name,
        types: Vec<TypeRef>,
    ) -> Parse<Expr> {
        let start = path.first().map_or(callee.span, |first| first.span);
        let (args, end) = self.arguments()?;
        Ok(Expr {
            span: start.to(end),
            kind: ExprKind::Call {
                path,
                callee,
                types,
                args,
            },
        })
    }

    /// Parses the elements of a list between brackets.
    pub(super) fn list(&mut self) -> Parse<Expr> {
        let open = self.bump().span;
        self.parens += 1;
        let mut elements = Vec::new();
        while !self.at(&TokenKind::RBracket) {
            elements.push(self.whole_expr()?);
            if elements.len() == 1 && self.at(&TokenKind::For) {
                let clauses = self.clauses()?;
                if !self.at(&TokenKind::RBracket) {
                    return Err(self.unexpected("`for`, `if` or `]`"));
                }
                let close = self.bump().span;
                self.parens -= 1;
                return Ok(Expr {
                    span: open.to(close),
                    kind: ExprKind::Comprehension {
                        key: None,
                        value: Box::new(elements.remove(0)),
                        clauses,
                    },
                });
            }
            if elements.len() == 1 && self.at(&TokenKind::Semicolon) {
                let semicolon = self.bump().span;
                let allowed = self.low_only(semicolon, "arrays exist");
                self.diagnostics.extend(allowed.err());
                let length = self.array_length()?;
                if !self.at(&TokenKind::RBracket) {
                    return Err(self.unexpected("`]`"));
                }
                let close = self.bump().span;
                self.parens -= 1;
                let value = Box::new(elements.remove(0));
                return Ok(Expr {
                    span: open.to(close),
                    kind: ExprKind::Repeat { value, length },
                });
            }
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        if !self.at(&TokenKind::RBracket) {
            return Err(self.unexpected("`,` or `]`"));
        }
        let close = self.bump().span;
        self.parens -= 1;
        Ok(Expr {
            span: open.to(close),
            kind: ExprKind::List(elements),
        })
    }

    pub(super) fn map(&mut self) -> Parse<Expr> {
        let open = self.bump().span;
        self.parens += 1;
        let (mut keys, mut values) = (Vec::new(), Vec::new());
        while !self.at(&TokenKind::RBrace) {
            keys.push(self.whole_expr()?);
            if !self.eat(&TokenKind::Colon) {
                return Err(self.unexpected("`:` and the value of this key"));
            }
            values.push(self.whole_expr()?);
            if values.len() == 1 && self.at(&TokenKind::For) {
                let clauses = self.clauses()?;
                if !self.at(&TokenKind::RBrace) {
                    return Err(self.unexpected("`for`, `if` or `}`"));
                }
                let close = self.bump().span;
                self.parens -= 1;
                return Ok(Expr {
                    span: open.to(close),
                    kind: ExprKind::Comprehension {
                        key: Some(Box::new(keys.remove(0))),
                        value: Box::new(values.remove(0)),
                        clauses,
                    },
                });
            }
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        if !self.at(&TokenKind::RBrace) {
            return Err(self.unexpected("`,` or `}`"));
        }
        let close = self.bump().span;
        self.parens -= 1;
        Ok(Expr {
            span: open.to(close),
            kind: ExprKind::Map { keys, values },
        })
    }

    /// Parses the arguments of a call. Also returns where they end.
    pub(super) fn arguments(&mut self) -> Parse<(Vec<Arg>, Span)> {
        self.expect(&TokenKind::LParen)?;
        self.parens += 1;
        let mut args = Vec::new();
        while !self.at(&TokenKind::RParen) {
            let kind = &self.peek().kind;
            let is_named = (matches!(kind, TokenKind::Ident(_)) || kind.word().is_some())
                && *self.kind_after(1) == TokenKind::Colon
                // Not `size_of::<u8>()`.
                && *self.kind_after(2) != TokenKind::Colon;
            let name = if is_named {
                let name = self.member()?;
                self.bump();
                Some(name)
            } else {
                None
            };
            let mut value = self.whole_expr()?;
            if self.at(&TokenKind::For) {
                // `sum(x * x for x in items)`
                let clauses = self.clauses()?;
                value = Expr {
                    span: value.span.to(self.tokens[self.pos - 1].span),
                    kind: ExprKind::Comprehension {
                        key: None,
                        value: Box::new(value),
                        clauses,
                    },
                };
            }
            args.push(Arg { name, value });
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        let close = self.expect_list_end()?;
        self.parens -= 1;
        Ok((args, close.span))
    }
}
