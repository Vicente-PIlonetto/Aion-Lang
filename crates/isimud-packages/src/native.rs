//! Builds the C and Rust code of a project and its packages. Everything goes into the folder
//! `build` of the project, and what did not change is not built again.

use std::collections::hash_map::DefaultHasher;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;

use isimud_driver::json::Json;
use isimud_driver::{Kind, Profile, c_compiler, clang_identity, library};

use crate::resolve::{Resolved, Unit};

/// A C file to compile.
struct Job {
    source: PathBuf,
    object: PathBuf,
    include: Vec<PathBuf>,
}

impl Resolved {
    /// Builds the code in other languages, and returns what to link.
    pub fn build(&self, kind: Kind, profile: Profile) -> Result<Vec<OsString>, String> {
        self.check_trust()?;
        let out = whole(&self.units[0].folder)?.join("build");
        let mut links = Vec::new();
        let mut jobs = Vec::new();
        for unit in &self.units {
            jobs.extend(jobs_of(unit, &out.join("c"), kind, profile)?);
        }
        if !jobs.is_empty() {
            compile(&jobs, kind, profile)?;
        }
        links.extend(jobs.into_iter().map(|job| job.object.into_os_string()));
        for unit in &self.units {
            for path in &unit.manifest.crates {
                if matches!(kind, Kind::Bare(_)) {
                    return Err(format!(
                        "`{}` has Rust code, which cannot be built without an operating system yet",
                        unit.manifest.name
                    ));
                }
                links.push(build_crate(unit, path, &out.join("rust"), profile)?);
            }
        }
        // Linkers look for names in what comes after.
        for unit in &self.units {
            for name in &unit.manifest.c.libraries {
                links.extend(library(name)?);
            }
        }
        Ok(links)
    }

    /// Rust can run any code while it is built, so the project has to allow what it did not
    /// write.
    pub(crate) fn check_trust(&self) -> Result<(), String> {
        for unit in &self.units {
            let Some(checkout) = &unit.checkout else {
                continue;
            };
            if !unit.manifest.crates.is_empty() && !self.trusted.contains(checkout) {
                return Err(format!(
                    "`{}` has Rust code, which can run anything on this computer while it is \
                     built\nIf you trust {}, write `allow-build = true` next to its `git`, under \
                     `[dependencies]` of this project",
                    unit.manifest.name, unit.origin
                ));
            }
        }
        Ok(())
    }
}

fn whole(path: &Path) -> Result<PathBuf, String> {
    // The absolute form of an empty path does not exist.
    std::path::absolute(Path::new(".").join(path))
        .map_err(|e| format!("invalid path `{}`: {e}", path.display()))
}

fn jobs_of(unit: &Unit, out: &Path, kind: Kind, profile: Profile) -> Result<Vec<Job>, String> {
    let code = &unit.manifest.c;
    let folder = whole(&unit.folder)?;
    let include: Vec<_> = code.include.iter().map(|path| folder.join(path)).collect();
    if let Some(missing) = include.iter().find(|path| !path.is_dir()) {
        return Err(format!("there is no folder `{}`", missing.display()));
    }
    let mut sources = Vec::new();
    for pattern in &code.sources {
        for source in files(&folder, pattern)? {
            if !sources.contains(&source) {
                sources.push(source);
            }
        }
    }
    let (_, options) = c_compiler(kind, profile);
    let jobs = sources.into_iter().map(|source| {
        let mut hasher = DefaultHasher::new();
        (&source, &options).hash(&mut hasher);
        let stem = source.file_stem().unwrap_or_default().to_string_lossy();
        let object = out.join(format!("{stem}-{:016x}.o", hasher.finish()));
        Job {
            source,
            object,
            include: include.clone(),
        }
    });
    Ok(jobs.collect())
}

/// The files that a path leads to, where the name can have `*`.
fn files(folder: &Path, pattern: &str) -> Result<Vec<PathBuf>, String> {
    let nothing = || format!("`{pattern}` leads to no file");
    let path = folder.join(pattern);
    let name = path
        .file_name()
        .and_then(OsStr::to_str)
        .ok_or_else(nothing)?;
    let inside = path.parent().unwrap_or(folder);
    if inside.to_string_lossy().contains('*') {
        return Err(format!(
            "`{pattern}` can only have `*` in the name of the file"
        ));
    }
    let mut found = Vec::new();
    if name.contains('*') {
        for entry in inside.read_dir().map_err(|_| nothing())?.flatten() {
            let file = entry.path();
            let fits = |text: &str| matches(name, text) && !text.starts_with('.');
            if entry.file_name().to_str().is_some_and(fits) && file.is_file() {
                found.push(file);
            }
        }
        // Folders have no order.
        found.sort();
    } else if path.is_file() {
        found.push(path);
    }
    if found.is_empty() {
        return Err(nothing());
    }
    let is_known = |file: &PathBuf| {
        let extension = file.extension().and_then(OsStr::to_str);
        matches!(extension, Some("c" | "s" | "S"))
    };
    match found.iter().find(|file| !is_known(file)) {
        Some(other) => Err(format!(
            "`{}`: only C and assembly can be built, in files that end in `.c`, `.s` or `.S`",
            other.display()
        )),
        None => Ok(found),
    }
}

/// Whether a text fits a pattern, where `*` stands for anything.
fn matches(pattern: &str, text: &str) -> bool {
    let Some((start, rest)) = pattern.split_once('*') else {
        return pattern == text;
    };
    let Some(text) = text.strip_prefix(start) else {
        return false;
    };
    let mut ends = text.char_indices().map(|(at, _)| at).chain([text.len()]);
    ends.any(|at| matches(rest, &text[at..]))
}

/// Compiles the files that changed, several at once.
fn compile(jobs: &[Job], kind: Kind, profile: Profile) -> Result<(), String> {
    let (clang, options) = c_compiler(kind, profile);
    if let Some(folder) = jobs[0].object.parent() {
        fs::create_dir_all(folder)
            .map_err(|e| format!("cannot create `{}`: {e}", folder.display()))?;
    }
    let identity = clang_identity(&clang);
    let queue = Mutex::new(jobs.iter());
    let errors = Mutex::new(Vec::new());
    let workers = std::thread::available_parallelism().map_or(1, usize::from);
    std::thread::scope(|scope| {
        for _ in 0..workers.min(jobs.len()) {
            scope.spawn(|| {
                loop {
                    // The lock ends before the work starts.
                    let job = queue.lock().ok().and_then(|mut queue| queue.next());
                    let Some(job) = job else {
                        return;
                    };
                    if let Err(error) = job.compile(&clang, &options, identity) {
                        if let Ok(mut errors) = errors.lock() {
                            errors.push((&job.source, error));
                        }
                    }
                }
            });
        }
    });
    let mut errors = errors.into_inner().unwrap_or_default();
    errors.sort();
    if errors.is_empty() {
        return Ok(());
    }
    let errors: Vec<_> = errors.into_iter().map(|(_, error)| error).collect();
    Err(errors.join("\n"))
}

impl Job {
    /// `identity` stands for the compiler. Without one, everything is always compiled.
    fn compile(
        &self,
        clang: &OsStr,
        options: &[&str],
        identity: Option<u64>,
    ) -> Result<(), String> {
        // What clang wrote about the files that the last build read, and what they had.
        let (used, stamp) = (
            self.object.with_extension("d"),
            self.object.with_extension("stamp"),
        );
        let now = || {
            let files = files_used(&fs::read_to_string(&used).ok()?)?;
            self.stamp(&files, identity?)
        };
        if self.object.is_file()
            && now().is_some_and(|now| fs::read_to_string(&stamp).ok() == Some(now))
        {
            return Ok(());
        }
        // Another process can build the same project.
        let part = self
            .object
            .with_extension(format!("{}.part", std::process::id()));
        let mut command = Command::new(clang);
        command.args(options);
        for folder in &self.include {
            command.arg("-I").arg(folder);
        }
        let _ = fs::remove_file(&stamp);
        command
            .args(["-c", "-MD", "-MF"])
            .arg(&used)
            .arg("-o")
            .arg(&part)
            .arg(&self.source);
        let out = command.output().map_err(|e| {
            format!(
                "cannot run `{}`: {e}\nIsimud needs clang 18 or newer to build C. Install it, or \
                 set ISIMUD_CLANG to its path.",
                clang.to_string_lossy()
            )
        })?;
        if !out.status.success() {
            let _ = fs::remove_file(&part);
            return Err(format!(
                "clang could not build `{}`:\n{}",
                self.source.display(),
                String::from_utf8_lossy(&out.stderr).trim_end()
            ));
        }
        fs::rename(&part, &self.object)
            .map_err(|e| format!("cannot write `{}`: {e}", self.object.display()))?;
        if let Some(now) = now() {
            // Without it, the file is only compiled again.
            let _ = fs::write(&stamp, now);
        }
        Ok(())
    }

    /// Something that is only the same if no file changed.
    fn stamp(&self, files: &[PathBuf], identity: u64) -> Option<String> {
        let mut hasher = DefaultHasher::new();
        (identity, &self.include).hash(&mut hasher);
        for file in files {
            (file, fs::read(file).ok()?).hash(&mut hasher);
        }
        Some(format!("{:016x}", hasher.finish()))
    }
}

/// The files in what clang writes for `make`: `a.o: a.c b.h \`, over several lines.
fn files_used(text: &str) -> Option<Vec<PathBuf>> {
    // The first colon can be that of a drive.
    let (_, rest) = text.split_once(".part: ")?;
    let mut files = Vec::new();
    let mut file = String::new();
    let mut rest = rest.chars().peekable();
    while let Some(c) = rest.next() {
        match (c, rest.peek()) {
            ('\\', Some('\n')) => {}
            ('\\', Some('\r')) => {
                rest.next();
            }
            ('\\', Some(&next @ (' ' | '#'))) | ('$', Some(&next @ '$')) => {
                file.push(next);
                rest.next();
            }
            (' ' | '\n' | '\r', _) => {
                if !file.is_empty() {
                    files.push(PathBuf::from(std::mem::take(&mut file)));
                }
            }
            _ => file.push(c),
        }
    }
    if !file.is_empty() {
        files.push(PathBuf::from(file));
    }
    (!files.is_empty()).then_some(files)
}

/// Builds a crate as a static library, and returns the file.
fn build_crate(unit: &Unit, path: &str, out: &Path, profile: Profile) -> Result<OsString, String> {
    let folder = whole(&unit.folder)?.join(path);
    let name = &unit.manifest.name;
    if !folder.join("Cargo.toml").is_file() {
        return Err(format!(
            "there is no `{}`",
            folder.join("Cargo.toml").display()
        ));
    }
    let mut hasher = DefaultHasher::new();
    folder.hash(&mut hasher);
    let out = out.join(format!("{name}-{:016x}", hasher.finish()));
    let mut command = Command::new("cargo");
    command
        // Its folder can choose the version of Rust.
        .current_dir(&folder)
        .args(["rustc", "--quiet", "--lib", "--crate-type", "staticlib"])
        .args([
            "--message-format",
            "json-render-diagnostics",
            "--target-dir",
        ])
        .arg(&out);
    if profile.is_optimized() {
        command.arg("--release");
    }
    if unit.checkout.is_some() {
        // Builds what its authors tested, and writes nothing next to it.
        command.arg("--locked");
    }
    let done = command
        .stdin(Stdio::null())
        // Cargo says there what is wrong.
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| {
            format!(
                "cannot run Cargo, which the Rust code of `{name}` needs: {e}\nGet Rust from \
                 https://rustup.rs"
            )
        })?;
    if !done.status.success() {
        return Err(format!("Cargo could not build `{}`", folder.display()));
    }
    let text = String::from_utf8_lossy(&done.stdout);
    let library = text.lines().filter_map(library_in).last();
    library
        .map(OsString::from)
        .ok_or_else(|| format!("Cargo made no static library of `{}`", folder.display()))
}

/// The static library that a message of Cargo is about.
fn library_in(line: &str) -> Option<String> {
    let message = Json::parse(line)?;
    if message.get("reason").text() != Some("compiler-artifact") {
        return None;
    }
    let kinds = message.get("target").get("crate_types").list();
    let is_static = kinds.iter().any(|kind| kind.text() == Some("staticlib"));
    let mut files = message
        .get("filenames")
        .list()
        .iter()
        .filter_map(Json::text);
    let file = files.find(|file| file.ends_with(".a") || file.ends_with(".lib"))?;
    is_static.then(|| file.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_star_stands_for_anything() {
        for (pattern, text, fits) in [
            ("*.c", "a.c", true),
            ("*.c", "a.cpp", false),
            ("a*b*.c", "a1b2.c", true),
            ("a*b*.c", "a1.c", false),
            ("é*", "é", true),
            ("a.c", "a.c", true),
        ] {
            assert_eq!(matches(pattern, text), fits, "{pattern} {text}");
        }
    }

    #[test]
    fn the_files_of_a_build_are_found() {
        let paths = |files: &[&str]| Some(files.iter().map(PathBuf::from).collect());
        assert_eq!(
            files_used("/x/a.1.part: /y/a\\ b.c \\\n  /y/c$$.h \\\r\n  d\\#.h\n"),
            paths(&["/y/a b.c", "/y/c$.h", "d#.h"])
        );
        assert_eq!(
            files_used("C:\\x\\a.1.part: C:\\y\\a.c\r\n"),
            paths(&["C:\\y\\a.c"])
        );
        assert_eq!(files_used("nothing"), None);
    }
}
