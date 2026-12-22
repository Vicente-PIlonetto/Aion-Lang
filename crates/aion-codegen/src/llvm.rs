use std::fmt::Write;

use aion_diagnostics::{SourceFile, Span};
use aion_sema::hir::{ArithOp, CompareOp, Expr, ExprKind, Program, Type};

/// Declarations of `runtime/aion_rt.c` and of the LLVM intrinsics in use.
const PRELUDE: &str = "\
declare void @aion_rt_print_int(i64)
declare void @aion_rt_print_bool(i32)
declare void @aion_rt_print_string(ptr, i64)
declare void @aion_rt_panic(ptr, i64) noreturn
declare i32 @aion_rt_finish()
declare { i64, i1 } @llvm.sadd.with.overflow.i64(i64, i64)
declare { i64, i1 } @llvm.ssub.with.overflow.i64(i64, i64)
declare { i64, i1 } @llvm.smul.with.overflow.i64(i64, i64)
";

/// Generates an LLVM module for a checked program. The module calls the
/// functions defined in `runtime/aion_rt.c`.
///
/// `source` must be the file `program` came from; panic messages cite it.
pub fn generate(program: &Program, source: &SourceFile) -> String {
    let mut module = Module {
        program,
        source,
        constants: String::new(),
        constant_count: 0,
    };
    let mut functions = String::new();
    for function in &program.functions {
        let symbol = symbol(&function.name);
        let mut body = Body::new(&mut module);
        for expr in &function.body {
            body.expr(expr);
        }
        let code = body.code;
        let _ = write!(
            functions,
            "\ndefine internal void {symbol}() {{\nentry:\n{code}  ret void\n}}\n"
        );
    }
    let main = symbol(&program.functions[program.main.0].name);
    format!(
        "{PRELUDE}\n{}{functions}\n\
         define i32 @main() {{\nentry:\n  call void {main}()\n  \
         %status = call i32 @aion_rt_finish()\n  ret i32 %status\n}}\n",
        module.constants
    )
}

/// The LLVM name of an AION function. The `aion.` prefix keeps it apart from
/// C symbols such as `printf`.
fn symbol(name: &str) -> String {
    format!("@\"aion.{}\"", escape(name.as_bytes()))
}

/// Escapes bytes for use between quotes in LLVM IR.
fn escape(bytes: &[u8]) -> String {
    let mut out = String::new();
    for &byte in bytes {
        match byte {
            b'"' | b'\\' => {}
            b' '..=b'~' => {
                out.push(byte as char);
                continue;
            }
            _ => {}
        }
        let _ = write!(out, "\\{byte:02X}");
    }
    out
}

struct Module<'a> {
    program: &'a Program,
    source: &'a SourceFile,
    constants: String,
    constant_count: usize,
}

impl Module<'_> {
    /// Adds a byte string constant and returns its name.
    fn constant(&mut self, text: &str) -> String {
        let name = format!("@.str.{}", self.constant_count);
        self.constant_count += 1;
        let _ = writeln!(
            self.constants,
            "{name} = private unnamed_addr constant [{} x i8] c\"{}\"",
            text.len(),
            escape(text.as_bytes())
        );
        name
    }
}

/// The result of an expression, as LLVM operands.
enum Value {
    Void,
    /// An `i64` for `int` or an `i1` for `bool`.
    Scalar(String),
    String {
        ptr: String,
        len: usize,
    },
}

impl Value {
    fn scalar(self) -> String {
        match self {
            Value::Scalar(operand) => operand,
            Value::Void | Value::String { .. } => {
                unreachable!("type checking guarantees a scalar here")
            }
        }
    }
}

/// Emits the instructions of one function.
struct Body<'m, 'a> {
    module: &'m mut Module<'a>,
    code: String,
    temporaries: usize,
    labels: usize,
    /// The label of the block being filled, which `phi` needs.
    block: String,
}

impl<'m, 'a> Body<'m, 'a> {
    fn new(module: &'m mut Module<'a>) -> Self {
        Self {
            module,
            code: String::new(),
            temporaries: 0,
            labels: 0,
            block: "entry".to_string(),
        }
    }

    fn line(&mut self, instruction: &str) {
        let _ = writeln!(self.code, "  {instruction}");
    }

    /// Emits an instruction that produces a value and returns its name.
    fn assign(&mut self, instruction: &str) -> String {
        let name = format!("%t{}", self.temporaries);
        self.temporaries += 1;
        self.line(&format!("{name} = {instruction}"));
        name
    }

    fn label(&mut self, purpose: &str) -> String {
        self.labels += 1;
        format!("{purpose}{}", self.labels)
    }

    fn start_block(&mut self, label: String) {
        let _ = writeln!(self.code, "{label}:");
        self.block = label;
    }

    fn expr(&mut self, expr: &Expr) -> Value {
        match &expr.kind {
            ExprKind::Int(value) => Value::Scalar(value.to_string()),
            ExprKind::Bool(value) => Value::Scalar(value.to_string()),
            ExprKind::Str(text) => Value::String {
                ptr: self.module.constant(text),
                len: text.len(),
            },
            ExprKind::Neg(operand) => {
                let operand = self.expr(operand).scalar();
                Value::Scalar(self.checked("ssub", "0", &operand, expr.span))
            }
            ExprKind::Not(operand) => {
                let operand = self.expr(operand).scalar();
                Value::Scalar(self.assign(&format!("xor i1 {operand}, true")))
            }
            ExprKind::Arith(op, lhs, rhs) => {
                let lhs = self.expr(lhs).scalar();
                let rhs = self.expr(rhs).scalar();
                Value::Scalar(match op {
                    ArithOp::Add => self.checked("sadd", &lhs, &rhs, expr.span),
                    ArithOp::Sub => self.checked("ssub", &lhs, &rhs, expr.span),
                    ArithOp::Mul => self.checked("smul", &lhs, &rhs, expr.span),
                    ArithOp::Div => self.divide("sdiv", &lhs, &rhs, expr.span),
                    ArithOp::Rem => self.divide("srem", &lhs, &rhs, expr.span),
                })
            }
            ExprKind::Compare(op, lhs, rhs) => {
                let ty = scalar_type(lhs.ty);
                let lhs = self.expr(lhs).scalar();
                let rhs = self.expr(rhs).scalar();
                let predicate = match op {
                    CompareOp::Eq => "eq",
                    CompareOp::Ne => "ne",
                    CompareOp::Lt => "slt",
                    CompareOp::Le => "sle",
                    CompareOp::Gt => "sgt",
                    CompareOp::Ge => "sge",
                };
                Value::Scalar(self.assign(&format!("icmp {predicate} {ty} {lhs}, {rhs}")))
            }
            ExprKind::And(lhs, rhs) => self.short_circuit(lhs, rhs, false),
            ExprKind::Or(lhs, rhs) => self.short_circuit(lhs, rhs, true),
            ExprKind::Call(id) => {
                let symbol = symbol(&self.module.program.functions[id.0].name);
                self.line(&format!("call void {symbol}()"));
                Value::Void
            }
            ExprKind::Print(arg) => {
                self.print(arg);
                Value::Void
            }
        }
    }

    fn print(&mut self, arg: &Expr) {
        match self.expr(arg) {
            Value::String { ptr, len } => {
                self.line(&format!(
                    "call void @aion_rt_print_string(ptr {ptr}, i64 {len})"
                ));
            }
            Value::Scalar(value) if arg.ty == Type::Bool => {
                let wide = self.assign(&format!("zext i1 {value} to i32"));
                self.line(&format!("call void @aion_rt_print_bool(i32 {wide})"));
            }
            Value::Scalar(value) => {
                self.line(&format!("call void @aion_rt_print_int(i64 {value})"));
            }
            Value::Void => unreachable!("type checking rejects printing `void`"),
        }
    }

    /// Emits `&&` or `||`. `decisive` is the left value that settles the
    /// result without evaluating the right side.
    fn short_circuit(&mut self, lhs: &Expr, rhs: &Expr, decisive: bool) -> Value {
        let lhs = self.expr(lhs).scalar();
        let from_lhs = self.block.clone();
        let right = self.label("rhs");
        let done = self.label("done");
        if decisive {
            self.line(&format!("br i1 {lhs}, label %{done}, label %{right}"));
        } else {
            self.line(&format!("br i1 {lhs}, label %{right}, label %{done}"));
        }

        self.start_block(right);
        let rhs = self.expr(rhs).scalar();
        // Evaluating the right side may itself have started new blocks.
        let from_rhs = self.block.clone();
        self.line(&format!("br label %{done}"));

        self.start_block(done);
        Value::Scalar(self.assign(&format!(
            "phi i1 [ {decisive}, %{from_lhs} ], [ {rhs}, %{from_rhs} ]"
        )))
    }

    /// Emits an operation through an overflow-reporting intrinsic.
    fn checked(&mut self, operation: &str, lhs: &str, rhs: &str, span: Span) -> String {
        let pair = self.assign(&format!(
            "call {{ i64, i1 }} @llvm.{operation}.with.overflow.i64(i64 {lhs}, i64 {rhs})"
        ));
        let overflow = self.assign(&format!("extractvalue {{ i64, i1 }} {pair}, 1"));
        self.panic_if(&overflow, "integer overflow", span);
        self.assign(&format!("extractvalue {{ i64, i1 }} {pair}, 0"))
    }

    /// Emits `sdiv` or `srem`, guarding both cases LLVM leaves undefined.
    fn divide(&mut self, instruction: &str, lhs: &str, rhs: &str, span: Span) -> String {
        let zero = self.assign(&format!("icmp eq i64 {rhs}, 0"));
        self.panic_if(&zero, "division by zero", span);

        let lhs_is_min = self.assign(&format!("icmp eq i64 {lhs}, {}", i64::MIN));
        let rhs_is_minus_one = self.assign(&format!("icmp eq i64 {rhs}, -1"));
        let overflow = self.assign(&format!("and i1 {lhs_is_min}, {rhs_is_minus_one}"));
        self.panic_if(&overflow, "integer overflow", span);

        self.assign(&format!("{instruction} i64 {lhs}, {rhs}"))
    }

    fn panic_if(&mut self, condition: &str, reason: &str, span: Span) {
        let source = self.module.source;
        let at = source.location(span.start);
        let message = format!("{reason} at {}:{}:{}", source.name(), at.line, at.column);
        let constant = self.module.constant(&message);

        let panic = self.label("panic");
        let ok = self.label("ok");
        self.line(&format!("br i1 {condition}, label %{panic}, label %{ok}"));
        self.start_block(panic);
        self.line(&format!(
            "call void @aion_rt_panic(ptr {constant}, i64 {})",
            message.len()
        ));
        self.line("unreachable");
        self.start_block(ok);
    }
}

fn scalar_type(ty: Type) -> &'static str {
    match ty {
        Type::Int => "i64",
        Type::Bool => "i1",
        Type::String | Type::Void => unreachable!("type checking guarantees a scalar here"),
    }
}
