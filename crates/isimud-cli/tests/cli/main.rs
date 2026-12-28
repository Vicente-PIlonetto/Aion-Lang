//! End-to-end tests: they run the real `isimud` binary, which calls clang, and
//! then run the executables it produces.

mod any;
mod borrows;
mod builds;
mod chars;
mod classes;
mod closures;
mod commands;
mod constants;
mod control_flow;
mod converting;
mod databases;
mod debugger;
mod decimals;
mod enums;
mod errors;
mod examples;
mod formatting;
mod freed;
mod functions;
mod generics;
mod headers;
mod installs;
mod interfaces;
mod iteration;
mod javascript;
mod languages;
mod levels;
mod library;
mod lists;
mod maps;
mod memory;
mod modules;
mod network;
mod numbers;
mod owners;
mod packages;
mod projects;
mod python;
mod reflection;
mod renamed;
mod server;
mod strings;
mod structs;
mod testing;
mod threads;
mod tuples;
mod variables;
mod vytra;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Whether to compile every program with `--release`, as one of the jobs of the CI does.
fn is_release() -> bool {
    std::env::var_os("ISIMUD_TEST_RELEASE").is_some()
}

fn isimud(dir: &Path, args: &[&str]) -> Output {
    let mut args = args.to_vec();
    if is_release()
        && matches!(args.first(), Some(&"build" | &"run"))
        && !args.contains(&"--emit-llvm")
        && !args.contains(&"--emit-asm")
    {
        args.insert(1, "--release");
    }
    Command::new(env!("CARGO_BIN_EXE_isimud"))
        .env_remove("ISIMUD_LANGUAGE")
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap()
}

fn workdir_of(test: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(test)
}

/// An empty directory of this test's own, inside Cargo's target directory.
fn workdir(test: &str) -> PathBuf {
    let dir = workdir_of(test);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn stdout(out: &Output) -> String {
    String::from_utf8(out.stdout.clone()).unwrap()
}

fn stderr(out: &Output) -> String {
    String::from_utf8(out.stderr.clone()).unwrap()
}

/// Gives a text that declares no level the medium one, on the same line so that
/// line numbers stay. If it may use strings, it also gets their library.
fn medium(text: &str) -> String {
    if text.starts_with("levelDefine") {
        text.to_string()
    } else {
        let uses_strings = text.contains('"') || text.contains("string");
        if uses_strings && !text.starts_with("namespace") {
            format!("levelDefine: medium; import std.string; {text}")
        } else {
            format!("levelDefine: medium; {text}")
        }
    }
}

/// Runs a program made of these `main` statements.
fn run_main(test: &str, body: &str) -> Output {
    let dir = workdir(test);
    fs::write(
        dir.join("t.izu"),
        medium(&format!("fn main() {{\n{body}\n}}\n")),
    )
    .unwrap();
    isimud(&dir, &["run", "t.izu"])
}

fn output_of(test: &str, body: &str) -> String {
    let out = run_main(test, body);
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(stderr(&out), "");
    stdout(&out)
}

fn assert_panics(test: &str, body: &str, message: &str) {
    let out = run_main(test, body);
    assert_eq!(out.status.code(), Some(101), "{}", stderr(&out));
    assert_eq!(stderr(&out), format!("panic: {message}\n"));
}

/// Runs a whole program that must succeed and returns what it printed.
fn output_of_program(test: &str, text: &str) -> String {
    let dir = workdir(test);
    fs::write(dir.join("t.izu"), medium(text)).unwrap();
    let out = isimud(&dir, &["run", "t.izu"]);
    assert!(out.status.success(), "{}", stderr(&out));
    stdout(&out)
}

/// Builds with a runtime that counts strings and runs the program. Returns its
/// output after checking that every string was freed.
fn output_without_leaks(test: &str, text: &str) -> String {
    let dir = workdir(test);
    fs::write(dir.join("t.izu"), medium(text)).unwrap();
    let ir = isimud(&dir, &["build", "t.izu", "--emit-llvm"]);
    assert!(ir.status.success(), "{}", stderr(&ir));
    fs::write(dir.join("t.ll"), &ir.stdout).unwrap();

    let clang = std::env::var_os("ISIMUD_CLANG").unwrap_or_else(|| "clang".into());
    let exe = dir.join("counted");
    let mut command = Command::new(clang);
    if String::from_utf8_lossy(&ir.stdout).contains("thread_local") {
        command.arg("-DISIMUD_RT_THREADS");
        if !cfg!(windows) {
            command.arg("-pthread");
        }
    }
    if is_release() {
        command.arg("-O2");
    }
    let built = command
        .args(["-Wno-override-module", "-DISIMUD_RT_CHECK_LEAKS"])
        .args([
            dir.join("t.ll"),
            repo_root().join("library/runtime/isimud_rt.c"),
        ])
        .arg("-o")
        .arg(&exe)
        // The same as the driver.
        .args(
            match std::env::consts::OS {
                "windows" => "",
                "macos" => "-lm -framework Security -framework CoreFoundation",
                _ => "-lm -ldl",
            }
            .split_whitespace(),
        )
        .output()
        .unwrap();
    assert!(built.status.success(), "{}", stderr(&built));

    let out = Command::new(&exe).output().unwrap();
    assert_eq!(stderr(&out), "objects still in use: 0\n");
    stdout(&out)
}

/// Runs a whole program that must end with this panic, after this output.
fn assert_program_panics(test: &str, text: &str, output: &str, message: &str) {
    let dir = workdir(test);
    fs::write(dir.join("t.izu"), medium(text)).unwrap();
    let out = isimud(&dir, &["run", "t.izu"]);
    assert_eq!(stderr(&out), format!("panic: {message}\n"));
    assert_eq!(out.status.code(), Some(101));
    assert_eq!(stdout(&out), output);
}

/// Writes these files to a new directory and runs an `isimud` command there.
fn with_files(test: &str, files: &[(&str, &str)], args: &[&str]) -> Output {
    let dir = workdir(test);
    for (name, text) in files {
        let path = dir.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let text = if name.ends_with(".izu") {
            medium(text)
        } else {
            (*text).into()
        };
        fs::write(path, text).unwrap();
    }
    isimud(&dir, args)
}

/// The errors of a program made of these files. Paths use `/` on every system.
fn errors_with_files(test: &str, files: &[(&str, &str)], input: &str) -> String {
    let out = with_files(test, files, &["check", input]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    stderr(&out).replace('\\', "/")
}

/// Runs `isimud` with this text as its standard input.
fn isimud_with_input(dir: &Path, args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_isimud"))
        .env_remove("ISIMUD_LANGUAGE")
        .current_dir(dir)
        .args(args)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    std::io::Write::write_all(&mut child.stdin.take().unwrap(), input.as_bytes()).unwrap();
    child.wait_with_output().unwrap()
}

/// Runs a program that reads `input` from the keyboard.
fn run_with_input(test: &str, text: &str, input: &[u8]) -> Output {
    let dir = workdir(test);
    fs::write(dir.join("a.izu"), text).unwrap();
    fs::write(dir.join("input"), input).unwrap();
    Command::new(env!("CARGO_BIN_EXE_isimud"))
        .env_remove("ISIMUD_LANGUAGE")
        .current_dir(&dir)
        .args(["run", "a.izu"])
        .stdin(fs::File::open(dir.join("input")).unwrap())
        .output()
        .unwrap()
}

/// A program that does what its arguments tell, for others to start.
const HELPER: &str = "import std.env
import std.io
import std.process
args = env.args()
if args[0] == 'args': println(args[1:])
elif args[0] == 'echo': println('got ' + io.read_line() + '!')
elif args[0] == 'fail':
    print('partly')
    process.exit(int(args[1]))
elif args[0] == 'crash': println([1][5])
elif args[0] == 'much':
    for i in range(200000): println('a line of text')
elif args[0] == 'folder': println(io.list_folder('.'))
elif args[0] == 'forever':
    while true: pass
";
