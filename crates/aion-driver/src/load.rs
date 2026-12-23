//! Finds and parses every file of a program, starting from its main file.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use aion_ast as ast;
use aion_ast::Level;
use aion_diagnostics::{Diagnostic, SourceFile};
use aion_lexer::TokenKind;
use aion_sema::Module;

use crate::{Error, Problem};

/// The modules of the standard library, which are part of the compiler.
pub const LIBRARY: [(&str, &str); 11] = [
    ("std.builtins", include_str!("../../../std/builtins.aion")),
    ("std.env", include_str!("../../../std/env.aion")),
    ("std.io", include_str!("../../../std/io.aion")),
    ("std.math", include_str!("../../../std/math.aion")),
    ("std.memory", include_str!("../../../std/memory.aion")),
    ("std.net", include_str!("../../../std/net.aion")),
    ("std.path", include_str!("../../../std/path.aion")),
    ("std.process", include_str!("../../../std/process.aion")),
    ("std.random", include_str!("../../../std/random.aion")),
    ("std.string", include_str!("../../../std/string.aion")),
    ("std.time", include_str!("../../../std/time.aion")),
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
}

/// Loads a program from its main file, whose text is `text` if given.
pub fn load(input: &Path, text: Option<String>) -> Result<Loaded, Error> {
    let text = text.map_or_else(|| read_main(input), Ok)?;
    let loader = load_all(input, text, false);
    if loader.diagnostics.is_empty() {
        Ok(loader.loaded)
    } else {
        Err(program_error(loader.diagnostics, &loader.loaded.sources))
    }
}

/// Loads what can be understood of a program that may have errors. Also returns the
/// directory import paths start from.
pub fn load_partly(input: &Path, text: String) -> (PathBuf, Vec<Module>) {
    let loader = load_all(input, text, true);
    (loader.root, loader.loaded.modules)
}

/// Reads the main file of a program.
pub fn read_main(input: &Path) -> Result<String, Error> {
    read(input).map_err(|problem| {
        Error::Environment(match problem {
            Unreadable::Io(e) => format!("cannot read `{}`: {e}", input.display()),
            Unreadable::NotUtf8 => format!("`{}` is not valid UTF-8", input.display()),
        })
    })
}

fn load_all(input: &Path, text: String, skips_errors: bool) -> Loader {
    let mut loader = Loader {
        skips_errors,
        root: PathBuf::new(),
        loaded: Loaded {
            sources: Vec::new(),
            modules: Vec::new(),
        },
        indices: HashMap::new(),
        uses_methods: HashSet::new(),
        uses_builtins: HashSet::new(),
        diagnostics: Vec::new(),
    };
    loader.add_main(input, text);

    let mut next = 0;
    while next < loader.loaded.modules.len() {
        let mut imports = loader.loaded.modules[next].program.imports.clone();
        imports.retain(|import| match loader.import(&import.path) {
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
            let index = loader.add_library(aion_sema::STRINGS);
            loader.loaded.modules[next].imports.push(index);
        }
        if loader.uses_builtins.contains(&next) {
            loader.add_library(aion_sema::BUILTINS);
        }
        next += 1;
    }
    loader
}

/// Pairs diagnostics, each with the index of its file, with those files, in the
/// order of the files.
pub fn program_error(mut diagnostics: Vec<(usize, Diagnostic)>, sources: &[SourceFile]) -> Error {
    diagnostics.sort_by_key(|(file, _)| *file);
    Error::Program(
        diagnostics
            .into_iter()
            .map(|(file, diagnostic)| Problem {
                source: sources[file].clone(),
                diagnostic,
            })
            .collect(),
    )
}

struct Loader {
    /// Whether to keep what is right in a file that has errors.
    skips_errors: bool,
    /// The directory import paths start from.
    root: PathBuf,
    loaded: Loaded,
    /// The index of each module by name.
    indices: HashMap<String, usize>,
    /// The high-level files that seem to call methods of strings.
    uses_methods: HashSet<usize>,
    /// The high-level files that seem to call built-in functions written in AION.
    uses_builtins: HashSet<usize>,
    diagnostics: Vec<(usize, Diagnostic)>,
}

impl Loader {
    fn add_main(&mut self, input: &Path, text: String) {
        let index = self.add(input, String::new(), text);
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
        self.root = root;
        self.loaded.modules[index].name.clone_from(&name);
        self.indices.insert(name, index);
    }

    /// The same for a module of the library that is there.
    fn add_library(&mut self, name: &'static str) -> usize {
        if let Some(index) = self.indices.get(name) {
            return *index;
        }
        let (name, text) = LIBRARY
            .iter()
            .find(|(known, _)| *known == name)
            .expect("it exists");
        self.add_known(name, text)
    }

    fn add_known(&mut self, name: &str, text: &str) -> usize {
        let file = PathBuf::from(format!("{}.aion", name.replace('.', "/")));
        let index = self.add(&file, name.to_string(), text.to_string());
        self.indices.insert(name.to_string(), index);
        index
    }

    /// Returns the index of a module, which is loaded if it was not yet.
    fn import(&mut self, path: &ast::Path) -> Result<usize, Diagnostic> {
        let name = path.to_string();
        if let Some(index) = self.indices.get(&name) {
            return Ok(*index);
        }
        if is_library(path) {
            let Some(&(name, text)) = LIBRARY
                .iter()
                .find(|(known, _)| *known == name && name != aion_sema::BUILTINS)
            else {
                let known: Vec<_> = LIBRARY
                    .iter()
                    .filter(|(name, _)| *name != aion_sema::BUILTINS)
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
        let file = self.root.join(file_of(path));
        let text = read(&file).map_err(|problem| match problem {
            Unreadable::Io(e) if e.kind() == ErrorKind::NotFound => {
                Diagnostic::error(path.span, format!("cannot find module `{name}`"))
                    .with_help(format!("expected it at `{}`", file.display()))
            }
            Unreadable::Io(e) => {
                Diagnostic::error(path.span, format!("cannot read `{}`: {e}", file.display()))
            }
            Unreadable::NotUtf8 => Diagnostic::error(
                path.span,
                format!("`{}` is not valid UTF-8", file.display()),
            ),
        })?;
        if let Some(actual) = other_case(&file, path) {
            return Err(Diagnostic::error(
                path.span,
                format!("module `{name}` does not match the case of `{actual}`"),
            )
            .with_help("some systems tell upper and lower case apart, so the names must agree"));
        }

        let index = self.add(&file, name.clone(), text);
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
        self.indices.insert(name, index);
        Ok(index)
    }

    /// Parses a file. If that fails, the module is left empty, so that the other
    /// files can still be parsed.
    fn add(&mut self, path: &Path, name: String, text: String) -> usize {
        let index = self.loaded.modules.len();
        let source = SourceFile::new(path.display().to_string(), text);
        let is_library = LIBRARY.iter().any(|(known, _)| *known == name);
        let program = if self.skips_errors && !is_library {
            let lexed = aion_lexer::lex(source.text());
            aion_parser::parse_partly(&lexed.tokens, lexed.level)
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
        self.loaded.sources.push(source);
        self.loaded.modules.push(Module {
            name,
            program,
            imports: Vec::new(),
        });
        index
    }
}

/// Whether a file is at the high level and has something like `text.upper()`,
/// `part in text` or `for letter in text`.
/// Whether a file is at the high level and has something like `max(a, b)` or `items[::2]`.
fn calls_builtins(text: &str) -> bool {
    let lexed = aion_lexer::lex(text);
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
                || aion_sema::BUILTIN_FUNCTIONS.contains(&name.as_str())
                               )
        })
}

fn calls_methods(text: &str) -> bool {
    let lexed = aion_lexer::lex(text);
    lexed.level == Level::High
        && lexed.tokens.windows(3).any(|tokens| {
            tokens[2].kind == TokenKind::In
                || tokens[2].kind == TokenKind::Ident("list".to_string())
                || matches!(
                    [&tokens[0].kind, &tokens[1].kind, &tokens[2].kind],
                    [TokenKind::Dot, TokenKind::Ident(name), TokenKind::LParen]
                        if aion_sema::STRING_METHODS.contains(&name.as_str())
                )
        })
}

/// Parsing runs only if lexing succeeded, so that one mistake does not cause a
/// trail of unrelated errors.
fn parse(source: &SourceFile, is_library: bool) -> Result<ast::Program, Vec<Diagnostic>> {
    let lexed = aion_lexer::lex(source.text());
    if !lexed.diagnostics.is_empty() {
        return Err(lexed.diagnostics);
    }
    if is_library {
        aion_parser::parse_library(&lexed.tokens, lexed.level)
    } else {
        aion_parser::parse(&lexed.tokens, lexed.level)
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

/// Where a module is, relative to the root: `a.b` is `a/b.aion`.
fn file_of(module: &ast::Path) -> PathBuf {
    let mut path: PathBuf = module.segments.iter().map(|name| &name.text).collect();
    path.set_extension("aion");
    path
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
fn other_case(file: &Path, module: &ast::Path) -> Option<String> {
    let wanted = file_of(module);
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
