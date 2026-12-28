//! Lists, slices and views.

use super::*;

impl Body<'_, '_> {
    /// Reads the value of a key, or gives another one if there is none.
    pub(super) fn get(&mut self, map: &Expr, key: &Expr, otherwise: &Expr) -> String {
        let held = self.value(map);
        self.hold(&held, map.ty);
        let wanted = self.value(key);
        self.hold(&wanted, key.ty);
        let other = self.value(otherwise);
        self.waiting.pop();
        self.waiting.pop();
        let ty = operand_type(self.module.program, otherwise.ty);
        let position = self.find_key(&held, map.ty, key.ty, &wanted);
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
    pub(super) fn index(&mut self, index: &Index) -> String {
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
    pub(super) fn count_from_end(&mut self, index: &Index, value: &str, length: &str) -> String {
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
    pub(super) fn position(&mut self, list: &str, index: &Index, value: &str) -> String {
        let length = self.length(list);
        self.position_in(&length, index, value)
    }

    /// The same for anything with this length.
    pub(super) fn position_in(&mut self, length: &str, index: &Index, value: &str) -> String {
        // As unsigned numbers, negative ones are larger than any length.
        let is_outside = self.assign(&format!("icmp uge i64 {value}, {length}"));
        let is_plain = !index.from_end || !index_type(index).signed;
        if is_plain || self.signs.is_never_negative(&index.value) {
            self.panic_if(&is_outside, OUT_OF_RANGE, index.value.span);
            return value.to_string();
        }
        // Most indexes are not negative, and need no more than this one comparison.
        let before = self.block.clone();
        let (outside, inside) = (self.label("outside"), self.label("inside"));
        self.line(&format!(
            "br i1 {is_outside}, label %{outside}, label %{inside}"
        ));
        self.start_block(outside);
        // One that is not negative is too large here, and gets even larger.
        let from_end = self.assign(&format!("add i64 {value}, {length}"));
        let is_outside = self.assign(&format!("icmp uge i64 {from_end}, {length}"));
        self.panic_if(&is_outside, OUT_OF_RANGE, index.value.span);
        let after = self.block.clone();
        self.line(&format!("br label %{inside}"));
        self.start_block(inside);
        self.assign(&format!(
            "phi i64 [ {value}, %{before} ], [ {from_end}, %{after} ]"
        ))
    }

    /// The position between two elements, or at an end, that an evaluated index stands
    /// for. At the high level those outside the list stand for its ends.
    pub(super) fn boundary(&mut self, length: &str, index: &Index, value: &str) -> String {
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
    pub(super) fn parts_of_view(&mut self, view: &str) -> (String, String) {
        let first = self.assign(&format!("extractvalue %isimud.view {view}, 0"));
        let length = self.assign(&format!("extractvalue %isimud.view {view}, 1"));
        (first, length)
    }

    /// Where the elements of an array or a view are, how many, and their `IsimudElement`.
    pub(super) fn items(&mut self, value: &str, ty: Type) -> (String, String, String) {
        let program = self.module.program;
        let (first, length) = match ty {
            Type::View(_) => self.parts_of_view(value),
            _ => (value.to_string(), array_length(program, ty)),
        };
        let element = element_type(program, ty);
        let list = program.lists.iter().position(|known| *known == element);
        let list = list.expect("each array and view has a list like it");
        (first, length, format!("@isimud.list.{list}"))
    }

    /// Makes a view of so many elements, or of a part of another view.
    pub(super) fn view(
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
        let view = self.assign(&format!("insertvalue %isimud.view undef, ptr {first}, 0"));
        self.assign(&format!("insertvalue %isimud.view {view}, i64 {count}, 1"))
    }

    pub(super) fn slice(
        &mut self,
        list: &Expr,
        start: Option<&Index>,
        end: Option<&Index>,
    ) -> String {
        let value = self.value(list);
        self.hold(&value, list.ty);
        let start = start.map(|start| (start, self.index(start)));
        let end = end.map(|end| (end, self.index(end)));
        self.waiting.pop();
        let is_text = list.ty == Type::String;
        let length = if is_text {
            self.assign(&format!("call i64 @isimud_rt_string_count(ptr {value})"))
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
                "call ptr @isimud_rt_string_part(ptr {value}, i64 {first}, i64 {last})"
            ));
            self.release(&value, Reference::String);
            return part;
        }
        self.assign(&format!(
            "call ptr @isimud_rt_list_slice(ptr {value}, i64 {first}, i64 {last})"
        ))
    }

    /// Changes the list in a part of a variable. Returns the element that `Pop` gives.
    pub(super) fn change(
        &mut self,
        part: &Part,
        change: &ListChange,
        span: Span,
    ) -> Option<String> {
        let indexes = self.indexes(part);
        let ty = self.type_of(part);
        if let ListChange::RemoveKey(key) = change {
            let value = self.value(key);
            let slot = self.locate_at(part, &indexes, true);
            let map = self.assign(&format!("load ptr, ptr {slot}"));
            let position = self.find_key(&map, ty, key.ty, &value);
            self.needs_key(&position, key.span);
            self.release_all(&value, key.ty, None);
            let own = self.assign(&format!("call ptr @isimud_rt_map_own(ptr {map})"));
            self.line(&format!("store ptr {own}, ptr {slot}"));
            self.line(&format!(
                "call void @isimud_rt_map_remove(ptr {own}, i64 {position})"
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
                    "call void @isimud_rt_list_open(ptr {list}, i64 {position})"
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
                self.line(&format!("call void @isimud_rt_list_{name}(ptr {list})"));
                None
            }
            ListChange::Clear => {
                let slot = self.locate_at(part, &indexes, true);
                let list = self.assign(&format!("load ptr, ptr {slot}"));
                self.line(&format!("store ptr @isimud_rt_empty_list, ptr {slot}"));
                self.release(&list, Reference::List);
                None
            }
        }
    }

    /// Makes the list at an address one that nothing else shares.
    pub(super) fn own(&mut self, slot: &str) -> String {
        let list = self.assign(&format!("load ptr, ptr {slot}"));
        let own = self.assign(&format!("call ptr @isimud_rt_list_own(ptr {list})"));
        self.line(&format!("store ptr {own}, ptr {slot}"));
        own
    }

    /// Takes the element at a position out of the list at an address.
    pub(super) fn take(&mut self, slot: &str, ty: Type, position: &str) -> String {
        let list = self.own(slot);
        let place = self.element(&list, ty, position);
        let value = self.load(&place, ty);
        self.line(&format!(
            "call void @isimud_rt_list_close(ptr {list}, i64 {position})"
        ));
        value
    }

    /// Finds the only element of a list in another one. Both keep their references.
    pub(super) fn find(&mut self, list: &str, wanted: &str) -> String {
        self.assign(&format!(
            "call i64 @isimud_rt_list_find(ptr {list}, ptr {wanted})"
        ))
    }

    pub(super) fn length(&mut self, list: &str) -> String {
        let slot = self.assign(&format!(
            "getelementptr inbounds %isimud.list, ptr {list}, i32 0, i32 1"
        ));
        self.assign(&format!("load i64, ptr {slot}{HEADER_ACCESS}"))
    }

    /// The address of an element of a list, which are after its header.
    pub(super) fn element(&mut self, list: &str, ty: Type, position: &str) -> String {
        let first = self.assign(&format!("getelementptr %isimud.list, ptr {list}, i64 1"));
        let ty = llvm_type(ty);
        self.assign(&format!("getelementptr {ty}, ptr {first}, i64 {position}"))
    }

    /// Makes room for more elements in a list, whose reference it takes over.
    /// Returns a list that nothing else shares.
    pub(super) fn reserve(&mut self, list: &str, ty: Type, count: usize) -> String {
        let Type::List(ListId(id)) = ty else {
            unreachable!("only lists have elements");
        };
        self.assign(&format!(
            "call ptr @isimud_rt_list_reserve(ptr {list}, ptr @isimud.list.{id}, i64 {count})"
        ))
    }

    pub(super) fn set_length(&mut self, list: &str, length: &str) {
        let slot = self.assign(&format!(
            "getelementptr inbounds %isimud.list, ptr {list}, i32 0, i32 1"
        ));
        self.line(&format!("store i64 {length}, ptr {slot}{HEADER_ACCESS}"));
    }

    /// Adds a value to the end of the list in a part of a variable.
    pub(super) fn push(&mut self, part: &Part, value: &Expr) {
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

    pub(super) fn store(&mut self, part: &Part, value: &Expr) {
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
        if self.change_in_map(part, value) {
            return;
        }
        let new = self.value(value);
        self.hold(&new, value.ty);
        let indexes = self.indexes(part);
        let slot = self.locate_or_add(part, &indexes, true, true);
        self.waiting.pop();
        self.replace(&slot, &new, value.ty);
    }

    /// Compiles `counts[key] += 1`, which looks for the key only once. Returns false if `value` is
    /// something else, or could change the map before the number is there.
    fn change_in_map(&mut self, part: &Part, value: &Expr) -> bool {
        let ExprKind::Arith(op, old, by) = &value.kind else {
            return false;
        };
        let is_in_map = matches!(part.path.last(), Some(StepRef::Key(_)));
        let is_same = is_in_map && Part::of(old).is_some_and(|old| old.is_same(part));
        if !is_same || by.has_change() || by.has_call() {
            return false;
        }
        let slot = self.locate(part, true);
        let old = self.load(&slot, value.ty);
        let by = self.value(by);
        let new = self.arith(*op, value.ty, &old, &by, value.span);
        self.keep(&new, value.ty, &slot);
        true
    }

    pub(super) fn store_all(&mut self, stores: &[(LocalId, Vec<Step>, Expr)]) {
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
    pub(super) fn read(&mut self, part: &Part, ty: Type) -> String {
        let slot = self.locate(part, false);
        let value = self.load(&slot, ty);
        let has_owner = references(self.module.program, ty)
            .iter()
            .any(|(_, kind)| matches!(kind, Reference::Owner(_)));
        assert!(
            !has_owner,
            "the checker moves owners instead of copying them"
        );
        self.retain_all(&value, ty);
        value
    }

    /// Joins two strings or lists, whose references it takes over.
    pub(super) fn append(&mut self, left: &str, right: &str, ty: Type) -> String {
        let name = if ty == Type::String {
            "string_append"
        } else {
            "list_join"
        };
        self.assign(&format!(
            "call ptr @isimud_rt_{name}(ptr {left}, ptr {right})"
        ))
    }

    /// Makes an array with the same value for all elements.
    pub(super) fn repeat(&mut self, value: &Expr, ty: Type) -> String {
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
}
