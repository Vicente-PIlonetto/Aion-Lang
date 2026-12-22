use std::borrow::Cow;
use std::collections::BTreeSet;
use std::fmt::Write;

use aion_diagnostics::{SourceFile, Span};
use aion_sema::hir::{
    ArithOp, CompareOp, Expr, ExprKind, Function, IntType, LocalId, Program, Stmt, StructId, Type,
};

/// Declarations of `runtime/aion_rt.c`.
const PRELUDE: &str = "\
declare void @aion_rt_print_int(i64)
declare void @aion_rt_print_uint(i64)
declare void @aion_rt_print_float(double)
declare void @aion_rt_print_bool(i32)
declare void @aion_rt_print_string(ptr)
declare void @aion_rt_string_retain(ptr)
declare void @aion_rt_string_release(ptr)
declare ptr @aion_rt_string_append(ptr, ptr)
declare i32 @aion_rt_string_equals(ptr, ptr)
declare ptr @aion_rt_string_from_int(i64)
declare ptr @aion_rt_string_from_uint(i64)
declare ptr @aion_rt_string_from_float(double)
declare ptr @aion_rt_string_from_bool(i32)
declare double @aion_rt_floor_div(double, double)
declare double @aion_rt_floor_rem(double, double)
declare void @aion_rt_panic(ptr, i64) noreturn
declare void @aion_rt_start()
declare i32 @aion_rt_finish()
@aion_rt_stack_limit = external global ptr
";

/// Generates an LLVM module for a checked program. The module calls the
/// functions defined in `runtime/aion_rt.c`.
///
/// `sources` must hold the file of each module; panic messages cite them.
pub fn generate(program: &Program, sources: &[SourceFile]) -> String {
    let mut module = Module {
        program,
        sources,
        constants: String::new(),
        constant_count: 0,
        intrinsics: BTreeSet::new(),
    };
    let mut structs = String::new();
    for (index, info) in program.structs.iter().enumerate() {
        let fields: Vec<_> = info.fields.iter().map(|ty| llvm_type(*ty)).collect();
        let _ = writeln!(
            structs,
            "%struct.{index} = type {{ {} }}",
            fields.join(", ")
        );
    }
    let mut functions = String::new();
    for index in 0..program.functions.len() {
        functions.push_str(&define(&mut module, index));
    }
    let main = symbol(program, &program.functions[program.main.0]);
    let intrinsics: String = module.intrinsics.into_iter().collect();
    format!(
        "{PRELUDE}{structs}{intrinsics}\n{}{functions}\n\
         define i32 @main() {{\nentry:\n  call void @aion_rt_start()\n  call void {main}()\n  \
         %status = call i32 @aion_rt_finish()\n  ret i32 %status\n}}\n",
        module.constants
    )
}

fn define(module: &mut Module, index: usize) -> String {
    let function = &module.program.functions[index];
    let mut body = Body::new(module);
    body.function = index;
    body.file = function.module;
    for (index, local) in function.locals.iter().enumerate() {
        for path in string_paths(body.module.program, local.ty) {
            body.strings.push(Place {
                local: index,
                ty: local.ty,
                path,
            });
        }
    }
    // Variables live in stack slots, which LLVM turns into registers when it
    // optimizes. All are reserved on entry, so none is reserved repeatedly.
    for (index, local) in function.locals.iter().enumerate() {
        body.line(&format!("%v{index} = alloca {}", llvm_type(local.ty)));
    }
    body.check_stack(function);
    let mut params = Vec::new();
    for (index, param) in function.locals[..function.param_count].iter().enumerate() {
        let ty = llvm_type(param.ty);
        params.push(format!("{ty} %p{index}"));
        body.line(&format!("store {ty} %p{index}, ptr %v{index}"));
    }
    // Storing to a string variable releases what it held before.
    for place in body.strings.clone() {
        if place.local >= function.param_count {
            let slot = body.address(&place);
            body.line(&format!("store ptr null, ptr {slot}"));
        }
    }

    body.statements(&function.body);
    if !body.terminated {
        // Type checking guarantees that only `void` functions end this way.
        body.leave("void");
    }
    format!(
        "\ndefine internal {} {}({}) {{\nentry:\n{}}}\n",
        llvm_type(function.result),
        symbol(body.module.program, function),
        params.join(", "),
        body.code
    )
}

/// The LLVM name of an AION function. The `aion.` prefix keeps it apart from
/// C symbols such as `printf`, and the module's name from other modules.
fn symbol(program: &Program, function: &Function) -> String {
    let mut name = escape(function.name.as_bytes());
    if let Some(version) = function.version {
        // No name in AION has a `#`.
        name += &format!("#{version}");
    }
    if function.module == 0 {
        return format!("@\"aion.{name}\"");
    }
    let module = escape(program.modules[function.module].as_bytes());
    format!("@\"aion.{module}.{name}\"")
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
    sources: &'a [SourceFile],
    constants: String,
    constant_count: usize,
    /// Declarations of the LLVM intrinsics in use.
    intrinsics: BTreeSet<String>,
}

impl Module<'_> {
    /// Adds the bytes of a message and returns the name of the constant.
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

    /// Adds a string literal, laid out as the runtime's `AionString`, and returns
    /// its name. The negative count marks it as never freed or written to.
    fn string(&mut self, text: &str) -> String {
        let name = format!("@.str.{}", self.constant_count);
        self.constant_count += 1;
        let len = text.len();
        let _ = writeln!(
            self.constants,
            "{name} = private constant {{ i64, i64, i64, [{len} x i8] }} \
             {{ i64 -1, i64 {len}, i64 {len}, [{len} x i8] c\"{}\" }}",
            escape(text.as_bytes())
        );
        name
    }
}

/// Emits the instructions of one function.
///
/// Strings are counted references. The value of a string expression is always a
/// reference of its own, which must be stored, returned, passed to a function or
/// released exactly once. The same goes for each string in the value of a struct.
/// Functions own their arguments, and so do the string functions of the runtime.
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
    /// The index of the function.
    function: usize,
    /// The index of the file it is in.
    file: usize,
    /// Every string in the variables, including those in fields.
    strings: Vec<Place>,
}

/// A variable or a part of it.
#[derive(Clone, PartialEq)]
struct Place {
    local: usize,
    /// The type of the whole variable.
    ty: Type,
    /// The index of a field, of a field in that one, and so on.
    path: Vec<usize>,
}

impl Place {
    /// The place an expression reads, if it does only that.
    fn of(expr: &Expr) -> Option<Self> {
        let mut path = Vec::new();
        let mut expr = expr;
        while let ExprKind::Field(base, index) = &expr.kind {
            path.push(*index);
            expr = base;
        }
        path.reverse();
        match expr.kind {
            ExprKind::Local(LocalId(local)) => Some(Self {
                local,
                ty: expr.ty,
                path,
            }),
            _ => None,
        }
    }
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
            function: 0,
            file: 0,
            strings: Vec::new(),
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
        let int = start.ty;
        let ty = llvm_type(int);
        let start = self.value(start);
        let last = self.value(end);
        let head = self.label("for");
        let inside = self.label("body");
        let next = self.label("next");
        let end = self.label("endfor");

        self.line(&format!("store {ty} {start}, ptr {slot}"));
        self.jump(&head);
        self.start_block(head.clone());
        let current = self.assign(&format!("load {ty}, ptr {slot}"));
        let op = if inclusive {
            CompareOp::Le
        } else {
            CompareOp::Lt
        };
        let more = self.compare(op, int, &current, &last);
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
            // Stop before adding, since the last value may be the largest of its type.
            let is_last = self.assign(&format!("icmp eq {ty} {current}, {last}"));
            let step = self.label("step");
            self.line(&format!("br i1 {is_last}, label %{end}, label %{step}"));
            self.start_block(step);
        }
        let following = self.assign(&format!("add {ty} {current}, 1"));
        self.line(&format!("store {ty} {following}, ptr {slot}"));
        self.jump(&head);
        self.start_block(end);
    }

    fn statement(&mut self, statement: &Stmt) {
        match statement {
            Stmt::Store { local, path, value } => {
                let ty = self.module.program.functions[self.function].locals[local.0].ty;
                let place = Place {
                    local: local.0,
                    ty,
                    path: path.clone(),
                };
                self.store(&place, value);
            }
            Stmt::Return(None) => {
                self.leave("void");
            }
            Stmt::Return(Some(value)) => {
                let ty = llvm_type(value.ty);
                let value = self.value(value);
                self.leave(&format!("{ty} {value}"));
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
            Stmt::Block(statements) => self.statements(statements),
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
                let value = self.expr(expr);
                if let Some(value) = value {
                    self.release_strings(&value, expr.ty, None);
                }
            }
        }
    }

    /// Releases the function's variables and returns `result`.
    fn leave(&mut self, result: &str) {
        for place in self.strings.clone() {
            let slot = self.address(&place);
            let held = self.assign(&format!("load ptr, ptr {slot}"));
            self.release(&held);
        }
        self.line(&format!("ret {result}"));
        self.terminated = true;
    }

    fn release(&mut self, string: &str) {
        self.line(&format!("call void @aion_rt_string_release(ptr {string})"));
    }

    /// Releases every string in a value, except those in the field `kept`.
    fn release_strings(&mut self, value: &str, ty: Type, kept: Option<usize>) {
        for path in string_paths(self.module.program, ty) {
            if kept.is_none() || path.first().copied() != kept {
                let string = self.extract(value, ty, &path);
                self.release(&string);
            }
        }
    }

    /// Takes the part of a value that `path` leads to.
    fn extract(&mut self, value: &str, ty: Type, path: &[usize]) -> String {
        if path.is_empty() {
            return value.to_string();
        }
        let mut instruction = format!("extractvalue {} {value}", llvm_type(ty));
        for index in path {
            let _ = write!(instruction, ", {index}");
        }
        self.assign(&instruction)
    }

    /// The address of a place, as an LLVM operand.
    fn address(&mut self, place: &Place) -> String {
        let slot = format!("%v{}", place.local);
        if place.path.is_empty() {
            return slot;
        }
        let ty = llvm_type(place.ty);
        let mut instruction = format!("getelementptr inbounds {ty}, ptr {slot}, i32 0");
        for index in &place.path {
            let _ = write!(instruction, ", i32 {index}");
        }
        self.assign(&instruction)
    }

    fn store(&mut self, place: &Place, value: &Expr) {
        if let ExprKind::Concat(parts) = &value.kind {
            if let [first, rest] = parts.as_slice() {
                if Place::of(first).as_ref() == Some(place) {
                    // Appending to a variable hands over its own reference. If
                    // there is no other, the runtime can grow the string in place.
                    let rest = self.value(rest);
                    let slot = self.address(place);
                    let held = self.assign(&format!("load ptr, ptr {slot}"));
                    let joined = self.append(&held, &rest);
                    self.line(&format!("store ptr {joined}, ptr {slot}"));
                    return;
                }
            }
        }
        let ty = llvm_type(value.ty);
        let new = self.value(value);
        let slot = self.address(place);
        let has_strings = !string_paths(self.module.program, value.ty).is_empty();
        let held = has_strings.then(|| self.assign(&format!("load {ty}, ptr {slot}")));
        self.line(&format!("store {ty} {new}, ptr {slot}"));
        if let Some(held) = held {
            self.release_strings(&held, value.ty, None);
        }
    }

    /// Reads a place, with a new reference to each string in it.
    fn read(&mut self, place: &Place, ty: Type) -> String {
        let slot = self.address(place);
        let value = self.assign(&format!("load {}, ptr {slot}", llvm_type(ty)));
        for path in string_paths(self.module.program, ty) {
            let string = self.extract(&value, ty, &path);
            self.line(&format!("call void @aion_rt_string_retain(ptr {string})"));
        }
        value
    }

    fn append(&mut self, left: &str, right: &str) -> String {
        self.assign(&format!(
            "call ptr @aion_rt_string_append(ptr {left}, ptr {right})"
        ))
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
        if let Some(place) = Place::of(expr) {
            return Some(self.read(&place, expr.ty));
        }
        Some(match &expr.kind {
            ExprKind::Int(value) => int_constant(*value, expr.ty),
            ExprKind::Float(value) => float_constant(*value),
            ExprKind::Bool(value) => value.to_string(),
            ExprKind::Str(text) => self.module.string(text),
            ExprKind::Local(_) => unreachable!("a variable is a place"),
            ExprKind::Struct(fields) => {
                let ty = llvm_type(expr.ty);
                let mut whole = "zeroinitializer".to_string();
                for (index, field) in fields {
                    let value = self.value(field);
                    let field = llvm_type(field.ty);
                    whole = self.assign(&format!(
                        "insertvalue {ty} {whole}, {field} {value}, {index}"
                    ));
                }
                whole
            }
            ExprKind::Field(base, index) => {
                let whole = self.value(base);
                let field = self.extract(&whole, base.ty, &[*index]);
                self.release_strings(&whole, base.ty, Some(*index));
                field
            }
            ExprKind::Neg(operand) => {
                let value = self.value(operand);
                match expr.ty {
                    Type::Int(int) => self.checked("sub", int, "0", &value, expr.span),
                    _ => self.assign(&format!("fneg double {value}")),
                }
            }
            ExprKind::Not(operand) => {
                let operand = self.value(operand);
                self.assign(&format!("xor i1 {operand}, true"))
            }
            ExprKind::Quotient(lhs, rhs) => {
                let left = self.value(lhs);
                let right = self.value(rhs);
                if matches!(rhs.ty, Type::Int(_)) {
                    let is_zero = self.compare(CompareOp::Eq, rhs.ty, &right, "0");
                    self.panic_if(&is_zero, "division by zero", expr.span);
                }
                let left = self.convert(&left, lhs.ty, Type::Float, expr.span);
                let right = self.convert(&right, rhs.ty, Type::Float, expr.span);
                self.assign(&format!("fdiv double {left}, {right}"))
            }
            ExprKind::Arith(op, lhs, rhs) => {
                let lhs = self.value(lhs);
                let rhs = self.value(rhs);
                match expr.ty {
                    Type::Int(int) => self.int_arith(*op, int, &lhs, &rhs, expr.span),
                    _ => {
                        let instruction = match op {
                            ArithOp::FloorDiv => "call double @aion_rt_floor_div(",
                            ArithOp::FloorRem => "call double @aion_rt_floor_rem(",
                            ArithOp::Add => "fadd",
                            ArithOp::Sub => "fsub",
                            ArithOp::Mul => "fmul",
                            ArithOp::Div => "fdiv",
                            ArithOp::Rem => "frem",
                        };
                        if instruction.ends_with('(') {
                            self.assign(&format!("{instruction}double {lhs}, double {rhs})"))
                        } else {
                            self.assign(&format!("{instruction} double {lhs}, {rhs}"))
                        }
                    }
                }
            }
            ExprKind::Convert(operand) => {
                let value = self.value(operand);
                self.convert(&value, operand.ty, expr.ty, expr.span)
            }
            ExprKind::Compare(op, lhs, rhs) => {
                let ty = lhs.ty;
                let lhs = self.value(lhs);
                let rhs = self.value(rhs);
                if ty == Type::String {
                    let equal = self.assign(&format!(
                        "call i32 @aion_rt_string_equals(ptr {lhs}, ptr {rhs})"
                    ));
                    let wanted = if *op == CompareOp::Eq { "ne" } else { "eq" };
                    return Some(self.assign(&format!("icmp {wanted} i32 {equal}, 0")));
                }
                self.compare(*op, ty, &lhs, &rhs)
            }
            ExprKind::And(lhs, rhs) => self.short_circuit(lhs, rhs, false),
            ExprKind::Or(lhs, rhs) => self.short_circuit(lhs, rhs, true),
            ExprKind::Call(id, args) => {
                let args: Vec<String> = args
                    .iter()
                    .map(|arg| format!("{} {}", llvm_type(arg.ty), self.value(arg)))
                    .collect();
                let program = self.module.program;
                let symbol = symbol(program, &program.functions[id.0]);
                let call = format!("call {} {symbol}({})", llvm_type(expr.ty), args.join(", "));
                if expr.ty == Type::Void {
                    self.line(&call);
                    return None;
                }
                self.assign(&call)
            }
            ExprKind::ToString(operand) => {
                let (kind, argument) = self.runtime_argument(operand);
                self.assign(&format!("call ptr @aion_rt_string_from_{kind}({argument})"))
            }
            ExprKind::Concat(parts) => {
                let mut parts = parts.iter();
                let first = parts.next().expect("there is something to join");
                let mut joined = self.value(first);
                for part in parts {
                    let part = self.value(part);
                    joined = self.append(&joined, &part);
                }
                joined
            }
            ExprKind::Print(arg) => {
                let (kind, argument) = self.runtime_argument(arg);
                self.line(&format!("call void @aion_rt_print_{kind}({argument})"));
                return None;
            }
        })
    }

    /// Emits an expression as an argument for the runtime, which has one function
    /// for each kind of value. Returns the kind and the typed argument.
    fn runtime_argument(&mut self, arg: &Expr) -> (&'static str, String) {
        let value = self.value(arg);
        match arg.ty {
            Type::Int(int) => {
                let (kind, extend) = if int.signed {
                    ("int", "sext")
                } else {
                    ("uint", "zext")
                };
                let wide = if int.bits == 64 {
                    value
                } else {
                    let narrow = llvm_type(arg.ty);
                    self.assign(&format!("{extend} {narrow} {value} to i64"))
                };
                (kind, format!("i64 {wide}"))
            }
            Type::Float => ("float", format!("double {value}")),
            Type::Bool => {
                let wide = self.assign(&format!("zext i1 {value} to i32"));
                ("bool", format!("i32 {wide}"))
            }
            Type::String => ("string", format!("ptr {value}")),
            Type::Struct(_) | Type::Void => {
                unreachable!("type checking rejects printing structs and `void`")
            }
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

    fn compare(&mut self, op: CompareOp, ty: Type, lhs: &str, rhs: &str) -> String {
        let name = match op {
            CompareOp::Eq => "eq",
            CompareOp::Ne => "ne",
            CompareOp::Lt => "lt",
            CompareOp::Le => "le",
            CompareOp::Gt => "gt",
            CompareOp::Ge => "ge",
        };
        let is_equality = matches!(op, CompareOp::Eq | CompareOp::Ne);
        let (instruction, prefix) = match ty {
            // Every comparison with NaN is false, except `!=`.
            Type::Float if op == CompareOp::Ne => ("fcmp", "u"),
            Type::Float => ("fcmp", "o"),
            _ if is_equality => ("icmp", ""),
            Type::Int(IntType { signed: false, .. }) => ("icmp", "u"),
            _ => ("icmp", "s"),
        };
        let ty = llvm_type(ty);
        self.assign(&format!("{instruction} {prefix}{name} {ty} {lhs}, {rhs}"))
    }

    fn int_arith(&mut self, op: ArithOp, ty: IntType, lhs: &str, rhs: &str, span: Span) -> String {
        match op {
            ArithOp::Add => self.checked("add", ty, lhs, rhs, span),
            ArithOp::Sub => self.checked("sub", ty, lhs, rhs, span),
            ArithOp::Mul => self.checked("mul", ty, lhs, rhs, span),
            ArithOp::Div => self.divide("div", ty, lhs, rhs, span),
            ArithOp::Rem => self.divide("rem", ty, lhs, rhs, span),
            ArithOp::FloorDiv | ArithOp::FloorRem => {
                let ty_name = llvm_type(Type::Int(ty));
                if !ty.signed {
                    let name = if op == ArithOp::FloorDiv {
                        "div"
                    } else {
                        "rem"
                    };
                    return self.divide(name, ty, lhs, rhs, span);
                }
                let quotient = if op == ArithOp::FloorDiv {
                    self.divide("div", ty, lhs, rhs, span)
                } else {
                    let is_zero = self.assign(&format!("icmp eq {ty_name} {rhs}, 0"));
                    self.panic_if(&is_zero, "division by zero", span);
                    String::new()
                };
                // The remainder of -1 is always zero, but LLVM leaves it undefined for
                // the smallest value. That of 1 is the same.
                let is_minus_one = self.assign(&format!("icmp eq {ty_name} {rhs}, -1"));
                let divisor = self.assign(&format!(
                    "select i1 {is_minus_one}, {ty_name} 1, {ty_name} {rhs}"
                ));
                let rest = self.assign(&format!("srem {ty_name} {lhs}, {divisor}"));
                // Where the remainder has the other sign than the right side, the
                // result was cut off upwards.
                let signs = self.assign(&format!("xor {ty_name} {rest}, {rhs}"));
                let differs = self.assign(&format!("icmp slt {ty_name} {signs}, 0"));
                let has_rest = self.assign(&format!("icmp ne {ty_name} {rest}, 0"));
                let is_above = self.assign(&format!("and i1 {differs}, {has_rest}"));
                let (value, moved) = if op == ArithOp::FloorDiv {
                    let moved = self.assign(&format!("sub {ty_name} {quotient}, 1"));
                    (quotient, moved)
                } else {
                    let moved = self.assign(&format!("add {ty_name} {rest}, {rhs}"));
                    (rest, moved)
                };
                self.assign(&format!(
                    "select i1 {is_above}, {ty_name} {moved}, {ty_name} {value}"
                ))
            }
        }
    }

    /// Emits an operation through an overflow-reporting intrinsic.
    fn checked(
        &mut self,
        operation: &str,
        ty: IntType,
        lhs: &str,
        rhs: &str,
        span: Span,
    ) -> String {
        let sign = sign_letter(ty);
        let ty = llvm_type(Type::Int(ty));
        let pair_type = format!("{{ {ty}, i1 }}");
        let intrinsic = format!("@llvm.{sign}{operation}.with.overflow.{ty}");
        self.module
            .intrinsics
            .insert(format!("declare {pair_type} {intrinsic}({ty}, {ty})\n"));

        let pair = self.assign(&format!(
            "call {pair_type} {intrinsic}({ty} {lhs}, {ty} {rhs})"
        ));
        let overflow = self.assign(&format!("extractvalue {pair_type} {pair}, 1"));
        self.panic_if(&overflow, "integer overflow", span);
        self.assign(&format!("extractvalue {pair_type} {pair}, 0"))
    }

    /// Emits a division or remainder, guarding the cases LLVM leaves undefined.
    fn divide(&mut self, operation: &str, ty: IntType, lhs: &str, rhs: &str, span: Span) -> String {
        let sign = sign_letter(ty);
        let min = ty.min();
        let is_signed = ty.signed;
        let ty = llvm_type(Type::Int(ty));
        let zero = self.assign(&format!("icmp eq {ty} {rhs}, 0"));
        self.panic_if(&zero, "division by zero", span);

        if is_signed {
            let lhs_is_min = self.assign(&format!("icmp eq {ty} {lhs}, {min}"));
            let rhs_is_minus_one = self.assign(&format!("icmp eq {ty} {rhs}, -1"));
            let overflow = self.assign(&format!("and i1 {lhs_is_min}, {rhs_is_minus_one}"));
            self.panic_if(&overflow, "integer overflow", span);
        }
        self.assign(&format!("{sign}{operation} {ty} {lhs}, {rhs}"))
    }

    /// Emits a conversion between two number types, with a panic if the value
    /// does not fit.
    fn convert(&mut self, value: &str, from: Type, to: Type, span: Span) -> String {
        let (from_llvm, to_llvm) = (llvm_type(from), llvm_type(to));
        match (from, to) {
            (Type::Int(source), Type::Int(target)) => {
                let mut limits = Vec::new();
                if source.min() < target.min() {
                    limits.push((CompareOp::Lt, target.min()));
                }
                if source.max() > target.max() {
                    limits.push((CompareOp::Gt, target.max()));
                }
                for (op, limit) in limits {
                    let limit = int_constant(limit, from);
                    let outside = self.compare(op, from, value, &limit);
                    self.panic_if(&outside, &format!("value does not fit in `{target}`"), span);
                }
                let instruction = match source.bits.cmp(&target.bits) {
                    std::cmp::Ordering::Equal => return value.to_string(),
                    std::cmp::Ordering::Greater => "trunc",
                    std::cmp::Ordering::Less if source.signed => "sext",
                    std::cmp::Ordering::Less => "zext",
                };
                self.assign(&format!("{instruction} {from_llvm} {value} to {to_llvm}"))
            }
            (Type::Int(source), _) => {
                let sign = sign_letter(source);
                self.assign(&format!("{sign}itofp {from_llvm} {value} to double"))
            }
            (_, Type::Int(target)) => {
                // Cutting off the fraction first makes both limits exact: each
                // is zero or a power of two. NaN fails the comparisons.
                let whole = self.truncate(value);
                let min = float_constant(target.min() as f64);
                let end = float_constant((target.max() + 1) as f64);
                let above = self.compare(CompareOp::Ge, Type::Float, &whole, &min);
                let below = self.compare(CompareOp::Lt, Type::Float, &whole, &end);
                let fits = self.assign(&format!("and i1 {above}, {below}"));
                let outside = self.assign(&format!("xor i1 {fits}, true"));
                self.panic_if(&outside, &format!("value does not fit in `{target}`"), span);
                let sign = sign_letter(target);
                self.assign(&format!("fpto{sign}i double {whole} to {to_llvm}"))
            }
            _ => value.to_string(),
        }
    }

    /// Emits the removal of a `float`'s fraction.
    fn truncate(&mut self, value: &str) -> String {
        self.module
            .intrinsics
            .insert("declare double @llvm.trunc.f64(double)\n".to_string());
        self.assign(&format!("call double @llvm.trunc.f64(double {value})"))
    }

    /// Emits a panic for when the function's frame reaches past the stack limit.
    fn check_stack(&mut self, function: &Function) {
        self.module
            .intrinsics
            .insert("declare ptr @llvm.stacksave.p0()\n".to_string());
        // The stack pointer is the end of the frame, however large that is.
        let end = self.assign("call ptr @llvm.stacksave.p0()");
        let limit = self.assign("load ptr, ptr @aion_rt_stack_limit");
        let is_over = self.assign(&format!("icmp ult ptr {end}, {limit}"));
        let reason = format!("stack overflow in `{}`", function.name);
        self.panic_if(&is_over, &reason, function.name_span);
    }

    fn panic_if(&mut self, condition: &str, reason: &str, span: Span) {
        let source = &self.module.sources[self.file];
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

/// Writes an integer the way LLVM reads it back in any signedness: as the signed
/// number with the same bits.
fn int_constant(value: i128, ty: Type) -> String {
    match ty {
        Type::Int(IntType {
            bits,
            signed: false,
        }) if value >= 1 << (bits - 1) => (value - (1 << bits)).to_string(),
        _ => value.to_string(),
    }
}

/// Writes the bits of a `float` in hexadecimal, as decimals might be rounded.
fn float_constant(value: f64) -> String {
    format!("0x{:016X}", value.to_bits())
}

/// The letter that tells signed from unsigned instructions in LLVM.
fn sign_letter(ty: IntType) -> &'static str {
    if ty.signed { "s" } else { "u" }
}

/// The path to each string in a value of a type. Empty for a string itself.
fn string_paths(program: &Program, ty: Type) -> Vec<Vec<usize>> {
    fn visit(program: &Program, ty: Type, path: &mut Vec<usize>, found: &mut Vec<Vec<usize>>) {
        match ty {
            Type::String => found.push(path.clone()),
            Type::Struct(StructId(id)) => {
                for (index, field) in program.structs[id].fields.iter().enumerate() {
                    path.push(index);
                    visit(program, *field, path, found);
                    path.pop();
                }
            }
            _ => {}
        }
    }
    let mut found = Vec::new();
    visit(program, ty, &mut Vec::new(), &mut found);
    found
}

fn llvm_type(ty: Type) -> Cow<'static, str> {
    Cow::Borrowed(match ty {
        Type::Int(IntType { bits: 8, .. }) => "i8",
        Type::Int(IntType { bits: 16, .. }) => "i16",
        Type::Int(IntType { bits: 32, .. }) => "i32",
        Type::Int(_) => "i64",
        Type::Float => "double",
        Type::Bool => "i1",
        // A string of the runtime.
        Type::String => "ptr",
        Type::Struct(StructId(id)) => return Cow::Owned(format!("%struct.{id}")),
        Type::Void => "void",
    })
}
