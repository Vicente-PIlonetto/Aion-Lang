//! Keeps the runtime compiled, as it is the same for every program and takes most of the time.

use std::collections::hash_map::DefaultHasher;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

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
    let mut hasher = DefaultHasher::new();
    identity(clang)?.hash(&mut hasher);
    (source, options, env!("CARGO_PKG_VERSION")).hash(&mut hasher);
    Some(folder()?.join(format!("runtime-{:016x}.o", hasher.finish())))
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
    if let Some(chosen) = variable("AION_CACHE") {
        return Some(PathBuf::from(chosen));
    }
    if cfg!(windows) {
        return Some(
            PathBuf::from(variable("LOCALAPPDATA")?)
                .join("aion")
                .join("cache"),
        );
    }
    if cfg!(target_os = "macos") {
        return Some(PathBuf::from(variable("HOME")?).join("Library/Caches/aion"));
    }
    let base = variable("XDG_CACHE_HOME").map(PathBuf::from);
    let base = base.or_else(|| Some(PathBuf::from(variable("HOME")?).join(".cache")))?;
    Some(base.join("aion"))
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
