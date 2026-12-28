//! What each command of `isimud` does.

use super::*;

/// Before LLVM 18, `i128` was not where C looks for it.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[test]
fn an_old_clang_is_refused() {
    use std::os::unix::fs::PermissionsExt;
    let dir = workdir("old_clang");
    fs::write(dir.join("t.imud"), "println(1)\n").unwrap();
    let clang = std::env::var("ISIMUD_CLANG").unwrap_or("clang".to_string());
    let script = dir.join("old-clang");
    let text = format!("#!/bin/sh\nexec {clang} -U__clang_major__ -D__clang_major__=17 \"$@\"\n");
    fs::write(&script, text).unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_isimud"))
        .current_dir(&dir)
        .args(["build", "t.imud", "-o", "t"])
        .env("ISIMUD_CLANG", &script)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    let expected = "is too old: Isimud needs clang 18 or newer";
    assert!(stderr(&out).contains(expected), "{}", stderr(&out));
    assert!(!dir.join("t").exists());
}

/// How an editor gives the files that it has open: each after a line with its size and path.
fn open_files(files: &[(&str, &str)]) -> String {
    let texts: Vec<_> = files
        .iter()
        .map(|(path, text)| format!("{} {path}\n{text}", text.len()))
        .collect();
    texts.concat()
}

#[test]
fn build_produces_a_standalone_native_executable() {
    let dir = workdir("hello");
    fs::copy(
        repo_root().join("examples/hello.imud"),
        dir.join("hello.imud"),
    )
    .unwrap();
    let out = isimud(&dir, &["build", "hello.imud"]);
    assert!(out.status.success(), "{}", stderr(&out));

    let exe = dir
        .join("build")
        .join(format!("hello{}", std::env::consts::EXE_SUFFIX));
    if cfg!(target_os = "linux") {
        assert!(fs::read(&exe).unwrap().starts_with(b"\x7fELF"));
    }
    // It must not need the compiler, clang or the source.
    fs::remove_file(dir.join("hello.imud")).unwrap();
    let run = Command::new(&exe).env_clear().output().unwrap();
    assert!(run.status.success());
    assert_eq!(stdout(&run), "Hello, Isimud!\n");
}

#[test]
fn run_prints_hello_and_leaves_no_files_behind() {
    let dir = workdir("run_hello");
    let temp = workdir("run_hello_temp");
    fs::copy(
        repo_root().join("examples/hello.imud"),
        dir.join("hello.imud"),
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_isimud"))
        .current_dir(&dir)
        // Unix reads TMPDIR and Windows reads TMP.
        .env("TMPDIR", &temp)
        .env("TMP", &temp)
        .args(["run", "hello.imud"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(stdout(&out), "Hello, Isimud!\n");
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
    assert_eq!(fs::read_dir(&temp).unwrap().count(), 0);
}

#[test]
fn build_honours_the_output_path() {
    let dir = workdir("output_path");
    fs::write(
        dir.join("a.imud"),
        "levelDefine: medium\nfn main() { println(1) }",
    )
    .unwrap();
    let out = isimud(&dir, &["build", "a.imud", "-o", "out/program"]);
    assert!(out.status.success(), "{}", stderr(&out));
    let run = Command::new(dir.join("out/program")).output().unwrap();
    assert_eq!(stdout(&run), "1\n");
}

#[test]
fn build_never_overwrites_the_source() {
    let dir = workdir("overwrite");
    fs::write(dir.join("a.imud"), "levelDefine: medium\nfn main() {}").unwrap();
    let out = isimud(&dir, &["build", "a.imud", "-o", "./a.imud"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("would overwrite a source file"));
    assert_eq!(
        fs::read_to_string(dir.join("a.imud")).unwrap(),
        "levelDefine: medium\nfn main() {}"
    );
}

#[cfg(unix)]
#[test]
fn building_over_a_hard_link_to_the_source_keeps_the_source() {
    let dir = workdir("hard_link");
    fs::write(dir.join("a.imud"), "levelDefine: medium\nfn main() {}").unwrap();
    fs::hard_link(dir.join("a.imud"), dir.join("out")).unwrap();
    isimud(&dir, &["build", "a.imud", "-o", "out"]);
    assert_eq!(
        fs::read_to_string(dir.join("a.imud")).unwrap(),
        "levelDefine: medium\nfn main() {}"
    );
}

#[test]
fn check_accepts_and_rejects_without_writing_files() {
    let dir = workdir("check");
    fs::write(dir.join("good.imud"), "levelDefine: medium\nfn main() {}").unwrap();
    fs::write(
        dir.join("bad.imud"),
        "levelDefine: medium; fn main() {\n  prnt(1)\n}",
    )
    .unwrap();
    assert!(isimud(&dir, &["check", "good.imud"]).status.success());

    let out = isimud(&dir, &["check", "bad.imud"]);
    assert_eq!(out.status.code(), Some(1));
    let text = stderr(&out);
    assert!(
        text.contains("error: unknown function `prnt`\n --> bad.imud:2:3\n"),
        "{text}"
    );
    assert!(text.contains("2 |   prnt(1)\n  |   ^^^^"), "{text}");
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);
}

#[test]
fn a_failed_build_leaves_no_executable() {
    let dir = workdir("failed_build");
    fs::write(dir.join("a.imud"), "levelDefine: medium; fn main() { x }").unwrap();
    assert_eq!(isimud(&dir, &["build", "a.imud"]).status.code(), Some(1));
    assert!(!dir.join("build").exists());
}

#[test]
fn a_missing_clang_is_explained() {
    let dir = workdir("no_clang");
    fs::write(dir.join("a.imud"), "levelDefine: medium\nfn main() {}").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_isimud"))
        .current_dir(&dir)
        .env("ISIMUD_CLANG", "no-such-clang")
        .args(["build", "a.imud"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let text = stderr(&out);
    assert!(
        text.contains("no-such-clang") && text.contains("ISIMUD_CLANG"),
        "{text}"
    );
}

#[test]
fn emit_llvm_prints_the_ir() {
    let dir = workdir("emit");
    fs::write(dir.join("a.imud"), "levelDefine: medium\nfn main() {}").unwrap();
    let out = isimud(&dir, &["build", "a.imud", "--emit-llvm"]);
    assert!(stdout(&out).contains("define i32 @main(i32 %count, ptr %args)"));
    assert!(!dir.join("build").exists());
}

#[test]
fn emit_asm_writes_the_assembly() {
    let dir = workdir("emit_asm");
    let text = "levelDefine: low\npublic extern \"C\" fn i32 twice(x: i32) { return x * 2 }\n\
                fn main() { println(twice(2)) }\n";
    fs::write(dir.join("a.imud"), text).unwrap();
    for (args, path) in [
        (&["build", "a.imud", "--emit-asm"][..], "build/a.s"),
        (
            &["build", "a.imud", "--emit-asm", "--release", "-o", "b.s"],
            "b.s",
        ),
        (
            &["build", "a.imud", "--emit-asm", "--shared", "-o", "c.s"],
            "c.s",
        ),
    ] {
        let out = isimud(&dir, args);
        assert!(out.status.success(), "{args:?}: {}", stderr(&out));
        assert!(stdout(&out).is_empty());
        let written = fs::read_to_string(dir.join(path)).unwrap();
        let has_label = |line: &str| line.starts_with("twice:") || line.starts_with("_twice:");
        assert!(written.lines().any(has_label), "{args:?}: {written}");
    }

    fs::write(dir.join("bare.imud"), text.split("fn main").next().unwrap()).unwrap();
    let args = [
        "build",
        "bare.imud",
        "--emit-asm",
        "--target",
        "aarch64-none",
    ];
    let out = isimud(&dir, &args);
    assert!(out.status.success(), "{}", stderr(&out));
    let written = fs::read_to_string(dir.join("build/bare.s")).unwrap();
    assert!(written.contains("w0"), "{written}");

    let out = isimud(&dir, &["build", "a.imud", "--emit-asm", "-o", "a.imud"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("would overwrite a source file"));
    assert_eq!(fs::read_to_string(dir.join("a.imud")).unwrap(), text);
    let out = isimud(&dir, &["build", "a.imud", "--emit-asm", "--emit-llvm"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("`--emit-asm` cannot be combined with `--emit-llvm`"));
}

#[test]
fn unreadable_input_is_an_error() {
    let dir = workdir("input");
    let out = isimud(&dir, &["check", "missing.imud"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("cannot read `missing.imud`"));

    fs::write(dir.join("latin1.imud"), b"// \xe9").unwrap();
    let out = isimud(&dir, &["check", "latin1.imud"]);
    assert!(stderr(&out).contains("`latin1.imud` is not valid UTF-8"));
}

#[test]
fn usage_errors_exit_with_code_2() {
    let dir = workdir("usage");
    for (args, message) in [
        (&["frobnicate"][..], "unknown command `frobnicate`"),
        (
            &["lint"][..],
            "`isimud lint` is planned but not implemented yet",
        ),
        (&["test"][..], "missing file or folder"),
        (&["test", "a.imud", "--only"][..], "`--only` needs a part"),
        (&["fmt"][..], "missing file or folder"),
        (&["fmt", "--fast"][..], "unknown option `--fast`"),
        (&["fmt", "--stdin", "a.imud"][..], "`--stdin` goes alone"),
        (&["build"][..], "missing source file"),
        (&["run"][..], "missing source file"),
        (&["run", "--fast"][..], "unknown option `--fast`"),
        (&["build", "a.imud", "-o"][..], "`-o` needs a path"),
        (
            &["build", "a.imud", "--fast"][..],
            "unknown option `--fast`",
        ),
        (
            &["check", "a.imud", "b.imud"][..],
            "unexpected argument `b.imud`",
        ),
        (&["--version", "now"][..], "unexpected argument `now`"),
        (&["help", "build"][..], "unexpected argument `build`"),
        (
            &["build", "a.imud", "-o", "b", "-o", "c"][..],
            "`-o` is there more than once",
        ),
        (
            &[
                "check",
                "a.imud",
                "--target",
                "x86_64-none",
                "--target",
                "aarch64-none",
            ][..],
            "`--target` is there more than once",
        ),
        (
            &["complete", "a.imud", "--at", "1:1", "--at", "1:2"][..],
            "`--at` is there more than once",
        ),
        (
            &["new", "a", "--name", "b", "--name", "c"][..],
            "`--name` is there more than once",
        ),
        (
            &["new", "a", "--level", "low", "--level", "high"][..],
            "`--level` is there more than once",
        ),
    ] {
        let out = isimud(&dir, args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(stderr(&out).contains(message), "{args:?}: {}", stderr(&out));
    }
}

#[test]
fn help_and_version() {
    let dir = workdir("help");
    assert!(stdout(&isimud(&dir, &["--help"])).contains("isimud build <file>"));
    let version = format!("isimud {}\n", env!("CARGO_PKG_VERSION"));
    assert_eq!(stdout(&isimud(&dir, &["--version"])), version);
}

#[test]
fn welcome_and_about() {
    let dir = workdir("welcome");
    let system = format!("{} {}", std::env::consts::OS, std::env::consts::ARCH);
    for args in [&[][..], &["about"]] {
        let out = isimud(&dir, args);
        assert!(out.status.success());
        assert_eq!(stderr(&out), "");
        let text = stdout(&out);
        for part in [
            "One language. Every level.",
            env!("CARGO_PKG_VERSION"),
            &system,
        ] {
            assert!(text.contains(part), "{text}");
        }
        // The output of the tests is not a terminal.
        assert!(text.is_ascii() && !text.contains('\x1b'), "{text}");
    }
    assert_eq!(isimud(&dir, &["about", "it"]).status.code(), Some(2));
}

#[test]
fn check_can_report_errors_as_json() {
    let dir = workdir("json");
    fs::write(
        dir.join("a.imud"),
        "x = \"é\\u{1F980}\" + 1\nprintln(\"\"\n",
    )
    .unwrap();
    let out = isimud(&dir, &["check", "--json", "a.imud"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(stderr(&out), "");
    assert_eq!(
        stdout(&out),
        "{\"severity\":\"error\",\"file\":\"a.imud\",\"line\":3,\"column\":1,\"endLine\":3,\"endColumn\":1,\
         \"message\":\"expected `,` or `)`, found end of file\",\"help\":null}\n"
    );
    fs::write(
        dir.join("a.imud"),
        "# é\ny = 1\nx = \"é\" + y\ny = \"a\\\"\\n\"\n",
    )
    .unwrap();
    let out = isimud(&dir, &["check", "a.imud", "--json"]);
    let text = stdout(&out);
    assert_eq!(text.lines().count(), 2, "{text}");
    assert!(
        text.starts_with(
            "{\"severity\":\"error\",\"file\":\"a.imud\",\"line\":3,\"column\":5,\"endLine\":3,\"endColumn\":12,"
        ),
        "{text}"
    );
    fs::write(dir.join("a.imud"), "println(1)\n").unwrap();
    let out = isimud(&dir, &["check", "a.imud", "--json"]);
    assert!(out.status.success());
    assert_eq!(stdout(&out), "");
}

#[test]
fn check_can_read_the_text_from_standard_input() {
    let files = [
        (
            "main.imud",
            "levelDefine: high\nimport lib\nprintln(lib.old())\n",
        ),
        ("lib.imud", "levelDefine: high\npublic fn new(): return 1\n"),
    ];
    let out = with_files("stdin", &files, &["check", "main.imud"]);
    assert_eq!(out.status.code(), Some(1));
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("stdin");
    let args = ["check", "main.imud", "--stdin"];
    let out = isimud_with_input(&dir, &args, "import lib\nprintln(lib.new())\n");
    assert_eq!(stderr(&out), "");
    assert!(out.status.success());
    let out = isimud_with_input(&dir, &["check", "none.imud", "--stdin"], "\n  x = 1\n");
    assert!(
        stderr(&out).contains("unexpected indentation\n --> none.imud:2:3\n"),
        "{}",
        stderr(&out)
    );
}

#[test]
fn check_can_accept_a_file_without_main() {
    let files = [("lib.imud", "levelDefine: high\npublic fn f(): return 1\n")];
    let out = with_files("library", &files, &["check", "lib.imud"]);
    assert_eq!(out.status.code(), Some(1));
    let out = with_files("library", &files, &["check", "--module", "lib.imud"]);
    assert_eq!(stderr(&out), "");
    assert!(out.status.success());
    let files = [("lib.imud", "levelDefine: high\npublic fn f(): return x\n")];
    let out = with_files("library", &files, &["check", "--module", "lib.imud"]);
    assert!(stderr(&out).contains("unknown name `x`"));
}

#[test]
fn only_an_installed_isimud_is_updated() {
    let dir = workdir("update");
    for args in [&["update"][..], &["update", "--check"]] {
        let out = isimud(&dir, args);
        assert_eq!(out.status.code(), Some(1));
        let error = stderr(&out);
        assert!(
            error.contains("was not put there by the installer"),
            "{error}"
        );
    }
    let out = isimud(&dir, &["update", "now"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).starts_with("error: unexpected argument `now`\n"));
}

/// What the program does not use of the library stays out of it. On macOS, the parts of a file
/// are so large that small programs have the same size.
#[cfg(not(target_os = "macos"))]
#[test]
fn executables_have_only_the_parts_they_use() {
    let dir = workdir("small_programs");
    let size = |name: &str, text: &str| {
        fs::write(dir.join("t.imud"), text).unwrap();
        let built = isimud(&dir, &["build", "t.imud", "-o", name]);
        assert!(built.status.success(), "{}", stderr(&built));
        fs::metadata(dir.join(name)).unwrap().len()
    };
    let plain = size("plain", "println('hi')");
    let network = size("network", "import std.net\nnet.connect('localhost', 1)");
    assert!(plain + 4000 < network, "{plain} and {network}");
}

/// Windows has codes of 32 bits, and those of programs that crash are large.
#[test]
fn run_gives_the_whole_code_of_the_program() {
    let out = with_files(
        "whole_code",
        &[
            (
                "leave.c",
                "#include <stdlib.h>\nvoid leave(void) { exit(70007); }\n",
            ),
            (
                "t.imud",
                "levelDefine: low\nextern \"C\" from \"leave.c\" { fn leave(); }\nfn main() { unsafe { leave(); } }\n",
            ),
        ],
        &["run", "t.imud"],
    );
    let code = if cfg!(windows) { 70007 } else { 70007 & 255 };
    assert_eq!(out.status.code(), Some(code), "{}", stderr(&out));
}

#[test]
fn check_sees_every_file_that_is_open_in_an_editor() {
    let files = [
        ("main.imud", "levelDefine: high\nimport lib\nimport a.b\n"),
        ("lib.imud", "levelDefine: high\npublic fn old(): return 1\n"),
        (
            "a/b.imud",
            "levelDefine: high\npublic fn kept(): return 2\n",
        ),
    ];
    with_files("open_files", &files, &["check", "main.imud"]);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("open_files");
    let whole = dir.join("lib.imud");
    let main = "import lib\nimport a.b\nimport fresh\nprintln(lib.new(), b.kept(), fresh.é())\n";
    let args = ["check", "main.imud", "--open-files"];
    let input = open_files(&[
        ("main.imud", main),
        (whole.to_str().unwrap(), "public fn new(): return 'olá'\n"),
        // Not on the disk yet.
        ("fresh.imud", "public fn é(): return 1\n"),
    ]);
    let out = isimud_with_input(&dir, &args, &input);
    assert_eq!(stderr(&out), "");
    assert!(out.status.success());

    // Errors in them are found too, at their places.
    let input = open_files(&[
        ("main.imud", main),
        ("lib.imud", "public fn new(): return nope\n"),
        ("fresh.imud", "public fn é(): return 1\n"),
    ]);
    let out = isimud_with_input(&dir, &args, &input);
    assert!(
        stderr(&out).contains("unknown name `nope`\n --> lib.imud:1:25\n"),
        "{}",
        stderr(&out)
    );

    let input = open_files(&[
        ("main.imud", "import lib\nprintln(lib.n)\n"),
        ("lib.imud", "public fn newest(): return 1\n"),
    ]);
    let args = ["complete", "main.imud", "--open-files", "--at", "2:14"];
    let out = isimud_with_input(&dir, &args, &input);
    assert!(
        stdout(&out).contains("\"label\":\"newest\""),
        "{}",
        stderr(&out)
    );

    for input in ["", "x main.imud\n", "9 main.imud\nab", "1 main.imud\né"] {
        let out = isimud_with_input(&dir, &["check", "main.imud", "--open-files"], input);
        assert_eq!(out.status.code(), Some(1), "{input:?}");
        assert!(
            stderr(&out).starts_with("error: standard input does not have the open files"),
            "{input:?}: {}",
            stderr(&out)
        );
    }
    let out = isimud(&dir, &["check", "main.imud", "--open-files", "--stdin"]);
    assert_eq!(out.status.code(), Some(2));
}

/// Runs `isimud` with a cache of its own, and the clang that is installed.
fn isimud_with_cache(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_isimud"))
        .current_dir(dir)
        .args(args)
        .env("ISIMUD_CACHE", dir.join("cache"))
        .env_remove("ISIMUD_CLANG")
        .output()
        .unwrap()
}

fn cached(dir: &Path) -> Vec<String> {
    let entries = fs::read_dir(dir.join("cache")).into_iter().flatten();
    let mut names: Vec<_> = entries
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[test]
fn a_release_does_the_same_as_a_debug_build() {
    let dir = workdir("release");
    let text = "import std.env\nprintln(env.args(), 2 ** 10, sum([x * x for x in range(100)]))\n";
    fs::write(dir.join("a.imud"), text).unwrap();
    let expected = "[\"one\", \"--release\"] 1024 328350\n";
    for args in [
        &["run", "a.imud", "one", "--release"][..],
        &["run", "--release", "a.imud", "one", "--release"],
    ] {
        let out = isimud_with_cache(&dir, args);
        assert_eq!(stdout(&out), expected, "{}", stderr(&out));
    }
    let out = isimud_with_cache(&dir, &["build", "a.imud", "--release", "-o", "a.out"]);
    assert!(out.status.success(), "{}", stderr(&out));
    let run = Command::new(dir.join("a.out"))
        .args(["one", "--release"])
        .output()
        .unwrap();
    assert_eq!(stdout(&run), expected);

    let out = isimud(&dir, &["build", "a.imud", "--release", "--emit-llvm"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("`--release` cannot be combined with `--emit-llvm`"));
}

/// The optimizer would make a loop of a call at the end of a function, which never ends.
#[test]
fn endless_recursion_still_panics_in_a_release() {
    let dir = workdir("release_endless");
    fs::write(
        dir.join("a.imud"),
        "levelDefine: medium\nfn main() { main() }\n",
    )
    .unwrap();
    let ir = stdout(&isimud(&dir, &["build", "a.imud", "--emit-llvm"]));
    let function = ir.lines().find(|line| line.contains("@\"isimud.main\"()"));
    assert!(
        function
            .unwrap()
            .contains("\"disable-tail-calls\"=\"true\"")
    );
    let out = isimud_with_cache(&dir, &["run", "--release", "a.imud"]);
    assert_eq!(
        stderr(&out),
        "panic: stack overflow in `main` at a.imud:2:4\n"
    );
}

#[test]
fn the_runtime_is_compiled_once_for_each_way_to_build() {
    let dir = workdir("cache");
    fs::write(dir.join("a.imud"), "println(1)\n").unwrap();
    fs::write(
        dir.join("b.imud"),
        "fn f(): return 2\nprintln(await async f())\n",
    )
    .unwrap();
    for (args, count) in [
        (&["run", "a.imud"][..], 1),
        (&["run", "a.imud"], 1),
        (&["run", "--release", "a.imud"], 2),
        (&["run", "b.imud"], 3),
        (&["run", "a.imud"], 3),
    ] {
        let out = isimud_with_cache(&dir, args);
        assert!(out.status.success(), "{args:?}: {}", stderr(&out));
        assert_eq!(cached(&dir).len(), count, "{args:?}: {:?}", cached(&dir));
    }
    // What is there is used, and a folder that cannot be is no problem.
    for name in cached(&dir) {
        fs::write(dir.join("cache").join(name), "broken").unwrap();
    }
    assert_eq!(
        isimud_with_cache(&dir, &["run", "a.imud"]).status.code(),
        Some(1)
    );
    fs::remove_dir_all(dir.join("cache")).unwrap();
    fs::write(dir.join("cache"), "a file").unwrap();
    let out = isimud_with_cache(&dir, &["run", "a.imud"]);
    assert_eq!(stdout(&out), "1\n", "{}", stderr(&out));
}

/// Another clang could be a script that does anything, so nothing of it is kept.
#[test]
fn nothing_is_cached_for_a_chosen_clang() {
    let dir = workdir("no_cache");
    fs::write(dir.join("a.imud"), "println(1)\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_isimud"))
        .current_dir(&dir)
        .args(["run", "a.imud"])
        .env("ISIMUD_CACHE", dir.join("cache"))
        .env(
            "ISIMUD_CLANG",
            std::env::var_os("ISIMUD_CLANG").unwrap_or("clang".into()),
        )
        .output()
        .unwrap();
    assert_eq!(stdout(&out), "1\n", "{}", stderr(&out));
    assert!(!dir.join("cache").exists());
}
