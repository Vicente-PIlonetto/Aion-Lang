//! `isimud debug`: a program in gdb, which gets a script that knows the values of Isimud.

use std::io::ErrorKind;
use std::path::Path;
use std::process::{Command, ExitCode};

/// Shows strings, lists and maps with what is in them.
pub const SCRIPT: &str = include_str!("../../../library/debugger/gdb.py");

/// Starts gdb for a program that was built.
pub fn start(program: &Path, args: &[String]) -> Result<ExitCode, String> {
    if !cfg!(target_os = "linux") {
        // On Windows it cannot read what the linker writes, and it does not run on new Macs.
        return Err(format!(
            "`isimud debug` uses gdb, which only works for Isimud on Linux; \
             open `{}` in another debugger",
            program.display()
        ));
    }
    let script = program.with_extension("gdb.py");
    std::fs::write(&script, SCRIPT)
        .map_err(|e| format!("cannot write `{}`: {e}", script.display()))?;
    let mut gdb = Command::new("gdb");
    gdb.arg("-q").arg("-x").arg(&script);
    gdb.arg("--args").arg(program).args(args);
    Err(match run(&mut gdb) {
        Ok(code) => return Ok(code),
        Err(e) if e.kind() == ErrorKind::NotFound => format!(
            "`isimud debug` needs gdb, which is not installed; other debuggers can open `{}`",
            program.display()
        ),
        Err(e) => format!("cannot start gdb: {e}"),
    })
}

/// Becomes gdb, so that Ctrl+C only stops the program in it.
#[cfg(unix)]
fn run(command: &mut Command) -> std::io::Result<ExitCode> {
    use std::os::unix::process::CommandExt;
    Err(command.exec())
}

#[cfg(not(unix))]
fn run(command: &mut Command) -> std::io::Result<ExitCode> {
    let status = command.status()?;
    Ok(if status.success() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
