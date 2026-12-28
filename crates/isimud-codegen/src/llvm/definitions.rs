//! The functions of a module: those of the program, and those that compare, write and describe its types.

use super::*;
use isimud_sema::hir::Guest;

/// Emits the function that C starts a program with.
pub(super) fn define_main(program: &Program) -> String {
    let mut calls = start_calls(program, program.starts.iter().chain(&program.main));
    let has_tests = !program.tests.is_empty();
    if has_tests {
        calls.push_str(&test_calls(program));
    }
    if program.has_threads() {
        // They can still use the variables outside functions.
        calls.push_str("  call void @isimud_rt_task_finish()\n");
    }
    if program.globals.iter().any(|global| global.value.is_none()) {
        calls.push_str("  call void @isimud.end()\n");
    }
    // Any other code, also 0, tells that the test did not get to its end.
    let end = if has_tests {
        format!(
            "  %is_good = icmp eq i32 %status, 0\n  \
             %code = select i1 %is_good, i32 {TEST_PASSED}, i32 %status\n  ret i32 %code\n"
        )
    } else {
        "  ret i32 %status\n".to_string()
    };
    format!(
        "define i32 @main(i32 %count, ptr %args) {{\nentry:\n  \
         call void @isimud_rt_start(i32 %count, ptr %args)\n{calls}  \
         %status = call i32 @isimud_rt_finish()\n{end}}}\n"
    )
}

/// Calls the test with the number that the program was given.
fn test_calls(program: &Program) -> String {
    let mut cases = String::new();
    let mut blocks = String::new();
    for (index, id) in program.tests.iter().enumerate() {
        let function = &program.functions[id.0];
        let name = symbol(program, function);
        let _ = write!(cases, "i64 {index}, label %test{index} ");
        let _ = writeln!(blocks, "test{index}:");
        let _ = if function.throws {
            writeln!(
                blocks,
                "  %failure{index} = call ptr {name}()\n  \
                 call void @isimud_rt_unhandled(ptr %failure{index})"
            )
        } else {
            writeln!(blocks, "  call void {name}()")
        };
        blocks.push_str("  br label %tested\n");
    }
    format!(
        "  %test = call i64 @isimud_rt_test_number()\n  \
         switch i64 %test, label %tested [ {cases}]\n{blocks}tested:\n"
    )
}

/// Calls functions whose errors nothing handles.
pub(super) fn start_calls<'a>(
    program: &Program,
    functions: impl Iterator<Item = &'a FunctionId>,
) -> String {
    let mut calls = String::new();
    for (index, id) in functions.enumerate() {
        let function = &program.functions[id.0];
        let name = symbol(program, function);
        let _ = if function.throws {
            writeln!(
                calls,
                "  %error{index} = call ptr {name}()\n  \
                 call void @isimud_rt_unhandled(ptr %error{index})"
            )
        } else {
            writeln!(calls, "  call void {name}()")
        };
    }
    calls
}

/// What a library does when it is loaded, as it has no `main` that would do it.
pub(super) fn define_start(program: &Program) -> String {
    if program.starts.is_empty() {
        return String::new();
    }
    format!(
        "@llvm.global_ctors = appending global [1 x {{ i32, ptr, ptr }}] \
         [{{ i32, ptr, ptr }} {{ i32 65535, ptr @isimud.begin, ptr null }}]\n\n\
         define internal void @isimud.begin() {{\nentry:\n{}  ret void\n}}\n",
        start_calls(program, program.starts.iter())
    )
}

/// Emits the function that releases what variables outside functions have, the last first.
pub(super) fn define_end(module: &mut Module) -> String {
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
        "\ndefine internal void @isimud.end() {{\nentry:\n{}{}}}\n",
        body.slots, body.code
    )
}

pub(super) fn define(module: &mut Module, index: usize) -> String {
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
            .map(|param| c_type(param.ty))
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
    body.moves = Moves::of(body.module.program, index, &body.module.borrows);
    body.signs = Signs::of(function);
    let mut borrowed = Vec::new();
    for (index, local) in function.locals.iter().enumerate() {
        if local.global.is_some() {
            // It outlives the function.
            continue;
        }
        if body.module.borrows.has(body.function, LocalId(index)) {
            // Something else releases what it has.
            if index >= function.param_count {
                borrowed.push((index, local.ty));
            }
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
    let debug = body.open_scope(function);
    body.check_stack(function);
    let mut params = Vec::new();
    if in_memory(body.module.program, function.result) {
        params.push("ptr %result".to_string());
    }
    for (index, param) in function.locals[..function.param_count].iter().enumerate() {
        let ty = if function.linkage == Linkage::Isimud {
            operand_type(body.module.program, param.ty)
        } else {
            c_type(param.ty)
        };
        params.push(format!("{ty} %p{index}"));
        body.keep(&format!("%p{index}"), param.ty, &format!("%v{index}"));
        body.declare_variable(LocalId(index));
    }
    // Storing to a variable releases what it held before.
    for (place, kind) in body.references.clone() {
        if place.local >= function.param_count {
            let slot = body.address(&place);
            let ty = kind.llvm_type();
            body.line(&format!("store {ty} zeroinitializer, ptr {slot}"));
        }
    }
    for (index, ty) in borrowed {
        // Debuggers can show it before it has a value.
        body.clear(&format!("%v{index}"), ty);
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
    let result = if function.linkage == Linkage::Isimud {
        returned_type(body.module.program, function)
    } else {
        c_result(function.result)
    };
    format!(
        // A call at the end stays one, so that a recursion that never ends uses up the stack and
        // panics. As a loop it would go on forever.
        "\ndefine {}{result} {}({}){} \"disable-tail-calls\"=\"true\"{section}{debug} \
         {{\nentry:\n{early}{}{}}}\n",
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
pub(super) fn define_equality(module: &mut Module, id: StructId) -> String {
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
        "\ndefine internal i32 @isimud.equal.{}({ty} %left, {ty} %right){} {{\nentry:\n{}{}}}\n",
        id.0, body.module.attributes, body.slots, body.code
    )
}

/// The language that has the values of a class.
fn guest_of(program: &Program, id: StructId) -> Option<Guest> {
    let mut languages = Guest::ALL.into_iter();
    languages.find(|language| program.guests[*language as usize] == Some(id))
}

/// Emits the function that writes a value of a struct, which it takes over.
pub(super) fn define_text(module: &mut Module, id: StructId) -> String {
    let guest = guest_of(module.program, id);
    if let Some(guest) = guest {
        // Its language knows how to write it. Releasing the object lets go of the value.
        return format!(
            "\ndefine internal ptr @isimud.text.{}({} %value) {{\nentry:\n  \
             %id = {}\n  \
             %text = call ptr @isimud_rt_{}_text(i64 %id)\n  ret ptr %text\n}}\n",
            id.0,
            operand_type(module.program, Type::Struct(id)),
            if in_memory(module.program, Type::Struct(id)) {
                "load i64, ptr %value".to_string()
            } else {
                format!("extractvalue %struct.{} %value, 0", id.0)
            },
            guest.first()
        );
    }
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
        "\ndefine internal ptr @isimud.text.{}({} %value) {{\nentry:\n{}{}}}\n",
        id.0,
        operand_type(body.module.program, ty),
        body.slots,
        body.code
    )
}

/// How many bytes a value takes in a stack slot, or a few more.
pub(super) fn most_bytes(program: &Program, ty: Type) -> u64 {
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
/// `IsimudElement`: their size and how to retain, release, write and compare them.
pub(super) fn define_element(module: &mut Module, id: ListId) -> String {
    let ty = module.program.lists[id.0];
    let equal = matches!(
        ty,
        Type::Struct(_)
            | Type::Array(_)
            | Type::View(_)
            | Type::Any
            | Type::Interface(_)
            | Type::Closure(_)
            | Type::Decimal
    )
    .then_some(ty);
    // As in `IsimudKind` of the runtime.
    let kind = match ty {
        Type::Int(IntType { signed: true, .. }) => 1,
        Type::Int(_) | Type::Bool | Type::Pointer(_) | Type::Function(_) => 2,
        Type::Class(_) | Type::Optional(_) | Type::Sync(_) => 2,
        Type::Float(_) => 3,
        Type::String => 4,
        Type::List(_) => 5,
        Type::Map(_) => 6,
        Type::Struct(id) if module.program.structs[id.0].is_ordered => 7,
        Type::Decimal => 7,
        Type::Char => 8,
        _ => 0,
    };
    let name = format!("@isimud.list.{}", id.0);
    describe(module, &name, &llvm_type(ty), &[ty], kind, equal)
}

/// The same for the entries of a type of map, whose values `equal` compares.
pub(super) fn define_entry(module: &mut Module, id: MapId) -> String {
    let (key, value) = module.program.maps[id.0];
    let entry = entry_type(module.program, id);
    let name = format!("@isimud.map.{}", id.0);
    describe(module, &name, &entry, &[key, value], 0, Some(value))
}

/// Finds the numbers and strings of a tuple that is a key, and the path to each.
pub(super) fn find_key_parts(
    program: &Program,
    id: StructId,
    path: &str,
    found: &mut Vec<(String, Type)>,
) {
    for (index, ty) in program.structs[id.0].fields.iter().enumerate() {
        let path = format!("{path}, i32 {index}");
        match ty {
            Type::Struct(inner) => find_key_parts(program, *inner, &path, found),
            ty => found.push((path, *ty)),
        }
    }
}

/// Whether a struct has the fields of the objects of a class.
pub(super) fn is_object(program: &Program, ty: Type) -> bool {
    matches!(ty, Type::Struct(id) if program.structs[id.0].is_class)
}

/// Whether the elements of a list are the fields of objects that can lead back to themselves.
pub(super) fn is_tracked(program: &Program, types: &[Type]) -> bool {
    matches!(types, [Type::Struct(id)] if program.structs[id.0].is_cyclic)
}

/// Emits how other languages see the values of a type, as the `IsimudOutside` of the runtime, and
/// returns its name. That is `null` for programs without them and for the entries of maps.
fn describe_outside(
    module: &Module,
    name: &str,
    whole: &str,
    types: &[Type],
    code: &mut String,
) -> String {
    let program = module.program;
    let [ty] = types else {
        return "null".to_string();
    };
    if program.guests.iter().all(Option::is_none) {
        return "null".to_string();
    }
    let mut starts = Vec::new();
    let mut entry = "null".to_string();
    let (kind, parts) = match *ty {
        Type::Int(int) => (if int.signed { 'i' } else { 'u' }, Vec::new()),
        Type::Bool => ('b', Vec::new()),
        Type::Float(_) => ('f', Vec::new()),
        Type::Decimal => ('d', Vec::new()),
        Type::String => ('s', Vec::new()),
        Type::Char => ('c', Vec::new()),
        Type::List(ListId(id)) => ('l', vec![program.lists[id]]),
        Type::Map(MapId(id)) => {
            entry = format!("@isimud.map.{id}");
            let (key, value) = program.maps[id];
            ('m', vec![key, value])
        }
        Type::Struct(id) if guest_of(program, id) == Some(Guest::Python) => ('o', Vec::new()),
        Type::Struct(id) if guest_of(program, id).is_some() => ('q', Vec::new()),
        Type::Struct(id) if program.structs[id.0].is_tuple => {
            let fields = program.structs[id.0].fields.clone();
            for index in 0..fields.len() {
                starts.push(format!(
                    "i64 ptrtoint (ptr getelementptr ({whole}, ptr null, i32 0, i32 {index}) to i64)"
                ));
            }
            ('t', fields)
        }
        Type::Class(id) if guest_of(program, id).is_some() => ('r', vec![Type::Struct(id)]),
        Type::Class(_) | Type::Optional(_) | Type::Any | Type::Interface(_) => ('r', Vec::new()),
        _ => return "null".to_string(),
    };
    let lists: Option<Vec<_>> = parts
        .iter()
        .map(|part| program.lists.iter().position(|known| known == part))
        .collect();
    // The checker made a list of each part of what goes to other languages.
    let Some(lists) = lists else {
        return "null".to_string();
    };
    let mut table = |suffix: &str, ty: &str, values: Vec<String>| {
        if values.is_empty() {
            return "null".to_string();
        }
        let table = format!("{name}.{suffix}");
        let _ = writeln!(
            code,
            "\n{table} = private constant [{} x {ty}] [{}]",
            values.len(),
            values.join(", ")
        );
        table
    };
    let lists = lists.iter().map(|id| format!("ptr @isimud.list.{id}"));
    let (lists, count) = (table("parts", "ptr", lists.collect()), parts.len());
    let starts = table("starts", "i64", starts);
    let outside = format!("{name}.outside");
    let _ = writeln!(
        code,
        "\n{outside} = private constant {{ i64, i64, ptr, ptr, ptr }} {{ i64 {}, i64 {count}, \
         ptr {lists}, ptr {starts}, ptr {entry} }}",
        u32::from(kind)
    );
    outside
}

/// Emits an `IsimudElement` called `name`. `whole` is the LLVM type of the element, which
/// is either a value of the only one of `types`, or a struct with one of each.
pub(super) fn describe(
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
                    "call void @isimud_rt_drop(ptr %slot, i64 {depth}, ptr {drop}, ptr {failing})"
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
                "call ptr @isimud_rt_string_from_entry(ptr {key}, ptr {value})"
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
            body.line("call void @isimud_rt_cannot_move()");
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
    let outside = describe_outside(module, name, whole, types, &mut code);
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
        "\n{name} = private constant {{ i64, ptr, ptr, ptr, i64, ptr, i64, i64, ptr, i64, ptr, ptr, ptr }} {{ \
         i64 {}, ptr {retain}, ptr {release}, ptr {text}, i64 {kind}, ptr {equal}, \
         i64 {key_size}, i64 {value_offset}, ptr {before}, i64 {is_tracked}, ptr {key_parts}, \
         ptr {move_to}, ptr {outside} }}",
        offset("i64 1")
    );
    code
}
