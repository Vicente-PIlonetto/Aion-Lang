//! How types and constants are written in LLVM IR.

use super::*;

/// Writes an integer the way LLVM reads it back in any signedness: as the signed
/// number with the same bits.
pub(super) fn int_constant(value: i128, ty: Type) -> String {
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
pub(super) fn float_constant(value: f64) -> String {
    format!("0x{:016X}", value.to_bits())
}

/// The letter that tells signed from unsigned instructions in LLVM.
pub(super) fn sign_letter(ty: IntType) -> &'static str {
    if ty.signed { "s" } else { "u" }
}

/// The path to each reference in a value of a type. Empty for a reference itself.
pub(super) fn references(program: &Program, ty: Type) -> Vec<(Vec<usize>, Reference)> {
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
            | Type::Closure(_)
            | Type::Class(_)
            | Type::Optional(_) => found.push((path.clone(), Reference::List)),
            Type::Sync(_) => found.push((path.clone(), Reference::Handle)),
            Type::Owner(held) => found.push((path.clone(), Reference::Owner(held))),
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

/// The pointer or view that an owner or loan is like, and other types as they are.
pub(super) fn seen(ty: Type) -> Type {
    ty.held().map_or(ty, Held::like)
}

pub(super) fn element_type(program: &Program, ty: Type) -> Type {
    match seen(ty) {
        Type::List(ListId(id)) => program.lists[id],
        Type::Pointer(PointerId(id)) => program.pointers[id],
        Type::Array(ArrayId(id)) => program.arrays[id].0,
        Type::View(ViewId(id)) => program.views[id],
        Type::Class(id) | Type::Optional(id) => Type::Struct(id),
        _ => unreachable!("only these have elements"),
    }
}

pub(super) fn array_length(program: &Program, ty: Type) -> String {
    let Type::Array(ArrayId(id)) = ty else {
        unreachable!("only arrays have a fixed length");
    };
    program.arrays[id].1.to_string()
}

/// Whether the operand for a value is an address where nothing else changes it. LLVM is slow
/// with large values that are not in memory, so this is how those with arrays are passed on.
pub(super) fn in_memory(program: &Program, ty: Type) -> bool {
    match ty {
        Type::Array(_) => true,
        Type::Struct(StructId(id)) => {
            let mut fields = program.structs[id].fields.iter();
            fields.any(|field| in_memory(program, *field))
        }
        _ => false,
    }
}

pub(super) fn operand_type(program: &Program, ty: Type) -> Cow<'static, str> {
    if in_memory(program, ty) {
        Cow::Borrowed("ptr")
    } else {
        llvm_type(ty)
    }
}

pub(super) fn global_name(program: &Program, index: usize) -> String {
    let global = &program.globals[index];
    let module = escape(program.modules[global.module].as_bytes());
    // No function has a name with a `$`.
    format!("isimud.{module}.{}$", escape(global.name.as_bytes()))
}

/// Whether a value is written out in full, so that the executable can hold it.
pub(super) fn is_fixed(program: &Program, value: &Expr) -> bool {
    let is_whole = match &value.kind {
        ExprKind::Int(_)
        | ExprKind::Float(_)
        | ExprKind::Decimal(..)
        | ExprKind::Bool(_)
        | ExprKind::Str(_) => true,
        // An object is a list of its fields, but it is shared and can change.
        ExprKind::List(values) => {
            // The runtime keeps something before those that can lead back to themselves.
            values
                .first()
                .is_none_or(|first| !is_tracked(program, &[first.ty]))
        }
        ExprKind::Struct(_) => {
            matches!(value.ty, Type::Struct(id) if !program.structs[id.0].is_class)
        }
        ExprKind::Array(_) => true,
        _ => false,
    };
    is_whole && value.children().into_iter().all(|v| is_fixed(program, v))
}

/// The type and the parts of a list or an array that the executable holds.
pub(super) fn known_items(module: &mut Module, value: &Expr) -> String {
    let ExprKind::List(values) = &value.kind else {
        return format!("{} {}", llvm_type(value.ty), known_value(module, value));
    };
    let Type::List(ListId(id)) = value.ty else {
        unreachable!("only lists are made this way");
    };
    let (count, element) = (values.len(), llvm_type(values[0].ty));
    let values: Vec<_> = values
        .iter()
        .map(|value| format!("{element} {}", known_value(module, value)))
        .collect();
    // The negative count marks it as never freed or written to.
    format!(
        "{{ %isimud.list, [{count} x {element}] }} {{ %isimud.list {{ i64 -1, i64 {count}, \
         i64 {count}, ptr @isimud.list.{id} }}, [{count} x {element}] [{}] }}",
        values.join(", ")
    )
}

/// Writes a value that is known while compiling.
pub(super) fn known_value(module: &mut Module, value: &Expr) -> String {
    match &value.kind {
        ExprKind::Int(number) => int_constant(*number, value.ty),
        ExprKind::Float(number) => float_constant(*number),
        ExprKind::Decimal(digits, scale) => decimal_constant(*digits, *scale),
        ExprKind::Bool(value) => value.to_string(),
        ExprKind::Str(text) => module.string(text),
        ExprKind::List(values) if values.is_empty() => "@isimud_rt_empty_list".to_string(),
        ExprKind::List(_) => module.table(value),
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
pub(super) fn needs_runtime(program: &Program, ty: Type) -> bool {
    match ty {
        Type::Array(_)
        | Type::View(_)
        | Type::String
        | Type::List(_)
        | Type::Map(_)
        | Type::Error
        | Type::Any
        | Type::Interface(_)
        | Type::Closure(_)
        | Type::Class(_)
        | Type::Optional(_)
        | Type::Float(_)
        | Type::Decimal => true,
        Type::Struct(id) => {
            let fields = &program.structs[id.0].fields;
            fields.iter().any(|ty| needs_runtime(program, *ty))
        }
        _ => false,
    }
}

/// Whether a function is defined in another language.
pub(super) fn is_foreign(function: &Function) -> bool {
    matches!(function.linkage, Linkage::Foreign { .. })
}

pub(super) fn is_variadic(function: &Function) -> bool {
    function.linkage == Linkage::Foreign { is_variadic: true }
}

/// The type of a value that goes to or comes from C. Who gives a small number extends it to
/// a whole register, on the systems that ask for that.
pub(super) fn c_type(ty: Type) -> Cow<'static, str> {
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
pub(super) fn c_result(ty: Type) -> Cow<'static, str> {
    match c_type(ty).split_once(' ') {
        Some((ty, extend)) => format!("{extend} {ty}").into(),
        None => llvm_type(ty),
    }
}

/// How many bytes a value takes, as a constant of LLVM.
pub(super) fn size_of(ty: Type) -> String {
    let ty = llvm_type(ty);
    format!("ptrtoint (ptr getelementptr ({ty}, ptr null, i32 1) to i64)")
}

/// The parts of a `decimal`, as in `IsimudDecimal` of the runtime.
pub(super) fn decimal_constant(digits: i128, scale: u32) -> String {
    let (low, high) = (digits as u64, (digits >> 64) as u64);
    format!("{{ i64 {low}, i64 {high}, i64 {scale} }}")
}

pub(super) fn llvm_type(ty: Type) -> Cow<'static, str> {
    Cow::Borrowed(match seen(ty) {
        Type::Int(IntType { bits: 8, .. }) => "i8",
        Type::Int(IntType { bits: 16, .. }) => "i16",
        Type::Int(IntType { bits: 32, .. }) => "i32",
        Type::Int(IntType { bits: 128, .. }) => "i128",
        Type::Int(_) => "i64",
        Type::Float(32) => "float",
        Type::Float(_) => "double",
        Type::Decimal => "%isimud.decimal",
        Type::Bool => "i1",
        Type::Char => "i32",
        // An object of the runtime.
        Type::String
        | Type::List(_)
        | Type::Map(_)
        | Type::Pointer(_)
        | Type::Function(_)
        | Type::Error
        | Type::Any
        | Type::Interface(_)
        | Type::Closure(_)
        | Type::Class(_)
        | Type::Optional(_)
        | Type::Sync(_) => "ptr",
        Type::Owner(_) | Type::Loan(..) => unreachable!("they are seen as pointers and views"),
        Type::Struct(StructId(id)) => return Cow::Owned(format!("%struct.{id}")),
        Type::View(_) => "%isimud.view",
        Type::Array(ArrayId(id)) => return Cow::Owned(format!("%array.{id}")),
        Type::Void => "void",
    })
}
