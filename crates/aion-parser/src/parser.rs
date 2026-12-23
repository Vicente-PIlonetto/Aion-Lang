use aion_ast::{
    Access, Arg, BinaryOp, Block, Bound, Branch, Case, Clause, Constant, Enum, Expr, ExprKind,
    Field, Function, Handler, Import, ImportKind, Interface, Level, Link, Linkage, MAX_TUPLE, Name,
    Param, Path, Pattern, Place, Program, Shape, Step, Stmt, Struct, TemplatePart, TypeRef,
    UnaryOp, Variant, VariantValue,
};
use aion_diagnostics::{Diagnostic, Span};
use aion_lexer::{Token, TokenKind};

/// Limits that keep recursion over the tree, here and in later stages, well
/// within the stack.
const MAX_NESTING: usize = 256;
const MAX_OPERATORS: usize = 1000;
const MAX_BLOCKS: usize = 128;
/// Arrays are kept in the stack, which is small.
const MAX_ARRAY: u64 = 1 << 18;

const COMPARISON: u8 = 3;
/// The first parameter of a method.
const SELF: &str = "self";

/// Parses a whole file. `tokens` must end with `Eof`, as `aion_lexer::lex`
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
    };
    let program = parser.program();
    (program, parser.diagnostics)
}

type Parse<T> = Result<T, Diagnostic>;

struct Parser<'a> {
    tokens: &'a [Token],
    level: Level,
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
}

impl<'a> Parser<'a> {
    fn peek(&self) -> &'a Token {
        &self.tokens[self.pos]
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
                    "outside one, write `MAX = 10`"
                } else {
                    "outside one, write `let` instead of `const`"
                };
                Diagnostic::error(token.span, "`const` is for the constants of a type")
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

    // Files and declarations

    fn program(&mut self) -> Program {
        let mut program = Program::default();
        let mut script = Vec::new();
        let mut script_start = None;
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
                let parsed = self.item(&mut program);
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
        } else if let (Level::Medium, Some(first)) = (self.level, program.variables.first()) {
            let Stmt::Let { name, .. } = first else {
                unreachable!("nothing else is a variable outside functions");
            };
            let span = name.span;
            let variables = std::mem::take(&mut program.variables);
            // No function can have this name.
            self.add_script(&mut program, "variables$", variables, span);
        }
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
            linkage: Linkage::Aion,
            section: None,
            is_script: true,
            throws: false,
        });
    }

    fn item(&mut self, program: &mut Program) -> Parse<()> {
        // Constants of a module, which only those of the library can have.
        if self.is_library && *self.after_access() == TokenKind::Const {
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
            TokenKind::Public | TokenKind::Private => match self.tokens[self.pos + 1].kind {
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
            && self.tokens[self.pos + 1].kind == TokenKind::Colon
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
        let mut pointers = 0;
        while self.at(&TokenKind::Star) {
            let span = self.bump().span;
            self.low_only(span, "pointers exist")?;
            pointers += 1;
            if pointers > MAX_NESTING {
                return Err(too_complex(span));
            }
        }
        let ty = self.type_after_pointers()?;
        Ok(TypeRef { pointers, ..ty })
    }

    /// Rejects what only low-level files have.
    fn low_only(&self, span: Span, what: &str) -> Parse<()> {
        if self.level == Level::Low {
            return Ok(());
        }
        Err(
            Diagnostic::error(span, format!("{what} only in low-level files"))
                .with_help("put this in a file that starts with `levelDefine: low`, and import it"),
        )
    }

    fn type_after_pointers(&mut self) -> Parse<TypeRef> {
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
    fn tuple_type(&mut self) -> Parse<TypeRef> {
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
    fn array_or_view(&mut self) -> Parse<TypeRef> {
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
    fn function_type(&mut self) -> Parse<TypeRef> {
        let start = self.bump().span;
        self.low_only(start, "pointers to functions exist")?;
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

    /// Parses `extern "C" fn` or a block `extern "C" { }` with the functions of other code.
    fn external(&mut self, program: &mut Program) -> Parse<()> {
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
    fn at_word(&self, word: &str) -> bool {
        matches!(&self.peek().kind, TokenKind::Ident(name) if name == word)
    }

    fn link(&mut self, expected: &str) -> Parse<Link> {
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

    fn array_length(&mut self) -> Parse<u64> {
        let TokenKind::Int(length) = self.peek().kind else {
            return Err(self.unexpected("the length of the array, as a number"));
        };
        let span = self.bump().span;
        match u64::try_from(length) {
            Ok(length) if (1..=MAX_ARRAY).contains(&length) => Ok(length),
            _ => {
                let message = format!("an array has from 1 to {MAX_ARRAY} elements");
                self.diagnostics.push(
                    Diagnostic::error(span, message)
                        .with_help("`memory.alloc` of `std.memory` gives more memory"),
                );
                Ok(1)
            }
        }
    }

    fn structure(&mut self) -> Parse<Struct> {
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
            && self.tokens[self.pos + 1].kind == TokenKind::Pass;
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
    fn type_names(&mut self) -> Parse<(Vec<Name>, Vec<Bound>)> {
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
    fn interfaces(&mut self) -> Parse<Vec<TypeRef>> {
        if !self.eat(&TokenKind::LParen) {
            return Ok(Vec::new());
        }
        self.list_after(Vec::new(), Self::type_ref)
    }

    fn interface(&mut self) -> Parse<Interface> {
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

    fn interface_methods(&mut self, owner: &TypeRef) -> Parse<Vec<Function>> {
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
    fn method(&mut self, owner: &TypeRef) -> Parse<bool> {
        if !matches!(
            self.after_access(),
            TokenKind::Fn | TokenKind::Unsafe | TokenKind::Abstract
        ) {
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

    fn error_at(&mut self, span: Span, message: &str) {
        self.diagnostics.push(Diagnostic::error(span, message));
    }

    /// What comes after the `public`, `protected` or `private` of a member, if there is one.
    fn after_access(&self) -> &TokenKind {
        let has_one = matches!(
            self.peek().kind,
            TokenKind::Public | TokenKind::Protected | TokenKind::Private
        );
        &self.tokens[self.pos + usize::from(has_one)].kind
    }

    /// Parses a constant of a type if there is one here.
    fn constant(&mut self, owner: &Name) -> Parse<bool> {
        if *self.after_access() != TokenKind::Const {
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

    fn fields(&mut self, owner: &TypeRef, is_class: bool) -> Parse<Vec<Field>> {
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

    fn variants(&mut self, owner: &TypeRef) -> Parse<Vec<Variant>> {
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

    fn param(&mut self) -> Parse<Param> {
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

    fn default(&mut self) -> Parse<Option<Expr>> {
        if self.eat(&TokenKind::Assign) {
            self.whole_expr().map(Some)
        } else {
            Ok(None)
        }
    }

    fn variant_value(&mut self) -> Parse<VariantValue> {
        let name = self.name("a value name")?;
        self.expect(&TokenKind::Colon)?;
        let ty = self.type_ref()?;
        Ok(VariantValue { name, ty })
    }

    /// Parses entries separated by commas after those in `list`, up to the `)`.
    fn list_after<T>(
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
    fn visibility(&mut self) -> Parse<bool> {
        Ok(self.access()? == Access::Public)
    }

    /// Parses `public`, `protected` or `private`, if there is one.
    fn access(&mut self) -> Parse<Access> {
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
    fn at_result(&self) -> bool {
        let next = &self.tokens[(self.pos + 1).min(self.tokens.len() - 1)].kind;
        self.at(&TokenKind::Star)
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
    fn at_parens_before(&self, wanted: &dyn Fn(&TokenKind) -> bool) -> bool {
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
    fn at_name_with_types(&self) -> bool {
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

    fn function(&mut self) -> Parse<Function> {
        self.function_with(Linkage::Aion)
    }

    fn function_with(&mut self, mut linkage: Linkage) -> Parse<Function> {
        let access = self.access()?;
        let is_abstract = self.at(&TokenKind::Abstract);
        if is_abstract {
            let span = self.bump().span;
            if !self.allows_abstract {
                let message = "only an `abstract class` can have `abstract` methods";
                return Err(Diagnostic::error(span, message));
            }
        }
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
            if self.at(&TokenKind::DotDot) && self.tokens[self.pos + 1].kind == TokenKind::Dot {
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
            && linkage == Linkage::Aion;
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
    fn expect_list_end(&mut self) -> Parse<&'a Token> {
        if self.at(&TokenKind::RParen) {
            Ok(self.bump())
        } else {
            Err(self.unexpected("`,` or `)`"))
        }
    }

    // Statements

    fn block(&mut self) -> Parse<Block> {
        self.block_ending_at(&[])
    }

    /// Parses a block. A statement cannot start with any of `followers`, tokens that
    /// may come after the block, so finding it means the `}` is missing.
    fn block_ending_at(&mut self, followers: &[TokenKind]) -> Parse<Block> {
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
    fn inline_block(&mut self) -> Parse<Block> {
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
            if has_block {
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
    fn in_block<T>(&mut self, parse: impl FnOnce(&mut Self, Span) -> Parse<T>) -> Parse<T> {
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
    fn unclosed(&mut self, open: Span) -> Parse<()> {
        if self.unclosed_block {
            return Ok(());
        }
        self.unclosed_block = true;
        Err(Diagnostic::error(open, "this block is never closed"))
    }

    /// Parses a block whose opening brace was just consumed.
    fn block_after(&mut self, open: Span, followers: &[TokenKind]) -> Parse<Block> {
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
    fn statement(&mut self, statements: &mut Vec<Stmt>) -> Parse<()> {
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
    fn unended_statement(&mut self, statements: &mut Vec<Stmt>) -> Parse<()> {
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
            TokenKind::For => self.for_statement(),
            TokenKind::Break => Ok(Stmt::Break(self.bump().span)),
            TokenKind::Continue => Ok(Stmt::Continue(self.bump().span)),
            TokenKind::Match => self.match_statement(),
            TokenKind::Try => self.try_statement(),
            TokenKind::Throw | TokenKind::Raise => self.throw_statement(),
            TokenKind::Unsafe => self.unsafe_statement(),
            TokenKind::Defer => self.defer_statement(),
            _ if self.at_global() => self.global_statement(),
            _ if self.at_lock() => self.lock_statement(),
            _ => self.assignment_or_expression(),
        };
        statements.push(statement?);
        Ok(())
    }

    /// Whether `global` comes next with a name after it. It is no keyword elsewhere.
    fn at_global(&self) -> bool {
        let next = &self.tokens[self.pos + 1..];
        self.is_high()
            && matches!(&self.peek().kind, TokenKind::Ident(name) if name == "global")
            && next.first().is_some_and(|next| {
                matches!(next.kind, TokenKind::Ident(_)) && !next.newline_before
            })
    }

    /// Whether `lock value in` comes next. `lock` is no keyword elsewhere.
    fn at_lock(&self) -> bool {
        matches!(
            &self.tokens[self.pos..],
            [lock, name, after, ..]
                if matches!(&lock.kind, TokenKind::Ident(word) if word == "lock")
                    && matches!(name.kind, TokenKind::Ident(_))
                    && !name.newline_before
                    && after.kind == TokenKind::In
        )
    }

    fn lock_statement(&mut self) -> Parse<Stmt> {
        self.bump();
        let name = self.name("a variable name")?;
        self.expect(&TokenKind::In)?;
        Ok(Stmt::Lock {
            name,
            shared: self.head()?,
            body: self.block()?,
        })
    }

    fn global_statement(&mut self) -> Parse<Stmt> {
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
    fn head(&mut self) -> Parse<Expr> {
        if !self.is_high() && self.at(&TokenKind::LBrace) {
            return Err(self.expected_expression());
        }
        self.expression()
    }

    fn unsafe_statement(&mut self) -> Parse<Stmt> {
        let span = self.bump().span;
        self.low_only(span, "`unsafe` exists")?;
        Ok(Stmt::Unsafe(self.block()?))
    }

    fn defer_statement(&mut self) -> Parse<Stmt> {
        let span = self.bump().span;
        self.low_only(span, "`defer` exists")?;
        Ok(Stmt::Defer(self.block_or_statement()?))
    }

    fn while_statement(&mut self) -> Parse<Stmt> {
        self.bump();
        Ok(Stmt::While {
            condition: self.head()?,
            body: self.block()?,
        })
    }

    fn loop_statement(&mut self) -> Parse<Stmt> {
        self.bump();
        Ok(Stmt::Loop {
            body: self.block()?,
        })
    }

    fn return_statement(&mut self) -> Parse<Stmt> {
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

    fn throw_statement(&mut self) -> Parse<Stmt> {
        Ok(Stmt::Throw {
            span: self.bump().span,
            error: self.expression()?,
        })
    }

    fn try_statement(&mut self) -> Parse<Stmt> {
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

    fn handler(&mut self, keyword: &TokenKind) -> Parse<Handler> {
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

    fn match_statement(&mut self) -> Parse<Stmt> {
        self.bump();
        let subject = self.head()?;
        let (cases, otherwise) = self.in_block(Self::cases)?;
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

    /// Parses `=>` and the block or single statement after it. In high-level
    /// files, a case has a block like any other.
    fn case_body(&mut self) -> Parse<Block> {
        if self.is_high() {
            return self.block();
        }
        self.expect(&TokenKind::FatArrow)?;
        self.block_or_statement()
    }

    fn block_or_statement(&mut self) -> Parse<Block> {
        if self.at(&TokenKind::LBrace) {
            return self.block();
        }
        let mut statements = Vec::new();
        self.unended_statement(&mut statements)?;
        let close = self.tokens[self.pos - 1].span;
        Ok(Block { statements, close })
    }

    /// Parses a type that is a pattern, if there is one that can be nothing else.
    fn type_pattern(&mut self) -> Parse<Option<Pattern>> {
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

    fn pattern(&mut self) -> Parse<Pattern> {
        if let Some(pattern) = self.type_pattern()? {
            return Ok(pattern);
        }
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
        self.block_ending_at(&[TokenKind::Else])
    }

    fn if_statement(&mut self) -> Parse<Stmt> {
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
    fn declaration(&mut self, mutable: bool) -> Parse<Stmt> {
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
    fn unpacking_declaration(&mut self, mutable: bool) -> Parse<Stmt> {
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
    fn values(&mut self) -> Parse<Expr> {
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
    fn at_steps(&self) -> bool {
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
    fn step(&mut self) -> Parse<Stmt> {
        self.in_steps = true;
        let parsed = self.assignment_or_expression();
        self.in_steps = false;
        parsed
    }

    /// Parses `for i = 0; i < 10; i += 1 { }`, after `for`.
    fn for_steps(&mut self) -> Parse<Stmt> {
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
    fn not_steps(&self, start: usize) -> Diagnostic {
        let error = self.unexpected("`;`");
        match &self.tokens[start].kind {
            TokenKind::Ident(name) => error.with_help(format!(
                "to count, write `for {name} in range(10)` or `for {name} = 0; {name} < 10; {name}++`"
            )),
            _ => error,
        }
    }

    /// The error for a `let` or `var`, which comes next, in a high-level file.
    fn no_declaration(&self) -> Diagnostic {
        let token = self.peek();
        let keyword = token.kind.describe();
        Diagnostic::error(
            token.span,
            "variables are declared by giving them a value in high-level files",
        )
        .with_help(format!("remove {keyword}"))
    }

    /// Whether `++` or `--` comes next, and nothing after it that it could be a part of.
    fn at_increment(&self) -> bool {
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
    fn assignment(&self) -> Option<(Option<BinaryOp>, usize)> {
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
    fn binary_operator(&self) -> Option<(BinaryOp, u8, usize)> {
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
    fn together(&mut self, first: Place) -> Parse<Stmt> {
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

    fn assignment_or_expression(&mut self) -> Parse<Stmt> {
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
    fn for_statement(&mut self) -> Parse<Stmt> {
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

    fn unpacking_block(&mut self, mut statements: Vec<Stmt>) -> Parse<Block> {
        let mut body = self.block()?;
        statements.append(&mut body.statements);
        body.statements = statements;
        Ok(body)
    }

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

    /// Parses an expression that is not part of another one.
    fn expression(&mut self) -> Parse<Expr> {
        self.nesting = 0;
        self.operators = 0;
        self.parens = 0;
        self.whole_expr()
    }

    /// Parses an expression with the `if` and `else` that may follow it.
    fn whole_expr(&mut self) -> Parse<Expr> {
        let value = self.expr(0)?;
        if self.continues_with(&TokenKind::If) {
            // On its own, so that nested expressions without it take less stack.
            return self.conditional(value);
        }
        Ok(value)
    }

    fn conditional(&mut self, value: Expr) -> Parse<Expr> {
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
    fn clauses(&mut self) -> Parse<Vec<Clause>> {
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
    fn negation(&mut self) -> Parse<Expr> {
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
    fn expr(&mut self, min: u8) -> Parse<Expr> {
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
            let is_not_in =
                token.kind == TokenKind::Not && self.tokens[self.pos + 1].kind == TokenKind::In;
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

    fn not_a_chain(&self) -> Diagnostic {
        Diagnostic::error(self.peek().span, "comparison operators cannot be chained").with_help(
            format!(
                "group them with parentheses or join them with {}",
                if self.is_high() { "`and`" } else { "`&&`" }
            ),
        )
    }

    /// Adds a comparison to the one before, as in `0 <= x < 10`.
    fn chain(&mut self, before: &mut Expr, op: BinaryOp, length: usize) -> Parse<Option<Expr>> {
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
    fn converted(&mut self) -> Parse<Expr> {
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
    fn parse_call(&mut self, value: Expr) -> Parse<Expr> {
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
    fn threaded(&mut self) -> Parse<Expr> {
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
    fn at_power(&self) -> bool {
        self.level != Level::Low
            && self.continues_with(&TokenKind::Star)
            && self.tokens[self.pos + 1].kind == TokenKind::Star
            && self.peek().span.end == self.tokens[self.pos + 1].span.start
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
            parts.push(TemplatePart::Value(self.whole_expr()?));
        }
    }

    fn primary(&mut self) -> Parse<Expr> {
        let token = self.peek();
        let kind = match &token.kind {
            TokenKind::Int(value) => ExprKind::Int(*value),
            TokenKind::Float(value) => ExprKind::Float(*value),
            TokenKind::Str(value) => ExprKind::Str(value.clone()),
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

    fn expected_expression(&self) -> Diagnostic {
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
    fn continues_with(&self, kind: &TokenKind) -> bool {
        self.at(kind) && (self.parens > 0 || !self.peek().newline_before)
    }

    fn name_or_call(&mut self) -> Parse<Expr> {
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
    fn postfix(&mut self) -> Parse<Expr> {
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
                    if let Some((path, callee, types)) = callee_with_types(&expr) {
                        expr = self.call_with(path, callee, types)?;
                    }
                }
                continue;
            }
            let name = self.name("a name")?;
            if !self.is_high() && name.text == "parse" && self.at(&TokenKind::Colon) {
                expr = self.parse_call(expr)?;
                continue;
            }
            if self.continues_with(&TokenKind::LParen) || self.at_type_arguments() {
                if let Some(path) = short_path(&expr) {
                    expr = self.call(path, name)?;
                    continue;
                }
                let (args, end) = self.arguments()?;
                expr = Expr {
                    span: expr.span.to(end),
                    kind: ExprKind::Method {
                        base: Box::new(expr),
                        name,
                        args,
                    },
                };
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
    fn index(&mut self, base: Expr) -> Parse<Expr> {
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
            let index = start.expect("only a slice may have no start");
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
    fn types_in_brackets(&mut self) -> Option<Vec<TypeRef>> {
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
    fn at_slice(&self) -> bool {
        self.at(&TokenKind::DotDot) || self.is_high() && self.at(&TokenKind::Colon)
    }

    /// Whether the types given to a function come next, as in `alloc::<u8>(4)`.
    fn at_type_arguments(&self) -> bool {
        let mut next = self.tokens[self.pos..].iter().map(|token| &token.kind);
        self.level == Level::Low
            && [TokenKind::Colon, TokenKind::Colon, TokenKind::Lt]
                .iter()
                .all(|kind| next.next() == Some(kind))
    }

    /// Parses the types and arguments of a call, from its `::` or `(`.
    fn call(&mut self, path: Vec<Name>, callee: Name) -> Parse<Expr> {
        let mut types = Vec::new();
        if self.at_type_arguments() {
            self.pos += 3;
            types.push(self.type_ref()?);
            self.expect(&TokenKind::Gt)?;
            if !self.at(&TokenKind::LParen) {
                return Err(self.unexpected("`(`"));
            }
        }
        self.call_with(path, callee, types)
    }

    /// Parses the arguments of a call.
    fn call_with(&mut self, path: Vec<Name>, callee: Name, types: Vec<TypeRef>) -> Parse<Expr> {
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
    fn list(&mut self) -> Parse<Expr> {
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

    fn map(&mut self) -> Parse<Expr> {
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
    fn arguments(&mut self) -> Parse<(Vec<Arg>, Span)> {
        self.expect(&TokenKind::LParen)?;
        self.parens += 1;
        let mut args = Vec::new();
        while !self.at(&TokenKind::RParen) {
            let is_named = matches!(self.peek().kind, TokenKind::Ident(_))
                && self.tokens[self.pos + 1].kind == TokenKind::Colon
                // Not `size_of::<u8>()`.
                && self.tokens[self.pos + 2].kind != TokenKind::Colon;
            let name = if is_named {
                let name = self.name("a field name")?;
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
        ExprKind::Int(_) | ExprKind::Float(_) | ExprKind::Bool(_) | ExprKind::Str(_)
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
