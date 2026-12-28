//! `isimud fmt`.

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use isimud_driver::{Error, OpenFiles};

use crate::{files, write_stdout};

/// What `isimud fmt` was asked for.
pub struct Plan {
    pub paths: Vec<PathBuf>,
    /// Whether to only say which files would change.
    pub only_check: bool,
    /// Whether the text comes from standard input, and goes to standard output.
    pub is_filter: bool,
}

pub fn run(plan: &Plan) -> Result<ExitCode, Error> {
    if plan.is_filter {
        let text = crate::read_stdin()?;
        let name = PathBuf::from("standard input");
        let mut open = OpenFiles::default();
        open.add(&name, text.clone());
        let formatted = isimud_driver::format(&name, &open)?;
        return Ok(write_stdout(&formatted.unwrap_or(text)));
    }

    let files = files::find(&plan.paths)?;
    if files.is_empty() {
        let places = files::describe(&plan.paths);
        let message = format!("there are no source files in {places}");
        return Err(Error::Environment(message));
    }
    let mut is_fine = true;
    for file in &files {
        // An error in one file is no reason to leave the others.
        match isimud_driver::format(file, &OpenFiles::default()) {
            Ok(None) => {}
            Ok(Some(_)) if plan.only_check => {
                write_stdout(&format!("{} is not formatted\n", file.display()));
                is_fine = false;
            }
            Ok(Some(text)) => {
                fs::write(file, text).map_err(|e| {
                    Error::Environment(format!("cannot write `{}`: {e}", file.display()))
                })?;
                write_stdout(&format!("Formatted {}\n", file.display()));
            }
            Err(error) => {
                crate::show_error(error);
                is_fine = false;
            }
        }
    }
    Ok(if is_fine {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
