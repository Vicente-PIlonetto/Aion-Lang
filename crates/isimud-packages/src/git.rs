//! Packages from repositories. Each commit gets a folder of its own, which does not change.

use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::manifest::{Reference, Remote};

/// Where a commit is, or would be once downloaded.
pub fn folder_of(url: &str, commit: &str) -> Result<PathBuf, String> {
    Ok(repository_folder(url)?.join(commit))
}

fn repository_folder(url: &str) -> Result<PathBuf, String> {
    let packages = std::env::var_os("ISIMUD_PACKAGES").filter(|path| !path.is_empty());
    let packages = match packages {
        Some(chosen) => {
            std::path::absolute(chosen).map_err(|e| format!("`ISIMUD_PACKAGES`: {e}"))?
        }
        None => isimud_driver::cache_folder()
            .ok_or("there is no folder for packages; set `ISIMUD_PACKAGES` to one")?
            .join("packages"),
    };
    let mut hasher = DefaultHasher::new();
    url.hash(&mut hasher);
    // The name is only for people who look there.
    let name = url.rsplit(['/', ':']).next().unwrap_or_default();
    let name = name.trim_end_matches(".git").chars();
    let name: String = name
        .filter(|c| c.is_ascii_alphanumeric() || "_-".contains(*c))
        .take(40)
        .collect();
    Ok(packages.join(format!("{name}-{:016x}", hasher.finish())))
}

/// Downloads what a reference leads to now, and returns the commit.
pub fn download(remote: &Remote) -> Result<String, String> {
    let wanted = match &remote.reference {
        Reference::Newest => "HEAD".to_string(),
        Reference::Tag(name) => format!("refs/tags/{name}"),
        Reference::Branch(name) => format!("refs/heads/{name}"),
        Reference::Commit(commit) => commit.clone(),
    };
    get(&remote.url, &wanted)
}

/// Downloads a commit.
pub fn download_commit(url: &str, commit: &str) -> Result<(), String> {
    get(url, commit).map(|_| ())
}

fn get(url: &str, wanted: &str) -> Result<String, String> {
    eprintln!("Downloading {url}");
    let repository = repository_folder(url)?;
    let part = Part(repository.join(format!("part-{}", std::process::id())));
    // One that was stopped can have left it.
    let _ = fs::remove_dir_all(&part.0);
    fs::create_dir_all(&part.0)
        .map_err(|e| format!("cannot create `{}`: {e}", part.0.display()))?;
    let failed = |e: String| format!("cannot download {url}: {e}");
    git(&part.0, &["init", "-q"]).map_err(failed)?;
    let only = [
        "fetch",
        "-q",
        "--depth",
        "1",
        "--no-tags",
        "--",
        url,
        wanted,
    ];
    if let Err(error) = git(&part.0, &only) {
        // Some servers give only what a branch or tag leads to.
        let all = [
            "fetch",
            "-q",
            "--",
            url,
            "+refs/heads/*:refs/remotes/origin/*",
        ];
        let is_commit = crate::manifest::is_commit(wanted);
        if !is_commit || git(&part.0, &all).is_err() {
            return Err(failed(error));
        }
    } else {
        git(&part.0, &["update-ref", "refs/isimud/found", "FETCH_HEAD"]).map_err(failed)?;
    }
    let found = if crate::manifest::is_commit(wanted) {
        wanted
    } else {
        "refs/isimud/found"
    };
    let commit = git(
        &part.0,
        &["rev-parse", "--verify", &format!("{found}^{{commit}}")],
    );
    let commit = commit.map_err(failed)?.trim().to_string();
    let place = repository.join(&commit);
    if place.is_dir() {
        return Ok(commit);
    }
    git(&part.0, &["checkout", "-q", "--detach", &commit]).map_err(failed)?;
    // Only the files are needed from here on.
    let _ = fs::remove_dir_all(part.0.join(".git"));
    if let Err(e) = fs::rename(&part.0, &place) {
        // Another process can have been faster.
        if !place.is_dir() {
            return Err(failed(e.to_string()));
        }
    }
    Ok(commit)
}

/// A folder that goes away unless it was renamed.
struct Part(PathBuf);

impl Drop for Part {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
        // This only works if there is nothing else in it.
        if let Some(repository) = self.0.parent() {
            let _ = fs::remove_dir(repository);
        }
    }
}

fn git(folder: &Path, args: &[&str]) -> Result<String, String> {
    let mut command = Command::new("git");
    command
        .current_dir(folder)
        // Files are the same on every system.
        .args([
            "-c",
            "core.autocrlf=false",
            "-c",
            "advice.detachedHead=false",
        ])
        .args(args)
        .env("GIT_ALLOW_PROTOCOL", "https:ssh:file")
        .stdin(Stdio::null());
    // Git sets these for what it runs, such as hooks, and then they lead to another repository.
    for name in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_PREFIX"] {
        command.env_remove(name);
    }
    let out = command
        .output()
        .map_err(|e| format!("cannot run Git, which packages need: {e}"))?;
    if out.status.success() {
        return Ok(String::from_utf8_lossy(&out.stdout).into_owned());
    }
    let error = String::from_utf8_lossy(&out.stderr);
    Err(error.trim().trim_start_matches("fatal: ").to_string())
}
