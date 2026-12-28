//! The `isimud` command line tool.

mod convert;
mod debug;
mod files;
mod format;
mod project;
mod renamed;
mod steps;
mod testing;
mod update;
mod welcome;

use std::collections::HashSet;
use std::ffi::{OsStr, OsString};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use isimud_driver::{CheckOptions, Kind, Level, OpenFiles, Parts, Problem, Profile, Target, Usage};
use project::Start;

const HELP: &str = "\
The Isimud compiler

Usage:
  isimud build <file> [-o <path>]   Compile to a native executable
  isimud build <file> --shared      Compile to a library that C can use
  isimud build <file> --emit-llvm   Print the generated LLVM IR instead
  isimud build <file> --emit-asm    Write the assembly of the processor instead, to build/<name>.s
  isimud run <file> [arguments]     Compile and run with these arguments
  isimud profile <file> [arguments] Run and note what the program does most, for `--profile`
  isimud debug <file> [arguments]   Compile and open in gdb, on Linux
  isimud check <file> [options]     Report errors without compiling
  isimud test [paths] [options]     Run the tests of these files and folders
  isimud bind <header> [--from <name>] [-o <path>] [-- <options of clang>]
                                    Write the declarations of a C header in Isimud
  isimud fmt [paths] [--check]      Write files with the usual spaces and indentation
  isimud convert <file> --to <level>
                                    Write a file at another level: high, medium or low
  isimud init [folder]              Make a project here, or in this folder
  isimud new <folder>               Make a project in a new folder
  isimud add <folder or address>    Use a package, from a folder or a Git repository
           [--name <name>] [--tag <tag> | --branch <branch> | --rev <commit>]
           [--allow-build]
  isimud add python.<name>          Use a package of Python, with pip
  isimud add javascript.<name>      Use a package of JavaScript, with npm
           [--version <version>] [--allow-build]
  isimud remove <name>              Stop using a package
  isimud fetch [--update]           Download the packages, or look for newer ones
  isimud clean                      Delete what was built
  isimud complete <file> --at <line>:<column> [--stdin]
                                    List what fits there, for editors
  isimud lsp                        Start the language server, which editors talk to
  isimud update [--check]           Get the newest version, or only look for one
  isimud about                      Show the version, system and links

In a project, `build`, `run`, `check`, `test` and `fmt` need no file. To pass arguments to its
program, write them after `--`, as in `isimud run -- one two`.

Options:
  --target <name> For build and check: a machine without an operating system, which is
                  x86_64-none or aarch64-none
  -o <path>       Where to write the executable (default: build/<name>)
  --release       For build, run and test: take longer to compile, for a program that is faster.
                  For run it goes before the file, as what follows is for the program
  --small         For build, run and test: like `--release`, but for a program that is small
  --profile <file>
                  For build, with `--release` or `--small`: make faster what this file, from
                  `isimud profile`, says that the program does most
  --strict        For build, run, check and test: fail if there are warnings. For run it goes before
                  the file
  --script        For debug: only print what shows the values of Isimud in gdb, for editors
  --only <text>   For test: only those with this in their name
  --check         For update: only say whether there is a newer version. For fmt: only say which
                  files would change, and fail if any would
  --to <level>    For convert: the level to write the file at
  --level <name>  For init and new: high, medium or low (default: high)
  --lib           For init and new: a library, which other projects can use
  --name <name>   For init and new: the name of the project (default: that of the folder).
                  For add: the name to import the package by (default: its own)
  --no-git        For init and new: do not start a Git repository
  --module        For check: the file needs no `main`
  --stdin         For check and complete: read the text of the file from standard input. For fmt
                  and convert: change that and write it to standard output
  --open-files    For check and complete: read from standard input every file that an editor has
                  open, each after a line with its size in bytes and its path
  --json          For check: print each error and warning as a line of JSON
  -h, --help      Show this help
  -V, --version   Show the version

Environment:
  ISIMUD_CLANG      The clang to use (default: clang)
  ISIMUD_CACHE      Where to keep what was compiled (default: a folder of your user)
  NO_COLOR        Turns off the colors of `isimud` and `isimud about`
";

/// Commands of the planned tool. Naming them gives a better error than
/// "unknown command".
const PLANNED: &[&str] = &["bench", "lint", "doc", "repl", "publish"];

enum Command {
    Welcome,
    About,
    Update {
        only_check: bool,
    },
    Help,
    Version,
    CreateProject(project::Plan),
    Debug {
        input: PathBuf,
        output: PathBuf,
        args: Vec<String>,
    },
    NoteUsage {
        input: PathBuf,
        output: PathBuf,
        args: Vec<String>,
    },
    DebugScript,
    AddPackage(isimud_packages::Addition),
    RemovePackage(String),
    Fetch {
        updates: bool,
    },
    Clean,
    /// The project of this folder cannot be used, for this reason.
    BrokenProject(String),
    Build {
        input: PathBuf,
        output: PathBuf,
        kind: Kind,
        profile: Profile,
        usage: Usage,
        is_strict: bool,
    },
    EmitLlvm {
        input: PathBuf,
        kind: Kind,
        is_strict: bool,
    },
    EmitAssembly {
        input: PathBuf,
        output: PathBuf,
        kind: Kind,
        profile: Profile,
        is_strict: bool,
    },
    Bind {
        header: String,
        from: Vec<String>,
        output: Option<PathBuf>,
        options: Vec<String>,
    },
    Run {
        input: PathBuf,
        args: Vec<String>,
        profile: Profile,
        is_strict: bool,
    },
    Serve,
    Test(testing::Plan),
    Format(format::Plan),
    Convert(convert::Plan),
    Check {
        input: PathBuf,
        is_module: bool,
        input_has: InputHas,
        is_json: bool,
        is_strict: bool,
        target: Option<Target>,
    },
    Complete {
        input: PathBuf,
        line: usize,
        column: usize,
        input_has: InputHas,
    },
}

/// What the standard input of `check` and `complete` has.
#[derive(Clone, Copy, PartialEq)]
enum InputHas {
    Nothing,
    /// The text of the main file.
    Text,
    /// Each file that an editor has open, after a line with its size in bytes and its path.
    OpenFiles,
}

impl InputHas {
    /// Notes an option that says it.
    fn set(&mut self, option: Self) -> Result<(), String> {
        if *self != Self::Nothing && *self != option {
            return Err("`--stdin` cannot be combined with `--open-files`".to_string());
        }
        *self = option;
        Ok(())
    }

    fn read(self, input: &Path) -> Result<OpenFiles, isimud_driver::Error> {
        let mut open = OpenFiles::default();
        match self {
            Self::Nothing => {}
            Self::Text => open.add(input, read_stdin()?),
            Self::OpenFiles => {
                let text = read_stdin()?;
                let mut rest = text.as_str();
                while !rest.is_empty() || text.is_empty() {
                    let (path, content, after) = next_file(rest).ok_or_else(|| {
                        isimud_driver::Error::Environment(
                            "standard input does not have the open files, each after a line \
                             with its size in bytes and its path"
                                .to_string(),
                        )
                    })?;
                    open.add(Path::new(path), content.to_string());
                    rest = after;
                }
            }
        }
        Ok(open)
    }
}

/// The path and text of the first of the open files, and what comes after it.
fn next_file(text: &str) -> Option<(&str, &str, &str)> {
    let (line, rest) = text.split_once('\n')?;
    let (size, path) = line.split_once(' ')?;
    let (content, after) = rest.split_at_checked(size.parse().ok()?)?;
    Some((path, content, after))
}

/// Enough for the most deeply nested program the parser accepts, with room to
/// spare. The main thread's stack differs by system: Windows gives it 1 MiB.
const STACK_SIZE: usize = 64 << 20;

fn main() -> ExitCode {
    let compiler = std::thread::Builder::new()
        .name("compiler".to_string())
        .stack_size(STACK_SIZE)
        .spawn(run_cli);
    match compiler.map(std::thread::JoinHandle::join) {
        Ok(Ok(code)) => code,
        // The panic has already been reported.
        Ok(Err(_)) => ExitCode::from(101),
        Err(e) => {
            eprintln!("error: cannot start the compiler: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run_cli() -> ExitCode {
    let args: Vec<String> = match std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string())
        .collect()
    {
        Ok(args) => args,
        Err(arg) => return usage_error(&format!("argument {arg:?} is not valid Unicode")),
    };
    match parse_args(&args) {
        Ok(command) => {
            if renamed::is_old() && !matches!(command, Command::Version) {
                renamed::say();
            }
            execute(command)
        }
        Err(message) => usage_error(&message),
    }
}

/// Answers an editor through the standard input and output.
fn serve() -> Result<ExitCode, isimud_driver::Error> {
    let workspace = isimud_server::Workspace {
        imports: project::imports_now,
        files: project::files_for,
    };
    match isimud_server::serve(std::io::stdin(), std::io::stdout(), workspace) {
        Ok(true) => Ok(ExitCode::SUCCESS),
        Ok(false) => Ok(ExitCode::FAILURE),
        Err(e) => Err(isimud_driver::Error::Environment(format!(
            "cannot talk to the editor: {e}"
        ))),
    }
}

fn usage_error(message: &str) -> ExitCode {
    eprintln!("error: {message}\nRun `isimud --help` for usage.");
    ExitCode::from(2)
}

fn parse_args(args: &[String]) -> Result<Command, String> {
    let Some((command, rest)) = args.split_first() else {
        return Ok(Command::Welcome);
    };
    match command.as_str() {
        "-h" | "--help" | "help" => alone(rest, Command::Help),
        "-V" | "--version" => alone(rest, Command::Version),
        "build" => parse_build(rest),
        "run" => {
            let (mut profile, mut is_strict) = (None, false);
            let mut rest = rest;
            while let [first, after @ ..] = rest {
                match first.as_str() {
                    "--release" | "--small" => set_profile(&mut profile, first)?,
                    "--strict" => is_strict = true,
                    _ => break,
                }
                rest = after;
            }
            // What follows the file is for the program.
            let (input, args) = match rest {
                [first, args @ ..] if first == "--" => (&[][..], args),
                _ => rest.split_at(rest.len().min(1)),
            };
            Ok(match find_input(input)? {
                Ok(source) if source.is_library => Command::BrokenProject(no_program(&source.name)),
                Ok(source) => Command::Run {
                    input: source.input,
                    args: args.to_vec(),
                    profile: profile.unwrap_or(Profile::Debug),
                    is_strict,
                },
                Err(message) => Command::BrokenProject(message),
            })
        }
        "debug" => parse_debug(rest),
        "profile" => {
            let (input, args) = match rest {
                [first, args @ ..] if first == "--" => (&[][..], args),
                _ => rest.split_at(rest.len().min(1)),
            };
            Ok(match find_input(input)? {
                Ok(source) if source.is_library => Command::BrokenProject(no_program(&source.name)),
                Ok(source) => {
                    let mut name = source.name;
                    name.push(".profile");
                    Command::NoteUsage {
                        input: source.input,
                        output: source.root.join("build").join(name),
                        args: args.to_vec(),
                    }
                }
                Err(message) => Command::BrokenProject(message),
            })
        }
        "test" => parse_test(rest),
        "fmt" => parse_format(rest),
        "convert" => parse_convert(rest),
        "check" => parse_check(rest),
        "bind" => parse_bind(rest),
        "complete" => parse_complete(rest),
        "init" => parse_project(rest, false),
        "new" => parse_project(rest, true),
        "update" => match rest {
            [] => Ok(Command::Update { only_check: false }),
            [option] if option == "--check" => Ok(Command::Update { only_check: true }),
            [.., extra] => Err(format!("unexpected argument `{extra}`")),
        },
        "about" => alone(rest, Command::About),
        "add" => parse_add(rest),
        "remove" => match rest {
            [name] if !name.starts_with('-') => Ok(Command::RemovePackage(name.clone())),
            _ => Err("`isimud remove` needs the name of one dependency".to_string()),
        },
        "fetch" => match rest {
            [option] if option == "--update" => Ok(Command::Fetch { updates: true }),
            _ => alone(rest, Command::Fetch { updates: false }),
        },
        "clean" => alone(rest, Command::Clean),
        "lsp" => match rest {
            // Some editors always add it.
            [option] if option == "--stdio" => Ok(Command::Serve),
            _ => alone(rest, Command::Serve),
        },
        name if PLANNED.contains(&name) => Err(format!(
            "`isimud {name}` is planned but not implemented yet"
        )),
        name => Err(format!("unknown command `{name}`")),
    }
}

/// A command that takes no arguments.
fn alone(rest: &[String], command: Command) -> Result<Command, String> {
    match rest.first() {
        None => Ok(command),
        Some(extra) => Err(format!("unexpected argument `{extra}`")),
    }
}

/// Notes the value of an option, which can only be given once.
fn set<T>(place: &mut Option<T>, option: &str, value: T) -> Result<(), String> {
    match place.replace(value) {
        None => Ok(()),
        Some(_) => Err(format!("`{option}` is there more than once")),
    }
}

fn parse_bind(args: &[String]) -> Result<Command, String> {
    let (args, options) = match args.iter().position(|arg| arg == "--") {
        Some(at) => (&args[..at], args[at + 1..].to_vec()),
        None => (args, Vec::new()),
    };
    let mut from = Vec::new();
    let mut output = None;
    let mut header = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--from" => from.push(args.next().ok_or("`--from` needs a name")?.clone()),
            "-o" => {
                let path = args.next().ok_or("`-o` needs a path")?;
                set(&mut output, "-o", PathBuf::from(path))?;
            }
            option if option.starts_with('-') => {
                return Err(format!(
                    "unknown option `{option}`; those of clang go after `--`"
                ));
            }
            _ if header.is_some() => return Err(format!("unexpected argument `{arg}`")),
            _ => header = Some(arg.clone()),
        }
    }
    Ok(Command::Bind {
        header: header.ok_or("`isimud bind` needs a C header")?,
        from,
        output,
        options,
    })
}

/// Writes the declarations of a C header, but not over a file that someone wrote.
fn bind(
    header: &str,
    from: &[String],
    output: Option<&Path>,
    options: &[String],
) -> Result<ExitCode, isimud_driver::Error> {
    let environment = isimud_driver::Error::Environment;
    if let Some(output) = output.filter(|output| output.exists()) {
        let is_made = std::fs::read_to_string(output).is_ok_and(|text| {
            text.lines()
                .take(3)
                .any(|line| line.starts_with(isimud_driver::MADE_BY_BIND))
        });
        if !is_made {
            return Err(environment(format!(
                "`{}` was not made by `isimud bind`, so it is not written over",
                output.display()
            )));
        }
    }
    let text = isimud_driver::bind(header, from, options)?;
    let Some(output) = output else {
        return Ok(write_stdout(&text));
    };
    std::fs::write(output, text)
        .map_err(|e| environment(format!("cannot write `{}`: {e}", output.display())))?;
    eprintln!("Wrote {}", output.display());
    Ok(ExitCode::SUCCESS)
}

fn parse_check(args: &[String]) -> Result<Command, String> {
    let (mut is_module, mut is_json, mut is_strict) = (false, false, false);
    let mut input_has = InputHas::Nothing;
    let mut positional = Vec::new();
    let mut target = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--target" => set(&mut target, "--target", parse_target(args.next())?)?,
            "--module" => is_module = true,
            "--stdin" => input_has.set(InputHas::Text)?,
            "--open-files" => input_has.set(InputHas::OpenFiles)?,
            "--json" => is_json = true,
            "--strict" => is_strict = true,
            _ => positional.push(arg.clone()),
        }
    }
    Ok(match find_input(&positional)? {
        Ok(source) => Command::Check {
            input: source.input,
            is_module: is_module || source.is_library,
            input_has,
            is_json,
            is_strict,
            target,
        },
        Err(message) => Command::BrokenProject(message),
    })
}

/// Notes `--release` or `--small`.
fn set_profile(place: &mut Option<Profile>, option: &str) -> Result<(), String> {
    let chosen = match option {
        "--small" => Profile::Small,
        _ => Profile::Release,
    };
    if place.is_some_and(|other| other != chosen) {
        return Err("`--release` cannot be combined with `--small`".to_string());
    }
    *place = Some(chosen);
    Ok(())
}

fn parse_test(args: &[String]) -> Result<Command, String> {
    let mut paths = Vec::new();
    let mut only = None;
    let mut profile = None;
    let mut is_strict = false;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--release" | "--small" => set_profile(&mut profile, arg)?,
            "--strict" => is_strict = true,
            "--only" => {
                let text = args.next().ok_or("`--only` needs a part of a name")?;
                set(&mut only, "--only", text.clone())?;
            }
            option if option.starts_with('-') => {
                return Err(format!("unknown option `{option}`"));
            }
            _ => paths.push(PathBuf::from(arg)),
        }
    }
    let paths = match or_project(paths)? {
        Ok(paths) => paths,
        Err(message) => return Ok(Command::BrokenProject(message)),
    };
    Ok(Command::Test(testing::Plan {
        paths,
        only,
        profile: profile.unwrap_or(Profile::Debug),
        is_strict,
    }))
}

fn parse_convert(args: &[String]) -> Result<Command, String> {
    let (mut input, mut level) = (None, None);
    let mut is_filter = false;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--to" => {
                let name = args.next().ok_or("`--to` needs a level")?;
                let known = Level::from_name(name).ok_or_else(|| {
                    format!("unknown level `{name}`; the levels are `high`, `medium` and `low`")
                })?;
                set(&mut level, "--to", known)?;
            }
            "--stdin" => is_filter = true,
            option if option.starts_with('-') => {
                return Err(format!("unknown option `{option}`"));
            }
            _ if input.is_some() => return Err(format!("unexpected argument `{arg}`")),
            _ => input = Some(PathBuf::from(arg)),
        }
    }
    Ok(Command::Convert(convert::Plan {
        input: input.ok_or("`isimud convert` needs a file")?,
        level: level.ok_or("`isimud convert` needs a level, as in `--to medium`")?,
        is_filter,
    }))
}

fn parse_format(args: &[String]) -> Result<Command, String> {
    let mut paths = Vec::new();
    let (mut only_check, mut is_filter) = (false, false);
    for arg in args {
        match arg.as_str() {
            "--check" => only_check = true,
            "--stdin" => is_filter = true,
            option if option.starts_with('-') => {
                return Err(format!("unknown option `{option}`"));
            }
            _ => paths.push(PathBuf::from(arg)),
        }
    }
    if is_filter {
        if only_check || !paths.is_empty() {
            return Err("`--stdin` goes alone with `isimud fmt`".to_string());
        }
    } else {
        paths = match or_project(paths)? {
            Ok(paths) => paths,
            Err(message) => return Ok(Command::BrokenProject(message)),
        };
    }
    Ok(Command::Format(format::Plan {
        paths,
        only_check,
        is_filter,
    }))
}

/// The files and folders that were given or, without any, those of the project. The inner
/// error is for a project that cannot be used.
fn or_project(paths: Vec<PathBuf>) -> Result<Result<Vec<PathBuf>, String>, String> {
    if !paths.is_empty() {
        return Ok(Ok(paths));
    }
    match project::find() {
        Ok(Some(found)) => {
            let mut paths = vec![found.source(), found.tests()];
            // Few projects have both at first.
            paths.retain(|path| path.as_os_str().is_empty() || path.exists());
            Ok(Ok(paths))
        }
        Ok(None) => Err(
            "missing file or folder, and this folder is not in a project (`isimud init` makes one)"
                .to_string(),
        ),
        Err(message) => Ok(Err(message)),
    }
}

fn parse_project(args: &[String], is_new: bool) -> Result<Command, String> {
    let mut plan = project::Plan {
        folder: PathBuf::from("."),
        is_new,
        name: None,
        level: "high".to_string(),
        is_library: false,
        uses_git: true,
    };
    let mut chosen = None;
    let mut positional = Vec::new();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--name" => {
                let name = args.next().ok_or("`--name` needs a name")?;
                set(&mut plan.name, "--name", name.clone())?;
            }
            "--level" => {
                let level = args.next().map_or("", String::as_str);
                if !["high", "medium", "low"].contains(&level) {
                    return Err("`--level` needs `high`, `medium` or `low`".to_string());
                }
                set(&mut chosen, "--level", level.to_string())?;
            }
            "--lib" => plan.is_library = true,
            "--no-git" => plan.uses_git = false,
            _ => positional.push(arg.clone()),
        }
    }
    if let Some(level) = chosen {
        plan.level = level;
    }
    if !positional.is_empty() {
        plan.folder = only_input(&positional)?;
    } else if is_new {
        return Err("`isimud new` needs the name of a folder".to_string());
    }
    Ok(Command::CreateProject(plan))
}

fn parse_add(args: &[String]) -> Result<Command, String> {
    let (mut name, mut tag, mut branch, mut rev) = (None, None, None, None);
    let mut version = None;
    let mut allows_build = false;
    let mut positional = Vec::new();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let place = match arg.as_str() {
            "--name" => &mut name,
            "--tag" => &mut tag,
            "--branch" => &mut branch,
            "--rev" => &mut rev,
            "--version" => &mut version,
            "--allow-build" => {
                allows_build = true;
                continue;
            }
            option if option.starts_with('-') => {
                return Err(format!("unknown option `{option}`"));
            }
            _ => {
                positional.push(arg.clone());
                continue;
            }
        };
        let value = args
            .next()
            .ok_or_else(|| format!("`{arg}` needs a value"))?;
        set(place, arg, value.clone())?;
    }
    let [place] = positional.as_slice() else {
        return Err(
            "`isimud add` needs one folder, address of a repository, or name such as \
                    `python.numpy`"
                .to_string(),
        );
    };
    Ok(Command::AddPackage(isimud_packages::Addition {
        place: place.clone(),
        name,
        tag,
        branch,
        rev,
        version,
        allows_build,
    }))
}

fn parse_target(name: Option<&String>) -> Result<Target, String> {
    match name.map(String::as_str) {
        Some("x86_64-none") => Ok(Target::BareX86_64),
        Some("aarch64-none") => Ok(Target::BareAarch64),
        Some(other) => Err(format!(
            "unknown target `{other}`; there are `x86_64-none` and `aarch64-none`"
        )),
        None => Err("`--target` needs a name, such as `x86_64-none`".to_string()),
    }
}

fn parse_complete(args: &[String]) -> Result<Command, String> {
    let mut positional = Vec::new();
    let mut place = None;
    let mut input_has = InputHas::Nothing;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--at" => {
                let text = args.next().ok_or("`--at` needs a line and column")?;
                let parsed = text
                    .split_once(':')
                    .and_then(|(line, column)| Some((line.parse().ok()?, column.parse().ok()?)));
                // Both count from 1.
                let found = parsed
                    .filter(|(line, column)| *line > 0 && *column > 0)
                    .ok_or_else(|| format!("`{text}` is not a place such as `3:14`"))?;
                set(&mut place, "--at", found)?;
            }
            "--stdin" => input_has.set(InputHas::Text)?,
            "--open-files" => input_has.set(InputHas::OpenFiles)?,
            _ => positional.push(arg.clone()),
        }
    }
    let input = only_input(&positional)?;
    let (line, column) = place.ok_or("`--at` is missing, as in `--at 3:14`")?;
    Ok(Command::Complete {
        input,
        line,
        column,
        input_has,
    })
}

fn parse_debug(args: &[String]) -> Result<Command, String> {
    if args.first().is_some_and(|first| first == "--script") {
        return alone(&args[1..], Command::DebugScript);
    }
    // What follows the file is for the program.
    let (input, args) = match args {
        [first, args @ ..] if first == "--" => (&[][..], args),
        _ => args.split_at(args.len().min(1)),
    };
    Ok(match find_input(input)? {
        Ok(source) if source.is_library => Command::BrokenProject(no_program(&source.name)),
        Ok(source) => Command::Debug {
            output: default_output(&source.root, &source.name, Kind::Program),
            input: source.input,
            args: args.to_vec(),
        },
        Err(message) => Command::BrokenProject(message),
    })
}

fn parse_build(args: &[String]) -> Result<Command, String> {
    let mut positional = Vec::new();
    let mut output = None;
    let mut emit_llvm = false;
    let mut emit_asm = false;
    let mut is_shared = false;
    let mut is_strict = false;
    let mut profile = None;
    let mut usage = None;
    let mut target = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-o" => {
                let path = args.next().ok_or("`-o` needs a path")?;
                set(&mut output, "-o", PathBuf::from(path))?;
            }
            "--emit-llvm" => emit_llvm = true,
            "--emit-asm" => emit_asm = true,
            "--shared" => is_shared = true,
            "--strict" => is_strict = true,
            "--release" | "--small" => set_profile(&mut profile, arg)?,
            "--profile" => {
                let file = args.next().ok_or("`--profile` needs a file")?;
                set(&mut usage, "--profile", PathBuf::from(file))?;
            }
            "--target" => set(&mut target, "--target", parse_target(args.next())?)?,
            _ => positional.push(arg.clone()),
        }
    }
    if emit_asm && emit_llvm {
        return Err("`--emit-asm` cannot be combined with `--emit-llvm`".to_string());
    }
    if emit_asm && usage.is_some() {
        return Err("`--profile` cannot be combined with `--emit-asm`".to_string());
    }
    if emit_llvm && profile.is_some() {
        let option = match profile {
            Some(Profile::Small) => "--small",
            _ => "--release",
        };
        return Err(format!("`{option}` cannot be combined with `--emit-llvm`"));
    }
    let usage = match usage {
        None => Usage::Unknown,
        Some(_) if profile.is_none() => {
            return Err("`--profile` needs `--release` or `--small`".to_string());
        }
        Some(_) if target.is_some() => {
            return Err("`--profile` cannot be combined with `--target`".to_string());
        }
        Some(file) if !file.is_file() => {
            return Err(format!(
                "there is no profile `{}`; `isimud profile` makes one",
                file.display()
            ));
        }
        Some(file) => Usage::Known(file),
    };
    let profile = profile.unwrap_or(Profile::Debug);
    let source = match find_input(&positional)? {
        Ok(source) => source,
        Err(message) => return Ok(Command::BrokenProject(message)),
    };
    let input = source.input;
    let kind = match (is_shared, target) {
        (true, Some(_)) => return Err("`--shared` cannot be combined with `--target`".to_string()),
        (true, None) if emit_llvm => {
            return Err("`--shared` cannot be combined with `--emit-llvm`".to_string());
        }
        (true, None) => Kind::Library,
        (false, Some(target)) => Kind::Bare(target),
        (false, None) => Kind::Program,
    };
    if source.is_library && kind == Kind::Program {
        return Ok(Command::BrokenProject(no_program(&source.name)));
    }
    match (emit_llvm, output) {
        (true, Some(_)) => Err("`-o` cannot be combined with `--emit-llvm`".to_string()),
        (true, None) => Ok(Command::EmitLlvm {
            input,
            kind,
            is_strict,
        }),
        (false, output) if emit_asm => Ok(Command::EmitAssembly {
            output: output.unwrap_or_else(|| {
                let mut name = source.name.clone();
                name.push(".s");
                source.root.join("build").join(name)
            }),
            input,
            kind,
            profile,
            is_strict,
        }),
        (false, output) => Ok(Command::Build {
            output: output.unwrap_or_else(|| default_output(&source.root, &source.name, kind)),
            input,
            kind,
            profile,
            usage,
            is_strict,
        }),
    }
}

/// The main file of a program, and where and by which name to build it.
struct Source {
    input: PathBuf,
    root: PathBuf,
    name: OsString,
    /// Whether it is a project for others to import, which has no program.
    is_library: bool,
}

/// The file that was given or, without one, that of the project. The inner error is for a
/// project that cannot be used.
fn find_input(args: &[String]) -> Result<Result<Source, String>, String> {
    if !args.is_empty() {
        let input = only_input(args)?;
        return Ok(Ok(Source {
            root: PathBuf::new(),
            is_library: false,
            name: input.file_stem().unwrap_or_default().to_os_string(),
            input,
        }));
    }
    match project::find() {
        Ok(Some(found)) => {
            let main = found.main();
            let is_library = main.is_none();
            Ok(match main.or_else(|| found.lib()) {
                Some(input) => Ok(Source {
                    input,
                    root: found.root,
                    name: found.manifest.name.into(),
                    is_library,
                }),
                None => Err("this project has no `main`".to_string()),
            })
        }
        Ok(None) => Err(
            "missing source file, and this folder is not in a project (`isimud init` makes one)"
                .to_string(),
        ),
        Err(message) => Ok(Err(message)),
    }
}

fn no_program(name: &OsStr) -> String {
    format!(
        "`{}` is a library, so there is no program to build or run; try `isimud test` or `isimud check`",
        name.to_string_lossy()
    )
}

fn only_input(args: &[String]) -> Result<PathBuf, String> {
    if let Some(option) = args.iter().find(|a| a.starts_with('-')) {
        return Err(format!("unknown option `{option}`"));
    }
    match args {
        [] => Err("missing source file".to_string()),
        [input] => Ok(PathBuf::from(input)),
        [_, extra, ..] => Err(format!("unexpected argument `{extra}`")),
    }
}

fn default_output(root: &Path, stem: &OsStr, kind: Kind) -> PathBuf {
    let (prefix, suffix) = match kind {
        Kind::Program => ("", std::env::consts::EXE_SUFFIX),
        Kind::Library => (std::env::consts::DLL_PREFIX, std::env::consts::DLL_SUFFIX),
        Kind::Bare(_) => ("", ".elf"),
    };
    let mut name = OsString::from(prefix);
    name.push(stem);
    name.push(suffix);
    root.join("build").join(name)
}

fn execute(command: Command) -> ExitCode {
    let result = match command {
        Command::Welcome => Ok(write_stdout(&welcome::welcome(welcome::Look::of_stdout()))),
        Command::About => Ok(write_stdout(&welcome::about(welcome::Look::of_stdout()))),
        Command::Update { only_check } => update::update(only_check)
            .map(|()| ExitCode::SUCCESS)
            .map_err(isimud_driver::Error::Environment),
        Command::CreateProject(plan) => about_project(project::create(&plan)),
        Command::AddPackage(wanted) => about_project(project::add(wanted)),
        Command::RemovePackage(name) => about_project(project::remove(&name)),
        Command::Fetch { updates } => about_project(project::fetch(updates)),
        Command::Clean => about_project(project::clean()),
        Command::BrokenProject(message) => Err(isimud_driver::Error::Environment(message)),
        Command::Help => Ok(write_stdout(HELP)),
        Command::Version => Ok(write_stdout(&format!(
            "{} {}\n",
            renamed::name(),
            env!("CARGO_PKG_VERSION")
        ))),
        Command::Check {
            input,
            is_module,
            input_has,
            is_json,
            is_strict,
            target,
        } => input_has.read(&input).and_then(|open| {
            // Editors ask with `--json`, and should not wait for a download.
            let imports = if is_json {
                project::imports_now(&input)
            } else {
                project::imports(&input, Start::Project)?
            };
            let options = CheckOptions {
                open,
                imports,
                is_module,
                target,
            };
            check(&input, options, is_json, is_strict)
        }),
        Command::Complete {
            input,
            line,
            column,
            input_has,
        } => complete(&input, line, column, input_has),
        Command::Serve => serve(),
        Command::Test(plan) => testing::run(&plan),
        Command::Format(plan) => format::run(&plan),
        Command::Convert(plan) => convert::run(&plan),
        Command::EmitLlvm {
            input,
            kind,
            is_strict,
        } => project::imports(&input, Start::File).and_then(|imports| {
            let open = OpenFiles::default();
            let ir = isimud_driver::emit_llvm(&input, &imports, &open, kind, &mut warn(is_strict))?;
            Ok(write_stdout(&ir))
        }),
        Command::EmitAssembly {
            input,
            output,
            kind,
            profile,
            is_strict,
        } => project::imports(&input, Start::File).and_then(|imports| {
            let warn = &mut warn(is_strict);
            isimud_driver::assemble(&input, &imports, &output, kind, profile, warn)?;
            eprintln!("Wrote {}", output.display());
            Ok(ExitCode::SUCCESS)
        }),
        Command::Bind {
            header,
            from,
            output,
            options,
        } => bind(&header, &from, output.as_deref(), &options),
        Command::Build {
            input,
            output,
            kind,
            profile,
            usage,
            is_strict,
        } => project::parts(&input, Start::File, kind, profile).and_then(|parts| {
            let parts = Parts { usage, ..parts };
            let warn = &mut warn(is_strict);
            isimud_driver::build(&input, &parts, &output, kind, profile, warn)?;
            eprintln!("Built {}", output.display());
            Ok(ExitCode::SUCCESS)
        }),
        Command::Debug {
            input,
            output,
            args,
        } => {
            let profile = Profile::Debug;
            project::parts(&input, Start::File, Kind::Program, profile).and_then(|parts| {
                let (kind, warn) = (Kind::Program, &mut warn(false));
                isimud_driver::build(&input, &parts, &output, kind, profile, warn)?;
                debug::start(&output, &args).map_err(isimud_driver::Error::Environment)
            })
        }
        Command::NoteUsage {
            input,
            output,
            args,
        } => {
            project::parts(&input, Start::File, Kind::Program, Profile::Release).and_then(|parts| {
                let code =
                    isimud_driver::note_usage(&input, &parts, &args, &output, &mut warn(false))?;
                let file = output.display();
                eprintln!("Wrote {file}, for `isimud build --release --profile {file}`");
                std::process::exit(code)
            })
        }
        Command::DebugScript => Ok(write_stdout(debug::SCRIPT)),
        // `ExitCode` holds one byte, and codes on Windows have four.
        Command::Run {
            input,
            args,
            profile,
            is_strict,
        } => project::parts(&input, Start::File, Kind::Program, profile).and_then(|parts| {
            let code = isimud_driver::run(&input, &parts, &args, profile, &mut warn(is_strict))?;
            std::process::exit(code)
        }),
    };
    result.unwrap_or_else(|error| {
        show_error(error);
        ExitCode::FAILURE
    })
}

/// Prints what a command for projects did.
fn about_project(result: Result<String, String>) -> Result<ExitCode, isimud_driver::Error> {
    result
        .map(|text| write_stdout(&text))
        .map_err(isimud_driver::Error::Environment)
}

fn show_error(error: isimud_driver::Error) {
    match error {
        isimud_driver::Error::Program(problems) => show(&problems),
        isimud_driver::Error::Environment(message) => eprintln!("error: {message}"),
    }
}

fn show(problems: &[Problem]) {
    let texts: Vec<_> = problems.iter().map(Problem::render).collect();
    eprint!("{}", texts.join("\n"));
}

/// Shows warnings, each once. If it is strict, they are errors.
fn warn(is_strict: bool) -> impl FnMut(Vec<Problem>) -> Result<(), isimud_driver::Error> {
    let mut shown = HashSet::new();
    move |mut problems| {
        if is_strict && !problems.is_empty() {
            return Err(isimud_driver::Error::Program(problems));
        }
        problems.retain(|problem| shown.insert(problem.render()));
        show(&problems);
        Ok(())
    }
}

fn check(
    input: &Path,
    options: CheckOptions,
    is_json: bool,
    is_strict: bool,
) -> Result<ExitCode, isimud_driver::Error> {
    let (problems, is_valid) = match isimud_driver::check(input, options) {
        Ok(warnings) => {
            let is_valid = !is_strict || warnings.is_empty();
            (warnings, is_valid)
        }
        Err(isimud_driver::Error::Program(problems)) => (problems, false),
        Err(error) => return Err(error),
    };
    let mut written = ExitCode::SUCCESS;
    if is_json {
        let lines = problems.iter().map(|problem| problem.to_json() + "\n");
        written = write_stdout(&lines.collect::<String>());
    } else {
        show(&problems);
    }
    Ok(if is_valid { written } else { ExitCode::FAILURE })
}

/// Prints each completion as a line of JSON.
fn complete(
    input: &Path,
    line: usize,
    column: usize,
    input_has: InputHas,
) -> Result<ExitCode, isimud_driver::Error> {
    let open = input_has.read(input)?;
    let imports = project::imports_now(input);
    let found = isimud_driver::complete(input, &imports, &open, line, column)?;
    let mut lines = String::new();
    for item in found {
        let takes_values = match item.takes_values {
            None => "null",
            Some(true) => "true",
            Some(false) => "false",
        };
        lines += &format!(
            "{{\"label\":{},\"kind\":\"{}\",\"detail\":{},\"takesValues\":{takes_values}}}\n",
            isimud_driver::json_string(&item.label),
            item.kind,
            isimud_driver::json_string(&item.detail),
        );
    }
    Ok(write_stdout(&lines))
}

fn read_stdin() -> Result<String, isimud_driver::Error> {
    std::io::read_to_string(std::io::stdin())
        .map_err(|e| isimud_driver::Error::Environment(format!("cannot read standard input: {e}")))
}

/// Unlike `print!`, does not panic when the reader has gone away.
fn write_stdout(text: &str) -> ExitCode {
    match std::io::stdout().write_all(text.as_bytes()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}
