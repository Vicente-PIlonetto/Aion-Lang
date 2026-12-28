mod declarations;
mod expressions;
mod statements;
mod types;

use isimud_ast::{
    Access, Arg, BinaryOp, Block, Bound, Branch, Case, Clause, Closure, Constant, Enum, Expr,
    ExprKind, Field, Function, Handler, Holding, Import, ImportKind, Interface, Length, Level,
    Link, Linkage, MAX_ARRAY, MAX_TUPLE, Name, Param, Path, Pattern, Place, Program, Shape, Step,
    Stmt, Struct, TemplatePart, TypeRef, UnaryOp, Variant, VariantValue,
};
use isimud_diagnostics::{Diagnostic, Span};
use isimud_lexer::{Language, Token, TokenKind};

/// Limits that keep recursion over the tree, here and in later stages, well
/// within the stack.
const MAX_NESTING: usize = 256;
const MAX_OPERATORS: usize = 1000;
const MAX_BLOCKS: usize = 128;

const COMPARISON: u8 = 3;
/// The first parameter of a method.
const SELF: &str = "self";

/// Parses a whole file. `tokens` must end with `Eof`, as `isimud_lexer::lex`
/// guarantees. On failure, returns every error found.
///
/// The deepest nesting it accepts takes up to 3 MiB of stack in debug builds.
pub fn parse(tokens: &[Token], level: Level) -> Result<Program, Vec<Diagnostic>> {
    parse_file(tokens, level, false)
}

/// Like `parse`, for a file of the standard library. Its functions end with a `;`
/// in place of a body if the runtime defines them.
pub fn parse_library(tokens: &[Token], level: Level) -> Result<Program, Vec<Diagnostic>> {
    parse_file(tokens, level, true)
}

/// Parses a file that may have errors, and leaves out the statements and declarations
/// with one. For editors, whose files are often unfinished.
pub fn parse_partly(tokens: &[Token], level: Level) -> Program {
    parse_with_errors(tokens, level, false).0
}

fn parse_file(
    tokens: &[Token],
    level: Level,
    is_library: bool,
) -> Result<Program, Vec<Diagnostic>> {
    let (program, diagnostics) = parse_with_errors(tokens, level, is_library);
    if diagnostics.is_empty() {
        Ok(program)
    } else {
        Err(diagnostics)
    }
}

fn parse_with_errors(
    tokens: &[Token],
    level: Level,
    is_library: bool,
) -> (Program, Vec<Diagnostic>) {
    let mut parser = Parser {
        tokens,
        level,
        language: language_of(tokens),
        is_library,
        pos: 0,
        diagnostics: Vec::new(),
        nesting: 0,
        operators: 0,
        parens: 0,
        blocks: 0,
        unclosed_block: false,
        stopped: false,
        in_steps: false,
        owner: None,
        in_interface: false,
        in_class: false,
        allows_abstract: false,
        constants: Vec::new(),
        is_prototype: false,
        methods: Vec::new(),
        closures: Vec::new(),
    };
    let program = parser.program();
    (program, parser.diagnostics)
}

type Parse<T> = Result<T, Diagnostic>;

/// What `import language.portuguese` or the like at the start of a file chose.
fn language_of(tokens: &[Token]) -> Option<Language> {
    match tokens {
        [import, language, dot, name, ..]
            if import.kind == TokenKind::Import
                && language.kind == TokenKind::Ident("language".to_string())
                && dot.kind == TokenKind::Dot =>
        {
            match &name.kind {
                TokenKind::Ident(name) => Language::from_name(name),
                _ => None,
            }
        }
        _ => None,
    }
}

struct Parser<'a> {
    tokens: &'a [Token],
    level: Level,
    /// The language of the reserved words, besides English.
    language: Option<Language>,
    is_library: bool,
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
    /// Whether the file is written in another way, so that going on would only
    /// repeat that.
    stopped: bool,
    /// Whether commas come between statements, in the first and last part of a `for` as in C.
    in_steps: bool,
    /// The type of `self` in the method being parsed.
    owner: Option<TypeRef>,
    /// Whether that is an interface, whose methods have no body.
    /// Whether the function just parsed had no body, as the real one comes later.
    is_prototype: bool,
    in_interface: bool,
    /// Whether what is declared is in a class, which others can extend.
    in_class: bool,
    /// Whether that is an abstract one.
    allows_abstract: bool,
    /// The constants of the type being declared.
    constants: Vec<Constant>,
    /// The methods of the struct or enum being parsed.
    methods: Vec<Function>,
    /// The functions without a name so far.
    closures: Vec<Closure>,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> &'a Token {
        &self.tokens[self.pos]
    }

    /// What comes some tokens after the next one. After the end of the file is more of it.
    fn kind_after(&self, count: usize) -> &'a TokenKind {
        let token = self.tokens.get(self.pos + count);
        token.map_or(&TokenKind::Eof, |token| &token.kind)
    }

    fn at(&self, kind: &TokenKind) -> bool {
        self.peek().kind == *kind
    }

    fn is_high(&self) -> bool {
        self.level == Level::High
    }

    /// Whether the current token ends the innermost block.
    fn at_close(&self) -> bool {
        self.at(if self.is_high() {
            &TokenKind::Dedent
        } else {
            &TokenKind::RBrace
        })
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
            TokenKind::Const => {
                let help = if self.is_high() {
                    "in one, write `MAX = 10`"
                } else {
                    "in one, `let` gives a name to a value that never changes"
                };
                Diagnostic::error(
                    token.span,
                    "a constant goes outside functions, or in a type",
                )
                .with_help(help)
            }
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

    /// Parses the name after a dot or of an argument, where a reserved word means nothing else.
    fn member(&mut self) -> Parse<Name> {
        let token = self.peek();
        let Some(text) = token.kind.word() else {
            return self.name("a name");
        };
        self.bump();
        Ok(Name {
            text,
            span: token.span,
        })
    }

    // Files and declarations

    fn program(&mut self) -> Program {
        let mut program = Program::default();
        let mut script = Vec::new();
        let mut script_start = None;
        let mut first_variable = None;
        loop {
            while self.eat(&TokenKind::Semicolon) || self.eat(&TokenKind::Dedent) {}
            if self.at(&TokenKind::Eof) {
                break;
            }
            let start = self.pos;
            let is_statement = self.is_high()
                && !matches!(
                    self.peek().kind,
                    TokenKind::Namespace
                        | TokenKind::Import
                        | TokenKind::Struct
                        | TokenKind::Enum
                        | TokenKind::Interface
                        | TokenKind::Class
                        | TokenKind::Abstract
                        | TokenKind::Fn
                        | TokenKind::Const
                        | TokenKind::Public
                        | TokenKind::Private
                        | TokenKind::Extern
                );
            let parsed = if is_statement {
                script_start.get_or_insert(self.peek().span);
                self.statement(&mut script)
            } else if script_start.is_some()
                && matches!(self.peek().kind, TokenKind::Namespace | TokenKind::Import)
            {
                let keyword = self.peek().kind.describe();
                Err(Diagnostic::error(
                    self.peek().span,
                    format!("{keyword} must come before statements"),
                ))
            } else {
                let item = self.peek().span;
                let parsed = self.item(&mut program);
                if !program.variables.is_empty() {
                    first_variable.get_or_insert(item);
                }
                program.functions.append(&mut self.methods);
                program.constants.append(&mut self.constants);
                parsed
            };
            if let Err(diagnostic) = parsed {
                self.diagnostics.push(diagnostic);
                if self.is_high() {
                    self.recover_to_statement(start);
                } else {
                    self.recover_to_item(start);
                }
            }
        }
        if let Some(span) = script_start {
            self.add_script(&mut program, "main", script, span);
        } else if let (Level::Medium, Some(span)) = (self.level, first_variable) {
            let variables = std::mem::take(&mut program.variables);
            // No function can have this name.
            self.add_script(&mut program, "variables$", variables, span);
        }
        program.closures = std::mem::take(&mut self.closures);
        program.level = self.level;
        program
    }

    /// Makes a function of the statements outside functions.
    fn add_script(
        &mut self,
        program: &mut Program,
        name: &str,
        statements: Vec<Stmt>,
        start: Span,
    ) {
        let main = program
            .functions
            .iter()
            .find(|f| f.name.text == name && f.owner.is_none());
        if let Some(main) = main {
            self.diagnostics.push(
                Diagnostic::error(
                    main.name.span,
                    "statements outside functions already are the `main` of this file",
                )
                .with_help("give this function another name, or move them into it"),
            );
        }
        program.functions.push(Function {
            is_public: false,
            access: Access::File,
            is_abstract: false,
            is_const: false,
            is_unsafe: false,
            owner: None,
            types: Vec::new(),
            bounds: Vec::new(),
            name: Name {
                text: name.to_string(),
                span: start,
            },
            params: Vec::new(),
            result: None,
            body: Block {
                statements,
                close: self.peek().span,
            },
            is_native: false,
            linkage: Linkage::Isimud,
            section: None,
            is_script: true,
            throws: false,
        });
    }

    fn item(&mut self, program: &mut Program) -> Parse<()> {
        if self.at_constant() {
            let nothing = Name {
                text: String::new(),
                span: self.peek().span,
            };
            self.constant(&nothing)?;
            return Ok(());
        }
        let token = self.peek();
        // What is declared comes after `public` or `private`.
        let kind = match token.kind {
            TokenKind::Unsafe if !self.is_high() => TokenKind::Fn,
            // Constants are handled above.
            TokenKind::Const => TokenKind::Fn,
            TokenKind::Public | TokenKind::Private => match *self.kind_after(1) {
                TokenKind::Struct => TokenKind::Struct,
                TokenKind::Enum => TokenKind::Enum,
                TokenKind::Interface => TokenKind::Interface,
                TokenKind::Class | TokenKind::Abstract => TokenKind::Class,
                TokenKind::Extern => TokenKind::Extern,
                _ => TokenKind::Fn,
            },
            ref kind => kind.clone(),
        };
        match kind {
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
                    && program.enums.is_empty()
                    && program.interfaces.is_empty());
                if is_after_items {
                    return Err(Diagnostic::error(
                        span,
                        "imports must come before functions and types",
                    ));
                }
                if let [first, language] = import.path.segments.as_slice() {
                    // The lexer already did what it asks for.
                    if first.text == "language" && Language::from_name(&language.text).is_some() {
                        let is_plain = matches!(&import.kind,
                            ImportKind::Module { name } if name.span == language.span);
                        if !is_plain {
                            return Err(Diagnostic::error(
                                span,
                                "this import only chooses the reserved words, so it has no names",
                            ));
                        }
                        return Ok(());
                    }
                }
                program.imports.push(import);
            }
            TokenKind::Struct | TokenKind::Class | TokenKind::Abstract => {
                let declaration = self.structure()?;
                program.structs.push(declaration);
            }
            TokenKind::Enum => {
                let declaration = self.enumeration()?;
                program.enums.push(declaration);
            }
            TokenKind::Interface => {
                let declaration = self.interface()?;
                program.interfaces.push(declaration);
            }
            TokenKind::Fn => {
                let function = self.function()?;
                if std::mem::take(&mut self.is_prototype) {
                    self.end_of_line()?;
                    program.prototypes.push(function);
                } else {
                    program.functions.push(function);
                }
            }
            TokenKind::Extern => self.external(program)?,
            TokenKind::Let | TokenKind::Var => {
                let variable = self.declaration(token.kind == TokenKind::Var)?;
                self.end_of_line()?;
                if let Stmt::Declare { name, .. } = variable {
                    let message = format!("`{}` needs a first value", name.text);
                    return Err(Diagnostic::error(name.span, message)
                        .with_help("any function could use it before it gets one"));
                }
                if self.level == Level::Low && matches!(variable, Stmt::Unpack { .. }) {
                    let message = "variables outside functions get their values one by one in \
                                   low-level files";
                    return Err(Diagnostic::error(token.span, message)
                        .with_help("write a `let` or `var` for each"));
                }
                program.variables.push(variable);
            }
            _ if self.at_level() => return Err(misplaced_level(token.span)),
            _ => return Err(self.unexpected("a function or type")),
        }
        Ok(())
    }

    /// Whether a line such as `levelDefine: medium` comes next.
    fn at_level(&self) -> bool {
        matches!(&self.peek().kind, TokenKind::Ident(name) if TokenKind::is_level_keyword(name))
            && *self.kind_after(1) == TokenKind::Colon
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
            && *self.kind_after(1) != TokenKind::LBrace
        {
            self.bump();
            let segment = self.name("a name")?;
            span = span.to(segment.span);
            segments.push(segment);
        }
        Ok(Path { segments, span })
    }

    // Statements

    /// Parses a name, or `(a, b)` for the values of a tuple.
    fn target(&mut self) -> Parse<Target> {
        if !self.at(&TokenKind::LParen) {
            return Ok(Target::Name(self.name("a variable name")?));
        }
        let start = self.bump().span;
        if self.nesting == MAX_NESTING {
            return Err(too_complex(start));
        }
        self.nesting += 1;
        let parts = self.list_after(Vec::new(), Self::target)?;
        self.nesting -= 1;
        let span = start.to(self.tokens[self.pos - 1].span);
        fits_tuple(parts.len(), span)?;
        Ok(Target::Tuple(parts, span))
    }

    /// The variable for a pattern. For a tuple it is one that the program cannot name, and
    /// `unpacks` gets the statements that take it apart.
    fn named(&self, pattern: Target, unpacks: &mut Vec<Stmt>) -> Name {
        let (parts, span) = match pattern {
            Target::Name(name) => return name,
            Target::Tuple(parts, span) => (parts, span),
        };
        let hidden = |span: Span| Name {
            text: format!(" {}", span.start),
            span,
        };
        let mut inner = Vec::new();
        let names = parts.into_iter().map(|part| self.named(part, &mut inner));
        let names: Vec<_> = names.collect();
        let parts = names.into_iter().enumerate().map(|(index, name)| {
            let value = part(index, name.span);
            if self.is_high() {
                let target = Place {
                    variable: name,
                    steps: Vec::new(),
                };
                return Stmt::Assign {
                    target,
                    op: None,
                    value,
                };
            }
            Stmt::Let {
                name,
                mutable: false,
                ty: None,
                value,
            }
        });
        let name = hidden(span);
        unpacks.push(Stmt::Unpack {
            parts: parts.collect(),
            value: Expr {
                kind: ExprKind::Name(name.text.clone()),
                span,
            },
            is_loop: true,
        });
        unpacks.append(&mut inner);
        name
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
        if self.stopped {
            self.pos = self.tokens.len() - 1;
            return;
        }
        self.pos = start;
        let (open, close) = if self.is_high() {
            (TokenKind::Indent, TokenKind::Dedent)
        } else {
            (TokenKind::LBrace, TokenKind::RBrace)
        };
        loop {
            let token = self.peek();
            let past_error = self.pos > start && self.pos >= error;
            // These belong to the broken statement even on a line of their own.
            let continues = matches!(
                token.kind,
                TokenKind::Else
                    | TokenKind::Elif
                    | TokenKind::Except
                    | TokenKind::Catch
                    | TokenKind::Indent
            );
            let may_start = token.newline_before && !continues;
            if matches!(token.kind, TokenKind::Indent | TokenKind::Dedent) {
                // Indentation has a meaning only outside parentheses.
                parens = 0;
            }
            if past_error && braces == 0 && parens == 0 && may_start {
                return;
            }
            match &token.kind {
                TokenKind::Eof => return,
                kind if *kind == close && braces == 0 => return,
                TokenKind::Semicolon if past_error && braces == 0 => return,
                kind if *kind == open => braces += 1,
                kind if *kind == close => braces -= 1,
                // At the other levels these are the braces above.
                TokenKind::LParen | TokenKind::LBracket | TokenKind::LBrace => parens += 1,
                TokenKind::RParen | TokenKind::RBracket | TokenKind::RBrace => {
                    parens = parens.saturating_sub(1);
                }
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
                TokenKind::Fn
                | TokenKind::Struct
                | TokenKind::Enum
                | TokenKind::Interface
                | TokenKind::Class
                | TokenKind::Abstract
                | TokenKind::Public
                | TokenKind::Private
                | TokenKind::Extern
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
}

/// What a `for` gives the values of each round to.
enum Target {
    Name(Name),
    Tuple(Vec<Target>, Span),
}

/// The value of a part of an `Unpack`.
fn part(index: usize, span: Span) -> Expr {
    Expr {
        kind: ExprKind::Part(index),
        span,
    }
}

/// Whether so many values can be a tuple.
fn fits_tuple(count: usize, span: Span) -> Parse<()> {
    if (2..=MAX_TUPLE).contains(&count) {
        return Ok(());
    }
    let message = format!("a tuple has from 2 to {MAX_TUPLE} values");
    Err(Diagnostic::error(span, message))
}

fn tuple(values: Vec<Expr>) -> Parse<Expr> {
    let span = values[0].span.to(values[values.len() - 1].span);
    fits_tuple(values.len(), span)?;
    Ok(Expr {
        kind: ExprKind::Tuple(values),
        span,
    })
}

/// A value that is surely no tuple, which tells of a mistake early.
fn literal_of(expr: &Expr) -> Option<()> {
    matches!(
        expr.kind,
        ExprKind::Int(_)
            | ExprKind::Float(..)
            | ExprKind::Bool(_)
            | ExprKind::Str(_)
            | ExprKind::Char(_)
    )
    .then_some(())
}

/// The names in an expression such as `a` or `a.b`, if it is only one or two.
fn short_path(expr: &Expr) -> Option<Vec<Name>> {
    match &expr.kind {
        ExprKind::Name(text) => Some(vec![Name {
            text: text.clone(),
            span: expr.span,
        }]),
        ExprKind::Field { base, name } if matches!(base.kind, ExprKind::Name(_)) => {
            let mut path = short_path(base)?;
            path.push(name.clone());
            Some(path)
        }
        _ => None,
    }
}

/// Whether what was read as a type can also be an expression.
fn can_be_value(ty: &TypeRef) -> bool {
    !ty.is_optional
        && matches!(ty.shape, Shape::Named | Shape::Tuple)
        && ty.args.iter().all(can_be_value)
}

/// What a call such as `first[int](items)` is of, from what is before its `(`: the names
/// before the function, the function, and the types given to it.
fn callee_with_types(expr: &Expr) -> Option<(Vec<Name>, Name, Vec<TypeRef>)> {
    let ExprKind::Index { base, .. } = &expr.kind else {
        return None;
    };
    let types = TypeRef::from_expr(expr)?.args;
    let mut path = short_path(base)?;
    let callee = path.pop()?;
    Some((path, callee, types))
}

/// The parts of `rows().first[User]` when a call follows, for a value that is not only a name.
fn method_with_types(expr: &Expr) -> Option<(Expr, Name, Vec<TypeRef>)> {
    let ExprKind::Index { base, index } = &expr.kind else {
        return None;
    };
    let ExprKind::Field { base: value, name } = &base.kind else {
        return None;
    };
    // As the type `first[User]` alone.
    let named = Expr {
        kind: ExprKind::Index {
            base: Box::new(Expr {
                kind: ExprKind::Name(name.text.clone()),
                span: name.span,
            }),
            index: index.clone(),
        },
        span: expr.span,
    };
    let types = TypeRef::from_expr(&named)?.args;
    Some(((**value).clone(), name.clone(), types))
}

/// The type of `self` in the methods of a struct or enum.
fn owner_type(name: &Name, types: &[Name]) -> TypeRef {
    TypeRef {
        args: types.iter().cloned().map(TypeRef::named).collect(),
        ..TypeRef::named(name.clone())
    }
}

/// The part of a variable that an expression stands for, if it does.
fn place(mut expr: Expr) -> Option<Place> {
    let mut steps = Vec::new();
    loop {
        match expr.kind {
            ExprKind::Field { base, name } => {
                steps.push(Step::Field(name));
                expr = *base;
            }
            ExprKind::Index { base, index } => {
                steps.push(Step::Index(*index));
                expr = *base;
            }
            ExprKind::Unary {
                op: UnaryOp::Deref,
                operand,
            } => {
                steps.push(Step::Deref(expr.span));
                expr = *operand;
            }
            ExprKind::Name(text) => {
                steps.reverse();
                return Some(Place {
                    variable: Name {
                        text,
                        span: expr.span,
                    },
                    steps,
                });
            }
            _ => return None,
        }
    }
}

/// What an assignment to an expression changes.
fn assigned(expr: Expr, starts_with_name: bool) -> Parse<Place> {
    let span = expr.span;
    // Parentheses are only of use around `*p`, as in `(*p).x`.
    let has_pointer = |target: &Place| {
        let mut steps = target.steps.iter();
        steps.any(|step| matches!(step, Step::Deref(_)))
    };
    let target = place(expr).filter(|target| starts_with_name || has_pointer(target));
    target.ok_or_else(|| {
        Diagnostic::error(span, "only a variable or a part of it can be assigned to")
    })
}

/// Recognizes `=` and compound assignments such as `+=`, whose binary operator
/// is returned inside. An assignment operator cannot start a line.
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
        TokenKind::SlashSlashEq => Some(BinaryOp::FloorDiv),
        TokenKind::PercentEq => Some(BinaryOp::Rem),
        TokenKind::AmpEq => Some(BinaryOp::BitAnd),
        TokenKind::PipeEq => Some(BinaryOp::BitOr),
        TokenKind::CaretEq => Some(BinaryOp::BitXor),
        _ => return None,
    })
}

/// Binary operators and how tightly they bind. All associate to the left,
/// except comparisons, which do not associate.
fn binary(op: BinaryOp, lhs: Expr, rhs: Expr) -> Expr {
    Expr {
        span: lhs.span.to(rhs.span),
        kind: ExprKind::Binary {
            op,
            lhs: Box::new(lhs),
            rhs: Box::new(rhs),
        },
    }
}

/// `value in list`, or `value not in list`.
fn is_in_list(value: Expr, list: Expr, operator: Span, is_not: bool) -> Expr {
    let found = contains(value, list, operator);
    if !is_not {
        return found;
    }
    Expr {
        span: found.span,
        kind: ExprKind::Unary {
            op: UnaryOp::Not,
            operand: Box::new(found),
        },
    }
}

fn binary_op(kind: &TokenKind) -> Option<(BinaryOp, u8)> {
    Some(match kind {
        TokenKind::OrOr | TokenKind::Or => (BinaryOp::Or, 1),
        TokenKind::AndAnd | TokenKind::And => (BinaryOp::And, 2),
        TokenKind::EqEq => (BinaryOp::Eq, COMPARISON),
        TokenKind::BangEq => (BinaryOp::Ne, COMPARISON),
        TokenKind::Lt => (BinaryOp::Lt, COMPARISON),
        TokenKind::LtEq => (BinaryOp::Le, COMPARISON),
        TokenKind::Gt => (BinaryOp::Gt, COMPARISON),
        TokenKind::GtEq => (BinaryOp::Ge, COMPARISON),
        // Unlike in C, comparisons bind less tight than these, as in Python and Rust.
        TokenKind::Pipe => (BinaryOp::BitOr, 4),
        TokenKind::Caret => (BinaryOp::BitXor, 5),
        TokenKind::Amp => (BinaryOp::BitAnd, 6),
        TokenKind::Plus => (BinaryOp::Add, 8),
        TokenKind::Minus => (BinaryOp::Sub, 8),
        TokenKind::Star => (BinaryOp::Mul, 9),
        TokenKind::Slash => (BinaryOp::Div, 9),
        TokenKind::SlashSlash => (BinaryOp::FloorDiv, 9),
        TokenKind::Percent => (BinaryOp::Rem, 9),
        _ => return None,
    })
}

/// `in`, which stands for a call. Only how tight it binds matters.
const IS_IN: (BinaryOp, u8, usize) = (BinaryOp::Eq, COMPARISON, 1);

/// `items.contains(item)`, for `item in items`.
fn contains(item: Expr, items: Expr, operator: Span) -> Expr {
    let span = item.span.to(items.span);
    let name = Name {
        text: "contains".to_string(),
        span: operator,
    };
    let args = vec![Arg {
        name: None,
        value: item,
    }];
    let kind = match short_path(&items) {
        Some(path) => ExprKind::Call {
            path,
            callee: name,
            types: Vec::new(),
            args,
        },
        None => ExprKind::Method {
            base: Box::new(items),
            name,
            types: Vec::new(),
            args,
        },
    };
    Expr { span, kind }
}

fn misplaced_level(span: Span) -> Diagnostic {
    Diagnostic::error(span, "the level must be the first line of the file")
}

fn unsupported(span: Span, what: &str) -> Diagnostic {
    Diagnostic::error(span, format!("{what} not supported yet"))
}

fn too_complex(span: Span) -> Diagnostic {
    Diagnostic::error(span, "expression is too complex")
        .with_help("split it into smaller expressions")
}
