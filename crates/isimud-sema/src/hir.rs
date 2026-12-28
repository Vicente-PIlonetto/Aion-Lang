//! The checked program. Every name is resolved, every expression has a type,
//! and nothing here depends on a particular backend.

pub use isimud_ast::Linkage;
use isimud_diagnostics::Span;
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Type {
    Int(IntType),
    /// IEEE 754 floating point of 32 or 64 bits.
    Float(u32),
    /// A number of at most 38 digits, with up to 38 of them after the point.
    Decimal,
    Bool,
    /// A character of Unicode. Its values are numbers of 32 bits, also in `ExprKind::Int`.
    Char,
    String,
    /// Copied as a whole, with all its fields.
    Struct(StructId),
    /// Copied as a whole too, which happens only once one of the copies changes.
    List(ListId),
    /// An object, which the variables that have it share. Kept as a list with the struct of
    /// its fields alone, whose element tells the class it was made of.
    Class(StructId),
    /// An object, or null.
    Optional(StructId),
    /// Copied like a list.
    Map(MapId),
    /// The address of a value, or null. Only leads to numbers, `Bool`, pointers and structs
    /// of them.
    Pointer(PointerId),
    /// Values of the types that a pointer can lead to, side by side. Copied as a whole.
    Array(ArrayId),
    /// The address of the first of such values and how many there are.
    View(ViewId),
    /// A pointer or view that frees what it leads to. Moved, and never copied.
    Owner(Held),
    /// A pointer or view to what something else owns, and whether it can change that.
    Loan(Held, bool),
    /// The address of a function that is called as in C, or null.
    Function(CallableId),
    /// Any error, together with its type. Programs cannot name it.
    Error,
    /// A value of any type but `Void`, together with its type. Kept like an error, as a list
    /// with that value alone.
    Any,
    /// A value of any type that has an interface, kept as in `Any`.
    Interface(InterfaceId),
    /// A function with copies of the variables it uses, kept as in `Any`. `Function` only is the
    /// address of one, as C has.
    Closure(CallableId),
    /// A `Task`, `Shared` or `Channel`, which threads share.
    Sync(SyncId),
    Void,
}

/// What an owner or a loan is like.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Held {
    One(PointerId),
    Many(ViewId),
}

impl Held {
    /// The pointer or view that leads to the same.
    pub fn like(self) -> Type {
        match self {
            Held::One(id) => Type::Pointer(id),
            Held::Many(id) => Type::View(id),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IntType {
    /// 8, 16, 32, 64 or 128.
    pub bits: u32,
    pub signed: bool,
}

impl IntType {
    pub fn min(self) -> i128 {
        if self.signed {
            i128::MIN >> (128 - self.bits)
        } else {
            0
        }
    }

    pub fn max(self) -> u128 {
        let value_bits = if self.signed {
            self.bits - 1
        } else {
            self.bits
        };
        u128::MAX >> (128 - value_bits)
    }
}

/// One of the interfaces of the program. What is left of them are functions that find out
/// the type of the value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InterfaceId(pub usize);

impl Type {
    /// Whether its values are kept together with a type of their own.
    pub fn is_boxed(self) -> bool {
        matches!(self, Type::Any | Type::Interface(_) | Type::Closure(_))
    }

    /// What an owner or loan is like, or `None` for other types.
    pub fn held(self) -> Option<Held> {
        match self {
            Type::Owner(held) | Type::Loan(held, _) => Some(held),
            _ => None,
        }
    }

    /// The type of integers when nothing else decides: 64 bits, signed.
    pub const INT: Type = Type::signed(64);

    /// The same for numbers with a fraction.
    pub const FLOAT: Type = Type::Float(64);

    pub const fn signed(bits: u32) -> Type {
        Type::Int(IntType { bits, signed: true })
    }

    pub const fn unsigned(bits: u32) -> Type {
        Type::Int(IntType {
            bits,
            signed: false,
        })
    }

    pub fn from_name(name: &str) -> Option<Type> {
        Some(match name {
            "int" | "i64" => Type::INT,
            "i8" => Type::signed(8),
            "i16" => Type::signed(16),
            "i32" => Type::signed(32),
            "i128" => Type::signed(128),
            "uint" | "u64" => Type::unsigned(64),
            "u8" => Type::unsigned(8),
            "u16" => Type::unsigned(16),
            "u32" => Type::unsigned(32),
            "u128" => Type::unsigned(128),
            "f32" => Type::Float(32),
            "float" | "f64" => Type::FLOAT,
            "decimal" => Type::Decimal,
            "bool" => Type::Bool,
            "string" => Type::String,
            "char" => Type::Char,
            "void" => Type::Void,
            "any" => Type::Any,
            _ => return None,
        })
    }

    pub fn is_number(self) -> bool {
        matches!(self, Type::Int(_) | Type::Float(_) | Type::Decimal)
    }
}

impl IntType {
    /// The name that tells the size, as in `i64` for `int`.
    pub fn sized_name(self) -> String {
        format!("{}{}", if self.signed { 'i' } else { 'u' }, self.bits)
    }
}

impl std::fmt::Display for IntType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match (self.bits, self.signed) {
            (64, true) => f.write_str("int"),
            (64, false) => f.write_str("uint"),
            (bits, true) => write!(f, "i{bits}"),
            (bits, false) => write!(f, "u{bits}"),
        }
    }
}

/// An index into `Program::structs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StructId(pub usize);

/// An index into `Program::lists`. Each type of element has a single one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ListId(pub usize);

/// An index into `Program::maps`. Each pair of types has a single one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MapId(pub usize);

/// What the functions of `std.memory` do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Memory {
    Alloc,
    TryAlloc,
    Free,
    Resize,
    Copy,
    SizeOf,
    /// Reads a value from a device, exactly once and in order with other such accesses.
    ReadVolatile,
    /// Writes one the same way.
    WriteVolatile,
    /// Makes the owner of so many values, all zero.
    Own,
    /// Makes the owner of a value.
    New,
    /// Takes an owner from an address, where nothing is left.
    TakeOut,
    /// Gives the pointer of an owner, which owns nothing anymore.
    Release,
    /// Makes an owner from a pointer and a count.
    Adopt,
    /// Frees what an owner has.
    FreeOwner,
    /// Makes room for more or fewer values of an owner.
    ResizeOwner,
}

/// An index into `Program::pointers`. Each type pointed to has a single one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PointerId(pub usize);

/// An index into `Program::pointers`. Each type pointed to has a single one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CallableId(pub usize);

/// An index into `Program::pointers`. Each type pointed to has a single one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ArrayId(pub usize);

/// An index into `Program::pointers`. Each type pointed to has a single one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ViewId(pub usize);

/// The `drop` of a class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Drop {
    pub function: FunctionId,
    /// How many classes the class that declares it extends, through others. It only runs if
    /// more than that many were `Finished`.
    pub depth: usize,
}

/// A struct, or an enum in the form of one. It contains itself only through lists.
#[derive(Debug, Clone, PartialEq)]
pub struct Struct {
    /// The type of each field, in order. Never empty.
    pub fields: Vec<Type>,
    /// How to write its values: once for a struct, and once for each variant of an enum,
    /// in the order of the numbers in the first field.
    pub shapes: Vec<Shape>,
    pub is_enum: bool,
    /// Whether it is a tuple, whose fields have no names.
    pub is_tuple: bool,
    /// Whether it holds the fields of objects, each of which only equals itself.
    pub is_class: bool,
    /// Whether it is a tuple whose values can be compared with `<`.
    pub is_ordered: bool,
    /// What to call before an object of this class is freed, in this order.
    pub drops: Vec<Drop>,
    /// Whether an object of this class can lead back to itself.
    pub is_cyclic: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    pub name: String,
    /// The index and the name of each field.
    pub fields: Vec<(usize, String)>,
}

/// An index into `Program::functions`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FunctionId(pub usize);

/// A language that runs in a process of its own, whose modules programs can import.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Guest {
    Python,
    JavaScript,
}

impl Guest {
    pub const ALL: [Self; 2] = [Self::Python, Self::JavaScript];

    /// The language whose modules have paths that start with this name.
    pub fn of_import(first: &str) -> Option<Self> {
        let mut all = Self::ALL.into_iter();
        all.find(|language| language.first() == first)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Python => "Python",
            Self::JavaScript => "JavaScript",
        }
    }

    /// The first part of the path of its modules.
    pub fn first(self) -> &'static str {
        match self {
            Self::Python => "python",
            Self::JavaScript => "javascript",
        }
    }

    /// The module with what the compiler calls for it.
    pub fn library(self) -> &'static str {
        match self {
            Self::Python => "std.python",
            Self::JavaScript => "std.javascript",
        }
    }

    /// How programs write the type of its values.
    pub fn object(self) -> &'static str {
        match self {
            Self::Python => "python.Object",
            Self::JavaScript => "javascript.Object",
        }
    }

    /// What is between the parts of the name of a module there.
    pub fn separator(self) -> &'static str {
        match self {
            Self::Python => ".",
            Self::JavaScript => "/",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    /// The name of each module. The first is the one with `main`.
    pub modules: Vec<String>,
    /// Which modules name numbers by their size, as in `i64` for `int`.
    pub names_sizes: Vec<bool>,
    /// In which modules a variable lasts until the end of the function, whatever block it is
    /// in.
    pub keeps_variables: Vec<bool>,
    pub structs: Vec<Struct>,
    /// The type of the elements of each type of list. Never `Void`.
    pub lists: Vec<Type>,
    /// The types of the keys and values of each type of map. Keys are integers, `Bool`
    /// or `String`.
    pub maps: Vec<(Type, Type)>,
    /// What each type of pointer leads to.
    pub pointers: Vec<Type>,
    /// The type of the elements of each type of array and how many it has, at least one.
    /// There is a type of list with the same elements for each.
    pub arrays: Vec<(Type, u64)>,
    /// The type of the elements of each type of view, which also has a type of list.
    pub views: Vec<Type>,
    /// The kind of each type of handle and the type of its value, which is only `Void` for
    /// tasks. There is a type of list with that value as its element for all others.
    pub syncs: Vec<(SyncKind, Type)>,
    /// The types of the parameters and result of each type of pointer to a function.
    pub callables: Vec<(Vec<Type>, Type)>,
    /// The variables outside functions.
    pub globals: Vec<Global>,
    /// The functions that give those their first values, in the order in which they run
    /// before `main`.
    pub starts: Vec<FunctionId>,
    pub functions: Vec<Function>,
    /// Those that only ran while compiling, so that the program does not need them.
    pub left_out: BTreeSet<FunctionId>,
    /// Only absent from what is not a program of its own.
    pub main: Option<FunctionId>,
    /// If there are any, the program runs the one with the number that it is given.
    pub tests: Vec<FunctionId>,
    /// The classes of the values of each language that the program uses.
    pub guests: [Option<StructId>; Guest::ALL.len()],
}

#[derive(Debug, Clone, PartialEq)]
pub struct Global {
    /// The index of the module it is in.
    pub module: usize,
    pub name: String,
    pub is_mutable: bool,
    /// Known while compiling: a literal, `Null`, `Bytes`, `FunctionAddress`, one of these
    /// converted to a pointer, or an `Array`, `Repeat` or `Struct` of them. `None` if the
    /// program gives it a value while it runs, before anything reads it.
    pub value: Option<Expr>,
    pub ty: Type,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Function {
    /// The index of the module it is in. All its spans refer to that file.
    pub module: usize,
    pub name: String,
    /// The number of this version, if the function takes values of any type and
    /// so has one version for each combination of types it is called with.
    pub version: Option<usize>,
    /// The variable that keeps a result while the `last` of a `Finally` runs. Only in
    /// functions that have both.
    pub kept_result: Option<LocalId>,
    /// Where the name is declared.
    pub name_span: Span,
    /// Every variable of the function. The parameters come first, in order.
    pub locals: Vec<Local>,
    pub param_count: usize,
    pub result: Type,
    /// Whether it can end with an error instead of a result.
    pub throws: bool,
    /// Whether the runtime defines it, so that its body means nothing.
    pub is_native: bool,
    /// How it is called. The types of one that is not of Isimud have the same meaning in C.
    pub linkage: Linkage,
    /// Whether C can find it by its name.
    pub is_exported: bool,
    /// The section of the executable it goes in, if not the usual one.
    pub section: Option<String>,
    /// Every path returns, unless `result` is `Void`. May contain statements
    /// that no path reaches.
    pub body: Vec<Stmt>,
}

/// An index into `Function::locals`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalId(pub usize);

#[derive(Debug, Clone, PartialEq)]
pub struct Local {
    pub name: String,
    /// Never `Void`.
    pub ty: Type,
    /// The index of the variable outside functions that this stands for, if any. If that one
    /// has a value known while compiling, this holds its address, and nothing stores to it.
    pub global: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    /// Initializes or changes a variable, or only the part of it that `path`
    /// leads to. The types match. The value is evaluated before the path.
    Store {
        local: LocalId,
        path: Vec<Step>,
        value: Expr,
    },
    /// Evaluates all values, in order, and then stores each as `Store` does.
    StoreAll(Vec<(LocalId, Vec<Step>, Expr)>),
    /// Adds a value to the end of the list that `path` leads to. The value is
    /// evaluated before the path.
    Append {
        local: LocalId,
        path: Vec<Step>,
        value: Expr,
    },
    Return(Option<Expr>),
    /// Runs the body of the first condition that is true, else `otherwise`.
    If {
        branches: Vec<(Expr, Vec<Stmt>)>,
        otherwise: Vec<Stmt>,
    },
    /// Repeats while the condition, if there is one, is true.
    Loop {
        condition: Option<Expr>,
        body: Vec<Stmt>,
        /// Runs after each round, also after one that `continue` ended. A `Break` in it
        /// leaves the loop.
        step: Vec<Stmt>,
    },
    /// Runs the body with the variable set to each integer from `start` up to
    /// `end`, which is left out unless `inclusive`. Both are evaluated once
    /// and have the type of the variable.
    For {
        variable: LocalId,
        start: Expr,
        end: Expr,
        inclusive: bool,
        body: Vec<Stmt>,
    },
    /// Ends the innermost `Try` around it, or else the function, with an error: a
    /// `String`, an `Error`, or a list whose only element is a struct or enum.
    Throw(Expr),
    /// The same with the error in a variable, which no handler of its `Try` was for.
    PassOn(LocalId),
    /// Runs the body. If something in it ends with an error, that becomes the value
    /// of the variable, an `Error`, and the handler runs.
    Try {
        body: Vec<Stmt>,
        error: LocalId,
        /// The types of errors that the handler is for, in lists as `Throw` has them. It
        /// passes the others on. `None` if it handles all.
        handled: Option<Vec<ListId>>,
        handler: Vec<Stmt>,
    },
    /// Runs the body and then `last`, also if the body is left by an error, `return`,
    /// `break` or `continue`, which goes on afterwards. Nothing but an error leaves
    /// `last` early, and it replaces what was going on. An error that waits for `last`
    /// is kept in the variable, an `Error`.
    Finally {
        body: Vec<Stmt>,
        error: LocalId,
        last: Vec<Stmt>,
    },
    /// A variable that has no value yet. Nothing reads it before it gets one, except
    /// through its address, where it is zero.
    Declare(LocalId),
    /// Does nothing. What follows is from this place in the file, which debuggers show.
    At(Span),
    /// Runs statements in order.
    Block(Vec<Stmt>),
    /// Releases what variables of a block have, as it ended. Some may never have had a
    /// value.
    Release(std::ops::Range<usize>),
    /// How many classes have finished their part of the object in a variable, from the one
    /// that extends no other. If it is freed before all have (`None`), the `drop` of the
    /// others does not run.
    Finished(LocalId, Option<usize>),
    /// Leaves a loop: the innermost one for 0, the one around that for 1, and so on.
    Break(usize),
    /// Goes on with the next round of a loop, counted in the same way.
    Continue(usize),
    Expr(Expr),
}

/// How to get from a value to a part of it.
#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    /// The field of a struct with this index.
    Field(usize),
    /// An element of a list, or the value so many places after a pointer.
    Index(Index),
    /// To what a pointer leads to, which panics at this place if it is null, or to the
    /// fields of an object.
    Deref(Span),
    /// The value of a map for this key. Panics if there is none, except in the last step
    /// of a `Store`, which then adds the key.
    Key(Expr),
}

impl Step {
    /// The expression that has to be evaluated to take it.
    pub fn expr(&self) -> Option<&Expr> {
        match self {
            Step::Field(_) | Step::Deref(_) => None,
            Step::Index(index) => Some(&index.value),
            Step::Key(key) => Some(key),
        }
    }
}

/// The place of an element in a list, which panics if there is none, or after a pointer,
/// which only panics if it is null.
#[derive(Debug, Clone, PartialEq)]
pub struct Index {
    /// An integer of any type.
    pub value: Box<Expr>,
    /// Whether a negative value counts from the end.
    pub from_end: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Expr {
    pub kind: ExprKind,
    pub ty: Type,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExprKind {
    /// Within the range of the expression's integer type. The largest values of `u128`
    /// do not fit here, and stand as the negative number with the same bits.
    Int(i128),
    Float(f64),
    /// The digits of a `decimal` as a whole number, and how many of them come after the point.
    Decimal(i128, u32),
    Bool(bool),
    Str(String),
    /// The value of a variable, which is always initialized.
    Local(LocalId),
    /// Runs statements, which never leave it, and then gives a value.
    Do(Vec<Stmt>, Box<Expr>),
    /// Takes the value out of a variable, which nothing reads afterwards.
    Take(LocalId),
    /// What an owner or a loan leads to, as a pointer, a view or another loan. An owner keeps it, and
    /// is always a variable or a part of one.
    Lend(Box<Expr>),
    /// Negates a signed integer, which panics on overflow, or a `float`.
    Neg(Box<Expr>),
    Not(Box<Expr>),
    /// Arithmetic on two numbers of the same type. For integers it panics on
    /// overflow and on division by zero; `float` follows IEEE 754.
    Arith(ArithOp, Box<Expr>, Box<Expr>),
    /// Divides two numbers, whose types may differ, as 64-bit `float`. Panics if the right
    /// one is an integer and zero.
    Quotient(Box<Expr>, Box<Expr>),
    /// Both operands have the same type: a number, or any type for `Eq` and
    /// `Ne`. Structs are equal if all their fields are.
    Compare(CompareOp, Box<Expr>, Box<Expr>),
    /// Evaluates the right side only when the left side is true.
    And(Box<Expr>, Box<Expr>),
    /// Evaluates the right side only when the left side is false.
    Or(Box<Expr>, Box<Expr>),
    /// The arguments match the parameters and run from left to right.
    Call(FunctionId, Vec<Expr>),
    /// Calls a function in another thread, with copies of the arguments.
    Async(FunctionId, Vec<Expr>),
    /// Does something with a handle, which is the first of these but for `New`.
    Sync(SyncOp, Vec<Expr>),
    /// Waits for a value from a channel and gives it to a variable. False if the channel is
    /// closed and has no more.
    Next(LocalId, Box<Expr>),
    /// Calls what a pointer leads to. Panics if it is null.
    CallPointer(Box<Expr>, Vec<Expr>),
    /// The address of a function that is called as in C.
    FunctionAddress(FunctionId),
    /// Creates a struct from values for its fields, by index, each at most once.
    /// They run in this order, which may differ from that of the fields. Fields
    /// without a value are zero, which for strings means that there is none.
    Struct(Vec<(usize, Expr)>),
    /// The field of a struct with this index.
    Field(Box<Expr>, usize),
    /// Creates a list from values of the type of its elements.
    List(Vec<Expr>),
    /// Creates an array from a value for each element.
    Array(Vec<Expr>),
    /// An array with this value for all elements.
    Repeat(Box<Expr>),
    /// A view of bytes that the program itself holds.
    Bytes(Vec<u8>),
    /// A view of the elements from one position up to another, which panics if they are
    /// outside. The first part is a view, or a pointer to the first element of an array
    /// with this length. With neither, `end` is given and only its order is checked.
    View {
        base: Box<Expr>,
        length: Option<u64>,
        start: Option<Index>,
        end: Option<Index>,
    },
    /// An element of a list, an array or a view, a character of a string, or the value so many places after a pointer.
    Element(Box<Expr>, Index),
    /// The pointer that leads to nothing.
    Null,
    /// What a pointer leads to, or the fields of an object. Panics if a pointer is null.
    Deref(Box<Expr>),
    /// A pointer to a variable or to the part of it that `path` leads to.
    Address(LocalId, Vec<Step>),
    /// A function of `std.memory`, for values of this type.
    Memory(Memory, Type, Vec<Expr>),
    /// Instructions of the processor.
    Asm(Asm),
    /// A pointer moved by so many values, backwards if the last part is true.
    Offset(Box<Expr>, Index, bool),
    /// A value put in an `any`, given as a list with it alone. Also an object as one of a
    /// class that its own extends, or as a value of an interface.
    ToAny(Box<Expr>),
    /// The object that an `Optional` has. Panics at the place of the expression if it is null.
    NotNull(Box<Expr>),
    /// Whether the error or `any` in a variable is the element of a list of this type.
    IsError(LocalId, ListId),
    /// The value in an error or `any`, after `IsError` told that it has this type.
    ErrorValue(LocalId),
    /// The address of what the runtime knows about the elements of a type of list, as an `int`.
    Described(ListId),
    /// Creates a map from keys and values. Of two equal keys, the last value stays.
    Map(Vec<(Expr, Expr)>),
    /// The value of a map for a key. Panics if there is none.
    AtKey(Box<Expr>, Box<Expr>),
    /// Whether a map has a key.
    HasKey(Box<Expr>, Box<Expr>),
    /// The value of a map for a key, or else another one, which is always evaluated.
    Get {
        map: Box<Expr>,
        key: Box<Expr>,
        otherwise: Box<Expr>,
    },
    /// A list with the keys or the values of a map.
    Entries(Box<Expr>, MapPart),
    /// A new list with the elements from one position up to another, or that part of a string. At the high level
    /// positions outside the list stand for its ends, elsewhere they panic.
    Slice {
        list: Box<Expr>,
        start: Option<Index>,
        end: Option<Index>,
    },
    /// The position in a list of the only element of another list of the same type,
    /// or -1.
    Find(Box<Expr>, Box<Expr>),
    /// Changes the list that `path` leads to. The indexes of the path are evaluated
    /// first. The type is that of the elements for `Pop`, else `void`.
    Change {
        local: LocalId,
        path: Vec<Step>,
        change: Box<ListChange>,
    },
    /// How many elements a list, an array or a view has, keys a map, or characters a string.
    Length(Box<Expr>),
    /// Changes the type of a pointer, or converts between one and its address, a `u64`.
    /// Otherwise converts a string to the number it holds, which can fail, or a number to the expression's type. Fractions are cut off when
    /// converting to an integer. Panics if the result does not fit.
    Convert(Box<Expr>),
    /// The text of a value of any type but `Void`, as `print` writes it.
    ToString(Box<Expr>),
    /// A list with the elements of another one so many times, an `int`. None if it is negative.
    Times(Box<Expr>, Box<Expr>),
    /// Joins two or more strings, or two lists of the same type.
    Concat(Vec<Expr>),
    /// The built-in functions `print` and `println`: writes a number, `bool` or
    /// `string` if there is one, and ends the line if the second part is true.
    Print(Option<Box<Expr>>, bool),
    /// Panics if the condition is false. The text, which is only evaluated then, follows the
    /// source of the condition in the message.
    Assert(Box<Expr>, Option<Box<Expr>>),
}

/// Instructions, and the registers that hold values before and after them. All names are
/// of lowercase letters and digits.
#[derive(Debug, Clone, PartialEq)]
pub struct Asm {
    pub text: String,
    /// The register with the result, unless the type is `void`.
    pub output: Option<String>,
    pub inputs: Vec<(String, Expr)>,
    /// Registers that have other values afterwards.
    pub changes: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapPart {
    Keys,
    Values,
}

/// An index into `Program::syncs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SyncId(pub usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SyncKind {
    /// A call that runs in another thread.
    Task,
    /// A value that one thread uses at a time.
    Shared,
    /// Takes values from one thread to another, in order.
    Channel,
}

impl SyncKind {
    pub fn name(self) -> &'static str {
        match self {
            SyncKind::Task => "Task",
            SyncKind::Shared => "Shared",
            SyncKind::Channel => "Channel",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncOp {
    /// Makes the `Shared` with a value, or a `Channel` with room for so many values, or any
    /// number without an operand.
    New,
    /// Waits for a task and gives its result, or fails with its error.
    Await,
    /// Gives a copy of the value.
    Get,
    Set,
    /// Waits until no other thread has the value and takes it.
    Lock,
    /// Puts the value back that `Lock` took.
    Unlock,
    /// Waits while the channel is full. Panics if it is closed.
    Send,
    /// Waits for a value. Fails if the channel is closed and has none.
    Receive,
    Close,
}

/// How to change a list or, with `RemoveKey` and `Clear`, a map.
#[derive(Debug, Clone, PartialEq)]
pub enum ListChange {
    /// Puts a value before the element at a position, or at the end.
    Insert(Index, Expr),
    /// Removes and gives an element, by default the last one.
    Pop(Option<Index>),
    /// Removes the first element that is equal to the only one of this list. Panics
    /// if there is none.
    Remove(Expr),
    /// Removes a key of a map and its value. Panics if there is none.
    RemoveKey(Expr),
    /// Sorts numbers or strings.
    Sort,
    Reverse,
    Clear,
}

impl Program {
    /// Whether several threads can run. All that they need has one of these types.
    pub fn has_threads(&self) -> bool {
        !self.syncs.is_empty()
    }
}

impl Stmt {
    /// The expressions directly inside this statement.
    pub fn exprs(&self) -> Vec<&Expr> {
        match self {
            Stmt::Store { path, value, .. } | Stmt::Append { path, value, .. } => {
                let steps = path.iter().filter_map(Step::expr);
                std::iter::once(value).chain(steps).collect()
            }
            Stmt::StoreAll(stores) => {
                let mut found: Vec<_> = stores.iter().map(|(_, _, value)| value).collect();
                for (_, path, _) in stores {
                    found.extend(path.iter().filter_map(Step::expr));
                }
                found
            }
            Stmt::Return(value) => value.iter().collect(),
            Stmt::If { branches, .. } => branches.iter().map(|(condition, _)| condition).collect(),
            Stmt::Loop { condition, .. } => condition.iter().collect(),
            Stmt::For { start, end, .. } => vec![start, end],
            Stmt::Throw(value) | Stmt::Expr(value) => vec![value],
            Stmt::Try { .. }
            | Stmt::Finally { .. }
            | Stmt::Block(_)
            | Stmt::At(_)
            | Stmt::PassOn(_)
            | Stmt::Declare(_)
            | Stmt::Release(_)
            | Stmt::Finished(..)
            | Stmt::Break(_)
            | Stmt::Continue(_) => Vec::new(),
        }
    }

    /// The blocks directly inside this statement.
    pub fn blocks(&self) -> Vec<&[Stmt]> {
        match self {
            Stmt::If {
                branches,
                otherwise,
            } => {
                let bodies = branches.iter().map(|(_, body)| body.as_slice());
                bodies.chain([otherwise.as_slice()]).collect()
            }
            Stmt::Loop { body, step, .. } => vec![body, step],
            Stmt::For { body, .. } | Stmt::Block(body) => vec![body],
            Stmt::Try { body, handler, .. } => vec![body, handler],
            Stmt::Finally { body, last, .. } => vec![body, last],
            _ => Vec::new(),
        }
    }
}

impl Stmt {
    /// Visits every expression in this statement, however deep.
    pub fn visit(&self, visit: &mut dyn FnMut(&Expr)) {
        for expr in self.exprs() {
            expr.visit(visit);
        }
        for statement in self.blocks().into_iter().flatten() {
            statement.visit(visit);
        }
    }
}

impl Expr {
    /// Visits this expression and all inside it.
    pub fn visit(&self, visit: &mut dyn FnMut(&Expr)) {
        visit(self);
        if let ExprKind::Do(statements, _) = &self.kind {
            for statement in statements {
                statement.visit(visit);
            }
        }
        for child in self.children() {
            child.visit(visit);
        }
    }

    /// The expressions directly inside this one, in the order they run.
    /// Those in the statements of `Do` are not among them.
    pub fn children(&self) -> Vec<&Expr> {
        match &self.kind {
            ExprKind::Int(_)
            | ExprKind::Float(_)
            | ExprKind::Decimal(..)
            | ExprKind::Bool(_)
            | ExprKind::Str(_)
            | ExprKind::Bytes(_)
            | ExprKind::FunctionAddress(_)
            | ExprKind::Null
            | ExprKind::Local(_)
            | ExprKind::IsError(..)
            | ExprKind::ErrorValue(_)
            | ExprKind::Described(_)
            | ExprKind::Take(_)
            | ExprKind::Print(None, _) => Vec::new(),
            ExprKind::Neg(operand)
            | ExprKind::Not(operand)
            | ExprKind::Repeat(operand)
            | ExprKind::Deref(operand)
            | ExprKind::Lend(operand)
            | ExprKind::Field(operand, _)
            | ExprKind::Length(operand)
            | ExprKind::Entries(operand, _)
            | ExprKind::Convert(operand)
            | ExprKind::ToString(operand)
            | ExprKind::ToAny(operand)
            | ExprKind::NotNull(operand)
            | ExprKind::Next(_, operand)
            | ExprKind::Do(_, operand)
            | ExprKind::Print(Some(operand), _) => vec![operand],
            ExprKind::Arith(_, lhs, rhs)
            | ExprKind::Quotient(lhs, rhs)
            | ExprKind::Times(lhs, rhs)
            | ExprKind::Compare(_, lhs, rhs)
            | ExprKind::And(lhs, rhs)
            | ExprKind::Or(lhs, rhs)
            | ExprKind::AtKey(lhs, rhs)
            | ExprKind::HasKey(lhs, rhs)
            | ExprKind::Find(lhs, rhs) => vec![lhs, rhs],
            ExprKind::Get {
                map,
                key,
                otherwise,
            } => vec![map, key, otherwise],
            ExprKind::Map(pairs) => pairs.iter().flat_map(|(key, value)| [key, value]).collect(),
            ExprKind::CallPointer(function, values) => {
                std::iter::once(&**function).chain(values).collect()
            }
            ExprKind::Address(_, path) => path.iter().filter_map(Step::expr).collect(),
            ExprKind::Element(base, index) | ExprKind::Offset(base, index, _) => {
                vec![base, &index.value]
            }
            ExprKind::Slice {
                list, start, end, ..
            }
            | ExprKind::View {
                base: list,
                start,
                end,
                ..
            } => {
                let ends = [start, end].into_iter().flatten();
                let mut children = vec![&**list];
                children.extend(ends.map(|end| &*end.value));
                children
            }
            ExprKind::Assert(condition, detail) => std::iter::once(&**condition)
                .chain(detail.as_deref())
                .collect(),
            ExprKind::Asm(asm) => asm.inputs.iter().map(|(_, value)| value).collect(),
            ExprKind::Struct(fields) => fields.iter().map(|(_, value)| value).collect(),
            ExprKind::Call(_, values)
            | ExprKind::Async(_, values)
            | ExprKind::Sync(_, values)
            | ExprKind::Memory(_, _, values)
            | ExprKind::List(values)
            | ExprKind::Array(values)
            | ExprKind::Concat(values) => values.iter().collect(),
            ExprKind::Change { path, change, .. } => {
                let mut children: Vec<_> = path.iter().filter_map(Step::expr).collect();
                match &**change {
                    ListChange::Insert(index, value) => children.extend([&*index.value, value]),
                    ListChange::Pop(Some(index)) => children.push(&index.value),
                    ListChange::Remove(value) | ListChange::RemoveKey(value) => {
                        children.push(value)
                    }
                    ListChange::Pop(None)
                    | ListChange::Sort
                    | ListChange::Reverse
                    | ListChange::Clear => {}
                }
                children
            }
        }
    }

    /// Whether evaluating this changes a variable.
    pub fn has_change(&self) -> bool {
        matches!(
            self.kind,
            ExprKind::Change { .. } | ExprKind::Do(..) | ExprKind::Next(..)
        ) || self.children().into_iter().any(Expr::has_change)
    }

    /// Whether evaluating this calls a function, which can change what a pointer leads to
    /// and variables whose address was taken. So does the `drop` of an object made here.
    pub fn has_call(&self) -> bool {
        matches!(
            self.kind,
            ExprKind::Call(..)
                | ExprKind::CallPointer(..)
                | ExprKind::Asm(_)
                | ExprKind::ToAny(_)
                | ExprKind::Async(..)
                | ExprKind::Sync(..)
                | ExprKind::Next(..)
                | ExprKind::Do(..)
        ) || self.children().into_iter().any(Expr::has_call)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArithOp {
    Add,
    Sub,
    Mul,
    /// Cuts off the fraction of an integer.
    Div,
    /// The remainder of `Div`, with the sign of the left side.
    Rem,
    /// Rounds down, also for `float`.
    FloorDiv,
    /// The remainder of `FloorDiv`, with the sign of the right side.
    FloorRem,
    BitAnd,
    BitOr,
    BitXor,
    /// Drops the bits that leave the number. Shifts panic if the right side is negative or
    /// not smaller than the number of bits.
    ShiftLeft,
    /// Keeps the sign of a signed integer.
    ShiftRight,
    /// Of `int` or `float`. Panics if the right side is a negative integer.
    Pow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompareOp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}
