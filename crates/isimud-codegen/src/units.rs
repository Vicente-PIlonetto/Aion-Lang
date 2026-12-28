//! Divides the LLVM IR of a large program into units, which are compiled at the same time and kept
//! until they change. Each has the functions of some files, and copies of what they need: constants,
//! what is known about types, and declarations of the functions in other units.

use std::collections::HashMap;
use std::fmt::Write;
use std::thread;

/// Something at the outermost level of the IR, by its name.
struct Item<'a> {
    text: &'a str,
    /// The unit it is in, unless each that needs it has a copy.
    owner: Option<usize>,
}

/// Divides IR as `generate` writes it. `files` tells for each name, with its `@`, in which file it
/// is. Units have at least `size` bytes of functions, but for the last. The first has the start.
pub fn split(ir: &str, files: &HashMap<String, usize>, size: usize) -> Vec<String> {
    let mut items: HashMap<&str, Item> = HashMap::new();
    let mut order = Vec::new();
    let mut last = Vec::new();
    let mut rest = ir;
    while !rest.is_empty() {
        let line = &rest[..rest.find('\n').map_or(rest.len(), |at| at + 1)];
        let whole = if line.starts_with("define ") {
            let end = rest.find("\n}\n").map_or(rest.len(), |at| at + 3);
            &rest[..end]
        } else {
            line
        };
        rest = &rest[whole.len()..];
        let name = if line.starts_with("declare ") || line.starts_with("define ") {
            line.find('@').map(|at| name_at(line, at))
        } else if line.starts_with(['@', '%']) {
            Some(name_at(line, 0))
        } else if line.starts_with("!llvm.") {
            last.push(line);
            None
        } else if line.starts_with('!') {
            line.split(' ').next()
        } else {
            None
        };
        if let Some(name) = name {
            let owner = None;
            items.insert(name, Item { text: whole, owner });
            order.push(name);
        }
    }

    let units = group(&items, files, size);
    if units.iter().all(|unit| *unit == 0) {
        return vec![ir.to_string()];
    }
    for (name, item) in &mut items {
        item.owner = match files.get(*name) {
            Some(file) => Some(units[*file]),
            // The start of the program, or of a library.
            None if is_start(name, item.text) => Some(0),
            None => None,
        };
    }
    let count = units.iter().max().map_or(1, |last| last + 1);
    let mut roots = vec![Vec::new(); count];
    for name in order {
        if let Some(owner) = items[name].owner {
            roots[owner].push(name);
        }
    }
    let mut units = vec![String::new(); count];
    let threads = thread::available_parallelism().map_or(1, usize::from);
    let share = count.div_ceil(threads);
    thread::scope(|scope| {
        let (items, roots, last) = (&items, &roots, &last);
        for (part, units) in units.chunks_mut(share).enumerate() {
            scope.spawn(move || {
                for (index, unit) in units.iter_mut().enumerate() {
                    let number = part * share + index;
                    *unit = Unit::new(items, number).write(&roots[number], last);
                }
            });
        }
    });
    units
}

/// The unit of each file.
fn group(items: &HashMap<&str, Item>, files: &HashMap<String, usize>, size: usize) -> Vec<usize> {
    let mut sizes = vec![0; files.values().max().map_or(0, |last| last + 1)];
    for (name, file) in files {
        sizes[*file] += items.get(name.as_str()).map_or(0, |item| item.text.len());
    }
    let (mut unit, mut filled) = (0, 0);
    let mut units = Vec::new();
    for bytes in sizes {
        if filled >= size {
            unit += 1;
            filled = 0;
        }
        units.push(unit);
        filled += bytes;
    }
    units
}

fn is_start(name: &str, text: &str) -> bool {
    name == "@llvm.global_ctors" || (text.starts_with("define ") && !is_internal(text))
}

fn is_internal(text: &str) -> bool {
    text.starts_with("define internal ")
}

/// The name that starts at this byte, with its sign and quotes.
fn name_at(text: &str, start: usize) -> &str {
    let bytes = text.as_bytes();
    let mut end = start + 1;
    if bytes.get(end) == Some(&b'"') {
        let length = text[end + 1..].find('"').map_or(0, |at| at + 1);
        return &text[start..=end + length];
    }
    while bytes
        .get(end)
        .is_some_and(|byte| byte.is_ascii_alphanumeric() || b"._$-".contains(byte))
    {
        end += 1;
    }
    &text[start..end]
}

/// One unit while it is written.
struct Unit<'a> {
    items: &'a HashMap<&'a str, Item<'a>>,
    number: usize,
    /// What each name is called here. Numbers start again in each unit, so that a change somewhere
    /// else does not change them.
    names: HashMap<&'a str, String>,
    counts: HashMap<&'static str, usize>,
    /// What still has to be written.
    waiting: Vec<&'a str>,
    /// LLVM has to know a type before most uses of it.
    types: String,
    text: String,
    /// The list of all variables outside functions, for debuggers.
    globals: Option<&'a str>,
}

impl<'a> Unit<'a> {
    fn new(items: &'a HashMap<&'a str, Item<'a>>, number: usize) -> Self {
        Self {
            items,
            number,
            names: HashMap::new(),
            counts: HashMap::new(),
            waiting: Vec::new(),
            types: String::new(),
            text: String::new(),
            globals: None,
        }
    }

    fn write(mut self, roots: &[&'a str], last: &[&'a str]) -> String {
        for root in roots {
            self.name(root);
        }
        self.write_waiting();
        for line in last {
            self.copy(line);
            self.write_waiting();
        }
        if let Some(globals) = self.globals {
            // Only those of this unit.
            let line = self.items[globals].text;
            let list = &line[line.find('{').map_or(0, |at| at + 1)..];
            let list = list.trim_end().trim_end_matches('}').split(", ");
            let own: Vec<_> = list
                .filter_map(|name| self.names.get(name).cloned())
                .collect();
            let _ = writeln!(
                self.text,
                "{} = !{{{}}}",
                self.names[globals],
                own.join(", ")
            );
        }
        self.types + &self.text
    }

    fn write_waiting(&mut self) {
        let mut at = 0;
        while at < self.waiting.len() {
            let name = self.waiting[at];
            at += 1;
            self.item(name);
        }
        self.waiting.clear();
    }

    /// What a name is called in this unit, which then needs what it stands for.
    fn name(&mut self, name: &'a str) -> &str {
        if !self.names.contains_key(name) {
            let kinds = [
                "@.str.",
                "@.table.",
                "@.bytes.",
                "@isimud.task.",
                "%struct.",
            ];
            let numbered = kinds.into_iter().chain(["%array.", "!"]);
            let kind = numbered.into_iter().find(|kind| {
                let number = name.strip_prefix(kind);
                number.is_some_and(|number| number.bytes().all(|byte| byte.is_ascii_digit()))
            });
            let new = match kind.filter(|_| self.items.contains_key(name)) {
                Some(kind) => {
                    let count = self.counts.entry(kind).or_default();
                    *count += 1;
                    format!("{kind}{}", *count - 1)
                }
                None => name.to_string(),
            };
            self.names.insert(name, new);
            if let Some(item) = self.items.get(name) {
                if name.starts_with('%') {
                    // After the types that it has inside.
                    let before = std::mem::take(&mut self.text);
                    self.copy(item.text);
                    let ty = std::mem::replace(&mut self.text, before);
                    self.types.push_str(&ty);
                } else {
                    self.waiting.push(name);
                }
            }
        }
        &self.names[name]
    }

    fn item(&mut self, name: &'a str) {
        if self.globals == Some(name) {
            return;
        }
        let Item { text, owner } = self.items[name];
        if owner.is_some_and(|owner| owner != self.number) {
            return self.declare(text);
        }
        if owner.is_some() && is_internal(text) {
            // Other units can call it, but nothing outside the program.
            self.text.push_str("define hidden ");
            return self.copy(&text["define internal ".len()..]);
        }
        let is_type = name.starts_with("@isimud.list.") || name.starts_with("@isimud.map.");
        let linkage = match owner {
            Some(_) => Some((" = internal ", " = hidden ")),
            // The address says which type it is, so the linker keeps only one of the copies.
            None if is_type => Some((" = private ", " = linkonce_odr hidden ")),
            None => None,
        };
        if let Some((old, new)) = linkage.filter(|(old, _)| text[name.len()..].starts_with(old)) {
            self.copy(&text[..name.len()]);
            self.text.push_str(new);
            let rest = &text[name.len() + old.len()..];
            // macOS does the same without a group.
            if owner.is_some() || cfg!(target_os = "macos") {
                return self.copy(rest);
            }
            let group = &name[1..];
            let _ = writeln!(self.types, "${group} = comdat any");
            self.copy(rest.trim_end());
            self.text.push_str(", comdat\n");
            return;
        }
        self.copy(text);
    }

    /// Declares what another unit has.
    fn declare(&mut self, text: &'a str) {
        let line = text.lines().next().unwrap_or(text);
        let Some(define) = line.strip_prefix("define ") else {
            // A variable: its name, linkage, kind, type and value.
            let name = name_at(line, 0);
            let mut parts = line[name.len()..].trim_start_matches(" = ").splitn(3, ' ');
            let (_, kind) = (parts.next(), parts.next().unwrap_or("global"));
            let ty = first_type(parts.next().unwrap_or_default());
            self.text.push_str(name);
            let _ = write!(self.text, " = external hidden {kind} ");
            self.copy(ty);
            self.text.push('\n');
            return;
        };
        self.text.push_str(if is_internal(text) {
            "declare hidden "
        } else {
            "declare "
        });
        let define = define.trim_start_matches("internal ");
        let define = define.trim_start_matches("dllexport ");
        let name = define.find('@').unwrap_or(0);
        let start = name + name_at(define, name).len();
        self.copy(&define[..=start]);
        // The parameters without their names. No type has parentheses.
        let end = define[start..]
            .find(')')
            .map_or(define.len(), |at| start + at);
        for (index, param) in split_params(&define[start + 1..end])
            .into_iter()
            .enumerate()
        {
            if index > 0 {
                self.text.push_str(", ");
            }
            self.copy(param.rsplit_once(' ').map_or(param, |(ty, _)| ty));
        }
        self.text.push_str(")\n");
    }

    /// Copies text with the names of this unit.
    fn copy(&mut self, text: &'a str) {
        let bytes = text.as_bytes();
        let (mut copied, mut at) = (0, 0);
        while at < bytes.len() {
            let is_name = match bytes[at] {
                b'"' => {
                    // Quotes in a string are written as numbers.
                    at += text[at + 1..].find('"').map_or(0, |length| length + 1);
                    false
                }
                b'@' => true,
                b'!' => bytes.get(at + 1).is_some_and(u8::is_ascii_digit),
                b'%' => {
                    let rest = &bytes[at + 1..];
                    [&b"struct."[..], b"array.", b"isimud."]
                        .iter()
                        .any(|kind| rest.starts_with(kind))
                }
                b'g' if text[at..].starts_with("globals: !") => {
                    self.globals = Some(name_at(text, at + "globals: ".len()));
                    false
                }
                _ => false,
            };
            if is_name {
                let name = name_at(text, at);
                self.text.push_str(&text[copied..at]);
                let new = self.name(name).to_string();
                self.text.push_str(&new);
                at += name.len();
                copied = at;
            } else {
                at += 1;
            }
        }
        self.text.push_str(&text[copied..]);
    }
}

/// The type at the start of a text.
fn first_type(text: &str) -> &str {
    let mut depth = 0;
    for (at, byte) in text.bytes().enumerate() {
        match byte {
            b'{' | b'[' | b'<' => depth += 1,
            b'}' | b']' | b'>' => depth -= 1,
            b' ' if depth == 0 => return &text[..at],
            _ => {}
        }
    }
    text
}

fn split_params(text: &str) -> Vec<&str> {
    let (mut depth, mut start) = (0, 0);
    let mut found = Vec::new();
    for (at, byte) in text.bytes().enumerate() {
        match byte {
            b'{' | b'[' | b'<' => depth += 1,
            b'}' | b']' | b'>' => depth -= 1,
            b',' if depth == 0 => {
                found.push(text[start..at].trim());
                start = at + 1;
            }
            _ => {}
        }
    }
    let last = text[start..].trim();
    found.extend((!last.is_empty()).then_some(last));
    found
}
