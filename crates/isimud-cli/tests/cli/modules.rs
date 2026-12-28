//! Programs of several files.

use super::*;

#[test]
fn a_program_can_span_several_files() {
    let files = [
        (
            "app/main.imud",
            "namespace app.main
            import app.math
            import app.text.format as fmt
            import app.math.{square, half}
            fn main() {
                println(math.square(3) + square(4))
                println(fmt.label(\"half\", half(5.0)))
                helper()
                println(\"{math.square(math.square(2))}\")
            }
            fn helper() { println(\"main\") }",
        ),
        (
            "app/math.imud",
            "namespace app.math
            public fn int square(n: int) { helper(); return n * n }
            public fn float half(x: float) { return x / 2 }
            fn helper() { println(\"math\") }",
        ),
        (
            "app/text/format.imud",
            "import app.math
            public fn string label(name: string, value: float) {
                return \"{name}: {value}, {math.half(value)}\"
            }",
        ),
    ];
    let expected = "math\nmath\n25\nhalf: 2.5, 1.25\nmain\nmath\nmath\n16\n";
    let out = with_files("modules", &files, &["run", "app/main.imud"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), expected);

    // The root comes from the namespace, not from the current directory.
    let out = isimud(
        &Path::new(env!("CARGO_TARGET_TMPDIR")).join("modules/app"),
        &["run", "main.imud"],
    );
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), expected);
}

#[test]
fn modules_may_import_each_other() {
    let files = [
        (
            "even.imud",
            "import odd
            fn main() { println(is_even(10)); println(odd.is_odd(10)) }
            public fn bool is_even(n: int) { return n == 0 || odd.is_odd(n - 1) }",
        ),
        (
            "odd.imud",
            "import even
            fn int main() { return 1 }
            public fn bool is_odd(n: int) { return n != 0 && even.is_even(n - 1) }",
        ),
    ];
    let out = with_files("cycle", &files, &["run", "even.imud"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "true\nfalse\n");
}

#[test]
fn panics_name_the_file_they_happen_in() {
    let files = [
        (
            "main.imud",
            "import lib.math\nfn main() { println(math.div(1, 0)) }",
        ),
        (
            "lib/math.imud",
            "\n\npublic fn int div(a: int, b: int) { return a / b }",
        ),
    ];
    let out = with_files("module_panic", &files, &["run", "main.imud"]);
    assert_eq!(
        stderr(&out).replace('\\', "/"),
        "panic: division by zero at lib/math.imud:3:44\n"
    );
}

#[test]
fn errors_from_every_file_are_reported() {
    let files = [
        (
            "main.imud",
            "import a\nimport b.c\nimport gone.away\nfn main() {}",
        ),
        ("a.imud", "fn f( {}"),
        ("b/c.imud", "namespace b.d\nlett"),
        ("t.imud", "import u\nfn main() { x }"),
        ("u.imud", "public fn f() { y }"),
    ];
    let errors = errors_with_files("module_errors", &files, "main.imud");
    for expected in [
        "error: cannot find module `gone.away`\n --> main.imud:3:8\n",
        "= help: expected it at `gone/away.imud`\n",
        "error: expected a parameter name, found `{`\n --> a.imud:1:28\n",
        "--> b/c.imud:2:1\n",
    ] {
        assert!(errors.contains(expected), "{expected}\n{errors}");
    }

    let errors = errors_with_files("module_type_errors", &files, "t.imud");
    let x = errors.find("unknown name `x`\n --> t.imud:2:13\n").unwrap();
    let y = errors.find("unknown name `y`\n --> u.imud:1:38\n").unwrap();
    assert!(x < y);
}

#[test]
fn a_namespace_must_match_the_path_when_it_matters() {
    let files = [
        ("main.imud", "import math\nfn main() {}"),
        ("math.imud", "namespace other.math"),
        (
            "wrong.imud",
            "namespace app.wrong\nimport math\nfn main() {}",
        ),
        ("alone.imud", "namespace app.alone\nfn main() {}"),
    ];
    let errors = errors_with_files("namespaces", &files, "main.imud");
    assert!(
        errors.starts_with(
            "error: this file is imported as `math`, but its namespace is `other.math`\n \
             --> math.imud:1:32\n"
        ),
        "{errors}"
    );
    let errors = errors_with_files("namespaces", &files, "wrong.imud");
    assert!(
        errors.starts_with(
            "error: namespace `app.wrong` does not match the path of this file\n \
             --> wrong.imud:1:32\n"
        ),
        "{errors}"
    );
    assert!(
        errors.contains("help: save it as `app/wrong.imud`"),
        "{errors}"
    );
    let out = with_files("namespaces", &files, &["check", "alone.imud"]);
    assert!(out.status.success(), "{}", stderr(&out));
}

#[test]
fn build_refuses_to_overwrite_an_imported_file() {
    let files = [
        ("main.imud", "import lib\nfn main() {}"),
        ("lib.imud", "public fn f() {}"),
    ];
    let out = with_files(
        "overwrite_import",
        &files,
        &["build", "main.imud", "-o", "lib.imud"],
    );
    assert_eq!(
        stderr(&out),
        "error: output `lib.imud` would overwrite a source file\n"
    );
}

#[test]
#[cfg(any(windows, target_os = "macos"))]
fn a_module_name_must_match_the_file_exactly() {
    let files = [
        ("main.imud", "import Math\nfn main() {}"),
        ("math.imud", "public fn f() {}"),
    ];
    let errors = errors_with_files("module_case", &files, "main.imud");
    assert!(
        errors.starts_with("error: module `Math` does not match the case of `math.imud`\n"),
        "{errors}"
    );
}
