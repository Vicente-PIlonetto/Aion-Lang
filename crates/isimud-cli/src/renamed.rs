//! The name of the program until version 0.9. `aion update` of those versions puts this program in
//! the place of `aion`, so it has to work under both names.

use std::path::Path;

use crate::update;

const OLD: &str = "aion";
const NEW: &str = "isimud";

/// The name to answer with. The old versions only accept a release that has theirs.
pub fn name() -> &'static str {
    if is_old() { OLD } else { NEW }
}

/// Whether this runs as `aion`.
pub fn is_old() -> bool {
    std::env::current_exe().is_ok_and(|path| path.file_stem().is_some_and(|stem| stem == OLD))
}

/// Puts `isimud` next to `aion`, unless it is there, and says how the program is called now.
pub fn say() {
    let executable = std::env::current_exe().unwrap_or_default();
    match add_new_name(&executable) {
        Ok(()) => eprintln!("note: AION is now called Isimud, and its command is `isimud`"),
        Err(e) => eprintln!(
            "note: AION is now called Isimud, but its command could not be put next to {}: {e}\n\
             Get it from {}",
            executable.display(),
            update::REPOSITORY
        ),
    }
}

fn add_new_name(executable: &Path) -> std::io::Result<()> {
    let new = executable.with_file_name(format!("{NEW}{}", std::env::consts::EXE_SUFFIX));
    if new.exists() {
        return Ok(());
    }
    // In two steps, so that a copy that stops halfway is no command.
    let part = executable.with_file_name(format!("{NEW}.{}", std::process::id()));
    let result = std::fs::copy(executable, &part).and_then(|_| std::fs::rename(&part, &new));
    if result.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    result
}
