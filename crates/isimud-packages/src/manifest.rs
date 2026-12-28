//! What an `isimud.toml` says.

use isimud_driver::{is_name, library};

use crate::installs::{Language, Requirement};
use crate::toml::{self, Entry, Table, Value, quoted};

pub const MAIN: &str = "src/main.imud";

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Manifest {
    pub name: String,
    pub version: Option<String>,
    /// The file of the program, from the folder of the project.
    pub main: Option<String>,
    /// The file that other projects import.
    pub lib: Option<String>,
    pub dependencies: Vec<Dependency>,
    /// Packages of pip and npm.
    pub python: Vec<Requirement>,
    pub javascript: Vec<Requirement>,
    pub c: CCode,
    /// The folders of the crates to build.
    pub crates: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Dependency {
    /// By which it is imported.
    pub name: String,
    pub source: Source,
    /// Whether building it may run any code, as Rust can.
    pub allows_build: bool,
}

/// Where a package comes from.
#[derive(Debug, Clone, PartialEq)]
pub enum Source {
    Folder(String),
    Git(Remote),
}

/// Something in a repository.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Remote {
    pub url: String,
    pub reference: Reference,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reference {
    /// The branch that a clone starts with.
    Newest,
    Tag(String),
    Branch(String),
    Commit(String),
}

/// The C code of a package. Everything starts from its folder.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CCode {
    pub sources: Vec<String>,
    pub include: Vec<String>,
    pub libraries: Vec<String>,
}

impl Manifest {
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut manifest = Manifest::default();
        for table in toml::parse(text)? {
            if table.is_one_of_many {
                return Err(format!("line {}: expected `[{}]`", table.line, table.name));
            }
            match table.name.as_str() {
                "package" => manifest.read_package(&table)?,
                "dependencies" => {
                    for entry in &table.entries {
                        let found = dependency(entry).map_err(|e| at(entry, &e))?;
                        manifest.dependencies.push(found);
                    }
                }
                "python" => manifest.python = requirements(&table, Language::Python)?,
                "javascript" => {
                    manifest.javascript = requirements(&table, Language::JavaScript)?;
                }
                "c" => manifest.c = c_code(&table)?,
                "rust" => {
                    for entry in &table.entries {
                        match entry.key.as_str() {
                            "crates" => manifest.crates = paths(entry)?,
                            _ => return Err(unknown(entry, "there is `crates`")),
                        }
                    }
                }
                other => {
                    return Err(format!(
                        "line {}: unknown table `[{other}]`; there are `[package]`, \
                         `[dependencies]`, `[python]`, `[javascript]`, `[c]` and `[rust]`",
                        table.line
                    ));
                }
            }
        }
        if manifest.name.is_empty() {
            return Err("`name` is missing under `[package]`".to_string());
        }
        if manifest.main.is_none() && manifest.lib.is_none() {
            manifest.main = Some(MAIN.to_string());
        }
        let folder = |file: &Option<String>| {
            let file = file.as_deref()?;
            Some(
                file.rsplit_once('/')
                    .map_or("", |(folder, _)| folder)
                    .to_string(),
            )
        };
        if let (Some(main), Some(lib)) = (folder(&manifest.main), folder(&manifest.lib)) {
            if main != lib {
                return Err("`main` and `lib` have to be in the same folder".to_string());
            }
        }
        Ok(manifest)
    }

    fn read_package(&mut self, table: &Table) -> Result<(), String> {
        for entry in &table.entries {
            let value = text(entry)?;
            match entry.key.as_str() {
                "name" => {
                    check_name(&value).map_err(|e| at(entry, &e))?;
                    self.name = value;
                }
                "version" => {
                    if !is_version(&value) {
                        let message = format!("`{value}` is not a version such as `1.0.0`");
                        return Err(at(entry, &message));
                    }
                    self.version = Some(value);
                }
                "main" => self.main = Some(value),
                "lib" => self.lib = Some(inside(value).map_err(|e| at(entry, &e))?),
                _ => {
                    return Err(unknown(
                        entry,
                        "there are `name`, `version`, `main` and `lib`",
                    ));
                }
            }
        }
        Ok(())
    }

    /// What it asks for of another language.
    pub fn of(&self, language: Language) -> &[Requirement] {
        match language {
            Language::Python => &self.python,
            Language::JavaScript => &self.javascript,
        }
    }

    /// The name, with the version if there is one.
    pub fn title(&self) -> String {
        match &self.version {
            Some(version) => format!("`{}` {version}", self.name),
            None => format!("`{}`", self.name),
        }
    }
}

impl Dependency {
    /// As a line of `isimud.toml`.
    pub fn to_line(&self) -> String {
        let mut fields = match &self.source {
            Source::Folder(path) => format!("path = {}", quoted(path)),
            Source::Git(remote) => {
                let reference = remote.reference.to_field();
                let reference =
                    reference.map(|(key, value)| format!(", {key} = {}", quoted(value)));
                format!(
                    "git = {}{}",
                    quoted(&remote.url),
                    reference.unwrap_or_default()
                )
            }
        };
        if self.allows_build {
            fields += ", allow-build = true";
        }
        format!("{} = {{ {fields} }}", self.name)
    }
}

impl Reference {
    /// The key and value that say it, if it is not the default.
    pub fn to_field(&self) -> Option<(&'static str, &str)> {
        match self {
            Reference::Newest => None,
            Reference::Tag(name) => Some(("tag", name)),
            Reference::Branch(name) => Some(("branch", name)),
            Reference::Commit(name) => Some(("rev", name)),
        }
    }
}

impl Remote {
    /// Makes one from the values of the keys `git`, `tag`, `branch` and `rev`.
    pub fn new(
        url: String,
        tag: Option<String>,
        branch: Option<String>,
        rev: Option<String>,
    ) -> Result<Self, String> {
        // Others can run a program or send everything without encryption.
        let is_safe = ["https://", "ssh://", "git@", "file://"]
            .iter()
            .any(|start| url.starts_with(start));
        if !is_safe || url.contains(|c: char| c.is_whitespace() || c.is_control()) {
            return Err(format!(
                "`{url}` has to start with `https://`, `ssh://`, `git@` or `file://`"
            ));
        }
        let named = |name: String, what: &str| {
            let is_part = |c: char| c.is_alphanumeric() || "._/-+".contains(c);
            let is_fine = name.starts_with(char::is_alphanumeric)
                && name.chars().all(is_part)
                && !name.contains("..");
            if is_fine {
                Ok(name)
            } else {
                Err(format!("`{name}` is not the name of a {what}"))
            }
        };
        let reference = match (tag, branch, rev) {
            (None, None, None) => Reference::Newest,
            (Some(tag), None, None) => Reference::Tag(named(tag, "tag")?),
            (None, Some(branch), None) => Reference::Branch(named(branch, "branch")?),
            (None, None, Some(rev)) => {
                if !is_commit(&rev) {
                    return Err("`rev` needs the 40 digits of a commit".to_string());
                }
                Reference::Commit(rev)
            }
            _ => return Err("only one of `tag`, `branch` and `rev` can be there".to_string()),
        };
        Ok(Self { url, reference })
    }
}

pub fn is_commit(text: &str) -> bool {
    matches!(text.len(), 40 | 64) && text.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f'))
}

/// The name is also that of the executable.
pub fn check_name(name: &str) -> Result<(), String> {
    if name == "std" {
        return Err("`std` is the standard library".to_string());
    }
    let is_part = |c: char| c.is_alphanumeric() || "_-".contains(c);
    if name.starts_with(char::is_alphanumeric) && name.chars().all(is_part) {
        return Ok(());
    }
    Err(format!(
        "`{name}` cannot be the name of a project; use letters, digits, `_` and `-`"
    ))
}

/// Whether imports can use this name.
pub fn check_import(name: &str) -> Result<(), String> {
    match name {
        "std" => Err("`std` is the standard library".to_string()),
        _ if is_name(name) => Ok(()),
        _ => Err(format!(
            "`{name}` cannot be the name of an import; use letters, digits and `_`"
        )),
    }
}

fn dependency(entry: &Entry) -> Result<Dependency, String> {
    let name = entry.key.clone();
    check_import(&name)?;
    let fields = match &entry.value {
        Value::Table(fields) => fields,
        Value::Text(_) => {
            return Err(format!(
                "there is no registry of packages yet; write `{name} = {{ path = \"...\" }}` or \
                 `{name} = {{ git = \"...\" }}`"
            ));
        }
        _ => {
            return Err(format!(
                "`{name}` needs `{{ path = \"...\" }}` or `{{ git = \"...\" }}`"
            ));
        }
    };
    let (mut path, mut git, mut tag, mut branch, mut rev) = (None, None, None, None, None);
    let mut allows_build = None;
    for (key, value) in fields {
        let place = match (key.as_str(), value) {
            ("allow-build", Value::Bool(value)) => {
                allows_build = Some(*value);
                continue;
            }
            ("allow-build", _) => return Err("`allow-build` needs `true` or `false`".to_string()),
            ("path", _) => &mut path,
            ("git", _) => &mut git,
            ("tag", _) => &mut tag,
            ("branch", _) => &mut branch,
            ("rev", _) => &mut rev,
            _ => {
                return Err(format!(
                    "unknown key `{key}`; there are `path`, `git`, `tag`, `branch`, `rev` and \
                     `allow-build`"
                ));
            }
        };
        let Value::Text(value) = value else {
            return Err(format!("`{key}` needs a text in quotes"));
        };
        *place = Some(value.clone());
    }
    let source = match (path, git) {
        (Some(path), None) => {
            if tag.is_some() || branch.is_some() || rev.is_some() {
                return Err("`tag`, `branch` and `rev` go with `git`".to_string());
            }
            if allows_build.is_some() {
                return Err("`allow-build` is only for packages from Git".to_string());
            }
            Source::Folder(path)
        }
        (None, Some(url)) => Source::Git(Remote::new(url, tag, branch, rev)?),
        _ => return Err(format!("`{name}` needs either `path` or `git`")),
    };
    Ok(Dependency {
        name,
        source,
        allows_build: allows_build.unwrap_or(false),
    })
}

fn requirements(table: &Table, language: Language) -> Result<Vec<Requirement>, String> {
    let mut found: Vec<Requirement> = Vec::new();
    for entry in &table.entries {
        let one = requirement(entry, language).map_err(|e| at(entry, &e))?;
        if found
            .iter()
            .any(|old| language.is_same(&old.name, &one.name))
        {
            return Err(at(entry, &format!("`{}` is already there", one.name)));
        }
        found.push(one);
    }
    Ok(found)
}

fn requirement(entry: &Entry, language: Language) -> Result<Requirement, String> {
    let name = &entry.key;
    let wrong = || {
        format!(
            "`{name}` needs a version, such as `\"1.2.0\"`, `\"*\"` or `{{ version = \"1.2.0\", \
             allow-build = true }}`"
        )
    };
    let (mut version, mut allows_build) = (None, false);
    match &entry.value {
        Value::Text(text) => version = Some(text),
        Value::Table(fields) => {
            for (key, value) in fields {
                match (key.as_str(), value) {
                    ("version", Value::Text(text)) => version = Some(text),
                    ("allow-build", Value::Bool(value)) => allows_build = *value,
                    _ => return Err(wrong()),
                }
            }
        }
        _ => {}
    }
    Requirement::new(language, name, version.ok_or_else(wrong)?, allows_build)
}

fn c_code(table: &Table) -> Result<CCode, String> {
    let mut code = CCode::default();
    for entry in &table.entries {
        match entry.key.as_str() {
            "sources" => code.sources = paths(entry)?,
            "include" => code.include = paths(entry)?,
            "libraries" => {
                code.libraries = list(entry)?;
                for name in &code.libraries {
                    library(name).map_err(|e| at(entry, &e))?;
                }
            }
            _ => {
                return Err(unknown(
                    entry,
                    "there are `sources`, `include` and `libraries`",
                ));
            }
        }
    }
    Ok(code)
}

fn text(entry: &Entry) -> Result<String, String> {
    match &entry.value {
        Value::Text(text) if !text.is_empty() => Ok(text.clone()),
        _ => Err(at(
            entry,
            &format!("`{}` needs a text in quotes", entry.key),
        )),
    }
}

fn list(entry: &Entry) -> Result<Vec<String>, String> {
    match &entry.value {
        Value::List(items) => Ok(items.clone()),
        _ => Err(at(
            entry,
            &format!(
                "`{0}` needs a list of texts, as in `{0} = [\"a\"]`",
                entry.key
            ),
        )),
    }
}

/// Paths of the package itself.
fn paths(entry: &Entry) -> Result<Vec<String>, String> {
    let paths = list(entry)?.into_iter().map(inside);
    paths.collect::<Result<_, _>>().map_err(|e| at(entry, &e))
}

/// A path that cannot lead out of the package.
fn inside(path: String) -> Result<String, String> {
    if path.is_empty() || path.starts_with(['/', '\\']) || path.contains(':') {
        return Err(format!("`{path}` is not a path inside the package"));
    }
    if path.split(['/', '\\']).any(|part| part == "..") {
        return Err(format!("`{path}` cannot leave the folder of the package"));
    }
    Ok(path)
}

fn is_version(text: &str) -> bool {
    let (numbers, label) = text.split_once('-').unwrap_or((text, "x"));
    let is_number = |part: &str| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit());
    let is_part = |c: char| c.is_ascii_alphanumeric() || ".-".contains(c);
    numbers.split('.').count() == 3
        && numbers.split('.').all(is_number)
        && !label.is_empty()
        && label.chars().all(is_part)
}

fn at(entry: &Entry, message: &str) -> String {
    format!("line {}: {message}", entry.lines.0)
}

fn unknown(entry: &Entry, known: &str) -> String {
    at(entry, &format!("unknown key `{}`; {known}", entry.key))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dependency_is_written_as_it_is_read() {
        let lines = [
            "a = { path = \"../a\" }",
            "b = { git = \"https://x.y/b\" }",
            "c = { git = \"git@x.y:c\", tag = \"v1.0\", allow-build = true }",
            "d = { git = \"ssh://x.y/d\", branch = \"a/b\" }",
            "e = { git = \"https://x.y/e\", rev = \"0123456789abcdef0123456789abcdef01234567\" }",
        ];
        let text = format!(
            "[package]\nname = \"p\"\n[dependencies]\n{}",
            lines.join("\n")
        );
        let manifest = Manifest::parse(&text).unwrap();
        let written: Vec<_> = manifest
            .dependencies
            .iter()
            .map(Dependency::to_line)
            .collect();
        assert_eq!(written, lines);
    }

    #[test]
    fn the_package_is_checked() {
        let read = |rest: &str| Manifest::parse(&format!("[package]\nname = \"p\"\n{rest}"));
        assert_eq!(read("").unwrap().main.as_deref(), Some(MAIN));
        let library = read("lib = \"a/b.imud\"\nversion = \"1.0.0-beta.1\"").unwrap();
        assert_eq!(
            (library.main, library.lib.as_deref()),
            (None, Some("a/b.imud"))
        );
        for (rest, message) in [
            ("version = \"1\"", "line 3: `1` is not a version"),
            ("version = \"1.0.x\"", "line 3: `1.0.x` is not a version"),
            ("main = true", "line 3: `main` needs a text"),
            ("x = \"1\"", "line 3: unknown key `x`"),
            (
                "main = \"a/b.imud\"\nlib = \"c/d.imud\"",
                "`main` and `lib` have to be",
            ),
            ("lib = \"../a.imud\"", "line 3: `../a.imud` cannot leave"),
            ("[deps]", "line 3: unknown table `[deps]`"),
            ("[[c]]", "line 3: expected `[c]`"),
            (
                "[rust]\ncrates = [\"/a\"]",
                "line 4: `/a` is not a path inside",
            ),
            (
                "[rust]\ncrates = [\"C:\\\\a\"]",
                "line 4: `C:\\a` is not a path inside",
            ),
            (
                "[c]\ninclude = [\"a/../..\"]",
                "line 4: `a/../..` cannot leave",
            ),
        ] {
            let error = read(rest).unwrap_err();
            assert!(error.starts_with(message), "{rest:?}: {error}");
        }
        for text in ["", "[package]"] {
            assert!(
                Manifest::parse(text)
                    .unwrap_err()
                    .contains("`name` is missing")
            );
        }
        assert!(Manifest::parse("[package]\nname = \"../a\"").is_err());
    }
}
