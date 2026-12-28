//! Packages of pip and npm. `isimud.toml` says which ones a project wants, `python.lock` and
//! `javascript.lock` the exact versions of everything, and they are installed where the tools of
//! each language look for them: `.venv` and `node_modules`, next to `isimud.toml`.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::resolve::Resolved;
use crate::toml::quoted;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Language {
    Python,
    JavaScript,
}

/// A package of another language, as `isimud.toml` asks for it.
#[derive(Debug, Clone, PartialEq)]
pub struct Requirement {
    pub name: String,
    /// `*` is any.
    pub version: String,
    /// Whether installing it may run its code.
    pub allows_build: bool,
}

/// In what was installed here. It has what it was installed for, once that is finished.
const MARK: &str = ".isimud";
const PYTHON_LOCK: &str = "\
# Written by isimud. Keep it with the project, and change it with `isimud fetch --update`.
";
const WANTED: &str = "# wanted: ";

impl Language {
    pub const ALL: [Self; 2] = [Self::Python, Self::JavaScript];

    /// Before a name in imports and commands, and the table of `isimud.toml`.
    pub fn key(self) -> &'static str {
        match self {
            Self::Python => "python",
            Self::JavaScript => "javascript",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Python => "Python",
            Self::JavaScript => "JavaScript",
        }
    }

    fn tool(self) -> &'static str {
        match self {
            Self::Python => "pip",
            Self::JavaScript => "npm",
        }
    }

    /// Splits something such as `python.numpy`.
    pub fn of_place(place: &str) -> Option<(Self, &str)> {
        Self::ALL.into_iter().find_map(|language| {
            let name = place.strip_prefix(language.key())?.strip_prefix('.')?;
            Some((language, name))
        })
    }

    fn folder(self) -> &'static str {
        match self {
            Self::Python => ".venv",
            Self::JavaScript => "node_modules",
        }
    }

    fn lock(self) -> &'static str {
        match self {
            Self::Python => "python.lock",
            Self::JavaScript => "javascript.lock",
        }
    }

    /// Two names of the same package are equal after this.
    fn normal(self, name: &str) -> String {
        match self {
            Self::Python => name.to_lowercase().replace(['_', '.'], "-"),
            Self::JavaScript => name.to_string(),
        }
    }

    pub fn is_same(self, one: &str, other: &str) -> bool {
        self.normal(one) == self.normal(other)
    }
}

impl Requirement {
    /// Both parts end up in the files and arguments of other programs.
    pub fn new(
        language: Language,
        name: &str,
        version: &str,
        allows_build: bool,
    ) -> Result<Self, String> {
        let (is_name, is_version) = match language {
            Language::Python => (
                is_plain(name, "._-") && !name.ends_with(['.', '_', '-']),
                version == "*"
                    || version.starts_with(|c: char| c.is_ascii_digit() || "<>=~!".contains(c))
                        && has_only(version, ".,<>=!~*+- "),
            ),
            Language::JavaScript => (
                match name.strip_prefix('@').map(|name| name.split_once('/')) {
                    Some(Some((scope, name))) => is_plain(scope, "._-") && is_plain(name, "._-"),
                    Some(None) => false,
                    None => is_plain(name, "._-"),
                },
                !version.trim().is_empty()
                    && !version.starts_with('-')
                    && has_only(version, ".<>=^~*+-| "),
            ),
        };
        if !is_name {
            let language = language.name();
            return Err(format!(
                "`{name}` is not the name of a package of {language}"
            ));
        }
        if !is_version {
            return Err(format!(
                "`{version}` is not a version for {}, such as `1.2.0` or `>=1.2`",
                language.tool()
            ));
        }
        Ok(Self {
            name: name.to_string(),
            version: version.trim().to_string(),
            allows_build,
        })
    }

    /// As a line of `isimud.toml`.
    pub fn to_line(&self) -> String {
        let is_bare = |c: char| c.is_ascii_alphanumeric() || "_-".contains(c);
        let name = if self.name.chars().all(is_bare) {
            self.name.clone()
        } else {
            quoted(&self.name)
        };
        let version = quoted(&self.version);
        if self.allows_build {
            format!("{name} = {{ version = {version}, allow-build = true }}")
        } else {
            format!("{name} = {version}")
        }
    }
}

fn is_plain(name: &str, others: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphanumeric()) && has_only(name, others)
}

fn has_only(text: &str, others: &str) -> bool {
    text.chars()
        .all(|c| c.is_ascii_alphanumeric() || others.contains(c))
}

/// What all of a project needs from a language, and where it goes.
struct Install {
    language: Language,
    root: PathBuf,
    /// The name of the project.
    project: String,
    /// The versions that each package may have, by name.
    wanted: BTreeMap<String, String>,
    /// Those whose code may run while they are installed.
    built: BTreeSet<String>,
}

impl Resolved {
    /// Installs what is missing, also of the packages that this project uses. `is_update` looks
    /// for newer versions.
    pub fn install(&self, is_update: bool) -> Result<(), String> {
        self.install_and(is_update, |language| {
            eprintln!("Installing packages of {}", language.name());
        })
    }

    /// The same, which calls this before something is installed.
    pub(crate) fn install_and(
        &self,
        is_update: bool,
        tell: impl Fn(Language),
    ) -> Result<(), String> {
        for language in Language::ALL {
            self.install_of(language)?.run(is_update, &tell)?;
        }
        Ok(())
    }

    fn install_of(&self, language: Language) -> Result<Install, String> {
        let mut wanted: BTreeMap<String, String> = BTreeMap::new();
        let mut built = BTreeSet::new();
        for (index, unit) in self.units.iter().enumerate() {
            for requirement in unit.manifest.of(language) {
                let name = language.normal(&requirement.name);
                // What a package says about those that it needs does not count.
                if index == 0 && requirement.allows_build {
                    built.insert(name.clone());
                }
                let version = version_for(language, &requirement.version);
                let Some(known) = wanted.get_mut(&name) else {
                    wanted.insert(name, version);
                    continue;
                };
                if *known == version || version.is_empty() || version == "*" {
                    continue;
                }
                if known.is_empty() || known == "*" {
                    *known = version;
                    continue;
                }
                if language == Language::JavaScript && (known.clone() + &version).contains("||") {
                    return Err(format!(
                        "`{name}` is asked for as `{known}` and as `{version}`, by {}; they have \
                         to agree",
                        unit.origin
                    ));
                }
                *known += match language {
                    Language::Python => ",",
                    Language::JavaScript => " ",
                };
                *known += &version;
            }
        }
        Ok(Install {
            language,
            root: self.units[0].folder.clone(),
            project: self.units[0].manifest.name.clone(),
            wanted,
            built,
        })
    }

    /// The version of everything that is installed, by name.
    pub(crate) fn versions(&self, language: Language) -> Result<BTreeMap<String, String>, String> {
        let install = self.install_of(language)?;
        if install.wanted.is_empty() {
            return Ok(BTreeMap::new());
        }
        let lock = read(&install.lock())?.unwrap_or_default();
        Ok(match language {
            Language::Python => python_versions(&lock),
            Language::JavaScript => javascript_versions(&lock),
        })
    }

    /// A line for each package of other languages.
    pub(crate) fn describe_installed(&self) -> Result<String, String> {
        let mut text = String::new();
        for language in Language::ALL {
            for (name, version) in self.versions(language)? {
                text += &format!("{name} {version}, from {}\n", language.tool());
            }
        }
        Ok(text)
    }
}

/// A version as the tool of the language takes it, after the name.
fn version_for(language: Language, version: &str) -> String {
    match language {
        Language::Python if version == "*" => String::new(),
        Language::Python if version.starts_with(|c: char| c.is_ascii_digit()) => {
            format!("=={version}")
        }
        Language::Python => version.replace(' ', ""),
        Language::JavaScript => version.to_string(),
    }
}

impl Install {
    fn folder(&self) -> PathBuf {
        self.root.join(self.language.folder())
    }

    fn lock(&self) -> PathBuf {
        self.root.join(self.language.lock())
    }

    fn wanted_lines(&self) -> Vec<String> {
        let lines = self.wanted.iter();
        lines
            .map(|(name, version)| {
                let built = if self.built.contains(name) {
                    " built"
                } else {
                    ""
                };
                format!(
                    "{name}{}{version}{built}",
                    match self.language {
                        Language::Python => "",
                        Language::JavaScript => " ",
                    }
                )
            })
            .collect()
    }

    /// What the mark has if all of this is installed.
    fn mark(&self, lock: &str) -> String {
        format!("{}\n\n{lock}", self.wanted_lines().join("\n"))
    }

    fn run(&self, is_update: bool, tell: &impl Fn(Language)) -> Result<(), String> {
        let (folder, lock) = (self.folder(), self.lock());
        let mark = read(&folder.join(MARK))?;
        if self.wanted.is_empty() {
            if mark.is_some() {
                delete(&folder)?;
            }
            return match fs::remove_file(&lock) {
                Err(e) if e.kind() != ErrorKind::NotFound => {
                    Err(format!("cannot delete `{}`: {e}", lock.display()))
                }
                _ => Ok(()),
            };
        }
        if self.language == Language::JavaScript && self.root.join("package.json").exists() {
            let names: Vec<_> = self.wanted.keys().map(String::as_str).collect();
            return Err(format!(
                "this project has a `package.json`, so npm takes care of its packages; run `npm \
                 install {}`, and leave `[javascript]` out of `isimud.toml`",
                names.join(" ")
            ));
        }
        if mark.is_none() && fs::symlink_metadata(&folder).is_ok() {
            return Err(format!(
                "`{}` was not made by isimud, so nothing is installed there; delete it, or install \
                 the packages in it yourself and leave `[{}]` out of `isimud.toml`",
                folder.display(),
                self.language.key()
            ));
        }
        let old = read(&lock)?;
        if !is_update {
            if let (Some(mark), Some(old)) = (&mark, &old) {
                if *mark == self.mark(old) && self.is_whole() {
                    return Ok(());
                }
            }
        }
        let known = old.filter(|_| !is_update);
        tell(self.language);
        let new = match self.language {
            Language::Python => self.python(mark.as_deref(), known.as_deref())?,
            Language::JavaScript => self.javascript(known.as_deref())?,
        };
        if known.as_ref() != Some(&new) {
            write(&lock, &new)?;
        }
        write(&folder.join(MARK), &self.mark(&new))
    }

    /// Whether what was installed still works. Python can have been updated since.
    fn is_whole(&self) -> bool {
        if self.language == Language::JavaScript {
            return true;
        }
        let Ok(program) = self.own_python().canonicalize() else {
            return false;
        };
        let made = fs::read_to_string(self.folder().join("pyvenv.cfg")).unwrap_or_default();
        let made = made.lines().find_map(|line| {
            let (key, version) = line.split_once('=')?;
            (key.trim() == "version").then(|| version.trim().to_string())
        });
        let name = program.file_name().unwrap_or_default().to_string_lossy();
        // Such as `python3.14`, if the name says that much.
        match (name.strip_prefix("python"), made) {
            (Some(now), Some(made)) if now.contains('.') && !cfg!(windows) => {
                made == now || made.starts_with(&format!("{now}."))
            }
            _ => true,
        }
    }

    fn own_python(&self) -> PathBuf {
        self.folder().join(if cfg!(windows) {
            "Scripts/python.exe"
        } else {
            "bin/python"
        })
    }

    /// Returns the text of the new lock.
    fn python(&self, mark: Option<&str>, known: Option<&str>) -> Result<String, String> {
        let folder = self.folder();
        let wanted = self.wanted_lines();
        // What was installed before and nobody wants any more has to go.
        let installed = mark.unwrap_or_default().split("\n\n").next();
        let is_same = installed.is_some_and(|old| {
            let is_wanted = |line: &str| self.wanted.contains_key(name_of(line));
            !old.is_empty() && old.lines().all(is_wanted)
        });
        let is_new = !(is_same && known.is_some() && self.is_whole());
        if is_new {
            delete(&folder)?;
            make(&folder)?;
            // First, so that one that was stopped is known as made here.
            write(&folder.join(MARK), "")?;
            write(&folder.join(".gitignore"), "*\n")?;
            self.start_python()?;
        } else {
            write(&folder.join(MARK), "")?;
        }

        let known_wanted: Vec<_> = known
            .unwrap_or_default()
            .lines()
            .filter_map(|line| line.strip_prefix(WANTED))
            .collect();
        let is_as_locked = known.is_some() && known_wanted == wanted;
        let locked = python_versions(known.unwrap_or_default());
        let mut result = self.pip(&locked);
        if result.is_err() && !is_as_locked && !locked.is_empty() {
            // Something new may need other versions than those that were used until now.
            result = self.pip(&BTreeMap::new());
        }
        result?;

        let mut freeze = self.own_pip();
        freeze.args(["freeze", "--disable-pip-version-check"]);
        let found = python_versions(&told(freeze, "pip cannot list what is installed")?);
        let mut all = if is_as_locked {
            locked
        } else {
            BTreeMap::new()
        };
        // Other systems can need packages that this one does not, which stay in the lock.
        all.extend(found);
        let mut text = PYTHON_LOCK.to_string();
        for line in wanted {
            text += &format!("{WANTED}{line}\n");
        }
        for (name, version) in all {
            text += &format!("{name}=={version}\n");
        }
        Ok(text)
    }

    /// Makes an environment with the Python that programs would use.
    fn start_python(&self) -> Result<(), String> {
        let chosen = env::var_os("ISIMUD_PYTHON").filter(|path| !path.is_empty());
        let names: Vec<_> = match chosen {
            Some(chosen) => vec![chosen],
            None if cfg!(windows) => vec!["python".into(), "py".into(), "python3".into()],
            None => vec!["python3".into(), "python".into()],
        };
        let mut problem = "no Python 3.8 or newer was found; install it, or put its path in \
                           `ISIMUD_PYTHON`"
            .to_string();
        for name in names {
            let mut command = Command::new(name);
            command.args(["-m", "venv"]).arg(self.folder());
            match output(command) {
                Ok(out) if out.status.success() => return Ok(()),
                Ok(out) => {
                    let said = [out.stdout, out.stderr].concat();
                    problem = format!(
                        "Python cannot make the environment `{}`:\n{}",
                        self.folder().display(),
                        String::from_utf8_lossy(&said).trim()
                    );
                }
                Err(_) => {}
            }
        }
        Err(problem)
    }

    fn own_pip(&self) -> Command {
        let mut command = Command::new(self.own_python());
        command.args(["-m", "pip"]);
        command
    }

    fn pip(&self, locked: &BTreeMap<String, String>) -> Result<(), String> {
        let limits = self.folder().join("isimud-constraints.txt");
        let mut lines = String::new();
        for (name, version) in locked {
            lines += &format!("{name}=={version}\n");
        }
        write(&limits, &lines)?;
        let mut command = self.own_pip();
        command.args(["install", "--disable-pip-version-check", "--no-input"]);
        // Anything else would run code of the package.
        command.arg("--only-binary=:all:");
        for name in &self.built {
            command.arg(format!("--no-binary={name}"));
        }
        command.arg("--constraint").arg(&limits);
        command.arg("--");
        for (name, version) in &self.wanted {
            command.arg(format!("{name}{version}"));
        }
        told(command, "pip cannot install the packages").map_err(|e| {
            format!(
                "{e}\nOnly packages that need no building are installed. If one only has its \
                 source, add it with `--allow-build`, which lets its code run"
            )
        })?;
        Ok(())
    }

    /// Returns the text of the new lock.
    fn javascript(&self, known: Option<&str>) -> Result<String, String> {
        // npm works in a folder of its own, as `package.json` would be one more file to keep.
        let place = self.root.join("build").join("javascript");
        delete(&place)?;
        make(&place)?;
        let wanted = self.wanted.iter();
        let wanted: Vec<_> = wanted
            .map(|(name, version)| format!("    {}: {}", quoted(name), quoted(version)))
            .collect();
        let package = format!(
            "{{\n  \"name\": {},\n  \"private\": true,\n  \"dependencies\": {{\n{}\n  }}\n}}\n",
            quoted(&self.project.to_lowercase()),
            wanted.join(",\n")
        );
        write(&place.join("package.json"), &package)?;
        let lock = place.join("package-lock.json");
        if let Some(known) = known {
            write(&lock, known)?;
        }
        let npm = || {
            let mut command = Command::new(if cfg!(windows) { "npm.cmd" } else { "npm" });
            command.current_dir(&place);
            command
        };
        let mut command = npm();
        command.args(["install", "--ignore-scripts", "--no-audit", "--no-fund"]);
        told(command, "npm cannot install the packages")?;
        if !self.built.is_empty() {
            let mut command = npm();
            command.args(["rebuild", "--ignore-scripts=false", "--"]);
            command.args(&self.built);
            told(command, "npm cannot build the packages")?;
        }

        let made = place.join("node_modules");
        write(&made.join(MARK), "")?;
        write(&made.join(".gitignore"), "*\n")?;
        let folder = self.folder();
        delete(&folder)?;
        fs::rename(&made, &folder)
            .map_err(|e| format!("cannot create `{}`: {e}", folder.display()))?;
        let new = read(&lock)?.ok_or("npm wrote no `package-lock.json`")?;
        delete(&place)?;
        Ok(new)
    }
}

/// The name in something such as `numpy>=2`.
fn name_of(line: &str) -> &str {
    let is_part = |c: char| c.is_ascii_alphanumeric() || c == '-';
    line.split(|c| !is_part(c)).next().unwrap_or_default()
}

fn python_versions(lock: &str) -> BTreeMap<String, String> {
    let lines = lock.lines().filter(|line| !line.starts_with('#'));
    lines
        .filter_map(|line| line.trim().split_once("=="))
        .map(|(name, version)| (Language::Python.normal(name), version.to_string()))
        .collect()
}

/// Those in `node_modules` itself, by the layout that npm always gives its lock.
fn javascript_versions(lock: &str) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    let mut name = None;
    for line in lock.lines() {
        let Some((key, value)) = line.trim().split_once(": ") else {
            continue;
        };
        if value == "{" && line.starts_with("    \"") {
            let path = key.trim_matches('"').strip_prefix("node_modules/");
            name = path.filter(|path| !path.contains("/node_modules/"));
        } else if let (Some(name), "\"version\"") = (name, key) {
            let version = value.trim_end_matches(',').trim_matches('"');
            found
                .entry(name.to_string())
                .or_insert_with(|| version.to_string());
        }
    }
    found
}

fn output(mut command: Command) -> std::io::Result<std::process::Output> {
    command.stdin(Stdio::null()).output()
}

/// Runs a program and returns what it writes. Its own words come with an error.
fn told(command: Command, problem: &str) -> Result<String, String> {
    let name = command.get_program().to_string_lossy().into_owned();
    let out = output(command).map_err(|e| match e.kind() {
        ErrorKind::NotFound if name.starts_with("npm") => {
            "npm was not found; it comes with Node, which has to be installed".to_string()
        }
        _ => format!("cannot run `{name}`: {e}"),
    })?;
    if out.status.success() {
        return Ok(String::from_utf8_lossy(&out.stdout).into_owned());
    }
    let said = String::from_utf8_lossy(&out.stderr);
    Err(format!("{problem}:\n{}", said.trim()))
}

fn read(path: &Path) -> Result<Option<String>, String> {
    match fs::read_to_string(path) {
        // Git can have changed the line breaks.
        Ok(text) => Ok(Some(text.replace("\r\n", "\n"))),
        Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => Ok(None),
        Err(e) => Err(format!("cannot read `{}`: {e}", path.display())),
    }
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    fs::write(path, text).map_err(|e| format!("cannot write `{}`: {e}", path.display()))
}

fn make(path: &Path) -> Result<(), String> {
    fs::create_dir_all(path).map_err(|e| format!("cannot create `{}`: {e}", path.display()))
}

/// Deletes a folder that was made here, if it is there.
fn delete(path: &Path) -> Result<(), String> {
    match fs::remove_dir_all(path) {
        Err(e) if e.kind() != ErrorKind::NotFound => {
            Err(format!("cannot delete `{}`: {e}", path.display()))
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_names_and_versions_are_taken() {
        let is_fine = |language, name: &str, version: &str| {
            Requirement::new(language, name, version, false).is_ok()
        };
        for (name, version) in [
            ("numpy", "*"),
            ("zope.interface", ">=5, <7"),
            ("a", "1.2.0rc1"),
        ] {
            assert!(is_fine(Language::Python, name, version), "{name} {version}");
        }
        for (name, version) in [
            ("-r", "1"),
            ("a b", "1"),
            ("a", "@ https://a.b/c"),
            ("a", "1;x"),
            ("a", ""),
            ("a", "1\nb"),
        ] {
            assert!(
                !is_fine(Language::Python, name, version),
                "{name} {version}"
            );
        }
        for (name, version) in [
            ("lodash", "^4.17"),
            ("@types/node", "1 || 2"),
            ("a", "latest"),
        ] {
            assert!(is_fine(Language::JavaScript, name, version), "{name}");
        }
        for (name, version) in [
            ("../a", "1"),
            ("@a", "1"),
            ("@a/../b", "1"),
            ("a", "file:../b"),
            ("a", "--x"),
            ("a", "x/y"),
        ] {
            assert!(
                !is_fine(Language::JavaScript, name, version),
                "{name} {version}"
            );
        }
    }

    #[test]
    fn versions_are_read_from_locks() {
        let lock = "{\n  \"packages\": {\n    \"\": {\n      \"version\": \"9\"\n    },\n    \
                    \"node_modules/@a/b\": {\n      \"version\": \"1.0.0\",\n      \"engines\": {\n        \
                    \"version\": \"3\"\n      }\n    },\n    \"node_modules/c/node_modules/d\": {\n      \
                    \"version\": \"2.0.0\"\n    }\n  }\n}\n";
        let found = javascript_versions(lock);
        assert_eq!(found, [("@a/b".to_string(), "1.0.0".to_string())].into());
        let found = python_versions("# wanted: x==3\nTyping_Extensions==4.1\n");
        assert_eq!(found["typing-extensions"], "4.1");
        assert_eq!(found.len(), 1);
    }
}
