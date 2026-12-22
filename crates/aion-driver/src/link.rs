use std::ffi::OsString;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::Error;

const RUNTIME: &str = include_str!("../../../runtime/aion_rt.c");

/// Compiles LLVM IR and the runtime to machine code and links them.
pub fn link(ir: &str, output: &Path, temp: &TempDir) -> Result<(), Error> {
    let program = temp.write("program.ll", ir)?;
    let runtime = temp.write("aion_rt.c", RUNTIME)?;

    let clang = std::env::var_os("AION_CLANG").unwrap_or_else(|| OsString::from("clang"));
    let mut command = Command::new(&clang);
    command
        // The module names no target, so clang fills in the host's.
        .arg("-Wno-override-module")
        .args([&program, &runtime])
        .arg("-o")
        // An absolute path cannot be mistaken for an option.
        .arg(std::path::absolute(output).map_err(|e| {
            Error::Environment(format!("invalid output path `{}`: {e}", output.display()))
        })?);
    // The remainder of two `float` values calls `fmod`, which Windows keeps in
    // its C library.
    if !cfg!(windows) {
        command.arg("-lm");
    }
    let result = command.output().map_err(|e| {
        Error::Environment(format!(
            "cannot run `{}`: {e}\nAION needs clang 15 or newer to produce executables. \
             Install it, or set AION_CLANG to its path.",
            clang.to_string_lossy()
        ))
    })?;
    if !result.status.success() {
        return Err(Error::Environment(format!(
            "clang could not produce `{}` ({}):\n{}",
            output.display(),
            result.status,
            String::from_utf8_lossy(&result.stderr).trim_end()
        )));
    }
    Ok(())
}

/// A new directory that is deleted when dropped.
pub struct TempDir(PathBuf);

impl TempDir {
    pub fn new() -> Result<Self, Error> {
        let base = std::env::temp_dir();
        let mut attempt = 0;
        loop {
            let path = base.join(format!("aion-{}-{attempt}", std::process::id()));
            match create_private_dir(&path) {
                Ok(()) => return Ok(Self(path)),
                // Left behind by a killed process, or not ours: never reuse it.
                Err(e) if e.kind() == ErrorKind::AlreadyExists && attempt < 1000 => attempt += 1,
                Err(e) => {
                    return Err(Error::Environment(format!(
                        "cannot create a temporary directory in `{}`: {e}",
                        base.display()
                    )));
                }
            }
        }
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    fn write(&self, name: &str, text: &str) -> Result<PathBuf, Error> {
        let path = self.0.join(name);
        fs::write(&path, text)
            .map_err(|e| Error::Environment(format!("cannot write `{}`: {e}", path.display())))?;
        Ok(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        // Nothing useful can be done about a failure here.
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Creates a directory other users cannot write to, since a program is run
/// from it.
#[cfg(unix)]
fn create_private_dir(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    fs::DirBuilder::new().mode(0o700).create(path)
}

#[cfg(not(unix))]
fn create_private_dir(path: &Path) -> io::Result<()> {
    fs::create_dir(path)
}
