//! What a file declares: functions, types, constants and what is foreign.

use super::*;

impl<'a> Parser<'a> {
    /// Parses `extern "C" fn` or a block `extern "C" { }` with the functions of other code.
    pub(super) fn external(&mut self, program: &mut Program) -> Parse<()> {
        let start = self.pos;
        let is_public = self.visibility()?;
        let span = self.bump().span;
        self.low_only(span, "`extern` exists")?;
        let abi = self.peek();
        match &abi.kind {
            TokenKind::Str(name) if name == "C" => self.bump(),
            TokenKind::Str(name) => {
                let message = format!("unknown kind of function `{name}`");
                return Err(Diagnostic::error(abi.span, message)
                    .with_help("other languages are reached through `extern \"C\"`"));
            }
            _ => return Err(self.unexpected("`\"C\"`")),
        };
        let mut section = None;
        if self.at_word("section") {
            self.bump();
            section = Some(self.link("the name of a section, as a string")?);
        }
        if section.is_some() || matches!(self.peek().kind, TokenKind::Fn | TokenKind::Unsafe) {
            let mut function = self.function_with(Linkage::C)?;
            function.section = section;
            function.is_public = is_public;
            program.functions.push(function);
            return Ok(());
        }
        if self.tokens[start].kind != TokenKind::Extern {
            let message = "each function of the block is public or private, not the block";
            return Err(Diagnostic::error(self.tokens[start].span, message)
                .with_help("write `public` before the functions inside it"));
        }
        if self.at_word("from") {
            self.bump();
            loop {
                let link = self.link("the name of a file or library, as a string")?;
                program.links.push(link);
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
        }
        self.expect(&TokenKind::LBrace)?;
        loop {
            while self.eat(&TokenKind::Semicolon) {}
            if self.eat(&TokenKind::RBrace) {
                return Ok(());
            }
            let linkage = Linkage::Foreign { is_variadic: false };
            let function = self.function_with(linkage)?;
            program.functions.push(function);
            self.end_of_line()?;
        }
    }

    /// Whether a name comes next that is a keyword only here.
    pub(super) fn at_word(&self, word: &str) -> bool {
        matches!(&self.peek().kind, TokenKind::Ident(name) if name == word)
    }

    pub(super) fn link(&mut self, expected: &str) -> Parse<Link> {
        let token = self.peek();
        let TokenKind::Str(name) = &token.kind else {
            return Err(self.unexpected(expected));
        };
        self.bump();
        Ok(Link {
            name: name.clone(),
            span: token.span,
        })
    }

    pub(super) fn array_length(&mut self) -> Parse<Length> {
        if matches!(self.peek().kind, TokenKind::Ident(_)) {
            let name = self.name("the length of the array")?;
            return Ok(Length::Constant(Box::new(name)));
        }
        let TokenKind::Int(length) = self.peek().kind else {
            return Err(self.unexpected("the length of the array, as a number"));
        };
        let span = self.bump().span;
        match u64::try_from(length) {
            Ok(length) if (1..=MAX_ARRAY).contains(&length) => Ok(Length::Number(length)),
            _ => {
                let message = format!("an array has from 1 to {MAX_ARRAY} elements");
                self.diagnostics.push(
                    Diagnostic::error(span, message)
                        .with_help("`memory.alloc` of `std.memory` gives more memory"),
                );
                Ok(Length::Number(1))
            }
        }
    }

    pub(super) fn structure(&mut self) -> Parse<Struct> {
        let is_public = self.visibility()?;
        let is_abstract = self.eat(&TokenKind::Abstract);
        if is_abstract && !self.at(&TokenKind::Class) {
            let message = "only a class, or a method of one, can be `abstract`";
            let span = self.tokens[self.pos - 1].span;
            return Err(Diagnostic::error(span, message));
        }
        let is_class = self.eat(&TokenKind::Class);
        if !is_class {
            self.expect(&TokenKind::Struct)?;
        }
        let name = self.name(if is_class {
            "a class name"
        } else {
            "a struct name"
        })?;
        let (types, bounds) = self.type_names()?;
        let interfaces = self.interfaces()?;
        let owner = owner_type(&name, &types);
        let has_only_pass = is_class
            && self.is_high()
            && self.at(&TokenKind::Colon)
            && *self.kind_after(1) == TokenKind::Pass;
        let fields = if has_only_pass {
            self.pos += 2;
            self.end_of_line()?;
            Vec::new()
        } else {
            self.in_class = is_class;
            self.allows_abstract = is_abstract;
            let fields = self.in_block(|parser, _| parser.fields(&owner, is_class));
            self.in_class = false;
            self.allows_abstract = false;
            fields?
        };
        Ok(Struct {
            is_public,
            is_class,
            is_abstract,
            name,
            types,
            bounds,
            interfaces,
            fields,
        })
    }

    /// Parses the names of the types that something takes, as in `[K, V: Named]`.
    pub(super) fn type_names(&mut self) -> Parse<(Vec<Name>, Vec<Bound>)> {
        let mut names = Vec::new();
        let mut bounds = Vec::new();
        if self.at(&TokenKind::LBracket) && !self.peek().newline_before {
            self.bump();
            loop {
                let name = self.name("a name for a type")?;
                if self.eat(&TokenKind::Colon) {
                    loop {
                        let name = name.clone();
                        let wanted = self.type_ref()?;
                        bounds.push(Bound { name, wanted });
                        if !self.eat(&TokenKind::Plus) {
                            break;
                        }
                    }
                }
                names.push(name);
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
            self.expect(&TokenKind::RBracket)?;
        }
        Ok((names, bounds))
    }

    /// Parses the interfaces in parentheses after the name of a type, if there are any.
    pub(super) fn interfaces(&mut self) -> Parse<Vec<TypeRef>> {
        if !self.eat(&TokenKind::LParen) {
            return Ok(Vec::new());
        }
        self.list_after(Vec::new(), Self::type_ref)
    }

    pub(super) fn interface(&mut self) -> Parse<Interface> {
        let is_public = self.visibility()?;
        self.expect(&TokenKind::Interface)?;
        let name = self.name("an interface name")?;
        let (types, bounds) = self.type_names()?;
        let owner = owner_type(&name, &types);
        self.in_interface = true;
        let methods = self.in_block(|parser, _| parser.interface_methods(&owner));
        self.in_interface = false;
        let mut methods = methods?;
        for method in &mut methods {
            method.is_public = is_public;
            method.access = if is_public {
                Access::Public
            } else {
                Access::File
            };
        }
        Ok(Interface {
            is_public,
            name,
            types,
            bounds,
            methods,
        })
    }

    pub(super) fn interface_methods(&mut self, owner: &TypeRef) -> Parse<Vec<Function>> {
        loop {
            while self.eat(&TokenKind::Semicolon) {}
            if self.at_close() {
                self.bump();
                return Ok(std::mem::take(&mut self.methods));
            }
            if matches!(self.peek().kind, TokenKind::Private | TokenKind::Protected) {
                let written = self.peek().kind.describe();
                let message = "the methods of an interface are for all that can use it";
                return Err(Diagnostic::error(self.peek().span, message)
                    .with_help(format!("remove {written}")));
            }
            if !self.method(owner)? {
                return Err(self.unexpected("a method, as in `fn name(self)`"));
            }
            if matches!(self.peek().kind, TokenKind::Colon | TokenKind::LBrace) {
                let message = "the methods of an interface have no body";
                return Err(Diagnostic::error(self.peek().span, message)
                    .with_help("each type that has the interface writes its own"));
            }
            self.end_of_line()?;
        }
    }

    /// Parses a method if there is one here.
    pub(super) fn method(&mut self, owner: &TypeRef) -> Parse<bool> {
        let is_method = match self.after_access() {
            TokenKind::Fn | TokenKind::Unsafe | TokenKind::Abstract => true,
            TokenKind::Const => !self.at_constant(),
            _ => false,
        };
        if !is_method {
            return Ok(false);
        }
        self.owner = Some(owner.clone());
        let method = self.function();
        self.owner = None;
        let method = method?;
        let misplaced = method.params.iter().skip(1);
        if let Some(param) = misplaced.clone().find(|param| param.name.text == SELF) {
            self.error_at(param.name.span, "`self` is the first parameter of a method");
        } else if self.in_interface && !method.takes_self() {
            let name = &method.name.text;
            self.diagnostics.push(
                Diagnostic::error(
                    method.name.span,
                    format!("method `{name}` does not take `self`"),
                )
                .with_help(format!(
                    "write `self` as its first parameter, or move it out of `{}`",
                    owner.name.text
                )),
            );
        } else {
            self.methods.push(method);
        }
        Ok(true)
    }

    pub(super) fn error_at(&mut self, span: Span, message: &str) {
        self.diagnostics.push(Diagnostic::error(span, message));
    }

    /// What comes after the `public`, `protected` or `private` of a member, if there is one.
    pub(super) fn after_access(&self) -> &TokenKind {
        let has_one = matches!(
            self.peek().kind,
            TokenKind::Public | TokenKind::Protected | TokenKind::Private
        );
        &self.tokens[self.pos + usize::from(has_one)].kind
    }

    /// Whether a constant comes next, and not a `const fn`.
    pub(super) fn at_constant(&self) -> bool {
        let after = usize::from(!self.at(&TokenKind::Const));
        *self.after_access() == TokenKind::Const
            && self.tokens[self.pos + after + 1].kind != TokenKind::Fn
    }

    /// Parses a constant if there is one here. `owner` is the type it is in.
    pub(super) fn constant(&mut self, owner: &Name) -> Parse<bool> {
        if !self.at_constant() {
            return Ok(false);
        }
        let access = self.access()?;
        self.bump();
        let name = self.name("the name of a constant")?;
        let ty = if self.eat(&TokenKind::Colon) {
            Some(self.type_ref()?)
        } else {
            None
        };
        if self.level == Level::Low && ty.is_none() {
            let text = &name.text;
            return Err(
                Diagnostic::error(name.span, format!("`{text}` needs its type"))
                    .with_help(format!("write it, as in `const {text}: i32 = 10`")),
            );
        }
        self.expect(&TokenKind::Assign)?;
        let value = self.whole_expr()?;
        self.constants.push(Constant {
            access,
            owner: owner.clone(),
            name,
            ty,
            value,
        });
        self.end_of_entry()?;
        Ok(true)
    }

    pub(super) fn fields(&mut self, owner: &TypeRef, is_class: bool) -> Parse<Vec<Field>> {
        let mut fields = Vec::new();
        loop {
            while self.eat(&TokenKind::Semicolon) {}
            if self.at_close() {
                self.bump();
                return Ok(fields);
            }
            // A class can have only what the one it extends has.
            if is_class && self.is_high() && self.eat(&TokenKind::Pass) {
                self.end_of_line()?;
                continue;
            }
            if self.method(owner)? || self.constant(&owner.name)? {
                continue;
            }
            let access = self.access()?;
            let name = self.name("a field name")?;
            self.expect(&TokenKind::Colon)?;
            let ty = self.type_ref()?;
            let default = self.default()?;
            fields.push(Field {
                access,
                name,
                ty,
                default,
            });
            self.end_of_entry()?;
        }
    }

    /// Checks that a field, variant or case of a `match` ends here.
    pub(super) fn end_of_entry(&mut self) -> Parse<()> {
        let next = self.peek();
        let ends = self.eat(&TokenKind::Comma)
            || next.newline_before
            || matches!(
                next.kind,
                TokenKind::Semicolon | TokenKind::RBrace | TokenKind::Eof
            );
        if ends {
            Ok(())
        } else {
            Err(self.unexpected("a line break or `,`"))
        }
    }

    pub(super) fn enumeration(&mut self) -> Parse<Enum> {
        let is_public = self.visibility()?;
        self.expect(&TokenKind::Enum)?;
        let name = self.name("an enum name")?;
        let (types, bounds) = self.type_names()?;
        let interfaces = self.interfaces()?;
        let owner = owner_type(&name, &types);
        let variants = self.in_block(|parser, _| parser.variants(&owner))?;
        Ok(Enum {
            is_public,
            name,
            types,
            bounds,
            interfaces,
            variants,
        })
    }

    pub(super) fn variants(&mut self, owner: &TypeRef) -> Parse<Vec<Variant>> {
        let mut variants = Vec::new();
        loop {
            while self.eat(&TokenKind::Semicolon) {}
            if self.at_close() {
                self.bump();
                return Ok(variants);
            }
            if self.method(owner)? || self.constant(&owner.name)? {
                continue;
            }
            let name = self.name("a variant name")?;
            let values = if self.eat(&TokenKind::LParen) {
                let first = self.variant_value()?;
                self.list_after(vec![first], Self::variant_value)?
            } else {
                Vec::new()
            };
            variants.push(Variant { name, values });
            self.end_of_entry()?;
        }
    }

    pub(super) fn param(&mut self) -> Parse<Param> {
        let name = self.name("a parameter name")?;
        if name.text == SELF {
            let Some(owner) = &self.owner else {
                let message = "only the methods of a struct or enum take `self`";
                return Err(Diagnostic::error(name.span, message));
            };
            let ty = Some(TypeRef {
                name: Name {
                    span: name.span,
                    ..owner.name.clone()
                },
                ..owner.clone()
            });
            if self.at(&TokenKind::Colon) {
                let message = "the type of `self` is always that of its struct or enum";
                return Err(Diagnostic::error(name.span, message).with_help("write only `self`"));
            }
            let default = None;
            return Ok(Param { name, ty, default });
        }
        let is_last = matches!(
            self.peek().kind,
            TokenKind::Comma | TokenKind::RParen | TokenKind::Assign
        );
        if is_last && self.level == Level::High {
            let default = self.default()?;
            return Ok(Param {
                name,
                ty: None,
                default,
            });
        }
        if let Err(diagnostic) = self.expect(&TokenKind::Colon) {
            return Err(if is_last {
                let example = if self.level == Level::Low {
                    "i32"
                } else {
                    "int"
                };
                diagnostic.with_help(format!(
                    "parameters need a type, as in `{}: {example}`; only high-level files can leave it out",
                    name.text
                ))
            } else {
                diagnostic
            });
        }
        let ty = Some(self.type_ref()?);
        let default = self.default()?;
        Ok(Param { name, ty, default })
    }

    pub(super) fn default(&mut self) -> Parse<Option<Expr>> {
        if self.eat(&TokenKind::Assign) {
            self.whole_expr().map(Some)
        } else {
            Ok(None)
        }
    }

    pub(super) fn variant_value(&mut self) -> Parse<VariantValue> {
        let name = self.name("a value name")?;
        self.expect(&TokenKind::Colon)?;
        let ty = self.type_ref()?;
        Ok(VariantValue { name, ty })
    }

    /// Parses entries separated by commas after those in `list`, up to the `)`.
    pub(super) fn list_after<T>(
        &mut self,
        mut list: Vec<T>,
        entry: impl Fn(&mut Self) -> Parse<T>,
    ) -> Parse<Vec<T>> {
        while !self.at(&TokenKind::RParen) {
            if !list.is_empty() {
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
                if self.at(&TokenKind::RParen) {
                    break;
                }
            }
            list.push(entry(self)?);
        }
        self.expect_list_end()?;
        Ok(list)
    }

    /// Parses `public` or `private`, if there is one. Without it, a declaration is private.
    pub(super) fn visibility(&mut self) -> Parse<bool> {
        Ok(self.access()? == Access::Public)
    }

    /// Parses `public`, `protected` or `private`, if there is one.
    pub(super) fn access(&mut self) -> Parse<Access> {
        let token = self.peek();
        let access = match token.kind {
            TokenKind::Public => Access::Public,
            TokenKind::Protected if self.in_class => Access::Protected,
            TokenKind::Protected => {
                let message = "only what is in a class can be `protected`";
                return Err(Diagnostic::error(token.span, message)
                    .with_help("it is for the classes that extend that one"));
            }
            TokenKind::Private => Access::Private,
            _ => return Ok(Access::File),
        };
        self.bump();
        let token = self.peek();
        if matches!(
            token.kind,
            TokenKind::Public | TokenKind::Protected | TokenKind::Private
        ) {
            let message = "a declaration is either `public` or `private`, written once";
            return Err(Diagnostic::error(token.span, message));
        }
        Ok(access)
    }

    /// Whether the type of a result comes next, before the name of a function.
    pub(super) fn at_result(&self) -> bool {
        let next = &self.tokens[(self.pos + 1).min(self.tokens.len() - 1)].kind;
        self.at(&TokenKind::Star)
            || self.holding_ahead().is_some()
            || self.at(&TokenKind::LBracket)
            || self.at(&TokenKind::LParen)
                && !self.is_high()
                && self.at_parens_before(&|kind| matches!(kind, TokenKind::Ident(_)))
            || self.at(&TokenKind::Fn)
            || matches!(self.peek().kind, TokenKind::Ident(_))
                && !self.at_name_with_types()
                && matches!(
                    next,
                    TokenKind::Ident(_)
                        | TokenKind::Dot
                        | TokenKind::LBracket
                        | TokenKind::Question
                )
    }

    /// Whether parentheses come next, with something in them, and then a token like this.
    pub(super) fn at_parens_before(&self, wanted: &dyn Fn(&TokenKind) -> bool) -> bool {
        let mut depth = 0;
        for (index, token) in self.tokens[self.pos..].iter().enumerate() {
            match token.kind {
                TokenKind::LParen => depth += 1,
                TokenKind::RParen => depth -= 1,
                TokenKind::Eof => return false,
                _ if index == 0 => return false,
                _ => {}
            }
            if depth == 0 {
                return index > 1 && wanted(&self.tokens[self.pos + index + 1].kind);
            }
        }
        false
    }

    /// Whether the name of a function and the types it takes come next, as in `first[T](`.
    /// Before a name instead of the parenthesis, `list[int]` is the type of the result.
    pub(super) fn at_name_with_types(&self) -> bool {
        let mut depth = 0;
        for token in &self.tokens[self.pos + 1..] {
            match token.kind {
                TokenKind::LBracket => depth += 1,
                TokenKind::RBracket => depth -= 1,
                TokenKind::Eof => return false,
                _ if depth == 0 => return token.kind == TokenKind::LParen,
                _ => {}
            }
        }
        false
    }

    pub(super) fn function(&mut self) -> Parse<Function> {
        self.function_with(Linkage::Isimud)
    }

    pub(super) fn function_with(&mut self, mut linkage: Linkage) -> Parse<Function> {
        let access = self.access()?;
        let is_abstract = self.at(&TokenKind::Abstract);
        if is_abstract {
            let span = self.bump().span;
            if !self.allows_abstract {
                let message = "only an `abstract class` can have `abstract` methods";
                return Err(Diagnostic::error(span, message));
            }
        }
        let is_const = self.eat(&TokenKind::Const);
        let is_unsafe = self.at(&TokenKind::Unsafe);
        if is_unsafe {
            let span = self.bump().span;
            self.low_only(span, "`unsafe` exists")?;
        }
        self.expect(&TokenKind::Fn)?;
        let start = self.peek().span;
        let mut result = if self.at_result() {
            Some(self.type_ref()?)
        } else {
            None
        };
        let name = self.name("a function name")?;
        if let (true, Some(ty)) = (self.is_high(), &result) {
            let message = "high-level files write the type of the result after the parameters";
            self.diagnostics.push(
                Diagnostic::error(start, message)
                    .with_help(format!("write `fn {}(...) -> {ty}`", name.text)),
            );
        }
        let mut types = Vec::new();
        if let Some(owner) = &self.owner {
            types.extend(owner.args.iter().map(|ty| ty.name.clone()));
        }
        let (own_types, bounds) = self.type_names()?;
        types.extend(own_types);
        if self.is_library && self.eat(&TokenKind::Lt) {
            types.push(self.name("the name of a type")?);
            self.expect(&TokenKind::Gt)?;
        }
        self.expect(&TokenKind::LParen)?;
        let is_foreign = matches!(linkage, Linkage::Foreign { .. });
        let mut params = Vec::new();
        while is_foreign && !self.at(&TokenKind::RParen) {
            if self.at(&TokenKind::DotDot) && *self.kind_after(1) == TokenKind::Dot {
                self.pos += 2;
                linkage = Linkage::Foreign { is_variadic: true };
                break;
            }
            params.push(self.param()?);
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        let params = if is_foreign {
            self.expect_list_end()?;
            params
        } else {
            self.list_after(params, Self::param)?
        };
        if self.at(&TokenKind::Arrow) {
            let arrow = self.bump().span;
            let ty = self.type_ref()?;
            if !self.is_high() {
                let message = "the type of the result goes before the name of the function";
                self.diagnostics.push(
                    Diagnostic::error(arrow, message)
                        .with_help(format!("write `fn {ty} {}(...)`", name.text)),
                );
            }
            result = Some(ty);
        }
        let throws = self.at(&TokenKind::Throws);
        if throws {
            let span = self.bump().span;
            if self.is_high() {
                let message = "high-level functions do not declare that they can fail";
                return Err(Diagnostic::error(span, message)
                    .with_help("remove `throws`; the compiler finds out by itself"));
            }
        }
        let is_native = self.is_library && self.at(&TokenKind::Semicolon);
        let is_alone = {
            let token = self.peek();
            token.newline_before || matches!(token.kind, TokenKind::Semicolon | TokenKind::Eof)
        };
        // A `{` on the next line still starts the body.
        self.is_prototype = is_alone
            && !(is_native || is_foreign || self.in_interface || self.is_high())
            && !self.at(&TokenKind::LBrace)
            && self.owner.is_none()
            && linkage == Linkage::Isimud;
        let has_body =
            !(is_native || is_foreign || self.in_interface || self.is_prototype || is_abstract);
        if is_abstract && matches!(self.peek().kind, TokenKind::Colon | TokenKind::LBrace) {
            let message = "an `abstract` method has no body";
            return Err(Diagnostic::error(self.peek().span, message)
                .with_help("each class that extends this one writes its own"));
        }
        if is_abstract {
            self.end_of_line()?;
        }
        if is_foreign && self.at(&TokenKind::LBrace) {
            let message = "this function is defined in another language";
            return Err(Diagnostic::error(self.peek().span, message).with_help(
                "to write one that C can call, put `extern \"C\"` before its `fn`, outside the block",
            ));
        }
        let body = if !has_body {
            Block {
                statements: Vec::new(),
                close: self.peek().span,
            }
        } else {
            self.block()?
        };
        Ok(Function {
            is_public: access == Access::Public,
            access,
            is_abstract,
            is_const,
            is_unsafe: is_unsafe || is_foreign,
            owner: self.owner.as_ref().map(|owner| owner.name.clone()),
            name,
            types,
            bounds,
            params,
            result,
            throws,
            body,
            is_native,
            linkage,
            section: None,
            is_script: false,
        })
    }

    /// Consumes the `)` after a comma-separated list.
    pub(super) fn expect_list_end(&mut self) -> Parse<&'a Token> {
        if self.at(&TokenKind::RParen) {
            Ok(self.bump())
        } else {
            Err(self.unexpected("`,` or `)`"))
        }
    }
}
