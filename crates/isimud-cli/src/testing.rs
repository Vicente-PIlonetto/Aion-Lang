//! `isimud test`.

use std::path::PathBuf;
use std::process::ExitCode;

use isimud_driver::{Error, Profile, run_tests, test_names};

use crate::{files, project, write_stdout};

/// What `isimud test` was asked for.
pub struct Plan {
    pub paths: Vec<PathBuf>,
    /// Only the tests with this in their names.
    pub only: Option<String>,
    pub profile: Profile,
    /// Whether a file with warnings counts as one that does not compile.
    pub is_strict: bool,
}

pub fn run(plan: &Plan) -> Result<ExitCode, Error> {
    let files = files::find(&plan.paths)?;
    let (mut passed, mut broken) = (0, 0);
    let mut failures = Vec::new();
    let mut known = project::KnownParts::default();
    let mut warn = crate::warn(plan.is_strict);
    for file in &files {
        let show = |error| {
            write_stdout(&format!("{}\n  does not compile\n", file.display()));
            crate::show_error(error);
        };
        let mut names = match test_names(file) {
            Ok(names) => names,
            Err(error) => {
                show(error);
                broken += 1;
                continue;
            }
        };
        if let Some(only) = &plan.only {
            names.retain(|name| name.contains(only));
        }
        if names.is_empty() {
            continue;
        }
        let parts = known.of(file, plan.profile)?;
        let mut is_first = true;
        let warn = &mut warn;
        let result = run_tests(
            file,
            &parts,
            &names,
            plan.profile,
            warn,
            &mut |name, result| {
                let title = if std::mem::take(&mut is_first) {
                    format!("{}\n", file.display())
                } else {
                    String::new()
                };
                let word = if result.passed { "ok    " } else { "failed" };
                write_stdout(&format!("{title}  {word}  {name}\n"));
                if result.passed {
                    passed += 1;
                } else {
                    failures.push((name.to_string(), file, result.output));
                }
            },
        );
        match result {
            Ok(()) => {}
            Err(error @ Error::Program(_)) => {
                show(error);
                broken += 1;
            }
            Err(error) => return Err(error),
        }
    }

    if passed + failures.len() + broken == 0 {
        return Err(Error::Environment(nothing_found(plan)));
    }
    let mut text = String::new();
    for (name, file, output) in &failures {
        text += &format!("\n{name}, in {}:\n", file.display());
        for line in output.lines() {
            text += format!("  {line}").trim_end();
            text.push('\n');
        }
    }
    text += &format!("\n{passed} passed");
    if !failures.is_empty() || broken > 0 {
        text += &format!(", {} failed", failures.len());
    }
    match broken {
        0 => {}
        1 => text += ", 1 file does not compile",
        _ => text += &format!(", {broken} files do not compile"),
    }
    text.push('\n');
    let written = write_stdout(&text);
    Ok(if failures.is_empty() && broken == 0 {
        written
    } else {
        ExitCode::FAILURE
    })
}

fn nothing_found(plan: &Plan) -> String {
    let places = files::describe(&plan.paths);
    match &plan.only {
        Some(only) => format!("there are no tests in {places} with `{only}` in their name"),
        None => format!(
            "there are no tests in {places}\n  = help: a test is a function whose name starts \
             with `test_`"
        ),
    }
}
