//! Where values are kept: variables and what is inside them, and their references.

use super::*;

impl Body<'_, '_> {
    /// Notes that a value waits while others are evaluated.
    pub(super) fn hold(&mut self, value: &str, ty: Type) {
        self.waiting.push((value.to_string(), ty));
    }

    pub(super) fn release(&mut self, reference: &str, kind: Reference) {
        if let Reference::Owner(held) = kind {
            return self.free_owner(reference, held);
        }
        let kind = kind.name();
        self.line(&format!(
            "call void @isimud_rt_{kind}_release(ptr {reference})"
        ));
    }

    /// Releases every reference in a value, except those in the field `kept`.
    pub(super) fn release_all(&mut self, value: &str, ty: Type, kept: Option<usize>) {
        for (path, kind) in references(self.module.program, ty) {
            if kept.is_none() || path.first().copied() != kept {
                let reference = self.extract(value, ty, &path);
                self.release(&reference, kind);
            }
        }
    }

    /// Adds a new reference for each in a value.
    pub(super) fn retain_all(&mut self, value: &str, ty: Type) {
        for (path, kind) in references(self.module.program, ty) {
            if let Reference::Owner(_) = kind {
                // The checker moves them, so only functions that nothing calls get here: those of
                // the list like a view of owners.
                continue;
            }
            let reference = self.extract(value, ty, &path);
            let kind = kind.name();
            self.line(&format!(
                "call void @isimud_rt_{kind}_retain(ptr {reference})"
            ));
        }
    }

    /// Takes the part of a value that `path` leads to.
    pub(super) fn extract(&mut self, value: &str, ty: Type, path: &[usize]) -> String {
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
    pub(super) fn load(&mut self, slot: &str, ty: Type) -> String {
        if in_memory(self.module.program, ty) {
            let copy = self.room_for(ty);
            self.keep(slot, ty, &copy);
            return copy;
        }
        self.assign(&format!("load {}, ptr {slot}", llvm_type(ty)))
    }

    /// Writes a value to an address.
    pub(super) fn keep(&mut self, value: &str, ty: Type, slot: &str) {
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
    pub(super) fn clear(&mut self, slot: &str, ty: Type) {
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
    pub(super) fn room_for(&mut self, ty: Type) -> String {
        let slot = format!("%{}", self.label("room"));
        self.room += most_bytes(self.module.program, ty);
        let _ = writeln!(self.slots, "  {slot} = alloca {}", llvm_type(ty));
        slot
    }

    /// The address of a place, as an LLVM operand.
    pub(super) fn address(&mut self, place: &Place) -> String {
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
    pub(super) fn locate(&mut self, part: &Part, is_changed: bool) -> String {
        let indexes = self.indexes(part);
        self.locate_at(part, &indexes, is_changed)
    }

    /// Evaluates the indexes and keys of a part, from left to right. The keys wait until
    /// `locate_at` uses them.
    pub(super) fn indexes(&mut self, part: &Part) -> Vec<String> {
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
    pub(super) fn locate_at(
        &mut self,
        part: &Part,
        indexes: &[String],
        is_changed: bool,
    ) -> String {
        self.locate_or_add(part, indexes, is_changed, false)
    }

    /// Like `locate_at`. With `adds`, a key in the last step is added if it is missing.
    pub(super) fn locate_or_add(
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
            ty = seen(ty);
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
                        // The position was checked, so it has elements.
                        list = self.assign(&format!("call ptr @isimud.own(ptr {list})"));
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
                        let position = self.find_key(&map, ty, key.ty, value);
                        self.needs_key(&position, key.span);
                        self.release_all(value, key.ty, None);
                        if is_changed {
                            map = self.assign(&format!("call ptr @isimud_rt_map_own(ptr {map})"));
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
    pub(super) fn memory(
        &mut self,
        action: Memory,
        ty: Type,
        args: &[Expr],
        span: Span,
    ) -> Option<String> {
        if matches!(
            action,
            Memory::Own
                | Memory::New
                | Memory::TakeOut
                | Memory::Release
                | Memory::Adopt
                | Memory::FreeOwner
                | Memory::ResizeOwner
        ) {
            return self.owner_memory(action, ty, args, span);
        }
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
                    "call void @isimud_rt_memory_free(ptr {})",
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
                    "call void @isimud_rt_memory_copy(ptr {to}, ptr {from}, i64 {bytes})"
                ));
                return None;
            }
            _ => {}
        }
        let given = match action {
            Memory::Resize => format!(
                "@isimud_rt_memory_resize(ptr {}, i64 {}, i64 {size})",
                values[0], values[1]
            ),
            _ => format!("@isimud_rt_memory_alloc(i64 {}, i64 {size})", values[0]),
        };
        let pointer = self.assign(&format!("call ptr {given}"));
        if action != Memory::TryAlloc {
            let is_null = self.assign(&format!("icmp eq ptr {pointer}, null"));
            self.panic_if(&is_null, "out of memory", span);
        }
        Some(pointer)
    }

    /// Loads a pointer that is about to be used, which panics if it is null.
    pub(super) fn follow(&mut self, slot: &str, span: Span) -> String {
        let pointer = self.assign(&format!("load ptr, ptr {slot}"));
        self.needs_target(&pointer, span);
        pointer
    }

    /// Panics if there is no object, which only some types allow.
    pub(super) fn needs_object(&mut self, object: &str, ty: Type, span: Span) {
        if matches!(ty, Type::Optional(_)) {
            let is_null = self.assign(&format!("icmp eq ptr {object}, null"));
            self.panic_if(&is_null, "the object is `null`", span);
        }
    }

    pub(super) fn needs_target(&mut self, pointer: &str, span: Span) {
        let is_null = self.assign(&format!("icmp eq ptr {pointer}, null"));
        self.panic_if(&is_null, "the pointer is `null`", span);
    }

    /// The address so many values of a type after another one.
    pub(super) fn moved(&mut self, start: &str, ty: Type, places: &str) -> String {
        let ty = llvm_type(ty);
        self.assign(&format!("getelementptr {ty}, ptr {start}, i64 {places}"))
    }

    /// The type that a step from this type leads to.
    pub(super) fn step_type(&self, ty: Type, step: &StepRef) -> Type {
        match (step, ty) {
            (StepRef::Field(index), Type::Struct(StructId(id))) => {
                self.module.program.structs[id].fields[*index]
            }
            (StepRef::Field(_), _) => unreachable!("only structs have fields"),
            (StepRef::Index(_) | StepRef::Deref(_), _) => element_type(self.module.program, ty),
            (StepRef::Key(_), _) => self.module.program.maps[map_id(ty).0].1,
        }
    }

    pub(super) fn type_of(&self, part: &Part) -> Type {
        let local = self.module.program.functions[self.function].locals[part.local.0].ty;
        part.path
            .iter()
            .fold(local, |ty, step| self.step_type(ty, step))
    }

    /// Puts a key in memory for the runtime.
    pub(super) fn key_slot(&mut self, ty: Type, key: &str) -> String {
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
    pub(super) fn find_key(&mut self, map: &str, ty: Type, key_type: Type, key: &str) -> String {
        let slot = self.key_slot(key_type, key);
        self.assign(&format!(
            "call i64 @isimud_rt_map_find(ptr {map}, ptr @isimud.map.{}, ptr {slot})",
            map_id(ty).0
        ))
    }

    pub(super) fn needs_key(&mut self, position: &str, span: Span) {
        let is_absent = self.assign(&format!("icmp slt i64 {position}, 0"));
        self.panic_if(&is_absent, "the map does not have this key", span);
    }

    /// The address of the value of the entry at a position.
    pub(super) fn map_value(&mut self, map: &str, ty: Type, position: &str) -> String {
        let entry = entry_type(self.module.program, map_id(ty));
        let first = self.assign(&format!("getelementptr %isimud.list, ptr {map}, i64 1"));
        self.assign(&format!(
            "getelementptr {entry}, ptr {first}, i64 {position}, i32 1"
        ))
    }

    /// Makes sure that the map at an address has a key, which it takes over. Returns the
    /// address of its value.
    pub(super) fn add_key(&mut self, slot: &str, map: &str, ty: Type, key: &str) -> String {
        let map = self.add_to_map(map, ty, key);
        self.line(&format!("store ptr {map}, ptr {slot}"));
        self.added_value(&map, ty)
    }

    pub(super) fn add_to_map(&mut self, map: &str, ty: Type, key: &str) -> String {
        let id = map_id(ty);
        let key = self.key_slot(self.module.program.maps[id.0].0, key);
        self.assign(&format!(
            "call ptr @isimud_rt_map_add(ptr {map}, ptr @isimud.map.{}, ptr {key})",
            id.0
        ))
    }

    /// The address of the value of the key added last.
    pub(super) fn added_value(&mut self, map: &str, ty: Type) -> String {
        let position = self.assign("load i64, ptr @isimud_rt_map_position");
        self.map_value(map, ty, &position)
    }

    /// Stores a value at an address and releases the one that was there.
    pub(super) fn replace(&mut self, slot: &str, value: &str, ty: Type) {
        let has_references = !references(self.module.program, ty).is_empty();
        let held = has_references.then(|| self.load(slot, ty));
        self.keep(value, ty, slot);
        if let Some(held) = held {
            self.release_all(&held, ty, None);
        }
    }
}
