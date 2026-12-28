//! The commands for projects, which are folders with an `isimud.toml`.

use std::collections::HashMap;
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};

use isimud_driver::{Error, Imports, Kind, Parts, Profile};
use isimud_packages::{Addition, FILE, MAIN, Mode, Project, Resolved, check_name, resolve};

const LIB: &str = "src/lib.imud";

const HIGH: &str = "println(\"Hello, Isimud!\")\n";
const HIGH_LIBRARY: &str = "\
public fn add(a: int, b: int) -> int:
    return a + b

fn test_add():
    assert(add(1, 2) == 3)
";
const BRACES_LIBRARY: &str = "
public fn i64 add(a: i64, b: i64) {
    return a + b;
}

fn test_add() {
    assert(add(1, 2) == 3);
}
";
const BRACES: &str = "\nfn main() {\n    println(\"Hello, Isimud!\")\n}\n";

/// What `isimud init` and `isimud new` were asked for.
pub struct Plan {
    pub folder: PathBuf,
    /// Whether the folder has to be a new one.
    pub is_new: bool,
    pub name: Option<String>,
    pub level: String,
    /// Whether it is for other projects to import.
    pub is_library: bool,
    pub uses_git: bool,
}

/// The project that a file belongs to, as one of its source files or tests.
fn project_of(file: &Path) -> Result<Option<Project>, String> {
    let file = std::path::absolute(file).map_err(|e| format!("invalid path: {e}"))?;
    let Some(folder) = file.parent() else {
        return Ok(None);
    };
    let found = Project::find(folder)?;
    Ok(found.filter(|project| {
        [project.source(), project.tests()].iter().any(|folder| {
            // The absolute form of an empty path does not exist.
            let folder = std::path::absolute(Path::new(".").join(folder));
            folder.is_ok_and(|folder| file.starts_with(folder))
        })
    }))
}

/// Where the imports of a file start.
#[derive(Clone, Copy, PartialEq)]
pub enum Start {
    /// In its folder, or where its namespace says.
    File,
    /// In the source folder of its project, if it has one.
    Project,
}

/// What a file can import, and what to link with it. What its project needs is downloaded and
/// built first.
pub fn parts(file: &Path, start: Start, kind: Kind, profile: Profile) -> Result<Parts, Error> {
    let find = || {
        let Some((project, resolved)) = resolved(file)? else {
            return Ok(Parts::default());
        };
        resolved.install(false)?;
        Ok(Parts {
            imports: resolved.imports((start == Start::Project).then(|| project.source())),
            links: resolved.build(kind, profile)?,
            usage: isimud_driver::Usage::Unknown,
        })
    };
    find().map_err(Error::Environment)
}

/// The parts of several files, made once for each project.
#[derive(Default)]
pub struct KnownParts(HashMap<PathBuf, Parts>);

impl KnownParts {
    pub fn of(&mut self, file: &Path, profile: Profile) -> Result<Parts, Error> {
        let project = project_of(file).map_err(Error::Environment)?;
        // An empty path stands for the project of the current folder.
        let Some(root) = project.map(|project| project.root) else {
            return Ok(Parts::default());
        };
        if let Some(known) = self.0.get(&root) {
            return Ok(known.clone());
        }
        let found = parts(file, Start::Project, Kind::Program, profile)?;
        self.0.insert(root, found.clone());
        Ok(found)
    }
}

/// The same as `parts`, without building anything.
pub fn imports(file: &Path, start: Start) -> Result<Imports, Error> {
    let found = resolved(file).map_err(Error::Environment)?;
    Ok(found.map_or_else(Imports::default, |(project, resolved)| {
        resolved.imports((start == Start::Project).then(|| project.source()))
    }))
}

fn resolved(file: &Path) -> Result<Option<(Project, Resolved)>, String> {
    let Some(project) = project_of(file)? else {
        return Ok(None);
    };
    let resolved = resolve(&project, Mode::Fetch)?;
    resolved.save()?;
    Ok(Some((project, resolved)))
}

/// What a file can import, for editors. Nothing is downloaded or written, and what is wrong
/// with a project is told when it is used.
pub fn imports_now(file: &Path) -> Imports {
    let find = || {
        let mut project = project_of(file).ok()??;
        // Editors want whole paths.
        project.root = std::path::absolute(Path::new(".").join(&project.root)).ok()?;
        let resolved = resolve(&project, Mode::Offline).ok()?;
        let mut imports = resolved.imports(Some(project.source()));
        // `app/../shapes` would be another file than `shapes` for them.
        for package in &mut imports.packages {
            package.root = without_steps_back(&package.root);
            package.lib = package.lib.as_deref().map(without_steps_back);
        }
        Some(imports)
    };
    find().unwrap_or_default()
}

fn without_steps_back(path: &Path) -> PathBuf {
    let mut found = PathBuf::new();
    for part in path.components() {
        if part == Component::ParentDir {
            found.pop();
        } else {
            found.push(part);
        }
    }
    found
}

/// The source files and tests of the project that a file belongs to. Empty if there is no
/// project, or if its folders cannot be read.
pub fn files_for(file: &Path) -> Vec<PathBuf> {
    let project = std::path::absolute(file)
        .ok()
        .and_then(|file| Project::find(file.parent()?).ok()?);
    let Some(project) = project else {
        return Vec::new();
    };
    let mut paths = vec![project.source(), project.tests()];
    paths.retain(|path| path.as_os_str().is_empty() || path.exists());
    let found = crate::files::find(&paths).unwrap_or_default();
    found.into_iter().collect()
}

/// Finds the project of the current folder, which can be inside it.
pub fn find() -> Result<Option<Project>, String> {
    let here = std::env::current_dir().map_err(|e| format!("cannot find this folder: {e}"))?;
    Project::find(&here)
}

/// The same for commands that are only for projects.
fn current() -> Result<Project, String> {
    find()?.ok_or_else(|| "this folder is not in a project; `isimud init` makes one".to_string())
}

pub fn add(wanted: Addition) -> Result<String, String> {
    isimud_packages::add(&current()?, wanted)
}

pub fn remove(name: &str) -> Result<String, String> {
    isimud_packages::remove(&current()?, name)
}

/// Downloads the packages, and looks for newer ones if asked to.
pub fn fetch(updates: bool) -> Result<String, String> {
    let mode = if updates { Mode::Update } else { Mode::Fetch };
    let resolved = resolve(&current()?, mode)?;
    resolved.save()?;
    resolved.install(updates)?;
    let text = resolved.describe()?;
    Ok(if text.is_empty() {
        "This project uses no packages.\n".to_string()
    } else {
        text
    })
}

/// Deletes all that was built.
pub fn clean() -> Result<String, String> {
    let folder = current()?.build();
    let failed = |e| format!("cannot delete `{}`: {e}", folder.display());
    match fs::symlink_metadata(&folder) {
        Err(e) if e.kind() == ErrorKind::NotFound => {
            Ok("There is nothing to delete.\n".to_string())
        }
        Err(e) => Err(failed(e)),
        // What a link leads to belongs to someone else.
        Ok(found) if !found.is_dir() => Err(format!("`{}` is not a folder", folder.display())),
        Ok(_) => {
            fs::remove_dir_all(&folder).map_err(failed)?;
            Ok(format!("Deleted `{}`.\n", folder.display()))
        }
    }
}

/// Makes a project and returns what to tell about it. Never changes a file that is there,
/// except to add a line to `.gitignore`.
pub fn create(plan: &Plan) -> Result<String, String> {
    let folder = &plan.folder;
    let failed = |what: &str, path: &Path, e: std::io::Error| {
        format!("cannot {what} `{}`: {e}", path.display())
    };
    if plan.is_new && folder.exists() {
        return Err(format!(
            "`{}` already exists; run `isimud init` inside it instead",
            folder.display()
        ));
    }
    let file = folder.join(FILE);
    if file.exists() {
        return Err(format!("`{}` already exists", file.display()));
    }
    // All that can be wrong is found before anything is written.
    let name = match &plan.name {
        Some(name) => name.clone(),
        None => name_of(folder)?,
    };
    check_name(&name).map_err(|e| format!("{e}. Choose one with `--name`"))?;

    fs::create_dir_all(folder).map_err(|e| failed("create", folder, e))?;
    let mut done = String::new();
    // A program that is there already becomes the one of the project.
    let (key, places) = if plan.is_library {
        ("lib", [LIB, "lib.imud"])
    } else {
        ("main", [MAIN, "main.imud"])
    };
    let found = places.into_iter().find(|main| folder.join(main).exists());
    let main = found.unwrap_or(places[0]);
    if found.is_some() {
        done += &format!("Kept    {main}\n");
    } else {
        let path = folder.join(main);
        fs::create_dir_all(folder.join("src")).map_err(|e| failed("create", &path, e))?;
        let (high, braces) = if plan.is_library {
            (HIGH_LIBRARY, BRACES_LIBRARY)
        } else {
            (HIGH, BRACES)
        };
        let text = if plan.level == "high" {
            high.to_string()
        } else {
            format!("levelDefine: {}\n{braces}", plan.level)
        };
        write_new(&path, &text).map_err(|e| failed("write", &path, e))?;
        done += &format!("Created {main}\n");
    }

    let ignored = folder.join(".gitignore");
    let old = match fs::read_to_string(&ignored) {
        Ok(text) => text,
        Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
        Err(e) => return Err(failed("read", &ignored, e)),
    };
    let is_there = |line: &str| line.trim().trim_matches('/') == "build";
    if !old.lines().any(is_there) {
        let gap = if old.is_empty() || old.ends_with('\n') {
            ""
        } else {
            "\n"
        };
        fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&ignored)
            .and_then(|mut file| file.write_all(format!("{gap}/build/\n").as_bytes()))
            .map_err(|e| failed("write", &ignored, e))?;
        let what = if old.is_empty() { "Created" } else { "Changed" };
        done += &format!("{what} .gitignore\n");
    }

    if plan.uses_git && !is_in_repository(folder) && git(folder, &["init"]) {
        done += "Started a Git repository\n";
    }

    // Last, so that a project that could not be finished can be tried again.
    let text = format!("[package]\nname = \"{name}\"\n{key} = \"{main}\"\n");
    write_new(&file, &text).map_err(|e| failed("write", &file, e))?;
    done += &format!("Created {FILE}\n\nThe project `{name}` is ready. ");
    let command = if plan.is_library { "test" } else { "run" };
    done += &if folder == Path::new(".") {
        format!("Try: isimud {command}\n")
    } else {
        format!("Go to `{}`, then try: isimud {command}\n", folder.display())
    };
    Ok(done)
}

/// The name of a folder, which may not exist yet.
fn name_of(folder: &Path) -> Result<String, String> {
    let full = match folder.canonicalize() {
        Ok(full) => full,
        Err(_) => folder.to_path_buf(),
    };
    match full.file_name() {
        Some(name) => Ok(name.to_string_lossy().into_owned()),
        None => Err("this folder has no name; choose one with `--name`".to_string()),
    }
}

fn write_new(path: &Path, text: &str) -> std::io::Result<()> {
    fs::File::create_new(path)?.write_all(text.as_bytes())
}

fn is_in_repository(folder: &Path) -> bool {
    git(folder, &["rev-parse", "--is-inside-work-tree"])
}

/// Whether Git did this. It may not be installed, and a project works without it.
fn git(folder: &Path, args: &[&str]) -> bool {
    Command::new("git")
        .args(args)
        .current_dir(folder)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}
