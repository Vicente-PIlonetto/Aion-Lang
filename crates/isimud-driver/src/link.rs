use std::collections::{BTreeMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{LazyLock, Mutex, PoisonError};
use std::thread;

use isimud_codegen::Target;
use isimud_diagnostics::{Diagnostic, SourceFile};
use isimud_sema::Module;

use crate::load::program_error;
use crate::{Error, cache};

/// The runtime, with the page of the windows of `std.vytra`.
static RUNTIME: LazyLock<String> = LazyLock::new(|| {
    let style = concat!(
        include_str!("../../../library/runtime/vytra/vytra.css"),
        include_str!("../../../library/runtime/vytra/page.css"),
    );
    let script = include_str!("../../../library/runtime/vytra/page.js");
    [
        "#define ISIMUD_RT_HAS_PAGE\n#line 1\n",
        include_str!("../../../library/runtime/isimud_rt.c"),
        &c_text("isimud_rt_vytra_style", style),
        &c_text("isimud_rt_vytra_script", script),
    ]
    .concat()
});

/// Declares a text in C, where clang 18 has no strings that go over several lines.
fn c_text(name: &str, text: &str) -> String {
    let mut declared = format!("\nconst char {name}[] =");
    for line in text.lines() {
        declared += "\n    \"";
        declared += &line.replace('\\', "\\\\").replace('"', "\\\"");
        declared += "\\n\"";
    }
    declared + ";\n"
}

const BARE_RUNTIME: &str = include_str!("../../../library/runtime/isimud_rt_bare.c");

/// What to make.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Program,
    /// A shared library, with the functions that C can call.
    Library,
    /// A program for a processor without an operating system, never `Target::Host`.
    Bare(Target),
}

impl Kind {
    pub(crate) fn target(self) -> Target {
        match self {
            Kind::Bare(target) => target,
            Kind::Program | Kind::Library => Target::Host,
        }
    }
}

/// How much time to take for the program to need less.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    Debug,
    Release,
    /// Optimized to take little room.
    Small,
}

impl Profile {
    pub fn is_optimized(self) -> bool {
        self != Profile::Debug
    }
}

/// What a program does most, to optimize that.
#[derive(Debug, Clone, Default)]
pub enum Usage {
    #[default]
    Unknown,
    /// The program notes it in this folder when it runs.
    Noted(PathBuf),
    /// It was noted in this file.
    Known(PathBuf),
}

/// What clang has to know about a program.
#[derive(Clone, Copy)]
pub struct Settings {
    pub kind: Kind,
    pub profile: Profile,
    pub has_threads: bool,
    /// Whether debuggers can follow the program.
    pub has_debug: bool,
}

/// The files and libraries that the `from` of the blocks `extern "C"` name, as clang takes
/// them. Paths start from the file with the block. After them come the `others`.
pub fn links(
    modules: &[Module],
    sources: &[SourceFile],
    others: &[OsString],
) -> Result<Vec<OsString>, Error> {
    let mut found: Vec<OsString> = Vec::new();
    // Two paths may lead to the same file, which can only be linked once.
    let mut known = HashSet::new();
    let mut errors = Vec::new();
    for (index, module) in modules.iter().enumerate() {
        let folder = Path::new(sources[index].name()).parent();
        let folder = folder.unwrap_or(Path::new(""));
        for link in &module.program.links {
            match argument(&link.name, folder) {
                Ok(None) => {}
                Ok(Some(argument)) => {
                    let real = fs::canonicalize(&argument);
                    if known.insert(real.map_or_else(|_| argument.clone(), Into::into)) {
                        found.push(argument);
                    }
                }
                Err(message) => errors.push((index, Diagnostic::error(link.span, message))),
            }
        }
    }
    if errors.is_empty() {
        found.extend(others.iter().cloned());
        Ok(found)
    } else {
        Err(program_error(errors, sources))
    }
}

fn argument(name: &str, folder: &Path) -> Result<Option<OsString>, String> {
    let extension = Path::new(name).extension().and_then(|e| e.to_str());
    let is_file = name.contains(['/', '\\'])
        || matches!(
            extension,
            Some("c" | "s" | "S" | "ld" | "o" | "obj" | "a" | "lib" | "so" | "dylib" | "dll")
        );
    if !is_file {
        return library(name);
    }
    let path = folder.join(name);
    // The compiler of Windows calls `libshapes.a` `shapes.lib`.
    let other = path
        .file_name()
        .and_then(|file| file.to_str()?.strip_prefix("lib")?.strip_suffix(".a"))
        .map(|stem| path.with_file_name(format!("{stem}.lib")));
    let path = match other {
        Some(other) if cfg!(windows) && !path.exists() => other,
        _ => path,
    };
    if !path.is_file() {
        return Err(format!("there is no file `{}`", path.display()));
    }
    // An absolute path cannot be mistaken for an option.
    let path = std::path::absolute(path).map_err(|e| format!("invalid path `{name}`: {e}"))?;
    Ok(Some(path.into_os_string()))
}

/// How the linker takes a library of the system. Nothing if it is part of another one there.
pub fn library(name: &str) -> Result<Option<OsString>, String> {
    let is_part = |c: char| c.is_ascii_alphanumeric() || "_-+.".contains(c);
    if !name.starts_with(|c: char| c.is_ascii_alphanumeric()) || !name.chars().all(is_part) {
        return Err(format!("`{name}` is not the name of a library"));
    }
    // On Windows the functions of `m` are in the C library, and there is no `m.lib`.
    let is_included = cfg!(windows) && name == "m";
    Ok((!is_included).then(|| format!("-l{name}").into()))
}

/// The C compiler, and the options for the C files that are linked with a program.
pub fn c_compiler(kind: Kind, profile: Profile) -> (OsString, Vec<&'static str>) {
    let mut options = compile_options(Settings {
        kind,
        profile,
        has_threads: false,
        has_debug: false,
    });
    // Those for the linker would only cause warnings.
    options.retain(|option| !option.starts_with("-Wl,") && *option != "-fuse-ld=lld");
    if profile == Profile::Debug {
        options.push("-g");
    }
    (clang(), options)
}

/// The clang to use.
pub fn clang() -> OsString {
    if let Some(chosen) = std::env::var_os("ISIMUD_CLANG") {
        return chosen;
    }
    let clang = OsString::from("clang");
    if cfg!(windows) && cache::find(&clang).is_none() {
        // The installer of LLVM does not add this folder to `PATH`.
        let programs = std::env::var_os("ProgramFiles").map(PathBuf::from);
        let installed = programs.map(|folder| folder.join("LLVM\\bin\\clang").into_os_string());
        if let Some(installed) = installed.filter(|clang| cache::find(clang).is_some()) {
            return installed;
        }
    }
    clang
}

/// Compiles the units of a program, the runtime and the C files in `links` to machine code and
/// links them.
pub fn link(
    units: &[String],
    links: &[OsString],
    usage: &Usage,
    settings: Settings,
    output: &Path,
    temp: &TempDir,
) -> Result<(), Error> {
    let kind = settings.kind;
    let target = kind.target();
    let clang = clang();
    let mut options = compile_options(settings);
    let is_release = settings.profile.is_optimized();
    let is_joined = target == Target::Host && is_release && units.len() == 1;
    if is_release && units.len() > 1 {
        // The linker optimizes across the units, several at the same time.
        options.push("-flto=thin");
    }
    let runtime = if target == Target::Host {
        compiled_runtime(&clang, &options, is_joined, temp)?
    } else {
        temp.write("isimud_rt.c", BARE_RUNTIME)?
    };
    let programs = match units {
        [only] => vec![temp.write("program.ll", only)?],
        _ => compiled_units(&clang, units, &options, settings.has_debug, temp)?,
    };

    let mut command = Command::new(&clang);
    command
        .args(&options)
        // The module names no target, so clang fills in the host's.
        .arg("-Wno-override-module")
        .args(&programs)
        .arg("-o")
        // An absolute path cannot be mistaken for an option.
        .arg(std::path::absolute(output).map_err(|e| {
            Error::Environment(format!("invalid output path `{}`: {e}", output.display()))
        })?);
    if is_joined {
        // Takes what the program needs of it, before optimizing both as one. Other ways to do
        // so need a linker that knows LLVM.
        command.args(["-Xclang", "-mlink-builtin-bitcode", "-Xclang"]);
    }
    command.arg(&runtime);
    if settings.has_debug {
        command.arg("-g");
    }
    if is_release && units.len() > 1 {
        if let Some(linker) = linker_for_units(&clang) {
            command.arg(joined("--ld-path=", &linker));
        }
        if let Some(cache) = cache::of_linker() {
            command.arg(joined("-Wl,--thinlto-cache-dir=", &cache));
            command.arg("-Wl,--thinlto-cache-policy=cache_size_bytes=1g");
        }
    }
    match usage {
        Usage::Unknown => {}
        Usage::Noted(folder) => {
            command.arg(joined("-fprofile-generate=", folder));
            if settings.has_threads {
                command.arg("-fprofile-update=atomic");
            }
        }
        Usage::Known(file) => {
            command.arg(joined("-fprofile-use=", file));
        }
    }
    // After what uses them, as linkers look for names in that order.
    for link in links {
        // Says where in memory each part goes.
        if Path::new(link).extension().is_some_and(|e| e == "ld") {
            command.arg("-T");
        }
        command.arg(link);
    }
    if target != Target::Host {
        return finish(command, &clang, output);
    }
    // Leaves out the functions of the runtime that the program does not use.
    if cfg!(target_os = "macos") {
        command.args(["-Wl,-dead_strip", "-Wl,-dead_strip_dylibs"]);
        // Encrypt connections.
        command.args(["-framework", "Security", "-framework", "CoreFoundation"]);
    } else if !cfg!(windows) {
        command.arg("-Wl,--gc-sections");
        if settings.profile == Profile::Small {
            // Without the names of functions.
            command.arg("-Wl,--strip-all");
        }
    }
    if kind == Kind::Library {
        command.arg("-shared");
    }
    if cfg!(windows)
        && links
            .iter()
            .any(|link| !link.to_string_lossy().starts_with("-l"))
    {
        // What the standard library of Rust uses there.
        command.args(["-lntdll", "-luserenv", "-lws2_32", "-ldbghelp"]);
    }
    // The remainder of two `float` values calls `fmod`, which Windows keeps in
    // its C library.
    if !cfg!(windows) {
        command.arg("-lm");
    }
    // Loads OpenSSL. Newer versions of glibc have it in the C library.
    if cfg!(target_os = "linux") {
        command.arg("-ldl");
    }
    finish(command, &clang, output)
}

/// How clang compiles the program, the runtime and the C files of the program.
fn compile_options(settings: Settings) -> Vec<&'static str> {
    let mut options = Vec::new();
    match settings.profile {
        Profile::Debug => {}
        Profile::Release => options.push("-O2"),
        Profile::Small => options.push("-Oz"),
    }
    let target = settings.kind.target();
    if target != Target::Host {
        options.extend(bare_options(target));
        return options;
    }
    // Only a program with threads pays for them.
    if settings.has_threads {
        options.push("-DISIMUD_RT_THREADS");
        if !cfg!(windows) {
            options.push("-pthread");
        }
    }
    options.extend(["-ffunction-sections", "-fdata-sections"]);
    if settings.kind == Kind::Library && !cfg!(windows) {
        // The names of the runtime are not for others.
        options.extend(["-fPIC", "-fvisibility=hidden"]);
    }
    options
}

/// Whether a program can be compiled in units. Those of an optimized one need a linker that
/// optimizes across them, or it would be slower.
pub fn takes_units(profile: Profile, usage: &Usage) -> bool {
    match usage {
        Usage::Unknown => !profile.is_optimized() || linker_for_units(&clang()).is_some(),
        Usage::Noted(_) | Usage::Known(_) => false,
    }
}

fn linker_for_units(clang: &OsStr) -> Option<PathBuf> {
    let is_known = cfg!(target_os = "linux");
    is_known.then(|| cache::next_to(clang, "ld.lld")).flatten()
}

/// Makes one file of what a program noted in a folder.
pub fn merge_usage(folder: &Path, output: &Path) -> Result<(), Error> {
    let name = "llvm-profdata";
    let mut command = match cache::next_to(&clang(), name) {
        Some(found) => Command::new(found),
        None if cfg!(target_os = "macos") => {
            let mut command = Command::new("xcrun");
            command.arg(name);
            command
        }
        None => Command::new(name),
    };
    let result = command
        .args(["merge", "-o"])
        .arg(output)
        .arg(folder)
        .output();
    let problem = match result {
        Ok(result) if result.status.success() => return Ok(()),
        Ok(result) => String::from_utf8_lossy(&result.stderr)
            .trim_end()
            .to_string(),
        Err(e) => e.to_string(),
    };
    Err(Error::Environment(format!(
        "`{name}`, which comes with LLVM, could not write `{}`: {problem}",
        output.display()
    )))
}

fn joined(option: &str, path: &Path) -> OsString {
    let mut argument = OsString::from(option);
    argument.push(path);
    argument
}

/// The object file of each unit. Those that did not change are kept from the last time.
fn compiled_units(
    clang: &OsString,
    units: &[String],
    options: &[&str],
    has_debug: bool,
    temp: &TempDir,
) -> Result<Vec<PathBuf>, Error> {
    let mut options = options.to_vec();
    if has_debug {
        options.push("-g");
    }
    let compile = |index: usize| {
        let place = match std::env::var_os("ISIMUD_CLANG") {
            None => cache::unit(clang, &units[index], &options),
            Some(_) => None,
        };
        if let Some(place) = place.as_ref().filter(|place| place.is_file()) {
            cache::touch(place);
            return Ok(place.clone());
        }
        let source = temp.write(&format!("unit{index}.ll"), &units[index])?;
        let object = temp.path().join(format!("unit{index}.o"));
        let mut command = Command::new(clang);
        command
            .args(&options)
            .args(["-Wno-override-module", "-c"])
            .arg(source)
            .arg("-o")
            .arg(&object);
        finish(command, clang, &object)?;
        if let Some(place) = place {
            cache::keep(&object, &place);
        }
        Ok(object)
    };
    let next = AtomicUsize::new(0);
    let results = Mutex::new(BTreeMap::new());
    let count = thread::available_parallelism().map_or(1, usize::from);
    thread::scope(|scope| {
        for _ in 0..count.min(units.len()) {
            scope.spawn(|| {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    if index >= units.len() {
                        break;
                    }
                    let result = compile(index);
                    let mut results = results.lock().unwrap_or_else(PoisonError::into_inner);
                    results.insert(index, result);
                }
            });
        }
    });
    cache::clean();
    let results = results.into_inner().unwrap_or_else(PoisonError::into_inner);
    results.into_values().collect()
}

/// Writes a program as the assembly of the processor, without the runtime.
pub fn assemble(ir: &str, settings: Settings, output: &Path, temp: &TempDir) -> Result<(), Error> {
    let source = temp.write("program.ll", ir)?;
    let (clang, options) = c_compiler(settings.kind, settings.profile);
    let mut command = Command::new(&clang);
    command
        .args(options.iter().filter(|option| **option != "-g"))
        .args(["-Wno-override-module", "-Wno-unused-command-line-argument"])
        .arg("-S")
        .arg(source)
        .arg("-o")
        .arg(std::path::absolute(output).map_err(|e| {
            Error::Environment(format!("invalid output path `{}`: {e}", output.display()))
        })?);
    finish(command, &clang, output)
}

/// The runtime as an object file, or as the bitcode of LLVM, compiled only the first time.
fn compiled_runtime(
    clang: &OsString,
    options: &[&str],
    is_bitcode: bool,
    temp: &TempDir,
) -> Result<PathBuf, Error> {
    // Any other clang could be a script that does something else each time.
    let place = match std::env::var_os("ISIMUD_CLANG") {
        None => cache::place(clang, &RUNTIME, options),
        Some(_) => None,
    };
    if let Some(place) = place.as_ref().filter(|place| place.is_file()) {
        return Ok(place.clone());
    }
    let source = temp.write("isimud_rt.c", &RUNTIME)?;
    let object = temp.path().join("isimud_rt.o");
    let mut command = Command::new(clang);
    if is_bitcode {
        command.arg("-emit-llvm");
    }
    command
        .args(options)
        .arg("-c")
        .arg(source)
        .arg("-o")
        .arg(&object);
    finish(command, clang, &object)?;
    if let Some(place) = place {
        cache::keep(&object, &place);
    }
    Ok(object)
}

/// How clang compiles and links without an operating system. The rules of Linux are those that
/// loaders expect, but nothing of it is used.
fn bare_options(target: Target) -> Vec<&'static str> {
    let triple = match target {
        Target::BareAarch64 => "--target=aarch64-unknown-linux-gnu",
        _ => "--target=x86_64-unknown-linux-gnu",
    };
    let mut options = vec![
        triple,
        "-ffreestanding",
        "-nostdlib",
        "-static",
        "-fno-pic",
        "-fuse-ld=lld",
        "-fno-stack-protector",
        "-fno-asynchronous-unwind-tables",
        "-mgeneral-regs-only",
        "-Wl,-z,max-page-size=4096",
        "-Wl,--build-id=none",
    ];
    match target {
        Target::BareAarch64 => options.extend(["-mstrict-align", "-mno-outline-atomics"]),
        _ => options.push("-mno-red-zone"),
    }
    options
}

pub fn no_clang(clang: &OsStr, error: &io::Error) -> Error {
    Error::Environment(format!(
        "cannot run `{}`: {error}\nIsimud needs clang 18 or newer to produce executables. \
         Install it, or set ISIMUD_CLANG to its path.",
        clang.to_string_lossy()
    ))
}

fn finish(mut command: Command, clang: &OsString, output: &Path) -> Result<(), Error> {
    let result = command.output().map_err(|e| no_clang(clang, &e))?;
    if !result.status.success() {
        // What the runtime says in an `#error`.
        if String::from_utf8_lossy(&result.stderr).contains("\"Isimud needs clang 18 or newer\"") {
            return Err(Error::Environment(format!(
                "`{}` is too old: Isimud needs clang 18 or newer. \
                 Install one, or set ISIMUD_CLANG to its path.",
                clang.to_string_lossy()
            )));
        }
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
            let path = base.join(format!("isimud-{}-{attempt}", std::process::id()));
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

    pub fn write(&self, name: &str, text: &str) -> Result<PathBuf, Error> {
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
