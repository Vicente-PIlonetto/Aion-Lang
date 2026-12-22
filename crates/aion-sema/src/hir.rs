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
    pub body: Vec<Expr>,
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
    Call(FunctionId),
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
