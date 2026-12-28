//! Finds and parses every file of a program, starting from its main file.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use isimud_ast as ast;
use isimud_ast::Level;
use isimud_diagnostics::{Diagnostic, SourceFile};
use isimud_lexer::{Language, TokenKind};
use isimud_sema::Module;
use isimud_sema::hir::Guest;

use crate::{Error, Imports, Package, Problem};

/// The modules of the standard library, which are part of the compiler.
pub const LIBRARY: [(&str, &str); 19] = [
    (
        "std.builtins",
        include_str!("../../../library/std/builtins.izu"),
    ),
    ("std.db", include_str!("../../../library/std/db.izu")),
    ("std.env", include_str!("../../../library/std/env.izu")),
    ("std.http", include_str!("../../../library/std/http.izu")),
    ("std.io", include_str!("../../../library/std/io.izu")),
    (
        "std.javascript",
        include_str!("../../../library/std/javascript.izu"),
    ),
    ("std.math", include_str!("../../../library/std/math.izu")),
    (
        "std.memory",
        include_str!("../../../library/std/memory.izu"),
    ),
    ("std.net", include_str!("../../../library/std/net.izu")),
    ("std.os", include_str!("../../../library/std/os.izu")),
    (
        "std.os.linux",
        include_str!("../../../library/std/os/linux.izu"),
    ),
    (
        "std.os.windows",
        include_str!("../../../library/std/os/windows.izu"),
    ),
    ("std.path", include_str!("../../../library/std/path.izu")),
    (
        "std.process",
        include_str!("../../../library/std/process.izu"),
    ),
    (
        "std.python",
        include_str!("../../../library/std/python.izu"),
    ),
    (
        "std.random",
        include_str!("../../../library/std/random.izu"),
    ),
    (
        "std.string",
        include_str!("../../../library/std/string.izu"),
    ),
    ("std.time", include_str!("../../../library/std/time.izu")),
    ("std.vytra", include_str!("../../../library/std/vytra.izu")),
];

/// Whether a path starts with `std`, the name of the standard library.
fn is_library(path: &ast::Path) -> bool {
    path.segments[0].text == "std"
}

/// A program as written. `sources[i]` is the text of `modules[i]`, and the main
/// file comes first.
pub struct Loaded {
    pub sources: Vec<SourceFile>,
    pub modules: Vec<Module>,
    /// Whether each file is of the project, not of a package or the standard library.
    pub is_own: Vec<bool>,
}

/// The texts of files that are open in an editor, which count instead of what the disk has.
#[derive(Debug, Clone, Default)]
pub struct OpenFiles(HashMap<PathBuf, String>);

impl OpenFiles {
    pub fn add(&mut self, path: &Path, text: String) {
        self.0.insert(whole_path(path), text);
    }

    /// Forgets a file that was closed.
    pub fn remove(&mut self, path: &Path) {
        self.0.remove(&whole_path(path));
    }

    fn get(&self, path: &Path) -> Option<&String> {
        // Most programs have none, and then the disk is not asked for the path.
        (!self.0.is_empty()).then(|| self.0.get(&whole_path(path)))?
    }

    /// The text of the main file of a program.
    pub fn read_main(&self, input: &Path) -> Result<String, Error> {
        self.get(input)
            .cloned()
            .map_or_else(|| read_main(input), Ok)
    }
}

/// The same path for each way to lead to a file, which may not exist.
pub fn whole_path(path: &Path) -> PathBuf {
    path.canonicalize()
        .or_else(|_| {
            // The folder may be reached through a link.
            let folder = path.parent().filter(|folder| *folder != Path::new(""));
            let folder = folder.unwrap_or(Path::new(".")).canonicalize()?;
            Ok::<_, std::io::Error>(folder.join(path.file_name().unwrap_or_default()))
        })
        .unwrap_or_else(|_| path.to_path_buf())
}

/// Loads a program from its main file.
pub fn load(input: &Path, imports: &Imports, open: &OpenFiles) -> Result<Loaded, Error> {
    let text = open.read_main(input)?;
    let loader = load_all(input, imports, text, open, false);
    if loader.diagnostics.is_empty() {
        Ok(loader.loaded)
    } else {
        Err(program_error(loader.diagnostics, &loader.loaded.sources))
    }
}

/// Parses a single file.
pub fn parse_file(input: &Path) -> Result<ast::Program, Error> {
    parse_text(input, read_main(input)?)
}

/// Parses the text of a single file.
pub fn parse_text(input: &Path, text: String) -> Result<ast::Program, Error> {
    let source = SourceFile::new(input.display().to_string(), text);
    parse(&source, false).map_err(|diagnostics| {
        let diagnostics = diagnostics.into_iter().map(|found| (0, found)).collect();
        program_error(diagnostics, std::slice::from_ref(&source))
    })
}

/// Loads what can be understood of a program that may have errors. Also returns the
/// project, with the folder that imports start from.
pub fn load_partly(
    input: &Path,
    imports: &Imports,
    text: String,
    open: &OpenFiles,
) -> (Package, Loaded) {
    let mut loader = load_all(input, imports, text, open, true);
    (loader.packages.swap_remove(0), loader.loaded)
}

/// Reads the main file of a program.
fn read_main(input: &Path) -> Result<String, Error> {
    read(input).map_err(|problem| {
        Error::Environment(match problem {
            Unreadable::Io(e) => format!("cannot read `{}`: {e}", input.display()),
            Unreadable::NotUtf8 => format!("`{}` is not valid UTF-8", input.display()),
        })
    })
}

fn load_all<'a>(
    input: &Path,
    imports: &Imports,
    text: String,
    open: &'a OpenFiles,
    skips_errors: bool,
) -> Loader<'a> {
    let mut packages = imports.packages.clone();
    if packages.is_empty() {
        packages.push(Package::default());
    }
    let mut loader = Loader {
        open,
        skips_errors,
        packages,
        owners: Vec::new(),
        loaded: Loaded {
            sources: Vec::new(),
            modules: Vec::new(),
            is_own: Vec::new(),
        },
        indices: HashMap::new(),
        uses_methods: HashSet::new(),
        uses_builtins: HashSet::new(),
        diagnostics: Vec::new(),
    };
    loader.add_main(input, imports.root.as_deref(), text);

    let mut next = 0;
    while next < loader.loaded.modules.len() {
        let mut imports = loader.loaded.modules[next].program.imports.clone();
        imports.retain(|import| match loader.import(next, &import.path) {
            Ok(index) => {
                loader.loaded.modules[next].imports.push(index);
                true
            }
            Err(diagnostic) => {
                loader.diagnostics.push((next, diagnostic));
                false
            }
        });
        // Each import goes with the module it leads to. The one for the methods of strings,
        // which is not written, comes after them.
        loader.loaded.modules[next].program.imports = imports;
        if loader.uses_methods.contains(&next) {
            let index = loader.add_library(isimud_sema::STRINGS);
            loader.loaded.modules[next].imports.push(index);
        }
        if loader.uses_builtins.contains(&next) {
            loader.add_library(isimud_sema::BUILTINS);
        }
        next += 1;
    }
    loader
}

/// Pairs diagnostics, each with the index of its file, with those files, in the
/// order of the files.
pub fn problems(mut diagnostics: Vec<(usize, Diagnostic)>, sources: &[SourceFile]) -> Vec<Problem> {
    diagnostics.sort_by_key(|(file, _)| *file);
    let problems = diagnostics.into_iter().map(|(file, diagnostic)| Problem {
        source: sources[file].clone(),
        diagnostic,
    });
    problems.collect()
}

/// The error with these diagnostics.
pub fn program_error(diagnostics: Vec<(usize, Diagnostic)>, sources: &[SourceFile]) -> Error {
    Error::Program(problems(diagnostics, sources))
}

struct Loader<'a> {
    open: &'a OpenFiles,
    /// Whether to keep what is right in a file that has errors.
    skips_errors: bool,
    /// The project comes first.
    packages: Vec<Package>,
    /// The index of the package that each module belongs to.
    owners: Vec<usize>,
    loaded: Loaded,
    /// The index of each module by its package and its name there. The modules of the library
    /// count as part of the project, which cannot have one called `std`.
    indices: HashMap<(usize, String), usize>,
    /// The high-level files that seem to call methods of strings.
    uses_methods: HashSet<usize>,
    /// The high-level files that seem to call built-in functions written in Isimud.
    uses_builtins: HashSet<usize>,
    diagnostics: Vec<(usize, Diagnostic)>,
}

impl Loader<'_> {
    fn add_main(&mut self, input: &Path, root: Option<&Path>, text: String) {
        let index = self.add(input, 0, String::new(), text);
        if let Some(root) = root {
            let name = name_from(root, input).unwrap_or_else(|| {
                // No import can lead to a file outside, whatever its name is.
                format!("/{}", input.display())
            });
            self.packages[0].root = root.to_path_buf();
            self.loaded.modules[index].name.clone_from(&name);
            self.indices.insert((0, name), index);
            return;
        }
        let program = &self.loaded.modules[index].program;

        let mut root = input.parent().unwrap_or(Path::new("")).to_path_buf();
        let mut name = input
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default();
        if let Some(namespace) = &program.namespace {
            if is_library(namespace) {
                self.diagnostics.push((
                    index,
                    Diagnostic::error(
                        namespace.span,
                        "the namespace `std` belongs to the standard library",
                    ),
                ));
            } else if let Some(found) = root_of(input, namespace) {
                root = found;
                name = namespace.to_string();
            } else if !program.imports.is_empty() {
                // Without imports nothing depends on where the file is.
                let expected = file_of(namespace);
                self.diagnostics.push((
                    index,
                    Diagnostic::error(
                        namespace.span,
                        format!("namespace `{namespace}` does not match the path of this file"),
                    )
                    .with_help(format!(
                        "save it as `{}`, or change the namespace",
                        expected.display()
                    )),
                ));
            }
        }
        self.packages[0].root = root;
        self.loaded.modules[index].name.clone_from(&name);
        self.indices.insert((0, name), index);
    }

    /// The same for a module of the library that is there.
    fn add_library(&mut self, name: &'static str) -> usize {
        if let Some(index) = self.indices.get(&(0, name.to_string())) {
            return *index;
        }
        let (name, text) = LIBRARY
            .iter()
            .find(|(known, _)| *known == name)
            .expect("it exists");
        self.add_known(name, text)
    }

    fn add_known(&mut self, name: &str, text: &str) -> usize {
        let file = PathBuf::from(format!("{}.izu", name.replace('.', "/")));
        let index = self.add(&file, 0, name.to_string(), text.to_string());
        self.indices.insert((0, name.to_string()), index);
        index
    }

    /// Returns the index of the module that an import in another one leads to. It is loaded if
    /// it was not yet.
    fn import(&mut self, from: usize, path: &ast::Path) -> Result<usize, Diagnostic> {
        if is_library(path) {
            let name = path.to_string();
            if let Some(index) = self.indices.get(&(0, name.clone())) {
                return Ok(*index);
            }
            let Some(&(name, text)) = LIBRARY
                .iter()
                .find(|(known, _)| *known == name && name != isimud_sema::BUILTINS)
            else {
                let known: Vec<_> = LIBRARY
                    .iter()
                    .filter(|(name, _)| *name != isimud_sema::BUILTINS)
                    .map(|(name, _)| format!("`{name}`"))
                    .collect();
                return Err(Diagnostic::error(
                    path.span,
                    format!("the standard library has no module `{name}`"),
                )
                .with_help(format!("it has {}", known.join(", "))));
            };
            return Ok(self.add_known(name, text));
        }
        let owner = self.owners[from];
        let first = &path.segments[0].text;
        let is_package = self.packages[owner].dependencies.contains_key(first);
        if let (Some(language), false) = (Guest::of_import(first), is_package) {
            let own = self.packages[owner].root.join(file_of(path));
            if self.open.get(&own).is_none() && !own.is_file() {
                if path.segments.len() == 1 {
                    let name = language.name();
                    let message = format!("`import {first}` needs the name of a module of {name}");
                    let example = match language {
                        Guest::Python => "python.math",
                        Guest::JavaScript => "javascript.path",
                    };
                    return Err(Diagnostic::error(path.span, message)
                        .with_help(format!("write it after a dot, as in `import {example}`")));
                }
                return Ok(self.add_library(language.library()));
            }
        }
        let Some(package) = self.packages[owner]
            .dependencies
            .get(&path.segments[0].text)
        else {
            let file = self.packages[owner].root.join(file_of(path));
            return self.import_file(owner, &path.to_string(), &file, path);
        };
        let own = self.packages[owner].root.join(file_of(path));
        let first = &path.segments[0].text;
        if self.open.get(&own).is_some() || own.is_file() {
            return Err(Diagnostic::error(
                path.span,
                format!("`{first}` is both a package and a module of this project"),
            )
            .with_help("give the dependency another name in `isimud.toml`"));
        }
        let package = match package {
            Ok(package) => *package,
            Err(message) => return Err(Diagnostic::error(path.span, message.clone())),
        };
        let found = &self.packages[package];
        let names = path.segments[1..].iter().map(|name| name.text.as_str());
        let inside = names.collect::<Vec<_>>().join(".");
        if !inside.is_empty() {
            let file = found.root.join(file_named(&inside));
            if self.open.get(&file).is_none() && !file.is_file() {
                let message = format!("package `{first}` has no module `{inside}`");
                return Err(Diagnostic::error(path.span, message));
            }
            return self.import_file(package, &inside, &file, path);
        }
        let Some(file) = found.lib.clone() else {
            let message = format!("package `{first}` is a program, so it cannot be imported");
            return Err(Diagnostic::error(path.span, message)
                .with_help("a library names its file in `lib`, in its `isimud.toml`"));
        };
        let name = name_from(&found.root, &file).unwrap_or_else(|| file.display().to_string());
        self.import_file(package, &name, &file, path)
    }

    /// The same for a file of a package, whose name starts from the root of the package.
    fn import_file(
        &mut self,
        owner: usize,
        name: &str,
        file: &Path,
        path: &ast::Path,
    ) -> Result<usize, Diagnostic> {
        let key = (owner, name.to_string());
        if let Some(index) = self.indices.get(&key) {
            return Ok(*index);
        }
        let open = self.open.get(file).cloned();
        let text = open.map_or_else(|| read(file), Ok);
        let text = text.map_err(|problem| match problem {
            Unreadable::Io(e) if e.kind() == ErrorKind::NotFound => {
                let help = if path.segments[0].text == "language" {
                    let known = Language::ALL.map(|known| format!("`language.{}`", known.name()));
                    format!("the reserved words can come from {}", known.join(" or "))
                } else if let Some(old) = with_old_ending(file) {
                    let name = file.file_name().unwrap_or_default().to_string_lossy();
                    format!(
                        "`{}` has the ending of before version 0.10; rename it to `{name}`",
                        old.display()
                    )
                } else {
                    format!("expected it at `{}`", file.display())
                };
                Diagnostic::error(path.span, format!("cannot find module `{name}`")).with_help(help)
            }
            Unreadable::Io(e) => {
                Diagnostic::error(path.span, format!("cannot read `{}`: {e}", file.display()))
            }
            Unreadable::NotUtf8 => Diagnostic::error(
                path.span,
                format!("`{}` is not valid UTF-8", file.display()),
            ),
        })?;
        if let Some(actual) = other_case(file, name) {
            return Err(Diagnostic::error(
                path.span,
                format!("module `{name}` does not match the case of `{actual}`"),
            )
            .with_help("some systems tell upper and lower case apart, so the names must agree"));
        }

        let package = &self.packages[owner];
        let shown = if owner == 0 {
            name.to_string()
        } else if package.lib.as_deref() == Some(file) {
            package.name.clone()
        } else {
            format!("{}.{name}", package.name)
        };
        let index = self.add(file, owner, shown, text);
        if let Some(namespace) = &self.loaded.modules[index].program.namespace {
            let declared = namespace.to_string();
            if declared != name {
                let span = namespace.span;
                self.diagnostics.push((
                    index,
                    Diagnostic::error(
                        span,
                        format!(
                            "this file is imported as `{name}`, but its namespace is `{declared}`"
                        ),
                    ),
                ));
            }
        }
        self.indices.insert(key, index);
        Ok(index)
    }

    /// Parses a file. If that fails, the module is left empty, so that the other
    /// files can still be parsed.
    fn add(&mut self, path: &Path, owner: usize, name: String, text: String) -> usize {
        let index = self.loaded.modules.len();
        let source = SourceFile::new(path.display().to_string(), text);
        let is_library = owner == 0 && LIBRARY.iter().any(|(known, _)| *known == name);
        let program = if self.skips_errors && !is_library {
            let lexed = isimud_lexer::lex(source.text());
            isimud_parser::parse_partly(&lexed.tokens, lexed.level)
        } else {
            parse(&source, is_library).unwrap_or_else(|diagnostics| {
                self.diagnostics
                    .extend(diagnostics.into_iter().map(|d| (index, d)));
                ast::Program::default()
            })
        };
        if !is_library && calls_methods(source.text()) {
            self.uses_methods.insert(index);
        }
        if !is_library && calls_builtins(source.text()) {
            self.uses_builtins.insert(index);
        }
        self.owners.push(owner);
        self.loaded.is_own.push(owner == 0 && !is_library);
        self.loaded.sources.push(source);
        self.loaded.modules.push(Module {
            name,
            program,
            imports: Vec::new(),
        });
        index
    }
}

/// Whether a file has something like `items.sort(by: name)`, or is at the high level and has
/// something like `max(a, b)` or `items[::2]`.
fn calls_builtins(text: &str) -> bool {
    let lexed = isimud_lexer::lex(text);
    let sorts_by = |tokens: &[isimud_lexer::Token]| {
        let named = |at: usize, wanted| matches!(&tokens[at].kind, TokenKind::Ident(name) if name == wanted);
        named(0, "sort") && tokens[1].kind == TokenKind::LParen && named(2, "by")
    };
    if lexed.tokens.windows(3).any(sorts_by) {
        return true;
    }
    let mut colons = 0;
    lexed.level == Level::High
        && lexed.tokens.windows(2).any(|tokens| {
            // Two colons in the same brackets are a step, or else it does not matter.
            match tokens[0].kind {
                TokenKind::LBracket => colons = 0,
                TokenKind::Colon => colons += 1,
                _ => {}
            }
            tokens[0].kind == TokenKind::RBracket && colons >= 2
                || matches!(
                    [&tokens[0].kind, &tokens[1].kind],
                    [TokenKind::Ident(name), TokenKind::LParen]
                        if matches!(name.as_str(), "count" | "index" | "items")
                            || isimud_sema::BUILTIN_FUNCTIONS.contains(&name.as_str())
                )
        })
}

/// Whether a file is at the high level and has something like `text.upper()`,
/// `part in text` or `for letter in text`.
fn calls_methods(text: &str) -> bool {
    let lexed = isimud_lexer::lex(text);
    lexed.level == Level::High
        && lexed.tokens.windows(3).any(|tokens| {
            tokens[2].kind == TokenKind::In
                || tokens[2].kind == TokenKind::Ident("list".to_string())
                || matches!(
                    [&tokens[0].kind, &tokens[1].kind, &tokens[2].kind],
                    [TokenKind::Dot, TokenKind::Ident(name), TokenKind::LParen]
                        if isimud_sema::STRING_METHODS.contains(&name.as_str())
                )
        })
}

/// Parsing runs only if lexing succeeded, so that one mistake does not cause a
/// trail of unrelated errors.
fn parse(source: &SourceFile, is_library: bool) -> Result<ast::Program, Vec<Diagnostic>> {
    let lexed = isimud_lexer::lex(source.text());
    if !lexed.diagnostics.is_empty() {
        return Err(lexed.diagnostics);
    }
    if is_library {
        isimud_parser::parse_library(&lexed.tokens, lexed.level)
    } else {
        isimud_parser::parse(&lexed.tokens, lexed.level)
    }
}

enum Unreadable {
    Io(std::io::Error),
    NotUtf8,
}

fn read(path: &Path) -> Result<String, Unreadable> {
    let bytes = fs::read(path).map_err(Unreadable::Io)?;
    String::from_utf8(bytes).map_err(|_| Unreadable::NotUtf8)
}

/// The name by which imports that start from `root` lead to a file, if they can.
fn name_from(root: &Path, file: &Path) -> Option<String> {
    let whole = |path: &Path| std::path::absolute(path).ok();
    // The absolute form of an empty path does not exist.
    let root = whole(&Path::new(".").join(root))?;
    let file = whole(file)?.with_extension("");
    let parts = file.strip_prefix(&root).ok()?.components();
    let parts: Option<Vec<_>> = parts.map(|part| part.as_os_str().to_str()).collect();
    Some(parts?.join("."))
}

/// Where a module is, relative to the root: `a.b` is `a/b.izu`.
fn file_of(module: &ast::Path) -> PathBuf {
    file_named(&module.to_string())
}

fn file_named(module: &str) -> PathBuf {
    let mut path: PathBuf = module.split('.').collect();
    path.set_extension("izu");
    path
}

/// The file with the ending that files had until version 0.9, if there is one.
fn with_old_ending(file: &Path) -> Option<PathBuf> {
    let old = file.with_extension("aion");
    old.is_file().then_some(old)
}

/// The directory in which `namespace` leads to `file`, if there is one.
fn root_of(file: &Path, namespace: &ast::Path) -> Option<PathBuf> {
    let ending = file_of(namespace);
    let strip = |file: &Path| {
        let mut root = file.to_path_buf();
        for part in ending.components().rev() {
            if root.file_name()? != part.as_os_str() {
                return None;
            }
            root.pop();
        }
        Some(root)
    };
    // A relative path may leave out the directories the namespace names, or reach
    // them through `..`.
    strip(file)
        .or_else(|| strip(&std::path::absolute(file).ok()?))
        .or_else(|| strip(&file.canonicalize().ok()?))
}

/// The real name of a module's file if it differs from the import only in case,
/// which some file systems ignore.
fn other_case(file: &Path, module: &str) -> Option<String> {
    let wanted = file_named(module);
    let real = file.canonicalize().ok()?;
    let skipped = real
        .components()
        .count()
        .checked_sub(wanted.components().count())?;
    let real: PathBuf = real.components().skip(skipped).collect();
    let (real, wanted) = (real.to_str()?, wanted.to_str()?);
    let differs = real != wanted && real.to_lowercase() == wanted.to_lowercase();
    differs.then(|| real.to_string())
}
