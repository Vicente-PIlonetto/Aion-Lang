//! The types of C, from how clang writes them.

use std::collections::{HashMap, HashSet};

use isimud_diagnostics::json::Json;

use super::macros::Value;

const UNKNOWN: &str = "types that Isimud does not have";

#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Void,
    /// `char`, whose sign depends on the processor.
    Char,
    /// A number or `bool`, by its name in Isimud.
    Number(&'static str),
    /// A struct or union.
    Record(String),
    Pointer(Box<Type>),
    Array(Box<Type>, u64),
    /// Its result, its parameters and whether it takes any others.
    Function(Box<Type>, Vec<Type>, bool),
}

#[derive(Debug, Clone, Default)]
pub struct Record {
    pub name: String,
    /// The names and types, if the header has them.
    pub fields: Option<Vec<(String, Json)>>,
    /// Why the fields cannot be written.
    problem: Option<&'static str>,
}

pub struct Types {
    /// By `struct name`, or by the number clang gives to one without a name.
    records: HashMap<String, Record>,
    enums: HashMap<String, &'static str>,
    /// What each `typedef` stands for.
    others: HashMap<String, Type>,
    long: &'static str,
    unsigned_long: &'static str,
    has_wide_pointers: bool,
    is_char_signed: bool,
}

/// By which name to find the type that a declaration makes.
fn key(node: &Json) -> String {
    match node.get("name").text() {
        Some(name) => {
            let tag = node.get("tagUsed").text().unwrap_or("enum");
            format!("{tag} {name}")
        }
        None => node.get("id").text().unwrap_or_default().to_string(),
    }
}

fn is_kind(node: &Json, kind: &str) -> bool {
    node.get("kind").text() == Some(kind)
}

impl Types {
    pub fn new(predefined: &HashMap<String, String>) -> Self {
        let size = |name: &str| predefined.get(name).map(String::as_str);
        let is_long = size("__SIZEOF_LONG__") == Some("8");
        Self {
            records: HashMap::new(),
            enums: HashMap::new(),
            others: HashMap::new(),
            long: if is_long { "i64" } else { "i32" },
            unsigned_long: if is_long { "u64" } else { "u32" },
            has_wide_pointers: size("__SIZEOF_POINTER__") == Some("8"),
            is_char_signed: size("__CHAR_UNSIGNED__").is_none(),
        }
    }

    pub fn long(&self) -> &'static str {
        self.long
    }

    /// A `char` that is passed as a number.
    pub fn character(&self) -> &'static str {
        if self.is_char_signed { "i8" } else { "u8" }
    }

    pub fn record(&self, key: &str) -> Record {
        self.records.get(key).cloned().unwrap_or_default()
    }

    /// The struct or union that a declaration makes, by its name here.
    pub fn defined(node: &Json) -> Option<String> {
        is_kind(node, "RecordDecl").then(|| key(node))
    }

    pub fn has_name(&self, key: &str) -> bool {
        self.records
            .get(key)
            .is_some_and(|record| !record.name.is_empty())
    }

    pub fn declare(&mut self, node: &Json) {
        match node.get("kind").text() {
            Some("RecordDecl") => self.declare_record(node),
            Some("EnumDecl") => {
                let values = Self::values(node);
                let fits =
                    |low: i128, high: i128| values.iter().all(|(_, v)| (low..=high).contains(v));
                let fixed = node.get("fixedUnderlyingType");
                let kind = match self.parse(fixed) {
                    Ok(Type::Number(name)) => name,
                    _ if fits(i32::MIN.into(), i32::MAX.into()) => "i32",
                    _ if fits(0, u32::MAX.into()) => "u32",
                    _ if fits(i64::MIN.into(), i64::MAX.into()) => "i64",
                    _ => "u64",
                };
                self.enums.insert(key(node), kind);
            }
            Some("TypedefDecl") => self.declare_other(node),
            _ => {}
        }
    }

    fn declare_record(&mut self, node: &Json) {
        let inner = node.get("inner").list();
        // Those inside it can be used outside too.
        for node in inner {
            self.declare(node);
        }
        let record = self.records.entry(key(node)).or_default();
        if record.name.is_empty() {
            record.name = node.get("name").text().unwrap_or_default().to_string();
        }
        if *node.get("completeDefinition") == Json::Null {
            return;
        }
        let mut fields = Vec::new();
        let mut problem = None;
        if node.get("tagUsed").text() != Some("struct") {
            problem = Some("a union");
        }
        for part in inner {
            let kind = part.get("kind").text().unwrap_or_default();
            let changes =
                |kind: &str| matches!(kind, "PackedAttr" | "AlignedAttr" | "MaxFieldAlignmentAttr");
            let has_change = part
                .get("inner")
                .list()
                .iter()
                .any(|inner| changes(inner.get("kind").text().unwrap_or_default()));
            if changes(kind) || kind == "FieldDecl" && has_change {
                problem = problem.or(Some("an alignment of its own"));
            }
            if kind != "FieldDecl" {
                continue;
            }
            if *part.get("isBitfield") != Json::Null {
                problem = problem.or(Some("fields of some bits"));
            }
            match part.get("name").text() {
                Some(name) => fields.push((name.to_string(), part.get("type").clone())),
                None => problem = problem.or(Some("a part without a name")),
            }
        }
        if fields.is_empty() {
            problem = problem.or(Some("having none"));
        }
        record.fields = Some(fields);
        record.problem = problem;
    }

    fn declare_other(&mut self, node: &Json) {
        let Some(name) = node.get("name").text() else {
            return;
        };
        let parts = node.get("inner").list();
        let is_aligned = parts.iter().any(|part| is_kind(part, "AlignedAttr"));
        // What it names, if that is a type and not a pointer to one.
        let mut inner = node.get("inner").list().first();
        while let Some(found) = inner.filter(|inner| is_kind(inner, "ElaboratedType")) {
            inner = found.get("inner").list().first();
        }
        let made = inner.filter(|i| is_kind(i, "RecordType") || is_kind(i, "EnumType"));
        if let Some(made) = made {
            let declared = made.get("decl");
            // The declaration has no `struct` or `union` here, so its number finds it.
            let id = declared.get("id").text().unwrap_or_default();
            let tag = declared.get("name").text().filter(|name| !name.is_empty());
            let named = |tag: &str| {
                ["struct", "union"]
                    .map(|kind| format!("{kind} {tag}"))
                    .into_iter()
                    .find(|key| self.records.contains_key(key))
            };
            let found = if self.records.contains_key(id) {
                Some(id.to_string())
            } else {
                tag.filter(|_| is_kind(made, "RecordType")).and_then(named)
            };
            if let Some(key) = found {
                // Programs of C use this name, and not `struct _name`.
                let record = self.records.entry(key.clone()).or_default();
                if record.name.is_empty() || record.name.starts_with('_') {
                    record.name = name.to_string();
                }
                if is_aligned {
                    record.problem = Some("an alignment of its own");
                }
                self.others.insert(name.to_string(), Type::Record(key));
                return;
            }
            let of_enum = tag.map_or_else(|| id.to_string(), |tag| format!("enum {tag}"));
            if let Some(kind) = self.enums.get(&of_enum) {
                self.others.insert(name.to_string(), Type::Number(kind));
                return;
            }
        }
        if is_aligned {
            return;
        }
        if let Ok(kind) = self.parse(node.get("type")) {
            self.others.insert(name.to_string(), kind);
        }
    }

    /// The fields of a struct that is in memory as in C.
    pub fn layout(&self, key: &str) -> Result<Vec<(String, Type)>, String> {
        self.layout_within(key, &mut HashSet::new())
    }

    fn layout_within(
        &self,
        key: &str,
        within: &mut HashSet<String>,
    ) -> Result<Vec<(String, Type)>, String> {
        let record = self.record(key);
        let Some(fields) = record.fields else {
            return Err("being unknown".to_string());
        };
        if let Some(problem) = record.problem {
            return Err(problem.to_string());
        }
        if !within.insert(key.to_string()) {
            return Err(UNKNOWN.to_string());
        }
        let mut found = Vec::new();
        for (name, written) in &fields {
            let kind = self.parse(written)?;
            let mut element = &kind;
            while let Type::Array(of, count) = element {
                if *count == 0 {
                    return Err("an array without a length".to_string());
                }
                element = of;
            }
            if let Type::Record(inner) = element {
                self.layout_within(inner, within)?;
            }
            found.push((name.clone(), kind));
        }
        within.remove(key);
        Ok(found)
    }

    /// The names and values of an enum.
    fn values(node: &Json) -> Vec<(String, i128)> {
        fn value(node: &Json) -> Option<i128> {
            let own = is_kind(node, "ConstantExpr").then(|| node.get("value").text());
            own.flatten()
                .and_then(|value| value.parse().ok())
                .or_else(|| node.get("inner").list().iter().find_map(value))
        }
        let mut next = 0;
        let mut found = Vec::new();
        for part in node.get("inner").list() {
            if let Some(name) = part
                .get("name")
                .text()
                .filter(|_| is_kind(part, "EnumConstantDecl"))
            {
                let own = part.get("inner").list().iter().find_map(value);
                let value = own.unwrap_or(next);
                found.push((name.to_string(), value));
                next = value + 1;
            }
        }
        found
    }

    /// The constants of an enum, also of those inside a struct.
    pub fn constants(&self, node: &Json) -> Vec<(String, Value)> {
        if is_kind(node, "RecordDecl") {
            let inner = node.get("inner").list().iter();
            return inner.flat_map(|node| self.constants(node)).collect();
        }
        if !is_kind(node, "EnumDecl") {
            return Vec::new();
        }
        let kind = self.enums.get(&key(node)).copied().unwrap_or("i32");
        let values = Self::values(node).into_iter();
        values
            .map(|(name, value)| (name, Value::Whole(value, kind)))
            .collect()
    }

    pub fn parse(&self, written: &Json) -> Result<Type, String> {
        self.parse_text(written.get("qualType").text().unwrap_or_default())
    }

    pub fn parse_text(&self, text: &str) -> Result<Type, String> {
        let words = words(text);
        let mut reader = Reader {
            types: self,
            words: &words,
            at: 0,
        };
        let kind = reader.whole().ok_or(UNKNOWN)?;
        if reader.at == words.len() {
            Ok(kind)
        } else {
            Err(UNKNOWN.to_string())
        }
    }

    /// A type of numbers, by its words in any order.
    fn number(&self, words: &[&str]) -> Option<Type> {
        let count = |word: &str| words.iter().filter(|w| **w == word).count();
        let is_unsigned = count("unsigned") > 0;
        let either = |signed, unsigned| Type::Number(if is_unsigned { unsigned } else { signed });
        let longs = count("long");
        let known = [
            "unsigned",
            "signed",
            "__signed__",
            "char",
            "short",
            "int",
            "long",
            "float",
            "double",
            "void",
            "_Bool",
            "bool",
            "__int64",
        ];
        if words.is_empty() || !words.iter().all(|word| known.contains(word)) {
            return None;
        }
        Some(if count("void") > 0 {
            Type::Void
        } else if count("_Bool") + count("bool") > 0 {
            Type::Number("bool")
        } else if count("char") > 0 {
            match is_unsigned || count("signed") + count("__signed__") > 0 {
                true => either("i8", "u8"),
                false => Type::Char,
            }
        } else if count("float") > 0 {
            Type::Number("f32")
        } else if count("double") > 0 {
            if longs > 0 {
                return None;
            }
            Type::Number("f64")
        } else if count("short") > 0 {
            either("i16", "u16")
        } else if longs > 1 || count("__int64") > 0 {
            either("i64", "u64")
        } else if longs == 1 {
            either(self.long, self.unsigned_long)
        } else {
            either("i32", "u32")
        })
    }
}

fn words(text: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut rest = text.trim_start();
    while let Some(first) = rest.chars().next() {
        let is_word = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
        let length = if rest.starts_with("...") {
            3
        } else if is_word(first) {
            rest.find(|c| !is_word(c)).unwrap_or(rest.len())
        } else {
            first.len_utf8()
        };
        found.push(&rest[..length]);
        rest = rest[length..].trim_start();
    }
    found
}

struct Reader<'a> {
    types: &'a Types,
    words: &'a [&'a str],
    at: usize,
}

impl Reader<'_> {
    fn next(&self) -> &str {
        self.words.get(self.at).copied().unwrap_or_default()
    }

    fn take(&mut self, word: &str) -> bool {
        let is_next = self.next() == word;
        self.at += usize::from(is_next);
        is_next
    }

    /// Goes past what does not change how a value is kept or passed.
    fn skip(&mut self) -> Option<()> {
        loop {
            match self.next() {
                "const" | "volatile" | "restrict" | "__restrict" | "_Nonnull" | "_Nullable"
                | "_Null_unspecified" | "__unaligned" => self.at += 1,
                "__attribute__" => {
                    self.at += 1;
                    let mut depth = 0;
                    loop {
                        match self.next() {
                            "(" => depth += 1,
                            ")" => depth -= 1,
                            "noreturn" | "nothrow" | "cdecl" | "," => {}
                            _ => return None,
                        }
                        self.at += 1;
                        if depth == 0 {
                            break;
                        }
                    }
                }
                _ => return Some(()),
            }
        }
    }

    fn whole(&mut self) -> Option<Type> {
        let base = self.base()?;
        let kind = self.shape(base)?;
        self.skip()?;
        Some(kind)
    }

    /// What is before any `*`, `(` or `[`.
    fn base(&mut self) -> Option<Type> {
        let mut numbers = Vec::new();
        loop {
            self.skip()?;
            let word = self.words.get(self.at).copied().unwrap_or_default();
            if matches!(word, "struct" | "union" | "enum") {
                let name = self.words.get(self.at + 1)?;
                self.at += 2;
                self.skip()?;
                let key = format!("{word} {name}");
                return match word {
                    "enum" => self.types.enums.get(&key).map(|kind| Type::Number(kind)),
                    _ => self
                        .types
                        .records
                        .contains_key(&key)
                        .then_some(Type::Record(key)),
                };
            }
            if !word.starts_with(|c: char| c.is_alphabetic() || c == '_') {
                break;
            }
            if let Some(known) = self.types.others.get(word).filter(|_| numbers.is_empty()) {
                self.at += 1;
                self.skip()?;
                return Some(known.clone());
            }
            numbers.push(word);
            self.at += 1;
        }
        if let ["size_t" | "__size_t"] = numbers.as_slice() {
            let is_wide = self.types.has_wide_pointers;
            return Some(Type::Number(if is_wide { "u64" } else { "u32" }));
        }
        self.types.number(&numbers)
    }

    /// The pointers, arrays and functions around a type.
    fn shape(&mut self, mut kind: Type) -> Option<Type> {
        self.skip()?;
        while self.take("*") {
            kind = Type::Pointer(Box::new(kind));
            self.skip()?;
        }
        let is_group = self.next() == "(" && matches!(self.words.get(self.at + 1), Some(&"*"));
        if !is_group {
            return self.suffix(kind);
        }
        // What is in the parentheses is around what follows them.
        self.at += 1;
        let start = self.at;
        let mut depth = 1;
        while depth > 0 {
            match self.next() {
                "" => return None,
                "(" => depth += 1,
                ")" => depth -= 1,
                _ => {}
            }
            self.at += 1;
        }
        let kind = self.suffix(kind)?;
        let end = std::mem::replace(&mut self.at, start);
        let kind = self.shape(kind)?;
        if !self.take(")") {
            return None;
        }
        self.at = end;
        Some(kind)
    }

    /// The lengths of arrays or the parameters after a type.
    fn suffix(&mut self, kind: Type) -> Option<Type> {
        if self.take("[") {
            // One without a length has none in memory either.
            let count = match self.next() {
                "]" => 0,
                count => {
                    let count = count.parse().ok()?;
                    self.at += 1;
                    count
                }
            };
            if !self.take("]") {
                return None;
            }
            let element = self.suffix(kind)?;
            return Some(Type::Array(Box::new(element), count));
        }
        if !self.take("(") {
            return Some(kind);
        }
        let mut params = Vec::new();
        let mut is_open = false;
        while !self.take(")") {
            if self.take("...") {
                is_open = true;
            } else {
                params.push(self.whole()?);
            }
            if self.next() != ")" && !self.take(",") {
                return None;
            }
        }
        if params == [Type::Void] {
            params.clear();
        }
        Some(Type::Function(Box::new(kind), params, is_open))
    }
}
