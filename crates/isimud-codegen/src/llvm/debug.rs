//! What debuggers read: which line each instruction is from, and where variables are.

use super::*;

/// The bytes before the text of a string and before the elements of a list, in the runtime.
const STRING_HEADER: u64 = 16;
const LIST_HEADER: u64 = 32;

/// The last column that LLVM takes. Zero stands for one that is not known.
const LAST_COLUMN: usize = 65535;

/// How many blocks can be in each other, as LLVM needs some of its stack for each. In more than
/// that, variables show before they have a value.
const MOST_BLOCKS: usize = 200;

/// The metadata of a module.
pub(super) struct Debug {
    /// The text of each node, by its number.
    nodes: Vec<String>,
    /// The number of those that can be used more than once, by their text.
    known: HashMap<String, usize>,
    types: HashMap<Type, usize>,
    /// The folder that the names of files start from.
    folder: String,
    unit: usize,
    globals: Vec<usize>,
}

impl Debug {
    pub(super) fn new(folder: &str, main: &str) -> Self {
        let mut debug = Self {
            nodes: Vec::new(),
            known: HashMap::new(),
            types: HashMap::new(),
            folder: folder.to_string(),
            unit: 0,
            globals: Vec::new(),
        };
        let file = debug.file(main);
        debug.unit = debug.reserve();
        // DWARF has no number for Isimud, and debuggers know how to write the values of C.
        debug.nodes[debug.unit] = format!(
            "distinct !DICompileUnit(language: DW_LANG_C99, file: !{file}, producer: \"isimud\", \
             isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, globals: !GLOBALS)"
        );
        debug
    }

    fn reserve(&mut self) -> usize {
        self.nodes.push(String::new());
        self.nodes.len() - 1
    }

    fn node(&mut self, text: String) -> usize {
        if let Some(id) = self.known.get(&text) {
            return *id;
        }
        let id = self.reserve();
        self.nodes[id].clone_from(&text);
        self.known.insert(text, id);
        id
    }

    fn list(&mut self, items: &[usize]) -> usize {
        let items: Vec<_> = items.iter().map(|id| format!("!{id}")).collect();
        self.node(format!("!{{{}}}", items.join(", ")))
    }

    fn file(&mut self, name: &str) -> usize {
        let name = escape(name.as_bytes());
        let folder = escape(self.folder.as_bytes());
        self.node(format!(
            "!DIFile(filename: \"{name}\", directory: \"{folder}\")"
        ))
    }

    fn function(&mut self, source: &SourceFile, name: &str, line: usize) -> usize {
        let file = self.file(source.name());
        let nothing = self.node("!{null}".to_string());
        let ty = self.node(format!("!DISubroutineType(types: !{nothing})"));
        let id = self.reserve();
        self.nodes[id] = format!(
            "distinct !DISubprogram(name: \"{}\", scope: !{file}, file: !{file}, line: {line}, \
             type: !{ty}, scopeLine: {line}, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, \
             unit: !{})",
            escape(name.as_bytes()),
            self.unit
        );
        id
    }

    /// Adds a variable outside functions, and returns what its definition ends with.
    pub(super) fn global(
        &mut self,
        program: &Program,
        source: &SourceFile,
        name: &str,
        ty: Type,
    ) -> String {
        let (file, ty) = (self.file(source.name()), self.ty(program, ty));
        let variable = self.reserve();
        self.nodes[variable] = format!(
            "distinct !DIGlobalVariable(name: \"{}\", scope: !{}, file: !{file}, type: !{ty}, \
             isLocal: true, isDefinition: true)",
            escape(name.as_bytes()),
            self.unit
        );
        let id = self.node(format!(
            "!DIGlobalVariableExpression(var: !{variable}, expr: !DIExpression())"
        ));
        self.globals.push(id);
        format!(", !dbg !{id}")
    }

    fn ty(&mut self, program: &Program, ty: Type) -> usize {
        if let Some(id) = self.types.get(&ty) {
            return *id;
        }
        // A type can lead back to itself.
        let id = self.reserve();
        self.types.insert(ty, id);
        let text = self.type_text(program, ty);
        self.nodes[id] = text;
        id
    }

    fn type_text(&mut self, program: &Program, ty: Type) -> String {
        let bits = layout(program, ty).0 * 8;
        let basic = |name: &str, encoding: &str| {
            format!("!DIBasicType(name: \"{name}\", size: {bits}, encoding: DW_ATE_{encoding})")
        };
        match ty {
            Type::Int(int) => {
                let encoding = if int.signed { "signed" } else { "unsigned" };
                basic(&int.to_string(), encoding)
            }
            Type::Float(32) => basic("f32", "float"),
            Type::Float(_) => basic("float", "float"),
            Type::Decimal => {
                let half = self.ty(program, Type::unsigned(64));
                let scale = self.ty(program, Type::INT);
                let parts = [
                    ("low", half, 0, 64),
                    ("high", half, 64, 64),
                    ("scale", scale, 128, 64),
                ];
                self.members("isimud.decimal", bits, &parts)
            }
            Type::Bool => basic("bool", "boolean"),
            Type::Char => basic("char", "UTF"),
            Type::String => {
                let letter = self.node(
                    "!DIBasicType(name: \"char\", size: 8, encoding: DW_ATE_unsigned_char)"
                        .to_string(),
                );
                let header = [("references", 32), ("room", 32), ("length", 64)];
                self.counted("isimud.string", letter, 8, STRING_HEADER, &header)
            }
            Type::List(ListId(id)) => {
                let element = program.lists[id];
                let size = layout(program, element).0 * 8;
                let element = self.ty(program, element);
                let header = ["references", "length", "capacity", "element"].map(|name| (name, 64));
                self.counted("isimud.list", element, size, LIST_HEADER, &header)
            }
            Type::Map(MapId(id)) => {
                let (key, value) = program.maps[id];
                let entry = self.fields("entry", 0, program, &[("key", key), ("value", value)]);
                let size = layout_of(program, &[key, value]).0 * 8;
                let entry = self.node(entry);
                let header = ["references", "length", "capacity", "element"].map(|name| (name, 64));
                self.counted("isimud.map", entry, size, LIST_HEADER, &header)
            }
            Type::Struct(id) => self.structure(program, id, 0),
            Type::Class(id) | Type::Optional(id) => {
                let fields = self.reserve();
                self.nodes[fields] = self.structure(program, id, LIST_HEADER);
                pointer(Some(fields))
            }
            Type::Pointer(PointerId(id)) => {
                let target = match program.pointers[id] {
                    Type::Void => None,
                    target => Some(self.ty(program, target)),
                };
                pointer(target)
            }
            Type::Array(ArrayId(id)) => {
                let (element, count) = program.arrays[id];
                let element = self.ty(program, element);
                array(element, bits, &format!("count: {count}"))
            }
            Type::View(ViewId(id)) => {
                let element = self.ty(program, program.views[id]);
                let start = self.node(pointer(Some(element)));
                let length = self.ty(program, Type::INT);
                let parts = [("start", start, 0, 64), ("length", length, 64, 64)];
                self.members("view", 128, &parts)
            }
            Type::Owner(held) | Type::Loan(held, _) => self.type_text(program, held.like()),
            Type::Function(_)
            | Type::Error
            | Type::Any
            | Type::Interface(_)
            | Type::Closure(_)
            | Type::Sync(_)
            | Type::Void => pointer(None),
        }
    }

    /// Something with a header and then its elements, of which variables have the address.
    fn counted(
        &mut self,
        name: &str,
        element: usize,
        element_bits: u64,
        header: u64,
        names: &[(&str, u64)],
    ) -> String {
        let mut offset = 0;
        let mut members = Vec::new();
        for (name, bits) in names {
            let number = self.node(format!(
                "!DIBasicType(name: \"int\", size: {bits}, encoding: DW_ATE_signed)"
            ));
            members.push((*name, number, offset, *bits));
            offset += bits;
        }
        // DWARF can tell how many there are, but gdb 18 ends with a failed assertion for a list
        // of lists that does so. `library/debugger` shows all of them.
        let items = self.node(array(element, element_bits, "count: 1"));
        members.push(("items", items, header * 8, element_bits));
        let whole = self.members(name, header * 8 + element_bits, &members);
        let whole = self.node(whole);
        pointer(Some(whole))
    }

    /// A struct or enum, or the object that has these fields after so many bytes.
    fn structure(&mut self, program: &Program, StructId(id): StructId, before: u64) -> String {
        let info = &program.structs[id];
        let mut names: Vec<String> = Vec::new();
        for index in 0..info.fields.len() {
            let fields = info.shapes.iter().flat_map(|shape| &shape.fields);
            let mut named = fields.filter(|(field, _)| *field == index);
            names.push(match named.next() {
                Some((_, name)) => name.clone(),
                // A number tells the variant of an enum.
                None if index == 0 && info.is_enum => "variant".to_string(),
                None => index.to_string(),
            });
        }
        let name = match info.shapes.as_slice() {
            [only] if !info.is_enum => only.name.as_str(),
            _ => "enum",
        };
        let fields = names.iter().map(String::as_str);
        let fields: Vec<_> = fields.zip(info.fields.iter().copied()).collect();
        if !info.is_enum {
            return self.fields(name, before, program, &fields);
        }
        // Its names are clearer than the number.
        let variants = info.shapes.iter().enumerate().map(|(number, shape)| {
            let name = escape(shape.name.as_bytes());
            format!("!DIEnumerator(name: \"{name}\", value: {number})")
        });
        let variants = variants.collect::<Vec<_>>().join(", ");
        let bits = layout(program, info.fields[0]).0 * 8;
        let variant = self.node(format!(
            "!DICompositeType(tag: DW_TAG_enumeration_type, size: {bits}, elements: !{{{variants}}})"
        ));
        let (size, places) = places(program, &info.fields);
        let mut members = Vec::new();
        for (index, ((name, ty), place)) in fields.into_iter().zip(places).enumerate() {
            let bits = layout(program, ty).0 * 8;
            let ty = if index == 0 {
                variant
            } else {
                self.ty(program, ty)
            };
            members.push((name, ty, (before + place) * 8, bits));
        }
        self.members(name, (before + size) * 8, &members)
    }

    fn fields(
        &mut self,
        name: &str,
        before: u64,
        program: &Program,
        fields: &[(&str, Type)],
    ) -> String {
        let types: Vec<_> = fields.iter().map(|(_, ty)| *ty).collect();
        let (size, places) = places(program, &types);
        let mut members = Vec::new();
        for ((name, ty), place) in fields.iter().zip(places) {
            let bits = layout(program, *ty).0 * 8;
            members.push((*name, self.ty(program, *ty), (before + place) * 8, bits));
        }
        self.members(name, (before + size) * 8, &members)
    }

    /// A struct from the name, type, offset and size of each part, in bits.
    fn members(&mut self, name: &str, bits: u64, parts: &[(&str, usize, u64, u64)]) -> String {
        let parts: Vec<_> = parts
            .iter()
            .map(|(name, ty, offset, bits)| {
                self.node(format!(
                    "!DIDerivedType(tag: DW_TAG_member, name: \"{}\", baseType: !{ty}, \
                     size: {bits}, offset: {offset})",
                    escape(name.as_bytes())
                ))
            })
            .collect();
        let parts = self.list(&parts);
        format!(
            "!DICompositeType(tag: DW_TAG_structure_type, name: \"{}\", size: {bits}, \
             elements: !{parts})",
            escape(name.as_bytes())
        )
    }

    /// All of it, for the end of the module.
    pub(super) fn text(mut self, target: Target) -> String {
        let globals = std::mem::take(&mut self.globals);
        let globals = self.list(&globals);
        let format = if cfg!(windows) && target == Target::Host {
            self.node("!{i32 2, !\"CodeView\", i32 1}".to_string())
        } else {
            self.node("!{i32 7, !\"Dwarf Version\", i32 4}".to_string())
        };
        let version = self.node("!{i32 2, !\"Debug Info Version\", i32 3}".to_string());
        let mut text = format!(
            "\ndeclare void @llvm.dbg.declare(metadata, metadata, metadata)\n\
             !llvm.dbg.cu = !{{!{}}}\n!llvm.module.flags = !{{!{format}, !{version}}}\n",
            self.unit
        );
        for (id, node) in self.nodes.iter().enumerate() {
            let node = node.replace("!GLOBALS", &format!("!{globals}"));
            let _ = writeln!(text, "!{id} = {node}");
        }
        text
    }
}

fn pointer(target: Option<usize>) -> String {
    let target = target.map_or("null".to_string(), |id| format!("!{id}"));
    format!("!DIDerivedType(tag: DW_TAG_pointer_type, baseType: {target}, size: 64)")
}

fn array(element: usize, bits: u64, range: &str) -> String {
    format!(
        "!DICompositeType(tag: DW_TAG_array_type, baseType: !{element}, size: {bits}, \
         elements: !{{!DISubrange({range})}})"
    )
}

/// The size and the alignment of a type in bytes, as LLVM lays it out.
fn layout(program: &Program, ty: Type) -> (u64, u64) {
    match ty {
        Type::Int(int) => (u64::from(int.bits / 8), u64::from(int.bits / 8)),
        Type::Float(bits) => (u64::from(bits / 8), u64::from(bits / 8)),
        Type::Decimal => (24, 8),
        Type::Bool => (1, 1),
        Type::Char => (4, 4),
        Type::Struct(StructId(id)) => layout_of(program, &program.structs[id].fields),
        Type::Array(ArrayId(id)) => {
            let (element, count) = program.arrays[id];
            let (size, align) = layout(program, element);
            (size.saturating_mul(count), align)
        }
        Type::View(_) | Type::Owner(Held::Many(_)) | Type::Loan(Held::Many(_), _) => (16, 8),
        Type::Void => (0, 1),
        _ => (8, 8),
    }
}

fn layout_of(program: &Program, fields: &[Type]) -> (u64, u64) {
    let aligns = fields.iter().map(|ty| layout(program, *ty).1);
    (places(program, fields).0, aligns.max().unwrap_or(1))
}

/// The size of a struct with these fields, and where each one starts.
fn places(program: &Program, fields: &[Type]) -> (u64, Vec<u64>) {
    let (mut end, mut most) = (0_u64, 1);
    let mut starts = Vec::new();
    for ty in fields {
        let (size, align) = layout(program, *ty);
        let start = end.next_multiple_of(align);
        starts.push(start);
        end = start.saturating_add(size);
        most = most.max(align);
    }
    (end.next_multiple_of(most), starts)
}

/// Where the code being emitted belongs. Without a function, it has no lines.
#[derive(Default)]
pub(super) struct Scope {
    function: Option<usize>,
    /// The function, or a part of it with variables of its own, and how many such parts are
    /// around it.
    block: (usize, usize),
    /// What each instruction ends with.
    pub(super) end: String,
    /// The line and column of that.
    at: (usize, usize),
    /// How many blocks are around the statement.
    pub(super) depth: usize,
    /// The variables that debuggers were told about.
    declared: BTreeSet<usize>,
}

impl Body<'_, '_> {
    /// Starts a function that debuggers can stop in. Those of the library have no file, so
    /// that debuggers go past them.
    pub(super) fn open_scope(&mut self, function: &Function) -> String {
        let is_library = self.module.program.modules[function.module].starts_with("std.");
        let source = &self.module.sources[self.file];
        let line = source.location(function.name_span.start).line;
        let Some(debug) = self.module.debug.as_mut().filter(|_| !is_library) else {
            return String::new();
        };
        let id = debug.function(source, &function.name, line);
        self.scope.function = Some(id);
        self.scope.block = (id, 0);
        self.move_to(function.name_span);
        format!(" !dbg !{id}")
    }

    /// Says that what follows is from this place.
    pub(super) fn move_to(&mut self, span: Span) {
        if self.scope.function.is_some() {
            let at = self.module.sources[self.file].location(span.start);
            let column = Some(at.column).filter(|column| *column <= LAST_COLUMN);
            self.scope.at = (at.line, column.unwrap_or(0));
            self.note_scope();
        }
    }

    fn note_scope(&mut self) {
        let ((line, column), (block, _)) = (self.scope.at, self.scope.block);
        if let Some(debug) = &mut self.module.debug {
            let id = debug.node(format!(
                "!DILocation(line: {line}, column: {column}, scope: !{block})"
            ));
            self.scope.end = format!(", !dbg !{id}");
        }
    }

    pub(super) fn block_scope(&self) -> (usize, usize) {
        self.scope.block
    }

    /// Leaves the blocks that were opened since this one.
    pub(super) fn close_scope(&mut self, block: (usize, usize)) {
        if self.scope.block != block {
            self.scope.block = block;
            self.note_scope();
        }
    }

    /// Tells debuggers about a variable that has just got its first value. It is visible from
    /// here to the end of the block, so that another one with its name can come later.
    pub(super) fn declare_variable(&mut self, LocalId(index): LocalId) {
        let Some(function) = self.scope.function else {
            return;
        };
        let program = self.module.program;
        let info = &program.functions[self.function];
        let local = &info.locals[index];
        let is_param = index < info.param_count;
        if self.terminated
            || local.name.is_empty()
            || local.global.is_some()
            || !self.scope.declared.insert(index)
        {
            return;
        }
        // In high-level files it lasts as long as the function, wherever it gets its value.
        let lasts = program.keeps_variables[info.module] && self.scope.depth > 1;
        let around = self.scope.block;
        let (outer, count) = around;
        let (line, column) = self.scope.at;
        let source = &self.module.sources[self.file];
        let Some(debug) = &mut self.module.debug else {
            return;
        };
        let file = debug.file(source.name());
        let block = if lasts || is_param {
            (function, 0)
        } else if count == MOST_BLOCKS {
            around
        } else {
            let id = debug.reserve();
            debug.nodes[id] = format!(
                "distinct !DILexicalBlock(scope: !{outer}, file: !{file}, line: {line}, \
                 column: {column})"
            );
            (id, count + 1)
        };
        let number = if is_param {
            format!("arg: {}, ", index + 1)
        } else {
            String::new()
        };
        let ty = debug.ty(program, local.ty);
        let variable = debug.node(format!(
            "!DILocalVariable(name: \"{}\", {number}scope: !{}, file: !{file}, \
             line: {line}, type: !{ty})",
            escape(local.name.as_bytes()),
            block.0
        ));
        self.scope.block = block;
        self.note_scope();
        self.line(&format!(
            "call void @llvm.dbg.declare(metadata ptr %v{index}, metadata !{variable}, \
             metadata !DIExpression())"
        ));
        if lasts {
            self.close_scope(around);
        }
    }
}
