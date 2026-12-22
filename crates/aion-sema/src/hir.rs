//! The checked program. Every name is resolved, every expression has a type,
//! and nothing here depends on a particular backend.

use aion_diagnostics::Span;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Type {
    /// 64-bit signed integer.
    Int,
    Bool,
    String,
    Void,
}

impl std::fmt::Display for Type {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Type::Int => "int",
            Type::Bool => "bool",
            Type::String => "string",
            Type::Void => "void",
        })
    }
}

/// An index into `Program::functions`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FunctionId(pub usize);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    pub functions: Vec<Function>,
    pub main: FunctionId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Function {
    pub name: String,
    /// Every variable of the function. The parameters come first, in order.
    pub locals: Vec<Local>,
    pub param_count: usize,
    pub result: Type,
    /// Every path returns, unless `result` is `Void`. May contain statements
    /// that no path reaches.
    pub body: Vec<Stmt>,
}

/// An index into `Function::locals`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalId(pub usize);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Local {
    pub name: String,
    /// Never `Void`.
    pub ty: Type,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stmt {
    /// Initializes or changes a variable. The types match.
    Store(LocalId, Expr),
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
    },
    /// Runs the body with the variable set to each `int` from `start` up to
    /// `end`, which is left out unless `inclusive`. Both are evaluated once.
    For {
        variable: LocalId,
        start: Expr,
        end: Expr,
        inclusive: bool,
        body: Vec<Stmt>,
    },
    /// Leaves the innermost loop.
    Break,
    /// Starts the next round of the innermost loop.
    Continue,
    Expr(Expr),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expr {
    pub kind: ExprKind,
    pub ty: Type,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExprKind {
    Int(i64),
    Bool(bool),
    Str(String),
    /// The value of a variable, which is always initialized.
    Local(LocalId),
    /// Integer negation. Panics on overflow.
    Neg(Box<Expr>),
    Not(Box<Expr>),
    /// Integer arithmetic. Panics on overflow and on division by zero.
    Arith(ArithOp, Box<Expr>, Box<Expr>),
    /// Both operands are `int`, or both are `bool` for `Eq` and `Ne`.
    Compare(CompareOp, Box<Expr>, Box<Expr>),
    /// Evaluates the right side only when the left side is true.
    And(Box<Expr>, Box<Expr>),
    /// Evaluates the right side only when the left side is false.
    Or(Box<Expr>, Box<Expr>),
    /// The arguments match the parameters and run from left to right.
    Call(FunctionId, Vec<Expr>),
    /// The built-in `print`: writes an `int`, `bool` or `string` and a newline.
    Print(Box<Expr>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArithOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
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
