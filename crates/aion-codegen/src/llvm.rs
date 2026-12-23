use std::borrow::Cow;
use std::collections::BTreeSet;
use std::fmt::Write;
use std::ops::Range;

use aion_diagnostics::{SourceFile, Span};
use aion_sema::hir::{
    ArithOp, ArrayId, Asm, CallableId, CompareOp, Expr, ExprKind, Function, FunctionId, Index,
    IntType, Linkage, ListChange, ListId, LocalId, MapId, MapPart, Memory, PointerId, Program,
    Step, Stmt, StructId, SyncKind, SyncOp, Type, ViewId,
};

/// Declarations of `runtime/aion_rt.c`.
const PRELUDE: &str = "\
declare void @aion_rt_print_int(i64)
declare void @aion_rt_print_uint(i64)
declare void @aion_rt_print_float(double)
declare void @aion_rt_print_f32(float)
declare void @aion_rt_print_i128(i64, i64)
declare void @aion_rt_print_u128(i64, i64)
declare void @aion_rt_print_bool(i32)
declare void @aion_rt_print_pointer(ptr)
declare ptr @aion_rt_memory_alloc(i64, i64)
declare void @aion_rt_memory_free(ptr)
declare ptr @aion_rt_memory_resize(ptr, i64, i64)
declare void @aion_rt_memory_copy(ptr, ptr, i64)
declare i32 @aion_rt_items_equal(ptr, i64, ptr, i64, ptr)
declare ptr @aion_rt_string_from_items(ptr, i64, ptr)
declare void @aion_rt_print_string(ptr)
declare void @aion_rt_end_line()
declare void @aion_rt_show()
declare void @aion_rt_string_retain(ptr)
declare void @aion_rt_string_release(ptr)
declare ptr @aion_rt_string_append(ptr, ptr)
declare i32 @aion_rt_string_equals(ptr, ptr)
declare i32 @aion_rt_string_compare(ptr, ptr)
declare i64 @aion_rt_string_count(ptr)
declare ptr @aion_rt_string_part(ptr, i64, i64)
declare ptr @aion_rt_string_from_int(i64)
declare ptr @aion_rt_string_from_uint(i64)
declare ptr @aion_rt_string_from_float(double)
declare ptr @aion_rt_string_from_f32(float)
declare ptr @aion_rt_string_from_i128(i64, i64)
declare ptr @aion_rt_string_from_u128(i64, i64)
declare ptr @aion_rt_string_from_bool(i32)
declare ptr @aion_rt_string_from_pointer(ptr)
declare ptr @aion_rt_string_from_list(ptr)
declare ptr @aion_rt_string_quote(ptr)
declare void @aion_rt_list_retain(ptr)
declare void @aion_rt_list_release(ptr)
declare void @aion_rt_drop(ptr, i64, ptr, ptr)
declare void @aion_rt_track(ptr)
declare ptr @aion_rt_list_own(ptr)
declare void @aion_rt_list_open(ptr, i64)
declare void @aion_rt_list_close(ptr, i64)
declare ptr @aion_rt_list_slice(ptr, i64, i64)
declare i64 @aion_rt_list_find(ptr, ptr)
declare i32 @aion_rt_list_equals(ptr, ptr)
declare i32 @aion_rt_any_equals(ptr, ptr)
declare ptr @aion_rt_list_join(ptr, ptr)
declare void @aion_rt_list_sort(ptr)
declare void @aion_rt_list_reverse(ptr)
declare ptr @aion_rt_list_reserve(ptr, ptr, i64)
declare ptr @aion_rt_string_from_map(ptr)
declare ptr @aion_rt_string_from_entry(ptr, ptr)
declare i64 @aion_rt_map_find(ptr, ptr)
declare ptr @aion_rt_map_own(ptr)
declare ptr @aion_rt_map_add(ptr, ptr, ptr)
declare void @aion_rt_map_remove(ptr, i64)
declare ptr @aion_rt_map_keys(ptr, ptr)
declare ptr @aion_rt_map_values(ptr, ptr)
declare i32 @aion_rt_map_equals(ptr, ptr)
declare double @aion_rt_floor_div(double, double)
declare double @aion_rt_floor_rem(double, double)
declare double @aion_rt_float_power(double, double)
declare i64 @aion_rt_power(i64, i64)
declare i32 @aion_rt_power_fits(i64, i64)
declare void @aion_rt_panic(ptr, i64) noreturn
declare void @aion_rt_raised(ptr, i64)
declare ptr @aion_rt_take_error()
declare ptr @aion_rt_error(ptr)
declare ptr @aion_rt_string_from_error(ptr)
declare ptr @aion_rt_string_from_any(ptr)
declare i64 @aion_rt_int_from_string(ptr, i64, i64, ptr, i64)
declare double @aion_rt_float_from_string(ptr, ptr, i64)
declare float @aion_rt_f32_from_string(ptr, ptr, i64)
declare void @aion_rt_last_raised(ptr, ptr)
declare void @aion_rt_unhandled(ptr)
declare void @aion_rt_handle_retain(ptr)
declare void @aion_rt_handle_release(ptr)
declare void @aion_rt_string_move(ptr)
declare void @aion_rt_list_move(ptr)
declare void @aion_rt_handle_move(ptr)
declare void @aion_rt_cannot_move() noreturn
declare void @aion_rt_lock_output()
declare void @aion_rt_unlock_output()
declare ptr @aion_rt_task_start(ptr, i64, ptr, ptr, ptr)
declare ptr @aion_rt_task_await(ptr, ptr)
declare void @aion_rt_task_finish()
declare ptr @aion_rt_shared_new(ptr, ptr)
declare void @aion_rt_shared_get(ptr, ptr)
declare void @aion_rt_shared_set(ptr, ptr)
declare void @aion_rt_shared_lock(ptr, ptr)
declare void @aion_rt_shared_unlock(ptr, ptr)
declare ptr @aion_rt_channel_new(i64, ptr)
declare void @aion_rt_channel_send(ptr, ptr)
declare ptr @aion_rt_channel_receive(ptr, ptr)
declare i32 @aion_rt_channel_next(ptr, ptr)
declare void @aion_rt_channel_close(ptr)
declare void @aion_rt_start(i32, ptr)
declare i32 @aion_rt_finish()
@aion_rt_empty_list = external global %aion.list
%aion.list = type { i64, i64, i64, ptr }
%aion.view = type { ptr, i64 }
";

/// Generates an LLVM module for a checked program. The module calls the
/// functions defined in `runtime/aion_rt.c`.
///
/// `sources` must hold the file of each module; panic messages cite them.
pub fn generate(program: &Program, sources: &[SourceFile], target: Target) -> String {
    let mut module = Module {
        target,
        attributes: if target == Target::Host { "" } else { " #0" },
        program,
        sources,
        constants: String::new(),
        constant_count: 0,
        tasks: String::new(),
        task_count: 0,
        intrinsics: BTreeSet::new(),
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
            let _ = writeln!(
                functions,
                "@\"{name}\" = internal global {ty} zeroinitializer"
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
        // Functions find the address of a variable where they would have one of their own.
        let _ = writeln!(
            functions,
            "@\"{name}\" = internal {kind} {} {value}\n\
             @\"{name}.at\" = internal constant ptr @\"{name}\"",
            llvm_type(global.ty)
        );
    }
    let mut names: BTreeSet<_> = exported.map(|function| &function.name).collect();
    for (index, function) in program.functions.iter().enumerate() {
        if is_foreign(function) && !names.insert(&function.name) {
            continue;
        }
        functions.push_str(&define(&mut module, index));
    }
    if !program.starts.is_empty() || program.globals.iter().any(|global| global.value.is_none()) {
        functions.push_str(&define_end(&mut module));
    }
    let main = program.main.map(|main| define_main(program, main));
    let main = main.unwrap_or_else(|| define_start(program));
    let intrinsics: String = module.intrinsics.into_iter().collect();
    // Each thread has its own of these.
    let per_thread = if program.has_threads() {
        "thread_local "
    } else {
        ""
    };
    let globals = format!(
        "@aion_rt_stack_limit = external {per_thread}global ptr\n\
         @aion_rt_map_position = external {per_thread}global i64\n"
    );
    format!(
        "{PRELUDE}{globals}{structs}{intrinsics}\n{}{functions}{}\n{main}{}",
        module.constants,
        module.tasks,
        target.attributes()
    )
}

/// Emits the function that C starts a program with.
fn define_main(program: &Program, main: FunctionId) -> String {
    let mut calls = start_calls(program, program.starts.iter().chain([&main]));
    if program.has_threads() {
        // They can still use the variables outside functions.
        calls.push_str("  call void @aion_rt_task_finish()\n");
    }
    if program.globals.iter().any(|global| global.value.is_none()) {
        calls.push_str("  call void @aion.end()\n");
    }
    format!(
        "define i32 @main(i32 %count, ptr %args) {{\nentry:\n  \
         call void @aion_rt_start(i32 %count, ptr %args)\n{calls}  \
         %status = call i32 @aion_rt_finish()\n  ret i32 %status\n}}\n"
    )
}

/// Calls functions whose errors nothing handles.
fn start_calls<'a>(program: &Program, functions: impl Iterator<Item = &'a FunctionId>) -> String {
    let mut calls = String::new();
    for (index, id) in functions.enumerate() {
        let function = &program.functions[id.0];
        let name = symbol(program, function);
        let _ = if function.throws {
            writeln!(
                calls,
                "  %error{index} = call ptr {name}()\n  \
                 call void @aion_rt_unhandled(ptr %error{index})"
            )
        } else {
            writeln!(calls, "  call void {name}()")
        };
    }
    calls
}

/// What a library does when it is loaded, as it has no `main` that would do it.
fn define_start(program: &Program) -> String {
    if program.starts.is_empty() {
        return String::new();
    }
    format!(
        "@llvm.global_ctors = appending global [1 x {{ i32, ptr, ptr }}] \
         [{{ i32, ptr, ptr }} {{ i32 65535, ptr @aion.begin, ptr null }}]\n\n\
         define internal void @aion.begin() {{\nentry:\n{}  ret void\n}}\n",
        start_calls(program, program.starts.iter())
    )
}

/// Emits the function that releases what variables outside functions have, the last first.
fn define_end(module: &mut Module) -> String {
    let program = module.program;
    let mut body = Body::new(module);
    for (index, global) in program.globals.iter().enumerate().rev() {
        if global.value.is_some() {
            continue;
        }
        let name = global_name(program, index);
        for (path, kind) in references(program, global.ty).into_iter().rev() {
            let ty = llvm_type(global.ty);
            let mut place = format!("getelementptr inbounds {ty}, ptr @\"{name}\", i32 0");
            for index in &path {
                let _ = write!(place, ", i32 {index}");
            }
            let slot = body.assign(&place);
            let held = body.assign(&format!("load ptr, ptr {slot}"));
            body.line(&format!("store ptr null, ptr {slot}"));
            body.release(&held, kind);
        }
    }
    body.line("ret void");
    format!(
        "\ndefine internal void @aion.end() {{\nentry:\n{}{}}}\n",
        body.slots, body.code
    )
}

fn define(module: &mut Module, index: usize) -> String {
    let function = &module.program.functions[index];
    if is_foreign(function) {
        let mut params: Vec<_> = function.locals[..function.param_count]
            .iter()
            .map(|param| c_type(param.ty))
            .collect();
        if is_variadic(function) {
            params.push("...".into());
        }
        return format!(
            "\ndeclare {} {}({})\n",
            c_result(function.result),
            symbol(module.program, function),
            params.join(", ")
        );
    }
    if function.is_native {
        let params: Vec<_> = function.locals[..function.param_count]
            .iter()
            .map(|param| llvm_type(param.ty))
            .collect();
        return format!(
            "\ndeclare {} {}({})\n",
            llvm_type(function.result),
            symbol(module.program, function),
            params.join(", ")
        );
    }
    let mut body = Body::new(module);
    body.function = index;
    body.file = function.module;
    for (index, local) in function.locals.iter().enumerate() {
        if local.global.is_some() {
            // It outlives the function.
            continue;
        }
        for (path, kind) in references(body.module.program, local.ty) {
            let place = Place {
                local: index,
                ty: local.ty,
                path,
            };
            body.references.push((place, kind));
        }
    }
    // Variables live in stack slots, which LLVM turns into registers when it
    // optimizes. All are reserved on entry, so none is reserved repeatedly.
    let mut frame = 0;
    for local in function
        .locals
        .iter()
        .filter(|local| local.global.is_none())
    {
        frame += most_bytes(body.module.program, local.ty);
    }
    for (index, local) in function.locals.iter().enumerate() {
        body.line(&match local.global {
            Some(global) => {
                let name = global_name(body.module.program, global);
                let is_known = body.module.program.globals[global].value.is_some();
                let at = if is_known { ".at" } else { "" };
                format!("%v{index} = getelementptr i8, ptr @\"{name}{at}\", i64 0")
            }
            None => format!("%v{index} = alloca {}", llvm_type(local.ty)),
        });
    }
    body.check_stack(function);
    let mut params = Vec::new();
    if in_memory(body.module.program, function.result) {
        params.push("ptr %result".to_string());
    }
    for (index, param) in function.locals[..function.param_count].iter().enumerate() {
        let ty = if function.linkage == Linkage::Aion {
            operand_type(body.module.program, param.ty)
        } else {
            c_type(param.ty)
        };
        params.push(format!("{ty} %p{index}"));
        body.keep(&format!("%p{index}"), param.ty, &format!("%v{index}"));
    }
    // Storing to a variable releases what it held before.
    for (place, _) in body.references.clone() {
        if place.local >= function.param_count {
            let slot = body.address(&place);
            body.line(&format!("store ptr null, ptr {slot}"));
        }
    }

    body.statements(&function.body);
    if !body.terminated {
        // Type checking guarantees that only `void` functions end this way.
        body.leave(None);
    }
    // Once the slots are reserved, there may be no room left even for the panic.
    let early = if frame + body.room > LARGE_FRAME {
        body.check_room(function, frame + body.room)
    } else {
        String::new()
    };
    let section = match &function.section {
        Some(name) => format!(" section \"{}\"", escape(name.as_bytes())),
        None => String::new(),
    };
    let result = if function.linkage == Linkage::Aion {
        returned_type(body.module.program, function)
    } else {
        c_result(function.result)
    };
    format!(
        "\ndefine {}{result} {}({}){}{section} {{\nentry:\n{early}{}{}}}\n",
        // Windows only shows what is marked, and the rest of a library is hidden elsewhere.
        if function.is_exported
            && cfg!(windows)
            && body.module.target == Target::Host
            && body.module.program.main.is_none()
        {
            "dllexport "
        } else if function.is_exported {
            ""
        } else {
            "internal "
        },
        symbol(body.module.program, function),
        params.join(", "),
        body.module.attributes,
        body.slots,
        body.code
    )
}

/// Emits the function that compares two values of a struct. Like all that compare,
/// it borrows them.
fn define_equality(module: &mut Module, id: StructId) -> String {
    let fields = module.program.structs[id.0].fields.clone();
    let ty = Type::Struct(id);
    let mut body = Body::new(module);
    // The values may be as deep as memory allows.
    body.check_depth("comparing two values");
    for (index, field) in fields.iter().enumerate() {
        // The first one tells the variants of an enum apart. The rest is of the same.
        let left = body.extract("%left", ty, &[index]);
        let right = body.extract("%right", ty, &[index]);
        let equal = body.equals(&left, &right, *field);
        let (next, differ) = (body.label("same"), "differ");
        body.line(&format!("br i1 {equal}, label %{next}, label %{differ}"));
        body.start_block(next);
    }
    body.line("ret i32 1");
    body.start_block("differ".to_string());
    body.line("ret i32 0");
    let ty = operand_type(body.module.program, ty);
    format!(
        "\ndefine internal i32 @aion.equal.{}({ty} %left, {ty} %right){} {{\nentry:\n{}{}}}\n",
        id.0, body.module.attributes, body.slots, body.code
    )
}

/// Emits the function that writes a value of a struct, which it takes over.
fn define_text(module: &mut Module, id: StructId) -> String {
    let data = &module.program.structs[id.0];
    let ty = Type::Struct(id);
    let mut body = Body::new(module);
    // The value may be as deep as memory allows.
    body.check_depth("writing a value");
    if data.is_enum {
        let variant = body.extract("%value", ty, &[0]);
        let mut cases = String::new();
        for index in 0..data.shapes.len() {
            let _ = write!(cases, " i32 {index}, label %variant{index}");
        }
        body.line(&format!("switch i32 {variant}, label %variant0 [{cases} ]"));
    } else {
        body.line("br label %variant0");
    }
    for (index, shape) in data.shapes.iter().enumerate() {
        body.start_block(format!("variant{index}"));
        let mut before = shape.name.clone();
        let mut text: Option<String> = None;
        for (at, (field, name)) in shape.fields.iter().enumerate() {
            before.push_str(if at == 0 { "(" } else { ", " });
            // Those of tuples have none.
            if !name.is_empty() {
                let _ = write!(before, "{name}: ");
            }
            let start = body.module.string(&std::mem::take(&mut before));
            let value = body.extract("%value", ty, &[*field]);
            let value = body.text_of(&value, data.fields[*field], true);
            let start = match text {
                Some(text) => body.append(&text, &start, Type::String),
                None => start,
            };
            text = Some(body.append(&start, &value, Type::String));
        }
        if text.is_some() {
            before.push(')');
        }
        let end = body.module.string(&before);
        let text = match text {
            Some(text) => body.append(&text, &end, Type::String),
            None => end,
        };
        body.line(&format!("ret ptr {text}"));
    }
    format!(
        "\ndefine internal ptr @aion.text.{}({} %value) {{\nentry:\n{}{}}}\n",
        id.0,
        operand_type(body.module.program, ty),
        body.slots,
        body.code
    )
}

/// How many bytes a value takes in a stack slot, or a few more.
fn most_bytes(program: &Program, ty: Type) -> u64 {
    match ty {
        Type::Array(ArrayId(id)) => {
            let (element, count) = program.arrays[id];
            let size = match element {
                Type::Int(int) => u64::from(int.bits / 8),
                _ => most_bytes(program, element),
            };
            size.saturating_mul(count).saturating_add(16)
        }
        Type::Struct(id) => program.structs[id.0]
            .fields
            .iter()
            .map(|field| most_bytes(program, *field))
            .fold(16, u64::saturating_add),
        _ => 16,
    }
}

/// Emits what the runtime has to know about the elements of a type of list, as its
/// `AionElement`: their size and how to retain, release, write and compare them.
fn define_element(module: &mut Module, id: ListId) -> String {
    let ty = module.program.lists[id.0];
    let equal = matches!(
        ty,
        Type::Struct(_) | Type::Array(_) | Type::View(_) | Type::Any | Type::Interface(_)
    )
    .then_some(ty);
    // As in `AionKind` of the runtime.
    let kind = match ty {
        Type::Int(IntType { signed: true, .. }) => 1,
        Type::Int(_) | Type::Bool | Type::Pointer(_) | Type::Function(_) => 2,
        Type::Class(_) | Type::Optional(_) | Type::Sync(_) => 2,
        Type::Float(_) => 3,
        Type::String => 4,
        Type::List(_) => 5,
        Type::Map(_) => 6,
        Type::Struct(id) if module.program.structs[id.0].is_ordered => 7,
        _ => 0,
    };
    let name = format!("@aion.list.{}", id.0);
    describe(module, &name, &llvm_type(ty), &[ty], kind, equal)
}

/// The same for the entries of a type of map, whose values `equal` compares.
fn define_entry(module: &mut Module, id: MapId) -> String {
    let (key, value) = module.program.maps[id.0];
    let entry = entry_type(module.program, id);
    let name = format!("@aion.map.{}", id.0);
    describe(module, &name, &entry, &[key, value], 0, Some(value))
}

/// Finds the numbers and strings of a tuple that is a key, and the path to each.
fn find_key_parts(program: &Program, id: StructId, path: &str, found: &mut Vec<(String, Type)>) {
    for (index, ty) in program.structs[id.0].fields.iter().enumerate() {
        let path = format!("{path}, i32 {index}");
        match ty {
            Type::Struct(inner) => find_key_parts(program, *inner, &path, found),
            ty => found.push((path, *ty)),
        }
    }
}

/// Whether a struct has the fields of the objects of a class.
fn is_object(program: &Program, ty: Type) -> bool {
    matches!(ty, Type::Struct(id) if program.structs[id.0].is_class)
}

/// Whether the elements of a list are the fields of objects that can lead back to themselves.
fn is_tracked(program: &Program, types: &[Type]) -> bool {
    matches!(types, [Type::Struct(id)] if program.structs[id.0].is_cyclic)
}

/// Emits an `AionElement` called `name`. `whole` is the LLVM type of the element, which
/// is either a value of the only one of `types`, or a struct with one of each.
fn describe(
    module: &mut Module,
    name: &str,
    whole: &str,
    types: &[Type],
    kind: usize,
    equal: Option<Type>,
) -> String {
    let mut code = String::new();
    let drops = match types {
        [Type::Struct(id)] => module.program.structs[id.0].drops.clone(),
        _ => Vec::new(),
    };
    let mut function = |module: &mut Module, purpose, emit: &dyn Fn(&mut Body, &[String])| {
        let mut body = Body::new(module);
        let mut values = Vec::new();
        if purpose == "release" {
            // Before the fields are read, as it can change them.
            for found in &drops {
                let function = &body.module.program.functions[found.function.0];
                let depth = found.depth;
                let name = symbol(body.module.program, function);
                let (drop, failing) = if function.throws {
                    ("null", name.as_str())
                } else {
                    (name.as_str(), "null")
                };
                body.line(&format!(
                    "call void @aion_rt_drop(ptr %slot, i64 {depth}, ptr {drop}, ptr {failing})"
                ));
            }
        }
        for (index, ty) in types.iter().enumerate() {
            let slot = if types.len() == 1 {
                "%slot".to_string()
            } else {
                body.assign(&format!(
                    "getelementptr {whole}, ptr %slot, i32 0, i32 {index}"
                ))
            };
            values.push(body.load(&slot, *ty));
        }
        emit(&mut body, &values);
        let result = if purpose == "text" { "ptr" } else { "void" };
        let _ = write!(
            code,
            "\ndefine internal {result} {name}.{purpose}(ptr %slot) {{\nentry:\n{}{}}}\n",
            body.slots, body.code
        );
        format!("{name}.{purpose}")
    };
    let mut change = ["null".to_string(), "null".to_string()];
    let has_references = |ty: &Type| !references(module.program, *ty).is_empty();
    if types.iter().any(has_references) || !drops.is_empty() {
        change = [
            function(module, "retain", &|body, values| {
                for (value, ty) in values.iter().zip(types) {
                    body.retain_all(value, *ty);
                }
                body.line("ret void");
            }),
            function(module, "release", &|body, values| {
                for (value, ty) in values.iter().zip(types) {
                    body.release_all(value, *ty, None);
                }
                body.line("ret void");
            }),
        ];
    }
    // Unlike other types, `any` does not limit how deep a value is.
    let is_endless = types
        .iter()
        .any(|ty| ty.is_boxed() || matches!(ty, Type::Class(_) | Type::Optional(_)));
    let text = function(module, "text", &|body, values| {
        if is_endless {
            body.check_depth("writing a value");
        }
        let texts: Vec<_> = values
            .iter()
            .zip(types)
            .map(|(value, ty)| {
                body.retain_all(value, *ty);
                body.text_of(value, *ty, true)
            })
            .collect();
        let text = match texts.as_slice() {
            [key, value] => body.assign(&format!(
                "call ptr @aion_rt_string_from_entry(ptr {key}, ptr {value})"
            )),
            _ => texts[0].clone(),
        };
        body.line(&format!("ret ptr {text}"));
    });
    let mut move_to = "null".to_string();
    if module.program.has_threads() && change[0] != "null" {
        let mut body = Body::new(module);
        if drops.is_empty() {
            for (index, ty) in types.iter().enumerate() {
                let slot = if types.len() == 1 {
                    "%slot".to_string()
                } else {
                    body.assign(&format!(
                        "getelementptr {whole}, ptr %slot, i32 0, i32 {index}"
                    ))
                };
                body.move_all(&slot, *ty);
            }
            body.line("ret void");
        } else {
            body.line("call void @aion_rt_cannot_move()");
            body.line("unreachable");
        }
        move_to = format!("{name}.move");
        let _ = write!(
            code,
            "\ndefine internal void {move_to}(ptr %slot) {{\nentry:\n{}{}}}\n",
            body.slots, body.code
        );
    }
    let equal = equal.map_or("null".to_string(), |ty| {
        let mut body = Body::new(module);
        if is_endless {
            body.check_depth("comparing two values");
        }
        let left = body.load("%left", ty);
        let right = body.load("%right", ty);
        let equal = if is_object(body.module.program, ty) {
            // Two objects are the same if their fields are at the same place.
            body.assign("icmp eq ptr %left, %right")
        } else {
            body.equals(&left, &right, ty)
        };
        let wide = body.assign(&format!("zext i1 {equal} to i32"));
        body.line(&format!("ret i32 {wide}"));
        let _ = write!(
            code,
            "\ndefine internal i32 {name}.equal(ptr %left, ptr %right) {{\nentry:\n{}{}}}\n",
            body.slots, body.code
        );
        format!("{name}.equal")
    });
    let before = match types {
        [ty] if kind == 7 => {
            let mut body = Body::new(module);
            let left = body.load("%left", *ty);
            let right = body.load("%right", *ty);
            let before = body.goes_before(&left, &right, *ty, true);
            let wide = body.assign(&format!("zext i1 {before} to i32"));
            body.line(&format!("ret i32 {wide}"));
            let _ = write!(
                code,
                "\ndefine internal i32 {name}.before(ptr %left, ptr %right) {{\nentry:\n{}{}}}\n",
                body.slots, body.code
            );
            format!("{name}.before")
        }
        _ => "null".to_string(),
    };
    let [retain, release] = change;
    let is_tracked = i32::from(is_tracked(module.program, types));
    let offset =
        |path: &str| format!("ptrtoint (ptr getelementptr ({whole}, ptr null, {path}) to i64)");
    let (key_size, value_offset) = match types {
        [Type::String, _] => ("0".to_string(), offset("i32 0, i32 1")),
        [key, _] => (
            format!(
                "ptrtoint (ptr getelementptr ({}, ptr null, i64 1) to i64)",
                llvm_type(*key)
            ),
            offset("i32 0, i32 1"),
        ),
        _ => ("0".to_string(), "0".to_string()),
    };
    let mut key_parts = "null".to_string();
    if let [Type::Struct(id), _] = types {
        let mut parts = Vec::new();
        find_key_parts(module.program, *id, "i32 0, i32 0", &mut parts);
        let mut numbers = vec![format!("i64 {}", parts.len())];
        for (path, ty) in parts {
            numbers.push(format!("i64 {}", offset(&path)));
            numbers.push(match ty {
                Type::String => "i64 0".to_string(),
                ty => format!(
                    "i64 ptrtoint (ptr getelementptr ({}, ptr null, i64 1) to i64)",
                    llvm_type(ty)
                ),
            });
        }
        key_parts = format!("{name}.key");
        let _ = writeln!(
            code,
            "\n{key_parts} = private constant [{} x i64] [{}]",
            numbers.len(),
            numbers.join(", ")
        );
    }
    let _ = writeln!(
        code,
        "\n{name} = private constant {{ i64, ptr, ptr, ptr, i64, ptr, i64, i64, ptr, i64, ptr, ptr }} {{ \
         i64 {}, ptr {retain}, ptr {release}, ptr {text}, i64 {kind}, ptr {equal}, \
         i64 {key_size}, i64 {value_offset}, ptr {before}, i64 {is_tracked}, ptr {key_parts}, \
         ptr {move_to} }}",
        offset("i64 1")
    );
    code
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

/// The LLVM name of an AION function. The `aion.` prefix keeps it apart from
/// C symbols such as `printf`, and the module's name from other modules.
fn symbol(program: &Program, function: &Function) -> String {
    if function.is_native {
        let module = program.modules[function.module].trim_start_matches("std.");
        return format!("@aion_rt_{module}_{}", function.name);
    }
    // So that a method is not mistaken for a function of a module with the name of its struct.
    let mut name = escape(function.name.replace('.', ":").as_bytes());
    if function.is_exported || is_foreign(function) {
        return format!("@\"{name}\"");
    }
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
    sources: &'a [SourceFile],
    constants: String,
    constant_count: usize,
    /// The functions that run each `async` in its thread, and how many there are.
    tasks: String,
    task_count: usize,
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
/// Strings and lists are counted references. The value of such an expression is
/// always a reference of its own, which must be stored, returned, passed to a
/// function or released exactly once. The same goes for each one in the value of a
/// struct. Functions own their arguments, and so do the functions of the runtime.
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
}

/// The kinds of counted references, by their names in the runtime. A map is released and
/// retained as the list that it is there.
#[derive(Clone, Copy)]
enum Reference {
    String,
    List,
    Handle,
}

impl Reference {
    fn name(self) -> &'static str {
        match self {
            Reference::String => "string",
            Reference::List => "list",
            Reference::Handle => "handle",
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
    Break,
    Continue,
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

    fn loop_statement(&mut self, condition: Option<&Expr>, body: &[Stmt], step: &[Stmt]) {
        let next = self.label("loop");
        let again = if step.is_empty() {
            next.clone()
        } else {
            self.label("step")
        };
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
            cleanups: self.cleanups.len(),
            next: again.clone(),
            end: end.clone(),
            has_break: false,
        });
        self.statements(body);
        self.jump(&again);
        let has_break = self.loops.pop().is_some_and(|labels| labels.has_break);
        if !step.is_empty() {
            self.start_block(again);
            self.statements(step);
            self.jump(&next);
        }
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
            cleanups: self.cleanups.len(),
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
            Stmt::Store { local, path, value } => self.store(&Part::new(*local, path), value),
            Stmt::StoreAll(stores) => self.store_all(stores),
            Stmt::Append { local, path, value } => self.push(&Part::new(*local, path), value),
            Stmt::Return(None) => {
                self.leave(None);
            }
            Stmt::Return(Some(value)) => {
                let result = self.value(value);
                self.leave(Some((&result, value.ty)));
            }
            Stmt::If {
                branches,
                otherwise,
            } => self.if_statement(branches, otherwise),
            Stmt::Loop {
                condition,
                body,
                step,
            } => self.loop_statement(condition.as_ref(), body, step),
            Stmt::Declare(local) => {
                self.release_places(&(local.0..local.0 + 1));
                let ty = self.module.program.functions[self.function].locals[local.0].ty;
                self.clear(&format!("%v{}", local.0), ty);
            }
            Stmt::For {
                variable,
                start,
                end,
                inclusive,
                body,
            } => self.for_statement(*variable, start, end, *inclusive, body),
            Stmt::Throw(error) => {
                let mut value = self.value(error);
                if error.ty == Type::String {
                    value = self.assign(&format!("call ptr @aion_rt_error(ptr {value})"));
                }
                self.note_place(error.span);
                self.fail(&value);
            }
            Stmt::PassOn(error) => {
                let error = self.take_out(*error, Type::Error);
                self.fail(&error);
            }
            Stmt::Try {
                body,
                error,
                handler,
                ..
            } => self.try_statement(body, *error, handler),
            Stmt::Finally { body, error, last } => self.finally_statement(body, *error, last),
            Stmt::Block(statements) => self.statements(statements),
            Stmt::Release(locals) => self.release_block(locals),
            Stmt::Finished(local, classes) => self.finished(*local, *classes),
            Stmt::Break => self.leave_loop(Exit::Break),
            Stmt::Continue => self.leave_loop(Exit::Continue),
            Stmt::Expr(expr) => {
                let value = self.expr(expr);
                if let Some(value) = value {
                    self.release_all(&value, expr.ty, None);
                }
            }
        }
    }

    fn leave_loop(&mut self, exit: Exit) {
        let count = self.cleanups.len();
        let innermost = self.innermost_loop();
        if innermost.cleanups < count {
            return self.clean_up(exit);
        }
        innermost.has_break |= exit == Exit::Break;
        let label = if exit == Exit::Break {
            &innermost.end
        } else {
            &innermost.next
        };
        let label = label.clone();
        self.jump(&label);
    }

    /// Goes to the last block of the innermost `Finally`, after which `exit` goes on.
    fn clean_up(&mut self, exit: Exit) {
        let cleanup = self.cleanups.last_mut().expect("the caller checks it");
        cleanup.exits.insert(exit);
        let (label, slot) = (cleanup.label.clone(), cleanup.slot.clone());
        self.line(&format!("store i32 {}, ptr {slot}", exit as i32));
        self.jump(&label);
    }

    fn finally_statement(&mut self, body: &[Stmt], error: LocalId, last: &[Stmt]) {
        let label = self.label("finally");
        let slot = format!("%{label}.exit");
        for (name, ty) in [("exit", "i32"), ("place", "ptr"), ("length", "i64")] {
            let _ = writeln!(self.slots, "  %{label}.{name} = alloca {ty}");
        }
        self.cleanups.push(Cleanup {
            label: label.clone(),
            error,
            slot: slot.clone(),
            exits: BTreeSet::new(),
        });
        self.statements(body);
        if !self.terminated {
            self.clean_up(Exit::End);
        }
        let exits = self.cleanups.pop().map(|cleanup| cleanup.exits);
        let exits = exits.unwrap_or_default();
        if exits.is_empty() {
            return;
        }
        self.start_block(label.clone());
        self.statements(last);
        if self.terminated {
            return;
        }

        let taken = self.assign(&format!("load i32, ptr {slot}"));
        let end = self.label("endfinally");
        for exit in exits.iter().copied().filter(|exit| *exit != Exit::End) {
            let is_this = self.assign(&format!("icmp eq i32 {taken}, {}", exit as i32));
            let (leaves, next) = (self.label("leaves"), self.label("next"));
            self.line(&format!("br i1 {is_this}, label %{leaves}, label %{next}"));
            self.start_block(leaves);
            match exit {
                Exit::End => {}
                Exit::Error => {
                    // Another error may have been raised and handled since.
                    let place = self.assign(&format!("load ptr, ptr %{label}.place"));
                    let length = self.assign(&format!("load i64, ptr %{label}.length"));
                    self.line(&format!(
                        "call void @aion_rt_raised(ptr {place}, i64 {length})"
                    ));
                    let error = self.take_out(error, Type::Error);
                    self.fail(&error);
                }
                Exit::Return => {
                    let function = &self.module.program.functions[self.function];
                    let (kept, ty) = (function.kept_result, function.result);
                    match kept {
                        Some(kept) => {
                            let result = self.take_out(kept, ty);
                            self.leave(Some((&result, ty)));
                        }
                        None => self.leave(None),
                    }
                }
                Exit::Break | Exit::Continue => self.leave_loop(exit),
            }
            self.start_block(next);
        }
        if exits.contains(&Exit::End) {
            self.jump(&end);
            self.start_block(end);
        } else {
            self.line("unreachable");
            self.terminated = true;
        }
    }

    /// Takes the value out of a variable, which then has no references.
    fn finished(&mut self, local: LocalId, classes: Option<usize>) {
        let program = self.module.program;
        let has_drops = match program.functions[self.function].locals[local.0].ty {
            Type::Class(id) => !program.structs[id.0].drops.is_empty(),
            _ => false,
        };
        if has_drops {
            let object = self.assign(&format!("load ptr, ptr %v{}", local.0));
            let place = self.assign(&format!(
                "getelementptr inbounds %aion.list, ptr {object}, i32 0, i32 2"
            ));
            // As the runtime reads it.
            let kept = classes.map_or(1, |classes| -1 - classes as i64);
            self.line(&format!("store i64 {kept}, ptr {place}"));
        }
    }

    fn take_out(&mut self, local: LocalId, ty: Type) -> String {
        let slot = format!("%v{}", local.0);
        let value = self.load(&slot, ty);
        self.clear(&slot, ty);
        value
    }

    /// Puts a value in a variable that has none.
    fn put_in(&mut self, local: LocalId, ty: Type, value: &str) {
        let held = self.take_out(local, ty);
        self.keep(value, ty, &format!("%v{}", local.0));
        self.release_all(&held, ty, None);
    }

    /// Releases the function's variables and returns a result, if it has one.
    fn leave(&mut self, result: Option<(&str, Type)>) {
        if !self.cleanups.is_empty() {
            let kept = self.module.program.functions[self.function].kept_result;
            if let (Some(kept), Some((value, ty))) = (kept, result) {
                self.put_in(kept, ty, value);
            }
            return self.clean_up(Exit::Return);
        }
        self.release_variables();
        let function = &self.module.program.functions[self.function];
        let returned = returned_type(self.module.program, function);
        let result = result.filter(|(value, ty)| {
            let is_elsewhere = in_memory(self.module.program, *ty);
            if is_elsewhere {
                self.keep(value, *ty, "%result");
            }
            !is_elsewhere
        });
        let value = match result {
            None if function.throws => "null".to_string(),
            None => String::new(),
            // Without an error, its pointer is null.
            Some((value, ty)) if function.throws => {
                let ty = llvm_type(ty);
                self.assign(&format!(
                    "insertvalue {returned} zeroinitializer, {ty} {value}, 0"
                ))
            }
            Some((value, _)) => value.to_string(),
        };
        self.line(format!("ret {returned} {value}").trim_end());
        self.terminated = true;
    }

    /// Releases what the variables of a block have, which then have nothing. Without a
    /// `drop` it makes no difference when that happens, so the function does it at its end.
    fn release_block(&mut self, locals: &Range<usize>) {
        let program = self.module.program;
        if program.structs.iter().all(|found| found.drops.is_empty()) {
            return;
        }
        self.release_places(locals);
    }

    fn release_places(&mut self, locals: &Range<usize>) {
        for (place, kind) in self.references.clone().into_iter().rev() {
            if locals.contains(&place.local) {
                let slot = self.address(&place);
                let held = self.assign(&format!("load ptr, ptr {slot}"));
                self.line(&format!("store ptr null, ptr {slot}"));
                self.release(&held, kind);
            }
        }
    }

    /// The last ones first, as they can depend on those before them.
    fn release_variables(&mut self) {
        for (place, kind) in self.references.clone().into_iter().rev() {
            let slot = self.address(&place);
            let held = self.assign(&format!("load ptr, ptr {slot}"));
            self.release(&held, kind);
        }
    }

    /// Goes to the handler of an error, whose reference it takes over, or returns it.
    fn fail(&mut self, error: &str) {
        for (value, ty) in self.waiting.clone().into_iter().rev() {
            self.release_all(&value, ty, None);
        }
        let around = self.tries.last().map_or(0, |handler| handler.cleanups);
        if self.cleanups.len() > around {
            let cleanup = &self.cleanups[self.cleanups.len() - 1];
            let (label, kept) = (cleanup.label.clone(), cleanup.error);
            self.put_in(kept, Type::Error, error);
            self.line(&format!(
                "call void @aion_rt_last_raised(ptr %{label}.place, ptr %{label}.length)"
            ));
            return self.clean_up(Exit::Error);
        }
        if let Some(handler) = self.tries.last() {
            let (label, slot) = (handler.label.clone(), format!("%v{}", handler.error.0));
            let held = self.assign(&format!("load ptr, ptr {slot}"));
            self.line(&format!("store ptr {error}, ptr {slot}"));
            self.release(&held, Reference::List);
            self.jump(&label);
            return;
        }
        self.release_variables();
        let function = &self.module.program.functions[self.function];
        let returned = returned_type(self.module.program, function);
        let value = if returned == "ptr" {
            error.to_string()
        } else {
            self.assign(&format!(
                "insertvalue {returned} zeroinitializer, ptr {error}, 1"
            ))
        };
        self.line(&format!("ret {returned} {value}"));
        self.terminated = true;
    }

    /// Leaves if there is an error. `raised` is where, if that was not noted yet.
    fn check_error(&mut self, error: &str, raised: Option<Span>) {
        let failed = self.assign(&format!("icmp ne ptr {error}, null"));
        let (failure, ok) = (self.label("failed"), self.label("ok"));
        self.line(&format!("br i1 {failed}, label %{failure}, label %{ok}"));
        self.start_block(failure);
        if let Some(span) = raised {
            self.note_place(span);
        }
        self.fail(error);
        self.start_block(ok);
    }

    /// Leaves if the function of the runtime that was just called failed. Its result
    /// then has no references.
    fn check_runtime_error(&mut self, span: Span) {
        let error = self.assign("call ptr @aion_rt_take_error()");
        self.check_error(&error, Some(span));
    }

    /// Tells the runtime where an error was raised.
    fn note_place(&mut self, span: Span) {
        let place = self.place_text(span);
        let constant = self.module.constant(&place);
        self.line(&format!(
            "call void @aion_rt_raised(ptr {constant}, i64 {})",
            place.len()
        ));
    }

    fn try_statement(&mut self, body: &[Stmt], error: LocalId, handler: &[Stmt]) {
        let label = self.label("catch");
        let end = self.label("endtry");
        self.tries.push(Handler {
            cleanups: self.cleanups.len(),
            label: label.clone(),
            error,
        });
        self.statements(body);
        self.tries.pop();
        let mut reaches_end = !self.terminated;
        self.jump(&end);
        self.start_block(label);
        self.statements(handler);
        reaches_end |= !self.terminated;
        self.jump(&end);
        if reaches_end {
            self.start_block(end);
        }
    }

    /// Notes that a value waits while others are evaluated.
    fn hold(&mut self, value: &str, ty: Type) {
        self.waiting.push((value.to_string(), ty));
    }

    fn release(&mut self, reference: &str, kind: Reference) {
        let kind = kind.name();
        self.line(&format!(
            "call void @aion_rt_{kind}_release(ptr {reference})"
        ));
    }

    /// Releases every reference in a value, except those in the field `kept`.
    fn release_all(&mut self, value: &str, ty: Type, kept: Option<usize>) {
        for (path, kind) in references(self.module.program, ty) {
            if kept.is_none() || path.first().copied() != kept {
                let reference = self.extract(value, ty, &path);
                self.release(&reference, kind);
            }
        }
    }

    /// Adds a new reference for each in a value.
    fn retain_all(&mut self, value: &str, ty: Type) {
        for (path, kind) in references(self.module.program, ty) {
            let reference = self.extract(value, ty, &path);
            let kind = kind.name();
            self.line(&format!(
                "call void @aion_rt_{kind}_retain(ptr {reference})"
            ));
        }
    }

    /// Takes the part of a value that `path` leads to.
    fn extract(&mut self, value: &str, ty: Type, path: &[usize]) -> String {
        if path.is_empty() {
            return value.to_string();
        }
        if in_memory(self.module.program, ty) {
            let mut instruction = format!(
                "getelementptr inbounds {}, ptr {value}, i32 0",
                llvm_type(ty)
            );
            let mut inner = ty;
            for index in path {
                let _ = write!(instruction, ", i32 {index}");
                inner = self.step_type(inner, &StepRef::Field(*index));
            }
            let slot = self.assign(&instruction);
            return self.load(&slot, inner);
        }
        let mut instruction = format!("extractvalue {} {value}", llvm_type(ty));
        for index in path {
            let _ = write!(instruction, ", {index}");
        }
        self.assign(&instruction)
    }

    /// Reads the value at an address. One in memory is copied, as the original may change.
    fn load(&mut self, slot: &str, ty: Type) -> String {
        if in_memory(self.module.program, ty) {
            let copy = self.room_for(ty);
            self.keep(slot, ty, &copy);
            return copy;
        }
        self.assign(&format!("load {}, ptr {slot}", llvm_type(ty)))
    }

    /// Writes a value to an address.
    fn keep(&mut self, value: &str, ty: Type, slot: &str) {
        if in_memory(self.module.program, ty) {
            let size = size_of(ty);
            self.line(&format!(
                "call void @llvm.memcpy.p0.p0.i64(ptr {slot}, ptr {value}, i64 {size}, i1 false)"
            ));
            self.module
                .intrinsics
                .insert("declare void @llvm.memcpy.p0.p0.i64(ptr, ptr, i64, i1)\n".to_string());
            return;
        }
        self.line(&format!("store {} {value}, ptr {slot}", llvm_type(ty)));
    }

    /// Makes all bytes at an address zero.
    fn clear(&mut self, slot: &str, ty: Type) {
        if in_memory(self.module.program, ty) {
            let size = size_of(ty);
            self.line(&format!(
                "call void @llvm.memset.p0.i64(ptr {slot}, i8 0, i64 {size}, i1 false)"
            ));
            self.module
                .intrinsics
                .insert("declare void @llvm.memset.p0.i64(ptr, i8, i64, i1)\n".to_string());
            return;
        }
        self.line(&format!(
            "store {} zeroinitializer, ptr {slot}",
            llvm_type(ty)
        ));
    }

    /// Reserves memory for a value on entry, since a loop would reserve it again each time.
    fn room_for(&mut self, ty: Type) -> String {
        let slot = format!("%{}", self.label("room"));
        self.room += most_bytes(self.module.program, ty);
        let _ = writeln!(self.slots, "  {slot} = alloca {}", llvm_type(ty));
        slot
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

    /// Finds the address of a part of a variable. To change it, `is_changed` makes
    /// sure that nothing else shares the lists on the way.
    fn locate(&mut self, part: &Part, is_changed: bool) -> String {
        let indexes = self.indexes(part);
        self.locate_at(part, &indexes, is_changed)
    }

    /// Evaluates the indexes and keys of a part, from left to right. The keys wait until
    /// `locate_at` uses them.
    fn indexes(&mut self, part: &Part) -> Vec<String> {
        let mut indexes = Vec::new();
        for step in &part.path {
            match step {
                StepRef::Field(_) | StepRef::Deref(_) => {}
                StepRef::Index(index) => indexes.push(self.index(index)),
                StepRef::Key(key) => {
                    let value = self.value(key);
                    self.hold(&value, key.ty);
                    indexes.push(value);
                }
            }
        }
        indexes
    }

    /// Like `locate`, with the indexes already evaluated.
    fn locate_at(&mut self, part: &Part, indexes: &[String], is_changed: bool) -> String {
        self.locate_or_add(part, indexes, is_changed, false)
    }

    /// Like `locate_at`. With `adds`, a key in the last step is added if it is missing.
    fn locate_or_add(
        &mut self,
        part: &Part,
        indexes: &[String],
        is_changed: bool,
        adds: bool,
    ) -> String {
        for step in &part.path {
            if matches!(step, StepRef::Key(_)) {
                self.waiting.pop();
            }
        }
        let mut indexes = indexes.iter();
        let mut ty = self.module.program.functions[self.function].locals[part.local.0].ty;
        let mut slot = format!("%v{}", part.local.0);
        for (at, step) in part.path.iter().enumerate() {
            match step {
                StepRef::Field(index) => {
                    let whole = llvm_type(ty);
                    slot = self.assign(&format!(
                        "getelementptr inbounds {whole}, ptr {slot}, i32 0, i32 {index}"
                    ));
                }
                StepRef::Deref(span) if matches!(ty, Type::Class(_) | Type::Optional(_)) => {
                    let object = self.assign(&format!("load ptr, ptr {slot}"));
                    self.needs_object(&object, ty, *span);
                    slot = self.element(&object, self.step_type(ty, step), "0");
                }
                StepRef::Deref(span) => slot = self.follow(&slot, *span),
                StepRef::Index(index) if matches!(ty, Type::Pointer(_)) => {
                    let value = indexes.next().expect("each index was evaluated");
                    let start = self.follow(&slot, index.value.span);
                    slot = self.moved(&start, self.step_type(ty, step), value);
                }
                StepRef::Index(index) if matches!(ty, Type::Array(_) | Type::View(_)) => {
                    let value = indexes.next().expect("each index was evaluated");
                    let (first, length) = if let Type::View(_) = ty {
                        let view = self.load(&slot, ty);
                        self.parts_of_view(&view)
                    } else {
                        (slot, array_length(self.module.program, ty))
                    };
                    let position = self.position_in(&length, index, value);
                    slot = self.moved(&first, self.step_type(ty, step), &position);
                }
                StepRef::Index(index) => {
                    let mut list = self.assign(&format!("load ptr, ptr {slot}"));
                    let value = indexes.next().expect("each index was evaluated");
                    let position = self.position(&list, index, value);
                    if is_changed {
                        list = self.assign(&format!("call ptr @aion_rt_list_own(ptr {list})"));
                        self.line(&format!("store ptr {list}, ptr {slot}"));
                    }
                    slot = self.element(&list, self.step_type(ty, step), &position);
                }
                StepRef::Key(key) => {
                    let mut map = self.assign(&format!("load ptr, ptr {slot}"));
                    let value = indexes.next().expect("each key was evaluated");
                    if adds && at + 1 == part.path.len() {
                        slot = self.add_key(&slot, &map, ty, value);
                    } else {
                        let position = self.find_key(&map, key.ty, value);
                        self.needs_key(&position, key.span);
                        self.release_all(value, key.ty, None);
                        if is_changed {
                            map = self.assign(&format!("call ptr @aion_rt_map_own(ptr {map})"));
                            self.line(&format!("store ptr {map}, ptr {slot}"));
                        }
                        slot = self.map_value(&map, ty, &position);
                    }
                }
            }
            ty = self.step_type(ty, step);
        }
        slot
    }

    /// Calls a function of `std.memory`.
    fn memory(&mut self, action: Memory, ty: Type, args: &[Expr], span: Span) -> Option<String> {
        let size = size_of(ty);
        let values: Vec<_> = args.iter().map(|arg| self.value(arg)).collect();
        if matches!(
            action,
            Memory::Alloc | Memory::TryAlloc | Memory::Resize | Memory::Copy
        ) {
            let count = values.last().expect("the last argument is the count");
            let is_negative = self.assign(&format!("icmp slt i64 {count}, 0"));
            self.panic_if(&is_negative, "the number of values is negative", span);
        }
        match action {
            Memory::SizeOf => return Some(size),
            Memory::ReadVolatile => {
                self.needs_target(&values[0], span);
                let load = format!("load volatile {}, ptr {}", llvm_type(ty), values[0]);
                return Some(self.assign(&load));
            }
            Memory::WriteVolatile => {
                self.needs_target(&values[0], span);
                self.line(&format!(
                    "store volatile {} {}, ptr {}",
                    llvm_type(ty),
                    values[1],
                    values[0]
                ));
                return None;
            }
            Memory::Free => {
                self.line(&format!(
                    "call void @aion_rt_memory_free(ptr {})",
                    values[0]
                ));
                return None;
            }
            Memory::Copy => {
                let [from, to, count] = &values[..] else {
                    unreachable!("`copy` takes three arguments");
                };
                for pointer in [from, to] {
                    self.needs_target(pointer, span);
                }
                self.module.intrinsics.insert(
                    "declare { i64, i1 } @llvm.smul.with.overflow.i64(i64, i64)\n".to_string(),
                );
                let product = self.assign(&format!(
                    "call {{ i64, i1 }} @llvm.smul.with.overflow.i64(i64 {count}, i64 {size})"
                ));
                let is_over = self.assign(&format!("extractvalue {{ i64, i1 }} {product}, 1"));
                self.panic_if(&is_over, "there are too many values to copy", span);
                let bytes = self.assign(&format!("extractvalue {{ i64, i1 }} {product}, 0"));
                self.line(&format!(
                    "call void @aion_rt_memory_copy(ptr {to}, ptr {from}, i64 {bytes})"
                ));
                return None;
            }
            Memory::Alloc | Memory::TryAlloc | Memory::Resize => {}
        }
        let given = match action {
            Memory::Resize => format!(
                "@aion_rt_memory_resize(ptr {}, i64 {}, i64 {size})",
                values[0], values[1]
            ),
            _ => format!("@aion_rt_memory_alloc(i64 {}, i64 {size})", values[0]),
        };
        let pointer = self.assign(&format!("call ptr {given}"));
        if action != Memory::TryAlloc {
            let is_null = self.assign(&format!("icmp eq ptr {pointer}, null"));
            self.panic_if(&is_null, "out of memory", span);
        }
        Some(pointer)
    }

    /// Loads a pointer that is about to be used, which panics if it is null.
    fn follow(&mut self, slot: &str, span: Span) -> String {
        let pointer = self.assign(&format!("load ptr, ptr {slot}"));
        self.needs_target(&pointer, span);
        pointer
    }

    /// Panics if there is no object, which only some types allow.
    fn needs_object(&mut self, object: &str, ty: Type, span: Span) {
        if matches!(ty, Type::Optional(_)) {
            let is_null = self.assign(&format!("icmp eq ptr {object}, null"));
            self.panic_if(&is_null, "the object is `null`", span);
        }
    }

    fn needs_target(&mut self, pointer: &str, span: Span) {
        let is_null = self.assign(&format!("icmp eq ptr {pointer}, null"));
        self.panic_if(&is_null, "the pointer is `null`", span);
    }

    /// The address so many values of a type after another one.
    fn moved(&mut self, start: &str, ty: Type, places: &str) -> String {
        let ty = llvm_type(ty);
        self.assign(&format!("getelementptr {ty}, ptr {start}, i64 {places}"))
    }

    /// The type that a step from this type leads to.
    fn step_type(&self, ty: Type, step: &StepRef) -> Type {
        match (step, ty) {
            (StepRef::Field(index), Type::Struct(StructId(id))) => {
                self.module.program.structs[id].fields[*index]
            }
            (StepRef::Field(_), _) => unreachable!("only structs have fields"),
            (StepRef::Index(_) | StepRef::Deref(_), _) => element_type(self.module.program, ty),
            (StepRef::Key(_), _) => self.module.program.maps[map_id(ty).0].1,
        }
    }

    fn type_of(&self, part: &Part) -> Type {
        let local = self.module.program.functions[self.function].locals[part.local.0].ty;
        part.path
            .iter()
            .fold(local, |ty, step| self.step_type(ty, step))
    }

    /// Puts a key in memory for the runtime.
    fn key_slot(&mut self, ty: Type, key: &str) -> String {
        let slot = format!("%{}", self.label("key"));
        self.room += most_bytes(self.module.program, ty);
        let ty = llvm_type(ty);
        // Reserved on entry, since a loop would reserve it again each time. The runtime
        // reads all bytes of a key.
        let _ = writeln!(self.slots, "  {slot} = alloca {ty}");
        self.line(&format!("store {ty} {key}, ptr {slot}"));
        slot
    }

    /// The position of a key, which it borrows, in a map. Negative if there is none.
    fn find_key(&mut self, map: &str, ty: Type, key: &str) -> String {
        let slot = self.key_slot(ty, key);
        self.assign(&format!(
            "call i64 @aion_rt_map_find(ptr {map}, ptr {slot})"
        ))
    }

    fn needs_key(&mut self, position: &str, span: Span) {
        let is_absent = self.assign(&format!("icmp slt i64 {position}, 0"));
        self.panic_if(&is_absent, "the map does not have this key", span);
    }

    /// The address of the value of the entry at a position.
    fn map_value(&mut self, map: &str, ty: Type, position: &str) -> String {
        let entry = entry_type(self.module.program, map_id(ty));
        let first = self.assign(&format!("getelementptr %aion.list, ptr {map}, i64 1"));
        self.assign(&format!(
            "getelementptr {entry}, ptr {first}, i64 {position}, i32 1"
        ))
    }

    /// Makes sure that the map at an address has a key, which it takes over. Returns the
    /// address of its value.
    fn add_key(&mut self, slot: &str, map: &str, ty: Type, key: &str) -> String {
        let map = self.add_to_map(map, ty, key);
        self.line(&format!("store ptr {map}, ptr {slot}"));
        self.added_value(&map, ty)
    }

    fn add_to_map(&mut self, map: &str, ty: Type, key: &str) -> String {
        let id = map_id(ty);
        let key = self.key_slot(self.module.program.maps[id.0].0, key);
        self.assign(&format!(
            "call ptr @aion_rt_map_add(ptr {map}, ptr @aion.map.{}, ptr {key})",
            id.0
        ))
    }

    /// The address of the value of the key added last.
    fn added_value(&mut self, map: &str, ty: Type) -> String {
        let position = self.assign("load i64, ptr @aion_rt_map_position");
        self.map_value(map, ty, &position)
    }

    /// Stores a value at an address and releases the one that was there.
    fn replace(&mut self, slot: &str, value: &str, ty: Type) {
        let has_references = !references(self.module.program, ty).is_empty();
        let held = has_references.then(|| self.load(slot, ty));
        self.keep(value, ty, slot);
        if let Some(held) = held {
            self.release_all(&held, ty, None);
        }
    }

    /// Reads the value of a key, or gives another one if there is none.
    fn get(&mut self, map: &Expr, key: &Expr, otherwise: &Expr) -> String {
        let held = self.value(map);
        self.hold(&held, map.ty);
        let wanted = self.value(key);
        self.hold(&wanted, key.ty);
        let other = self.value(otherwise);
        self.waiting.pop();
        self.waiting.pop();
        let ty = operand_type(self.module.program, otherwise.ty);
        let position = self.find_key(&held, key.ty, &wanted);
        let is_absent = self.assign(&format!("icmp slt i64 {position}, 0"));
        let from = self.block.clone();
        let (found, done) = (self.label("found"), self.label("done"));
        self.line(&format!("br i1 {is_absent}, label %{done}, label %{found}"));
        self.start_block(found.clone());
        let slot = self.map_value(&held, map.ty, &position);
        let value = self.load(&slot, otherwise.ty);
        self.retain_all(&value, otherwise.ty);
        self.release_all(&other, otherwise.ty, None);
        self.line(&format!("br label %{done}"));
        self.start_block(done);
        let result = self.assign(&format!(
            "phi {ty} [ {other}, %{from} ], [ {value}, %{found} ]"
        ));
        self.release_all(&wanted, key.ty, None);
        self.release(&held, Reference::List);
        result
    }

    /// Evaluates an index and extends it to 64 bits.
    fn index(&mut self, index: &Index) -> String {
        let value = self.value(&index.value);
        let int = index_type(index);
        if int.bits == 64 {
            return value;
        }
        if int.bits == 128 {
            // No list is as long as these limits, so the index stays out of range.
            let sign = sign_letter(int);
            let mut value = value;
            for (name, limit) in [("min", i128::from(i64::MAX)), ("max", i128::from(i64::MIN))] {
                if name == "max" && !int.signed {
                    continue;
                }
                let intrinsic = format!("@llvm.{sign}{name}.i128");
                self.module
                    .intrinsics
                    .insert(format!("declare i128 {intrinsic}(i128, i128)\n"));
                value = self.assign(&format!(
                    "call i128 {intrinsic}(i128 {value}, i128 {limit})"
                ));
            }
            return self.assign(&format!("trunc i128 {value} to i64"));
        }
        let extend = if int.signed { "sext" } else { "zext" };
        let narrow = llvm_type(index.value.ty);
        self.assign(&format!("{extend} {narrow} {value} to i64"))
    }

    /// Makes a negative index count from the end, if it does.
    fn count_from_end(&mut self, index: &Index, value: &str, length: &str) -> String {
        if !index.from_end || !index_type(index).signed {
            return value.to_string();
        }
        let is_negative = self.assign(&format!("icmp slt i64 {value}, 0"));
        let from_end = self.assign(&format!("add i64 {value}, {length}"));
        self.assign(&format!(
            "select i1 {is_negative}, i64 {from_end}, i64 {value}"
        ))
    }

    /// Checks that a list has an element at an evaluated index. Returns its position.
    fn position(&mut self, list: &str, index: &Index, value: &str) -> String {
        let length = self.length(list);
        self.position_in(&length, index, value)
    }

    /// The same for anything with this length.
    fn position_in(&mut self, length: &str, index: &Index, value: &str) -> String {
        let position = self.count_from_end(index, value, length);
        // As unsigned numbers, negative ones are larger than any length.
        let is_outside = self.assign(&format!("icmp uge i64 {position}, {length}"));
        self.panic_if(&is_outside, OUT_OF_RANGE, index.value.span);
        position
    }

    /// The position between two elements, or at an end, that an evaluated index stands
    /// for. At the high level those outside the list stand for its ends.
    fn boundary(&mut self, length: &str, index: &Index, value: &str) -> String {
        let mut position = self.count_from_end(index, value, length);
        if !index.from_end {
            let is_outside = self.assign(&format!("icmp ugt i64 {position}, {length}"));
            self.panic_if(&is_outside, OUT_OF_RANGE, index.value.span);
            return position;
        }
        if index_type(index).signed {
            let is_negative = self.assign(&format!("icmp slt i64 {position}, 0"));
            position = self.assign(&format!("select i1 {is_negative}, i64 0, i64 {position}"));
        }
        let is_outside = self.assign(&format!("icmp ugt i64 {position}, {length}"));
        self.assign(&format!(
            "select i1 {is_outside}, i64 {length}, i64 {position}"
        ))
    }

    /// The address of the first element of a view and its length.
    fn parts_of_view(&mut self, view: &str) -> (String, String) {
        let first = self.assign(&format!("extractvalue %aion.view {view}, 0"));
        let length = self.assign(&format!("extractvalue %aion.view {view}, 1"));
        (first, length)
    }

    /// Where the elements of an array or a view are, how many, and their `AionElement`.
    fn items(&mut self, value: &str, ty: Type) -> (String, String, String) {
        let program = self.module.program;
        let (first, length) = match ty {
            Type::View(_) => self.parts_of_view(value),
            _ => (value.to_string(), array_length(program, ty)),
        };
        let element = element_type(program, ty);
        let list = program.lists.iter().position(|known| *known == element);
        let list = list.expect("each array and view has a list like it");
        (first, length, format!("@aion.list.{list}"))
    }

    /// Makes a view of so many elements, or of a part of another view.
    fn view(
        &mut self,
        base: &Expr,
        length: Option<u64>,
        start: Option<&Index>,
        end: Option<&Index>,
        span: Span,
    ) -> String {
        let value = self.value(base);
        let start = start.map(|start| (start, self.index(start)));
        let end = end.map(|end| (end, self.index(end)));
        let (first, length) = match (base.ty, length) {
            (Type::View(_), _) => self.parts_of_view(&value),
            (_, Some(length)) => (value, length.to_string()),
            (_, None) => {
                self.needs_target(&value, span);
                (value, String::new())
            }
        };
        let limit = |body: &mut Self, given: Option<(&Index, String)>, otherwise: &str| match given
        {
            Some((_, value)) if length.is_empty() => value,
            Some((index, value)) => body.boundary(&length, index, &value),
            None => otherwise.to_string(),
        };
        let is_strict = start.as_ref().is_none_or(|(index, _)| !index.from_end);
        let from = limit(self, start, "0");
        let to = limit(self, end, &length);
        let is_backwards = self.assign(&format!("icmp sgt i64 {from}, {to}"));
        let mut count = self.assign(&format!("sub i64 {to}, {from}"));
        if is_strict {
            self.panic_if(&is_backwards, OUT_OF_RANGE, span);
        } else {
            count = self.assign(&format!("select i1 {is_backwards}, i64 0, i64 {count}"));
        }
        let element = element_type(self.module.program, base.ty);
        let first = self.moved(&first, element, &from);
        let view = self.assign(&format!("insertvalue %aion.view undef, ptr {first}, 0"));
        self.assign(&format!("insertvalue %aion.view {view}, i64 {count}, 1"))
    }

    fn slice(&mut self, list: &Expr, start: Option<&Index>, end: Option<&Index>) -> String {
        let value = self.value(list);
        self.hold(&value, list.ty);
        let start = start.map(|start| (start, self.index(start)));
        let end = end.map(|end| (end, self.index(end)));
        self.waiting.pop();
        let is_text = list.ty == Type::String;
        let length = if is_text {
            self.assign(&format!("call i64 @aion_rt_string_count(ptr {value})"))
        } else {
            self.length(&value)
        };
        let first = match &start {
            Some((index, value)) => self.boundary(&length, index, value),
            None => "0".to_string(),
        };
        let last = match &end {
            Some((index, value)) => self.boundary(&length, index, value),
            None => length,
        };
        if let Some((index, _)) = start.filter(|(index, _)| !index.from_end) {
            let is_backwards = self.assign(&format!("icmp ugt i64 {first}, {last}"));
            self.panic_if(&is_backwards, OUT_OF_RANGE, index.value.span);
        }
        if is_text {
            let part = self.assign(&format!(
                "call ptr @aion_rt_string_part(ptr {value}, i64 {first}, i64 {last})"
            ));
            self.release(&value, Reference::String);
            return part;
        }
        self.assign(&format!(
            "call ptr @aion_rt_list_slice(ptr {value}, i64 {first}, i64 {last})"
        ))
    }

    /// Changes the list in a part of a variable. Returns the element that `Pop` gives.
    fn change(&mut self, part: &Part, change: &ListChange, span: Span) -> Option<String> {
        let indexes = self.indexes(part);
        let ty = self.type_of(part);
        if let ListChange::RemoveKey(key) = change {
            let value = self.value(key);
            let slot = self.locate_at(part, &indexes, true);
            let map = self.assign(&format!("load ptr, ptr {slot}"));
            let position = self.find_key(&map, key.ty, &value);
            self.needs_key(&position, key.span);
            self.release_all(&value, key.ty, None);
            let own = self.assign(&format!("call ptr @aion_rt_map_own(ptr {map})"));
            self.line(&format!("store ptr {own}, ptr {slot}"));
            self.line(&format!(
                "call void @aion_rt_map_remove(ptr {own}, i64 {position})"
            ));
            return None;
        }
        let element = match ty {
            // Only `Clear` is left, which needs none.
            Type::Map(_) => Type::Void,
            _ => element_type(self.module.program, ty),
        };
        match change {
            ListChange::Insert(index, value) => {
                let at = self.index(index);
                let new = self.value(value);
                let slot = self.locate_at(part, &indexes, true);
                let list = self.assign(&format!("load ptr, ptr {slot}"));
                let length = self.length(&list);
                let position = self.boundary(&length, index, &at);
                let list = self.reserve(&list, ty, 1);
                self.line(&format!("store ptr {list}, ptr {slot}"));
                self.line(&format!(
                    "call void @aion_rt_list_open(ptr {list}, i64 {position})"
                ));
                let place = self.element(&list, element, &position);
                self.keep(&new, element, &place);
                None
            }
            ListChange::Pop(index) => {
                let at = index.as_ref().map(|index| (index, self.index(index)));
                let slot = self.locate_at(part, &indexes, true);
                let list = self.assign(&format!("load ptr, ptr {slot}"));
                let position = if let Some((index, value)) = at {
                    self.position(&list, index, &value)
                } else {
                    let length = self.length(&list);
                    let is_empty = self.assign(&format!("icmp eq i64 {length}, 0"));
                    self.panic_if(&is_empty, "cannot take an element from an empty list", span);
                    self.assign(&format!("sub i64 {length}, 1"))
                };
                Some(self.take(&slot, element, &position))
            }
            ListChange::Remove(wanted) => {
                let value = self.value(wanted);
                let slot = self.locate_at(part, &indexes, true);
                let list = self.assign(&format!("load ptr, ptr {slot}"));
                let position = self.find(&list, &value);
                self.release(&value, Reference::List);
                let is_absent = self.assign(&format!("icmp slt i64 {position}, 0"));
                self.panic_if(&is_absent, "the list does not have this value", span);
                let removed = self.take(&slot, element, &position);
                self.release_all(&removed, element, None);
                None
            }
            ListChange::RemoveKey(_) => unreachable!("handled above"),
            ListChange::Sort | ListChange::Reverse => {
                let slot = self.locate_at(part, &indexes, true);
                let list = self.own(&slot);
                let name = if *change == ListChange::Sort {
                    "sort"
                } else {
                    "reverse"
                };
                self.line(&format!("call void @aion_rt_list_{name}(ptr {list})"));
                None
            }
            ListChange::Clear => {
                let slot = self.locate_at(part, &indexes, true);
                let list = self.assign(&format!("load ptr, ptr {slot}"));
                self.line(&format!("store ptr @aion_rt_empty_list, ptr {slot}"));
                self.release(&list, Reference::List);
                None
            }
        }
    }

    /// Makes the list at an address one that nothing else shares.
    fn own(&mut self, slot: &str) -> String {
        let list = self.assign(&format!("load ptr, ptr {slot}"));
        let own = self.assign(&format!("call ptr @aion_rt_list_own(ptr {list})"));
        self.line(&format!("store ptr {own}, ptr {slot}"));
        own
    }

    /// Takes the element at a position out of the list at an address.
    fn take(&mut self, slot: &str, ty: Type, position: &str) -> String {
        let list = self.own(slot);
        let place = self.element(&list, ty, position);
        let value = self.load(&place, ty);
        self.line(&format!(
            "call void @aion_rt_list_close(ptr {list}, i64 {position})"
        ));
        value
    }

    /// Finds the only element of a list in another one. Both keep their references.
    fn find(&mut self, list: &str, wanted: &str) -> String {
        self.assign(&format!(
            "call i64 @aion_rt_list_find(ptr {list}, ptr {wanted})"
        ))
    }

    fn length(&mut self, list: &str) -> String {
        let slot = self.assign(&format!(
            "getelementptr inbounds %aion.list, ptr {list}, i32 0, i32 1"
        ));
        self.assign(&format!("load i64, ptr {slot}"))
    }

    /// The address of an element of a list, which are after its header.
    fn element(&mut self, list: &str, ty: Type, position: &str) -> String {
        let first = self.assign(&format!("getelementptr %aion.list, ptr {list}, i64 1"));
        let ty = llvm_type(ty);
        self.assign(&format!("getelementptr {ty}, ptr {first}, i64 {position}"))
    }

    /// Makes room for more elements in a list, whose reference it takes over.
    /// Returns a list that nothing else shares.
    fn reserve(&mut self, list: &str, ty: Type, count: usize) -> String {
        let Type::List(ListId(id)) = ty else {
            unreachable!("only lists have elements");
        };
        self.assign(&format!(
            "call ptr @aion_rt_list_reserve(ptr {list}, ptr @aion.list.{id}, i64 {count})"
        ))
    }

    fn set_length(&mut self, list: &str, length: &str) {
        let slot = self.assign(&format!(
            "getelementptr inbounds %aion.list, ptr {list}, i32 0, i32 1"
        ));
        self.line(&format!("store i64 {length}, ptr {slot}"));
    }

    /// Adds a value to the end of the list in a part of a variable.
    fn push(&mut self, part: &Part, value: &Expr) {
        let new = self.value(value);
        self.hold(&new, value.ty);
        let slot = self.locate(part, true);
        self.waiting.pop();
        let held = self.assign(&format!("load ptr, ptr {slot}"));
        let ty = self.type_of(part);
        let list = self.reserve(&held, ty, 1);
        self.line(&format!("store ptr {list}, ptr {slot}"));
        let length = self.length(&list);
        let end = self.element(&list, value.ty, &length);
        self.keep(&new, value.ty, &end);
        let longer = self.assign(&format!("add i64 {length}, 1"));
        self.set_length(&list, &longer);
    }

    fn store(&mut self, part: &Part, value: &Expr) {
        if let ExprKind::Concat(parts) = &value.kind {
            if let [first, rest] = parts.as_slice() {
                let is_same = Part::of(first).is_some_and(|first| first.is_same(part));
                let has_index = part
                    .path
                    .iter()
                    .any(|step| !matches!(step, StepRef::Field(_)));
                let function = &self.module.program.functions[self.function];
                let is_shared = function.locals[part.local.0].global.is_some();
                // `rest` could move or change the first string before it is read.
                if is_same && !((has_index || is_shared) && (rest.has_change() || rest.has_call()))
                {
                    // Appending to a variable hands over its own reference. If
                    // there is no other, the runtime can grow the string in place.
                    let rest = self.value(rest);
                    self.hold(&rest, value.ty);
                    let slot = self.locate(part, true);
                    self.waiting.pop();
                    let held = self.assign(&format!("load ptr, ptr {slot}"));
                    let joined = self.append(&held, &rest, value.ty);
                    self.line(&format!("store ptr {joined}, ptr {slot}"));
                    return;
                }
            }
        }
        let new = self.value(value);
        self.hold(&new, value.ty);
        let indexes = self.indexes(part);
        let slot = self.locate_or_add(part, &indexes, true, true);
        self.waiting.pop();
        self.replace(&slot, &new, value.ty);
    }

    fn store_all(&mut self, stores: &[(LocalId, Vec<Step>, Expr)]) {
        let start = self.waiting.len();
        for (_, _, value) in stores {
            let new = self.value(value);
            self.hold(&new, value.ty);
        }
        for (local, path, _) in stores {
            let part = Part::new(*local, path);
            let indexes = self.indexes(&part);
            let slot = self.locate_or_add(&part, &indexes, true, true);
            let (new, ty) = self.waiting.remove(start);
            self.replace(&slot, &new, ty);
        }
    }

    /// Reads a part of a variable, with a new reference for each in it.
    fn read(&mut self, part: &Part, ty: Type) -> String {
        let slot = self.locate(part, false);
        let value = self.load(&slot, ty);
        self.retain_all(&value, ty);
        value
    }

    /// Joins two strings or lists, whose references it takes over.
    fn append(&mut self, left: &str, right: &str, ty: Type) -> String {
        let name = if ty == Type::String {
            "string_append"
        } else {
            "list_join"
        };
        self.assign(&format!(
            "call ptr @aion_rt_{name}(ptr {left}, ptr {right})"
        ))
    }

    /// Makes an array with the same value for all elements.
    fn repeat(&mut self, value: &Expr, ty: Type) -> String {
        let whole = self.room_for(ty);
        let is_zero = match value.kind {
            ExprKind::Int(number) => number == 0,
            ExprKind::Bool(value) => !value,
            ExprKind::Null => true,
            _ => false,
        };
        if is_zero {
            self.clear(&whole, ty);
            return whole;
        }
        let new = self.value(value);
        let from = self.block.clone();
        let (next, done) = (self.label("fill"), self.label("filled"));
        self.line(&format!("br label %{next}"));
        self.start_block(next.clone());
        let at = format!("%{next}.at");
        let after = format!("%{next}.after");
        self.line(&format!(
            "{at} = phi i64 [ 0, %{from} ], [ {after}, %{next} ]"
        ));
        let slot = self.moved(&whole, value.ty, &at);
        self.keep(&new, value.ty, &slot);
        self.line(&format!("{after} = add i64 {at}, 1"));
        let length = array_length(self.module.program, ty);
        let is_last = self.assign(&format!("icmp eq i64 {after}, {length}"));
        self.line(&format!("br i1 {is_last}, label %{done}, label %{next}"));
        self.start_block(done);
        whole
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
        if let Some(part) = Part::of(expr) {
            return Some(self.read(&part, expr.ty));
        }
        Some(match &expr.kind {
            ExprKind::Int(value) => int_constant(*value, expr.ty),
            ExprKind::Float(value) => float_constant(*value),
            ExprKind::Bool(value) => value.to_string(),
            ExprKind::Str(text) => self.module.string(text),
            ExprKind::Local(_) => unreachable!("a variable is a part of itself"),
            ExprKind::Struct(fields) if in_memory(self.module.program, expr.ty) => {
                let whole = self.room_for(expr.ty);
                // The fields still missing are null.
                self.clear(&whole, expr.ty);
                for (index, field) in fields {
                    self.hold(&whole, expr.ty);
                    let value = self.value(field);
                    self.waiting.pop();
                    let slot = self.assign(&format!(
                        "getelementptr inbounds {}, ptr {whole}, i32 0, i32 {index}",
                        llvm_type(expr.ty)
                    ));
                    self.keep(&value, field.ty, &slot);
                }
                whole
            }
            ExprKind::Array(values) => {
                let whole = self.room_for(expr.ty);
                for (index, value) in values.iter().enumerate() {
                    let new = self.value(value);
                    let slot = self.moved(&whole, value.ty, &index.to_string());
                    self.keep(&new, value.ty, &slot);
                }
                whole
            }
            ExprKind::Repeat(value) => self.repeat(value, expr.ty),
            ExprKind::Bytes(bytes) => self.module.bytes(bytes),
            ExprKind::View {
                base,
                length,
                start,
                end,
            } => self.view(base, *length, start.as_ref(), end.as_ref(), expr.span),
            ExprKind::Struct(fields) => {
                let ty = llvm_type(expr.ty);
                let mut whole = "zeroinitializer".to_string();
                for (index, field) in fields {
                    // The fields still missing are null.
                    self.hold(&whole, expr.ty);
                    let value = self.value(field);
                    self.waiting.pop();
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
                self.release_all(&whole, base.ty, Some(*index));
                field
            }
            ExprKind::List(values) => {
                if values.is_empty() {
                    return Some("@aion_rt_empty_list".to_string());
                }
                let list = self.reserve("@aion_rt_empty_list", expr.ty, values.len());
                for (index, value) in values.iter().enumerate() {
                    self.hold(&list, expr.ty);
                    let new = self.value(value);
                    self.waiting.pop();
                    let slot = self.element(&list, value.ty, &index.to_string());
                    self.keep(&new, value.ty, &slot);
                    // Always up to date, in case an error releases the list.
                    self.set_length(&list, &(index + 1).to_string());
                }
                let element = [values[0].ty];
                if is_tracked(self.module.program, &element) {
                    self.line(&format!("call void @aion_rt_track(ptr {list})"));
                }
                list
            }
            ExprKind::Null => "null".to_string(),
            ExprKind::FunctionAddress(id) => {
                let program = self.module.program;
                symbol(program, &program.functions[id.0])
            }
            ExprKind::CallPointer(function, args) => {
                let pointer = self.value(function);
                let values: Vec<_> = args.iter().map(|a| (self.value(a), a.ty)).collect();
                self.needs_target(&pointer, expr.span);
                let Type::Function(CallableId(id)) = function.ty else {
                    unreachable!("only pointers to functions are called");
                };
                let program = self.module.program;
                return self.call_c(&pointer, &program.callables[id].0, false, &values, expr.ty);
            }
            ExprKind::Asm(asm) => return self.asm(asm, expr.ty),
            ExprKind::Memory(action, ty, args) => {
                return self.memory(*action, *ty, args, expr.span);
            }
            ExprKind::Address(local, path) => self.locate(&Part::new(*local, path), false),
            ExprKind::Deref(base) if matches!(base.ty, Type::Class(_) | Type::Optional(_)) => {
                let object = self.value(base);
                self.needs_object(&object, base.ty, expr.span);
                let slot = self.element(&object, expr.ty, "0");
                let fields = self.load(&slot, expr.ty);
                self.retain_all(&fields, expr.ty);
                self.release(&object, Reference::List);
                fields
            }
            ExprKind::Deref(base) => {
                let pointer = self.value(base);
                self.needs_target(&pointer, expr.span);
                self.load(&pointer, expr.ty)
            }
            ExprKind::Offset(base, index, is_backwards) => {
                let pointer = self.value(base);
                let mut places = self.index(index);
                if *is_backwards {
                    places = self.assign(&format!("sub i64 0, {places}"));
                }
                self.moved(
                    &pointer,
                    element_type(self.module.program, base.ty),
                    &places,
                )
            }
            ExprKind::Do(statements, value) => {
                self.statements(statements);
                return self.expr(value);
            }
            ExprKind::Element(base, index) if base.ty == Type::String => {
                let text = self.value(base);
                self.hold(&text, base.ty);
                let value = self.index(index);
                self.waiting.pop();
                let length = self.assign(&format!("call i64 @aion_rt_string_count(ptr {text})"));
                let start = self.position_in(&length, index, &value);
                let end = self.assign(&format!("add i64 {start}, 1"));
                let part = self.assign(&format!(
                    "call ptr @aion_rt_string_part(ptr {text}, i64 {start}, i64 {end})"
                ));
                self.release(&text, Reference::String);
                part
            }
            ExprKind::Length(text) if text.ty == Type::String => {
                let value = self.value(text);
                let length = self.assign(&format!("call i64 @aion_rt_string_count(ptr {value})"));
                self.release(&value, Reference::String);
                length
            }
            ExprKind::Element(base, index) if matches!(base.ty, Type::Pointer(_)) => {
                let pointer = self.value(base);
                let places = self.index(index);
                self.needs_target(&pointer, index.value.span);
                let slot = self.moved(&pointer, expr.ty, &places);
                self.load(&slot, expr.ty)
            }
            ExprKind::Element(base, index) if matches!(base.ty, Type::Array(_) | Type::View(_)) => {
                let value = self.value(base);
                let at = self.index(index);
                let (first, length, _) = self.items(&value, base.ty);
                let position = self.position_in(&length, index, &at);
                let slot = self.moved(&first, expr.ty, &position);
                self.load(&slot, expr.ty)
            }
            ExprKind::Element(base, index) => {
                let list = self.value(base);
                self.hold(&list, base.ty);
                let at = self.index(index);
                let position = self.position(&list, index, &at);
                self.waiting.pop();
                let slot = self.element(&list, expr.ty, &position);
                let value = self.load(&slot, expr.ty);
                self.retain_all(&value, expr.ty);
                self.release(&list, Reference::List);
                value
            }
            ExprKind::Map(pairs) => {
                let mut map = "@aion_rt_empty_list".to_string();
                for (key, value) in pairs {
                    self.hold(&map, expr.ty);
                    let new_key = self.value(key);
                    self.hold(&new_key, key.ty);
                    let new = self.value(value);
                    self.waiting.pop();
                    self.waiting.pop();
                    map = self.add_to_map(&map, expr.ty, &new_key);
                    let slot = self.added_value(&map, expr.ty);
                    self.replace(&slot, &new, value.ty);
                }
                map
            }
            ExprKind::AtKey(base, key) => {
                let map = self.value(base);
                self.hold(&map, base.ty);
                let wanted = self.value(key);
                self.waiting.pop();
                let position = self.find_key(&map, key.ty, &wanted);
                self.needs_key(&position, key.span);
                self.release_all(&wanted, key.ty, None);
                let slot = self.map_value(&map, base.ty, &position);
                let value = self.load(&slot, expr.ty);
                self.retain_all(&value, expr.ty);
                self.release(&map, Reference::List);
                value
            }
            ExprKind::HasKey(map, key) => {
                let held = self.value(map);
                self.hold(&held, map.ty);
                let wanted = self.value(key);
                self.waiting.pop();
                let position = self.find_key(&held, key.ty, &wanted);
                self.release_all(&wanted, key.ty, None);
                self.release(&held, Reference::List);
                self.assign(&format!("icmp sge i64 {position}, 0"))
            }
            ExprKind::Get {
                map,
                key,
                otherwise,
            } => self.get(map, key, otherwise),
            ExprKind::Entries(map, part) => {
                let value = self.value(map);
                let Type::List(ListId(id)) = expr.ty else {
                    unreachable!("the parts of a map are in a list");
                };
                let name = match part {
                    MapPart::Keys => "keys",
                    MapPart::Values => "values",
                };
                self.assign(&format!(
                    "call ptr @aion_rt_map_{name}(ptr {value}, ptr @aion.list.{id})"
                ))
            }
            ExprKind::Slice { list, start, end } => self.slice(list, start.as_ref(), end.as_ref()),
            ExprKind::Find(list, wanted) => {
                let value = self.value(list);
                self.hold(&value, list.ty);
                let wanted = self.value(wanted);
                self.waiting.pop();
                let position = self.find(&value, &wanted);
                self.release(&value, Reference::List);
                self.release(&wanted, Reference::List);
                position
            }
            ExprKind::Change {
                local,
                path,
                change,
            } => return self.change(&Part::new(*local, path), change, expr.span),
            ExprKind::Length(base) if matches!(base.ty, Type::Array(_) | Type::View(_)) => {
                if let (Some(part), Type::Array(_)) = (Part::of(base), base.ty) {
                    // Finding it checks the indexes on the way, without a copy.
                    self.locate(&part, false);
                    return Some(array_length(self.module.program, base.ty));
                }
                let value = self.value(base);
                self.items(&value, base.ty).1
            }
            ExprKind::Length(list) => {
                if let Some(part) = Part::of(list) {
                    let slot = self.locate(&part, false);
                    let list = self.assign(&format!("load ptr, ptr {slot}"));
                    return Some(self.length(&list));
                }
                let list = self.value(list);
                let length = self.length(&list);
                self.release(&list, Reference::List);
                length
            }
            ExprKind::Neg(operand) => {
                let value = self.value(operand);
                match expr.ty {
                    Type::Int(int) => self.checked("sub", int, "0", &value, expr.span),
                    ty => self.assign(&format!("fneg {} {value}", llvm_type(ty))),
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
                let left = self.convert(&left, lhs.ty, Type::FLOAT, expr.span);
                let right = self.convert(&right, rhs.ty, Type::FLOAT, expr.span);
                self.assign(&format!("fdiv double {left}, {right}"))
            }
            ExprKind::Arith(op, lhs, rhs) => {
                let lhs = self.value(lhs);
                let rhs = self.value(rhs);
                match expr.ty {
                    Type::Int(int) => self.int_arith(*op, int, &lhs, &rhs, expr.span),
                    ty => {
                        let llvm = llvm_type(ty);
                        let instruction = match op {
                            ArithOp::FloorDiv => "call double @aion_rt_floor_div(",
                            ArithOp::FloorRem => "call double @aion_rt_floor_rem(",
                            ArithOp::Pow => "call double @aion_rt_float_power(",
                            ArithOp::Add => "fadd",
                            ArithOp::Sub => "fsub",
                            ArithOp::Mul => "fmul",
                            ArithOp::Div => "fdiv",
                            ArithOp::Rem => "frem",
                            ArithOp::BitAnd
                            | ArithOp::BitOr
                            | ArithOp::BitXor
                            | ArithOp::ShiftLeft
                            | ArithOp::ShiftRight => unreachable!("only integers have bits"),
                        };
                        if instruction.ends_with('(') {
                            // For `f32` too: rounding the more exact result once more
                            // gives the nearest value.
                            let lhs = self.convert(&lhs, ty, Type::FLOAT, expr.span);
                            let rhs = self.convert(&rhs, ty, Type::FLOAT, expr.span);
                            let result =
                                self.assign(&format!("{instruction}double {lhs}, double {rhs})"));
                            self.convert(&result, Type::FLOAT, ty, expr.span)
                        } else {
                            self.assign(&format!("{instruction} {llvm} {lhs}, {rhs}"))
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
                self.hold(&lhs, ty);
                let rhs = self.value(rhs);
                self.waiting.pop();
                if ty == Type::String && !matches!(op, CompareOp::Eq | CompareOp::Ne) {
                    let order = self.assign(&format!(
                        "call i32 @aion_rt_string_compare(ptr {lhs}, ptr {rhs})"
                    ));
                    self.release(&lhs, Reference::String);
                    self.release(&rhs, Reference::String);
                    return Some(self.compare(*op, Type::signed(32), &order, "0"));
                }
                let is_equality = matches!(op, CompareOp::Eq | CompareOp::Ne);
                if let (Type::Struct(_), false) = (ty, is_equality) {
                    // `a <= b` is the opposite of `b < a`.
                    let is_swapped = matches!(op, CompareOp::Gt | CompareOp::Le);
                    let mut result = if is_swapped {
                        self.goes_before(&rhs, &lhs, ty, false)
                    } else {
                        self.goes_before(&lhs, &rhs, ty, false)
                    };
                    if matches!(op, CompareOp::Le | CompareOp::Ge) {
                        result = self.assign(&format!("xor i1 {result}, true"));
                    }
                    self.release_all(&lhs, ty, None);
                    self.release_all(&rhs, ty, None);
                    return Some(result);
                }
                if matches!(
                    ty,
                    Type::String
                        | Type::List(_)
                        | Type::Map(_)
                        | Type::Struct(_)
                        | Type::Array(_)
                        | Type::View(_)
                        | Type::Any
                        | Type::Interface(_)
                        | Type::Class(_)
                        | Type::Optional(_)
                ) {
                    let equal = self.equals(&lhs, &rhs, ty);
                    self.release_all(&lhs, ty, None);
                    self.release_all(&rhs, ty, None);
                    if *op == CompareOp::Eq {
                        return Some(equal);
                    }
                    return Some(self.assign(&format!("xor i1 {equal}, true")));
                }
                self.compare(*op, ty, &lhs, &rhs)
            }
            ExprKind::And(lhs, rhs) => self.short_circuit(lhs, rhs, false),
            ExprKind::Or(lhs, rhs) => self.short_circuit(lhs, rhs, true),
            ExprKind::Call(id, args) => {
                let count = self.waiting.len();
                let (mut values, mut operands) = (Vec::new(), Vec::new());
                for arg in args {
                    let value = self.value(arg);
                    self.hold(&value, arg.ty);
                    let ty = operand_type(self.module.program, arg.ty);
                    values.push(format!("{ty} {value}"));
                    operands.push((value, arg.ty));
                }
                self.waiting.truncate(count);
                let program = self.module.program;
                let function = &program.functions[id.0];
                let symbol = symbol(program, function);
                if function.linkage != Linkage::Aion {
                    let fixed = &function.locals[..function.param_count];
                    let fixed: Vec<_> = fixed.iter().map(|param| param.ty).collect();
                    return self.call_c(&symbol, &fixed, is_variadic(function), &operands, expr.ty);
                }
                if function.is_native {
                    let ty = llvm_type(expr.ty);
                    let call = format!("call {ty} {symbol}({})", values.join(", "));
                    let result = if expr.ty == Type::Void {
                        self.line(&call);
                        None
                    } else {
                        Some(self.assign(&call))
                    };
                    if function.throws {
                        self.check_runtime_error(expr.span);
                    }
                    return result;
                }
                let returned = returned_type(program, function);
                let room = in_memory(program, expr.ty).then(|| self.room_for(expr.ty));
                if let Some(room) = &room {
                    values.insert(0, format!("ptr {room}"));
                }
                let has_value = expr.ty != Type::Void && room.is_none();
                let call = format!("call {returned} {symbol}({})", values.join(", "));
                if !function.throws {
                    if !has_value {
                        self.line(&call);
                        return room;
                    }
                    return Some(self.assign(&call));
                }
                let result = self.assign(&call);
                let error = if !has_value {
                    result.clone()
                } else {
                    self.assign(&format!("extractvalue {returned} {result}, 1"))
                };
                self.check_error(&error, None);
                if !has_value {
                    return room;
                }
                self.assign(&format!("extractvalue {returned} {result}, 0"))
            }
            ExprKind::Async(id, args) => self.start_task(*id, args, expr),
            ExprKind::Sync(op, operands) => return self.sync(*op, operands, expr),
            ExprKind::Next(local, channel) => {
                let ty = self.module.program.functions[self.function].locals[local.0].ty;
                let handle = self.value(channel);
                let room = self.room_for(ty);
                let found = self.assign(&format!(
                    "call i32 @aion_rt_channel_next(ptr {handle}, ptr {room})"
                ));
                let is_found = self.assign(&format!("icmp ne i32 {found}, 0"));
                let (given, done) = (self.label("given"), self.label("done"));
                self.line(&format!("br i1 {is_found}, label %{given}, label %{done}"));
                self.start_block(given);
                let value = self.load(&room, ty);
                self.replace(&format!("%v{}", local.0), &value, ty);
                self.line(&format!("br label %{done}"));
                self.start_block(done);
                is_found
            }
            ExprKind::ToString(operand) => {
                let value = self.value(operand);
                self.text_of(&value, operand.ty, false)
            }
            ExprKind::ToAny(list) => self.value(list),
            ExprKind::NotNull(value) => {
                let object = self.value(value);
                self.needs_object(&object, value.ty, expr.span);
                object
            }
            ExprKind::Take(local) => self.take_out(*local, expr.ty),
            ExprKind::ErrorValue(error) => {
                let error = self.assign(&format!("load ptr, ptr %v{}", error.0));
                let slot = self.assign(&format!("getelementptr %aion.list, ptr {error}, i64 1"));
                let value = self.load(&slot, expr.ty);
                self.retain_all(&value, expr.ty);
                value
            }
            ExprKind::IsError(error, ListId(id)) => {
                let error = self.assign(&format!("load ptr, ptr %v{}", error.0));
                let slot = self.assign(&format!(
                    "getelementptr %aion.list, ptr {error}, i32 0, i32 3"
                ));
                let element = self.assign(&format!("load ptr, ptr {slot}"));
                self.assign(&format!("icmp eq ptr {element}, @aion.list.{id}"))
            }
            ExprKind::Concat(parts) => {
                let mut parts = parts.iter();
                let first = parts.next().expect("there is something to join");
                let mut joined = self.value(first);
                for part in parts {
                    self.hold(&joined, expr.ty);
                    let part = self.value(part);
                    self.waiting.pop();
                    joined = self.append(&joined, &part, expr.ty);
                }
                joined
            }
            ExprKind::Print(arg, ends_line) => {
                // Together with the end of the line, so that threads do not mix their lines.
                let is_locked = arg.is_some() && self.module.program.has_threads();
                if let Some(arg) = arg {
                    self.print(arg);
                }
                let end = if *ends_line { "end_line" } else { "show" };
                self.line(&format!("call void @aion_rt_{end}()"));
                if is_locked {
                    self.line("call void @aion_rt_unlock_output()");
                }
                return None;
            }
        })
    }

    fn asm(&mut self, asm: &Asm, result: Type) -> Option<String> {
        let mut constraints = Vec::new();
        let mut results = Vec::new();
        if let Some(register) = &asm.output {
            constraints.push(format!("={{{register}}}"));
            results.push(llvm_type(result).to_string());
        }
        let mut values = Vec::new();
        let mut last = Vec::new();
        for (register, value) in &asm.inputs {
            let ty = llvm_type(value.ty);
            // LLVM trusts that a register it filled stays the same, unless it is a result.
            if asm.changes.contains(register) {
                constraints.push(format!("={{{register}}}"));
                results.push(ty.to_string());
            }
            last.push(format!("{{{register}}}"));
            values.push(format!("{ty} {}", self.value(value)));
        }
        let is_input = |name: &String| asm.inputs.iter().any(|(register, _)| register == name);
        for register in asm.changes.iter().filter(|name| !is_input(name)) {
            last.push(format!("~{{{register}}}"));
        }
        last.push("~{memory}".to_string());
        let dialect = if self.module.target.is_x86() {
            last.extend(["~{dirflag}", "~{fpsr}", "~{flags}"].map(String::from));
            " inteldialect"
        } else {
            last.push("~{cc}".to_string());
            ""
        };
        constraints.extend(last);
        let ty = match &results[..] {
            [] => "void".to_string(),
            [ty] => ty.clone(),
            _ => format!("{{ {} }}", results.join(", ")),
        };
        // A `$` stands for a value there.
        let text = escape(asm.text.replace('$', "$$").as_bytes());
        let call = format!(
            "call {ty} asm sideeffect{dialect} \"{text}\", \"{}\"({})",
            constraints.join(","),
            values.join(", ")
        );
        if results.is_empty() {
            self.line(&call);
            return None;
        }
        let value = self.assign(&call);
        asm.output.as_ref()?;
        if results.len() == 1 {
            return Some(value);
        }
        Some(self.assign(&format!("extractvalue {ty} {value}, 0")))
    }

    /// Calls a function the way C does. It has parameters of the types in `fixed`, and takes
    /// more values if it `is_variadic`.
    fn call_c(
        &mut self,
        function: &str,
        fixed: &[Type],
        is_variadic: bool,
        args: &[(String, Type)],
        result: Type,
    ) -> Option<String> {
        let mut values = Vec::new();
        for (index, (value, ty)) in args.iter().enumerate() {
            let (mut value, mut ty) = (value.clone(), *ty);
            if index >= fixed.len() {
                // C passes small numbers on as larger ones where the type is not known.
                let wide = match ty {
                    Type::Bool => Type::signed(32),
                    Type::Int(int) if int.bits < 32 => Type::signed(32),
                    Type::Float(32) => Type::FLOAT,
                    _ => ty,
                };
                if wide != ty {
                    let instruction = match ty {
                        Type::Float(_) => "fpext",
                        Type::Int(int) if int.signed => "sext",
                        _ => "zext",
                    };
                    let (from, to) = (llvm_type(ty), llvm_type(wide));
                    value = self.assign(&format!("{instruction} {from} {value} to {to}"));
                    ty = wide;
                }
            }
            values.push(format!("{} {value}", c_type(ty)));
        }
        let mut types = String::new();
        if is_variadic {
            let fixed: Vec<_> = fixed.iter().map(|ty| llvm_type(*ty)).collect();
            let comma = if fixed.is_empty() { "" } else { ", " };
            types = format!(" ({}{comma}...)", fixed.join(", "));
        }
        let call = format!(
            "call {}{types} {function}({})",
            c_result(result),
            values.join(", ")
        );
        if result == Type::Void {
            self.line(&call);
            return None;
        }
        Some(self.assign(&call))
    }

    /// Writes a value. The parts of a joined text are written one by one, without
    /// joining them in memory, but only once all of them are known.
    fn print(&mut self, arg: &Expr) {
        let parts = match &arg.kind {
            ExprKind::Concat(parts) => parts.as_slice(),
            _ => std::slice::from_ref(arg),
        };
        let count = self.waiting.len();
        let mut values = Vec::new();
        for part in parts {
            let part = match &part.kind {
                ExprKind::ToString(operand)
                    if !matches!(
                        operand.ty,
                        Type::List(_)
                            | Type::Map(_)
                            | Type::Struct(_)
                            | Type::Array(_)
                            | Type::View(_)
                            | Type::Error
                            | Type::Any
                            | Type::Interface(_)
                            | Type::Class(_)
                            | Type::Optional(_)
                    ) =>
                {
                    operand
                }
                _ => part,
            };
            let value = self.value(part);
            self.hold(&value, part.ty);
            values.push((value, part.ty));
        }
        self.waiting.truncate(count);
        if self.module.program.has_threads() {
            self.line("call void @aion_rt_lock_output()");
        }
        for (value, ty) in values {
            let (kind, argument) = self.typed_argument(&value, ty);
            self.line(&format!("call void @aion_rt_print_{kind}({argument})"));
        }
    }

    /// Makes each reference in the value at an address ready for another thread.
    fn move_all(&mut self, slot: &str, ty: Type) {
        for (path, kind) in references(self.module.program, ty) {
            let mut place = slot.to_string();
            if !path.is_empty() {
                let mut instruction = format!(
                    "getelementptr inbounds {}, ptr {slot}, i32 0",
                    llvm_type(ty)
                );
                for index in path {
                    let _ = write!(instruction, ", i32 {index}");
                }
                place = self.assign(&instruction);
            }
            let kind = kind.name();
            self.line(&format!("call void @aion_rt_{kind}_move(ptr {place})"));
        }
    }

    /// Runs a function in another thread and gives its task.
    fn start_task(&mut self, id: FunctionId, args: &[Expr], call: &Expr) -> String {
        let program = self.module.program;
        let function = &program.functions[id.0];
        let types: Vec<_> = args.iter().map(|arg| llvm_type(arg.ty)).collect();
        let whole = format!("{{ {} }}", types.join(", "));
        let room = format!("%{}", self.label("arguments"));
        self.room += args
            .iter()
            .map(|arg| most_bytes(program, arg.ty))
            .sum::<u64>();
        let _ = writeln!(self.slots, "  {room} = alloca {whole}");
        let count = self.waiting.len();
        let mut values = Vec::new();
        for arg in args {
            let value = self.value(arg);
            self.hold(&value, arg.ty);
            values.push(value);
        }
        self.waiting.truncate(count);
        for (index, (value, arg)) in values.iter().zip(args).enumerate() {
            let slot = self.assign(&format!(
                "getelementptr inbounds {whole}, ptr {room}, i32 0, i32 {index}"
            ));
            self.keep(value, arg.ty, &slot);
        }

        let name = format!("@aion.task.{}", self.module.task_count);
        self.module.task_count += 1;
        let file = self.file;
        let mut body = Body::new(&mut *self.module);
        body.file = file;
        let mut slots = Vec::new();
        for index in 0..args.len() {
            slots.push(body.assign(&format!(
                "getelementptr inbounds {whole}, ptr %arguments, i32 0, i32 {index}"
            )));
        }
        let mut operands = Vec::new();
        let is_elsewhere = in_memory(program, function.result);
        if is_elsewhere {
            operands.push("ptr %result".to_string());
        }
        for (slot, arg) in slots.iter().zip(args) {
            let value = body.load(slot, arg.ty);
            operands.push(format!("{} {value}", operand_type(program, arg.ty)));
        }
        let symbol = symbol(program, function);
        let returned = if function.is_native {
            llvm_type(function.result)
        } else {
            returned_type(program, function)
        };
        let has_value = function.result != Type::Void && !is_elsewhere;
        let instruction = format!("call {returned} {symbol}({})", operands.join(", "));
        let mut error = "null".to_string();
        let mut value = None;
        if returned == "void" {
            body.line(&instruction);
        } else {
            let given = body.assign(&instruction);
            if !function.throws || function.is_native {
                value = Some(given);
            } else if has_value {
                error = body.assign(&format!("extractvalue {returned} {given}, 1"));
                value = Some(body.assign(&format!("extractvalue {returned} {given}, 0")));
            } else {
                error = given;
            }
        }
        if let Some(value) = value.filter(|_| has_value) {
            body.keep(&value, function.result, "%result");
        }
        if function.is_native && function.throws {
            body.note_place(call.span);
            error = body.assign("call ptr @aion_rt_take_error()");
        }
        body.line(&format!("ret ptr {error}"));
        let run = format!(
            "\ndefine internal ptr {name}(ptr %arguments, ptr %result) {{\nentry:\n{}{}}}\n",
            body.slots, body.code
        );
        self.module.tasks.push_str(&run);

        let mut moving = "null".to_string();
        if args
            .iter()
            .any(|arg| !references(program, arg.ty).is_empty())
        {
            let mut body = Body::new(&mut *self.module);
            for (index, arg) in args.iter().enumerate() {
                let slot = body.assign(&format!(
                    "getelementptr inbounds {whole}, ptr %arguments, i32 0, i32 {index}"
                ));
                body.move_all(&slot, arg.ty);
            }
            body.line("ret void");
            moving = format!("{name}.move");
            let code = format!(
                "\ndefine internal void {moving}(ptr %arguments) {{\nentry:\n{}{}}}\n",
                body.slots, body.code
            );
            self.module.tasks.push_str(&code);
        }
        let size = if args.is_empty() {
            "0".to_string()
        } else {
            format!("ptrtoint (ptr getelementptr ({whole}, ptr null, i32 1) to i64)")
        };
        let element = self.element_of(function.result);
        self.assign(&format!(
            "call ptr @aion_rt_task_start(ptr {room}, i64 {size}, ptr {moving}, ptr {name}, \
             ptr {element})"
        ))
    }

    /// What the runtime knows about values of a type, as the elements of a list.
    fn element_of(&self, ty: Type) -> String {
        if ty == Type::Void {
            return "null".to_string();
        }
        let mut lists = self.module.program.lists.iter();
        let index = lists.position(|element| *element == ty);
        let index = index.expect("there is a type of list for the value of each handle");
        format!("@aion.list.{index}")
    }

    /// Does something with a `Task`, `Shared` or `Channel`.
    fn sync(&mut self, op: SyncOp, operands: &[Expr], expr: &Expr) -> Option<String> {
        let count = self.waiting.len();
        let mut values = Vec::new();
        for operand in operands {
            let value = self.value(operand);
            self.hold(&value, operand.ty);
            values.push(value);
        }
        self.waiting.truncate(count);
        if op == SyncOp::New {
            let Type::Sync(id) = expr.ty else {
                unreachable!("it makes a handle");
            };
            let (kind, ty) = self.module.program.syncs[id.0];
            let element = self.element_of(ty);
            return Some(if kind == SyncKind::Channel {
                let room = values.first().map_or("-1", String::as_str);
                self.assign(&format!(
                    "call ptr @aion_rt_channel_new(i64 {room}, ptr {element})"
                ))
            } else {
                let slot = self.room_for(ty);
                self.keep(&values[0], ty, &slot);
                self.assign(&format!(
                    "call ptr @aion_rt_shared_new(ptr {slot}, ptr {element})"
                ))
            });
        }
        let handle = &values[0];
        if op == SyncOp::Close {
            self.line(&format!("call void @aion_rt_channel_close(ptr {handle})"));
            return None;
        }
        if let Some(value) = values.get(1) {
            let slot = self.room_for(operands[1].ty);
            self.keep(value, operands[1].ty, &slot);
            let name = match op {
                SyncOp::Set => "shared_set",
                SyncOp::Unlock => "shared_unlock",
                _ => "channel_send",
            };
            self.line(&format!(
                "call void @aion_rt_{name}(ptr {handle}, ptr {slot})"
            ));
            return None;
        }
        let slot = if expr.ty == Type::Void {
            "null".to_string()
        } else {
            self.room_for(expr.ty)
        };
        match op {
            SyncOp::Get => self.line(&format!(
                "call void @aion_rt_shared_get(ptr {handle}, ptr {slot})"
            )),
            SyncOp::Lock => self.line(&format!(
                "call void @aion_rt_shared_lock(ptr {handle}, ptr {slot})"
            )),
            SyncOp::Receive => {
                let error = self.assign(&format!(
                    "call ptr @aion_rt_channel_receive(ptr {handle}, ptr {slot})"
                ));
                self.check_error(&error, Some(expr.span));
            }
            _ => {
                let error = self.assign(&format!(
                    "call ptr @aion_rt_task_await(ptr {handle}, ptr {slot})"
                ));
                self.check_error(&error, None);
            }
        }
        (expr.ty != Type::Void).then(|| self.load(&slot, expr.ty))
    }

    /// The text of a value, which it takes over. With `is_inside`, it is a part of another
    /// value, where strings have quotes.
    fn text_of(&mut self, value: &str, ty: Type, is_inside: bool) -> String {
        if let Type::Sync(id) = ty {
            // Only an `any` can lead here.
            self.release(value, Reference::Handle);
            return self.module.string(self.module.program.syncs[id.0].0.name());
        }
        if let Type::Struct(StructId(id)) = ty {
            let ty = operand_type(self.module.program, ty);
            return self.assign(&format!("call ptr @aion.text.{id}({ty} {value})"));
        }
        if matches!(ty, Type::Array(_) | Type::View(_)) {
            let (first, length, element) = self.items(value, ty);
            return self.assign(&format!(
                "call ptr @aion_rt_string_from_items(ptr {first}, i64 {length}, ptr {element})"
            ));
        }
        let (kind, argument) = self.typed_argument(value, ty);
        self.assign(&if ty.is_boxed() && is_inside
            || matches!(ty, Type::Class(_) | Type::Optional(_))
        {
            format!("call ptr @aion_rt_string_from_any({argument})")
        } else if ty == Type::String && is_inside {
            format!("call ptr @aion_rt_string_quote({argument})")
        } else {
            format!("call ptr @aion_rt_string_from_{kind}({argument})")
        })
    }

    fn typed_argument(&mut self, value: &str, ty: Type) -> (&'static str, String) {
        match ty {
            Type::Int(int) if int.bits == 128 => {
                let kind = if int.signed { "i128" } else { "u128" };
                (kind, self.halves(value))
            }
            Type::Int(int) => {
                let (kind, extend) = if int.signed {
                    ("int", "sext")
                } else {
                    ("uint", "zext")
                };
                let wide = if int.bits == 64 {
                    value.to_string()
                } else {
                    let narrow = llvm_type(ty);
                    self.assign(&format!("{extend} {narrow} {value} to i64"))
                };
                (kind, format!("i64 {wide}"))
            }
            Type::Float(32) => ("f32", format!("float {value}")),
            Type::Float(_) => ("float", format!("double {value}")),
            Type::Bool => {
                let wide = self.assign(&format!("zext i1 {value} to i32"));
                ("bool", format!("i32 {wide}"))
            }
            Type::String => ("string", format!("ptr {value}")),
            Type::List(_) => ("list", format!("ptr {value}")),
            Type::Map(_) => ("map", format!("ptr {value}")),
            Type::Error | Type::Any | Type::Interface(_) | Type::Class(_) | Type::Optional(_) => {
                ("error", format!("ptr {value}"))
            }
            Type::Pointer(_) | Type::Function(_) => ("pointer", format!("ptr {value}")),
            Type::Struct(_) | Type::Array(_) | Type::View(_) | Type::Sync(_) | Type::Void => {
                unreachable!("these are turned into text first, and `void` has no values")
            }
        }
    }

    /// Splits a number of 128 bits into arguments for the runtime, the low half first.
    /// How C takes the whole number differs between systems.
    fn halves(&mut self, value: &str) -> String {
        let low = self.assign(&format!("trunc i128 {value} to i64"));
        let high = self.assign(&format!("lshr i128 {value}, 64"));
        let high = self.assign(&format!("trunc i128 {high} to i64"));
        format!("i64 {low}, i64 {high}")
    }

    /// Calls a function of the runtime that leaves its result of 128 bits in memory. Also
    /// returns the `i32` that it gives.
    fn call_wide(&mut self, name: &str, arguments: &str, types: &str) -> (String, String) {
        // The memory is taken in a function of its own, since a loop would take it again
        // each time.
        let parameters: Vec<_> = types.split(", ").collect();
        let numbered: Vec<_> = (0..parameters.len())
            .map(|i| format!("{} %{i}", parameters[i]))
            .collect();
        let numbered = numbered.join(", ");
        self.module.intrinsics.insert(format!(
            "declare i32 @aion_rt_{name}(ptr, {types})\n\
             define internal {{ i128, i32 }} @aion.{name}({numbered}) {{\n  \
             %place = alloca i128, align 16\n  \
             %code = call i32 @aion_rt_{name}(ptr %place, {numbered})\n  \
             %value = load i128, ptr %place, align 16\n  \
             %half = insertvalue {{ i128, i32 }} undef, i128 %value, 0\n  \
             %pair = insertvalue {{ i128, i32 }} %half, i32 %code, 1\n  \
             ret {{ i128, i32 }} %pair\n}}\n"
        ));
        let pair = self.assign(&format!("call {{ i128, i32 }} @aion.{name}({arguments})"));
        (
            self.assign(&format!("extractvalue {{ i128, i32 }} {pair}, 0")),
            self.assign(&format!("extractvalue {{ i128, i32 }} {pair}, 1")),
        )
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

    /// Whether two values, which it borrows, are equal.
    fn equals(&mut self, left: &str, right: &str, ty: Type) -> String {
        if matches!(ty, Type::Array(_) | Type::View(_)) {
            let (left, count, element) = self.items(left, ty);
            let (right, other, _) = self.items(right, ty);
            let equal = self.assign(&format!(
                "call i32 @aion_rt_items_equal(ptr {left}, i64 {count}, ptr {right}, \
                 i64 {other}, ptr {element})"
            ));
            return self.assign(&format!("icmp ne i32 {equal}, 0"));
        }
        let name = match ty {
            Type::String => "aion_rt_string_equals".to_string(),
            Type::List(_) => "aion_rt_list_equals".to_string(),
            Type::Map(_) => "aion_rt_map_equals".to_string(),
            Type::Any | Type::Interface(_) => "aion_rt_any_equals".to_string(),
            Type::Struct(StructId(id)) => format!("aion.equal.{id}"),
            _ => return self.compare(CompareOp::Eq, ty, left, right),
        };
        let ty = operand_type(self.module.program, ty);
        let equal = self.assign(&format!("call i32 @{name}({ty} {left}, {ty} {right})"));
        self.assign(&format!("icmp ne i32 {equal}, 0"))
    }

    /// Whether a value comes before another one. For tuples the first values that differ
    /// decide. Takes over neither. To sort, NaN comes last, while `<` is false for it.
    fn goes_before(&mut self, left: &str, right: &str, ty: Type, sorts: bool) -> String {
        let id = match ty {
            Type::Struct(id) => id,
            Type::String => {
                let order = self.assign(&format!(
                    "call i32 @aion_rt_string_compare(ptr {left}, ptr {right})"
                ));
                return self.compare(CompareOp::Lt, Type::signed(32), &order, "0");
            }
            Type::Float(_) if sorts => {
                let ty = llvm_type(ty);
                let is_less = self.assign(&format!("fcmp olt {ty} {left}, {right}"));
                let is_number = self.assign(&format!("fcmp ord {ty} {left}, {left}"));
                let is_nan = self.assign(&format!("fcmp uno {ty} {right}, {right}"));
                let is_last = self.assign(&format!("and i1 {is_number}, {is_nan}"));
                return self.assign(&format!("or i1 {is_less}, {is_last}"));
            }
            _ => return self.compare(CompareOp::Lt, ty, left, right),
        };
        let fields = self.module.program.structs[id.0].fields.clone();
        let mut result = "false".to_string();
        for (index, field) in fields.into_iter().enumerate().rev() {
            let a = self.extract(left, ty, &[index]);
            let b = self.extract(right, ty, &[index]);
            let is_less = self.goes_before(&a, &b, field, sorts);
            let is_equal = if sorts {
                self.sorts_alike(&a, &b, field)
            } else {
                self.equals(&a, &b, field)
            };
            let rest = self.assign(&format!("and i1 {is_equal}, {result}"));
            result = self.assign(&format!("or i1 {is_less}, {rest}"));
        }
        result
    }

    /// Whether two values have the same place in a sorted list, which all NaN share.
    fn sorts_alike(&mut self, left: &str, right: &str, ty: Type) -> String {
        match ty {
            Type::Float(_) => {
                let equal = self.compare(CompareOp::Eq, ty, left, right);
                let ty = llvm_type(ty);
                let left = self.assign(&format!("fcmp uno {ty} {left}, {left}"));
                let right = self.assign(&format!("fcmp uno {ty} {right}, {right}"));
                let are_nan = self.assign(&format!("and i1 {left}, {right}"));
                self.assign(&format!("or i1 {equal}, {are_nan}"))
            }
            Type::Struct(id) => {
                let fields = self.module.program.structs[id.0].fields.clone();
                let mut result = "true".to_string();
                for (index, field) in fields.into_iter().enumerate() {
                    let a = self.extract(left, ty, &[index]);
                    let b = self.extract(right, ty, &[index]);
                    let alike = self.sorts_alike(&a, &b, field);
                    result = self.assign(&format!("and i1 {result}, {alike}"));
                }
                result
            }
            _ => self.equals(left, right, ty),
        }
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
            Type::Float(_) if op == CompareOp::Ne => ("fcmp", "u"),
            Type::Float(_) => ("fcmp", "o"),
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
            ArithOp::BitAnd | ArithOp::BitOr | ArithOp::BitXor => {
                let name = match op {
                    ArithOp::BitAnd => "and",
                    ArithOp::BitOr => "or",
                    _ => "xor",
                };
                let ty = llvm_type(Type::Int(ty));
                self.assign(&format!("{name} {ty} {lhs}, {rhs}"))
            }
            ArithOp::ShiftLeft | ArithOp::ShiftRight => {
                let name = match op {
                    ArithOp::ShiftLeft => "shl",
                    _ if ty.signed => "ashr",
                    _ => "lshr",
                };
                let bits = ty.bits;
                let ty = llvm_type(Type::Int(ty));
                let is_wrong = self.assign(&format!("icmp uge {ty} {rhs}, {bits}"));
                self.panic_if(&is_wrong, "shift by more bits than the number has", span);
                self.assign(&format!("{name} {ty} {lhs}, {rhs}"))
            }
            ArithOp::Pow => {
                let is_negative = self.assign(&format!("icmp slt i64 {rhs}, 0"));
                let message = "an integer to a negative power; use a `float`";
                self.panic_if(&is_negative, message, span);
                let fits = self.assign(&format!(
                    "call i32 @aion_rt_power_fits(i64 {lhs}, i64 {rhs})"
                ));
                let overflows = self.assign(&format!("icmp eq i32 {fits}, 0"));
                self.panic_if(&overflows, "integer overflow", span);
                self.assign(&format!("call i64 @aion_rt_power(i64 {lhs}, i64 {rhs})"))
            }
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
                let rest = self.raw_divide("rem", ty, lhs, &divisor);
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
        if ty.bits == 128 && operation == "mul" {
            let arguments = format!("{}, {}", self.halves(lhs), self.halves(rhs));
            let name = format!("{sign}mul");
            let (product, overflow) = self.call_wide(&name, &arguments, HALVES);
            let overflow = self.assign(&format!("icmp ne i32 {overflow}, 0"));
            self.panic_if(&overflow, "integer overflow", span);
            return product;
        }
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
        let int = ty;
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
        self.raw_divide(operation, int, lhs, rhs)
    }

    /// Emits a division or remainder of values that allow it. Not every system has the
    /// functions that LLVM would call for 128 bits.
    fn raw_divide(&mut self, operation: &str, ty: IntType, lhs: &str, rhs: &str) -> String {
        let sign = sign_letter(ty);
        if ty.bits == 128 {
            let arguments = format!("{}, {}", self.halves(lhs), self.halves(rhs));
            return self
                .call_wide(&format!("{sign}{operation}"), &arguments, HALVES)
                .0;
        }
        let ty = llvm_type(Type::Int(ty));
        self.assign(&format!("{sign}{operation} {ty} {lhs}, {rhs}"))
    }

    /// The name of a type of number as the current file writes it.
    fn number_name(&self, ty: Type) -> String {
        let program = self.module.program;
        let is_sized = program.names_sizes[program.functions[self.function].module];
        match ty {
            Type::Int(int) if is_sized => int.sized_name(),
            Type::Int(int) => int.to_string(),
            Type::Float(32) => "f32".to_string(),
            _ => if is_sized { "f64" } else { "float" }.to_string(),
        }
    }

    /// Emits a conversion between two number types, or from a string, with a panic if the
    /// value does not fit.
    fn convert(&mut self, value: &str, from: Type, to: Type, span: Span) -> String {
        let (from_llvm, to_llvm) = (llvm_type(from), llvm_type(to));
        match (from, to) {
            (Type::View(_), _) => self.parts_of_view(value).0,
            (Type::Pointer(_) | Type::Function(_), Type::Pointer(_) | Type::Function(_)) => {
                value.to_string()
            }
            (Type::Pointer(_) | Type::Function(_), _) => {
                self.assign(&format!("ptrtoint ptr {value} to {to_llvm}"))
            }
            (_, Type::Pointer(_) | Type::Function(_)) => {
                self.assign(&format!("inttoptr {from_llvm} {value} to ptr"))
            }
            (Type::String, Type::Int(target)) if target.bits == 128 => {
                let name = self.number_name(to);
                let constant = self.module.constant(&name);
                let function = format!("{name}_from_string");
                let arguments = format!("ptr {value}, ptr {constant}, i64 {}", name.len());
                let (number, _) = self.call_wide(&function, &arguments, "ptr, ptr, i64");
                self.check_runtime_error(span);
                number
            }
            (Type::String, Type::Int(target)) => {
                // The limits are passed as 64 bits, whatever their sign.
                let name = self.number_name(to);
                let constant = self.module.constant(&name);
                let number = self.assign(&format!(
                    "call i64 @aion_rt_int_from_string(ptr {value}, i64 {}, i64 {}, ptr {constant}, \
                     i64 {})",
                    target.min(),
                    target.max(),
                    name.len()
                ));
                self.check_runtime_error(span);
                if target.bits == 64 {
                    return number;
                }
                self.assign(&format!("trunc i64 {number} to {to_llvm}"))
            }
            (Type::String, _) => {
                let name = self.number_name(to);
                let constant = self.module.constant(&name);
                let kind = if to == Type::Float(32) {
                    "f32"
                } else {
                    "float"
                };
                let number = self.assign(&format!(
                    "call {to_llvm} @aion_rt_{kind}_from_string(ptr {value}, ptr {constant}, i64 {})",
                    name.len()
                ));
                self.check_runtime_error(span);
                number
            }
            (Type::Int(source), Type::Int(target)) => {
                let name = self.number_name(to);
                let mut limits = Vec::new();
                if source.min() < target.min() {
                    limits.push((CompareOp::Lt, target.min().to_string()));
                }
                if source.max() > target.max() {
                    // Below the largest value of a type of at most 128 bits, so it fits.
                    limits.push((CompareOp::Gt, int_constant(target.max() as i128, from)));
                }
                for (op, limit) in limits {
                    let outside = self.compare(op, from, value, &limit);
                    self.panic_if(&outside, &format!("value does not fit in `{name}`"), span);
                }
                let instruction = match source.bits.cmp(&target.bits) {
                    std::cmp::Ordering::Equal => return value.to_string(),
                    std::cmp::Ordering::Greater => "trunc",
                    std::cmp::Ordering::Less if source.signed => "sext",
                    std::cmp::Ordering::Less => "zext",
                };
                self.assign(&format!("{instruction} {from_llvm} {value} to {to_llvm}"))
            }
            (Type::Int(source), _) if source.bits == 128 => {
                let name = format!("{to_llvm}_from_{}", source.sized_name());
                let halves = self.halves(value);
                self.module
                    .intrinsics
                    .insert(format!("declare {to_llvm} @aion_rt_{name}(i64, i64)\n"));
                self.assign(&format!("call {to_llvm} @aion_rt_{name}({halves})"))
            }
            (Type::Int(source), _) => {
                let sign = sign_letter(source);
                self.assign(&format!("{sign}itofp {from_llvm} {value} to {to_llvm}"))
            }
            (_, Type::Int(target)) => {
                // Cutting off the fraction first makes both limits exact: each
                // is zero or a power of two. NaN fails the comparisons.
                let value = self.convert(value, from, Type::FLOAT, span);
                let whole = self.truncate(&value);
                let min = float_constant(target.min() as f64);
                let end = float_constant(2f64.powi(if target.signed {
                    target.bits as i32 - 1
                } else {
                    target.bits as i32
                }));
                let above = self.compare(CompareOp::Ge, Type::FLOAT, &whole, &min);
                let below = self.compare(CompareOp::Lt, Type::FLOAT, &whole, &end);
                let fits = self.assign(&format!("and i1 {above}, {below}"));
                let outside = self.assign(&format!("xor i1 {fits}, true"));
                let name = self.number_name(to);
                self.panic_if(&outside, &format!("value does not fit in `{name}`"), span);
                let sign = sign_letter(target);
                if target.bits == 128 {
                    let name = format!("{}_from_double", target.sized_name());
                    return self
                        .call_wide(&name, &format!("double {whole}"), "double")
                        .0;
                }
                self.assign(&format!("fpto{sign}i double {whole} to {to_llvm}"))
            }
            (Type::Float(32), Type::Float(64)) => {
                self.assign(&format!("fpext float {value} to double"))
            }
            (Type::Float(64), Type::Float(32)) => {
                self.assign(&format!("fptrunc double {value} to float"))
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

    fn is_stack_over(&mut self) -> String {
        self.module
            .intrinsics
            .insert("declare ptr @llvm.stacksave.p0()\n".to_string());
        // The stack pointer is the end of the frame, however large that is.
        let end = self.assign("call ptr @llvm.stacksave.p0()");
        let limit = self.assign("load ptr, ptr @aion_rt_stack_limit");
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
            .insert("declare ptr @llvm.stacksave.p0()\n".to_string());
        let here = self.assign("call ptr @llvm.stacksave.p0()");
        let here = self.assign(&format!("ptrtoint ptr {here} to i64"));
        let limit = self.assign("load ptr, ptr @aion_rt_stack_limit");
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
            "call void @aion_rt_panic(ptr {constant}, i64 {})",
            message.len()
        ));
        self.line("unreachable");
    }
}

/// Writes an integer the way LLVM reads it back in any signedness: as the signed
/// number with the same bits.
fn int_constant(value: i128, ty: Type) -> String {
    match ty {
        Type::Int(IntType {
            bits,
            signed: false,
        }) if bits < 128 && value >= 1 << (bits - 1) => (value - (1 << bits)).to_string(),
        _ => value.to_string(),
    }
}

/// Writes the bits of a `float` in hexadecimal, as decimals might be rounded. LLVM also
/// takes those of 64 bits for `f32`, if the value has the same in both.
fn float_constant(value: f64) -> String {
    format!("0x{:016X}", value.to_bits())
}

/// The letter that tells signed from unsigned instructions in LLVM.
fn sign_letter(ty: IntType) -> &'static str {
    if ty.signed { "s" } else { "u" }
}

/// The path to each reference in a value of a type. Empty for a reference itself.
fn references(program: &Program, ty: Type) -> Vec<(Vec<usize>, Reference)> {
    fn visit(
        program: &Program,
        ty: Type,
        path: &mut Vec<usize>,
        found: &mut Vec<(Vec<usize>, Reference)>,
    ) {
        match ty {
            Type::String => found.push((path.clone(), Reference::String)),
            Type::List(_)
            | Type::Map(_)
            | Type::Error
            | Type::Any
            | Type::Interface(_)
            | Type::Class(_)
            | Type::Optional(_) => found.push((path.clone(), Reference::List)),
            Type::Sync(_) => found.push((path.clone(), Reference::Handle)),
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

fn element_type(program: &Program, ty: Type) -> Type {
    match ty {
        Type::List(ListId(id)) => program.lists[id],
        Type::Pointer(PointerId(id)) => program.pointers[id],
        Type::Array(ArrayId(id)) => program.arrays[id].0,
        Type::View(ViewId(id)) => program.views[id],
        Type::Class(id) | Type::Optional(id) => Type::Struct(id),
        _ => unreachable!("only these have elements"),
    }
}

fn array_length(program: &Program, ty: Type) -> String {
    let Type::Array(ArrayId(id)) = ty else {
        unreachable!("only arrays have a fixed length");
    };
    program.arrays[id].1.to_string()
}

/// Whether the operand for a value is an address where nothing else changes it. LLVM is slow
/// with large values that are not in memory, so this is how those with arrays are passed on.
fn in_memory(program: &Program, ty: Type) -> bool {
    match ty {
        Type::Array(_) => true,
        Type::Struct(StructId(id)) => {
            let mut fields = program.structs[id].fields.iter();
            fields.any(|field| in_memory(program, *field))
        }
        _ => false,
    }
}

fn operand_type(program: &Program, ty: Type) -> Cow<'static, str> {
    if in_memory(program, ty) {
        Cow::Borrowed("ptr")
    } else {
        llvm_type(ty)
    }
}

fn global_name(program: &Program, index: usize) -> String {
    let global = &program.globals[index];
    let module = escape(program.modules[global.module].as_bytes());
    // No function has a name with a `$`.
    format!("aion.{module}.{}$", escape(global.name.as_bytes()))
}

/// Writes a value that is known while compiling.
fn known_value(module: &mut Module, value: &Expr) -> String {
    match &value.kind {
        ExprKind::Int(number) => int_constant(*number, value.ty),
        ExprKind::Float(number) => float_constant(*number),
        ExprKind::Bool(value) => value.to_string(),
        ExprKind::Null => "null".to_string(),
        ExprKind::Bytes(bytes) => module.bytes(bytes),
        ExprKind::FunctionAddress(id) => symbol(module.program, &module.program.functions[id.0]),
        ExprKind::Convert(inner) => {
            let from = known_value(module, inner);
            match inner.ty {
                Type::Int(_) => format!("inttoptr ({} {from} to ptr)", llvm_type(inner.ty)),
                _ => from,
            }
        }
        ExprKind::Array(values) => {
            let values: Vec<_> = values
                .iter()
                .map(|value| {
                    let known = known_value(module, value);
                    format!("{} {known}", llvm_type(value.ty))
                })
                .collect();
            format!("[{}]", values.join(", "))
        }
        ExprKind::Repeat(element) => {
            let known = known_value(module, element);
            if matches!(known.as_str(), "0" | "false" | "null" | "zeroinitializer") {
                return "zeroinitializer".to_string();
            }
            let count = array_length(module.program, value.ty);
            let count = count.parse().expect("it is the number of elements");
            let one = format!("{} {known}", llvm_type(element.ty));
            format!("[{}]", vec![one; count].join(", "))
        }
        ExprKind::Struct(fields) => {
            let Type::Struct(id) = value.ty else {
                unreachable!("only structs have fields");
            };
            let types = &module.program.structs[id.0].fields;
            let mut values = vec!["zeroinitializer".to_string(); types.len()];
            for (index, field) in fields {
                values[*index] = known_value(module, field);
            }
            let values: Vec<_> = types
                .iter()
                .zip(values)
                .map(|(ty, value)| format!("{} {value}", llvm_type(*ty)))
                .collect();
            format!("{{ {} }}", values.join(", "))
        }
        _ => unreachable!("the checker only lets known values through"),
    }
}

/// Whether comparing two values calls the runtime, or the library that adds fractions on
/// processors without registers for them.
fn needs_runtime(program: &Program, ty: Type) -> bool {
    match ty {
        Type::Array(_)
        | Type::View(_)
        | Type::String
        | Type::List(_)
        | Type::Map(_)
        | Type::Error
        | Type::Any
        | Type::Interface(_)
        | Type::Class(_)
        | Type::Optional(_)
        | Type::Float(_) => true,
        Type::Struct(id) => {
            let fields = &program.structs[id.0].fields;
            fields.iter().any(|ty| needs_runtime(program, *ty))
        }
        _ => false,
    }
}

/// Whether a function is defined in another language.
fn is_foreign(function: &Function) -> bool {
    matches!(function.linkage, Linkage::Foreign { .. })
}

fn is_variadic(function: &Function) -> bool {
    function.linkage == Linkage::Foreign { is_variadic: true }
}

/// The type of a value that goes to or comes from C. Who gives a small number extends it to
/// a whole register, on the systems that ask for that.
fn c_type(ty: Type) -> Cow<'static, str> {
    match ty {
        Type::Bool => "i1 zeroext".into(),
        Type::Int(int) if int.bits < 32 => {
            let extend = if int.signed { "signext" } else { "zeroext" };
            format!("i{} {extend}", int.bits).into()
        }
        _ => llvm_type(ty),
    }
}

/// The same for a result, where LLVM writes this before the type.
fn c_result(ty: Type) -> Cow<'static, str> {
    match c_type(ty).split_once(' ') {
        Some((ty, extend)) => format!("{extend} {ty}").into(),
        None => llvm_type(ty),
    }
}

/// How many bytes a value takes, as a constant of LLVM.
fn size_of(ty: Type) -> String {
    let ty = llvm_type(ty);
    format!("ptrtoint (ptr getelementptr ({ty}, ptr null, i32 1) to i64)")
}

fn llvm_type(ty: Type) -> Cow<'static, str> {
    Cow::Borrowed(match ty {
        Type::Int(IntType { bits: 8, .. }) => "i8",
        Type::Int(IntType { bits: 16, .. }) => "i16",
        Type::Int(IntType { bits: 32, .. }) => "i32",
        Type::Int(IntType { bits: 128, .. }) => "i128",
        Type::Int(_) => "i64",
        Type::Float(32) => "float",
        Type::Float(_) => "double",
        Type::Bool => "i1",
        // An object of the runtime.
        Type::String
        | Type::List(_)
        | Type::Map(_)
        | Type::Pointer(_)
        | Type::Function(_)
        | Type::Error
        | Type::Any
        | Type::Interface(_)
        | Type::Class(_)
        | Type::Optional(_)
        | Type::Sync(_) => "ptr",
        Type::Struct(StructId(id)) => return Cow::Owned(format!("%struct.{id}")),
        Type::View(_) => "%aion.view",
        Type::Array(ArrayId(id)) => return Cow::Owned(format!("%array.{id}")),
        Type::Void => "void",
    })
}
