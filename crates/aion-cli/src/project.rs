//! Projects: a folder with an `aion.toml`, which names the main file.

use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const FILE: &str = "aion.toml";
const MAIN: &str = "src/main.aion";

const HIGH: &str = "println(\"Hello, AION!\")\n";
const BRACES: &str = "\nfn main() {\n    println(\"Hello, AION!\")\n}\n";

#[derive(Debug, PartialEq)]
pub struct Project {
    pub name: String,
    pub main: PathBuf,
    /// The folder of the project. Empty if it is the current one, so that messages show
    /// short paths.
    pub root: PathBuf,
}

/// What `aion init` and `aion new` were asked for.
pub struct Plan {
    pub folder: PathBuf,
    /// Whether the folder has to be a new one.
    pub is_new: bool,
    pub name: Option<String>,
    pub level: String,
    pub uses_git: bool,
}

impl Project {
    /// The folder with the main file, from which imports start.
    pub fn source(&self) -> &Path {
        self.main.parent().unwrap_or(Path::new(""))
    }

    /// The folder for files that only have tests.
    pub fn tests(&self) -> PathBuf {
        self.root.join("tests")
    }
}

/// The folder from which the imports of a file start, if it is one of the source files or
/// tests of a project. Otherwise it is the folder of the file.
pub fn root_for(file: &Path) -> Option<PathBuf> {
    let file = std::path::absolute(file).ok()?;
    // What is wrong with a project is told when it is used.
    let project = find_from(file.parent()?).ok()??;
    let is_in = |folder: &Path| {
        let folder = std::path::absolute(Path::new(".").join(folder));
        folder.is_ok_and(|folder| file.starts_with(folder))
    };
    (is_in(project.source()) || is_in(&project.tests())).then(|| project.source().to_path_buf())
}

/// The source files and tests of the project that a file belongs to. Empty if there is no
/// project, or if its folders cannot be read.
pub fn files_for(file: &Path) -> Vec<PathBuf> {
    let project = std::path::absolute(file)
        .ok()
        .and_then(|file| find_from(file.parent()?).ok()?);
    let Some(project) = project else {
        return Vec::new();
    };
    let mut paths = vec![project.source().to_path_buf(), project.tests()];
    paths.retain(|path| path.as_os_str().is_empty() || path.exists());
    let found = crate::files::find(&paths).unwrap_or_default();
    found.into_iter().collect()
}

/// Finds the project of the current folder, which can be inside it.
pub fn find() -> Result<Option<Project>, String> {
    let here = std::env::current_dir().map_err(|e| format!("cannot find this folder: {e}"))?;
    find_from(&here)
}

fn find_from(start: &Path) -> Result<Option<Project>, String> {
    let here = std::env::current_dir().map_err(|e| format!("cannot find this folder: {e}"))?;
    for folder in start.ancestors() {
        let text = match fs::read_to_string(folder.join(FILE)) {
            Ok(text) => text,
            Err(e) if e.kind() == ErrorKind::NotFound => continue,
            Err(e) => {
                let path = folder.join(FILE);
                return Err(format!("cannot read `{}`: {e}", path.display()));
            }
        };
        let root = if folder == here {
            PathBuf::new()
        } else {
            folder.to_path_buf()
        };
        let (name, main) =
            parse(&text).map_err(|e| format!("`{}`: {e}", root.join(FILE).display()))?;
        return Ok(Some(Project {
            name,
            main: root.join(main),
            root,
        }));
    }
    Ok(None)
}

/// Reads the name and main file. This is the part of TOML that the file needs. Anything else
/// is an error, so that nobody relies on what does nothing.
fn parse(text: &str) -> Result<(String, String), String> {
    let (mut name, mut main) = (None, None);
    let mut is_in_package = false;
    for (index, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        let fail = |message: String| Err(format!("line {}: {message}", index + 1));
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') {
            let header = line.split('#').next().unwrap_or_default().trim();
            if header != "[package]" || is_in_package {
                return fail(format!("expected one `[package]`, found `{header}`"));
            }
            is_in_package = true;
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            return fail("expected something such as `name = \"app\"`".to_string());
        };
        if !is_in_package {
            return fail("`[package]` has to come first".to_string());
        }
        let key = key.trim();
        let field = match key {
            "name" => &mut name,
            "main" => &mut main,
            _ => return fail(format!("unknown key `{key}`; there are `name` and `main`")),
        };
        let Some(value) = quoted(value.trim()) else {
            return fail(format!("`{key}` needs a text in quotes, without `\\`"));
        };
        if field.replace(value.to_string()).is_some() {
            return fail(format!("`{key}` is already there"));
        }
    }
    let name = name.ok_or("`name` is missing under `[package]`")?;
    check_name(&name)?;
    Ok((name, main.unwrap_or_else(|| MAIN.to_string())))
}

/// The text between quotes, which only a comment can follow.
fn quoted(value: &str) -> Option<&str> {
    let mark = value.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    let (text, rest) = value[1..].split_once(mark)?;
    let rest = rest.trim_start();
    let is_plain = !text.is_empty() && (mark == '\'' || !text.contains('\\'));
    (is_plain && (rest.is_empty() || rest.starts_with('#'))).then_some(text)
}

/// The name is also that of the executable.
fn check_name(name: &str) -> Result<(), String> {
    let is_fine = name.starts_with(char::is_alphanumeric)
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || "_-".contains(c));
    if is_fine {
        return Ok(());
    }
    Err(format!(
        "`{name}` cannot be the name of a project; use letters, digits, `_` and `-`"
    ))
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
            "`{}` already exists; run `aion init` inside it instead",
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
    let found = [MAIN, "main.aion"]
        .into_iter()
        .find(|main| folder.join(main).exists());
    let main = found.unwrap_or(MAIN);
    if found.is_some() {
        done += &format!("Kept    {main}\n");
    } else {
        let path = folder.join(main);
        fs::create_dir_all(folder.join("src")).map_err(|e| failed("create", &path, e))?;
        let text = if plan.level == "high" {
            HIGH.to_string()
        } else {
            format!("levelDefine: {}\n{BRACES}", plan.level)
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
    let text = format!("[package]\nname = \"{name}\"\nmain = \"{main}\"\n");
    write_new(&file, &text).map_err(|e| failed("write", &file, e))?;
    done += &format!("Created {FILE}\n\nThe project `{name}` is ready. ");
    done += &if folder == Path::new(".") {
        "Try: aion run\n".to_string()
    } else {
        format!("Go to `{}`, then try: aion run\n", folder.display())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_of_a_project_is_read() {
        let read = |text: &str| parse(text);
        let pair = |name: &str, main: &str| Ok((name.to_string(), main.to_string()));
        assert_eq!(read("[package]\nname = \"a\""), pair("a", MAIN));
        assert_eq!(
            read("# x\r\n\r\n[package] # y\r\n name='b-1'\r\nmain = \"m.aion\" # z\r\n"),
            pair("b-1", "m.aion")
        );
        for (text, message) in [
            ("", "`name` is missing"),
            ("name = \"a\"", "line 1: `[package]` has to come first"),
            ("[package]\nname = a", "line 2: `name` needs a text"),
            ("[package]\nname = \"a\" b", "line 2: `name` needs a text"),
            ("[package]\nname = \"é", "line 2: `name` needs a text"),
            ("[package]\nname = é", "line 2: `name` needs a text"),
            ("[package]\nname =", "line 2: `name` needs a text"),
            ("[package]\nname = \"a\\\\b\"", "line 2: `name` needs"),
            ("[package]\nname = \"../a\"", "cannot be the name"),
            ("[package]\nversion = \"1\"", "unknown key `version`"),
            ("[package]\nname = \"a\"\nname = \"b\"", "already there"),
            ("[package]\nname", "line 2: expected something such as"),
            ("[dependencies]", "expected one `[package]`"),
            ("[package]\n[package]", "expected one `[package]`"),
        ] {
            let error = read(text).unwrap_err();
            assert!(error.contains(message), "{text:?}: {error}");
        }
    }
}
