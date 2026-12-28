//! The source files that commands such as `isimud test` and `isimud fmt` go through.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use isimud_driver::Error;

/// These files, and the source files in these folders and those inside them, in order. Hidden
/// folders and `build` are left out.
pub fn find(paths: &[PathBuf]) -> Result<BTreeSet<PathBuf>, Error> {
    let mut files = BTreeSet::new();
    for path in paths {
        collect(path, &mut files)?;
    }
    Ok(files)
}

/// The paths as part of a message.
pub fn describe(paths: &[PathBuf]) -> String {
    let places: Vec<_> = paths
        .iter()
        .map(|path| match path.display().to_string() {
            path if path.is_empty() => "`.`".to_string(),
            path => format!("`{path}`"),
        })
        .collect();
    places.join(" and ")
}

fn collect(path: &Path, files: &mut BTreeSet<PathBuf>) -> Result<(), Error> {
    if path.is_file() {
        files.insert(path.to_path_buf());
        return Ok(());
    }
    let failed = |e| Error::Environment(format!("cannot read `{}`: {e}", path.display()));
    let folder = if path.as_os_str().is_empty() {
        Path::new(".")
    } else {
        path
    };
    for entry in folder.read_dir().map_err(failed)? {
        let entry = entry.map_err(failed)?;
        let name = entry.file_name();
        let found = path.join(&name);
        // Links to folders could go around in circles.
        let is_folder = entry.file_type().map_err(failed)?.is_dir();
        if is_folder {
            if name != "build" && !name.to_string_lossy().starts_with('.') {
                collect(&found, files)?;
            }
        } else if found
            .extension()
            .is_some_and(|extension| extension == "isimud")
        {
            files.insert(found);
        }
    }
    Ok(())
}
