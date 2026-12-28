//! `isimud convert`.

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use isimud_driver::{Error, Level, OpenFiles};

use crate::project::Start;
use crate::write_stdout;

/// What `isimud convert` was asked for.
pub struct Plan {
    pub input: PathBuf,
    pub level: Level,
    /// Whether the text comes from standard input, and goes to standard output.
    pub is_filter: bool,
}

pub fn run(plan: &Plan) -> Result<ExitCode, Error> {
    let imports = crate::project::imports(&plan.input, Start::Project)?;
    let mut open = OpenFiles::default();
    if plan.is_filter {
        open.add(&plan.input, crate::read_stdin()?);
    }
    let shown = plan.input.display();
    let level = plan.level.name();
    let text = isimud_driver::convert(&plan.input, &imports, &open, plan.level)?;
    if plan.is_filter {
        let text = text.map_or_else(|| open.read_main(&plan.input), Ok)?;
        return Ok(write_stdout(&text));
    }
    let Some(text) = text else {
        return Ok(write_stdout(&format!(
            "{shown} is already at the {level} level\n"
        )));
    };
    fs::write(&plan.input, text)
        .map_err(|e| Error::Environment(format!("cannot write `{shown}`: {e}")))?;
    Ok(write_stdout(&format!(
        "{shown} is now at the {level} level\n"
    )))
}
