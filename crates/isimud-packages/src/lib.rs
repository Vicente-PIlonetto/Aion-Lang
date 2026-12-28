//! Projects: what their `isimud.toml` says, the packages they use, and the C and Rust code that
//! is built with them. The compiler gets only where imports lead and what to link.

mod edit;
mod git;
mod installs;
mod lock;
mod manifest;
mod native;
mod resolve;
mod toml;

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub use edit::{Addition, add, remove};
pub use manifest::{MAIN, Manifest, check_name};
pub use resolve::{Mode, Resolved, resolve};

pub const FILE: &str = "isimud.toml";

/// A folder with an `isimud.toml`.
#[derive(Debug, Clone, PartialEq)]
pub struct Project {
    /// Empty if it is the current folder, so that messages show short paths.
    pub root: PathBuf,
    pub manifest: Manifest,
}

impl Project {
    /// Finds the project of a folder, which can be inside it.
    pub fn find(start: &Path) -> Result<Option<Self>, String> {
        let here = std::env::current_dir().map_err(|e| format!("cannot find this folder: {e}"))?;
        for folder in start.ancestors() {
            let root = if folder == here {
                Path::new("")
            } else {
                folder
            };
            if let Some(manifest) = read_manifest(root)? {
                let root = root.to_path_buf();
                return Ok(Some(Self { root, manifest }));
            }
            // Until version 0.9.
            if root.join("aion.toml").is_file() {
                let folder = folder.display();
                return Err(format!(
                    "the project in {folder} is from before version 0.10; rename `aion.toml` to \
                     `{FILE}`, and its files from `.aion` to `.izu`"
                ));
            }
        }
        Ok(None)
    }

    /// The file of the program, if there is one.
    pub fn main(&self) -> Option<PathBuf> {
        Some(self.root.join(self.manifest.main.as_ref()?))
    }

    /// The file that other projects import, if there is one.
    pub fn lib(&self) -> Option<PathBuf> {
        Some(self.root.join(self.manifest.lib.as_ref()?))
    }

    /// The folder that imports start from.
    pub fn source(&self) -> PathBuf {
        source_of(&self.root, &self.manifest)
    }

    /// The folder for files that only have tests.
    pub fn tests(&self) -> PathBuf {
        self.root.join("tests")
    }

    /// The folder for all that is built.
    pub fn build(&self) -> PathBuf {
        self.root.join("build")
    }
}

fn source_of(root: &Path, manifest: &Manifest) -> PathBuf {
    let file = manifest.lib.as_ref().or(manifest.main.as_ref());
    let file = root.join(file.map_or(MAIN, String::as_str));
    file.parent().unwrap_or(Path::new("")).to_path_buf()
}

/// Reads the `isimud.toml` of a folder, if it has one.
fn read_manifest(folder: &Path) -> Result<Option<Manifest>, String> {
    let path = folder.join(FILE);
    match fs::read_to_string(&path) {
        Ok(text) => Manifest::parse(&text)
            .map(Some)
            .map_err(|e| format!("`{}`: {e}", path.display())),
        Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => Ok(None),
        Err(e) => Err(format!("cannot read `{}`: {e}", path.display())),
    }
}
