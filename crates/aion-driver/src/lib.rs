//! Runs the compilation pipeline and links native executables.

mod complete;
mod link;
mod load;

use std::fs;
use std::path::Path;

use aion_diagnostics::{Diagnostic, SourceFile};
use aion_sema::hir;

pub use aion_diagnostics::json_string;
pub use aion_sema::Completion;
pub use complete::complete;

/// Why a command failed, ready to show to the user.
#[derive(Debug)]
pub enum Error {
    /// The program has errors, in the order to show them.
    Program(Vec<Problem>),
    /// Something around the program failed: files, tools or the system.
    Environment(String),
}

/// An error in a program and the file it is in.
#[derive(Debug)]
pub struct Problem {
    source: SourceFile,
    diagnostic: Diagnostic,
}

impl Problem {
    /// The error as text for people.
    pub fn render(&self) -> String {
        self.diagnostic.render(&self.source)
    }

    /// The error as a JSON object, for tools.
    pub fn to_json(&self) -> String {
        self.diagnostic.to_json(&self.source)
    }
}

/// How to check a file.
#[derive(Debug, Default)]
pub struct CheckOptions {
    /// The text to check instead of what the file holds.
    pub text: Option<String>,
    /// Whether the file is not a program of its own, so it needs no `main`.
    pub is_module: bool,
}

/// Reports whether a file and those it imports are valid.
pub fn check(input: &Path, options: CheckOptions) -> Result<(), Error> {
    let load::Loaded { sources, modules } = load::load(input, options.text)?;
    let result = if options.is_module {
        aion_sema::check_library(&modules)
    } else {
        aion_sema::check(&modules).map(|_| ())
    };
    result.map_err(|diagnostics| load::program_error(diagnostics, &sources))
}

/// Compiles a source file to textual LLVM IR.
pub fn emit_llvm(input: &Path) -> Result<String, Error> {
    let (sources, program) = front_end(input)?;
    Ok(aion_codegen::generate(&program, &sources))
}

/// Compiles a source file to a native executable at `output`.
pub fn build(input: &Path, output: &Path) -> Result<(), Error> {
    let (sources, program) = front_end(input)?;
    let ir = aion_codegen::generate(&program, &sources);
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
    link::link(&ir, output, &link::TempDir::new()?)
}

/// Compiles a source file to a temporary executable, runs it and returns its
/// exit code. The program gets `args`.
pub fn run(input: &Path, args: &[String]) -> Result<i32, Error> {
    let ir = emit_llvm(input)?;
    let temp = link::TempDir::new()?;
    let program = temp
        .path()
        .join(format!("program{}", std::env::consts::EXE_SUFFIX));
    link::link(&ir, &program, &temp)?;
    let status = std::process::Command::new(&program)
        .args(args)
        .status()
        .map_err(|e| Error::Environment(format!("cannot run the compiled program: {e}")))?;
    Ok(exit_code(status))
}

/// Checking runs only if every file was parsed, so that one mistake does not
/// cause a trail of unrelated errors.
fn front_end(input: &Path) -> Result<(Vec<SourceFile>, hir::Program), Error> {
    let load::Loaded { sources, modules } = load::load(input, None)?;
    match aion_sema::check(&modules) {
        Ok(program) => Ok((sources, program)),
        Err(diagnostics) => Err(load::program_error(diagnostics, &sources)),
    }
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
