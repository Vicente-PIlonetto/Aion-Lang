//! Changes the dependencies in an `aion.toml`, and nothing else in it.

use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::manifest::{Dependency, Manifest, Remote, Source, check_import};
use crate::resolve::{Mode, Resolved, resolve};
use crate::{FILE, Project, git, read_manifest, toml};

/// What `aion add` was asked for.
pub struct Addition {
    /// A folder, from where the command runs, or the address of a repository.
    pub place: String,
    /// By which to import it, if not by its own name.
    pub name: Option<String>,
    pub tag: Option<String>,
    pub branch: Option<String>,
    pub rev: Option<String>,
    pub allows_build: bool,
}

/// Adds a package, and returns what to tell about it.
pub fn add(project: &Project, wanted: Addition) -> Result<String, String> {
    let is_url = wanted.place.contains("://") || wanted.place.starts_with("git@");
    let (source, folder) = if is_url {
        let remote = Remote::new(wanted.place, wanted.tag, wanted.branch, wanted.rev)?;
        let commit = git::download(&remote)?;
        let folder = git::folder_of(&remote.url, &commit)?;
        (Source::Git(remote), folder)
    } else {
        if wanted.tag.is_some() || wanted.branch.is_some() || wanted.rev.is_some() {
            return Err("`--tag`, `--branch` and `--rev` are for repositories".to_string());
        }
        if wanted.allows_build {
            return Err("`--allow-build` is for repositories".to_string());
        }
        let folder = PathBuf::from(&wanted.place);
        if !folder.is_dir() {
            return Err(format!("there is no folder `{}`", wanted.place));
        }
        let path = path_between(&project.root, &folder)?;
        (Source::Folder(path), folder)
    };
    let found = read_manifest(&folder)?.ok_or_else(|| {
        format!(
            "`{}` has no `{FILE}`, so it is no package",
            folder.display()
        )
    })?;
    if found.lib.is_none() {
        let name = &found.name;
        return Err(format!("`{name}` is a program, so it cannot be imported"));
    }
    let name = wanted.name.unwrap_or_else(|| found.name.replace('-', "_"));
    check_import(&name).map_err(|e| format!("{e}. Choose a name with `--name`"))?;
    let known = &project.manifest.dependencies;
    if known.iter().any(|dependency| dependency.name == name) {
        return Err(format!(
            "there is already a dependency `{name}`; remove it first, or choose another name \
             with `--name`"
        ));
    }
    let dependency = Dependency {
        name: name.clone(),
        source,
        allows_build: wanted.allows_build,
    };
    let resolved = change(project, |text| with(text, &dependency.to_line()))?;

    let mut told = format!("Added {}. Use it with: import {name}\n", found.title());
    if let Err(error) = resolved.check_trust() {
        told += &format!("note: {error}\n");
    }
    Ok(told)
}

/// Takes out the package that is imported by this name.
pub fn remove(project: &Project, name: &str) -> Result<String, String> {
    let known = &project.manifest.dependencies;
    if !known.iter().any(|dependency| dependency.name == name) {
        return Err(format!("there is no dependency `{name}`"));
    }
    change(project, |text| without(text, name))?;
    Ok(format!("Removed `{name}`.\n"))
}

/// Writes the changed file only if the project still works out.
fn change(
    project: &Project,
    edit: impl Fn(&str) -> Result<String, String>,
) -> Result<Resolved, String> {
    let path = project.root.join(FILE);
    let failed = |what: &str, e| format!("cannot {what} `{}`: {e}", path.display());
    let old = fs::read_to_string(&path).map_err(|e| failed("read", e))?;
    let new = edit(&old)?;
    let changed = Project {
        root: project.root.clone(),
        manifest: Manifest::parse(&new).map_err(|e| format!("`{}`: {e}", path.display()))?,
    };
    let resolved = resolve(&changed, Mode::Fetch)?;
    fs::write(&path, new).map_err(|e| failed("write", e))?;
    resolved.save()?;
    Ok(resolved)
}

/// The text with one more line under `[dependencies]`.
fn with(text: &str, line: &str) -> Result<String, String> {
    let end = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let tables = toml::parse(text)?;
    let Some(table) = tables.iter().find(|table| table.name == "dependencies") else {
        let gap = if text.is_empty() || text.ends_with('\n') {
            ""
        } else {
            end
        };
        return Ok(format!("{text}{gap}{end}[dependencies]{end}{line}{end}"));
    };
    let last = table
        .entries
        .last()
        .map_or(table.line, |entry| entry.lines.1);
    let mut lines: Vec<_> = text.split_inclusive('\n').map(String::from).collect();
    if !lines[last - 1].ends_with('\n') {
        lines[last - 1] += end;
    }
    lines.insert(last, format!("{line}{end}"));
    Ok(lines.concat())
}

/// The text without a dependency.
fn without(text: &str, name: &str) -> Result<String, String> {
    let tables = toml::parse(text)?;
    let table = tables.iter().find(|table| table.name == "dependencies");
    let table = table.ok_or("there are no dependencies")?;
    let entry = table.entries.iter().find(|entry| entry.key == name);
    let (first, last) = entry.ok_or("there is no such dependency")?.lines;
    let lines = text.split_inclusive('\n').enumerate();
    let kept = lines.filter(|(index, _)| !(first..=last).contains(&(index + 1)));
    Ok(kept.map(|(_, line)| line).collect())
}

/// How to go from one folder to another, with `/` on every system.
fn path_between(from: &Path, to: &Path) -> Result<String, String> {
    let whole = |path: &Path| {
        let found = Path::new(".").join(path).canonicalize();
        found.map_err(|e| format!("cannot find `{}`: {e}", path.display()))
    };
    let (from, to) = (whole(from)?, whole(to)?);
    let shared = from
        .components()
        .zip(to.components())
        .take_while(|(a, b)| a == b)
        .count();
    if from == to {
        return Err("a project cannot depend on itself".to_string());
    }
    let up = from.components().skip(shared);
    if shared == 0 || up.clone().any(|part| matches!(part, Component::Prefix(_))) {
        return Err(format!("`{}` is on another drive", to.display()));
    }
    let mut parts = vec!["..".to_string(); up.count()];
    for part in to.components().skip(shared) {
        let part = part.as_os_str().to_str();
        parts.push(part.ok_or("the path is not valid UTF-8")?.to_string());
    }
    Ok(parts.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rest_of_the_file_stays() {
        let text = "[package]\nname = \"a\"";
        let one = with(text, "x = 1").unwrap();
        assert_eq!(one, "[package]\nname = \"a\"\n\n[dependencies]\nx = 1\n");
        let text = "[dependencies] # mine\r\na = {\r\n}\r\n# after\r\n[c]\r\n";
        assert!(with(text, "x = 1").is_err());
        let text = "[dependencies] # mine\r\na = [\r\n]\r\n# after\r\n\r\n[c]\r\n";
        let more = with(text, "x = 'b'").unwrap();
        assert_eq!(
            more,
            "[dependencies] # mine\r\na = [\r\n]\r\nx = 'b'\r\n# after\r\n\r\n[c]\r\n"
        );
        assert_eq!(without(&more, "x").unwrap(), text);
        assert_eq!(
            without(text, "a").unwrap(),
            "[dependencies] # mine\r\n# after\r\n\r\n[c]\r\n"
        );
        assert_eq!(
            with("[dependencies]", "x = 1").unwrap(),
            "[dependencies]\nx = 1\n"
        );
    }
}
