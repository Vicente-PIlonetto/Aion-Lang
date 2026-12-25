//! Declarations of a C header, written in AION. Clang reads the header, so what it says is what
//! a C file would see on this system.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::path::Path;
use std::process::Command;

use aion_diagnostics::json::Json;

use crate::{Error, is_name, link};

mod macros;
mod types;

use macros::Value;
use types::{Type, Types};

/// Begins the comment at the top of the files that `aion bind` makes.
pub const MADE: &str = "// Made by `aion bind";

/// Names that are taken in every file, although they are no reserved words.
const TAKEN: &[&str] = &[
    "any", "bool", "decimal", "f32", "f64", "float", "i16", "i32", "i64", "i8", "int", "print",
    "println", "string", "u16", "u32", "u64", "u8",
];

/// Writes the declarations of a header, which is a file or one that clang finds by its name.
/// `from` names what has the functions, and `options` are for clang.
pub fn bind(header: &str, from: &[String], options: &[String]) -> Result<String, Error> {
    let is_file = Path::new(header).is_file();
    let include = if is_file {
        let path = std::path::absolute(header)
            .map_err(|e| Error::Environment(format!("invalid path `{header}`: {e}")))?;
        format!("#include \"{}\"\n", path.display())
    } else {
        format!("#include <{header}>\n")
    };
    let temp = link::TempDir::new()?;
    let main = temp.write(macros::MAIN, &include)?;
    let run = |arguments: &[&str]| {
        let clang = link::clang();
        let mut command = Command::new(&clang);
        command.args(arguments).args(options).arg(&main);
        let result = command.output().map_err(|e| link::no_clang(&clang, &e))?;
        if result.status.success() {
            return Ok(String::from_utf8_lossy(&result.stdout).into_owned());
        }
        Err(Error::Environment(format!(
            "clang could not read `{header}`:\n{}",
            String::from_utf8_lossy(&result.stderr).trim_end()
        )))
    };
    let text = run(&["-E", "-dD"])?;
    let found = macros::read(&text, header);
    let tree = run(&[
        "-fsyntax-only",
        "-w",
        "-Xclang",
        "-skip-function-bodies",
        "-Xclang",
        "-ast-dump=json",
    ])?;
    let tree = Json::parse(&tree).ok_or_else(|| {
        Error::Environment(format!("cannot understand what clang says of `{header}`"))
    })?;

    let mut binder = Binder {
        types: Types::new(&found.predefined),
        names: HashMap::new(),
        used: HashSet::new(),
        wanted: VecDeque::new(),
        asked: HashSet::new(),
        left_out: BTreeMap::new(),
    };
    let declared = places(tree.get("inner").list());
    for (node, _) in &declared {
        binder.types.declare(node);
    }
    let own: Vec<_> = declared
        .iter()
        .filter(|(_, file)| found.files.contains(file))
        .map(|(node, _)| *node)
        .collect();
    let functions = binder.functions(&own);
    for node in &own {
        if let Some(key) = Types::defined(node).filter(|key| binder.types.has_name(key)) {
            binder.want(&key);
        }
    }
    let structs = binder.structs();
    let constants = binder.constants(&own, &found);
    Ok(binder.write(header, from, &functions, &structs, &constants))
}

/// The declarations with the files they are in. Clang only says which when it is another one than
/// that of the place before it.
fn places(nodes: &[Json]) -> Vec<(&Json, String)> {
    fn follow(value: &Json, file: &mut String) {
        match value {
            Json::List(values) => values.iter().for_each(|value| follow(value, file)),
            Json::Object(fields) => {
                for (name, value) in fields {
                    match (name.as_str(), value) {
                        ("file", Json::Text(name)) => file.clone_from(name),
                        ("includedFrom", _) => {}
                        _ => follow(value, file),
                    }
                }
            }
            _ => {}
        }
    }
    let mut file = String::new();
    let mut found = Vec::new();
    for node in nodes {
        follow(node.get("loc"), &mut file);
        found.push((node, file.clone()));
        let Json::Object(fields) = node else { continue };
        for (name, value) in fields {
            if name != "loc" {
                follow(value, &mut file);
            }
        }
    }
    found
}

struct Binder {
    types: Types,
    /// How the types are called in AION.
    names: HashMap<String, String>,
    used: HashSet<String>,
    /// The structs still to be written.
    wanted: VecDeque<String>,
    asked: HashSet<String>,
    /// Names by the reason why they are not there.
    left_out: BTreeMap<String, Vec<String>>,
}

impl Binder {
    fn leave_out(&mut self, name: &str, reason: &str) {
        let names = self.left_out.entry(reason.to_string()).or_default();
        if !names.iter().any(|known| known == name) {
            names.push(name.to_string());
        }
    }

    fn want(&mut self, key: &str) {
        if self.asked.insert(key.to_string()) {
            self.wanted.push_back(key.to_string());
        }
    }

    /// The name of a struct in AION. Functions keep theirs, as the linker looks for it.
    fn name(&mut self, key: &str) -> String {
        if let Some(name) = self.names.get(key) {
            return name.clone();
        }
        let mut name = free(&self.types.record(key).name);
        while !self.used.insert(name.clone()) {
            name.push('_');
        }
        self.names.insert(key.to_string(), name.clone());
        name
    }

    fn functions(&mut self, own: &[&Json]) -> Vec<String> {
        let mut found: Vec<(&str, &Json)> = Vec::new();
        for node in own {
            let Some(name) = node.get("name").text() else {
                continue;
            };
            match node.get("kind").text() {
                Some("VarDecl") => self.leave_out(name, "variables"),
                Some("FunctionDecl") if *node.get("isImplicit") == Json::Null => {
                    if found.iter().any(|(known, _)| *known == name) {
                        continue;
                    }
                    if let Some(reason) = no_symbol(node, name) {
                        self.leave_out(name, reason);
                    } else {
                        found.push((name, node));
                    }
                }
                _ => {}
            }
        }
        self.used
            .extend(found.iter().map(|(name, _)| (*name).to_string()));
        let mut lines = Vec::new();
        for (name, node) in found {
            match self.function(name, node) {
                Ok(line) => lines.push(line),
                Err(reason) => self.leave_out(name, &reason),
            }
        }
        lines
    }

    fn function(&mut self, name: &str, node: &Json) -> Result<String, String> {
        let kind = self.types.parse(node.get("type"))?;
        let Type::Function(result, kinds, is_open) = kind else {
            return Err("types that AION does not have".to_string());
        };
        let given: Vec<&Json> = node
            .get("inner")
            .list()
            .iter()
            .filter(|inner| inner.get("kind").text() == Some("ParmVarDecl"))
            .collect();
        let mut taken = HashSet::new();
        let mut params = Vec::new();
        for (index, kind) in kinds.iter().enumerate() {
            let name = given.get(index).and_then(|param| param.get("name").text());
            let mut name = name.map_or_else(|| format!("value{}", index + 1), free);
            while !taken.insert(name.clone()) {
                name.push('_');
            }
            params.push(format!("{name}: {}", self.passed(kind)?));
        }
        if is_open {
            if params.is_empty() {
                return Err("types that AION does not have".to_string());
            }
            params.push("...".to_string());
        }
        let result = match *result {
            Type::Void => String::new(),
            ref result => format!("{} ", self.passed(result)?),
        };
        Ok(format!("public fn {result}{name}({})", params.join(", ")))
    }

    /// The type of a parameter or a result.
    fn passed(&mut self, kind: &Type) -> Result<String, String> {
        match kind {
            Type::Record(_) => Err("a struct or union passed without a pointer".to_string()),
            Type::Array(element, _) => self.pointer(element),
            Type::Function(..) => self.pointer(kind),
            _ => self.written(kind),
        }
    }

    fn pointer(&mut self, to: &Type) -> Result<String, String> {
        match to {
            // Bytes, whatever they stand for.
            Type::Void | Type::Char => Ok("*u8".to_string()),
            Type::Function(result, params, false) => {
                let mut kinds = Vec::new();
                for param in params {
                    kinds.push(self.passed(param)?);
                }
                let result = match &**result {
                    Type::Void => String::new(),
                    result => format!(" {}", self.passed(result)?),
                };
                Ok(format!("fn{result}({})", kinds.join(", ")))
            }
            Type::Function(..) => Err("a pointer to a function that takes any values".to_string()),
            _ => Ok(format!("*{}", self.written(to)?)),
        }
    }

    /// The type of a field, or of what a pointer leads to.
    fn written(&mut self, kind: &Type) -> Result<String, String> {
        Ok(match kind {
            Type::Void | Type::Function(..) => {
                return Err("types that AION does not have".to_string());
            }
            Type::Char => self.types.character().to_string(),
            Type::Number(name) => (*name).to_string(),
            Type::Record(key) => {
                self.want(key);
                self.name(key)
            }
            Type::Pointer(to) => self.pointer(to)?,
            Type::Array(element, count) => match **element {
                Type::Char => format!("[u8; {count}]"),
                ref element => format!("[{}; {count}]", self.written(element)?),
            },
        })
    }

    fn structs(&mut self) -> Vec<String> {
        let mut found = Vec::new();
        while let Some(key) = self.wanted.pop_front() {
            let name = self.name(&key);
            let record = self.types.record(&key);
            let is_defined = record.fields.is_some();
            let fields = match self.types.layout(&key) {
                Ok(fields) => self.fields(&fields),
                Err(reason) => Err(reason),
            };
            found.push(match fields {
                Ok(fields) => format!("public struct {name} {{\n{fields}}}"),
                Err(reason) => {
                    // Its pointers still are of use.
                    if is_defined {
                        self.leave_out(&name, &format!("the fields, for {reason}"));
                    }
                    // A struct needs a field, and nobody can make one with this.
                    format!("public struct {name} {{\n    private unknown: u8\n}}")
                }
            });
        }
        found
    }

    fn fields(&mut self, fields: &[(String, Type)]) -> Result<String, String> {
        let mut text = String::new();
        let mut taken = HashSet::new();
        for (name, kind) in fields {
            let mut name = free(name);
            while !taken.insert(name.clone()) {
                name.push('_');
            }
            text.push_str(&format!("    public {name}: {}\n", self.written(kind)?));
        }
        Ok(text)
    }

    fn constants(&mut self, own: &[&Json], found: &macros::Found) -> Vec<String> {
        let mut lines = Vec::new();
        for node in own {
            for (name, value) in self.types.constants(node) {
                if is_free(&name) && self.used.insert(name.clone()) {
                    lines.push(format!("public const {name}: {}", value.written()));
                }
            }
        }
        let mut reader = macros::Reader::new(found, &self.types);
        let mut texts = Vec::new();
        let mut unknown = BTreeSet::new();
        for name in &found.own {
            let is_private = name.starts_with('_') || !is_free(name);
            if is_private || self.used.contains(name) || found.is_empty(name) {
                continue;
            }
            match reader.value(name) {
                Some(Value::Text(bytes)) => match text(&bytes) {
                    Some(text) => texts.push(format!(
                        "public fn []u8 {name}() {{\n    return b\"{text}\\0\"\n}}"
                    )),
                    None => {
                        unknown.insert(name.clone());
                        continue;
                    }
                },
                Some(value) => lines.push(format!("public const {name}: {}", value.written())),
                None => {
                    unknown.insert(name.clone());
                    continue;
                }
            }
            self.used.insert(name.clone());
        }
        for name in unknown {
            self.leave_out(&name, "macros that are no numbers or texts");
        }
        let mut blocks = Vec::new();
        if !lines.is_empty() {
            blocks.push(lines.join("\n"));
        }
        blocks.extend(texts);
        blocks
    }

    fn write(
        self,
        header: &str,
        from: &[String],
        functions: &[String],
        structs: &[String],
        constants: &[String],
    ) -> String {
        let system = format!("{}, {}", std::env::consts::OS, std::env::consts::ARCH);
        // Only the name, so that the file is the same wherever the header is.
        let name = Path::new(header).file_name().unwrap_or_default();
        let name = name.to_string_lossy();
        let mut blocks = vec![format!(
            "levelDefine: low\n\n\
             {MADE} {name}` for {system}. Running it again writes over changes made here."
        )];
        if !functions.is_empty() {
            let from: Vec<String> = from.iter().map(|name| format!("{name:?}")).collect();
            let from = match from.as_slice() {
                [] => String::new(),
                names => format!("from {} ", names.join(", ")),
            };
            let lines = functions.join("\n    ");
            blocks.push(format!("extern \"C\" {from}{{\n    {lines}\n}}"));
        }
        blocks.extend(structs.iter().cloned());
        blocks.extend(constants.iter().cloned());
        if !self.left_out.is_empty() {
            let mut text = "// Left out:".to_string();
            for (reason, names) in &self.left_out {
                let mut line = format!("//   {reason}:");
                for (index, name) in names.iter().enumerate() {
                    if line.len() + name.len() > 98 {
                        text.push_str(&format!("\n{line}"));
                        line = "//     ".to_string();
                    }
                    let comma = if index + 1 < names.len() { "," } else { "" };
                    let space = if line.ends_with(' ') { "" } else { " " };
                    line.push_str(&format!("{space}{name}{comma}"));
                }
                text.push_str(&format!("\n{line}"));
            }
            blocks.push(text);
        }
        blocks.join("\n\n") + "\n"
    }
}

/// Why the linker would not find a function by its name.
fn no_symbol(node: &Json, name: &str) -> Option<&'static str> {
    let is_inline = *node.get("inline") != Json::Null;
    if node.get("storageClass").text() == Some("static")
        || is_inline && node.get("storageClass").text() != Some("extern")
    {
        return Some("functions that are only in the header");
    }
    let symbol = node.get("mangledName").text().unwrap_or(name);
    let symbol = symbol.trim_start_matches('\u{1}');
    let is_same = symbol == name || symbol.strip_prefix('_') == Some(name);
    if !is_same {
        return Some("functions with another name in the library");
    }
    (!is_free(name)).then_some("names that AION uses")
}

fn is_free(name: &str) -> bool {
    is_name(name) && name != "type" && !TAKEN.contains(&name)
}

/// The name, or one like it if AION uses it.
fn free(name: &str) -> String {
    if is_free(name) {
        name.to_string()
    } else {
        format!("{name}_")
    }
}

/// How a string has these bytes. Nothing if it cannot have them.
fn text(bytes: &[u8]) -> Option<String> {
    let mut written = String::new();
    for c in std::str::from_utf8(bytes).ok()?.chars() {
        match c {
            '\n' => written.push_str("\\n"),
            '\r' => written.push_str("\\r"),
            '\t' => written.push_str("\\t"),
            '\0' => written.push_str("\\0"),
            '\\' | '"' | '{' | '}' => written.extend(['\\', c]),
            c if c.is_control() => written.push_str(&format!("\\u{{{:x}}}", c as u32)),
            c => written.push(c),
        }
    }
    Some(written)
}
