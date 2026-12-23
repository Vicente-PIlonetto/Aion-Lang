//! Where the imports of a program lead: its own folder and the packages it uses. What finds
//! the packages is not part of the compiler.

use std::collections::BTreeMap;
use std::path::PathBuf;

/// What the files of a program can import, besides the standard library.
#[derive(Debug, Clone, Default)]
pub struct Imports {
    /// The folder that imports start from, if it is not that of the main file.
    pub root: Option<PathBuf>,
    /// The project first, and then every package that it or another one uses. Empty if the
    /// file is not in a project.
    pub packages: Vec<Package>,
}

/// A project or package.
#[derive(Debug, Clone, Default)]
pub struct Package {
    pub name: String,
    /// The folder that the imports of its files start from.
    pub root: PathBuf,
    /// The file that importing the package itself leads to.
    pub lib: Option<PathBuf>,
    /// Which packages its files can import: by which name, and the place in the list, or why
    /// it cannot be used.
    pub dependencies: BTreeMap<String, Result<usize, String>>,
}
