//! Keeps the runtime compiled, as it is the same for every program and takes most of the time, and
//! the parts of large programs, most of which stay the same.

use std::collections::hash_map::DefaultHasher;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// What changes how clang compiles C, besides its options.
const VARIABLES: &[&str] = &[
    "CPATH",
    "C_INCLUDE_PATH",
    "CCC_OVERRIDE_OPTIONS",
    "INCLUDE",
    "MACOSX_DEPLOYMENT_TARGET",
    "SDKROOT",
];

/// Where the object file of `source`, compiled by `clang` with `options`, is kept. There is none
/// if the folder of the user is unknown or clang cannot be found.
pub fn place(clang: &OsStr, source: &str, options: &[&str]) -> Option<PathBuf> {
    place_as("runtime", clang, source, options)
}

/// The same for a part of a program.
pub fn unit(clang: &OsStr, ir: &str, options: &[&str]) -> Option<PathBuf> {
    place_as("unit", clang, ir, options)
}

fn place_as(kind: &str, clang: &OsStr, source: &str, options: &[&str]) -> Option<PathBuf> {
    let clang = identity(clang)?;
    // Twice, as different sources with the same number would be mistaken for each other.
    let number = |salt: u8| {
        let mut hasher = DefaultHasher::new();
        (salt, clang, source, options, env!("CARGO_PKG_VERSION")).hash(&mut hasher);
        hasher.finish()
    };
    let name = format!("{kind}-{:016x}{:016x}.o", number(0), number(1));
    Some(folder()?.join(name))
}

/// How many bytes the parts of programs can take.
const MOST_UNITS: u64 = 1 << 30;

/// Notes that a part of a program is still in use.
pub fn touch(place: &Path) {
    let file = fs::File::options().append(true).open(place);
    // Without it, the file is only deleted earlier.
    let _ = file.and_then(|file| file.set_modified(SystemTime::now()));
}

/// Where the linker keeps what it optimized, of which it deletes the oldest itself.
pub fn of_linker() -> Option<PathBuf> {
    Some(folder()?.join("linked"))
}

/// Another program that came with this clang, so that both understand each other.
pub fn next_to(clang: &OsStr, name: &str) -> Option<PathBuf> {
    let clang = find(clang)?.canonicalize().ok()?;
    let found = clang.with_file_name(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    found.is_file().then_some(found)
}

/// Deletes the parts of programs that were not used for the longest time, if there are too many.
pub fn clean() {
    let Some(files) = folder().and_then(|folder| fs::read_dir(folder).ok()) else {
        return;
    };
    let mut units = Vec::new();
    for file in files.flatten() {
        let is_unit = file.file_name().to_string_lossy().starts_with("unit-");
        if let Some(details) = file.metadata().ok().filter(|_| is_unit) {
            let used = details.modified().unwrap_or(SystemTime::UNIX_EPOCH);
            units.push((used, details.len(), file.path()));
        }
    }
    let mut total: u64 = units.iter().map(|(_, bytes, _)| bytes).sum();
    units.sort();
    for (_, bytes, path) in units {
        if total <= MOST_UNITS {
            break;
        }
        // Another program may have done it already.
        let _ = fs::remove_file(path);
        total -= bytes;
    }
}

/// A number that changes if clang, or what it takes from the system, does. There is none if
/// clang cannot be found.
pub fn identity(clang: &OsStr) -> Option<u64> {
    let clang = find(clang)?;
    let details = fs::metadata(&clang).ok()?;
    let mut hasher = DefaultHasher::new();
    // An update of clang changes its size or time.
    (&clang, details.len(), details.modified().ok()?).hash(&mut hasher);
    for name in VARIABLES {
        std::env::var_os(name).hash(&mut hasher);
    }
    Some(hasher.finish())
}

/// Keeps a finished file at a place of the cache. Others may do the same at the same time, so
/// it only gets its name when it is whole. Without room for it, it is compiled again next time.
pub fn keep(file: &Path, place: &Path) {
    let Some(folder) = place.parent() else {
        return;
    };
    let part = place.with_extension(format!("{}.part", std::process::id()));
    let is_kept = fs::create_dir_all(folder).is_ok()
        && fs::copy(file, &part).is_ok()
        && fs::rename(&part, place).is_ok();
    if !is_kept {
        let _ = fs::remove_file(&part);
    }
}

/// The folder for what can be made or downloaded again.
pub fn folder() -> Option<PathBuf> {
    let variable = |name| std::env::var_os(name).filter(|value: &OsString| !value.is_empty());
    if let Some(chosen) = variable("ISIMUD_CACHE") {
        return Some(PathBuf::from(chosen));
    }
    if cfg!(windows) {
        return Some(
            PathBuf::from(variable("LOCALAPPDATA")?)
                .join("isimud")
                .join("cache"),
        );
    }
    if cfg!(target_os = "macos") {
        return Some(PathBuf::from(variable("HOME")?).join("Library/Caches/isimud"));
    }
    let base = variable("XDG_CACHE_HOME").map(PathBuf::from);
    let base = base.or_else(|| Some(PathBuf::from(variable("HOME")?).join(".cache")))?;
    Some(base.join("isimud"))
}

/// The file of a program, with links followed.
pub fn find(program: &OsStr) -> Option<PathBuf> {
    let name = format!("{}{}", program.to_str()?, std::env::consts::EXE_SUFFIX);
    let paths = std::env::var_os("PATH")?;
    let found = std::env::split_paths(&paths).map(|folder| folder.join(&name));
    found
        .filter(|path| path.is_file())
        .find_map(|path| fs::canonicalize(path).ok())
}
