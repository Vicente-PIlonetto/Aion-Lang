mod borrows;
mod debug;
mod definitions;
mod expressions;
mod lists;
mod moves;
mod numbers;
mod owners;
mod places;
mod signs;
mod statements;
mod threads;
mod types;

use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap};
use std::fmt::Write;
use std::ops::Range;

use isimud_diagnostics::{SourceFile, Span};
use isimud_sema::hir::{
    ArithOp, ArrayId, Asm, CallableId, CompareOp, Expr, ExprKind, Function, FunctionId, Held,
    Index, IntType, Linkage, ListChange, ListId, LocalId, MapId, MapPart, Memory, PointerId,
    Program, Step, Stmt, StructId, SyncKind, SyncOp, Type, ViewId,
};

use borrows::Borrows;
use debug::{Debug, Scope};
use definitions::*;
use moves::Moves;
use owners::{Freeing, define_freeings};
use signs::Signs;
use types::*;

/// Declarations of `library/runtime/isimud_rt.c`.
const PRELUDE: &str = "\
declare void @isimud_rt_print_int(i64)
declare void @isimud_rt_print_uint(i64)
declare void @isimud_rt_print_float(double)
declare void @isimud_rt_print_f32(float)
declare void @isimud_rt_print_i128(i64, i64)
declare void @isimud_rt_print_decimal(i64, i64, i64)
declare void @isimud_rt_print_u128(i64, i64)
declare void @isimud_rt_print_bool(i32)
declare void @isimud_rt_print_char(i32)
declare void @isimud_rt_print_pointer(ptr)
declare ptr @isimud_rt_memory_alloc(i64, i64)
declare void @isimud_rt_memory_free(ptr)
declare ptr @isimud_rt_memory_resize(ptr, i64, i64)
declare void @isimud_rt_memory_copy(ptr, ptr, i64)
declare i32 @isimud_rt_items_equal(ptr, i64, ptr, i64, ptr)
declare ptr @isimud_rt_string_from_items(ptr, i64, ptr)
declare void @isimud_rt_print_string(ptr)
declare void @isimud_rt_end_line()
declare void @isimud_rt_show()
declare void @isimud_rt_string_retain(ptr)
declare void @isimud_rt_string_release(ptr)
declare ptr @isimud_rt_string_append(ptr, ptr)
declare i32 @isimud_rt_string_equals(ptr, ptr)
declare i32 @isimud_rt_string_compare(ptr, ptr)
declare i64 @isimud_rt_string_count(ptr)
declare ptr @isimud_rt_string_part(ptr, i64, i64)
declare ptr @isimud_rt_string_from_int(i64)
declare ptr @isimud_rt_string_from_uint(i64)
declare ptr @isimud_rt_string_from_float(double)
declare ptr @isimud_rt_string_from_f32(float)
declare ptr @isimud_rt_string_from_i128(i64, i64)
declare ptr @isimud_rt_string_from_decimal(i64, i64, i64)
declare ptr @isimud_rt_string_from_u128(i64, i64)
declare ptr @isimud_rt_string_from_bool(i32)
declare ptr @isimud_rt_string_from_char(i32)
declare ptr @isimud_rt_string_from_pointer(ptr)
declare ptr @isimud_rt_string_from_list(ptr)
declare ptr @isimud_rt_string_quote(ptr)
declare ptr @isimud_rt_string_quote_char(i32)
declare void @isimud_rt_list_retain(ptr)
declare void @isimud_rt_list_release(ptr)
declare void @isimud_rt_drop(ptr, i64, ptr, ptr)
declare void @isimud_rt_track(ptr)
declare ptr @isimud_rt_list_own(ptr)
declare void @isimud_rt_list_open(ptr, i64)
declare void @isimud_rt_list_close(ptr, i64)
declare ptr @isimud_rt_list_slice(ptr, i64, i64)
declare i64 @isimud_rt_list_find(ptr, ptr)
declare i32 @isimud_rt_list_equals(ptr, ptr)
declare i32 @isimud_rt_any_equals(ptr, ptr)
declare ptr @isimud_rt_list_join(ptr, ptr)
declare ptr @isimud_rt_list_times(ptr, i64)
declare void @isimud_rt_list_sort(ptr)
declare void @isimud_rt_list_reverse(ptr)
declare ptr @isimud_rt_list_reserve(ptr, ptr, i64)
declare ptr @isimud_rt_string_from_map(ptr)
declare ptr @isimud_rt_string_from_entry(ptr, ptr)
declare i64 @isimud_rt_map_find(ptr, ptr, ptr)
declare ptr @isimud_rt_map_own(ptr)
declare ptr @isimud_rt_map_add(ptr, ptr, ptr)
declare void @isimud_rt_map_remove(ptr, i64)
declare ptr @isimud_rt_map_keys(ptr, ptr)
declare ptr @isimud_rt_map_values(ptr, ptr)
declare i32 @isimud_rt_map_equals(ptr, ptr)
declare double @isimud_rt_floor_div(double, double)
declare double @isimud_rt_floor_rem(double, double)
declare double @isimud_rt_float_power(double, double)
declare i64 @isimud_rt_power(i64, i64)
declare i32 @isimud_rt_power_fits(i64, i64)
declare void @isimud_rt_panic(ptr, i64) noreturn
declare void @isimud_rt_failed_assert(ptr, i64, ptr, ptr, i64) noreturn
declare i64 @isimud_rt_test_number()
declare void @isimud_rt_raised(ptr, i64)
declare ptr @isimud_rt_take_error()
declare ptr @isimud_rt_error(ptr)
declare ptr @isimud_rt_string_from_error(ptr)
declare ptr @isimud_rt_string_from_any(ptr)
declare ptr @isimud_rt_python_text(i64)
declare ptr @isimud_rt_javascript_text(i64)
declare i64 @isimud_rt_int_from_string(ptr, i64, i64, ptr, i64)
declare double @isimud_rt_float_from_string(ptr, ptr, i64)
declare float @isimud_rt_f32_from_string(ptr, ptr, i64)
declare void @isimud_rt_last_raised(ptr, ptr)
declare void @isimud_rt_unhandled(ptr)
declare void @isimud_rt_handle_retain(ptr)
declare void @isimud_rt_handle_release(ptr)
declare void @isimud_rt_string_move(ptr)
declare void @isimud_rt_list_move(ptr)
declare void @isimud_rt_handle_move(ptr)
declare void @isimud_rt_cannot_move() noreturn
declare void @isimud_rt_lock_output()
declare void @isimud_rt_unlock_output()
declare ptr @isimud_rt_task_start(ptr, i64, ptr, ptr, ptr)
declare ptr @isimud_rt_task_await(ptr, ptr)
declare void @isimud_rt_task_finish()
declare ptr @isimud_rt_shared_new(ptr, ptr)
declare void @isimud_rt_shared_get(ptr, ptr)
declare void @isimud_rt_shared_set(ptr, ptr)
declare void @isimud_rt_shared_lock(ptr, ptr)
declare void @isimud_rt_shared_unlock(ptr, ptr)
declare ptr @isimud_rt_channel_new(i64, ptr)
declare void @isimud_rt_channel_send(ptr, ptr)
declare ptr @isimud_rt_channel_receive(ptr, ptr)
declare i32 @isimud_rt_channel_next(ptr, ptr)
declare void @isimud_rt_channel_close(ptr)
declare void @isimud_rt_start(i32, ptr)
declare i32 @isimud_rt_finish()
@isimud_rt_empty_list = external global %isimud.list
%isimud.list = type { i64, i64, i64, ptr }
%isimud.view = type { ptr, i64 }
%isimud.decimal = type { i64, i64, i64 }
";

/// Tells LLVM that the memory at the start of lists, maps and objects is never also that of a value,
/// so that it reads a length or a count of references again only if something could change it. The
/// runtime does not say so of what it reads and writes, which LLVM takes to be of either kind. The
/// numbers are far from those for debuggers.
const HEADER_ACCESS: &str = ", !tbaa !1000000000";
const VALUE_ACCESS: &str = ", !tbaa !1000000001";
const KINDS_OF_ACCESS: &str = "\
!1000000000 = !{!1000000002, !1000000002, i64 0}
!1000000001 = !{!1000000003, !1000000003, i64 0}
!1000000002 = !{!\"header\", !1000000004, i64 0}
!1000000003 = !{!\"value\", !1000000004, i64 0}
!1000000004 = !{!\"Isimud\"}
";

/// `isimud_rt_list_own` for a list that has elements. LLVM sees that nothing shares the result, and
/// that it is as long as before, so that it can leave out later checks of the same.
const OWN: &str = "\
define internal ptr @isimud.own(ptr %list) alwaysinline {
entry:
  %count = load i64, ptr %list, !tbaa !1000000000
  %is_alone = icmp eq i64 %count, 1
  br i1 %is_alone, label %done, label %shared
shared:
  %place = getelementptr inbounds %isimud.list, ptr %list, i32 0, i32 1
  %length = load i64, ptr %place, !tbaa !1000000000
  %copy = call ptr @isimud_rt_list_own(ptr %list)
  store i64 1, ptr %copy, !tbaa !1000000000
  %place_of_copy = getelementptr inbounds %isimud.list, ptr %copy, i32 0, i32 1
  store i64 %length, ptr %place_of_copy, !tbaa !1000000000
  br label %done
done:
  %own = phi ptr [ %list, %entry ], [ %copy, %shared ]
  ret ptr %own
}
";

/// Whether an instruction reads or writes memory, and does not say yet of which kind.
fn is_plain_access(instruction: &str) -> bool {
    let operation = instruction
        .split_once(" = ")
        .map_or(instruction, |(_, operation)| operation);
    (operation.starts_with("load ") || operation.starts_with("store "))
        && !operation.contains(" volatile ")
        && !operation.contains(", !tbaa ")
}

/// Generates an LLVM module for a checked program. The module calls the
/// functions defined in `library/runtime/isimud_rt.c`.
///
/// The code that a program with tests ends with if the test got to its end.
pub const TEST_PASSED: i32 = 113;

/// `sources` must hold the file of each module; panic messages cite them. With a folder, from
/// which their names start, debuggers can follow the program.
pub fn generate(
    program: &Program,
    sources: &[SourceFile],
    target: Target,
    debug_from: Option<&str>,
) -> String {
    let mut module = Module {
        target,
        attributes: if target == Target::Host { "" } else { " #0" },
        program,
        borrows: Borrows::of(program),
        sources,
        constants: String::new(),
        constant_count: 0,
        tables: HashMap::new(),
        strings: HashMap::new(),
        tasks: String::new(),
        task_count: 0,
        intrinsics: BTreeSet::new(),
        freeings: Vec::new(),
        debug: debug_from.map(|folder| Debug::new(folder, sources[0].name())),
    };
    let mut structs = String::new();
    // LLVM takes only structs before they are defined. An array inside another one has a
    // lower index.
    for (index, (element, length)) in program.arrays.iter().enumerate() {
        let element = llvm_type(*element);
        let _ = writeln!(structs, "%array.{index} = type [{length} x {element}]");
    }
    for (index, info) in program.structs.iter().enumerate() {
        let fields: Vec<_> = info.fields.iter().map(|ty| llvm_type(*ty)).collect();
        let _ = writeln!(
            structs,
            "%struct.{index} = type {{ {} }}",
            fields.join(", ")
        );
    }
    let mut functions = String::new();
    for index in 0..program.structs.len() {
        // Without an operating system, nothing can compare these, or even make some of them.
        if target == Target::Host || !needs_runtime(program, Type::Struct(StructId(index))) {
            functions.push_str(&define_equality(&mut module, StructId(index)));
        }
    }
    if target == Target::Host {
        for index in 0..program.structs.len() {
            functions.push_str(&define_text(&mut module, StructId(index)));
        }
        for index in 0..program.lists.len() {
            functions.push_str(&define_element(&mut module, ListId(index)));
        }
        for index in 0..program.maps.len() {
            functions.push_str(&define_entry(&mut module, MapId(index)));
        }
    }
    // Several files may declare the same function of C, but LLVM takes a name only once.
    let is_exported = |function: &&Function| function.is_exported;
    let exported = program.functions.iter().filter(is_exported);
    for (index, global) in program.globals.iter().enumerate() {
        let Some(value) = &global.value else {
            let (name, ty) = (global_name(program, index), llvm_type(global.ty));
            let note = global_note(&mut module, index);
            let _ = writeln!(
                functions,
                "@\"{name}\" = internal global {ty} zeroinitializer{note}"
            );
            continue;
        };
        let value = known_value(&mut module, value);
        let kind = if global.is_mutable {
            "global"
        } else {
            "constant"
        };
        let name = global_name(program, index);
        let note = global_note(&mut module, index);
        // Functions find the address of a variable where they would have one of their own.
        let _ = writeln!(
            functions,
            "@\"{name}\" = internal {kind} {} {value}{note}\n\
             @\"{name}.at\" = internal constant ptr @\"{name}\"",
            llvm_type(global.ty)
        );
    }
    let mut names: BTreeSet<_> = exported.map(|function| &function.name).collect();
    for (index, function) in program.functions.iter().enumerate() {
        if program.left_out.contains(&FunctionId(index)) {
            continue;
        }
        if is_foreign(function) && !names.insert(&function.name) {
            continue;
        }
        functions.push_str(&define(&mut module, index));
    }
    functions.push_str(&define_freeings(&mut module));
    if !program.starts.is_empty() || program.globals.iter().any(|global| global.value.is_none()) {
        functions.push_str(&define_end(&mut module));
    }
    let main = if program.main.is_some() || !program.tests.is_empty() {
        define_main(program)
    } else {
        define_start(program)
    };
    let debug = module.debug.take().map(|debug| debug.text(target));
    let debug = debug.unwrap_or_default();
    let intrinsics: String = module.intrinsics.into_iter().collect();
    // Each thread has its own of these.
    let per_thread = if program.has_threads() {
        "thread_local "
    } else {
        ""
    };
    let globals = format!(
        "@isimud_rt_stack_limit = external {per_thread}global ptr\n\
         @isimud_rt_map_position = external {per_thread}global i64\n"
    );
    let own = if target == Target::Host { OWN } else { "" };
    format!(
        "{PRELUDE}{globals}{structs}{intrinsics}\n{own}{}{functions}{}\n{main}{}{KINDS_OF_ACCESS}{debug}",
        module.constants,
        module.tasks,
        target.attributes()
    )
}

/// The same for the computer that compiles, divided into units with at least `size` bytes, which
/// are compiled apart and linked. A small program is a single one.
pub fn generate_units(
    program: &Program,
    sources: &[SourceFile],
    debug_from: Option<&str>,
    size: usize,
) -> Vec<String> {
    let ir = generate(program, sources, Target::Host, debug_from);
    if ir.len() < size.saturating_mul(2) {
        return vec![ir];
    }
    let mut files = HashMap::new();
    for function in &program.functions {
        if !function.is_native && !is_foreign(function) {
            files.insert(symbol(program, function), function.module);
        }
    }
    for (index, global) in program.globals.iter().enumerate() {
        let name = global_name(program, index);
        files.insert(format!("@\"{name}\""), global.module);
        files.insert(format!("@\"{name}.at\""), global.module);
    }
    crate::units::split(&ir, &files, size)
}

/// What debuggers are told about a variable outside functions.
fn global_note(module: &mut Module, index: usize) -> String {
    let global = &module.program.globals[index];
    if module.program.modules[global.module].starts_with("std.") {
        return String::new();
    }
    let source = &module.sources[global.module];
    let debug = module.debug.as_mut();
    debug.map_or_else(String::new, |debug| {
        debug.global(module.program, source, &global.name, global.ty)
    })
}

/// The LLVM type of the entries of a type of map.
fn entry_type(program: &Program, MapId(id): MapId) -> String {
    let (key, value) = program.maps[id];
    format!("{{ {}, {} }}", llvm_type(key), llvm_type(value))
}

fn map_id(ty: Type) -> MapId {
    let Type::Map(id) = ty else {
        unreachable!("only maps have keys");
    };
    id
}

/// The types of two numbers of 128 bits, as `halves` gives them.
const HALVES: &str = "i64, i64, i64, i64";

/// Functions with larger frames look for room before they reserve it. Others look afterwards,
/// which the reserve of the stack leaves room for.
const LARGE_FRAME: u64 = 32 << 10;

const OUT_OF_RANGE: &str = "index out of range";
const NO_CHAR: &str = "no `char` has this number";

fn index_type(index: &Index) -> IntType {
    let Type::Int(int) = index.value.ty else {
        unreachable!("indexes are integers");
    };
    int
}

/// What a function returns. One that can fail adds a string to its result: the error,
/// or a null pointer if there is none. A result in memory goes where the caller says.
fn returned_type(program: &Program, function: &Function) -> Cow<'static, str> {
    let result = if in_memory(program, function.result) {
        Type::Void
    } else {
        function.result
    };
    match (function.throws, result) {
        (false, result) => llvm_type(result),
        (true, Type::Void) => Cow::Borrowed("ptr"),
        (true, result) => Cow::Owned(format!("{{ {}, ptr }}", llvm_type(result))),
    }
}

/// The LLVM name of an Isimud function. The `isimud.` prefix keeps it apart from
/// C symbols such as `printf`, and the module's name from other modules.
fn symbol(program: &Program, function: &Function) -> String {
    if function.is_native {
        let module = program.modules[function.module].trim_start_matches("std.");
        let module = module.replace('.', "_");
        return format!("@isimud_rt_{module}_{}", function.name);
    }
    // So that a method is not mistaken for a function of a module with the name of its struct.
    let mut name = escape(function.name.replace('.', ":").as_bytes());
    if function.is_exported || is_foreign(function) {
        return format!("@\"{name}\"");
    }
    if let Some(version) = function.version {
        // No name in Isimud has a `#`.
        name += &format!("#{version}");
    }
    if function.module == 0 {
        return format!("@\"isimud.{name}\"");
    }
    let module = escape(program.modules[function.module].as_bytes());
    format!("@\"isimud.{module}.{name}\"")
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

/// What the program runs on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// The system the compiler runs on.
    Host,
    /// A processor without an operating system.
    BareX86_64,
    BareAarch64,
}

impl Target {
    fn is_x86(self) -> bool {
        match self {
            Target::Host => cfg!(target_arch = "x86_64"),
            Target::BareX86_64 => true,
            Target::BareAarch64 => false,
        }
    }

    /// The attributes of all functions. Without an operating system, an interrupt may use
    /// the stack at any time, and nobody saves the registers of vectors.
    fn attributes(self) -> &'static str {
        match self {
            Target::Host => "",
            Target::BareX86_64 => {
                "\nattributes #0 = { noredzone nounwind \
                 \"target-features\"=\"-mmx,-sse,-sse2,-avx,+soft-float\" }\n"
            }
            Target::BareAarch64 => {
                "\nattributes #0 = { noredzone nounwind \
                 \"target-features\"=\"-neon,-fp-armv8,+strict-align\" }\n"
            }
        }
    }
}

struct Module<'a> {
    target: Target,
    /// What comes after the parameters of each function.
    attributes: &'static str,
    program: &'a Program,
    borrows: Borrows,
    sources: &'a [SourceFile],
    constants: String,
    constant_count: usize,
    /// The names of the lists and arrays among them, by what they hold.
    tables: HashMap<String, String>,
    /// The names of the string literals, by their text.
    strings: HashMap<String, String>,
    /// The functions that run each `async` in its thread, and how many there are.
    tasks: String,
    task_count: usize,
    /// Declarations of the LLVM intrinsics in use.
    intrinsics: BTreeSet<String>,
    /// The functions in use that free what owners have.
    freeings: Vec<Freeing>,
    /// Only if debuggers should follow the program.
    debug: Option<Debug>,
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

    /// Adds bytes that the program can change, and returns a view of them.
    fn bytes(&mut self, bytes: &[u8]) -> String {
        let name = format!("@.bytes.{}", self.constant_count);
        self.constant_count += 1;
        let count = bytes.len();
        let _ = writeln!(
            self.constants,
            "{name} = private global [{count} x i8] c\"{}\"",
            escape(bytes)
        );
        format!("{{ ptr {name}, i64 {count} }}")
    }

    /// Adds a list or an array whose values are all known, and returns its name. The same one is
    /// only there once.
    fn table(&mut self, value: &Expr) -> String {
        let text = known_items(self, value);
        if let Some(name) = self.tables.get(&text) {
            return name.clone();
        }
        let name = format!("@.table.{}", self.constant_count);
        self.constant_count += 1;
        let _ = writeln!(self.constants, "{name} = private constant {text}, align 16");
        self.tables.insert(text, name.clone());
        name
    }

    /// Adds a string literal, laid out as the runtime's `IsimudString`, and returns
    /// its name. The negative count marks it as never freed or written to.
    fn string(&mut self, text: &str) -> String {
        if let Some(name) = self.strings.get(text) {
            return name.clone();
        }
        let name = format!("@.str.{}", self.constant_count);
        self.strings.insert(text.to_string(), name.clone());
        self.constant_count += 1;
        let len = text.len();
        let _ = writeln!(
            self.constants,
            "{name} = private constant {{ i32, i32, i64, [{len} x i8] }} \
             {{ i32 -1, i32 0, i64 {len}, [{len} x i8] c\"{}\" }}",
            escape(text.as_bytes())
        );
        name
    }
}

/// Emits the instructions of one function.
///
/// Strings and lists are counted references. The value of such an expression is
/// always a reference of its own, which must be stored, returned, passed to a
/// function or released exactly once. The same goes for each one in the value of a
/// struct. The functions of the runtime own their arguments, and so do others, except for the
/// parameters that `Borrows` found. Those the caller releases after the call.
///
/// An error can leave an expression halfway. The values that wait for the rest of it
/// are in `waiting`, to be released then.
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
    /// The `try` statements around the current statement, innermost last.
    tries: Vec<Handler>,
    /// The `Finally` statements around the current statement.
    cleanups: Vec<Cleanup>,
    /// More stack slots, to reserve on entry.
    slots: String,
    /// At most how many bytes those of `slots` that can be large take.
    room: u64,
    /// Values with references that exist now but are not stored or passed on yet.
    waiting: Vec<(String, Type)>,
    /// The index of the function.
    function: usize,
    /// The index of the file it is in.
    file: usize,
    /// Every reference in the variables, including those in fields.
    references: Vec<(Place, Reference)>,
    /// The variables of the function whose values need no copy.
    moves: Moves,
    /// The variables of the function that are never negative.
    signs: Signs,
    scope: Scope,
}

/// The kinds of references that are released, by their names in the runtime. A map is released and
/// retained as the list that it is there.
#[derive(Clone, Copy)]
enum Reference {
    String,
    List,
    Handle,
    /// Not counted, but freed at the same places.
    Owner(Held),
}

impl Reference {
    fn llvm_type(self) -> &'static str {
        match self {
            Reference::Owner(Held::Many(_)) => "%isimud.view",
            _ => "ptr",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Reference::String => "string",
            Reference::List => "list",
            Reference::Handle => "handle",
            Reference::Owner(_) => unreachable!("the runtime knows nothing about owners"),
        }
    }
}

/// A variable or a field in it.
#[derive(Clone)]
struct Place {
    local: usize,
    /// The type of the whole variable.
    ty: Type,
    /// The index of a field, of a field in that one, and so on.
    path: Vec<usize>,
}

/// Whether the way to a part leads through an object, which any call can change.
fn has_object(mut expr: &Expr) -> bool {
    loop {
        expr = match &expr.kind {
            ExprKind::Deref(base) if matches!(base.ty, Type::Class(_) | Type::Optional(_)) => {
                return true;
            }
            ExprKind::Deref(base)
            | ExprKind::Field(base, _)
            | ExprKind::Element(base, _)
            | ExprKind::AtKey(base, _) => base,
            _ => return false,
        };
    }
}

/// A part of a variable, which may be inside lists.
struct Part<'e> {
    local: LocalId,
    path: Vec<StepRef<'e>>,
}

#[derive(Clone, Copy)]
enum StepRef<'e> {
    Field(usize),
    Index(&'e Index),
    Key(&'e Expr),
    /// To what a pointer leads to, which panics at this place if it is null.
    Deref(Span),
}

impl StepRef<'_> {
    /// Whether two steps surely lead to the same place.
    fn is_same(self, other: Self) -> bool {
        match (self, other) {
            (StepRef::Field(left), StepRef::Field(right)) => left == right,
            (StepRef::Deref(_), StepRef::Deref(_)) => true,
            (StepRef::Index(left), StepRef::Index(right)) => {
                let is_simple = matches!(left.value.kind, ExprKind::Int(_) | ExprKind::Local(_));
                is_simple && left.value.kind == right.value.kind && left.from_end == right.from_end
            }
            (StepRef::Key(left), StepRef::Key(right)) => {
                let is_simple = matches!(
                    left.kind,
                    ExprKind::Int(_) | ExprKind::Str(_) | ExprKind::Local(_)
                );
                is_simple && left.kind == right.kind
            }
            _ => false,
        }
    }
}

impl<'e> Part<'e> {
    fn new(local: LocalId, path: &'e [Step]) -> Self {
        let path = path.iter().map(|step| match step {
            Step::Field(index) => StepRef::Field(*index),
            Step::Index(index) => StepRef::Index(index),
            Step::Key(key) => StepRef::Key(key),
            Step::Deref(span) => StepRef::Deref(*span),
        });
        Self {
            local,
            path: path.collect(),
        }
    }

    /// The part an expression reads, if it does only that.
    fn of(mut expr: &'e Expr) -> Option<Self> {
        let mut path = Vec::new();
        loop {
            match &expr.kind {
                ExprKind::Field(base, index) => {
                    path.push(StepRef::Field(*index));
                    expr = base;
                }
                ExprKind::Lend(base) => expr = base,
                ExprKind::Deref(base) => {
                    path.push(StepRef::Deref(expr.span));
                    expr = base;
                }
                // The list has to be read before such an index changes it.
                ExprKind::Element(base, _) if base.ty == Type::String => return None,
                ExprKind::Element(_, index) if index.value.has_change() => return None,
                ExprKind::Element(base, index)
                    if (matches!(base.ty, Type::Pointer(_) | Type::View(_))
                        || has_object(base))
                        && index.value.has_call() =>
                {
                    return None;
                }
                ExprKind::Element(base, index) => {
                    path.push(StepRef::Index(index));
                    expr = base;
                }
                ExprKind::AtKey(_, key) if key.has_change() => return None,
                ExprKind::AtKey(base, key) if has_object(base) && key.has_call() => return None,
                ExprKind::AtKey(base, key) => {
                    path.push(StepRef::Key(key));
                    expr = base;
                }
                ExprKind::Local(local) => {
                    path.reverse();
                    return Some(Self {
                        local: *local,
                        path,
                    });
                }
                _ => return None,
            }
        }
    }

    fn is_same(&self, other: &Self) -> bool {
        self.local == other.local
            && self.path.len() == other.path.len()
            && self
                .path
                .iter()
                .zip(&other.path)
                .all(|(left, right)| left.is_same(*right))
    }
}

struct Handler {
    /// How many `cleanups` are around the `try`.
    cleanups: usize,
    label: String,
    /// The variable for the error.
    error: LocalId,
}

/// A `Finally` whose body is being emitted. Every way out of the body notes its
/// `Exit` and jumps to the label.
struct Cleanup {
    label: String,
    /// The variable for an error.
    error: LocalId,
    /// The slot for the number of the exit. Those for where the error was raised
    /// share its name.
    slot: String,
    exits: BTreeSet<Exit>,
}

/// What goes on after the last block of a `Finally`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Exit {
    End,
    Error,
    Return,
    /// The loop with this index in `loops`.
    Break(usize),
    Continue(usize),
}

impl Exit {
    /// The number that stands for it while the last block runs.
    fn number(self) -> usize {
        match self {
            Exit::End => 0,
            Exit::Error => 1,
            Exit::Return => 2,
            Exit::Break(target) => 3 + 2 * target,
            Exit::Continue(target) => 4 + 2 * target,
        }
    }
}

struct LoopLabels {
    /// How many `cleanups` are around the loop.
    cleanups: usize,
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
            tries: Vec::new(),
            cleanups: Vec::new(),
            slots: String::new(),
            room: 0,
            waiting: Vec::new(),
            function: 0,
            file: 0,
            references: Vec::new(),
            moves: Moves::default(),
            signs: Signs::default(),
            scope: Scope::default(),
        }
    }

    fn line(&mut self, instruction: &str) {
        let kind = if is_plain_access(instruction) {
            VALUE_ACCESS
        } else {
            ""
        };
        let _ = writeln!(self.code, "  {instruction}{kind}{}", self.scope.end);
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

    fn is_stack_over(&mut self) -> String {
        self.module
            .intrinsics
            .insert("declare ptr @llvm.stacksave()\n".to_string());
        // The stack pointer is the end of the frame, however large that is.
        let end = self.assign("call ptr @llvm.stacksave()");
        let limit = self.assign("load ptr, ptr @isimud_rt_stack_limit");
        self.assign(&format!("icmp ult ptr {end}, {limit}"))
    }

    /// Emits a panic for when a value is too deep for a function that calls itself.
    fn check_depth(&mut self, action: &str) {
        let is_over = self.is_stack_over();
        let (over, ok) = (self.label("over"), self.label("ok"));
        self.line(&format!("br i1 {is_over}, label %{over}, label %{ok}"));
        self.start_block(over);
        self.panic(&format!("stack overflow while {action}"));
        self.start_block(ok);
    }

    /// Emits a panic for when the function's frame reaches past the stack limit.
    fn check_stack(&mut self, function: &Function) {
        let is_over = self.is_stack_over();
        let reason = format!("stack overflow in `{}`", function.name);
        self.panic_if(&is_over, &reason, function.name_span);
    }

    /// The start of a function whose frame takes this much: a check that comes before the frame.
    fn check_room(&mut self, function: &Function, frame: u64) -> String {
        let message = format!(
            "stack overflow in `{}`{}",
            function.name,
            self.place_text(function.name_span)
        );
        let code = std::mem::take(&mut self.code);
        self.module
            .intrinsics
            .insert("declare ptr @llvm.stacksave()\n".to_string());
        let here = self.assign("call ptr @llvm.stacksave()");
        let here = self.assign(&format!("ptrtoint ptr {here} to i64"));
        let limit = self.assign("load ptr, ptr @isimud_rt_stack_limit");
        let limit = self.assign(&format!("ptrtoint ptr {limit} to i64"));
        let left = self.assign(&format!("sub i64 {here}, {limit}"));
        let is_over = self.assign(&format!("icmp slt i64 {left}, {frame}"));
        let (over, ok) = (self.label("over"), self.label("frame"));
        self.line(&format!("br i1 {is_over}, label %{over}, label %{ok}"));
        self.start_block(over);
        self.panic(&message);
        self.start_block(ok);
        std::mem::replace(&mut self.code, code)
    }

    /// Where something is, as the end of a message.
    fn place_text(&self, span: Span) -> String {
        let source = &self.module.sources[self.file];
        let at = source.location(span.start);
        format!(" at {}:{}:{}", source.name(), at.line, at.column)
    }

    fn panic_if(&mut self, condition: &str, reason: &str, span: Span) {
        let message = format!("{reason}{}", self.place_text(span));
        let panic = self.label("panic");
        let ok = self.label("ok");
        self.line(&format!("br i1 {condition}, label %{panic}, label %{ok}"));
        self.start_block(panic);
        self.panic(&message);
        self.start_block(ok);
    }

    fn panic(&mut self, message: &str) {
        let constant = self.module.constant(message);
        self.line(&format!(
            "call void @isimud_rt_panic(ptr {constant}, i64 {})",
            message.len()
        ));
        self.line("unreachable");
    }
}
