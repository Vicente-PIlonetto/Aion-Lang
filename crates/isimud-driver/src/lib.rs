//! Runs the compilation pipeline and links native executables.

mod cache;
mod complete;
mod convert;
mod headers;
mod imports;
mod link;
mod load;
mod symbols;
mod testing;

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use isimud_diagnostics::{Diagnostic, Language, Severity, SourceFile};
use isimud_lexer::ReservedWords;
use isimud_sema::{Module, hir};

pub use cache::{folder as cache_folder, identity as clang_identity};
pub use complete::{complete, complete_with_imports, import_module, is_name, library_module};
pub use convert::convert;
pub use headers::{MADE as MADE_BY_BIND, bind};
pub use imports::{Imports, Package};
pub use isimud_ast::Level;
pub use isimud_codegen::Target;
pub use isimud_diagnostics::{json, json_string};
pub use isimud_format::{Edit, indent};
pub use isimud_sema::{Completion, Use};
pub use link::{Kind, Profile, Usage, c_compiler, library};
pub use load::{OpenFiles, whole_path};
pub use symbols::{Place, Symbol, Symbols, mentions, outline, symbols};
pub use testing::{TestResult, run_tests, test_names};

/// Why a command failed, ready to show to the user.
#[derive(Debug)]
pub enum Error {
    /// The program has errors, in the order to show them. Warnings can be among them.
    Program(Vec<Problem>),
    /// Something around the program failed: files, tools or the system.
    Environment(String),
}

/// Gets the warnings about a program before anything is built. An error stops that.
pub type Report<'a> = &'a mut dyn FnMut(Vec<Problem>) -> Result<(), Error>;

/// An error or warning in a program and the file it is in.
#[derive(Debug)]
pub struct Problem {
    source: SourceFile,
    diagnostic: Diagnostic,
}

impl Problem {
    /// The error as text for people.
    pub fn render(&self) -> String {
        self.translated().render(&self.source)
    }

    /// What is wrong, and how to put it right if that is known.
    pub fn message(&self) -> String {
        let error = self.translated();
        let (_, title) = error.titles();
        match error.help {
            Some(help) => format!("{}\n{title}: {help}", error.message),
            None => error.message,
        }
    }

    /// Whether it is about a name that would be right as that of a module.
    pub fn is_unknown_module(&self) -> bool {
        self.diagnostic.message.starts_with("unknown module `")
    }

    /// The error in the language of its file.
    fn translated(&self) -> Diagnostic {
        let mut error = self.diagnostic.clone();
        let (of_file, language) = language_of(self.source.text());
        if let Some(language) = language {
            error = error.in_language(language);
        }
        if let Some(language) = of_file {
            error.message = language.in_code(&error.message);
            error.help = error.help.map(|help| language.in_code(&help));
        }
        error
    }

    /// Whether the program can be built all the same.
    pub fn is_warning(&self) -> bool {
        self.diagnostic.severity == Severity::Warning
    }

    /// Where it is.
    pub fn place(&self) -> Place<'_> {
        Place {
            file: Path::new(self.source.name()),
            text: self.source.text(),
            start: self.diagnostic.span.start,
            end: self.diagnostic.span.end,
            is_library: false,
        }
    }

    /// The error as a JSON object, for tools.
    pub fn to_json(&self) -> String {
        self.translated().to_json(&self.source)
    }
}

/// The language of the reserved words of a file, and the one for messages about it: the same, or
/// else the one that `ISIMUD_LANGUAGE` names. They are in English without it.
fn language_of(text: &str) -> (Option<Language>, Option<Language>) {
    let of_file = isimud_lexer::lex(text).language;
    let chosen = || Language::from_tag(&std::env::var("ISIMUD_LANGUAGE").ok()?);
    (of_file, of_file.or_else(chosen))
}

/// A text of `messages.txt` in the language for messages about a file.
pub fn translate_for(text: &str, message: &str) -> String {
    let (_, language) = language_of(text);
    language.map_or_else(
        || message.to_string(),
        |language| isimud_diagnostics::translate(message, language),
    )
}

/// How to check a file.
#[derive(Debug, Default)]
pub struct CheckOptions {
    pub open: OpenFiles,
    pub imports: Imports,
    /// Whether the file is not a program of its own, so it needs no `main`.
    pub is_module: bool,
    /// The processor, if there is no operating system. Then it needs no `main` either.
    pub target: Option<Target>,
}

/// Checks a file and those it imports. Gives the warnings if they are valid.
pub fn check(input: &Path, options: CheckOptions) -> Result<Vec<Problem>, Error> {
    let loaded = load::load(input, &options.imports, &options.open)?;
    let kind = match options.target {
        Some(target) => Kind::Bare(target),
        None if options.is_module => Kind::Library,
        None => Kind::Program,
    };
    let program = check_modules(&loaded.modules, &loaded.sources, kind)?;
    check_memory(&program, &loaded)
}

/// The text of a file with the usual spaces and indentation, if that is not what it already
/// has. The file has to be free of errors of syntax.
pub fn format(input: &Path, open: &OpenFiles) -> Result<Option<String>, Error> {
    let text = open.read_main(input)?;
    load::parse_text(input, text.clone())?;
    let formatted = isimud_format::format(&text).ok_or_else(|| {
        Error::Environment(format!(
            "`{}` was not changed, as it would not say the same; this is a mistake of `isimud fmt`",
            input.display()
        ))
    })?;
    Ok((formatted != text).then_some(formatted))
}

/// Compiles a source file to textual LLVM IR.
pub fn emit_llvm(
    input: &Path,
    imports: &Imports,
    open: &OpenFiles,
    kind: Kind,
    report: Report,
) -> Result<String, Error> {
    let (load::Loaded { sources, .. }, program) = front_end(input, imports, open, kind, report)?;
    Ok(isimud_codegen::generate(
        &program,
        &sources,
        kind.target(),
        None,
    ))
}

/// What a program is made of, besides its main file.
#[derive(Debug, Clone, Default)]
pub struct Parts {
    pub imports: Imports,
    /// Object files, libraries and `-l` options for the linker, in this order.
    pub links: Vec<OsString>,
    pub usage: Usage,
}

/// Compiles a source file to a native executable at `output`, or to a shared library with
/// its `public extern "C"` functions.
pub fn build(
    input: &Path,
    parts: &Parts,
    output: &Path,
    kind: Kind,
    profile: Profile,
    report: Report,
) -> Result<(), Error> {
    let open = OpenFiles::default();
    let (loaded, program) = front_end(input, &parts.imports, &open, kind, report)?;
    let load::Loaded {
        sources, modules, ..
    } = loaded;
    if kind != Kind::Program && !program.functions.iter().any(|f| f.is_exported) {
        return Err(Error::Environment(format!(
            "`{}` has no `public extern \"C\" fn`, so nothing could start or call it",
            input.display()
        )));
    }
    let links = link::links(&modules, &sources, &parts.links)?;
    // An optimized program no longer follows its lines, and is what others get.
    let folder = match profile {
        Profile::Debug => std::env::current_dir().ok(),
        Profile::Release | Profile::Small => None,
    };
    let folder = folder.as_ref().map(|folder| folder.to_string_lossy());
    let size = unit_size(profile, &parts.usage);
    let ir = units(&program, &sources, kind, folder.as_deref(), size);
    prepare_output(output, &sources, &links)?;
    link::link(
        &ir,
        &links,
        &parts.usage,
        link::Settings {
            kind,
            profile,
            has_threads: program.has_threads(),
            has_debug: folder.is_some(),
        },
        output,
        &link::TempDir::new()?,
    )
}

/// Compiles a source file to the assembly of the processor.
pub fn assemble(
    input: &Path,
    imports: &Imports,
    output: &Path,
    kind: Kind,
    profile: Profile,
    report: Report,
) -> Result<(), Error> {
    let (loaded, program) = front_end(input, imports, &OpenFiles::default(), kind, report)?;
    let load::Loaded {
        sources, modules, ..
    } = loaded;
    let ir = isimud_codegen::generate(&program, &sources, kind.target(), None);
    prepare_output(output, &sources, &link::links(&modules, &sources, &[])?)?;
    let settings = link::Settings {
        kind,
        profile,
        has_threads: program.has_threads(),
        has_debug: false,
    };
    link::assemble(&ir, settings, output, &link::TempDir::new()?)
}

/// Makes the folder of what is built, which cannot be a file that it is made of.
fn prepare_output(output: &Path, sources: &[SourceFile], links: &[OsString]) -> Result<(), Error> {
    let is_link = |link: &OsString| is_same_file(Path::new(link), output);
    if links.iter().any(is_link) {
        return Err(Error::Environment(format!(
            "output `{}` would overwrite a file it is made of",
            output.display()
        )));
    }
    if sources
        .iter()
        .any(|source| is_same_file(Path::new(source.name()), output))
    {
        return Err(Error::Environment(format!(
            "output `{}` would overwrite a source file",
            output.display()
        )));
    }
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent).map_err(|e| {
            Error::Environment(format!("cannot create `{}`: {e}", parent.display()))
        })?;
    }
    Ok(())
}

/// How many bytes of LLVM IR are worth a clang of their own.
const UNIT: usize = 1 << 20;

fn units(
    program: &hir::Program,
    sources: &[SourceFile],
    kind: Kind,
    folder: Option<&str>,
    size: usize,
) -> Vec<String> {
    match kind {
        Kind::Bare(target) => vec![isimud_codegen::generate(program, sources, target, folder)],
        Kind::Program | Kind::Library => {
            isimud_codegen::generate_units(program, sources, folder, size)
        }
    }
}

fn unit_size(profile: Profile, usage: &Usage) -> usize {
    if !link::takes_units(profile, usage) {
        return usize::MAX;
    }
    // The tests also divide small programs.
    let chosen = std::env::var("ISIMUD_UNIT_SIZE").ok();
    chosen.and_then(|size| size.parse().ok()).unwrap_or(UNIT)
}

/// Compiles a source file to a temporary executable, runs it and returns its
/// exit code. The program gets `args`.
pub fn run(
    input: &Path,
    parts: &Parts,
    args: &[String],
    profile: Profile,
    report: Report,
) -> Result<i32, Error> {
    let open = OpenFiles::default();
    let (loaded, program) = front_end(input, &parts.imports, &open, Kind::Program, report)?;
    let load::Loaded {
        sources, modules, ..
    } = loaded;
    let links = link::links(&modules, &sources, &parts.links)?;
    let temp = link::TempDir::new()?;
    let program = temporary(&program, &links, &sources, profile, &temp)?;
    let status = std::process::Command::new(&program)
        .args(args)
        .status()
        .map_err(|e| Error::Environment(format!("cannot run the compiled program: {e}")))?;
    Ok(exit_code(status))
}

/// Runs a program and notes in the file `output` what it does most, for `Usage::Known`.
/// Returns its exit code.
pub fn note_usage(
    input: &Path,
    parts: &Parts,
    args: &[String],
    output: &Path,
    report: Report,
) -> Result<i32, Error> {
    let temp = link::TempDir::new()?;
    let notes = temp.path().join("usage");
    let parts = Parts {
        usage: Usage::Noted(notes.clone()),
        ..parts.clone()
    };
    let program = temp
        .path()
        .join(format!("program{}", std::env::consts::EXE_SUFFIX));
    let profile = Profile::Release;
    build(input, &parts, &program, Kind::Program, profile, report)?;
    let status = std::process::Command::new(&program)
        .args(args)
        .status()
        .map_err(|e| Error::Environment(format!("cannot run the compiled program: {e}")))?;
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent).map_err(|e| {
            Error::Environment(format!("cannot create `{}`: {e}", parent.display()))
        })?;
    }
    link::merge_usage(&notes, output)?;
    Ok(exit_code(status))
}

/// Makes the executable of a program in a temporary folder.
fn temporary(
    program: &hir::Program,
    links: &[OsString],
    sources: &[SourceFile],
    profile: Profile,
    temp: &link::TempDir,
) -> Result<PathBuf, Error> {
    let size = unit_size(profile, &Usage::Unknown);
    let ir = units(program, sources, Kind::Program, None, size);
    let settings = link::Settings {
        kind: Kind::Program,
        profile,
        has_threads: program.has_threads(),
        // It is deleted right afterwards.
        has_debug: false,
    };
    let path = temp
        .path()
        .join(format!("program{}", std::env::consts::EXE_SUFFIX));
    link::link(&ir, links, &Usage::Unknown, settings, &path, temp)?;
    Ok(path)
}

/// Checking runs only if every file was parsed, so that one mistake does not
/// cause a trail of unrelated errors.
fn front_end(
    input: &Path,
    imports: &Imports,
    open: &OpenFiles,
    kind: Kind,
    report: Report,
) -> Result<(load::Loaded, hir::Program), Error> {
    let loaded = load::load(input, imports, open)?;
    let program = check_modules(&loaded.modules, &loaded.sources, kind)?;
    report(check_memory(&program, &loaded)?)?;
    Ok((loaded, program))
}

/// Finds mistakes with memory in a program without other errors. Gives the warnings if there are
/// only those. Who builds a program cannot change its packages, so their warnings are left out.
fn check_memory(program: &hir::Program, loaded: &load::Loaded) -> Result<Vec<Problem>, Error> {
    let mut found = isimud_mir::check(program, &loaded.sources);
    let is_warning = |found: &Diagnostic| found.severity == Severity::Warning;
    found.retain(|(file, found)| loaded.is_own[*file] || !is_warning(found));
    let has_errors = !found.iter().all(|(_, found)| is_warning(found));
    let problems = load::problems(found, &loaded.sources);
    if has_errors {
        Err(Error::Program(problems))
    } else {
        Ok(problems)
    }
}

fn check_modules(
    modules: &[Module],
    sources: &[SourceFile],
    kind: Kind,
) -> Result<hir::Program, Error> {
    let without_main = |program| hir::Program {
        main: None,
        ..program
    };
    let checked = match kind {
        Kind::Program => isimud_sema::check(modules),
        // Who uses it has the `main`.
        Kind::Library => isimud_sema::check_library(modules).map(without_main),
        // The machine starts it at the function that the linker script or assembly names.
        Kind::Bare(_) => isimud_sema::check_library(modules).and_then(|program| {
            let errors = isimud_sema::check_bare(&program);
            if errors.is_empty() {
                Ok(without_main(program))
            } else {
                Err(errors)
            }
        }),
    };
    checked.map_err(|diagnostics| load::program_error(diagnostics, sources))
}

fn is_same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        // A file that does not exist yet is not the source.
        _ => false,
    }
}

#[cfg(unix)]
fn exit_code(status: std::process::ExitStatus) -> i32 {
    use std::os::unix::process::ExitStatusExt;
    // Shells report death by signal as 128 plus the signal number.
    status
        .code()
        .unwrap_or_else(|| 128 + status.signal().unwrap_or(0))
}

#[cfg(not(unix))]
fn exit_code(status: std::process::ExitStatus) -> i32 {
    status.code().unwrap_or(1)
}
