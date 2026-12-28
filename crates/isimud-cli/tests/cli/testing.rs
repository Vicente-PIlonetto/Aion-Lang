//! `assert` and `isimud test`.

use crate::library::assert_levels;
use crate::*;

#[track_caller]
fn assert_fails(test: &str, text: &str, message: &str) {
    let out = with_files(test, &[("t.imud", text)], &["run", "t.imud"]);
    assert_eq!(out.status.code(), Some(101), "{}", stderr(&out));
    assert_eq!(
        stderr(&out),
        format!("panic: assertion failed: {message}\n")
    );
}

#[test]
fn assert_does_nothing_if_all_is_well() {
    let high = "fn one(): return 1
assert(one() == 1)
assert(one() < 2 and [1, 2], 'message')
assert('a' in 'cat')
println('done')
";
    assert_levels(
        "assert_passes",
        [
            ("high", high, "done\n"),
            (
                "medium",
                "fn main() { let n = 2; assert(n == 2); assert(n > 1, \"message\"); println(1) }",
                "1\n",
            ),
            (
                "low",
                "fn main() { let n: i32 = 2; assert(n == 2); let p: *i32 = null; assert(p == null); println(1) }",
                "1\n",
            ),
        ],
    );
}

#[test]
fn assert_shows_what_was_compared() {
    assert_fails(
        "assert_numbers",
        "levelDefine: high\nfn total(items): return sum(items)\nassert(total([1, 2]) == 4)\n",
        "total([1, 2]) == 4 (3 == 4) at t.imud:3:1",
    );
    assert_fails(
        "assert_texts",
        "levelDefine: high\nname = 'Ana'\nassert(name == 'Bia', 'wrong ' + name)\n",
        "name == 'Bia' (\"Ana\" == \"Bia\"): wrong Ana at t.imud:3:1",
    );
    assert_fails(
        "assert_lists",
        "levelDefine: high\nitems = ['a', 'b']\nassert(items != ['a',\n    'b'])\n",
        "items != ['a', 'b'] ([\"a\", \"b\"] != [\"a\", \"b\"]) at t.imud:3:1",
    );
    assert_fails(
        "assert_plain",
        "levelDefine: high\nis_open = false\nassert(is_open)\n",
        "is_open at t.imud:3:1",
    );
    // Below the high level, it needs no library for strings.
    assert_fails(
        "assert_low",
        "levelDefine: low\nfn main() {\n    let n: u8 = 7;\n    assert(n >= 8, \"too small\");\n}\n",
        "n >= 8 (7 >= 8): too small at t.imud:4:5",
    );
}

/// Each side runs once, and the message only if it is needed.
#[test]
fn assert_evaluates_each_part_once() {
    let text = "levelDefine: high
fn next(name):
    println(name)
    return 1
fn message():
    println('message')
    return 'text'
assert(next('left') == next('right'), message())
";
    let out = with_files("assert_once", &[("t.imud", text)], &["run", "t.imud"]);
    assert_eq!(stdout(&out), "left\nright\n", "{}", stderr(&out));
}

#[test]
fn wrong_asserts_are_errors() {
    let errors = errors_with_files(
        "assert_errors",
        &[(
            "t.imud",
            "fn main() { assert(1); assert(); assert(true, 2); let x = assert(true) }",
        )],
        "t.imud",
    );
    for message in [
        "expected `bool`, found `int`",
        "`assert` takes 1 or 2 arguments, but 0 were given",
        "expected `string`, found `int`",
    ] {
        assert!(errors.contains(message), "{errors}");
    }
}

/// A program can have an `assert` of its own.
#[test]
fn assert_can_be_the_name_of_a_function() {
    let text = "levelDefine: high\nfn assert(x): println('mine', x)\nassert(3)\n";
    let out = with_files("assert_own", &[("t.imud", text)], &["run", "t.imud"]);
    assert_eq!(stdout(&out), "mine 3\n", "{}", stderr(&out));
}

const PROJECT: (&str, &str) = ("isimud.toml", "[package]\nname = \"shop\"\n");
const MAIN: (&str, &str) = (
    "src/main.imud",
    "levelDefine: high\nimport prices\nprintln('the program ran')\n",
);
const PRICES: (&str, &str) = (
    "src/prices.imud",
    "public fn int total(a: int, b: int) { return a + b }
fn int secret() { return 7 }
fn test_inside() { assert(secret() == 7) }
",
);

/// The output of `isimud test` with the times left out and `/` in paths.
fn output(out: &Output) -> String {
    stdout(out).replace('\\', "/")
}

#[test]
fn a_project_runs_its_tests() {
    let high = "levelDefine: high
import prices
limit = 4
fn test_total(): assert(prices.total(1, 2) == 3)
fn test_wrong():
    println('looking')
    assert(prices.total(1, 2) == limit)
fn test_error(): raise 'no price'
fn helper(): return 1
";
    let files = [PROJECT, MAIN, PRICES, ("tests/shop.imud", high)];
    let out = with_files("test_project", &files, &["test"]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    let expected = "src/prices.imud
  ok      test_inside
tests/shop.imud
  ok      test_total
  failed  test_wrong
  failed  test_error

test_wrong, in tests/shop.imud:
  looking
  panic: assertion failed: prices.total(1, 2) == limit (3 == 4) at tests/shop.imud:7:5

test_error, in tests/shop.imud:
  unhandled error: no price at tests/shop.imud:8:18

2 passed, 2 failed
";
    assert_eq!(output(&out), expected, "{}", stderr(&out));
}

#[test]
fn tests_can_be_chosen() {
    let low = "levelDefine: low\nfn main() { println(9); }\nfn test_a() { assert(1 == 1); }\nfn test_ab() throws { }\n";
    let files = [PROJECT, MAIN, PRICES, ("tests/low.imud", low)];
    let out = with_files("test_chosen", &files, &["test", "tests/low.imud"]);
    let expected = "tests/low.imud\n  ok      test_a\n  ok      test_ab\n\n2 passed\n";
    assert_eq!(output(&out), expected, "{}", stderr(&out));
    assert_eq!(out.status.code(), Some(0));

    let args = ["test", "--release", "--only", "ab"];
    let out = with_files("test_chosen", &files, &args);
    let expected = "tests/low.imud\n  ok      test_ab\n\n1 passed\n";
    assert_eq!(output(&out), expected, "{}", stderr(&out));

    // Without a project, a file or a folder has to be named.
    let alone = [("some/one.imud", low)];
    let out = with_files("test_alone", &alone, &["test", "some"]);
    let expected = "some/one.imud\n  ok      test_a\n  ok      test_ab\n\n2 passed\n";
    assert_eq!(output(&out), expected, "{}", stderr(&out));
}

/// Nothing passes by accident.
#[test]
fn tests_that_cannot_run_are_failures() {
    let quits = "levelDefine: high\nimport std.process\nfn test_quits(): process.exit(0)\n";
    let broken = "fn test_types() { let x: int = \"a\" }";
    let files = [("t/a.imud", quits), ("t/b.imud", broken)];
    let out = with_files("test_quits", &files, &["test", "t"]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    let text = output(&out);
    assert!(text.contains("failed  test_quits"), "{text}");
    assert!(text.contains("the test ended the program"), "{text}");
    assert!(text.contains("t/b.imud\n  does not compile"), "{text}");
    assert!(
        text.contains("0 passed, 1 failed, 1 file does not compile"),
        "{text}"
    );
    assert!(stderr(&out).contains("expected `int`, found `string`"));

    let out = with_files(
        "test_none",
        &[("t/a.imud", "fn main() { }")],
        &["test", "t"],
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(
        stderr(&out).contains("there are no tests in `t`"),
        "{}",
        stderr(&out)
    );
    assert!(stderr(&out).contains("name starts with `test_`"));
}

#[test]
fn tests_take_and_give_nothing() {
    let text = "levelDefine: medium\nfn test_a(n: int) { }\nfn int test_b() { return 1 }\n";
    let out = with_files("test_signatures", &[("t.imud", text)], &["test", "t.imud"]);
    assert_eq!(out.status.code(), Some(1));
    let errors = stderr(&out);
    assert!(errors.contains("a test takes no parameters"), "{errors}");
    assert!(errors.contains("a test gives no value"), "{errors}");
}

/// A test can have the name of what it tests, and the other commands find what it imports.
#[test]
fn tests_find_the_modules_of_the_project() {
    let test =
        "levelDefine: high\nimport prices\nfn test_total(): assert(prices.total(1, 2) == 3)\n";
    let deep =
        "levelDefine: medium\nimport prices\nfn test_deep() { assert(prices.total(0, 0) == 0) }\n";
    let files = [
        PROJECT,
        MAIN,
        PRICES,
        ("tests/prices.imud", test),
        ("tests/more/deep.imud", deep),
    ];
    let out = with_files("test_names", &files, &["test", "tests"]);
    let expected = "tests/more/deep.imud\n  ok      test_deep\ntests/prices.imud\n  \
                    ok      test_total\n\n2 passed\n";
    assert_eq!(output(&out), expected, "{}", stderr(&out));

    let args = ["check", "--module", "tests/more/deep.imud"];
    let out = with_files("test_names", &files, &args);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));

    let args = ["complete", "tests/prices.imud", "--at", "3:34"];
    let out = with_files("test_names", &files, &args);
    assert!(stdout(&out).contains("\"total\""), "{}", stdout(&out));
}

#[test]
fn a_constant_function_is_no_test() {
    let text = "const fn test_a() { }";
    let out = with_files("test_constant", &[("t.imud", text)], &["test", "t.imud"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        stderr(&out).contains("a `const fn` while compiling"),
        "{}",
        stderr(&out)
    );
}

#[test]
fn assert_is_not_for_kernels_or_constants() {
    let text = "levelDefine: low\npublic extern \"C\" fn start(n: i32) { assert(n == 1); }\n";
    let args = ["check", "t.imud", "--target", "x86_64-none"];
    let out = with_files("assert_bare", &[("t.imud", text)], &args);
    assert!(stderr(&out).contains("`assert`"), "{}", stderr(&out));
    let text = "const fn int one() { assert(true); return 1 }\nconst ONE = one()\nfn main() { println(ONE) }";
    let errors = errors_with_files("assert_const", &[("t.imud", text)], "t.imud");
    assert!(errors.contains("`assert`"), "{errors}");
}
