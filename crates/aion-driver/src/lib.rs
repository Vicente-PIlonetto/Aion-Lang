//! Runs the compilation pipeline and links native executables.

mod link;

use std::fs;
use std::path::Path;

use aion_diagnostics::{Diagnostic, SourceFile};
use aion_sema::hir;

/// Why a command failed, ready to show to the user.
#[derive(Debug)]
pub enum Error {
    /// The program has errors. Each entry is a rendered diagnostic.
    Program(Vec<String>),
    /// Something around the program failed: files, tools or the system.
    Environment(String),
}

/// Reports whether a source file is a valid program.
pub fn check(input: &Path) -> Result<(), Error> {
    front_end(input).map(|_| ())
}

/// Compiles a source file to textual LLVM IR.
pub fn emit_llvm(input: &Path) -> Result<String, Error> {
    let (source, program) = front_end(input)?;
    Ok(aion_codegen::generate(&program, &source))
}

/// Compiles a source file to a native executable at `output`.
pub fn build(input: &Path, output: &Path) -> Result<(), Error> {
    let ir = emit_llvm(input)?;
    if is_same_file(input, output) {
        return Err(Error::Environment(format!(
            "output `{}` would overwrite the source file",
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
/// exit code.
pub fn run(input: &Path) -> Result<i32, Error> {
    let ir = emit_llvm(input)?;
    let temp = link::TempDir::new()?;
    let program = temp
        .path()
        .join(format!("program{}", std::env::consts::EXE_SUFFIX));
    link::link(&ir, &program, &temp)?;
    let status = std::process::Command::new(&program)
        .status()
        .map_err(|e| Error::Environment(format!("cannot run the compiled program: {e}")))?;
    Ok(exit_code(status))
}

fn front_end(input: &Path) -> Result<(SourceFile, hir::Program), Error> {
    let name = input.display().to_string();
    let bytes =
        fs::read(input).map_err(|e| Error::Environment(format!("cannot read `{name}`: {e}")))?;
    let text = String::from_utf8(bytes)
        .map_err(|_| Error::Environment(format!("`{name}` is not valid UTF-8")))?;
    let source = SourceFile::new(name, text);
    match analyze(&source) {
        Ok(program) => Ok((source, program)),
        Err(diagnostics) => Err(Error::Program(
            diagnostics.iter().map(|d| d.render(&source)).collect(),
        )),
    }
}

/// Each stage runs only if the previous one succeeded, so that one mistake
/// does not cause a trail of unrelated errors.
fn analyze(source: &SourceFile) -> Result<hir::Program, Vec<Diagnostic>> {
    let lexed = aion_lexer::lex(source.text());
    if !lexed.diagnostics.is_empty() {
        return Err(lexed.diagnostics);
    }
    aion_sema::check(&aion_parser::parse(&lexed.tokens)?)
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
