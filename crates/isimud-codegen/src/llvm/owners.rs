//! What owners free, and the functions of `std.memory` that make and take them. An owner is a
//! pointer or view that nothing else frees, so it needs no count.

use super::*;

/// Something that frees what an owner has, or only what the values it leads to have.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Freeing {
    Owner(Held),
    Values(ViewId),
}

impl Freeing {
    fn name(self) -> String {
        match self {
            Freeing::Owner(Held::One(id)) => format!("@isimud.free.one.{}", id.0),
            Freeing::Owner(Held::Many(id)) => format!("@isimud.free.many.{}", id.0),
            Freeing::Values(id) => format!("@isimud.free.values.{}", id.0),
        }
    }
}

fn target(program: &Program, held: Held) -> Type {
    element_type(program, held.like())
}

impl Module<'_> {
    /// The name of a function, which is made once something needs it.
    fn freeing(&mut self, wanted: Freeing) -> String {
        if !self.freeings.contains(&wanted) {
            self.freeings.push(wanted);
        }
        wanted.name()
    }
}

impl Body<'_, '_> {
    pub(super) fn free_owner(&mut self, owner: &str, held: Held) {
        let has_more =
            !references(self.module.program, target(self.module.program, held)).is_empty();
        let first = match held {
            Held::One(_) => owner.to_string(),
            Held::Many(_) => self.assign(&format!("extractvalue %isimud.view {owner}, 0")),
        };
        if !has_more {
            self.line(&format!("call void @isimud_rt_memory_free(ptr {first})"));
            return;
        }
        let name = self.module.freeing(Freeing::Owner(held));
        let count = match held {
            Held::One(_) => String::new(),
            Held::Many(_) => {
                let count = self.assign(&format!("extractvalue %isimud.view {owner}, 1"));
                format!(", i64 {count}")
            }
        };
        self.line(&format!("call void {name}(ptr {first}{count})"));
    }

    fn many(&mut self, first: &str, count: &str) -> String {
        let half = self.assign(&format!(
            "insertvalue %isimud.view zeroinitializer, ptr {first}, 0"
        ));
        self.assign(&format!("insertvalue %isimud.view {half}, i64 {count}, 1"))
    }

    fn not_negative(&mut self, count: &str, span: Span) {
        let is_negative = self.assign(&format!("icmp slt i64 {count}, 0"));
        self.panic_if(&is_negative, "the number of values is negative", span);
    }

    fn room_in_memory(&mut self, count: &str, ty: Type, span: Span) -> String {
        let size = size_of(ty);
        let first = self.assign(&format!(
            "call ptr @isimud_rt_memory_alloc(i64 {count}, i64 {size})"
        ));
        let is_null = self.assign(&format!("icmp eq ptr {first}, null"));
        self.panic_if(&is_null, "out of memory", span);
        first
    }

    /// Calls one of the functions that work with owners of values of a type.
    pub(super) fn owner_memory(
        &mut self,
        action: Memory,
        ty: Type,
        args: &[Expr],
        span: Span,
    ) -> Option<String> {
        let waiting = self.waiting.len();
        let mut values = Vec::new();
        for arg in args {
            let value = self.value(arg);
            self.hold(&value, arg.ty);
            values.push(value);
        }
        self.waiting.truncate(waiting);
        match action {
            Memory::Own => {
                self.not_negative(&values[0], span);
                let first = self.room_in_memory(&values[0], ty, span);
                Some(self.many(&first, &values[0]))
            }
            Memory::New => {
                let first = self.room_in_memory("1", ty, span);
                self.keep(&values[0], ty, &first);
                Some(first)
            }
            Memory::TakeOut => {
                let owner = self.load(&values[0], ty);
                self.clear(&values[0], ty);
                Some(owner)
            }
            Memory::Release => match args[0].ty {
                Type::Owner(Held::Many(_)) => {
                    Some(self.assign(&format!("extractvalue %isimud.view {}, 0", values[0])))
                }
                _ => Some(values[0].clone()),
            },
            Memory::Adopt => {
                self.not_negative(&values[1], span);
                // Nothing is behind `null`.
                let is_null = self.assign(&format!("icmp eq ptr {}, null", values[0]));
                let count = self.assign(&format!("select i1 {is_null}, i64 0, i64 {}", values[1]));
                Some(self.many(&values[0], &count))
            }
            Memory::FreeOwner => {
                self.release_all(&values[0], args[0].ty, None);
                None
            }
            Memory::ResizeOwner => {
                let count = &values[1];
                self.not_negative(count, span);
                let (first, before) = self.parts_of_view(&values[0]);
                if let Type::Owner(Held::Many(id)) = args[0].ty {
                    if !references(self.module.program, ty).is_empty() {
                        // Those that have no place anymore.
                        let left = self.assign(&format!("sub i64 {before}, {count}"));
                        let rest = self.moved(&first, ty, count);
                        let name = self.module.freeing(Freeing::Values(id));
                        self.line(&format!("call void {name}(ptr {rest}, i64 {left})"));
                    }
                }
                let size = size_of(ty);
                let new = self.assign(&format!(
                    "call ptr @isimud_rt_memory_resize(ptr {first}, i64 {count}, i64 {size})"
                ));
                let is_null = self.assign(&format!("icmp eq ptr {new}, null"));
                self.panic_if(&is_null, "out of memory", span);
                Some(self.many(&new, count))
            }
            _ => unreachable!("the others work with pointers"),
        }
    }

    /// Releases what the value at an address has, but for a part of it.
    fn release_at(&mut self, slot: &str, ty: Type, kept: Option<&[usize]>) {
        for (path, kind) in references(self.module.program, ty) {
            if kept != Some(path.as_slice()) {
                let held = self.part_at(slot, ty, &path, kind);
                self.release(&held, kind);
            }
        }
    }

    fn part_at(&mut self, slot: &str, ty: Type, path: &[usize], kind: Reference) -> String {
        let mut place = slot.to_string();
        if !path.is_empty() {
            let whole = llvm_type(ty);
            let mut instruction = format!("getelementptr inbounds {whole}, ptr {slot}, i32 0");
            for index in path {
                let _ = write!(instruction, ", i32 {index}");
            }
            place = self.assign(&instruction);
        }
        self.assign(&format!("load {}, ptr {place}", kind.llvm_type()))
    }
}

/// Emits the functions that free what owners have. Each can need others.
pub(super) fn define_freeings(module: &mut Module) -> String {
    let mut code = String::new();
    let mut done = 0;
    while let Some(&wanted) = module.freeings.get(done) {
        done += 1;
        let name = wanted.name();
        let mut body = Body::new(module);
        let params = match wanted {
            Freeing::Owner(Held::One(id)) => {
                free_one(&mut body, id);
                "ptr %first"
            }
            Freeing::Owner(Held::Many(id)) => {
                let values = body.module.freeing(Freeing::Values(id));
                body.line(&format!("call void {values}(ptr %first, i64 %count)"));
                body.line("call void @isimud_rt_memory_free(ptr %first)");
                body.line("ret void");
                "ptr %first, i64 %count"
            }
            Freeing::Values(id) => {
                free_values(&mut body, id);
                "ptr %first, i64 %count"
            }
        };
        let _ = write!(
            code,
            "\ndefine internal void {name}({params}){} {{\nentry:\n{}{}}}\n",
            body.module.attributes, body.slots, body.code
        );
    }
    code
}

/// Frees a value and what it has. The last owner in it of the same type is freed next, instead of
/// by a call, as a list of nodes can be longer than the stack is deep.
fn free_one(body: &mut Body, id: PointerId) {
    let ty = body.module.program.pointers[id.0];
    let same = Type::Owner(Held::One(id));
    let mut all = references(body.module.program, ty).into_iter().rev();
    let next =
        all.find(|(_, kind)| matches!(kind, Reference::Owner(held) if Type::Owner(*held) == same));
    body.check_depth("freeing a value");
    let before = body.block.clone();
    body.line("br label %again");
    body.start_block("again".to_string());
    let after = if next.is_some() {
        ", [ %next, %some ]"
    } else {
        ""
    };
    body.line(&format!("%now = phi ptr [ %first, %{before} ]{after}"));
    let is_null = body.assign("icmp eq ptr %now, null");
    body.line(&format!("br i1 {is_null}, label %none, label %some"));
    body.start_block("some".to_string());
    let path = next.as_ref().map(|(path, _)| path.as_slice());
    body.release_at("%now", ty, path);
    match next {
        Some((path, kind)) => {
            let held = body.part_at("%now", ty, &path, kind);
            body.line(&format!("%next = getelementptr i8, ptr {held}, i64 0"));
            body.line("call void @isimud_rt_memory_free(ptr %now)");
            body.line("br label %again");
        }
        None => {
            body.line("call void @isimud_rt_memory_free(ptr %now)");
            body.line("br label %none");
        }
    }
    body.start_block("none".to_string());
    body.line("ret void");
}

/// Releases what so many values have, and nothing if the count is negative.
fn free_values(body: &mut Body, id: ViewId) {
    let ty = body.module.program.views[id.0];
    body.check_depth("freeing a value");
    let before = body.block.clone();
    body.line("br label %again");
    body.start_block("again".to_string());
    body.line(&format!(
        "%at = phi i64 [ 0, %{before} ], [ %following, %some ]"
    ));
    let is_inside = body.assign("icmp slt i64 %at, %count");
    body.line(&format!("br i1 {is_inside}, label %some, label %none"));
    body.start_block("some".to_string());
    let slot = body.moved("%first", ty, "%at");
    body.release_at(&slot, ty, None);
    body.line("%following = add i64 %at, 1");
    body.line("br label %again");
    body.start_block("none".to_string());
    body.line("ret void");
}
