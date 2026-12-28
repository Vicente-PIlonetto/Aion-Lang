//! Runs the tests of a file, each in a process of its own, so that one that panics does not
//! stop the others. See ADR 0056.

use std::path::Path;
use std::process::{Command, Stdio};

use crate::{
    Error, OpenFiles, Parts, Profile, Report, check_memory, exit_code, link, load, temporary,
};

/// How a test went.
#[derive(Debug)]
pub struct TestResult {
    pub passed: bool,
    /// What it wrote, and why it failed if it did not say.
    pub output: String,
}

/// The names of the tests in a file, in order. Only the file itself has to be free of errors
/// of syntax.
pub fn test_names(input: &Path) -> Result<Vec<String>, Error> {
    let program = load::parse_file(input)?;
    let tests = isimud_sema::tests(&program);
    Ok(tests.map(|function| function.name.text.clone()).collect())
}

/// Compiles a file and runs these tests of it, one after the other.
pub fn run_tests(
    input: &Path,
    parts: &Parts,
    names: &[String],
    profile: Profile,
    warn: Report,
    report: &mut dyn FnMut(&str, TestResult),
) -> Result<(), Error> {
    let loaded = load::load(input, &parts.imports, &OpenFiles::default())?;
    let program = isimud_sema::check_tests(&loaded.modules, names)
        .map_err(|diagnostics| load::program_error(diagnostics, &loaded.sources))?;
    warn(check_memory(&program, &loaded)?)?;
    let load::Loaded {
        sources, modules, ..
    } = loaded;
    let links = link::links(&modules, &sources, &parts.links)?;
    let temp = link::TempDir::new()?;
    let program = temporary(&program, &links, &sources, profile, &temp)?;
    for (index, name) in names.iter().enumerate() {
        let output = Command::new(&program)
            .arg(index.to_string())
            .stdin(Stdio::null())
            .output()
            .map_err(|e| Error::Environment(format!("cannot run the compiled tests: {e}")))?;
        let code = exit_code(output.status);
        let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
        end_line(&mut text);
        text += &String::from_utf8_lossy(&output.stderr);
        end_line(&mut text);
        let passed = code == isimud_codegen::TEST_PASSED;
        // A panic and an error that nothing handled say what happened.
        if !passed && (code != 101 || output.stderr.is_empty()) {
            text += &format!("the test ended the program, with code {code}\n");
        }
        report(
            name,
            TestResult {
                passed,
                output: text,
            },
        );
    }
    Ok(())
}

fn end_line(text: &mut String) {
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
}
