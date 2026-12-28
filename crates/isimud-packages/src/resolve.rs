//! Finds every package that a project uses, directly or through others.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use isimud_driver::{Imports, Package};

use crate::lock::{self, Lock};
use crate::manifest::{Dependency, Manifest, Remote, Source};
use crate::{FILE, Project, git, read_manifest, source_of};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Downloads nothing. What is missing is an error of the import that needs it.
    Offline,
    /// Downloads what is missing.
    Fetch,
    /// Also looks for newer commits.
    Update,
}

/// A project with all its packages.
pub struct Resolved {
    /// The project comes first.
    pub(crate) units: Vec<Unit>,
    lock: Lock,
    /// The repositories whose code may run while it is built.
    pub(crate) trusted: BTreeSet<PathBuf>,
}

/// A project or package, with its folder.
pub(crate) struct Unit {
    pub folder: PathBuf,
    pub manifest: Manifest,
    /// The folder of the commit that it is in, if it comes from Git.
    pub checkout: Option<PathBuf>,
    /// Where it comes from, for people.
    pub origin: String,
    dependencies: BTreeMap<String, Result<usize, String>>,
}

pub fn resolve(project: &Project, mode: Mode) -> Result<Resolved, String> {
    let old = match fs::read_to_string(project.root.join(lock::FILE)) {
        Ok(text) => lock::parse(&text)
            .map_err(|e| format!("`{}`: {e}", project.root.join(lock::FILE).display()))?,
        Err(e) if e.kind() == ErrorKind::NotFound => Lock::new(),
        Err(e) => return Err(format!("cannot read `{}`: {e}", lock::FILE)),
    };
    let mut resolver = Resolver {
        mode,
        old,
        found: Resolved {
            units: vec![Unit {
                folder: project.root.clone(),
                manifest: project.manifest.clone(),
                checkout: None,
                origin: "this project".to_string(),
                dependencies: BTreeMap::new(),
            }],
            lock: Lock::new(),
            trusted: BTreeSet::new(),
        },
    };
    let mut next = 0;
    while next < resolver.found.units.len() {
        for dependency in resolver.found.units[next].manifest.dependencies.clone() {
            let found = resolver.find(next, &dependency);
            let found = match (found, mode) {
                (Err(error), Mode::Fetch | Mode::Update) => {
                    let path = resolver.found.units[next].folder.join(FILE);
                    let name = &dependency.name;
                    return Err(format!("`{}`: `{name}`: {error}", path.display()));
                }
                (found, _) => found,
            };
            let own = &mut resolver.found.units[next].dependencies;
            own.insert(dependency.name, found);
        }
        next += 1;
    }
    Ok(resolver.found)
}

struct Resolver {
    mode: Mode,
    /// What `isimud.lock` had.
    old: Lock,
    found: Resolved,
}

impl Resolver {
    /// The place in the list of the package that a dependency of another leads to.
    fn find(&mut self, from: usize, dependency: &Dependency) -> Result<usize, String> {
        let (folder, checkout, origin) = match &dependency.source {
            Source::Folder(path) => {
                let from = &self.found.units[from];
                let folder = from.folder.join(path);
                if let Some(checkout) = &from.checkout {
                    // It could name any folder of whoever uses it.
                    let inside = |path: &Path| path.canonicalize().ok();
                    let is_inside = inside(&folder)
                        .zip(inside(checkout))
                        .is_some_and(|(folder, checkout)| folder.starts_with(checkout));
                    if !is_inside {
                        return Err(format!("`{path}` is outside of its repository"));
                    }
                }
                let origin = match &from.checkout {
                    // The folder of the download means nothing to anyone.
                    Some(_) => from.origin.clone(),
                    None => format!("`{}`", folder.display()),
                };
                (folder, from.checkout.clone(), origin)
            }
            Source::Git(remote) => {
                let commit = self.commit_of(remote)?;
                let folder = git::folder_of(&remote.url, &commit)?;
                if from == 0 && dependency.allows_build {
                    self.found.trusted.insert(folder.clone());
                }
                let origin = format!("{} at {}", remote.url, &commit[..10]);
                (folder.clone(), Some(folder), origin)
            }
        };
        let manifest = read_manifest(&folder)?
            .ok_or_else(|| format!("there is no `{}`", folder.join(FILE).display()))?;

        let whole = |path: &Path| Path::new(".").join(path).canonicalize().ok();
        let real = whole(&folder);
        let units = &mut self.found.units;
        if let Some(at) = units.iter().position(|unit| whole(&unit.folder) == real) {
            return Ok(at);
        }
        if let Some(other) = units
            .iter()
            .find(|unit| unit.manifest.name == manifest.name)
        {
            return Err(format!(
                "two packages are called `{}`: {origin}, and {}\nA program can only have one of \
                 them, so all that use it have to agree about where it comes from",
                manifest.name, other.origin
            ));
        }
        units.push(Unit {
            folder,
            manifest,
            checkout,
            origin,
            dependencies: BTreeMap::new(),
        });
        Ok(units.len() - 1)
    }

    /// The commit of something in a repository, which is downloaded once this is done.
    fn commit_of(&mut self, remote: &Remote) -> Result<String, String> {
        if let Some(commit) = self.found.lock.get(remote) {
            return Ok(commit.clone());
        }
        let known = self.old.get(remote).filter(|_| self.mode != Mode::Update);
        let commit = match known {
            Some(commit) => {
                if !git::folder_of(&remote.url, commit)?.is_dir() {
                    if self.mode == Mode::Offline {
                        return Err(NOT_THERE.to_string());
                    }
                    git::download_commit(&remote.url, commit)?;
                }
                commit.clone()
            }
            None if self.mode == Mode::Offline => return Err(NOT_THERE.to_string()),
            None => git::download(remote)?,
        };
        self.found.lock.insert(remote.clone(), commit.clone());
        Ok(commit)
    }
}

const NOT_THERE: &str = "this package is not downloaded yet; run `isimud fetch`";

impl Resolved {
    /// What the files of the project can import, with the folder that this starts from, if it
    /// is not that of the main file.
    pub fn imports(&self, root: Option<PathBuf>) -> Imports {
        let packages = self.units.iter().map(|unit| Package {
            name: unit.manifest.name.clone(),
            root: source_of(&unit.folder, &unit.manifest),
            lib: unit.manifest.lib.as_ref().map(|lib| unit.folder.join(lib)),
            dependencies: unit.dependencies.clone(),
        });
        Imports {
            root,
            packages: packages.collect(),
        }
    }

    /// Writes `isimud.lock`, if it has to change. A project without packages from Git has none.
    pub fn save(&self) -> Result<(), String> {
        let path = self.units[0].folder.join(lock::FILE);
        let old = fs::read_to_string(&path).ok();
        let result = if self.lock.is_empty() {
            match old {
                None => Ok(()),
                Some(_) => fs::remove_file(&path),
            }
        } else {
            let text = lock::write(&self.lock);
            // Git can have changed the line breaks.
            if old.is_some_and(|old| old.replace("\r\n", "\n") == text) {
                Ok(())
            } else {
                fs::write(&path, text)
            }
        };
        result.map_err(|e| format!("cannot write `{}`: {e}", path.display()))
    }

    /// A line for each package.
    pub fn describe(&self) -> Result<String, String> {
        let mut text = String::new();
        for unit in &self.units[1..] {
            text += &format!("{}, from {}\n", unit.manifest.title(), unit.origin);
        }
        Ok(text + &self.describe_installed()?)
    }
}
