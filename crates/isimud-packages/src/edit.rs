//! Changes the dependencies in an `isimud.toml`, and nothing else in it.

use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::installs::{Language, Requirement};
use crate::manifest::{Dependency, Manifest, Remote, Source, check_import};
use crate::resolve::{Mode, Resolved, resolve};
use crate::{FILE, Project, git, read_manifest, toml};

/// What `isimud add` was asked for.
pub struct Addition {
    /// A folder, from where the command runs, the address of a repository, or a package of
    /// another language, such as `python.numpy`.
    pub place: String,
    /// By which to import it, if not by its own name.
    pub name: Option<String>,
    pub tag: Option<String>,
    pub branch: Option<String>,
    pub rev: Option<String>,
    pub version: Option<String>,
    pub allows_build: bool,
}

/// Adds a package, and returns what to tell about it.
pub fn add(project: &Project, wanted: Addition) -> Result<String, String> {
    if let Some((language, name)) = Language::of_place(&wanted.place) {
        return add_installed(project, language, name, &wanted);
    }
    if wanted.version.is_some() {
        return Err("`--version` is for packages of `python.` and `javascript.`".to_string());
    }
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
    let resolved = change(project, |text| {
        with(text, "dependencies", &dependency.to_line())
    })?;

    let mut told = format!("Added {}. Use it with: import {name}\n", found.title());
    if let Err(error) = resolved.check_trust() {
        told += &format!("note: {error}\n");
    }
    Ok(told)
}

fn add_installed(
    project: &Project,
    language: Language,
    name: &str,
    wanted: &Addition,
) -> Result<String, String> {
    let options = [&wanted.name, &wanted.tag, &wanted.branch, &wanted.rev];
    if options.into_iter().any(Option::is_some) {
        return Err(
            "`--name`, `--tag`, `--branch` and `--rev` are for packages of Isimud".to_string(),
        );
    }
    let known = project.manifest.of(language);
    if known.iter().any(|old| language.is_same(&old.name, name)) {
        return Err(format!(
            "there is already a package `{name}` of {}; remove it first, or change its version in \
             `{FILE}`",
            language.name()
        ));
    }
    let version = wanted.version.as_deref().unwrap_or("*");
    let mut requirement = Requirement::new(language, name, version, wanted.allows_build)?;
    let edit = |requirement: &Requirement| {
        let line = requirement.to_line();
        move |text: &str| with(text, language.key(), &line)
    };
    let (_, resolved) = tried(project, edit(&requirement))?;
    resolved.install(false)?;
    let versions = resolved.versions(language)?;
    let found = versions
        .iter()
        .find(|(one, _)| language.is_same(one, name))
        .map(|(_, version)| version.clone())
        .ok_or_else(|| format!("`{name}` was installed, but its version was not found"))?;
    if wanted.version.is_none() {
        // As new as this one, and for npm without what would break it.
        requirement.version = match language {
            Language::Python => format!(">={found}"),
            Language::JavaScript => format!("^{found}"),
        };
    }
    // Only the version in `isimud.toml` is another one now.
    change(project, edit(&requirement))?.install_and(false, |_| {})?;

    let import = name.replace('-', "_");
    let use_it = if isimud_driver::is_name(&import) {
        format!("import {}.{import}", language.key())
    } else {
        format!("{}.load(\"{name}\"), of std.{0}", language.key())
    };
    Ok(format!("Added `{name}` {found}. Use it with: {use_it}\n"))
}

/// Takes out the package that is imported by this name.
pub fn remove(project: &Project, name: &str) -> Result<String, String> {
    if let Some((language, name)) = Language::of_place(name) {
        let known = project.manifest.of(language);
        let known = known.iter().find(|one| language.is_same(&one.name, name));
        let Some(known) = known else {
            let language = language.name();
            return Err(format!("there is no package `{name}` of {language}"));
        };
        change(project, |text| without(text, language.key(), &known.name))?.install(false)?;
        return Ok(format!("Removed `{}.{}`.\n", language.key(), known.name));
    }
    let known = &project.manifest.dependencies;
    if !known.iter().any(|dependency| dependency.name == name) {
        return Err(format!("there is no dependency `{name}`"));
    }
    change(project, |text| without(text, "dependencies", name))?;
    Ok(format!("Removed `{name}`.\n"))
}

/// Writes the changed file only if the project still works out.
fn change(
    project: &Project,
    edit: impl Fn(&str) -> Result<String, String>,
) -> Result<Resolved, String> {
    let path = project.root.join(FILE);
    let (new, resolved) = tried(project, edit)?;
    fs::write(&path, new).map_err(|e| format!("cannot write `{}`: {e}", path.display()))?;
    resolved.save()?;
    Ok(resolved)
}

/// The changed text and the project that it makes, without writing anything.
fn tried(
    project: &Project,
    edit: impl Fn(&str) -> Result<String, String>,
) -> Result<(String, Resolved), String> {
    let path = project.root.join(FILE);
    let old =
        fs::read_to_string(&path).map_err(|e| format!("cannot read `{}`: {e}", path.display()))?;
    let new = edit(&old)?;
    let changed = Project {
        root: project.root.clone(),
        manifest: Manifest::parse(&new).map_err(|e| format!("`{}`: {e}", path.display()))?,
    };
    let resolved = resolve(&changed, Mode::Fetch)?;
    Ok((new, resolved))
}

/// The text with one more line under a table.
fn with(text: &str, name: &str, line: &str) -> Result<String, String> {
    let end = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let tables = toml::parse(text)?;
    let Some(table) = tables.iter().find(|table| table.name == name) else {
        let gap = if text.is_empty() || text.ends_with('\n') {
            ""
        } else {
            end
        };
        return Ok(format!("{text}{gap}{end}[{name}]{end}{line}{end}"));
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

/// The text without a line of a table.
fn without(text: &str, table: &str, name: &str) -> Result<String, String> {
    let tables = toml::parse(text)?;
    let table = tables.iter().find(|one| one.name == table);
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
        let one = with(text, "dependencies", "x = 1").unwrap();
        assert_eq!(one, "[package]\nname = \"a\"\n\n[dependencies]\nx = 1\n");
        let text = "[dependencies] # mine\r\na = {\r\n}\r\n# after\r\n[c]\r\n";
        assert!(with(text, "dependencies", "x = 1").is_err());
        let text = "[dependencies] # mine\r\na = [\r\n]\r\n# after\r\n\r\n[c]\r\n";
        let more = with(text, "dependencies", "x = 'b'").unwrap();
        assert_eq!(
            more,
            "[dependencies] # mine\r\na = [\r\n]\r\nx = 'b'\r\n# after\r\n\r\n[c]\r\n"
        );
        assert_eq!(without(&more, "dependencies", "x").unwrap(), text);
        assert_eq!(
            without(text, "dependencies", "a").unwrap(),
            "[dependencies] # mine\r\n# after\r\n\r\n[c]\r\n"
        );
        assert_eq!(
            with("[dependencies]", "dependencies", "x = 1").unwrap(),
            "[dependencies]\nx = 1\n"
        );
    }
}
