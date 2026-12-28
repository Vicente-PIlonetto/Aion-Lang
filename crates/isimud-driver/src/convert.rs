//! Changes the level of a file. See ADR 0077.

use std::path::Path;

use isimud_ast::{Level, Stmt};
use isimud_convert::{Input, Step};

use crate::{CheckOptions, Error, Imports, OpenFiles, check, load};

/// The text of a file at another level. `None` if it has that level already. The file has to be
/// free of errors, and so is the text.
pub fn convert(
    input: &Path,
    imports: &Imports,
    open: &OpenFiles,
    level: Level,
) -> Result<Option<String>, Error> {
    let mut text = open.read_main(input)?;
    let program = load::parse_text(input, text.clone())?;
    if program.level == level {
        return Ok(None);
    }
    let is_module = is_module(&program);
    checked(input, imports, open, &text, is_module)?;
    for step in Step::between(program.level, level) {
        text = one_level(input, imports, open, &text, *step, is_module)?;
    }
    Ok(Some(text))
}

/// Whether a file only has things for other files.
fn is_module(program: &isimud_ast::Program) -> bool {
    program.functions.iter().all(|function| {
        let mut statements = function.body.statements.iter();
        let declares = |statement: &Stmt| {
            matches!(
                statement,
                Stmt::Let { .. } | Stmt::Assign { op: None, .. } | Stmt::Declare { .. }
            )
        };
        if function.is_script {
            statements.all(declares)
        } else {
            function.name.text != "main" || function.owner.is_some()
        }
    })
}

fn checked(
    input: &Path,
    imports: &Imports,
    open: &OpenFiles,
    text: &str,
    is_module: bool,
) -> Result<(), Error> {
    let mut open = open.clone();
    open.add(input, text.to_string());
    let options = CheckOptions {
        open,
        imports: imports.clone(),
        is_module,
        target: None,
    };
    check(input, options).map(|_| ())
}

fn one_level(
    input: &Path,
    imports: &Imports,
    open: &OpenFiles,
    text: &str,
    step: Step,
    is_module: bool,
) -> Result<String, Error> {
    let spread;
    let text = if step == Step::MediumToHigh {
        let program = load::parse_text(input, text.to_string())?;
        spread = isimud_convert::spread(text, &program);
        spread.as_str()
    } else {
        text
    };
    let mut open = open.clone();
    open.add(input, text.to_string());
    let loaded = load::load(input, imports, &open)?;
    let facts = isimud_sema::facts(&loaded.modules);
    let (_, builtins) = load::LIBRARY[0];
    let mut first = None;
    // Numbers only keep a size that the file does not name if something needs it.
    for is_exact in [false, true] {
        let input_text = Input {
            text,
            program: &loaded.modules[0].program,
            facts: &facts,
            builtins,
            is_exact,
        };
        let new = isimud_convert::convert(&input_text, step).map_err(|stops| {
            let stops = stops.into_iter().map(|stop| (0, stop)).collect();
            load::program_error(stops, &loaded.sources)
        })?;
        match with_imports(input, imports, &open, new, is_module) {
            Ok(text) => return Ok(text),
            Err(error) => {
                first.get_or_insert(error);
            }
        }
        if step != Step::LowToMedium {
            break;
        }
    }
    let shown = match first {
        Some(Error::Program(problems)) => {
            let shown = problems.iter().map(crate::Problem::render);
            shown.collect::<Vec<_>>().join("\n")
        }
        Some(Error::Environment(message)) => message,
        None => String::new(),
    };
    let why = format!(
        "`{}` was not changed, as it would have errors at the {} level:",
        input.display(),
        step.level().name()
    );
    let why = crate::translate_for(text, &why);
    Err(Error::Environment(format!("{why}\n\n{shown}")))
}

/// Checks the text, and adds the module for strings if only that is missing.
fn with_imports(
    input: &Path,
    imports: &Imports,
    open: &OpenFiles,
    text: String,
    is_module: bool,
) -> Result<String, Error> {
    let Err(error) = checked(input, imports, open, &text, is_module) else {
        return Ok(text);
    };
    let needs_strings = match &error {
        Error::Program(problems) => problems
            .iter()
            .any(|problem| problem.message().contains(" std.string`")),
        Error::Environment(_) => false,
    };
    let edit = needs_strings.then(|| isimud_format::import(&text, "string"));
    let Some(edit) = edit.flatten() else {
        return Err(error);
    };
    let mut text = text;
    text.replace_range(edit.start..edit.end, &edit.text);
    let text = isimud_format::format(&text).unwrap_or(text);
    checked(input, imports, open, &text, is_module)?;
    Ok(text)
}
