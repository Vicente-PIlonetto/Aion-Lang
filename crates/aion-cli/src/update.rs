//! `aion update`, which replaces an installed compiler with the newest one.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const REPOSITORY: &str = "https://github.com/Vicente-PIlonetto/Aion-Lang";

/// Another repository to update from, for the tests of the installers.
const REPOSITORY_VARIABLE: &str = "AION_UPDATE_REPOSITORY";

/// Updates the compiler, or only says whether there is a newer one.
pub fn update(only_check: bool) -> Result<(), String> {
    let executable =
        std::env::current_exe().map_err(|e| format!("cannot find where `aion` is: {e}"))?;
    let home = installed_in(&executable).ok_or_else(|| {
        format!(
            "{} was not put there by the installer, so it cannot be updated\n\
             Get it from {REPOSITORY}",
            executable.display()
        )
    })?;
    let list = fs::read_to_string(home.join(CARGO_LIST)).unwrap_or_default();
    let installed = installed_commit(&list);

    let repository = std::env::var(REPOSITORY_VARIABLE).unwrap_or_else(|_| REPOSITORY.to_string());
    let newest = newest_commit(&repository)?;
    if installed == Some(&newest) {
        println!("aion is up to date, at {}.", short(&newest));
        return Ok(());
    }
    let from = match installed {
        Some(commit) => format!("from {} ", short(commit)),
        None => String::new(),
    };
    if only_check {
        println!(
            "There is a newer aion: {}. Run `aion update` to get it.",
            short(&newest)
        );
        return Ok(());
    }
    println!("Updating aion {from}to {}.", short(&newest));
    // Windows does not let a program that runs be replaced, but lets it be renamed.
    let aside = cfg!(windows).then(|| free_name(&executable));
    if let Some(aside) = &aside {
        fs::rename(&executable, aside)
            .map_err(|e| format!("cannot replace {}: {e}", executable.display()))?;
    }
    let result = install(&repository, &newest, home);
    if let (Some(aside), Err(_)) = (&aside, &result) {
        fs::rename(aside, &executable).map_err(|e| {
            format!(
                "the update failed, and {} cannot go back to its place: {e}",
                aside.display()
            )
        })?;
    }
    result?;
    println!("Updated aion to {}.", short(&newest));
    Ok(())
}

/// A name for the old executable, next to the new one. Those left from earlier updates are
/// removed, unless they still run, as the one that an editor talks to can.
fn free_name(executable: &Path) -> PathBuf {
    let names = std::iter::once(String::new()).chain((1..).map(|number| number.to_string()));
    let mut names = names.map(|n| executable.with_file_name(format!("aion.old{n}.exe")));
    names
        .find(|name| {
            let _ = fs::remove_file(name);
            !name.exists()
        })
        .expect("there is always another number")
}

/// Where cargo writes what it has installed in a folder.
const CARGO_LIST: &str = ".crates.toml";

/// The folder of an installation, which has the executable in `bin`.
fn installed_in(executable: &Path) -> Option<&Path> {
    let bin = executable.parent()?;
    let home = bin.parent()?;
    (bin.ends_with("bin") && home.join(CARGO_LIST).is_file()).then_some(home)
}

/// The commit in the list of cargo, which it has unless the source was a folder.
fn installed_commit(list: &str) -> Option<&str> {
    let line = list.lines().find(|line| line.starts_with("\"aion-cli "))?;
    let (source, _) = line.split_once(")\"")?;
    let (_, commit) = source.rsplit_once('#')?;
    is_commit(commit).then_some(commit)
}

fn is_commit(text: &str) -> bool {
    text.len() >= 40 && text.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn short(commit: &str) -> &str {
    &commit[..7]
}

fn newest_commit(repository: &str) -> Result<String, String> {
    let output = Command::new("git")
        .args(["ls-remote", "--", repository, "refs/heads/main"])
        // Fails instead of asking for a password.
        .env("GIT_TERMINAL_PROMPT", "0")
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| format!("cannot run `git`, which updates need: {e}"))?;
    let text = String::from_utf8_lossy(&output.stdout);
    let commit = text.split_whitespace().next().unwrap_or_default();
    if output.status.success() && is_commit(commit) {
        Ok(commit.to_string())
    } else {
        Err(format!("cannot find the newest version at {repository}"))
    }
}

fn install(repository: &str, commit: &str, home: &Path) -> Result<(), String> {
    let status = Command::new("cargo")
        .args(["install", "--locked", "--force", "--git", repository])
        .args(["--rev", commit, "--root"])
        .arg(home)
        .arg("aion-cli")
        .env("PATH", path_with_cargo())
        .status()
        .map_err(|e| {
            format!("cannot run `cargo`, which builds aion: {e}\nGet it from https://rustup.rs")
        })?;
    if status.success() {
        Ok(())
    } else {
        Err("cargo could not build the new version, so nothing has changed".to_string())
    }
}

/// `PATH` with the folder where rustup puts cargo, which new terminals already have.
fn path_with_cargo() -> OsString {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let user = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    let home = std::env::var_os("CARGO_HOME").map(PathBuf::from);
    let home = home.or_else(|| Some(PathBuf::from(std::env::var_os(user)?).join(".cargo")));
    let folders = std::env::split_paths(&path).chain(home.map(|home| home.join("bin")));
    std::env::join_paths(folders).unwrap_or(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_old_executable_that_still_runs_is_left_alone() {
        let folder = std::env::temp_dir().join(format!("aion-old-{}", std::process::id()));
        // What cannot be removed as a file stands for one that runs.
        fs::create_dir_all(folder.join("aion.old.exe")).unwrap();
        fs::write(folder.join("aion.old1.exe"), "").unwrap();
        let name = free_name(&folder.join("aion.exe"));
        assert_eq!(name, folder.join("aion.old1.exe"));
        assert!(!name.exists());
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn finds_the_commit_that_is_installed() {
        let commit = "0123456789abcdef0123456789abcdef01234567";
        let list = |source: &str| {
            format!(
                "[v1]\n\"other 1.0.0 (x)\" = [\"y\"]\n\"aion-cli 0.1.0-dev ({source})\" = [\"aion\"]\n"
            )
        };
        let git = list(&format!("git+https://example.com/a?rev={commit}#{commit}"));
        assert_eq!(installed_commit(&git), Some(commit));
        assert_eq!(
            installed_commit(&list("path+file:///home/a/aion#0.1.0-dev")),
            None
        );
        assert_eq!(installed_commit(&list("path+file:///home/a/aion")), None);
        assert_eq!(installed_commit(""), None);
    }
}
