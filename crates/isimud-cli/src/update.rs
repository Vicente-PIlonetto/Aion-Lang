//! `isimud update`, which replaces an installed compiler with the newest one.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};

use crate::steps::{Progress, Steps, is_progress_of_cargo, progress_of_cargo};

pub const REPOSITORY: &str = "https://github.com/Vicente-PIlonetto/Isimud";

/// Another repository to update from, for the tests of the installers.
const REPOSITORY_VARIABLE: &str = "ISIMUD_UPDATE_REPOSITORY";

/// Another place with releases, for the tests and the installers.
const RELEASES_VARIABLE: &str = "ISIMUD_RELEASES";

/// How a compiler got to where it is, and the folder of the installation.
enum Installed<'a> {
    /// Cargo built it from the source.
    Built(&'a Path),
    /// It is from a release.
    Released(&'a Path),
}

/// Updates the compiler, or only says whether there is a newer one.
pub fn update(only_check: bool) -> Result<(), String> {
    if crate::renamed::is_old() {
        return Err("this command stays as it is; run `isimud update`".to_string());
    }
    let executable =
        std::env::current_exe().map_err(|e| format!("cannot find where `isimud` is: {e}"))?;
    match installed_in(&executable) {
        Some(Installed::Built(home)) => update_built(&executable, home, only_check),
        Some(Installed::Released(home)) => update_released(&executable, home, only_check),
        None => Err(format!(
            "{} was not put there by the installer, so it cannot be updated\n\
             Get it from {REPOSITORY}",
            executable.display()
        )),
    }
}

/// Builds the newest source.
fn update_built(executable: &Path, home: &Path, only_check: bool) -> Result<(), String> {
    let list = fs::read_to_string(home.join(CARGO_LIST)).unwrap_or_default();
    let installed = installed_commit(&list);

    let repository = std::env::var(REPOSITORY_VARIABLE).unwrap_or_else(|_| REPOSITORY.to_string());
    let newest = newest_commit(&repository)?;
    if installed == Some(&newest) {
        println!("isimud is up to date, at {}.", short(&newest));
        return Ok(());
    }
    if only_check {
        say_newer(short(&newest));
        return Ok(());
    }
    let steps = Steps::new();
    say_start(steps.as_ref(), installed.map(short), short(&newest));
    replace(executable, || {
        build(steps.as_ref(), &repository, &newest, home)
    })?;
    let news = match installed {
        Some(old) => format!("{REPOSITORY}/compare/{}...{}", short(old), short(&newest)),
        None => format!("{REPOSITORY}/blob/main/CHANGELOG.md"),
    };
    say_end(steps.as_ref(), short(&newest), &news);
    Ok(())
}

/// Gets the newest release.
fn update_released(executable: &Path, home: &Path, only_check: bool) -> Result<(), String> {
    let current = env!("CARGO_PKG_VERSION");
    let releases = std::env::var(RELEASES_VARIABLE)
        .unwrap_or_else(|_| format!("{REPOSITORY}/releases/latest/download"));
    // Next to the executable, so that the new one can take its place in one step.
    let folder = home.join(format!("new-{}", std::process::id()));
    fs::create_dir_all(&folder).map_err(|e| format!("cannot write to {}: {e}", home.display()))?;
    let result = (|| {
        let list = folder.join("version.txt");
        download(None, &format!("{releases}/version.txt"), &list)?;
        let newest = fs::read_to_string(&list).unwrap_or_default();
        let newest = newest.trim();
        let found = order(newest).ok_or("the release does not say its version")?;
        if Some(found) <= order(current) {
            println!("isimud is up to date, at {current}.");
            return Ok(());
        }
        if only_check {
            say_newer(newest);
            return Ok(());
        }
        let steps = Steps::new();
        say_start(steps.as_ref(), Some(current), newest);
        let new = unpack(steps.as_ref(), &releases, newest, &folder)?;
        replace(executable, || {
            fs::rename(&new, executable)
                .map_err(|e| format!("cannot replace {}: {e}", executable.display()))
        })?;
        fs::write(home.join(RELEASE), format!("{newest}\n"))
            .map_err(|e| format!("cannot write to {}: {e}", home.display()))?;
        let news = format!("{REPOSITORY}/releases/latest");
        say_end(steps.as_ref(), newest, &news);
        Ok(())
    })();
    let _ = fs::remove_dir_all(&folder);
    result
}

fn say_newer(version: &str) {
    println!("There is a newer isimud: {version}. Run `isimud update` to get it.");
}

fn say_start(steps: Option<&Steps>, from: Option<&str>, to: &str) {
    if let Some(steps) = steps {
        steps.title(from, to);
        return;
    }
    let from = from.map_or(String::new(), |from| format!("from {from} "));
    println!("Updating isimud {from}to {to}.");
}

fn say_end(steps: Option<&Steps>, version: &str, news: &str) {
    let text = format!("Updated isimud to {version}");
    match steps {
        Some(steps) => steps.end(&text, &format!("What is new: {news}")),
        None => println!("{text}."),
    }
}

/// What tells which of two versions is newer. Those with a word after the numbers, such as
/// `1.2.0-dev`, come before the release of these numbers. `None` if it is no version.
fn order(version: &str) -> Option<(Vec<u32>, bool)> {
    let (numbers, is_release) = match version.split_once('-') {
        Some((numbers, _)) => (numbers, false),
        None => (version, true),
    };
    let numbers: Result<_, _> = numbers.split('.').map(str::parse).collect();
    Some((numbers.ok()?, is_release))
}

/// Downloads a release and returns its executable, which runs and is of the version `newest`.
fn unpack(
    steps: Option<&Steps>,
    releases: &str,
    newest: &str,
    folder: &Path,
) -> Result<PathBuf, String> {
    let (os, arch) = (std::env::consts::OS, std::env::consts::ARCH);
    let ending = if cfg!(windows) { "zip" } else { "tar.gz" };
    let archive = folder.join(format!("isimud.{ending}"));
    let address = format!("{releases}/isimud-{os}-{arch}.{ending}");
    download(steps, &address, &archive)?;
    let mut tar = Command::new(tool("tar"));
    tar.arg("-xf").arg(&archive).arg("-C").arg(folder);
    let status = run(steps, "Unpacking", tar, |_, _| {})
        .map_err(|e| format!("cannot run `tar`, which updates need: {e}"))?;
    if !status.success() {
        return Err("the release could not be unpacked, so nothing has changed".to_string());
    }
    let name = format!("isimud{}", std::env::consts::EXE_SUFFIX);
    let new = folder.join("isimud").join("bin").join(name);
    let output = Command::new(&new).arg("--version").output();
    let version = output.map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string());
    if version.is_ok_and(|version| version == format!("isimud {newest}")) {
        Ok(new)
    } else {
        Err(format!(
            "the release is not isimud {newest} or does not run here, so nothing has changed"
        ))
    }
}

/// Runs a program, as a step if someone looks. What it says about a failure is shown.
fn run(
    steps: Option<&Steps>,
    name: &str,
    mut command: Command,
    progress: impl FnMut(Option<&str>, &mut Progress),
) -> std::io::Result<ExitStatus> {
    let Some(steps) = steps else {
        return command.status();
    };
    let (status, said) = steps.run(name, command, progress)?;
    if !status.success() {
        let lines = said.lines().filter(|line| !is_progress_of_cargo(line));
        let lines: Vec<_> = lines.collect();
        eprintln!("\n{}\n", lines.join("\n"));
    }
    Ok(status)
}

fn download(steps: Option<&Steps>, address: &str, file: &Path) -> Result<(), String> {
    let mut curl = Command::new(tool("curl"));
    curl.args(["--proto", "=https,file", "--fail", "--silent"])
        .args(["--show-error", "--location", "--output"])
        .arg(file)
        .arg(address);
    let size = |_: Option<&str>, progress: &mut Progress| {
        let size = fs::metadata(file).map_or(0, |found| found.len());
        // Tenths of a million bytes.
        let size = size / 100_000;
        progress.detail = format!("{}.{} MB", size / 10, size % 10);
    };
    let status = run(steps, "Downloading", curl, size)
        .map_err(|e| format!("cannot run `curl`, which updates need: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("cannot download {address}"))
    }
}

/// The path of a tool. On Windows, the one that comes with it: another `tar` in `PATH` may not
/// read zip files.
fn tool(name: &str) -> PathBuf {
    match std::env::var_os("SystemRoot") {
        Some(root) if cfg!(windows) => PathBuf::from(root)
            .join("System32")
            .join(format!("{name}.exe")),
        _ => PathBuf::from(name),
    }
}

/// Runs what puts a new executable in the place of `executable`, which stays if that fails.
fn replace(executable: &Path, install: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
    // Windows does not let a program that runs be replaced, but lets it be renamed.
    let aside = cfg!(windows).then(|| free_name(executable));
    if let Some(aside) = &aside {
        fs::rename(executable, aside)
            .map_err(|e| format!("cannot replace {}: {e}", executable.display()))?;
    }
    let result = install();
    if let (Some(aside), Err(_)) = (&aside, &result) {
        fs::rename(aside, executable).map_err(|e| {
            format!(
                "the update failed, and {} cannot go back to its place: {e}",
                aside.display()
            )
        })?;
    }
    result
}

/// A name for the old executable, next to the new one. Those left from earlier updates are
/// removed, unless they still run, as the one that an editor talks to can.
fn free_name(executable: &Path) -> PathBuf {
    let names = std::iter::once(String::new()).chain((1..).map(|number| number.to_string()));
    let mut names = names.map(|n| executable.with_file_name(format!("isimud.old{n}.exe")));
    names
        .find(|name| {
            let _ = fs::remove_file(name);
            !name.exists()
        })
        .expect("there is always another number")
}

/// Where cargo writes what it has installed in a folder.
const CARGO_LIST: &str = ".crates.toml";

/// Where the installers write the version of a release.
const RELEASE: &str = "release.txt";

/// Finds the installation, which has the executable in `bin`.
fn installed_in(executable: &Path) -> Option<Installed<'_>> {
    let bin = executable.parent()?;
    let home = bin.parent()?;
    if !bin.ends_with("bin") {
        None
    } else if home.join(RELEASE).is_file() {
        Some(Installed::Released(home))
    } else {
        let is_built = home.join(CARGO_LIST).is_file();
        is_built.then_some(Installed::Built(home))
    }
}

/// The commit in the list of cargo, which it has unless the source was a folder.
fn installed_commit(list: &str) -> Option<&str> {
    let line = list
        .lines()
        .find(|line| line.starts_with("\"isimud-cli "))?;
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

fn build(steps: Option<&Steps>, repository: &str, commit: &str, home: &Path) -> Result<(), String> {
    let mut cargo = Command::new("cargo");
    // Cargo would build in the folder for temporary files, which is often small and in memory.
    let own = std::env::var_os("CARGO_TARGET_DIR").is_none();
    let folder = home.join(format!("build-{}", std::process::id()));
    if own {
        cargo.env("CARGO_TARGET_DIR", &folder);
    }
    cargo
        .args(["install", "--locked", "--force", "--git", repository])
        .args(["--rev", commit, "--root"])
        .arg(home)
        .arg("isimud-cli")
        .env("PATH", path_with_cargo());
    if steps.is_some() {
        // It would leave out its bar, as it does not write to the terminal itself.
        cargo
            .env("CARGO_TERM_PROGRESS_WHEN", "always")
            .env("CARGO_TERM_PROGRESS_WIDTH", "120")
            .env("CARGO_TERM_COLOR", "never");
    }
    let status = run(steps, "Building", cargo, |line, progress| {
        if let Some(line) = line {
            progress_of_cargo(line, progress);
        }
    });
    if own {
        let _ = fs::remove_dir_all(&folder);
    }
    let status = status.map_err(|e| {
        format!("cannot run `cargo`, which builds isimud: {e}\nGet it from https://rustup.rs")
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
        let folder = std::env::temp_dir().join(format!("isimud-old-{}", std::process::id()));
        // What cannot be removed as a file stands for one that runs.
        fs::create_dir_all(folder.join("isimud.old.exe")).unwrap();
        fs::write(folder.join("isimud.old1.exe"), "").unwrap();
        let name = free_name(&folder.join("isimud.exe"));
        assert_eq!(name, folder.join("isimud.old1.exe"));
        assert!(!name.exists());
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn versions_have_an_order() {
        let sorted = [
            "0.9.0-dev",
            "0.9.0",
            "0.9.1",
            "0.10.0-dev",
            "0.10.0",
            "27.1.0",
        ];
        for pair in sorted.windows(2) {
            assert!(order(pair[0]) < order(pair[1]), "{pair:?}");
        }
        assert_eq!(order("<html>"), None);
        assert_eq!(order(""), None);
    }

    #[test]
    fn finds_the_commit_that_is_installed() {
        let commit = "0123456789abcdef0123456789abcdef01234567";
        let list = |source: &str| {
            format!(
                "[v1]\n\"other 1.0.0 (x)\" = [\"y\"]\n\"isimud-cli 0.1.0-dev ({source})\" = [\"isimud\"]\n"
            )
        };
        let git = list(&format!("git+https://example.com/a?rev={commit}#{commit}"));
        assert_eq!(installed_commit(&git), Some(commit));
        assert_eq!(
            installed_commit(&list("path+file:///home/a/isimud#0.1.0-dev")),
            None
        );
        assert_eq!(installed_commit(&list("path+file:///home/a/isimud")), None);
        assert_eq!(installed_commit(""), None);
    }
}
