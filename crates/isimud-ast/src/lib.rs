//! The syntax tree. It mirrors the source and knows nothing about types.

use isimud_diagnostics::Span;

/// How a file is written. All levels share one tree, one set of types and one
/// compiler, so files of different levels can be used together.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Level {
    /// Blocks by indentation. Variables need no declaration.
    #[default]
    High,
    /// Blocks in braces. Variables are declared, and their types may be left out.
    Medium,
    /// Like `Medium`, but every variable has its type written.
    Low,
}

impl Level {
    pub fn from_name(name: &str) -> Option<Level> {
        match name {
            "high" => Some(Level::High),
            "medium" => Some(Level::Medium),
            "low" => Some(Level::Low),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Level::High => "high",
            Level::Medium => "medium",
            Level::Low => "low",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Program {
    pub level: Level,
    pub namespace: Option<Path>,
    pub imports: Vec<Import>,
    pub structs: Vec<Struct>,
    /// Those of all types.
    pub constants: Vec<Constant>,
    pub enums: Vec<Enum>,
    pub interfaces: Vec<Interface>,
    pub links: Vec<Link>,
    /// The `let` and `var` outside the functions of a low-level file. Those of other files
    /// are in the function with `is_script`.
    pub variables: Vec<Stmt>,
    pub functions: Vec<Function>,
    /// Functions without a body, which say what one that comes later looks like.
    pub prototypes: Vec<Function>,
    /// Functions without a name, which `ExprKind::Function` finds by their index.
    pub closures: Vec<Closure>,
}

/// A function without a name, as in `fn(x): x + 1`.
#[derive(Debug, Clone, PartialEq)]
pub struct Closure {
    /// Its name is empty, and is where `fn` was written.
    pub function: Function,
    /// The names in its body, each once. Some may be variables around it.
    pub names: Vec<Name>,
}

/// A name together with where it was written.
#[derive(Debug, Clone, PartialEq)]
pub struct Name {
    pub text: String,
    pub span: Span,
}

/// A dotted path such as `std.io`. Never empty.
#[derive(Debug, Clone, PartialEq)]
pub struct Path {
    pub segments: Vec<Name>,
    pub span: Span,
}

impl std::fmt::Display for Path {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (index, segment) in self.segments.iter().enumerate() {
            if index > 0 {
                f.write_str(".")?;
            }
            f.write_str(&segment.text)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Import {
    pub path: Path,
    pub kind: ImportKind,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ImportKind {
    /// `import a.b` or `import a.b as name`. Without `as`, the module goes by
    /// the last segment of its path.
    Module { name: Name },
    /// `import a.b.{f, g}`. Never empty.
    Items(Vec<Name>),
}

/// Where a member of a type can be used.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Access {
    /// In its file, if nothing is written.
    #[default]
    File,
    Public,
    /// In its class and those that extend it.
    Protected,
    /// In its own type.
    Private,
}

/// What a type that something takes has to be, as in `T: Named`.
#[derive(Debug, Clone, PartialEq)]
pub struct Bound {
    /// The name of the type it takes.
    pub name: Name,
    /// An interface that it has, or a class that it is or extends.
    pub wanted: TypeRef,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Function {
    /// Whether other files may use it.
    pub is_public: bool,
    /// For what is inside a type, where it can be used.
    pub access: Access,
    /// Whether it is an `abstract fn`, which has no body.
    pub is_abstract: bool,
    /// Whether it is a `const fn`, which can also run while compiling.
    pub is_const: bool,
    /// Whether calls need an `unsafe` block, which its own body then is.
    pub is_unsafe: bool,
    /// The struct, class or enum it is in, if any. It is a method if its first parameter is
    /// `self`. The types that the struct takes come before its own.
    pub owner: Option<Name>,
    pub name: Name,
    /// The names of the types it takes, as in `fn first[T]`. The library writes `<T>`.
    pub types: Vec<Name>,
    /// What those have to be. The ones of its struct are not here.
    pub bounds: Vec<Bound>,
    pub params: Vec<Param>,
    /// The type after `->`, if written.
    pub result: Option<TypeRef>,
    /// Whether it says that it can fail. High-level functions never do.
    pub throws: bool,
    pub body: Block,
    /// Whether the runtime defines it, so that it has no body. Only in the library.
    pub is_native: bool,
    pub linkage: Linkage,
    /// The section of the executable it goes in, if written.
    pub section: Option<Link>,
    /// Whether this is the `main` made of the statements outside functions.
    pub is_script: bool,
}

impl Function {
    /// Whether it is a method, called on a value.
    pub fn takes_self(&self) -> bool {
        let first = self.params.first();
        self.owner.is_some() && first.is_some_and(|param| param.name.text == "self")
    }
}

/// How a function is called and by what name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Linkage {
    Isimud,
    /// `extern "C" fn`: called as C calls functions. If public, C can use its name.
    C,
    /// Declared in a block `extern "C"`, and defined somewhere else. It has no body.
    Foreign {
        is_variadic: bool,
    },
}

/// A name written as a string: what a block `extern "C" from "name"` needs, which is a file
/// or a library, or the section of a function.
#[derive(Debug, Clone, PartialEq)]
pub struct Link {
    pub name: String,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Param {
    pub name: Name,
    /// High-level functions may leave it out, to take values of any type.
    pub ty: Option<TypeRef>,
    /// The value it takes in calls that leave it out.
    pub default: Option<Expr>,
}

/// Methods that several types have.
#[derive(Debug, Clone, PartialEq)]
pub struct Interface {
    /// Whether other files may use it.
    pub is_public: bool,
    pub name: Name,
    /// The names of the types it takes, as in `interface Comparable[T]`.
    pub types: Vec<Name>,
    pub bounds: Vec<Bound>,
    /// Their bodies are empty and mean nothing. Each takes `self`, as a value of the
    /// interface.
    pub methods: Vec<Function>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Struct {
    /// Whether other files may use it.
    pub is_public: bool,
    /// Whether it is a `class`, whose values are objects that variables share.
    pub is_class: bool,
    /// Whether it is an `abstract class`, which has no objects of its own.
    pub is_abstract: bool,
    pub name: Name,
    /// The names of the types it takes, as in `struct Box[T]`.
    pub types: Vec<Name>,
    pub bounds: Vec<Bound>,
    /// The interfaces whose methods it says it has. For a class, also the one it extends.
    pub interfaces: Vec<TypeRef>,
    pub fields: Vec<Field>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    pub access: Access,
    pub name: Name,
    pub ty: TypeRef,
    /// The value it has if nothing else is given.
    pub default: Option<Expr>,
}

/// A constant, as in `const MAX = 10`.
#[derive(Debug, Clone, PartialEq)]
pub struct Constant {
    pub access: Access,
    /// The struct, class or enum it is in. Empty for one outside types.
    pub owner: Name,
    pub name: Name,
    pub ty: Option<TypeRef>,
    pub value: Expr,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Enum {
    /// Whether other files may use it.
    pub is_public: bool,
    pub name: Name,
    /// The names of the types it takes, as in `enum Maybe[T]`.
    pub types: Vec<Name>,
    pub bounds: Vec<Bound>,
    /// The interfaces whose methods it says it has.
    pub interfaces: Vec<TypeRef>,
    pub variants: Vec<Variant>,
}

/// A variant such as `Circle(radius: float)`.
#[derive(Debug, Clone, PartialEq)]
pub struct Variant {
    pub name: Name,
    pub values: Vec<VariantValue>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VariantValue {
    pub name: Name,
    pub ty: TypeRef,
}

/// The name of a type, such as `int`, `geometry.Point` or `list[int]`.
#[derive(Debug, Clone, PartialEq)]
pub struct TypeRef {
    /// Who has what the first `*` or the `[]` leads to.
    pub holding: Holding,
    /// How many `*` are before it. The type of `**u8` is a pointer to a pointer.
    pub pointers: usize,
    pub module: Option<Name>,
    pub name: Name,
    /// The types in brackets after the name, as in `map[string, int]`.
    pub args: Vec<TypeRef>,
    /// The type of the elements of an array or a view, or of the result of a function.
    pub element: Option<Box<TypeRef>>,
    pub shape: Shape,
    /// The types of the parameters of a function.
    pub params: Vec<TypeRef>,
    /// Whether a `?` after it allows `null`.
    pub is_optional: bool,
}

/// Who has the memory that a pointer or view leads to. See ADR 0074.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Holding {
    /// Nobody checks it.
    #[default]
    Plain,
    /// `own *T`, which frees it.
    Own,
    /// `ref *T`, which only reads what something else owns.
    Ref,
    /// `ref var *T`, which can change it too.
    RefVar,
}

impl Holding {
    /// What is written before the `*` or `[]`.
    pub fn prefix(self) -> &'static str {
        match self {
            Holding::Plain => "",
            Holding::Own => "own ",
            Holding::Ref => "ref ",
            Holding::RefVar => "ref var ",
        }
    }
}

/// How many elements an array has.
#[derive(Debug, Clone, PartialEq)]
pub enum Length {
    /// From 1 to `MAX_ARRAY`.
    Number(u64),
    /// The value of a constant.
    Constant(Box<Name>),
}

impl std::fmt::Display for Length {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Length::Number(number) => write!(f, "{number}"),
            Length::Constant(name) => f.write_str(&name.text),
        }
    }
}

/// How many elements an array can have.
pub const MAX_ARRAY: u64 = 1 << 18;

#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    /// A type with a name.
    Named,
    /// `[T; 4]`. The name is empty and stands where the bracket is.
    Array(Length),
    /// `[]T`. The name is empty too.
    View,
    /// `fn T(A, B)`, a pointer to a function. The name is empty, and the element is the type
    /// of the result, if there is one.
    Function,
    /// `(A, B)`, several values together. The name is empty, and there are at least two `args`.
    Tuple,
}

/// How many values a tuple can have.
pub const MAX_TUPLE: usize = 16;

impl std::fmt::Display for TypeRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.holding.prefix())?;
        f.write_str(&"*".repeat(self.pointers))?;
        if let Some(module) = &self.module {
            write!(f, "{}.", module.text)?;
        }
        f.write_str(&self.name.text)?;
        if self.shape == Shape::Function {
            f.write_str("fn")?;
            if let Some(result) = &self.element {
                write!(f, " {result}")?;
            }
            let params: Vec<_> = self.params.iter().map(TypeRef::to_string).collect();
            return write!(f, "({})", params.join(", "));
        }
        if self.shape == Shape::Tuple {
            let args: Vec<_> = self.args.iter().map(TypeRef::to_string).collect();
            return write!(f, "({})", args.join(", "));
        }
        if let Some(element) = &self.element {
            match &self.shape {
                Shape::Named | Shape::Function | Shape::Tuple => {}
                Shape::Array(length) => return write!(f, "[{element}; {length}]"),
                Shape::View => return write!(f, "[]{element}"),
            }
        }
        if !self.args.is_empty() {
            let args: Vec<_> = self.args.iter().map(TypeRef::to_string).collect();
            write!(f, "[{}]", args.join(", "))?;
        }
        f.write_str(if self.is_optional { "?" } else { "" })
    }
}

impl TypeRef {
    /// A type that is only a name.
    pub fn named(name: Name) -> Self {
        Self {
            holding: Holding::Plain,
            pointers: 0,
            module: None,
            name,
            args: Vec::new(),
            element: None,
            shape: Shape::Named,
            params: Vec::new(),
            is_optional: false,
        }
    }

    /// The type that an expression such as `Box[int]` or `geometry.Point` names, if it can
    /// name one. Until its names are known, `Box[int]` looks like an element of a list.
    pub fn from_expr(expr: &Expr) -> Option<Self> {
        let named = |text: &String| Name {
            text: text.clone(),
            span: expr.span,
        };
        Some(match &expr.kind {
            ExprKind::Name(text) => Self::named(named(text)),
            ExprKind::Field { base, name } => match &base.kind {
                ExprKind::Name(module) => Self {
                    module: Some(Name {
                        text: module.clone(),
                        span: base.span,
                    }),
                    ..Self::named(name.clone())
                },
                _ => return None,
            },
            ExprKind::Index { base, index } => {
                let ty = Self::from_expr(base)?;
                if ty.pointers > 0 || !ty.args.is_empty() {
                    return None;
                }
                let args = match &index.kind {
                    ExprKind::Types(types) => types.clone(),
                    _ => vec![Self::from_expr(index)?],
                };
                Self { args, ..ty }
            }
            ExprKind::Tuple(values) => Self {
                shape: Shape::Tuple,
                args: values.iter().map(Self::from_expr).collect::<Option<_>>()?,
                ..Self::named(named(&String::new()))
            },
            ExprKind::Unary {
                op: UnaryOp::Deref,
                operand,
            } => {
                let ty = Self::from_expr(operand)?;
                Self {
                    pointers: ty.pointers + 1,
                    ..ty
                }
            }
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub statements: Vec<Stmt>,
    /// The closing brace, or the end of a single statement without braces.
    pub close: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    /// `let` or, if `mutable`, `var`.
    Let {
        name: Name,
        mutable: bool,
        ty: Option<TypeRef>,
        value: Expr,
    },
    /// `var x: i32`, which gets its value later.
    Declare {
        name: Name,
        ty: TypeRef,
    },
    /// `for i = 0; i < 10; i += 1 { }`
    ForSteps {
        first: Vec<Stmt>,
        condition: Option<Expr>,
        step: Vec<Stmt>,
        body: Block,
    },
    Assign {
        target: Place,
        /// The operator of a compound assignment such as `+=`.
        op: Option<BinaryOp>,
        value: Expr,
    },
    /// `a, b = b, a`: at least two `Assign` without operators, whose values are all
    /// evaluated before any variable changes. Only in high-level files.
    Together(Vec<Stmt>),
    /// `a, b = f()` and `let (a, b) = f()`. Each part gives one of the values of a tuple to
    /// a variable, and has a `Part` as its value.
    Unpack {
        parts: Vec<Stmt>,
        value: Expr,
        /// Whether it is at the start of a `for (a, b) in items`.
        is_loop: bool,
    },
    Return {
        /// The `return` keyword.
        span: Span,
        value: Option<Expr>,
    },
    If {
        /// The `if` and every `else if`, in order. Never empty.
        branches: Vec<Branch>,
        otherwise: Option<Block>,
    },
    While {
        condition: Expr,
        body: Block,
    },
    Loop {
        body: Block,
    },
    /// Runs the body once, and again while the condition is true.
    DoWhile {
        body: Block,
        condition: Expr,
    },
    /// `outer: for ...`, a loop or `switch` that `break` and `continue` can name.
    Labeled {
        label: Name,
        statement: Box<Stmt>,
    },
    /// A loop with an `else`, which runs unless a `break` left the loop. Only in high-level
    /// files.
    LoopElse {
        statement: Box<Stmt>,
        otherwise: Block,
    },
    /// `for name in start..end`, or `start..=end` if `inclusive`.
    For {
        name: Name,
        start: Expr,
        end: Expr,
        inclusive: bool,
        body: Block,
    },
    /// `for name in list`.
    ForEach {
        name: Name,
        /// The variable for the values of a map, or for the elements of a list, whose
        /// position `name` then has.
        second: Option<Name>,
        list: Expr,
        body: Block,
    },
    Match {
        subject: Expr,
        cases: Vec<Case>,
        otherwise: Option<Block>,
        /// Whether it is a `switch`, which can leave values out and which `break` leaves.
        is_switch: bool,
    },
    /// Ends the function with an error, unless a `Try` around it handles it.
    Throw {
        /// The keyword.
        span: Span,
        error: Expr,
    },
    Try {
        body: Block,
        /// Only empty if there is a `finally`.
        handlers: Vec<Handler>,
        /// The block of `finally`.
        last: Option<Block>,
    },
    /// With the label of what to leave, if it is not the innermost one.
    Break(Span, Option<Name>),
    Continue(Span, Option<Name>),
    /// `global count`: the function changes these variables outside it. Only in high-level
    /// files.
    Global(Vec<Name>),
    /// A block that can use what pointers point to.
    Unsafe(Block),
    /// `lock value in shared { }`: a block that has the value of a `Shared` for itself.
    Lock {
        name: Name,
        shared: Expr,
        body: Block,
    },
    /// Runs the block when the one around the statement ends.
    Defer(Block),
    Expr(Expr),
}

/// What to do for the errors of a `Try`.
#[derive(Debug, Clone, PartialEq)]
pub struct Handler {
    /// From the keyword to what is before the body.
    pub span: Span,
    /// Without one, it handles every error. In `catch NotFound { }` the name of the type
    /// is in `name`, as only the type checker can tell it from that of a variable.
    pub ty: Option<TypeRef>,
    /// The variable for the error.
    pub name: Option<Name>,
    pub body: Block,
}

/// One or more patterns and what to do for them.
#[derive(Debug, Clone, PartialEq)]
pub struct Case {
    /// Never empty.
    pub patterns: Vec<Pattern>,
    /// The condition after `if`, which can use the names in the pattern.
    pub guard: Option<Expr>,
    pub body: Block,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Pattern {
    /// `Circle(r)`, or `Empty` without `values`.
    Variant {
        name: Name,
        values: Option<Vec<Name>>,
    },
    /// Any expression that is not just a name. Type checking accepts literals.
    Literal(Expr),
    /// A type that a value of type `any` can have, as in `int as n`. A type that is only a
    /// name and gives none to the value is a `Variant`.
    Type { ty: TypeRef, name: Option<Name> },
    /// `1..10`, or `1..=9` if `inclusive`.
    Range {
        start: Expr,
        end: Expr,
        inclusive: bool,
    },
}

/// What an assignment changes: a variable, or a field such as `line.start.x`.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    pub variable: Name,
    /// How to get from the variable to the part that changes.
    pub steps: Vec<Step>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    Field(Name),
    Index(Expr),
    /// To what a pointer points to, as in `*p`. Covers the expression.
    Deref(Span),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Branch {
    pub condition: Expr,
    pub body: Block,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExprKind {
    /// The magnitude as written. A minus sign is a separate `Unary` node, so
    /// range checking happens during semantic analysis.
    Int(u128),
    /// Also with its exact digits and how many of them come after the point, unless there are more
    /// than a `decimal` holds.
    Float(f64, Option<(u128, u32)>),
    Bool(bool),
    /// The pointer to nothing.
    Null,
    Str(String),
    /// `'a'`
    Char(char),
    /// `b"text"`
    Bytes(String),
    /// A string with interpolated values.
    Template(Vec<TemplatePart>),
    Name(String),
    Unary {
        op: UnaryOp,
        operand: Box<Expr>,
    },
    Binary {
        op: BinaryOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
    /// Types in the brackets of an `Index`, if they cannot be an expression, as in
    /// `Pair[int, string]`.
    Types(Vec<TypeRef>),
    Call {
        /// The names before `callee`, such as `math` in `math.square(2)`. There
        /// are at most two.
        path: Vec<Name>,
        callee: Name,
        /// The types given to it, as in `first[int](items)` or `alloc::<u8>(4)`.
        types: Vec<TypeRef>,
        args: Vec<Arg>,
    },
    Field {
        base: Box<Expr>,
        name: Name,
    },
    /// `fn(x): x + 1`, an index into `Program::closures`.
    Function(usize),
    /// `[1, 2]`
    List(Vec<Expr>),
    /// `(1, "a")`, with at least two values.
    Tuple(Vec<Expr>),
    /// The value with this index of the tuple that the `Unpack` around it takes apart.
    Part(usize),
    /// `[0; 64]`
    Repeat {
        value: Box<Expr>,
        length: Length,
    },
    /// `{"a": 1}`. There are as many keys as values.
    Map {
        keys: Vec<Expr>,
        values: Vec<Expr>,
    },
    /// `base[index]`
    Index {
        base: Box<Expr>,
        index: Box<Expr>,
    },
    /// `value as ty`, or `value.parse::<ty>()`.
    Convert {
        value: Box<Expr>,
        ty: TypeRef,
        is_parse: bool,
    },
    /// `base[start..end]`, where each end is optional. High-level files can add how far
    /// each element is from the next, as in `base[::2]`.
    Slice {
        base: Box<Expr>,
        start: Option<Box<Expr>>,
        end: Option<Box<Expr>>,
        step: Option<Box<Expr>>,
    },
    /// `value if condition else otherwise`
    Conditional {
        condition: Box<Expr>,
        value: Box<Expr>,
        otherwise: Box<Expr>,
    },
    /// `match x: ...` as a value. The body of each case is only an expression.
    Match {
        subject: Box<Expr>,
        cases: Vec<Case>,
        otherwise: Option<Block>,
    },
    /// `0 <= x < 10`, which is true if each comparison with the one before is.
    Chain {
        first: Box<Expr>,
        rest: Vec<(BinaryOp, Expr)>,
    },
    /// `[value for x in items if condition]`, or a map if there is a key.
    Comprehension {
        key: Option<Box<Expr>>,
        value: Box<Expr>,
        /// Never empty. Each runs for every round of the one before.
        clauses: Vec<Clause>,
    },
    /// A call after an expression that is more than one or two names, such as
    /// `grid[0].append(1)`. `Call` stands for all others.
    Method {
        base: Box<Expr>,
        name: Name,
        /// Those that the call gives, as in `rows().first[User]()`.
        types: Vec<TypeRef>,
        args: Vec<Arg>,
    },
}

/// `for x in items if condition`, in a list or map that a loop makes.
#[derive(Debug, Clone, PartialEq)]
pub struct Clause {
    pub name: Name,
    /// As in `Stmt::ForEach`.
    pub second: Option<Name>,
    pub list: Expr,
    /// The end of a range such as `0..10`, whose start is `list`, and whether it belongs to
    /// the range.
    pub end: Option<(Expr, bool)>,
    pub conditions: Vec<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Arg {
    /// The name before the colon in `Point(x: 1)`.
    pub name: Option<Name>,
    pub value: Expr,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TemplatePart {
    Text(String),
    Value(Expr),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Neg,
    Not,
    /// `*p`, what a pointer points to.
    Deref,
    /// `&x`, a pointer to a variable or to a part of one.
    Address,
    /// `~x`, which changes every bit.
    Flip,
    /// `async f(x)`, which runs the call in another thread. The operand is any expression;
    /// type checking accepts calls.
    Async,
    /// `await task`, the result of such a call.
    Await,
}

impl UnaryOp {
    pub fn symbol(self) -> &'static str {
        match self {
            UnaryOp::Neg => "-",
            UnaryOp::Not => "!",
            UnaryOp::Deref => "*",
            UnaryOp::Address => "&",
            UnaryOp::Flip => "~",
            UnaryOp::Async => "async",
            UnaryOp::Await => "await",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    /// Only in high-level files.
    FloorDiv,
    Rem,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
    BitAnd,
    BitOr,
    BitXor,
    ShiftLeft,
    ShiftRight,
    /// `**`, only at the high and medium levels.
    Pow,
}

impl BinaryOp {
    pub fn symbol(self) -> &'static str {
        match self {
            BinaryOp::Add => "+",
            BinaryOp::Pow => "**",
            BinaryOp::BitAnd => "&",
            BinaryOp::BitOr => "|",
            BinaryOp::BitXor => "^",
            BinaryOp::ShiftLeft => "<<",
            BinaryOp::ShiftRight => ">>",
            BinaryOp::Sub => "-",
            BinaryOp::Mul => "*",
            BinaryOp::Div => "/",
            BinaryOp::FloorDiv => "//",
            BinaryOp::Rem => "%",
            BinaryOp::Eq => "==",
            BinaryOp::Ne => "!=",
            BinaryOp::Lt => "<",
            BinaryOp::Le => "<=",
            BinaryOp::Gt => ">",
            BinaryOp::Ge => ">=",
            BinaryOp::And => "&&",
            BinaryOp::Or => "||",
        }
    }
}
