use aion_ast::{
    Arg, BinaryOp, Block, Branch, Case, Enum, Expr, ExprKind, Field, Function, Import, ImportKind,
    Name, Param, Path, Pattern, Place, Program, Stmt, Struct, TemplatePart, TypeRef, UnaryOp,
    Variant,
};
use aion_diagnostics::{Diagnostic, Span};
use aion_lexer::{Token, TokenKind};

/// Limits that keep recursion over the tree, here and in later stages, well
/// within the stack.
const MAX_NESTING: usize = 256;
const MAX_OPERATORS: usize = 1000;
const MAX_BLOCKS: usize = 128;

const COMPARISON: u8 = 3;

/// Parses a whole file. `tokens` must end with `Eof`, as `aion_lexer::lex`
/// guarantees. On failure, returns every error found.
///
/// The deepest nesting it accepts takes up to 3 MiB of stack in debug builds.
pub fn parse(tokens: &[Token]) -> Result<Program, Vec<Diagnostic>> {
    let mut parser = Parser {
        tokens,
        pos: 0,
        diagnostics: Vec::new(),
        nesting: 0,
        operators: 0,
        parens: 0,
        blocks: 0,
        unclosed_block: false,
    };
    let program = parser.program();
    if parser.diagnostics.is_empty() {
        Ok(program)
    } else {
        Err(parser.diagnostics)
    }
}

type Parse<T> = Result<T, Diagnostic>;

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
    diagnostics: Vec<Diagnostic>,
    /// Current expression recursion depth.
    nesting: usize,
    /// Binary operators seen in the current expression.
    operators: usize,
    /// Open parentheses in the current expression. Line breaks inside them do
    /// not end anything.
    parens: usize,
    /// Blocks around the current position.
    blocks: usize,
    /// Whether a block that is never closed was reported.
    unclosed_block: bool,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> &'a Token {
        &self.tokens[self.pos]
    }

    fn at(&self, kind: &TokenKind) -> bool {
        self.peek().kind == *kind
    }

    /// Consumes the current token. `Eof` is never passed.
    fn bump(&mut self) -> &'a Token {
        let token = self.peek();
        if token.kind != TokenKind::Eof {
            self.pos += 1;
        }
        token
    }

    fn eat(&mut self, kind: &TokenKind) -> bool {
        let found = self.at(kind);
        if found {
            self.bump();
        }
        found
    }

    fn unexpected(&self, expected: &str) -> Diagnostic {
        let token = self.peek();
        match token.kind {
            TokenKind::Reserved(word) => unsupported(token.span, &format!("`{word}` is")),
            _ => Diagnostic::error(
                token.span,
                format!("expected {expected}, found {}", token.kind.describe()),
            ),
        }
    }

    fn expect(&mut self, kind: &TokenKind) -> Parse<&'a Token> {
        if self.at(kind) {
            Ok(self.bump())
        } else {
            Err(self.unexpected(&kind.describe()))
        }
    }

    fn name(&mut self, expected: &str) -> Parse<Name> {
        let token = self.peek();
        let TokenKind::Ident(text) = &token.kind else {
            return Err(self.unexpected(expected));
        };
        self.bump();
        Ok(Name {
            text: text.clone(),
            span: token.span,
        })
    }

    // Files and declarations

    fn program(&mut self) -> Program {
        let mut program = Program {
            namespace: None,
            imports: Vec::new(),
            structs: Vec::new(),
            enums: Vec::new(),
            functions: Vec::new(),
        };
        loop {
            while self.eat(&TokenKind::Semicolon) {}
            if self.at(&TokenKind::Eof) {
                return program;
            }
            let start = self.pos;
            if let Err(diagnostic) = self.item(&mut program) {
                self.diagnostics.push(diagnostic);
                self.recover_to_item(start);
            }
        }
    }

    fn item(&mut self, program: &mut Program) -> Parse<()> {
        let token = self.peek();
        match token.kind {
            TokenKind::Namespace => {
                let is_first = *program == Program::default();
                self.bump();
                let path = self.path()?;
                self.end_of_line()?;
                if !is_first {
                    return Err(Diagnostic::error(
                        token.span.to(path.span),
                        "`namespace` must appear once, at the top of the file",
                    ));
                }
                program.namespace = Some(path);
            }
            TokenKind::Import => {
                self.bump();
                let import = self.import_after_keyword()?;
                self.end_of_line()?;
                let span = token.span.to(import.path.span);
                let is_after_items = !(program.functions.is_empty()
                    && program.structs.is_empty()
                    && program.enums.is_empty());
                if is_after_items {
                    return Err(Diagnostic::error(
                        span,
                        "imports must come before functions and types",
                    ));
                }
                program.imports.push(import);
            }
            TokenKind::Struct => {
                let declaration = self.structure()?;
                program.structs.push(declaration);
            }
            TokenKind::Public if self.tokens[self.pos + 1].kind == TokenKind::Struct => {
                let declaration = self.structure()?;
                program.structs.push(declaration);
            }
            TokenKind::Enum => {
                let declaration = self.enumeration()?;
                program.enums.push(declaration);
            }
            TokenKind::Public if self.tokens[self.pos + 1].kind == TokenKind::Enum => {
                let declaration = self.enumeration()?;
                program.enums.push(declaration);
            }
            TokenKind::Fn | TokenKind::Public => {
                let function = self.function()?;
                program.functions.push(function);
            }
            _ => return Err(self.unexpected("a function, struct or enum")),
        }
        Ok(())
    }

    fn import_after_keyword(&mut self) -> Parse<Import> {
        let path = self.path()?;
        let continues = !self.peek().newline_before;
        let kind = if continues && self.eat(&TokenKind::Dot) {
            // `path` stops only at a dot that `{` follows.
            self.expect(&TokenKind::LBrace)?;
            let mut names = Vec::new();
            loop {
                names.push(self.name("a function or type name")?);
                if !self.eat(&TokenKind::Comma) || self.at(&TokenKind::RBrace) {
                    break;
                }
            }
            if !self.eat(&TokenKind::RBrace) {
                return Err(self.unexpected("`,` or `}`"));
            }
            ImportKind::Items(names)
        } else if continues && self.eat(&TokenKind::As) {
            let name = self.name("a name")?;
            ImportKind::Module { name }
        } else {
            let name = path.segments[path.segments.len() - 1].clone();
            ImportKind::Module { name }
        };
        Ok(Import { path, kind })
    }

    fn path(&mut self) -> Parse<Path> {
        let first = self.name("a name")?;
        let mut span = first.span;
        let mut segments = vec![first];
        while self.at(&TokenKind::Dot)
            && !self.peek().newline_before
            && self.tokens[self.pos + 1].kind != TokenKind::LBrace
        {
            self.bump();
            let segment = self.name("a name")?;
            span = span.to(segment.span);
            segments.push(segment);
        }
        Ok(Path { segments, span })
    }

    fn type_ref(&mut self) -> Parse<TypeRef> {
        let name = self.name("a type")?;
        if self.at(&TokenKind::Dot) && !self.peek().newline_before {
            self.bump();
            return Ok(TypeRef {
                module: Some(name),
                name: self.name("a type")?,
            });
        }
        Ok(TypeRef { module: None, name })
    }

    fn structure(&mut self) -> Parse<Struct> {
        let is_public = self.eat(&TokenKind::Public);
        self.expect(&TokenKind::Struct)?;
        let name = self.name("a struct name")?;
        self.expect(&TokenKind::LBrace)?;
        let mut fields = Vec::new();
        loop {
            while self.eat(&TokenKind::Semicolon) {}
            if self.eat(&TokenKind::RBrace) {
                return Ok(Struct {
                    is_public,
                    name,
                    fields,
                });
            }
            let is_public = self.eat(&TokenKind::Public);
            let name = self.name("a field name")?;
            self.expect(&TokenKind::Colon)?;
            let ty = self.type_ref()?;
            fields.push(Field {
                is_public,
                name,
                ty,
            });
            self.end_of_entry()?;
        }
    }

    /// Checks that a field, variant or case of a `match` ends here.
    fn end_of_entry(&mut self) -> Parse<()> {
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

    fn enumeration(&mut self) -> Parse<Enum> {
        let is_public = self.eat(&TokenKind::Public);
        self.expect(&TokenKind::Enum)?;
        let name = self.name("an enum name")?;
        self.expect(&TokenKind::LBrace)?;
        let mut variants = Vec::new();
        loop {
            while self.eat(&TokenKind::Semicolon) {}
            if self.eat(&TokenKind::RBrace) {
                return Ok(Enum {
                    is_public,
                    name,
                    variants,
                });
            }
            let name = self.name("a variant name")?;
            let values = if self.eat(&TokenKind::LParen) {
                let first = self.param()?;
                self.params_after(vec![first])?
            } else {
                Vec::new()
            };
            variants.push(Variant { name, values });
            self.end_of_entry()?;
        }
    }

    fn param(&mut self) -> Parse<Param> {
        let name = self.name("a parameter name")?;
        self.expect(&TokenKind::Colon)?;
        let ty = self.type_ref()?;
        Ok(Param { name, ty })
    }

    /// Parses the parameters after `params`, up to the `)`.
    fn params_after(&mut self, mut params: Vec<Param>) -> Parse<Vec<Param>> {
        while !self.at(&TokenKind::RParen) {
            if !params.is_empty() {
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
                if self.at(&TokenKind::RParen) {
                    break;
                }
            }
            params.push(self.param()?);
        }
        self.expect_list_end()?;
        Ok(params)
    }

    fn function(&mut self) -> Parse<Function> {
        let is_public = self.eat(&TokenKind::Public);
        self.expect(&TokenKind::Fn)?;
        let name = self.name("a function name")?;
        self.expect(&TokenKind::LParen)?;
        let params = self.params_after(Vec::new())?;
        let result = if self.eat(&TokenKind::Arrow) {
            Some(self.type_ref()?)
        } else {
            None
        };
        let body = self.block()?;
        Ok(Function {
            is_public,
            name,
            params,
            result,
            body,
        })
    }

    /// Consumes the `)` after a comma-separated list.
    fn expect_list_end(&mut self) -> Parse<&'a Token> {
        if self.at(&TokenKind::RParen) {
            Ok(self.bump())
        } else {
            Err(self.unexpected("`,` or `)`"))
        }
    }

    // Statements

    fn block(&mut self) -> Parse<Block> {
        self.block_ending_at(None)
    }

    /// Parses a block. A statement cannot start with `follower`, a token that
    /// may come after the block, so finding it means the `}` is missing.
    fn block_ending_at(&mut self, follower: Option<&TokenKind>) -> Parse<Block> {
        self.in_braces(|parser, open| parser.block_after(open, follower))
    }

    /// Runs `parse` after a `{`, whose span it receives.
    fn in_braces<T>(&mut self, parse: impl FnOnce(&mut Self, Span) -> Parse<T>) -> Parse<T> {
        if self.at(&TokenKind::LBrace) && self.blocks == MAX_BLOCKS {
            return Err(
                Diagnostic::error(self.peek().span, "blocks are nested too deeply")
                    .with_help("move the inner blocks to a function"),
            );
        }
        let open = self.expect(&TokenKind::LBrace)?.span;
        self.blocks += 1;
        let parsed = parse(self, open);
        self.blocks -= 1;
        parsed
    }

    /// Handles a file that ends inside braces. Only the innermost ones are
    /// reported, as the rest is a consequence.
    fn unclosed(&mut self, open: Span) -> Parse<()> {
        if self.unclosed_block {
            return Ok(());
        }
        self.unclosed_block = true;
        Err(Diagnostic::error(open, "this block is never closed"))
    }

    /// Parses a block whose opening brace was just consumed.
    fn block_after(&mut self, open: Span, follower: Option<&TokenKind>) -> Parse<Block> {
        let mut statements = Vec::new();
        loop {
            while self.eat(&TokenKind::Semicolon) {}
            if self.at(&TokenKind::RBrace) {
                let close = self.bump().span;
                return Ok(Block { statements, close });
            }
            if follower.is_some_and(|follower| self.at(follower)) {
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
            match self.statement() {
                Ok(statement) => statements.push(statement),
                Err(diagnostic) => {
                    self.diagnostics.push(diagnostic);
                    self.recover_to_statement(start);
                }
            }
        }
    }

    fn statement(&mut self) -> Parse<Stmt> {
        let statement = self.unended_statement()?;
        self.end_of_line()?;
        Ok(statement)
    }

    /// Parses a statement without checking what follows it.
    fn unended_statement(&mut self) -> Parse<Stmt> {
        let token = self.peek();
        Ok(match token.kind {
            TokenKind::Let => self.declaration(false)?,
            TokenKind::Var => self.declaration(true)?,
            TokenKind::Return => {
                self.bump();
                let next = self.peek();
                let is_bare = next.newline_before
                    || matches!(
                        next.kind,
                        TokenKind::Semicolon | TokenKind::RBrace | TokenKind::Eof
                    );
                Stmt::Return {
                    span: token.span,
                    value: if is_bare {
                        None
                    } else {
                        Some(self.expression()?)
                    },
                }
            }
            TokenKind::If => self.if_statement()?,
            TokenKind::While => {
                self.bump();
                Stmt::While {
                    condition: self.expression()?,
                    body: self.block()?,
                }
            }
            TokenKind::Loop => {
                self.bump();
                Stmt::Loop {
                    body: self.block()?,
                }
            }
            TokenKind::For => self.for_statement()?,
            TokenKind::Break => Stmt::Break(self.bump().span),
            TokenKind::Continue => Stmt::Continue(self.bump().span),
            TokenKind::Match => self.match_statement()?,
            _ => self.assignment_or_expression()?,
        })
    }

    fn match_statement(&mut self) -> Parse<Stmt> {
        self.bump();
        let subject = self.expression()?;
        let (cases, otherwise) = self.in_braces(Self::cases)?;
        Ok(Stmt::Match {
            subject,
            cases,
            otherwise,
        })
    }

    /// Parses the cases of a `match`, whose opening brace was just consumed.
    fn cases(&mut self, open: Span) -> Parse<(Vec<Case>, Option<Block>)> {
        let mut cases = Vec::new();
        let mut otherwise = None;
        loop {
            while self.eat(&TokenKind::Semicolon) {}
            if self.eat(&TokenKind::RBrace) {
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
                otherwise = Some(self.case_body()?);
            } else {
                let mut patterns = vec![self.pattern()?];
                while self.eat(&TokenKind::Comma) {
                    patterns.push(self.pattern()?);
                }
                let body = self.case_body()?;
                cases.push(Case { patterns, body });
            }
            self.end_of_entry()?;
        }
    }

    /// Parses `=>` and the block or single statement after it.
    fn case_body(&mut self) -> Parse<Block> {
        self.expect(&TokenKind::FatArrow)?;
        if self.at(&TokenKind::LBrace) {
            return self.block();
        }
        let statements = vec![self.unended_statement()?];
        let close = self.tokens[self.pos - 1].span;
        Ok(Block { statements, close })
    }

    fn pattern(&mut self) -> Parse<Pattern> {
        if !matches!(self.peek().kind, TokenKind::Ident(_)) {
            return Ok(Pattern::Literal(self.expression()?));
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
    fn branch_body(&mut self) -> Parse<Block> {
        self.block_ending_at(Some(&TokenKind::Else))
    }

    fn if_statement(&mut self) -> Parse<Stmt> {
        let mut branches = Vec::new();
        let mut otherwise = None;
        while self.eat(&TokenKind::If) {
            branches.push(Branch {
                condition: self.expression()?,
                body: self.branch_body()?,
            });
            if !self.eat(&TokenKind::Else) {
                break;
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
    fn declaration(&mut self, mutable: bool) -> Parse<Stmt> {
        self.bump();
        let name = self.name("a variable name")?;
        let ty = if self.eat(&TokenKind::Colon) {
            Some(self.type_ref()?)
        } else {
            None
        };
        self.expect(&TokenKind::Assign)?;
        Ok(Stmt::Let {
            name,
            mutable,
            ty,
            value: self.expression()?,
        })
    }

    fn assignment_or_expression(&mut self) -> Parse<Stmt> {
        let starts_with_name = matches!(self.peek().kind, TokenKind::Ident(_));
        let expr = self.expression()?;
        let Some(op) = assignment_operator(self.peek()) else {
            return Ok(Stmt::Expr(expr));
        };
        let span = expr.span;
        let Some(target) = place(expr).filter(|_| starts_with_name) else {
            return Err(Diagnostic::error(
                span,
                "only a variable or its fields can be assigned to",
            ));
        };
        self.bump();
        Ok(Stmt::Assign {
            target,
            op,
            value: self.expression()?,
        })
    }

    /// Parses a `for` statement.
    fn for_statement(&mut self) -> Parse<Stmt> {
        self.bump();
        let name = self.name("a variable name")?;
        self.expect(&TokenKind::In)?;
        let start = self.expression()?;
        let inclusive = self.at(&TokenKind::DotDotEq);
        if !inclusive && !self.at(&TokenKind::DotDot) {
            return Err(self.unexpected("`..` or `..=`"));
        }
        self.bump();
        Ok(Stmt::For {
            name,
            start,
            end: self.expression()?,
            inclusive,
            body: self.block()?,
        })
    }

    /// Checks that a statement or declaration may end here.
    fn end_of_line(&mut self) -> Parse<()> {
        let token = self.peek();
        let ends = token.newline_before
            || matches!(token.kind, TokenKind::RBrace | TokenKind::Eof)
            || self.eat(&TokenKind::Semicolon);
        if ends {
            Ok(())
        } else {
            Err(self.unexpected("a line break or `;`"))
        }
    }

    // Error recovery. Both functions rescan from where the broken construct
    // began, so brackets opened before the error are matched correctly.

    /// Skips to the start of the next statement, or to the `}` or end of file
    /// that closes the block.
    fn recover_to_statement(&mut self, start: usize) {
        let error = self.pos;
        let (mut braces, mut parens) = (0usize, 0usize);
        self.pos = start;
        loop {
            let token = self.peek();
            let past_error = self.pos > start && self.pos >= error;
            // An `else` belongs to the broken statement even on its own line.
            let may_start = token.newline_before && token.kind != TokenKind::Else;
            if past_error && braces == 0 && parens == 0 && may_start {
                return;
            }
            match token.kind {
                TokenKind::Eof => return,
                TokenKind::RBrace if braces == 0 => return,
                TokenKind::Semicolon if past_error && braces == 0 => return,
                TokenKind::LBrace => braces += 1,
                TokenKind::RBrace => braces -= 1,
                TokenKind::LParen => parens += 1,
                TokenKind::RParen => parens = parens.saturating_sub(1),
                _ => {}
            }
            self.bump();
        }
    }

    /// Skips to the next `fn` outside any braces, or to the end of file.
    fn recover_to_item(&mut self, start: usize) {
        let error = self.pos;
        let mut braces = 0usize;
        self.pos = start;
        loop {
            match self.peek().kind {
                TokenKind::Eof => return,
                TokenKind::Fn | TokenKind::Struct | TokenKind::Enum | TokenKind::Public
                    if braces == 0 && self.pos > start && self.pos >= error =>
                {
                    return;
                }
                TokenKind::LBrace => braces += 1,
                TokenKind::RBrace => braces = braces.saturating_sub(1),
                _ => {}
            }
            self.bump();
        }
    }

    // Expressions

    /// Parses an expression that is not part of another one.
    fn expression(&mut self) -> Parse<Expr> {
        self.nesting = 0;
        self.operators = 0;
        self.parens = 0;
        self.expr(0)
    }

    /// Pratt parser: parses operators that bind at least as tightly as `min`.
    fn expr(&mut self, min: u8) -> Parse<Expr> {
        let mut lhs = self.unary()?;
        let mut after_comparison = false;
        loop {
            let token = self.peek();
            if token.newline_before && self.parens == 0 {
                return Ok(lhs);
            }
            let Some((op, power)) = binary_op(&token.kind) else {
                return Ok(lhs);
            };
            if power < min {
                return Ok(lhs);
            }
            if power == COMPARISON && after_comparison {
                return Err(Diagnostic::error(
                    token.span,
                    "comparison operators cannot be chained",
                )
                .with_help("group them with parentheses or join them with `&&`"));
            }
            after_comparison = power == COMPARISON;

            self.operators += 1;
            if self.operators > MAX_OPERATORS {
                return Err(too_complex(token.span));
            }
            self.bump();
            let rhs = self.expr(power + 1)?;
            lhs = Expr {
                span: lhs.span.to(rhs.span),
                kind: ExprKind::Binary {
                    op,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                },
            };
        }
    }

    fn unary(&mut self) -> Parse<Expr> {
        // Every recursive path through the expression grammar passes here.
        if self.nesting == MAX_NESTING {
            return Err(too_complex(self.peek().span));
        }
        self.nesting += 1;
        let token = self.peek();
        let op = match token.kind {
            TokenKind::Minus => Some(UnaryOp::Neg),
            TokenKind::Bang => Some(UnaryOp::Not),
            _ => None,
        };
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
            None => self.postfix()?,
        };
        self.nesting -= 1;
        Ok(expr)
    }

    fn template(&mut self) -> Parse<Expr> {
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
            parts.push(TemplatePart::Value(self.expr(0)?));
        }
    }

    fn primary(&mut self) -> Parse<Expr> {
        let token = self.peek();
        let kind = match &token.kind {
            TokenKind::Int(value) => ExprKind::Int(*value),
            TokenKind::Float(value) => ExprKind::Float(*value),
            TokenKind::Str(value) => ExprKind::Str(value.clone()),
            TokenKind::True => ExprKind::Bool(true),
            TokenKind::False => ExprKind::Bool(false),
            TokenKind::StrStart(_) => return self.template(),
            TokenKind::Ident(_) => return self.name_or_call(),
            TokenKind::LParen => {
                self.bump();
                self.parens += 1;
                let inner = self.expr(0)?;
                let close = self.expect(&TokenKind::RParen)?;
                self.parens -= 1;
                return Ok(Expr {
                    span: token.span.to(close.span),
                    kind: inner.kind,
                });
            }
            _ => return Err(self.expected_expression()),
        };
        self.bump();
        Ok(Expr {
            kind,
            span: token.span,
        })
    }

    fn expected_expression(&self) -> Diagnostic {
        let diagnostic = self.unexpected("an expression");
        let token = self.peek();
        if token.newline_before && self.parens == 0 && binary_op(&token.kind).is_some() {
            diagnostic.with_help(
                "to continue an expression, put the operator at the end of the previous line",
            )
        } else {
            diagnostic
        }
    }

    /// Whether `kind` comes next and belongs to the expression so far, which a
    /// line break ends unless it is in parentheses.
    fn continues_with(&self, kind: &TokenKind) -> bool {
        self.at(kind) && (self.parens > 0 || !self.peek().newline_before)
    }

    fn name_or_call(&mut self) -> Parse<Expr> {
        let name = self.name("a name")?;
        if self.continues_with(&TokenKind::LParen) {
            return self.call(Vec::new(), name);
        }
        Ok(Expr {
            span: name.span,
            kind: ExprKind::Name(name.text),
        })
    }

    /// Parses a primary expression and the fields or call after it.
    fn postfix(&mut self) -> Parse<Expr> {
        let mut expr = self.primary()?;
        while self.continues_with(&TokenKind::Dot) {
            // Each field adds a level to the tree, like an operator.
            self.operators += 1;
            if self.operators > MAX_OPERATORS {
                return Err(too_complex(self.peek().span));
            }
            self.bump();
            let name = self.name("a name")?;
            if self.continues_with(&TokenKind::LParen) {
                let path = place(expr).map(|place| {
                    let mut path = vec![place.variable];
                    path.extend(place.fields);
                    path
                });
                let Some(path) = path.filter(|path| path.len() <= 2) else {
                    return Err(unsupported(name.span, "methods are"));
                };
                expr = self.call(path, name)?;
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

    /// Parses the arguments of a call, from its `(`.
    fn call(&mut self, path: Vec<Name>, callee: Name) -> Parse<Expr> {
        let start = path.first().map_or(callee.span, |first| first.span);
        self.expect(&TokenKind::LParen)?;
        self.parens += 1;
        let mut args = Vec::new();
        while !self.at(&TokenKind::RParen) {
            let is_named = matches!(self.peek().kind, TokenKind::Ident(_))
                && self.tokens[self.pos + 1].kind == TokenKind::Colon;
            let name = if is_named {
                let name = self.name("a field name")?;
                self.bump();
                Some(name)
            } else {
                None
            };
            let value = self.expr(0)?;
            args.push(Arg { name, value });
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        let close = self.expect_list_end()?;
        self.parens -= 1;
        Ok(Expr {
            span: start.to(close.span),
            kind: ExprKind::Call { path, callee, args },
        })
    }
}

/// Recognizes `=` and compound assignments such as `+=`, whose binary operator
/// is returned inside. An assignment operator cannot start a line.
/// Reads an expression as something that can be assigned to.
fn place(expr: Expr) -> Option<Place> {
    let mut fields = Vec::new();
    let mut expr = expr;
    loop {
        match expr.kind {
            ExprKind::Field { base, name } => {
                fields.push(name);
                expr = *base;
            }
            ExprKind::Name(text) => {
                fields.reverse();
                return Some(Place {
                    variable: Name {
                        text,
                        span: expr.span,
                    },
                    fields,
                });
            }
            _ => return None,
        }
    }
}

fn assignment_operator(token: &Token) -> Option<Option<BinaryOp>> {
    if token.newline_before {
        return None;
    }
    Some(match token.kind {
        TokenKind::Assign => None,
        TokenKind::PlusEq => Some(BinaryOp::Add),
        TokenKind::MinusEq => Some(BinaryOp::Sub),
        TokenKind::StarEq => Some(BinaryOp::Mul),
        TokenKind::SlashEq => Some(BinaryOp::Div),
        TokenKind::PercentEq => Some(BinaryOp::Rem),
        _ => return None,
    })
}

/// Binary operators and how tightly they bind. All associate to the left,
/// except comparisons, which do not associate.
fn binary_op(kind: &TokenKind) -> Option<(BinaryOp, u8)> {
    Some(match kind {
        TokenKind::OrOr => (BinaryOp::Or, 1),
        TokenKind::AndAnd => (BinaryOp::And, 2),
        TokenKind::EqEq => (BinaryOp::Eq, COMPARISON),
        TokenKind::BangEq => (BinaryOp::Ne, COMPARISON),
        TokenKind::Lt => (BinaryOp::Lt, COMPARISON),
        TokenKind::LtEq => (BinaryOp::Le, COMPARISON),
        TokenKind::Gt => (BinaryOp::Gt, COMPARISON),
        TokenKind::GtEq => (BinaryOp::Ge, COMPARISON),
        TokenKind::Plus => (BinaryOp::Add, 4),
        TokenKind::Minus => (BinaryOp::Sub, 4),
        TokenKind::Star => (BinaryOp::Mul, 5),
        TokenKind::Slash => (BinaryOp::Div, 5),
        TokenKind::Percent => (BinaryOp::Rem, 5),
        _ => return None,
    })
}

fn unsupported(span: Span, what: &str) -> Diagnostic {
    Diagnostic::error(span, format!("{what} not supported yet"))
}

fn too_complex(span: Span) -> Diagnostic {
    Diagnostic::error(span, "expression is too complex")
        .with_help("split it into smaller expressions")
}
