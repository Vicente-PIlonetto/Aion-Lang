use std::fmt::Write;

use aion_diagnostics::{SourceFile, Span};
use aion_sema::hir::{ArithOp, CompareOp, Expr, ExprKind, Function, LocalId, Program, Stmt, Type};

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
        functions.push_str(&define(&mut module, function));
    }
    let main = symbol(&program.functions[program.main.0].name);
    format!(
        "{PRELUDE}\n{}{functions}\n\
         define i32 @main() {{\nentry:\n  call void {main}()\n  \
         %status = call i32 @aion_rt_finish()\n  ret i32 %status\n}}\n",
        module.constants
    )
}

fn define(module: &mut Module, function: &Function) -> String {
    let mut body = Body::new(module);
    // Variables live in stack slots, which LLVM turns into registers when it
    // optimizes. All are reserved on entry, so none is reserved repeatedly.
    for (index, local) in function.locals.iter().enumerate() {
        body.line(&format!("%v{index} = alloca {}", llvm_type(local.ty)));
    }
    let mut params = Vec::new();
    for (index, param) in function.locals[..function.param_count].iter().enumerate() {
        let ty = llvm_type(param.ty);
        params.push(format!("{ty} %p{index}"));
        body.line(&format!("store {ty} %p{index}, ptr %v{index}"));
    }

    body.statements(&function.body);
    if !body.terminated {
        // Type checking guarantees that only `void` functions end this way.
        body.line("ret void");
    }
    format!(
        "\ndefine internal {} {}({}) {{\nentry:\n{}}}\n",
        llvm_type(function.result),
        symbol(&function.name),
        params.join(", "),
        body.code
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

/// Emits the instructions of one function.
struct Body<'m, 'a> {
    module: &'m mut Module<'a>,
    code: String,
    temporaries: usize,
    labels: usize,
    /// The label of the block being filled, which `phi` needs.
    block: String,
    /// Whether that block already ended. Nothing may be added to it then.
    terminated: bool,
    /// The loops around the current statement, innermost last.
    loops: Vec<LoopLabels>,
}

struct LoopLabels {
    next: String,
    end: String,
    has_break: bool,
}

impl<'m, 'a> Body<'m, 'a> {
    fn new(module: &'m mut Module<'a>) -> Self {
        Self {
            module,
            code: String::new(),
            temporaries: 0,
            labels: 0,
            block: "entry".to_string(),
            terminated: false,
            loops: Vec::new(),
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
        self.terminated = false;
    }

    /// Emits statements up to the first that no path reaches.
    fn statements(&mut self, statements: &[Stmt]) {
        for statement in statements {
            if self.terminated {
                return;
            }
            self.statement(statement);
        }
    }

    fn jump(&mut self, label: &str) {
        if !self.terminated {
            self.line(&format!("br label %{label}"));
            self.terminated = true;
        }
    }

    fn if_statement(&mut self, branches: &[(Expr, Vec<Stmt>)], otherwise: &[Stmt]) {
        let end = self.label("endif");
        let mut reaches_end = false;
        for (condition, body) in branches {
            let condition = self.value(condition);
            let then = self.label("then");
            let next = self.label("else");
            self.line(&format!("br i1 {condition}, label %{then}, label %{next}"));

            self.start_block(then);
            self.statements(body);
            reaches_end |= !self.terminated;
            self.jump(&end);
            self.start_block(next);
        }
        self.statements(otherwise);
        reaches_end |= !self.terminated;
        self.jump(&end);
        if reaches_end {
            self.start_block(end);
        }
    }

    fn loop_statement(&mut self, condition: Option<&Expr>, body: &[Stmt]) {
        let next = self.label("loop");
        let end = self.label("endloop");
        self.jump(&next);
        self.start_block(next.clone());
        if let Some(condition) = condition {
            let condition = self.value(condition);
            let inside = self.label("body");
            self.line(&format!("br i1 {condition}, label %{inside}, label %{end}"));
            self.start_block(inside);
        }

        self.loops.push(LoopLabels {
            next: next.clone(),
            end: end.clone(),
            has_break: false,
        });
        self.statements(body);
        self.jump(&next);
        let has_break = self.loops.pop().is_some_and(|labels| labels.has_break);
        if condition.is_some() || has_break {
            self.start_block(end);
        }
    }

    fn for_statement(
        &mut self,
        variable: LocalId,
        start: &Expr,
        end: &Expr,
        inclusive: bool,
        body: &[Stmt],
    ) {
        let slot = format!("%v{}", variable.0);
        let start = self.value(start);
        let last = self.value(end);
        let head = self.label("for");
        let inside = self.label("body");
        let next = self.label("next");
        let end = self.label("endfor");

        self.line(&format!("store i64 {start}, ptr {slot}"));
        self.jump(&head);
        self.start_block(head.clone());
        let current = self.assign(&format!("load i64, ptr {slot}"));
        let predicate = if inclusive { "sle" } else { "slt" };
        let more = self.assign(&format!("icmp {predicate} i64 {current}, {last}"));
        self.line(&format!("br i1 {more}, label %{inside}, label %{end}"));

        self.start_block(inside);
        self.loops.push(LoopLabels {
            next: next.clone(),
            end: end.clone(),
            has_break: false,
        });
        self.statements(body);
        self.loops.pop();
        self.jump(&next);

        self.start_block(next);
        if inclusive {
            // Stop before adding, since the last value may be the largest `int`.
            let is_last = self.assign(&format!("icmp eq i64 {current}, {last}"));
            let step = self.label("step");
            self.line(&format!("br i1 {is_last}, label %{end}, label %{step}"));
            self.start_block(step);
        }
        let following = self.assign(&format!("add i64 {current}, 1"));
        self.line(&format!("store i64 {following}, ptr {slot}"));
        self.jump(&head);
        self.start_block(end);
    }

    fn statement(&mut self, statement: &Stmt) {
        match statement {
            Stmt::Store(LocalId(id), value) => {
                let ty = llvm_type(value.ty);
                let value = self.value(value);
                self.line(&format!("store {ty} {value}, ptr %v{id}"));
            }
            Stmt::Return(None) => {
                self.line("ret void");
                self.terminated = true;
            }
            Stmt::Return(Some(value)) => {
                let ty = llvm_type(value.ty);
                let value = self.value(value);
                self.line(&format!("ret {ty} {value}"));
                self.terminated = true;
            }
            Stmt::If {
                branches,
                otherwise,
            } => self.if_statement(branches, otherwise),
            Stmt::Loop { condition, body } => self.loop_statement(condition.as_ref(), body),
            Stmt::For {
                variable,
                start,
                end,
                inclusive,
                body,
            } => self.for_statement(*variable, start, end, *inclusive, body),
            Stmt::Break => {
                let innermost = self.innermost_loop();
                innermost.has_break = true;
                let end = innermost.end.clone();
                self.jump(&end);
            }
            Stmt::Continue => {
                let next = self.innermost_loop().next.clone();
                self.jump(&next);
            }
            Stmt::Expr(expr) => {
                self.expr(expr);
            }
        }
    }

    fn innermost_loop(&mut self) -> &mut LoopLabels {
        self.loops
            .last_mut()
            .expect("type checking rejects `break` and `continue` outside of loops")
    }

    /// Emits an expression that is known not to be `void`.
    fn value(&mut self, expr: &Expr) -> String {
        self.expr(expr)
            .expect("type checking rejects using `void` as a value")
    }

    /// Emits an expression and returns its value as an LLVM operand of type
    /// `llvm_type(expr.ty)`, or `None` if it is `void`.
    fn expr(&mut self, expr: &Expr) -> Option<String> {
        Some(match &expr.kind {
            ExprKind::Int(value) => value.to_string(),
            ExprKind::Bool(value) => value.to_string(),
            ExprKind::Str(text) => {
                let constant = self.module.constant(text);
                format!("{{ ptr {constant}, i64 {} }}", text.len())
            }
            ExprKind::Local(LocalId(id)) => {
                self.assign(&format!("load {}, ptr %v{id}", llvm_type(expr.ty)))
            }
            ExprKind::Neg(operand) => {
                let operand = self.value(operand);
                self.checked("ssub", "0", &operand, expr.span)
            }
            ExprKind::Not(operand) => {
                let operand = self.value(operand);
                self.assign(&format!("xor i1 {operand}, true"))
            }
            ExprKind::Arith(op, lhs, rhs) => {
                let lhs = self.value(lhs);
                let rhs = self.value(rhs);
                match op {
                    ArithOp::Add => self.checked("sadd", &lhs, &rhs, expr.span),
                    ArithOp::Sub => self.checked("ssub", &lhs, &rhs, expr.span),
                    ArithOp::Mul => self.checked("smul", &lhs, &rhs, expr.span),
                    ArithOp::Div => self.divide("sdiv", &lhs, &rhs, expr.span),
                    ArithOp::Rem => self.divide("srem", &lhs, &rhs, expr.span),
                }
            }
            ExprKind::Compare(op, lhs, rhs) => {
                let ty = llvm_type(lhs.ty);
                let lhs = self.value(lhs);
                let rhs = self.value(rhs);
                let predicate = match op {
                    CompareOp::Eq => "eq",
                    CompareOp::Ne => "ne",
                    CompareOp::Lt => "slt",
                    CompareOp::Le => "sle",
                    CompareOp::Gt => "sgt",
                    CompareOp::Ge => "sge",
                };
                self.assign(&format!("icmp {predicate} {ty} {lhs}, {rhs}"))
            }
            ExprKind::And(lhs, rhs) => self.short_circuit(lhs, rhs, false),
            ExprKind::Or(lhs, rhs) => self.short_circuit(lhs, rhs, true),
            ExprKind::Call(id, args) => {
                let args: Vec<String> = args
                    .iter()
                    .map(|arg| format!("{} {}", llvm_type(arg.ty), self.value(arg)))
                    .collect();
                let symbol = symbol(&self.module.program.functions[id.0].name);
                let call = format!("call {} {symbol}({})", llvm_type(expr.ty), args.join(", "));
                if expr.ty == Type::Void {
                    self.line(&call);
                    return None;
                }
                self.assign(&call)
            }
            ExprKind::Print(arg) => {
                self.print(arg);
                return None;
            }
        })
    }

    fn print(&mut self, arg: &Expr) {
        let value = self.value(arg);
        match arg.ty {
            Type::Int => self.line(&format!("call void @aion_rt_print_int(i64 {value})")),
            Type::Bool => {
                let wide = self.assign(&format!("zext i1 {value} to i32"));
                self.line(&format!("call void @aion_rt_print_bool(i32 {wide})"));
            }
            Type::String => {
                let ptr = self.assign(&format!("extractvalue {{ ptr, i64 }} {value}, 0"));
                let len = self.assign(&format!("extractvalue {{ ptr, i64 }} {value}, 1"));
                self.line(&format!(
                    "call void @aion_rt_print_string(ptr {ptr}, i64 {len})"
                ));
            }
            Type::Void => unreachable!("type checking rejects printing `void`"),
        }
    }

    /// Emits `&&` or `||`. `decisive` is the left value that settles the
    /// result without evaluating the right side.
    fn short_circuit(&mut self, lhs: &Expr, rhs: &Expr, decisive: bool) -> String {
        let lhs = self.value(lhs);
        let from_lhs = self.block.clone();
        let right = self.label("rhs");
        let done = self.label("done");
        if decisive {
            self.line(&format!("br i1 {lhs}, label %{done}, label %{right}"));
        } else {
            self.line(&format!("br i1 {lhs}, label %{right}, label %{done}"));
        }

        self.start_block(right);
        let rhs = self.value(rhs);
        // Evaluating the right side may itself have started new blocks.
        let from_rhs = self.block.clone();
        self.line(&format!("br label %{done}"));

        self.start_block(done);
        self.assign(&format!(
            "phi i1 [ {decisive}, %{from_lhs} ], [ {rhs}, %{from_rhs} ]"
        ))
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

fn llvm_type(ty: Type) -> &'static str {
    match ty {
        Type::Int => "i64",
        Type::Bool => "i1",
        // The bytes and their count. Only literals exist, so the bytes are
        // constants and copies can share them.
        Type::String => "{ ptr, i64 }",
        Type::Void => "void",
    }
}
