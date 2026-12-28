//! The types that a program writes.

use super::*;

impl Parser<'_> {
    pub(super) fn type_ref(&mut self) -> Parse<TypeRef> {
        let holding = self.holding()?;
        let mut pointers = 0;
        while self.at(&TokenKind::Star) {
            let span = self.bump().span;
            self.low_only(span, "pointers exist")?;
            pointers += 1;
            if pointers > MAX_NESTING {
                return Err(too_complex(span));
            }
        }
        if pointers > 0 {
            if let Some((_, tokens)) = self.holding_ahead() {
                let span = self.peek().span;
                let last = self.tokens[self.pos + tokens - 1].span;
                let message = "a pointer cannot lead to an owner or a loan";
                return Err(Diagnostic::error(span.to(last), message)
                    .with_help("put it in a field of a struct, and lead to that"));
            }
        }
        let ty = self.type_after_pointers()?;
        Ok(TypeRef {
            holding,
            pointers,
            ..ty
        })
    }

    /// Whether `own`, `ref` or `ref var` comes next, and how many tokens it takes. They are names
    /// everywhere else.
    pub(super) fn holding_ahead(&self) -> Option<(Holding, usize)> {
        let TokenKind::Ident(word) = self.kind_after(0) else {
            return None;
        };
        let own = match self.language {
            Some(Language::Portuguese) => "dono",
            Some(Language::Spanish) => "propio",
            None => "own",
        };
        let found = match word.as_str() {
            "ref" if *self.kind_after(1) == TokenKind::Var => (Holding::RefVar, 2),
            "ref" => (Holding::Ref, 1),
            // The words in English work in every file.
            "own" => (Holding::Own, 1),
            _ if word == own => (Holding::Own, 1),
            _ => return None,
        };
        let is_view = *self.kind_after(found.1) == TokenKind::LBracket
            && *self.kind_after(found.1 + 1) == TokenKind::RBracket;
        (is_view || *self.kind_after(found.1) == TokenKind::Star).then_some(found)
    }

    fn holding(&mut self) -> Parse<Holding> {
        let Some((holding, tokens)) = self.holding_ahead() else {
            return Ok(Holding::Plain);
        };
        let first = self.peek().span;
        for _ in 0..tokens {
            self.bump();
        }
        self.low_only(first, "owners and loans exist")?;
        Ok(holding)
    }

    /// Rejects what only low-level files have.
    pub(super) fn low_only(&self, span: Span, what: &str) -> Parse<()> {
        if self.level == Level::Low {
            return Ok(());
        }
        Err(
            Diagnostic::error(span, format!("{what} only in low-level files"))
                .with_help("put this in a file that starts with `levelDefine: low`, and import it"),
        )
    }

    pub(super) fn type_after_pointers(&mut self) -> Parse<TypeRef> {
        if self.at(&TokenKind::LBracket) {
            return self.array_or_view();
        }
        if self.at(&TokenKind::Fn) {
            return self.function_type();
        }
        if self.at(&TokenKind::LParen) {
            return self.tuple_type();
        }
        let mut name = self.name("a type")?;
        let mut module = None;
        if self.at(&TokenKind::Dot) && !self.peek().newline_before {
            self.bump();
            module = Some(std::mem::replace(&mut name, self.name("a type")?));
        }
        let mut args = Vec::new();
        if self.at(&TokenKind::LBracket) && !self.peek().newline_before {
            let open = self.bump().span;
            if self.nesting == MAX_NESTING {
                return Err(too_complex(open));
            }
            self.nesting += 1;
            args.push(self.type_ref()?);
            while self.eat(&TokenKind::Comma) {
                args.push(self.type_ref()?);
            }
            self.nesting -= 1;
            self.expect(&TokenKind::RBracket)?;
        }
        Ok(TypeRef {
            module,
            args,
            is_optional: self.eat(&TokenKind::Question),
            ..TypeRef::named(name)
        })
    }

    /// Parses `(A, B)`.
    pub(super) fn tuple_type(&mut self) -> Parse<TypeRef> {
        let start = self.bump().span;
        if self.nesting == MAX_NESTING {
            return Err(too_complex(start));
        }
        self.nesting += 1;
        let args = self.list_after(Vec::new(), Self::type_ref)?;
        self.nesting -= 1;
        let span = start.to(self.tokens[self.pos - 1].span);
        fits_tuple(args.len(), span)?;
        Ok(TypeRef {
            args,
            shape: Shape::Tuple,
            ..TypeRef::named(Name {
                text: String::new(),
                span,
            })
        })
    }

    /// Parses `[T; 4]` or `[]T`.
    pub(super) fn array_or_view(&mut self) -> Parse<TypeRef> {
        let open = self.bump().span;
        // The rest is understood, so that its `;` does not seem to end a statement.
        let allowed = self.low_only(open, "arrays and views exist");
        self.diagnostics.extend(allowed.err());
        if self.nesting == MAX_NESTING {
            return Err(too_complex(open));
        }
        self.nesting += 1;
        let is_view = self.eat(&TokenKind::RBracket);
        let element = self.type_ref()?;
        self.nesting -= 1;
        let shape = if is_view {
            Shape::View
        } else {
            self.expect(&TokenKind::Semicolon)?;
            let length = self.array_length()?;
            self.expect(&TokenKind::RBracket)?;
            Shape::Array(length)
        };
        Ok(TypeRef {
            holding: Holding::Plain,
            pointers: 0,
            module: None,
            name: Name {
                text: String::new(),
                span: open,
            },
            args: Vec::new(),
            element: Some(Box::new(element)),
            shape,
            params: Vec::new(),
            is_optional: false,
        })
    }

    /// Parses `fn T(A, B)`.
    pub(super) fn function_type(&mut self) -> Parse<TypeRef> {
        let start = self.bump().span;
        if self.nesting == MAX_NESTING {
            return Err(too_complex(start));
        }
        self.nesting += 1;
        let result = if self.at(&TokenKind::LParen) {
            None
        } else {
            Some(Box::new(self.type_ref()?))
        };
        self.expect(&TokenKind::LParen)?;
        let params = self.list_after(Vec::new(), Self::type_ref)?;
        self.nesting -= 1;
        Ok(TypeRef {
            holding: Holding::Plain,
            pointers: 0,
            module: None,
            name: Name {
                text: String::new(),
                span: start,
            },
            args: Vec::new(),
            element: result,
            shape: Shape::Function,
            params,
            is_optional: false,
        })
    }
}
