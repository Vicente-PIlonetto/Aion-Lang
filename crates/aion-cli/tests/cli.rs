//! End-to-end tests: they run the real `aion` binary, which calls clang, and
//! then run the executables it produces.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn aion(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_aion"))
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
        dir.join("t.aion"),
        medium(&format!("fn main() {{\n{body}\n}}\n")),
    )
    .unwrap();
    aion(&dir, &["run", "t.aion"])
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

#[test]
fn build_produces_a_standalone_native_executable() {
    let dir = workdir("hello");
    fs::copy(
        repo_root().join("examples/hello.aion"),
        dir.join("hello.aion"),
    )
    .unwrap();
    let out = aion(&dir, &["build", "hello.aion"]);
    assert!(out.status.success(), "{}", stderr(&out));

    let exe = dir
        .join("build")
        .join(format!("hello{}", std::env::consts::EXE_SUFFIX));
    if cfg!(target_os = "linux") {
        assert!(fs::read(&exe).unwrap().starts_with(b"\x7fELF"));
    }
    // It must not need the compiler, clang or the source.
    fs::remove_file(dir.join("hello.aion")).unwrap();
    let run = Command::new(&exe).env_clear().output().unwrap();
    assert!(run.status.success());
    assert_eq!(stdout(&run), "Hello, AION!\n");
}

#[test]
fn run_prints_hello_and_leaves_no_files_behind() {
    let dir = workdir("run_hello");
    let temp = workdir("run_hello_temp");
    fs::copy(
        repo_root().join("examples/hello.aion"),
        dir.join("hello.aion"),
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_aion"))
        .current_dir(&dir)
        // Unix reads TMPDIR and Windows reads TMP.
        .env("TMPDIR", &temp)
        .env("TMP", &temp)
        .args(["run", "hello.aion"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(stdout(&out), "Hello, AION!\n");
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
    assert_eq!(fs::read_dir(&temp).unwrap().count(), 0);
}

#[test]
fn the_expressions_example_works() {
    let out = aion(&repo_root(), &["run", "examples/expressions.aion"]);
    assert_eq!(
        stdout(&out),
        "7\n9\n3.5\n-4\n1\n1280\ntrue\nfalse\nOlá, {mundo} \u{1F985}\n"
    );
}

#[test]
fn the_functions_example_works() {
    let out = aion(&repo_root(), &["run", "examples/functions.aion"]);
    assert_eq!(stdout(&out), "43\nfalse\n");
}

#[test]
fn the_primes_example_works() {
    let out = aion(&repo_root(), &["run", "examples/primes.aion"]);
    assert_eq!(stdout(&out), "2\n3\n5\n7\n11\n13\n17\n19\n23\n29\n10\n");
}

#[test]
fn the_numbers_example_works() {
    let out = aion(&repo_root(), &["run", "examples/numbers.aion"]);
    assert_eq!(stdout(&out), "160\n97.7\n97\n");
}

#[test]
fn runs_the_generics_example() {
    let out = aion(&repo_root(), &["run", "examples/generics.aion"]);
    assert_eq!(
        stdout(&out),
        "Pair(left: 30, right: \"age\")\nages: 41\nprices: 2.5\nempty: nothing\n",
        "{}",
        stderr(&out)
    );
}

#[test]
fn runs_the_enums_example() {
    let out = aion(&repo_root(), &["run", "examples/enums.aion"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(
        stdout(&out),
        "a circle, 3.0 wide\na rectangle of 2.0 by 3.0\nnothing\n"
    );
}

#[test]
fn runs_the_structs_example() {
    let out = aion(&repo_root(), &["run", "examples/structs.aion"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(
        stdout(&out),
        "small: radius 0.5 at (1.0, 2.0)\nlarge: radius 2.0 at (11.0, 2.0)\n"
    );
}

#[test]
fn the_strings_example_works() {
    let out = aion(&repo_root(), &["run", "examples/strings.aion"]);
    assert_eq!(
        stdout(&out),
        "Hello, AION! 6 * 7 = 42\n================\n3... 2... 1... go!\n"
    );
}

#[test]
fn the_modules_example_works() {
    let out = aion(&repo_root(), &["run", "examples/modules/main.aion"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "Area: 12.56636\n25\n");

    let indirect = "examples/modules/../modules/main.aion";
    let out = aion(&repo_root(), &["check", indirect]);
    assert_eq!(stderr(&out), "");
}

#[test]
fn build_honours_the_output_path() {
    let dir = workdir("output_path");
    fs::write(
        dir.join("a.aion"),
        "levelDefine: medium\nfn main() { println(1) }",
    )
    .unwrap();
    let out = aion(&dir, &["build", "a.aion", "-o", "out/program"]);
    assert!(out.status.success(), "{}", stderr(&out));
    let run = Command::new(dir.join("out/program")).output().unwrap();
    assert_eq!(stdout(&run), "1\n");
}

#[test]
fn build_never_overwrites_the_source() {
    let dir = workdir("overwrite");
    fs::write(dir.join("a.aion"), "levelDefine: medium\nfn main() {}").unwrap();
    let out = aion(&dir, &["build", "a.aion", "-o", "./a.aion"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("would overwrite a source file"));
    assert_eq!(
        fs::read_to_string(dir.join("a.aion")).unwrap(),
        "levelDefine: medium\nfn main() {}"
    );
}

#[cfg(unix)]
#[test]
fn building_over_a_hard_link_to_the_source_keeps_the_source() {
    let dir = workdir("hard_link");
    fs::write(dir.join("a.aion"), "levelDefine: medium\nfn main() {}").unwrap();
    fs::hard_link(dir.join("a.aion"), dir.join("out")).unwrap();
    aion(&dir, &["build", "a.aion", "-o", "out"]);
    assert_eq!(
        fs::read_to_string(dir.join("a.aion")).unwrap(),
        "levelDefine: medium\nfn main() {}"
    );
}

#[test]
fn integers_cover_their_whole_range() {
    assert_eq!(
        output_of(
            "range",
            "println(-9223372036854775808)\nprintln(9223372036854775807)"
        ),
        "-9223372036854775808\n9223372036854775807\n"
    );
}

#[test]
fn comparisons_and_logic() {
    let body = "println(1 < 1)\nprintln(1 <= 1)\nprintln(-1 > 1)\nprintln(1 >= 2)\n\
                println(1 != 2)\nprintln(true == false)\nprintln(true || false)\nprintln(!true)";
    assert_eq!(
        output_of("logic", body),
        "false\ntrue\nfalse\nfalse\ntrue\nfalse\ntrue\nfalse\n"
    );
}

/// Runs a whole program that must succeed and returns what it printed.
fn output_of_program(test: &str, text: &str) -> String {
    let dir = workdir(test);
    fs::write(dir.join("t.aion"), medium(text)).unwrap();
    let out = aion(&dir, &["run", "t.aion"]);
    assert!(out.status.success(), "{}", stderr(&out));
    stdout(&out)
}

#[test]
fn variables_hold_and_change_values_of_every_type() {
    let body = "let a = 2\nvar b = a * 10\nb = b + a\nprintln(b)\n\
                var s = \"one\"\nprintln(s)\ns = \"three\"\nprintln(s)\n\
                var t = a == 2\nt = !t\nprintln(t)";
    assert_eq!(output_of("variables", body), "22\none\nthree\nfalse\n");
}

#[test]
fn functions_take_and_return_values_of_every_type() {
    let text = "fn main() {
        println(sub(10, 4))
        println(second(true, \"no\", \"yes\"))
        println(flip(false))
    }
    fn int sub(a: int, b: int) { return a - b }
    fn string second(flag: bool, a: string, b: string) {
        let kept = b
        return kept
    }
    fn bool flip(b: bool) { return !b }";
    assert_eq!(output_of_program("functions", text), "6\nyes\ntrue\n");
}

#[test]
fn recursion_stops_through_short_circuit() {
    let text = "fn main() { println(even(10)); println(even(7)) }
    fn bool even(n: int) { return n == 0 || n > 1 && even(n - 2) }";
    assert_eq!(output_of_program("recursion", text), "true\nfalse\n");
}

#[test]
fn operands_and_arguments_run_from_left_to_right() {
    let text = "fn main() { println(add(say(1), say(2)) + say(3)) }
    fn int say(n: int) { println(n); return n }
    fn int add(a: int, b: int) { return a + b }";
    assert_eq!(output_of_program("order", text), "1\n2\n3\n6\n");
}

#[test]
fn nothing_after_a_return_runs() {
    let text = "fn main() { println(1); return; println(2); return }";
    assert_eq!(output_of_program("after_return", text), "1\n");
}

#[test]
fn if_runs_the_first_true_branch() {
    let text = "fn main() { grade(95); grade(75); grade(10); if false { println(1) }; println(2) }
    fn grade(n: int) {
        if n >= 90 { println(\"A\") }
        else if n >= 70 { println(\"B\") }
        else { println(\"C\") }
    }";
    assert_eq!(output_of_program("if", text), "A\nB\nC\n2\n");
}

#[test]
fn loops_repeat_break_and_continue() {
    let body = "var i = 0
    while i < 5 {
        i = i + 1
        if i == 2 { continue }
        if i == 4 { break }
        println(i)
    }
    loop {
        i = i + 10
        if i > 30 && i % 2 == 0 { break }
    }
    println(i)";
    assert_eq!(output_of("loops", body), "1\n3\n34\n");
}

#[test]
fn break_and_continue_act_on_the_innermost_loop() {
    let body = "var a = 0
    while a < 3 {
        a = a + 1
        var b = 0
        loop {
            b = b + 1
            if b < 2 { continue }
            break
        }
        println(a * 10 + b)
    }";
    assert_eq!(output_of("nested_loops", body), "12\n22\n32\n");
}

#[test]
fn a_block_that_only_leaves_is_valid_everywhere() {
    let text =
        "fn main() { println(f(true)); println(f(false)); loop { return; break }; println(9) }
    fn int f(b: bool) {
        loop {
            if b { return 1 } else { break }
            println(8)
        }
        return 2
        while true { return 3 }
    }";
    assert_eq!(output_of_program("leaving", text), "1\n2\n");
}

#[test]
fn every_integer_type_holds_its_whole_range() {
    let mut body = String::new();
    let mut expected = String::new();
    for bits in [8u32, 16, 32, 64] {
        let (min, max) = (-(1i128 << (bits - 1)), (1i128 << (bits - 1)) - 1);
        let unsigned_max = (1i128 << bits) - 1;
        body += &format!("let min{bits}: i{bits} = {min}\nprintln(min{bits})\n");
        body += &format!("let max{bits}: i{bits} = {max}\nprintln(max{bits})\n");
        body += &format!("let u{bits}x: u{bits} = {unsigned_max}\nprintln(u{bits}x)\n");
        body += &format!("println(u{bits}x > 1)\nprintln(u{bits}x / 2)\nprintln(u{bits}x % 10)\n");
        expected += &format!("{min}\n{max}\n{unsigned_max}\ntrue\n");
        expected += &format!("{}\n{}\n", unsigned_max / 2, unsigned_max % 10);
    }
    assert_eq!(output_of("int_ranges", &body), expected);
}

#[test]
fn every_integer_type_detects_overflow() {
    for (index, (ty, value, operation)) in [
        ("i8", "127", "a + 1"),
        ("i8", "-128", "-a"),
        ("i16", "-32768", "a / -1"),
        ("i32", "2147483647", "a * 2"),
        ("u8", "255", "a + 1"),
        ("u16", "0", "a - 1"),
        ("u32", "65536", "a * a"),
        ("u64", "18446744073709551615", "a + 1"),
    ]
    .into_iter()
    .enumerate()
    {
        assert_panics(
            &format!("overflow{index}"),
            &format!("let a: {ty} = {value}\nprintln({operation})"),
            "integer overflow at t.aion:3:9",
        );
    }
    assert_panics(
        "unsigned_zero",
        "let a: u8 = 0\nprintln(1 / a)",
        "division by zero at t.aion:3:9",
    );
}

#[test]
fn floats_follow_ieee_754_and_print_round_trip() {
    let body = "let z = 0.0
    println(0.1 + 0.2); println(1.0); println(-z); println(1.0 / z); println(-1.0 / z)
    println(z / z); println(z / z == z / z); println(z / z != z / z)
    println(7.5 % 2.0); println(-7.5 % 2.0)
    println(1e15); println(1e16); println(0.00001); println(0.000001); println(1.5e300); println(5e-324)
    println(1.5 < 2); println(123456.789)";
    assert_eq!(
        output_of("floats", body),
        "0.30000000000000004\n1.0\n-0.0\ninf\n-inf\nnan\nfalse\ntrue\n1.5\n-1.5\n\
         1000000000000000.0\n1e16\n0.00001\n1e-6\n1.5e300\n5e-324\ntrue\n123456.789\n"
    );
}

#[test]
fn conversions_keep_the_value() {
    let body = "let a = 200
    println(u8(a)); println(i64(u8(a)) - 201); println(float(a) / 3)
    println(int(3.99)); println(int(-3.99)); println(u8(-0.9)); println(u8(255.9))
    println(u64(a) + 18446744073709551000); println(i8(-a + 100))
    let big: u64 = 18446744073709551615
    println(float(big)); println(int(-9223372036854775808.0))
    println(float(9007199254740993)); println(float(7 / 2))
    println(u64(18446744073709549568.0))";
    assert_eq!(
        output_of("conversions", body),
        "200\n-1\n66.66666666666667\n3\n-3\n0\n255\n18446744073709551200\n-100\n\
         1.8446744073709552e19\n-9223372036854775808\n9007199254740992.0\n3.0\n18446744073709549568\n"
    );
}

#[test]
fn conversions_that_would_change_the_value_panic() {
    for (index, (setup, conversion, ty)) in [
        ("let a = 256", "u8(a)", "u8"),
        ("let a = -1", "u64(a)", "uint"),
        ("let a: u64 = 9223372036854775808", "int(a)", "int"),
        ("let a: u8 = 128", "i8(a)", "i8"),
        ("let a = -129", "i8(a)", "i8"),
        ("let a = 9223372036854775808.0", "int(a)", "int"),
        ("let a = 256.0", "u8(a)", "u8"),
        ("let a = -1.0", "u8(a)", "u8"),
        ("let a = -129.0", "i8(a)", "i8"),
        ("let a = 0.0 / 0.0", "int(a)", "int"),
        ("let a = 18446744073709551616.0", "u64(a)", "uint"),
    ]
    .into_iter()
    .enumerate()
    {
        assert_panics(
            &format!("conversion{index}"),
            &format!("{setup}\nprintln({conversion})"),
            &format!("value does not fit in `{ty}` at t.aion:3:9"),
        );
    }
}

#[test]
fn small_and_unsigned_types_pass_through_functions_and_loops() {
    let text = "fn main() {
        let n: u8 = 250
        for i in n..=255 { println(half(i)) }
        for i in i8(-128)..-126 { println(i) }
    }
    fn float half(n: u8) { return float(n) / 2 }";
    assert_eq!(
        output_of_program("small_types", text),
        "125.0\n125.5\n126.0\n126.5\n127.0\n127.5\n-128\n-127\n"
    );
}

#[test]
fn compound_assignment_updates_the_variable() {
    let body = "var a = 7\na += 3\nprintln(a)\na -= 1\nprintln(a)\na *= 4\nprintln(a)\n\
                a /= 5\nprintln(a)\na %= 4\nprintln(a)\na -= 1 - 2\nprintln(a)";
    assert_eq!(output_of("compound", body), "10\n9\n36\n7\n3\n4\n");
    assert_panics(
        "compound_panic",
        "var a = 1\na /= 0",
        "division by zero at t.aion:3:1",
    );
}

#[test]
fn for_counts_through_exclusive_and_inclusive_ranges() {
    let body = "for i in 0..3 { println(i) }
    for i in -1..=1 { println(i) }
    for i in 5..5 { println(100) }
    for i in 5..=4 { println(200) }
    for i in 7..=7 { println(i) }";
    assert_eq!(output_of("for", body), "0\n1\n2\n-1\n0\n1\n7\n");
}

#[test]
fn for_supports_break_continue_and_nesting() {
    let body = "for i in 1..=3 {
        for j in 1..10 {
            if j == 2 { continue }
            if j == 4 { break }
            println(i * 10 + j)
        }
        if i == 2 { break }
    }";
    assert_eq!(output_of("for_nested", body), "11\n13\n21\n23\n");
}

#[test]
fn for_evaluates_its_bounds_once_in_order() {
    let text = "fn main() {
        var end = 2
        for i in say(0)..say(end) { end += 1; println(end) }
    }
    fn int say(n: int) { println(n); return n }";
    assert_eq!(output_of_program("for_bounds", text), "0\n2\n3\n4\n");
}

#[test]
fn a_range_may_reach_the_limits_of_int() {
    let body = "for i in 9223372036854775806..=9223372036854775807 { println(i); continue }
    for i in 9223372036854775806..9223372036854775807 { println(i) }
    for i in 9223372036854775807..=-9223372036854775808 { println(1) }";
    assert_eq!(
        output_of("for_limits", body),
        "9223372036854775806\n9223372036854775807\n9223372036854775806\n"
    );
}

#[test]
fn a_for_body_that_always_leaves_is_valid() {
    let body = "for i in 0..3 { println(i); break }\nfor i in 0..3 { return }";
    assert_eq!(output_of("for_leaves", body), "0\n");
}

#[test]
fn a_long_loop_does_not_grow_the_stack() {
    let body = "var i = 0
    var last = \"\"
    while i < 3000000 {
        let now = \"x\"
        last = now
        i = i + 1
    }
    println(i)";
    assert_eq!(output_of("long_loop", body), "3000000\n");
}

#[test]
fn deeply_nested_blocks_compile_or_are_rejected() {
    let nested = |n: usize| format!("{}println(1){}", "if true { ".repeat(n), " }".repeat(n));
    assert_eq!(output_of("nested_blocks", &nested(100)), "1\n");
    let out = run_main("too_nested", &nested(100_000));
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(stderr(&out).matches("error:").count(), 1);
    assert!(stderr(&out).starts_with("error: blocks are nested too deeply"));

    let chain = format!(
        "if false {{}}{} else {{ println(2) }}",
        " else if false {}".repeat(20_000)
    );
    assert_eq!(output_of("long_else_if", &chain), "2\n");
}

#[test]
fn logic_operators_skip_the_right_side_when_they_can() {
    let body = "println(false && 1 / 0 == 1)\nprintln(true || 1 / 0 == 1)\n\
                println(true && (false || true))";
    assert_eq!(output_of("short_circuit", body), "false\ntrue\ntrue\n");
    assert_panics(
        "no_short_circuit",
        "true && 1 / 0 == 1",
        "division by zero at t.aion:2:9",
    );
}

#[test]
fn strings_may_contain_nul_and_be_empty() {
    assert_eq!(
        output_of("nul_bytes", "println(\"a\\0b\")\nprintln(\"\")"),
        "a\0b\n\n"
    );
}

#[test]
fn arithmetic_errors_panic_with_a_location() {
    let max = "9223372036854775807";
    let min = "-9223372036854775808";
    assert_panics(
        "add",
        &format!("{max} + 1"),
        "integer overflow at t.aion:2:1",
    );
    assert_panics(
        "sub",
        &format!("{min} - 1"),
        "integer overflow at t.aion:2:1",
    );
    assert_panics(
        "mul",
        &format!("{max} * 2"),
        "integer overflow at t.aion:2:1",
    );
    assert_panics(
        "neg",
        &format!("-({min})"),
        "integer overflow at t.aion:2:1",
    );
    assert_panics(
        "div",
        &format!("{min} / -1"),
        "integer overflow at t.aion:2:1",
    );
    assert_panics(
        "rem",
        &format!("{min} % -1"),
        "integer overflow at t.aion:2:1",
    );
    assert_panics("div0", "println(1 / 0)", "division by zero at t.aion:2:9");
    assert_panics("rem0", "println(1 % 0)", "division by zero at t.aion:2:9");
}

#[test]
fn output_before_a_panic_is_kept() {
    let out = run_main("flush", "println(\"before\")\n1 / 0\nprintln(\"after\")");
    assert_eq!(stdout(&out), "before\n");
}

#[test]
fn check_accepts_and_rejects_without_writing_files() {
    let dir = workdir("check");
    fs::write(dir.join("good.aion"), "levelDefine: medium\nfn main() {}").unwrap();
    fs::write(
        dir.join("bad.aion"),
        "levelDefine: medium; fn main() {\n  prnt(1)\n}",
    )
    .unwrap();
    assert!(aion(&dir, &["check", "good.aion"]).status.success());

    let out = aion(&dir, &["check", "bad.aion"]);
    assert_eq!(out.status.code(), Some(1));
    let text = stderr(&out);
    assert!(
        text.contains("error: unknown function `prnt`\n --> bad.aion:2:3\n"),
        "{text}"
    );
    assert!(text.contains("2 |   prnt(1)\n  |   ^^^^"), "{text}");
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);
}

#[test]
fn a_failed_build_leaves_no_executable() {
    let dir = workdir("failed_build");
    fs::write(dir.join("a.aion"), "levelDefine: medium; fn main() { x }").unwrap();
    assert_eq!(aion(&dir, &["build", "a.aion"]).status.code(), Some(1));
    assert!(!dir.join("build").exists());
}

#[test]
fn a_missing_clang_is_explained() {
    let dir = workdir("no_clang");
    fs::write(dir.join("a.aion"), "levelDefine: medium\nfn main() {}").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_aion"))
        .current_dir(&dir)
        .env("AION_CLANG", "no-such-clang")
        .args(["build", "a.aion"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let text = stderr(&out);
    assert!(
        text.contains("no-such-clang") && text.contains("AION_CLANG"),
        "{text}"
    );
}

#[test]
fn emit_llvm_prints_the_ir() {
    let dir = workdir("emit");
    fs::write(dir.join("a.aion"), "levelDefine: medium\nfn main() {}").unwrap();
    let out = aion(&dir, &["build", "a.aion", "--emit-llvm"]);
    assert!(stdout(&out).contains("define i32 @main(i32 %count, ptr %args)"));
    assert!(!dir.join("build").exists());
}

#[test]
fn unreadable_input_is_an_error() {
    let dir = workdir("input");
    let out = aion(&dir, &["check", "missing.aion"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("cannot read `missing.aion`"));

    fs::write(dir.join("latin1.aion"), b"// \xe9").unwrap();
    let out = aion(&dir, &["check", "latin1.aion"]);
    assert!(stderr(&out).contains("`latin1.aion` is not valid UTF-8"));
}

#[test]
fn usage_errors_exit_with_code_2() {
    let dir = workdir("usage");
    for (args, message) in [
        (&["frobnicate"][..], "unknown command `frobnicate`"),
        (
            &["fmt"][..],
            "`aion fmt` is planned but not implemented yet",
        ),
        (&["build"][..], "missing source file"),
        (&["run"][..], "missing source file"),
        (&["run", "--fast"][..], "unknown option `--fast`"),
        (&["build", "a.aion", "-o"][..], "`-o` needs a path"),
        (
            &["build", "a.aion", "--fast"][..],
            "unknown option `--fast`",
        ),
        (
            &["check", "a.aion", "b.aion"][..],
            "unexpected argument `b.aion`",
        ),
        (&["--version", "now"][..], "unexpected argument `now`"),
        (&["help", "build"][..], "unexpected argument `build`"),
        (
            &["build", "a.aion", "-o", "b", "-o", "c"][..],
            "`-o` is there more than once",
        ),
        (
            &[
                "check",
                "a.aion",
                "--target",
                "x86_64-none",
                "--target",
                "aarch64-none",
            ][..],
            "`--target` is there more than once",
        ),
        (
            &["complete", "a.aion", "--at", "1:1", "--at", "1:2"][..],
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
        let out = aion(&dir, args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(stderr(&out).contains(message), "{args:?}: {}", stderr(&out));
    }
}

#[test]
fn help_and_version() {
    let dir = workdir("help");
    assert!(stdout(&aion(&dir, &["--help"])).contains("aion build <file>"));
    let version = format!("aion {}\n", env!("CARGO_PKG_VERSION"));
    assert_eq!(stdout(&aion(&dir, &["--version"])), version);
}

#[test]
fn welcome_and_about() {
    let dir = workdir("welcome");
    let system = format!("{} {}", std::env::consts::OS, std::env::consts::ARCH);
    for args in [&[][..], &["about"]] {
        let out = aion(&dir, args);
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
    assert_eq!(aion(&dir, &["about", "it"]).status.code(), Some(2));
}

#[test]
fn wide_integers_and_f32() {
    let body = r#"let big = u128(340282366920938463463374607431768211455)
    println("{big} {[big, 1]}"); println(big / 10); println(big % 1000000007)
    let low = i128(-170141183460469231731687303715884105728)
    println(low / 7); println(low % 7); println(low + 1)
    try { println(i128("-3") * 4); println(u128("-3")) } catch e { println(e) }
    println(float(big)); println(f32(low)); println(u128(3e38)); println(i128(-2.5))
    var many = [i128(5), low, -3]; many.sort(); println(many); println(many[u128(1)])
    for i in i128(9223372036854775807)..=9223372036854775808 { println(i * i) }"#;
    assert_eq!(
        output_of("wide", body),
        "340282366920938463463374607431768211455 [340282366920938463463374607431768211455, 1]\n\
         34028236692093846346337460743176821145\n279632276\n\
         -24305883351495604533098186245126300818\n-2\n\
         -170141183460469231731687303715884105727\n-12\ncannot convert \"-3\" to `u128`\n3.402823669209385e38\n\
         -1.7014118e38\n300000000000000012135895401846682943488\n-2\n\
         [-170141183460469231731687303715884105728, -3, 5]\n-3\n\
         85070591730234615847396907784232501249\n85070591730234615865843651857942052864\n"
    );

    let body = r#"let x: f32 = 0.1; let sum = x + 0.2
    println(sum); println(float(x)); println(f32(0.7)); println(int(f32(2.5))); println(-x)
    var some = [f32(3.5), -1, 0.1]; some.sort(); println(some); println(some.find(0.1))
    try { println(f32("3.4028235e38")) } catch e { println(e) }; println(x < 0.2); let huge = 1e300; println(f32(huge)); println(x / 3)"#;
    assert_eq!(
        output_of("f32", body),
        "0.3\n0.10000000149011612\n0.7\n2\n-0.1\n[-1.0, 0.1, 3.5]\n1\n3.4028235e38\ntrue\n\
         inf\n0.033333335\n"
    );
}

#[test]
fn high_level_division_keeps_f32() {
    let dir = workdir("f32_high");
    let text = "x = f32(1)\nx /= 3\nprintln(x)\nprintln(1 / x)\nprintln(x / 1.5)\n\
                half: f32 = 1 / 2\nprintln(half)\nprintln(x / 1.5 / float(1))\n";
    fs::write(dir.join("t.aion"), text).unwrap();
    let out = aion(&dir, &["run", "t.aion"]);
    let expected = "0.33333334\n3.0\n0.22222222\n0.5\n0.2222222238779068\n";
    assert_eq!(
        (stdout(&out).as_str(), stderr(&out).as_str()),
        (expected, "")
    );
}

#[test]
fn wide_integers_panic_when_they_do_not_fit() {
    let max = "170141183460469231731687303715884105727";
    for (name, body, message) in [
        (
            "add",
            format!("println(i128({max}) + one)"),
            "integer overflow",
        ),
        (
            "mul",
            format!("println(i128({max}) * (one + 1))"),
            "integer overflow",
        ),
        (
            "neg",
            "println(-(-i128(2) * 85070591730234615865843651857942052864 * one))".into(),
            "integer overflow",
        ),
        ("div", "println(one / (one - 1))".into(), "division by zero"),
        (
            "fit",
            "println(u128(-one))".into(),
            "value does not fit in `u128`",
        ),
        (
            "narrow",
            "println(int(one * 9223372036854775808))".into(),
            "value does not fit in `int`",
        ),
        (
            "index",
            "println([1][one * 18446744073709551616])".into(),
            "index out of range",
        ),
    ] {
        let out = run_main(
            &format!("wide_{name}"),
            &format!("let one = i128(1)\n{body}"),
        );
        let expected = format!("panic: {message} at t.aion:3:");
        assert!(
            stderr(&out).starts_with(&expected),
            "{body}: {}",
            stderr(&out)
        );
    }
}

#[test]
fn strings_can_be_built_at_run_time() {
    let body = r#"let name = "Ana"
    var s = "Olá, " + name + "!"
    println(s); println("{name} tem {20 + 1} anos, {1.5}m, {true}, {u8(7)}, {-3}")
    println("{"<{name}>"}{name == "A" + "na"}{name != "Ana"}{"" == ""}{"a" == "a\0"}")
    let before = s
    s += s; s += "{s == before}"
    println(s); println(before)
    println("\{{string(-0.5) + string(18446744073709551615 / u64(1))}}")"#;
    assert_eq!(
        output_of("strings", body),
        "Olá, Ana!\nAna tem 21 anos, 1.5m, true, 7, -3\n<Ana>truefalsetruefalse\n\
         Olá, Ana!Olá, Ana!false\nOlá, Ana!\n{-0.518446744073709551615}\n"
    );
}

/// Builds with a runtime that counts strings and runs the program. Returns its
/// output after checking that every string was freed.
fn output_without_leaks(test: &str, text: &str) -> String {
    let dir = workdir(test);
    fs::write(dir.join("t.aion"), medium(text)).unwrap();
    let ir = aion(&dir, &["build", "t.aion", "--emit-llvm"]);
    assert!(ir.status.success(), "{}", stderr(&ir));
    fs::write(dir.join("t.ll"), &ir.stdout).unwrap();

    let clang = std::env::var_os("AION_CLANG").unwrap_or_else(|| "clang".into());
    let exe = dir.join("counted");
    let mut command = Command::new(clang);
    if String::from_utf8_lossy(&ir.stdout).contains("thread_local") {
        command.arg("-DAION_RT_THREADS");
        if !cfg!(windows) {
            command.arg("-pthread");
        }
    }
    let built = command
        .args(["-Wno-override-module", "-DAION_RT_CHECK_LEAKS"])
        .args([dir.join("t.ll"), repo_root().join("runtime/aion_rt.c")])
        .arg("-o")
        .arg(&exe)
        .args(if cfg!(windows) { &[][..] } else { &["-lm"] })
        .output()
        .unwrap();
    assert!(built.status.success(), "{}", stderr(&built));

    let out = Command::new(&exe).output().unwrap();
    assert_eq!(stderr(&out), "objects still in use: 0\n");
    stdout(&out)
}

#[test]
fn every_string_is_freed_exactly_once() {
    let text = r#"fn main() {
        var s = ""
        for i in 0..1000 {
            let part = "{i}," + ""
            if i % 3 == 0 { continue }
            if i == 900 { break }
            s += part
        }
        s = s
        s += s
        "unused {s}"
        pick(true, "a{1}", s)
        println(pick(false, s, "b" + pick(true, "c{2}", s)))
        println(early("x{1}") + early(""))
        if s == "{s}" && s == s + "" { println(repeat("ab", 3)) }
        let last = s
        s = "literal"
        println(s)
    }
    fn string pick(first: bool, a: string, b: string) {
        if first { return a }
        let copy = b
        return copy
    }
    fn int early(s: string) {
        let t = s + "!"
        while true {
            let u = t + t
            if u == "!!" { return 1 }
            return 2
        }
        return 0
    }
    fn string repeat(s: string, times: int) {
        if times == 0 { return "" }
        return s + repeat(s, times - 1)
    }"#;
    assert_eq!(
        output_without_leaks("leaks", text),
        "bc2\n3\nababab\nliteral\n"
    );
}

#[test]
fn strings_in_structs_are_freed_exactly_once() {
    let text = r#"struct Inner { text: string, n: int }
    struct Outer { inner: Inner, label: string, plain: Plain }
    struct Plain { n: int }
    fn main() {
        var o = make(1)
        o.inner.text += "{o.inner.n}"
        o.inner.text += o.inner.text
        o.label = o.inner.text
        o.inner = make(2).inner
        o.inner = o.inner
        for i in 0..4 {
            let copy = o
            if i == 1 { continue }
            o = make(i)
            o.inner.text = copy.label + make(i).label
            if i == 2 { break }
        }
        make(3)
        make(4).inner
        make(5).inner.text
        println(o.inner.text)
        println(make(6).inner.text == make(6).inner.text)
        println(make(7).plain.n + early(o, make(8).inner))
        if false { let unused = make(9) }
    }
    fn Outer make(n: int) {
        let inner = Inner(text: "t{n}", n: n)
        return Outer(label: "l{n}", inner: inner, plain: Plain(n: n))
    }
    fn int early(o: Outer, i: Inner) {
        let copy = Outer(inner: i, label: o.label, plain: o.plain)
        if copy.inner.n == 8 { return copy.inner.n }
        let later = copy
        return 0
    }"#;
    assert_eq!(
        output_without_leaks("struct_leaks", text),
        "l0l2\ntrue\n15\n"
    );
}

#[test]
fn appending_in_a_loop_takes_linear_time() {
    let body = "var s = \"\"
    for i in 0..3000000 { s += \"x\" }
    println(s == s + \"\")";
    let start = std::time::Instant::now();
    assert_eq!(output_of("append", body), "true\n");
    // Copying the whole string each time would take minutes.
    assert!(start.elapsed().as_secs() < 20);
}

/// Runs a whole program that must end with this panic, after this output.
fn assert_program_panics(test: &str, text: &str, output: &str, message: &str) {
    let dir = workdir(test);
    fs::write(dir.join("t.aion"), medium(text)).unwrap();
    let out = aion(&dir, &["run", "t.aion"]);
    assert_eq!(stderr(&out), format!("panic: {message}\n"));
    assert_eq!(out.status.code(), Some(101));
    assert_eq!(stdout(&out), output);
}

#[test]
fn endless_recursion_panics_and_names_the_function() {
    assert_program_panics(
        "endless",
        "fn main() {\n    println(\"before\")\n    println(down(1))\n}\nfn int down(n: int) { return down(n) + 1 }",
        "before\n",
        "stack overflow in `down` at t.aion:5:8",
    );
    assert_program_panics(
        "endless_main",
        "fn main() { main() }",
        "",
        "stack overflow in `main` at t.aion:1:25",
    );
}

#[test]
fn endless_recursion_through_large_frames_and_strings_panics() {
    // Each call takes far more stack than the runtime keeps in reserve.
    let variables: Vec<_> = (0..30000).map(|i| format!("let v{i} = n\n")).collect();
    let variables = variables.concat();
    assert_program_panics(
        "large_frames",
        &format!("fn main() {{ large(1) }}\nfn large(n: int) {{\n{variables}large(n)\n}}"),
        "",
        "stack overflow in `large` at t.aion:2:4",
    );
    assert_program_panics(
        "endless_strings",
        "fn main() { println(grow(\"a\")) }\nfn string grow(s: string) { return grow(\"{s == s}{1.5}\") + s }",
        "",
        "stack overflow in `grow` at t.aion:2:11",
    );
}

#[test]
fn deep_recursion_that_ends_still_works() {
    let text = "fn main() { println(depth(5000)) }
    fn int depth(n: int) { if n == 0 { return 0 }; return depth(n - 1) + 1 }";
    assert_eq!(output_of_program("deep", text), "5000\n");
}

/// Writes these files to a new directory and runs an `aion` command there.
fn with_files(test: &str, files: &[(&str, &str)], args: &[&str]) -> Output {
    let dir = workdir(test);
    for (name, text) in files {
        let path = dir.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let text = if name.ends_with(".aion") {
            medium(text)
        } else {
            (*text).into()
        };
        fs::write(path, text).unwrap();
    }
    aion(&dir, args)
}

/// The errors of a program made of these files. Paths use `/` on every system.
fn errors_with_files(test: &str, files: &[(&str, &str)], input: &str) -> String {
    let out = with_files(test, files, &["check", input]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    stderr(&out).replace('\\', "/")
}

#[test]
fn a_program_can_span_several_files() {
    let files = [
        (
            "app/main.aion",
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
            "app/math.aion",
            "namespace app.math
            public fn int square(n: int) { helper(); return n * n }
            public fn float half(x: float) { return x / 2 }
            fn helper() { println(\"math\") }",
        ),
        (
            "app/text/format.aion",
            "import app.math
            public fn string label(name: string, value: float) {
                return \"{name}: {value}, {math.half(value)}\"
            }",
        ),
    ];
    let expected = "math\nmath\n25\nhalf: 2.5, 1.25\nmain\nmath\nmath\n16\n";
    let out = with_files("modules", &files, &["run", "app/main.aion"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), expected);

    // The root comes from the namespace, not from the current directory.
    let out = aion(
        &Path::new(env!("CARGO_TARGET_TMPDIR")).join("modules/app"),
        &["run", "main.aion"],
    );
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), expected);
}

#[test]
fn modules_may_import_each_other() {
    let files = [
        (
            "even.aion",
            "import odd
            fn main() { println(is_even(10)); println(odd.is_odd(10)) }
            public fn bool is_even(n: int) { return n == 0 || odd.is_odd(n - 1) }",
        ),
        (
            "odd.aion",
            "import even
            fn int main() { return 1 }
            public fn bool is_odd(n: int) { return n != 0 && even.is_even(n - 1) }",
        ),
    ];
    let out = with_files("cycle", &files, &["run", "even.aion"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "true\nfalse\n");
}

#[test]
fn panics_name_the_file_they_happen_in() {
    let files = [
        (
            "main.aion",
            "import lib.math\nfn main() { println(math.div(1, 0)) }",
        ),
        (
            "lib/math.aion",
            "\n\npublic fn int div(a: int, b: int) { return a / b }",
        ),
    ];
    let out = with_files("module_panic", &files, &["run", "main.aion"]);
    assert_eq!(
        stderr(&out).replace('\\', "/"),
        "panic: division by zero at lib/math.aion:3:44\n"
    );
}

#[test]
fn errors_from_every_file_are_reported() {
    let files = [
        (
            "main.aion",
            "import a\nimport b.c\nimport gone.away\nfn main() {}",
        ),
        ("a.aion", "fn f( {}"),
        ("b/c.aion", "namespace b.d\nlett"),
        ("t.aion", "import u\nfn main() { x }"),
        ("u.aion", "public fn f() { y }"),
    ];
    let errors = errors_with_files("module_errors", &files, "main.aion");
    for expected in [
        "error: cannot find module `gone.away`\n --> main.aion:3:8\n",
        "= help: expected it at `gone/away.aion`\n",
        "error: expected a parameter name, found `{`\n --> a.aion:1:28\n",
        "--> b/c.aion:2:1\n",
    ] {
        assert!(errors.contains(expected), "{expected}\n{errors}");
    }

    let errors = errors_with_files("module_type_errors", &files, "t.aion");
    let x = errors.find("unknown name `x`\n --> t.aion:2:13\n").unwrap();
    let y = errors.find("unknown name `y`\n --> u.aion:1:38\n").unwrap();
    assert!(x < y);
}

#[test]
fn a_namespace_must_match_the_path_when_it_matters() {
    let files = [
        ("main.aion", "import math\nfn main() {}"),
        ("math.aion", "namespace other.math"),
        (
            "wrong.aion",
            "namespace app.wrong\nimport math\nfn main() {}",
        ),
        ("alone.aion", "namespace app.alone\nfn main() {}"),
    ];
    let errors = errors_with_files("namespaces", &files, "main.aion");
    assert!(
        errors.starts_with(
            "error: this file is imported as `math`, but its namespace is `other.math`\n \
             --> math.aion:1:32\n"
        ),
        "{errors}"
    );
    let errors = errors_with_files("namespaces", &files, "wrong.aion");
    assert!(
        errors.starts_with(
            "error: namespace `app.wrong` does not match the path of this file\n \
             --> wrong.aion:1:32\n"
        ),
        "{errors}"
    );
    assert!(
        errors.contains("help: save it as `app/wrong.aion`"),
        "{errors}"
    );
    let out = with_files("namespaces", &files, &["check", "alone.aion"]);
    assert!(out.status.success(), "{}", stderr(&out));
}

#[test]
fn build_refuses_to_overwrite_an_imported_file() {
    let files = [
        ("main.aion", "import lib\nfn main() {}"),
        ("lib.aion", "public fn f() {}"),
    ];
    let out = with_files(
        "overwrite_import",
        &files,
        &["build", "main.aion", "-o", "lib.aion"],
    );
    assert_eq!(
        stderr(&out),
        "error: output `lib.aion` would overwrite a source file\n"
    );
}

#[test]
#[cfg(any(windows, target_os = "macos"))]
fn a_module_name_must_match_the_file_exactly() {
    let files = [
        ("main.aion", "import Math\nfn main() {}"),
        ("math.aion", "public fn f() {}"),
    ];
    let errors = errors_with_files("module_case", &files, "main.aion");
    assert!(
        errors.starts_with("error: module `Math` does not match the case of `math.aion`\n"),
        "{errors}"
    );
}

#[test]
fn structs_are_copied_by_value() {
    let text = "struct Point { x: int, y: int }
    struct Line {
        from: Point
        to: Point; name: string
    }
    fn main() {
        var a = Point(y: 2, x: 1)
        var b = a
        b.x = 10
        b.y += 5
        println(\"{a.x} {a.y} {b.x} {b.y}\")
        var line = Line(from: a, to: b, name: \"l\")
        let old = line
        line.to.x -= 3
        line.from = Point(x: 0, y: line.to.x)
        line.name += \"{line.from.y}\"
        show(line); show(old); show(flip(line))
        println(flip(line).to.y + (flip(old)).from.x)
        a = b
        println(a.x == b.x && a.y == b.y)
        for i in 0..3 { let p = Point(x: i, y: i * i); a.x += p.y }
        println(a.x)
    }
    fn Line flip(l: Line) { return Line(from: l.to, to: l.from, name: \"-\" + l.name) }
    fn show(l: Line) { println(\"{l.name}: {l.from.x},{l.from.y} {l.to.x},{l.to.y}\") }";
    assert_eq!(
        output_of_program("structs", text),
        "1 2 10 7\nl7: 0,7 7,7\nl: 1,2 10,7\n-l7: 7,7 0,7\n17\ntrue\n15\n"
    );
}

#[test]
fn struct_fields_hold_every_type_and_run_in_written_order() {
    let text = "struct All { a: i8, b: u64, c: float, d: bool, e: string }
    fn main() {
        let all = All(e: say(\"e\"), a: -128, d: say(\"d\") == \"d\", c: 1, b: 18446744073709551615)
        println(\"{all.a} {all.b} {all.c} {all.d} {all.e}\")
        var small = all
        small.a -= 1
    }
    fn string say(s: string) { println(s); return s }";
    assert_program_panics(
        "all_fields",
        text,
        "e\nd\n-128 18446744073709551615 1.0 true e\n",
        "integer overflow at t.aion:6:9",
    );
}

#[test]
fn structs_can_be_used_across_modules() {
    let files = [
        (
            "main.aion",
            "import geo
            import geo.{Size, unit}
            struct Pair { first: geo.Point, size: Size }
            fn main() {
                let p = Pair(first: geo.Point(x: 1, y: 2), size: unit())
                var size: geo.Size = p.size
                size = geo.doubled(size)
                println(\"{p.first.y} {geo.area(size)} {geo.area(p.size)} {geo.unit().label}\")
            }",
        ),
        (
            "geo.aion",
            "public struct Point { public x: int, public y: int }
            public struct Size {
                side: int
                public label: string
            }
            public fn Size unit() { return Size(side: 1, label: \"u\") }
            public fn Size doubled(s: Size) { return Size(side: s.side * 2, label: s.label) }
            public fn int area(s: Size) { return s.side * s.side }",
        ),
    ];
    let out = with_files("struct_modules", &files, &["run", "main.aion"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "2 4 1 u\n");
}

#[test]
fn match_runs_the_case_of_the_variant() {
    let text = "enum Shape {
        Circle(radius: float)
        Rect(width: float, height: float), Empty
    }
    enum Tree { Leaf(shape: Shape); Pair(left: Shape, right: Shape) }
    fn main() {
        let shapes = Tree.Pair(Shape.Rect(2, 3), Shape.Circle(1.5))
        show(shapes)
        show(Tree.Leaf(Shape.Empty))
        var s = Shape.Empty
        for i in 0..3 {
            match s {
                Empty => s = Shape.Circle(float(i) + 1)
                Circle(r) => {
                    s = Shape.Rect(r, r)
                    println(\"was {r}\")
                }
                Rect(_, h) => { println(h); break }
            }
        }
    }
    fn show(t: Tree) {
        match t {
            Leaf(s) => println(\"leaf {area(s)}\")
            Pair(a, b) => println(\"pair {area(a)} {area(b)}\")
        }
    }
    fn float area(s: Shape) {
        match s {
            Circle(r) => return r * r * 3
            Rect(w, h) => return w * h
            else => return 0
        }
    }";
    assert_eq!(
        output_of_program("enums", text),
        "pair 6.0 6.75\nleaf 0.0\nwas 1.0\n1.0\n"
    );
}

#[test]
fn match_compares_numbers_strings_and_bools() {
    let text = "fn main() {
        for n in -2..=4 { println(name(i8(n))) }
        println(code(\"get\") + code(\"p\" + \"ut\") + code(\"\") + code(\"x\"))
        match next(\"once\") == 1 { true => println(\"yes\"), false => println(\"no\") }
        match 7 { else => println(\"always\") }
    }
    fn string name(n: i8) {
        match n {
            -2 => return \"minus two\"
            0, 1 => return \"small\"
            2 => {}
            else => return \"other\"
        }
        return \"two\"
    }
    fn int code(s: string) {
        match s { \"get\", \"put\" => return 1; \"\" => return 10; else => return 100 }
    }
    fn int next(s: string) { println(s); return 1 }";
    assert_eq!(
        output_of_program("match_values", text),
        "minus two\nother\nsmall\nsmall\ntwo\nother\nother\n112\nonce\nyes\nalways\n"
    );
}

#[test]
fn enums_can_be_used_across_modules() {
    let files = [
        (
            "main.aion",
            "import state
            import state.{Light, next}
            struct Lamp { light: Light, last: state.Light }
            fn main() {
                var lamp = Lamp(light: Light.Off, last: state.Light.On(3))
                lamp.light = next(lamp.light)
                match lamp.light { On(n) => println(n), Off => println(\"off\") }
                match state.next(lamp.last) { On(n) => println(n), Off => println(\"off\") }
            }",
        ),
        (
            "state.aion",
            "public enum Light { Off, On(level: int) }
            public fn Light next(l: Light) {
                match l { Off => return Light.On(1), On(_) => return Light.Off }
            }",
        ),
    ];
    let out = with_files("enum_modules", &files, &["run", "main.aion"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "1\noff\n");
}

#[test]
fn strings_in_enums_are_freed_exactly_once() {
    let text = r#"struct Tag { text: string, n: int }
    enum Token { Word(text: string), Pair(a: string, tag: Tag), End }
    fn main() {
        var t = Token.Word("w{1}")
        for i in 0..5 {
            let copy = t
            match copy {
                Word(s) => t = Token.Pair(s + "{i}", Tag(text: s, n: i))
                Pair(a, tag) => {
                    if tag.n == 2 { continue }
                    t = Token.Word(a + tag.text)
                }
                End => {}
            }
            if i == 3 { break }
        }
        println(text(t))
        println(text(Token.End) + text(Token.Pair("p{2}", Tag(text: "q{3}", n: 0))))
        text(Token.Word("dropped{4}"))
        Token.Word("dropped{5}")
        match "a{1}" + "b" { "a1b" => println("same"); else => println("other") }
        t = Token.End
    }
    fn string text(t: Token) {
        match t {
            Word(s) => return s
            Pair(a, _) => return a + "!"
            End => return "end"
        }
    }"#;
    assert_eq!(
        output_without_leaks("enum_leaks", text),
        "w10w12!\nendp2!\nsame\n"
    );
}

#[test]
fn high_level_programs_run() {
    let text = r#"levelDefine: high
# Statements outside functions run from top to bottom.
struct Point:
    x: float
    y: float

enum Shape:
    Circle(center: Point, radius: float)
    Square(side: float)
    Empty

fn area(shape: Shape):
    match shape:
        Circle(_, r): return 3 * r * r
        Square(side):
            twice = side * side
            return twice
        Empty: return 0

total = 0.0
for i in 0..3:
    if i == 0: s = Shape.Circle(Point(x: 1, y: 2), 2)
    elif i == 1: s = Shape.Square(1.5)
    else:
        s = Shape.Empty
    total += area(s)
    println("{i}: {area(s)}")
println(total)

name = "a"
while not (name == "aaaa"):
    name += "a"
    if name == "aaa" and total > 1: continue
    println(name)

p = Point(x: 1, y: 1)
q = p
q.x = 5
println(p.x + q.x)
small: u8 = 200
println(small)
println(countdown(3))

fn countdown(n: int):
    text = ""
    loop:
        if n == 0 or n < 0: break
        text += "{n} "
        n -= 1
    return text + "go"
"#;
    assert_eq!(
        output_of_program("high", text),
        "0: 12.0\n1: 2.25\n2: 0.0\n14.25\naa\naaaa\n6.0\n200\n3 2 1 go\n"
    );
}

#[test]
fn files_of_different_levels_work_together() {
    let files = [
        (
            "main.aion",
            "import middle\nimport low.{Pair, sum}\nprintln(middle.twice(sum(Pair(a: 1, b: 2))))\n",
        ),
        (
            "middle.aion",
            "levelDefine: medium\nimport top\npublic fn int twice(n: int) { let r = top.add(n, n); return r }\n",
        ),
        (
            "top.aion",
            "levelDefine: high\npublic fn add(a: int, b: int): return a + b\n",
        ),
        (
            "low.aion",
            "levelDefine: low\npublic struct Pair { public a: i64, public b: i64 }
            public fn i64 sum(p: Pair) { let s: i64 = p.a + p.b; return s }\n",
        ),
    ];
    // Without a level, as `with_files` would add one.
    let dir = workdir("levels");
    for (name, text) in files {
        fs::write(dir.join(name), text).unwrap();
    }
    let out = aion(&dir, &["run", "main.aion"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "6\n");
}

#[test]
fn strings_in_high_level_programs_are_freed_exactly_once() {
    let text = r#"levelDefine: high
struct Tag:
    text: string
fn grow(text: string, tag: Tag):
    text += "!"
    text = text + tag.text
    tag.text = text + "?"
    tag = Tag(text: tag.text + "{1}")
    return tag.text
for i in 0..4:
    if i % 2 == 0: word = "even{i}"
    else:
        word = "odd{i}"
        if i == 3: break
    println(grow(word, Tag(text: "t{i}")))
println(grow("a", Tag(text: "b")))
word = "after"
println(word)
"#;
    assert_eq!(
        output_without_leaks("high_leaks", text),
        "even0!t0?1\nodd1!t1?1\neven2!t2?1\na!b?1\nafter\n"
    );
}

#[test]
fn errors_in_high_level_programs_point_at_the_code() {
    let dir = workdir("high_errors");
    fs::write(
        dir.join("a.aion"),
        "x = 1\nif x > 0:\n    y = 2\nprintln(y)\n",
    )
    .unwrap();
    let out = aion(&dir, &["check", "a.aion"]);
    assert_eq!(
        stderr(&out),
        "error: `y` may have no value here
 --> a.aion:4:9
  |
4 | println(y)
  |         ^
  = help: give it a value before, so that every path to this line sets it
"
    );
}

#[test]
fn a_function_can_call_itself_before_its_first_return() {
    let text = "\
levelDefine: high
println(f(1))
println(even(7))
println(first(3))

fn first(n: int):
    return second(n)

fn second(n: int):
    if n > 0:
        rest = first(n - 1)
        return rest + 1
    return 10

fn f(n: int):
    if n > 0:
        if f(n - 1) == 1:
            return 2
        return 3
    return 1

fn even(n: int):
    if n > 0:
        before = odd(n - 1)
        if before: return true
        return false
    return true

fn odd(n: int):
    if n > 0:
        before = even(n - 1)
        if before: return true
        return false
    return false
";
    let out = with_files("early", &[("a.aion", text)], &["run", "a.aion"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "2\nfalse\n13\n");
}

/// Runs `aion` with this text as its standard input.
fn aion_with_input(dir: &Path, args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_aion"))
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

#[test]
fn check_can_report_errors_as_json() {
    let dir = workdir("json");
    fs::write(
        dir.join("a.aion"),
        "x = \"é\\u{1F980}\" + 1\nprintln(\"\"\n",
    )
    .unwrap();
    let out = aion(&dir, &["check", "--json", "a.aion"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(stderr(&out), "");
    assert_eq!(
        stdout(&out),
        "{\"file\":\"a.aion\",\"line\":3,\"column\":1,\"endLine\":3,\"endColumn\":1,\
         \"message\":\"expected `,` or `)`, found end of file\",\"help\":null}\n"
    );
    fs::write(
        dir.join("a.aion"),
        "# é\ny = 1\nx = \"é\" + y\ny = \"a\\\"\\n\"\n",
    )
    .unwrap();
    let out = aion(&dir, &["check", "a.aion", "--json"]);
    let text = stdout(&out);
    assert_eq!(text.lines().count(), 2, "{text}");
    assert!(
        text.starts_with(
            "{\"file\":\"a.aion\",\"line\":3,\"column\":5,\"endLine\":3,\"endColumn\":12,"
        ),
        "{text}"
    );
    fs::write(dir.join("a.aion"), "println(1)\n").unwrap();
    let out = aion(&dir, &["check", "a.aion", "--json"]);
    assert!(out.status.success());
    assert_eq!(stdout(&out), "");
}

#[test]
fn check_can_read_the_text_from_standard_input() {
    let files = [
        (
            "main.aion",
            "levelDefine: high\nimport lib\nprintln(lib.old())\n",
        ),
        ("lib.aion", "levelDefine: high\npublic fn new(): return 1\n"),
    ];
    let out = with_files("stdin", &files, &["check", "main.aion"]);
    assert_eq!(out.status.code(), Some(1));
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("stdin");
    let args = ["check", "main.aion", "--stdin"];
    let out = aion_with_input(&dir, &args, "import lib\nprintln(lib.new())\n");
    assert_eq!(stderr(&out), "");
    assert!(out.status.success());
    let out = aion_with_input(&dir, &["check", "none.aion", "--stdin"], "\n  x = 1\n");
    assert!(
        stderr(&out).contains("unexpected indentation\n --> none.aion:2:3\n"),
        "{}",
        stderr(&out)
    );
}

#[test]
fn check_can_accept_a_file_without_main() {
    let files = [("lib.aion", "levelDefine: high\npublic fn f(): return 1\n")];
    let out = with_files("library", &files, &["check", "lib.aion"]);
    assert_eq!(out.status.code(), Some(1));
    let out = with_files("library", &files, &["check", "--module", "lib.aion"]);
    assert_eq!(stderr(&out), "");
    assert!(out.status.success());
    let files = [("lib.aion", "levelDefine: high\npublic fn f(): return x\n")];
    let out = with_files("library", &files, &["check", "--module", "lib.aion"]);
    assert!(stderr(&out).contains("unknown name `x`"));
}

#[test]
fn parameters_can_leave_out_their_types() {
    let main = "\
levelDefine: high
import lib
struct Point:
    x: int
println(add(1, 2))
println(add(1.5, 2.0))
println(add(\"a\", \"b\"))
println(add(add(1, 2), 3))
println(size(4, \"four\"))
println(size(\"four\", 4))
println(power(2.0, 10))
println(power(3, 4))
println(same(Point(x: 7)).x)
println(lib.twice(21))
println(lib.twice(\"ab\"))
println(even(10))
shout(\"hi\")
shout(true)
println(scaled(3, 0.5))

fn add(a, b): return a + b
fn size(a, b): return \"{a} is {b}\"
fn power(base, times: int):
    if times == 0: return base // base
    return base * power(base, times - 1)
fn same(p): return p
fn even(n):
    if n == 0: return true
    return odd(n - 1)
fn odd(n):
    if n == 0: return false
    return even(n - 1)
fn shout(what):
    what = same(what)
    println(\"{what}!\")
fn scaled(n: float, by) -> float: return n * by
";
    let files = [
        ("main.aion", main),
        (
            "lib.aion",
            "levelDefine: high\npublic fn twice(x): return x + x\n",
        ),
    ];
    let out = with_files("untyped", &files, &["run", "main.aion"]);
    assert_eq!(stderr(&out), "");
    let expected =
        "3\n3.5\nab\n6\n4 is four\nfour is 4\n1024.0\n81\n7\n42\nabab\ntrue\nhi!\ntrue!\n1.5\n";
    assert_eq!(stdout(&out), expected);
}

#[test]
fn high_level_division_is_that_of_python() {
    let text = "\
levelDefine: high
println(7 / 2)
println(6 / 2)
println(7 // 2)
println(-7 // 2)
println(7 // -2)
println(-7 % 3)
println(7 % -3)
println(-6 % 3)
println((-9223372036854775807 - 1) % -1)
println(5 % -1)
println(u8(200) / u8(100))
println(3 / 1.5)
println(7.5 // 2.0)
println(-7.5 // 2.0)
println(-7.5 % 2.0)
println(-5.0 // (1.0 / 0.0))
println(1.0 // 0.1)
println(1.0 / 0.0)
x = 7.0
x /= 2
println(x)
n = 9
n //= 2
println(n)
println(average(10, 8, 7))
println((1 +
    2) // 2)
half: float = 1 / 2
println(half)
fn average(a, b, c): return (a + b + c) / 3
";
    let out = with_files("pydiv", &[("a.aion", text)], &["run", "a.aion"]);
    assert_eq!(stderr(&out), "");
    let expected = "3.5\n3.0\n3\n-4\n-4\n2\n-2\n0\n0\n0\n2.0\n2.0\n3.0\n-4.0\n0.5\n-1.0\n9.0\ninf\n3.5\n4\n8.333333333333334\n1\n0.5\n";
    assert_eq!(stdout(&out), expected);
    let low =
        "levelDefine: low\nfn main() {\n    println(-7 / 2) // cut off\n    println(-7 % 3)\n}\n";
    let out = with_files("lowdiv", &[("a.aion", low)], &["run", "a.aion"]);
    assert_eq!(stdout(&out), "-3\n-1\n");
    for (line, reason) in [
        ("println(1 / n)", "division by zero"),
        ("println(1.5 / n)", "division by zero"),
        ("println(1 // n)", "division by zero"),
        ("println(1 % n)", "division by zero"),
        (
            "println((-9223372036854775807 - 1) // (n - 1))",
            "integer overflow",
        ),
    ] {
        let text = format!("levelDefine: high\nn = 0\n{line}\n");
        let out = with_files("divpanic", &[("a.aion", &text)], &["run", "a.aion"]);
        assert!(stderr(&out).contains(reason), "{line}: {}", stderr(&out));
    }
}

#[test]
fn lists_work_as_in_python_at_the_high_level() {
    let text = r#"levelDefine: high
struct Player:
    name: string
    scores: list[int]

items = [3, 1, 2]
items.append(4)
items[0] = 10
items[-1] += 5
println(items)
println(len(items))
println(items[1] + items[-2])

copy = items
copy.append(99)
println("{len(items)} {len(copy)}")

names = []
for item in items:
    if item == 1: continue
    names.append("n{item}")
println(names)
names[0] += "!"
println(names[0])

grid = [[1, 2], [3]]
row = grid[1]
grid[1].append(4)
grid[0][1] *= 7
println(grid)
println(row)

ana = Player(name: "Ana", scores: [])
team = [ana]
team[0].scores.append(8)
team[0].name += " B"
println("{ana.name} {len(ana.scores)} {team[0].name} {team[0].scores}")

println(total([1.5, 2, 3]))
println(total([1, 2, 3]))
println(doubled(items))
println(items)
println([])
println([[], [1]])

fn total(numbers):
    sum = numbers[0]
    for i in 1..len(numbers): sum += numbers[i]
    return sum

fn doubled(numbers):
    numbers.append(0)
    result = []
    for n in numbers: result.append(n * 2)
    return result
"#;
    let text = text.replace(
        "println([])\nprintln([[], [1]])\n",
        "println([\"a\\\"\\{\\n\", \"é\"])\nprintln([true, false])\n",
    );
    let out = with_files("lists", &[("a.aion", &text)], &["run", "a.aion"]);
    assert_eq!(stderr(&out), "");
    let expected = r#"[10, 1, 2, 9]
4
3
4 5
["n10", "n2", "n9"]
n10!
[[1, 14], [3, 4]]
[3]
Ana 0 Ana B [8]
6.5
6
[20, 2, 4, 18, 0]
[10, 1, 2, 9]
["a\"\{\n", "é"]
[true, false]
"#;
    assert_eq!(stdout(&out), expected);
}

#[test]
fn an_index_outside_a_list_panics() {
    for (line, panics) in [
        ("println(a[2])", true),
        ("println(a[-3])", true),
        ("a[2] = 1", true),
        ("a[-3] += 1", true),
        ("println([1][1])", true),
        ("println(a[-2])", false),
        ("println(a[u8(1)])", false),
    ] {
        let text = format!("levelDefine: high\na = [1, 2]\n{line}\n");
        let out = with_files("index", &[("a.aion", &text)], &["run", "a.aion"]);
        let error = "index out of range at a.aion:3:";
        assert_eq!(
            stderr(&out).contains(error),
            panics,
            "{line}: {}",
            stderr(&out)
        );
        assert_eq!(out.status.success(), !panics, "{line}");
    }
    // Counting from the end is only for the high level.
    let body = "let a: list[int] = [1, 2]\nlet i = -1\nprintln(a[i])";
    assert_panics("negative", body, "index out of range at t.aion:4:11");
}

#[test]
fn an_index_with_effects_runs_once() {
    let body = "var a = [1, 2]\na[next()] += 10\na[next()] = value()\nprintln(a)\n}\n\
                fn int next() { println(\"next\") return 0 }\n\
                fn int value() { println(\"value\") return 5";
    let body = body.replace(") return", "); return");
    assert_eq!(output_of("once", &body), "next\nvalue\nnext\n[5, 2]\n");
}

#[test]
fn lists_are_freed_exactly_once() {
    let text = r#"enum Tree { Leaf(text: string), Node(children: list[Tree]) }
    struct Bag { names: list[string], other: list[list[string]] }
    fn main() {
        var bag = Bag(names: ["a{1}"], other: [])
        for i in 0..20 {
            bag.names.append("x{i}")
            bag.other.append(bag.names)
            bag.other[i / 2].append("y")
            bag.other[0][0] += "z"
            let copy = bag
            if i == 3 { continue }
            bag.names = copy.other[i]
            bag.names[0] = bag.names[len(bag.names) - 1]
        }
        for name in bag.names { for other in bag.names { if name == other { break } } }
        for name in bag.names { if len(name_list(name)) == 2 { println("two") } }
        make(3)
        make(2)[1]
        println(make(4)[3][0])
        println(len(make(5)))
        println(first(["p", "q{1}"]))
        println("{make(2)}")
        var tree = Tree.Leaf("t{0}")
        for i in 0..200000 { tree = Tree.Node([tree]) }
        tree = Tree.Leaf("done{1}")
        println(len(bag.other))
    }
    fn string first(names: list[string]) {
        for name in names { return name }
        return ""
    }
    fn list[string] name_list(name: string) { return [name] }
    fn list[list[string]] make(n: int) {
        var all: list[list[string]] = []
        for i in 0..n { all.append(["m{i}"]) }
        return all
    }"#;
    assert_eq!(
        output_without_leaks("listleaks", text),
        "m3\n5\np\n[[\"m0\"], [\"m1\"]]\n20\n"
    );
}

#[test]
fn the_lists_example_works() {
    let out = aion(&repo_root(), &["run", "examples/lists.aion"]);
    assert_eq!(
        stdout(&out),
        "Ana: 8.25 from [9.0, 7.5]\nBia: 9.0 from [8.0, 10.0]\n"
    );
}

#[test]
fn errors_can_be_handled_at_the_high_level() {
    let text = r#"levelDefine: high
try:
    println(divide(6, 2))
    println(divide(1, 0))
    println("never")
except error:
    println("failed: {error}")

try: check([1, 2, -3])
except: println("bad list")

println(first_good(["x", "", "y"]))
again()
a = 0.0
try:
    a = divide(1, 1)
except error:
    a = 5.0
println(a)

fn divide(a, b):
    if b == 0: raise "cannot divide {a} by zero"
    return a / b

fn check(items):
    for item in items:
        if item < 0: raise "negative"

fn first_good(names):
    for name in names:
        try:
            need(name)
            continue
        except error:
            return "{error} after {name}"
    return ""

fn need(name):
    if name == "": raise "empty"

fn again():
    try:
        try: need("")
        except inner: raise "outer of {inner}"
    except error: println(error)
"#;
    let out = with_files("errors", &[("a.aion", text)], &["run", "a.aion"]);
    assert_eq!(stderr(&out), "");
    let expected =
        "3.0\nfailed: cannot divide 1 by zero\nbad list\nempty after \nouter of empty\n1.0\n";
    assert_eq!(stdout(&out), expected);
}

#[test]
fn an_unhandled_error_ends_the_program_and_names_its_place() {
    for (text, error) in [
        (
            "levelDefine: high\nprintln(1)\nf(3)\nfn f(n):\n    if n == 0: raise \"no {n}\"\n    f(n - 1)\n",
            "unhandled error: no 0 at a.aion:5:16\n",
        ),
        (
            "levelDefine: low\nfn main() throws {\n    println(1);\n    throw \"stop\";\n}\n",
            "unhandled error: stop at a.aion:4:5\n",
        ),
        // The last one raised is not always the last one written.
        (
            "levelDefine: high\nprintln(1)\ntry: raise \"a\"\nexcept e: f(e)\nfn f(e):\n    try: raise \"b\"\n    except: pass\n    raise e\n",
            "unhandled error: a at a.aion:8:5\n",
        ),
    ] {
        let out = with_files("unhandled", &[("a.aion", text)], &["run", "a.aion"]);
        assert_eq!(stderr(&out), error);
        assert_eq!(stdout(&out), "1\n");
        assert_eq!(out.status.code(), Some(101));
    }
}

#[test]
fn values_are_freed_when_an_error_leaves_an_expression() {
    let text = r#"struct Pair { a: string, b: list[string] }
    fn main() {
        var names = ["n{0}", "m{0}"]
        var pair = Pair(a: "a{1}", b: names)
        for i in 0..24 {
            let kept = "kept{i}"
            try {
                if i == 0 { println("x{i}" + fail("0")) }
                if i == 1 { println(both("x{i}", fail("1"))) }
                if i == 2 { pair = Pair(a: "y{i}", b: [fail("2")]) }
                if i == 3 { names = ["y{i}", "z{i}", fail("3")] }
                if i == 4 { println("y{i}" == fail("4")) }
                if i == 5 { names.append("y{i}" + fail("5")) }
                if i == 6 { names[number()] = "y{i}" }
                if i == 7 { names[number()] += "y{i}" }
                if i == 8 { pair.b.append(fail("8")) }
                if i == 9 { println(["y{i}"][number()]) }
                if i == 10 { for name in [["a{i}"], [fail("10")]] { println(name) } }
                if i == 11 { for name in ["a{i}"] { let t = name + "!"; throw t + fail("11") } }
                if i == 12 { println("{kept} {fail("12")} {i}") }
                if i == 13 { Pair(b: ["q{i}"], a: "w{i}" + fail("13")) }
                if i == 14 { println(true && "a{i}" == fail("14")) }
                if i == 15 { throw "own{i}" }
                if i == 16 { let deep = [["a{i}", "b{i}"], ["c{i}", both(kept, fail("16"))]] }
                if i == 17 { println(len([fail("17")])) }
                if i == 18 { pair.b[len(pair.b) - 1] = both(names[0], fail("18")) }
                if i == 19 { fail("19") }
                if i == 20 { println(pass_on("20")) }
                if i > 20 { continue }
                println("no error in {i}")
            } catch error {
                if i == 15 || i == 20 { println(error) }
                if i == 19 { println(names); println(pair.a) }
            }
        }
    }
    fn string fail(text: string) throws {
        let local = text + "!"
        if local != "" { throw local }
        return local
    }
    fn int number() throws { throw "n{1}" }
    fn string both(a: string, b: string) { return a + b }
    fn list[string] pass_on(text: string) throws {
        let before = [text]
        try { return [fail(text)] } catch error { throw "{error}{before}" }
    }"#;
    assert_eq!(
        output_without_leaks("errorleaks", text),
        "own15\n[\"n0\", \"m0\"]\na1\n20![\"20\"]\n"
    );
}

#[test]
fn an_append_evaluates_from_left_to_right() {
    let text = "levelDefine: high\na = [[1], [2]]\na[f(1)].append(f(3))\nprintln(a)\ntry: a[g(\"index\")].append(g(\"value\"))\nexcept error: println(error)\nfn f(n):\n    println(n)\n    return n\nfn g(text):\n    raise text\n    return 0\n";
    let out = with_files("appendorder", &[("a.aion", text)], &["run", "a.aion"]);
    assert_eq!(
        stdout(&out),
        "1\n3\n[[1], [2, 3]]\nindex\n",
        "{}",
        stderr(&out)
    );
}

#[test]
fn the_errors_example_works() {
    let out = aion(&repo_root(), &["run", "examples/errors.aion"]);
    let expected = "10 for 2: 5.0 each\n10 for 0: nobody to share with\n\
                    7 for 2: 3.5 each\n7 for 0: nobody to share with\n";
    assert_eq!(stdout(&out), expected);
}

#[test]
fn the_input_example_works() {
    let text = fs::read_to_string(repo_root().join("examples/input.aion")).unwrap();
    let out = run_with_input("inputexample", &text, b"Ana\n10\nten\n7.5\n\n");
    assert_eq!(
        stdout(&out),
        "Your name: Grades of Ana, one on each line. An empty line ends them.\n\
         cannot convert \"ten\" to `float`\nAverage: 8.75\n",
        "{}",
        stderr(&out)
    );
    let saved = fs::read_to_string(workdir_of("inputexample").join("grades.txt")).unwrap();
    assert_eq!(saved, "Ana: 8.75\n");
}

/// Runs a program that reads `input` from the keyboard.
fn run_with_input(test: &str, text: &str, input: &[u8]) -> Output {
    let dir = workdir(test);
    fs::write(dir.join("a.aion"), text).unwrap();
    fs::write(dir.join("input"), input).unwrap();
    Command::new(env!("CARGO_BIN_EXE_aion"))
        .current_dir(&dir)
        .args(["run", "a.aion"])
        .stdin(fs::File::open(dir.join("input")).unwrap())
        .output()
        .unwrap()
}

#[test]
fn lines_are_read_from_the_keyboard() {
    let text = "levelDefine: high\nimport std.io\nprint(\"Name: \")\nname = io.read_line()\n\
                println(\"<{name}>\")\ncount = 0\ntry:\n    loop:\n        println(io.read_line())\n        \
                count += 1\nexcept error:\n    println(\"{count} {error}\")\n";
    let input = "José\r\n\nlong ".to_string() + &"x".repeat(5000);
    let out = run_with_input("readline", text, input.as_bytes());
    let expected = format!(
        "Name: <José>\n\nlong {}\n2 there is no more input\n",
        "x".repeat(5000)
    );
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
    let out = run_with_input("readline", text, b"a\n\xff\xfe\n");
    assert_eq!(stdout(&out), "Name: <a>\n0 the input is not UTF-8 text\n");
}

#[test]
fn files_are_written_and_read() {
    let text = r#"levelDefine: low
import std.io.{read_file, read_lines, write_file, append_file}
import std.string
fn main() throws {
    write_file("ação.txt", "one\r\n\ntwo\0{1}");
    append_file("ação.txt", "\nthree\n");
    append_file("new.txt", "x");
    println(read_file("new.txt"));
    let lines: list[string] = read_lines("ação.txt");
    println(lines);
    println(read_file("ação.txt") == "one\r\n\ntwo\0{1}\nthree\n");
    write_file("ação.txt", "");
    println(read_lines("ação.txt"));
    println(read_file("ação.txt") == "");
    var more: list[string] = read_lines("new.txt");
    more.append("y");
    println(more);
}
"#;
    let out = with_files("files", &[("a.aion", text)], &["run", "a.aion"]);
    assert_eq!(
        stdout(&out),
        "x\n[\"one\", \"\", \"two\\01\", \"three\"]\ntrue\n[]\ntrue\n[\"x\", \"y\"]\n",
        "{}",
        stderr(&out)
    );
}

#[test]
fn problems_with_files_are_errors() {
    let text = "levelDefine: high\nimport std.io\nfor path in [\"none.txt\", \"bad.txt\", \"a\\0b\"]:\n    \
                try: println(io.read_file(path))\n    except error: println(error)\n\
                try: io.write_file(\"none/a.txt\", \"\")\nexcept error: println(error)\n\
                try: io.read_file(\".\")\nexcept: println(\"a directory\")\n\
                io.read_lines(\"none.txt\")\n";
    let dir = workdir("fileerrors");
    fs::write(dir.join("a.aion"), text).unwrap();
    fs::write(dir.join("bad.txt"), b"a\xc3(").unwrap();
    let out = aion(&dir, &["run", "a.aion"]);
    assert_eq!(
        stdout(&out),
        "cannot read \"none.txt\": No such file or directory\n\
         cannot read \"bad.txt\": it is not UTF-8 text\n\
         cannot read \"a\\0b\": a path cannot contain a zero byte\n\
         cannot write \"none/a.txt\": No such file or directory\na directory\n"
    );
    assert_eq!(
        stderr(&out),
        "unhandled error: cannot read \"none.txt\": No such file or directory at a.aion:10:1\n"
    );
    assert_eq!(out.status.code(), Some(101));
}

#[test]
fn folders_are_listed_and_files_deleted() {
    let text = r#"levelDefine: high
import std.io
for name in ["b.txt", "ção.txt", "a.txt", "ab"]:
    io.write_file("notes/" + name, "")
print(io.list_folder("notes"))
print(io.list_folder("notes/"))
io.delete_file("notes/ção.txt")
print(io.list_folder("notes/inner"))
print(len(io.list_folder(".")))
for path in ["none", "", "a\0b"]:
    try: print(io.list_folder(path))
    except error: println(error)
    try: io.delete_file(path)
    except error: println(error)
try: io.list_folder("a.aion")
except: println("not a folder")
try: io.delete_file("notes/inner")
except: println("a folder stays")
println(io.list_folder("notes"))
"#
    .replace("print(io", "println(io")
    .replace("print(len", "println(len");
    let dir = workdir("folders");
    fs::create_dir_all(dir.join("notes/inner")).unwrap();
    fs::write(dir.join("a.aion"), text).unwrap();
    let out = aion(&dir, &["run", "a.aion"]);
    let all = "[\"a.txt\", \"ab\", \"b.txt\", \"inner\", \"ção.txt\"]";
    let missing = "No such file or directory";
    assert_eq!(
        stdout(&out),
        format!(
            "{all}\n{all}\n[]\n2\n\
             cannot list \"none\": {missing}\ncannot delete \"none\": {missing}\n\
             cannot list \"\": {missing}\ncannot delete \"\": {missing}\n\
             cannot list \"a\\0b\": a path cannot contain a zero byte\n\
             cannot delete \"a\\0b\": a path cannot contain a zero byte\n\
             not a folder\na folder stays\n[\"a.txt\", \"ab\", \"b.txt\", \"inner\"]\n"
        ),
        "{}",
        stderr(&out)
    );
}

#[test]
fn text_is_converted_to_numbers() {
    let text = r#"levelDefine: high
for text in ["42", " -7\n", "+3", "", "-", "4 2", "1.5", "9223372036854775807", "-9223372036854775808", "9223372036854775808", "99999999999999999999", "x\0", "7\0"]:
    try: println(int(text))
    except error: println(error)
for text in ["0", "255", "256", "-1", "-0"]:
    try: println(u8(text))
    except error: println(error)
try: println(u64("18446744073709551615"))
except: pass
try: println(i8("-129"))
except error: println(error)
for text in ["1.5", " 2 ", "-1e3", ".5", "5.", "1e999", "inf", "-inf", "nan", "0x10", "e5", "", "1,5", "infinity", "1e", "1.2.3"]:
    try: println(float(text))
    except error: println(error)
"#;
    let out = with_files("parse", &[("a.aion", text)], &["run", "a.aion"]);
    let bad = |text: &str, ty: &str| format!("cannot convert \"{text}\" to `{ty}`");
    let mut expected: Vec<String> = ["42", "-7", "3"].map(String::from).to_vec();
    expected.extend(["", "-", "4 2", "1.5"].map(|text| bad(text, "int")));
    expected.extend(["9223372036854775807", "-9223372036854775808"].map(String::from));
    expected.extend(
        [
            "9223372036854775808",
            "99999999999999999999",
            "x\\0",
            "7\\0",
        ]
        .map(|text| bad(text, "int")),
    );
    expected.extend(["0", "255"].map(String::from));
    expected.extend(["256", "-1"].map(|text| bad(text, "u8")));
    expected.extend(["0", "18446744073709551615"].map(String::from));
    expected.push(bad("-129", "i8"));
    expected.extend(
        [
            "1.5", "2.0", "-1000.0", "0.5", "5.0", "inf", "inf", "-inf", "nan",
        ]
        .map(String::from),
    );
    expected.extend(
        ["0x10", "e5", "", "1,5", "infinity", "1e", "1.2.3"].map(|text| bad(text, "float")),
    );
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), expected.join("\n") + "\n");
    let out = with_files(
        "parseplace",
        &[("a.aion", "levelDefine: high\nprintln(1 + int(\"a\"))\n")],
        &["run", "a.aion"],
    );
    assert_eq!(
        stderr(&out),
        "unhandled error: cannot convert \"a\" to `int` at a.aion:2:13\n"
    );
}

#[test]
fn the_library_frees_what_it_uses() {
    let dir = workdir("ioleaks");
    let path = dir.join("f.txt").to_str().unwrap().replace('\\', "/");
    let text = r#"import std.io
    fn main() throws {
        let path = "PATH"
        for i in 0..5 {
            io.write_file(path, "a{i}\nb{i}")
            io.append_file(path, "c{i}")
            print(io.read_file(path) + "\n")
            println(io.read_lines(path))
            try { println("x{i}" + io.read_file("none{i}")) } catch { }
            try { io.write_file("none/{i}", "a{i}") } catch error { print("") }
            try { println(["y{i}", string(int("z{i}"))]) } catch { }
            try { println(float("{i}.5") + float("q{i}")) } catch { }
            try { println(int("{i}") + int("-{i}")) } catch { }
            try { io.read_line() } catch { }
            try { println(len(io.list_folder("none{i}"))) } catch { }
            try { io.delete_file("none{i}") } catch { }
            if len(io.list_folder("FOLDER")) == 0 { println("empty") }
        }
        io.delete_file(path)
    }"#
    .replace("FOLDER", &dir.to_str().unwrap().replace('\\', "/"))
    .replace("PATH", &path);
    let rounds = [0, 1, 2, 3, 4];
    let expected = rounds
        .map(|i| format!("a{i}\nb{i}c{i}\n[\"a{i}\", \"b{i}c{i}\"]\n0\n"))
        .concat();
    assert_eq!(output_without_leaks("ioleaks_run", &text), expected);
}

#[test]
fn the_name_std_belongs_to_the_library() {
    let error = |files: &[(&str, &str)]| {
        let out = with_files("stdname", files, &["check", files[0].0]);
        assert_eq!(out.status.code(), Some(1));
        stderr(&out).lines().next().unwrap().to_string()
    };
    assert_eq!(
        error(&[("a.aion", "import std.nothing\n")]),
        "error: the standard library has no module `std.nothing`"
    );
    assert_eq!(
        error(&[("a.aion", "import std\n"), ("std.aion", "")]),
        "error: the standard library has no module `std`"
    );
    assert_eq!(
        error(&[(
            "std/io.aion",
            "levelDefine: high\nnamespace std.io\nprintln(1)\n"
        )]),
        "error: the namespace `std` belongs to the standard library"
    );
    assert_eq!(
        error(&[(
            "a.aion",
            "levelDefine: high\nimport std.io\nio.read_file(1)\n"
        )]),
        "error: expected `string`, found `int`"
    );
    assert_eq!(
        error(&[(
            "a.aion",
            "levelDefine: high\npublic fn f(a: string) -> string throws;\n"
        )]),
        "error: high-level functions do not declare that they can fail"
    );
    assert_eq!(
        error(&[(
            "a.aion",
            "levelDefine: medium\npublic fn string f(a: string) throws;\n"
        )]),
        "error: `f` is declared here, but nothing defines it"
    );
    // What the library reads can fail.
    assert_eq!(
        error(&[(
            "a.aion",
            "levelDefine: medium\nimport std.io\nfn main() { println(io.read_line()) }\n"
        )]),
        "error: `read_line` can fail, but nothing handles its error"
    );
    assert_eq!(
        error(&[(
            "a.aion",
            "levelDefine: medium\nfn main() { println(int(\"1\")) }\n"
        )]),
        "error: a string may not hold a number, and nothing handles that error"
    );
}

#[test]
fn print_leaves_the_line_open_and_println_ends_it() {
    let text = "levelDefine: high\nprint(\"a\")\nprint(1)\nprint(u8(2))\nprint(1.5)\nprint(true)\n\
                print([1, 2])\nprintln()\nprintln(\"b\")\nprintln([1])\nprint(\"c\\n\")\nprint(\"end\")\n";
    let out = with_files("println", &[("a.aion", text)], &["run", "a.aion"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "a121.5true[1, 2]\nb\n[1]\nc\nend");
}

#[test]
fn the_string_library_works() {
    let text = r#"levelDefine: high
import std.string
import std.string.{find, slice}
println(string.length("ação 😀"))
println("{find("ação ação", "ão")} {find("abc", "d")} {find("abc", "")} {find("aab", "ab")}")
println("{string.contains("abc", "bc")} {string.starts_with("abc", "ab")} {string.ends_with("abc", "ab")}")
println("{string.starts_with("a", "abc")} {string.ends_with("a", "abc")} {string.ends_with("a", "")}")
println([slice("ação", 1, 3), slice("ação", 3, 99), slice("ação", -5, 1), slice("ação", 3, 1), slice("ação", 9, 12), slice("", 0, 1)])
println([string.split("a,b,,c", ","), string.split("", ","), string.split("a, b", ", "), string.split("né😀", ""), string.split("", "")])
println([string.join(["a", "b", "é"], "--"), string.join(["x"], ","), string.join(string.split("", ""), ",")])
println([string.replace("banana", "an", "AN"), string.replace("aaa", "a", ""), string.replace("abc", "", "x"), string.replace("aaa", "aa", "b")])
println([string.trim("  a b \n\t"), string.trim(" \r\n"), string.trim("")])
println("{string.upper("coração, straße ÿ ñ 😀 ελλάς жук ż")} {string.lower("ÉÇÃ ŻÓŁĆ ΆΣ ЖЁ İ")}")
"#;
    let out = with_files("stringlib", &[("a.aion", text)], &["run", "a.aion"]);
    let expected = "6\n2 -1 0 1\ntrue true false\nfalse false true\n\
        [\"çã\", \"o\", \"a\", \"\", \"\", \"\"]\n\
        [[\"a\", \"b\", \"\", \"c\"], [\"\"], [\"a\", \"b\"], [\"n\", \"é\", \"😀\"], []]\n\
        [\"a--b--é\", \"x\", \"\"]\n[\"bANANa\", \"\", \"abc\", \"ba\"]\n[\"a b\", \"\", \"\"]\n\
        CORAÇÃO, STRAßE Ÿ Ñ 😀 ΕΛΛΆΣ ЖУК Ż éçã żółć άσ жё İ\n";
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), expected);
}

#[test]
fn printing_builds_no_string_and_waits_for_every_part() {
    let text = "levelDefine: low\nfn main() {\n    println(\"a{1} {2 as u8} {true} {1.5}!\")\n    \
                try { println(\"never {1} {f()}\") } catch error { println(\"b {error}\") }\n}\n\
                fn i32 f() throws { throw \"failed\" }\n";
    let out = with_files("printparts", &[("a.aion", text)], &["run", "a.aion"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "a1 2 true 1.5!\nb failed\n");
    let dir = workdir_of("printparts");
    let ir = stdout(&aion(&dir, &["build", "a.aion", "--emit-llvm"]));
    let calls: Vec<_> = ir.lines().filter(|line| line.contains("call")).collect();
    assert!(
        !calls
            .iter()
            // The text of an error is not a new one.
            .filter(|line| !line.contains("string_from_error"))
            .any(|line| line.contains("string_append") || line.contains("string_from")),
        "{calls:?}"
    );
}

#[test]
fn a_file_without_the_string_library_is_told_so() {
    let text =
        "levelDefine: low\nfn main() {\n    let a: string = \"a\";\n    println(a + \"b\");\n}\n";
    assert_eq!(
        errors_with_files("nostrings", &[("a.aion", text)], "a.aion"),
        "error: strings need `import std.string` at this level\n --> a.aion:3:12\n  |\n\
         3 |     let a: string = \"a\";\n  |            ^^^^^^\n  \
         = help: without it, text can only be printed, thrown or passed on\n"
    );
}

#[test]
fn every_alphabet_has_its_letters_in_both_cases() {
    let text = "levelDefine: high\nimport std.string\n\
                println(string.upper(\"șț ϐѡ ếạ ქ µ ԱՖ ա 𐐨 ı\"))\nprintln(string.lower(\"ȘȚ ѠΘ ẾẠ ԱՖ 𐐀 İ\"))\n";
    let out = with_files("letters", &[("a.aion", text)], &["run", "a.aion"]);
    assert_eq!(stdout(&out), "ȘȚ ΒѠ ẾẠ Ქ Μ ԱՖ Ա 𐐀 ı\nșț ѡθ ếạ աֆ 𐐨 İ\n");
}

#[test]
fn lists_are_changed_in_place() {
    let text = r#"levelDefine: high
items = [3, 1, 2]
items.insert(0, 9)
items.insert(-1, 8)
items.insert(99, 7)
items.insert(-99, 6)
println(items)
println("{items.pop()} {items.pop(0)} {items.pop(-1)} {items}")
items.remove(1)
println(items)
items.sort()
println(items)
items.reverse()
println(items)
copy = items
items.clear()
println("{items} {copy} {len(items)}")
names = ["pera", "uva", "Ana", "", "uva", "né"]
names.sort()
println(names)
names.remove("uva")
copied = names
last = names.pop()
names.insert(1, last + "!")
println("{names} {copied} {last}")
grid = [[3, 1], [2]]
grid[0].sort()
grid[1].insert(0, grid[0].pop())
println(grid)
println(len(grid[grid.pop()[0] - 3]))
println(grid)
floats = [2.5, -1.0, 0.5]
floats.sort()
println(floats)
queue = []
queue.insert(0, "a")
println(queue)
"#;
    let out = with_files("listchanges", &[("a.aion", text)], &["run", "a.aion"]);
    assert_eq!(stderr(&out), "");
    let expected = "[6, 9, 3, 1, 8, 2, 7]\n7 6 2 [9, 3, 1, 8]\n[9, 3, 8]\n[3, 8, 9]\n[9, 8, 3]\n\
        [] [9, 8, 3] 0\n[\"\", \"Ana\", \"né\", \"pera\", \"uva\", \"uva\"]\n\
        [\"\", \"uva!\", \"Ana\", \"né\", \"pera\"] [\"\", \"Ana\", \"né\", \"pera\", \"uva\"] uva\n\
        [[1], [3, 2]]\n1\n[[1]]\n[-1.0, 0.5, 2.5]\n[\"a\"]\n";
    assert_eq!(stdout(&out), expected);
}

#[test]
fn lists_are_searched_compared_and_cut() {
    let text = r#"levelDefine: high
items = [10, 20, 30, 40, 50]
println([items[1:3], items[:2], items[3:], items[:], items[-2:], items[:-4], items[3:1], items[9:], items[-9:2]])
println(items[1..3])
println("{items.contains(30)} {items.contains(31)} {items.find(50)} {items.find(5)}")
println("{["a", "b"].contains("b")} {[[1], [2, 3]].find([2, 3])} {[1.5].contains(1.5)} {[true].find(false)}")
println("{items[:2] == [10, 20]} {items == [10]} {items != items} {[["a"], []] == [["a"], []]}")
words = ["x", "y", "z"][1:]
words.append("w")
println(words)
none: list[int] = []
println("{none[:]} {none == []} {none.contains(1)}")
"#;
    let out = with_files("listparts", &[("a.aion", text)], &["run", "a.aion"]);
    assert_eq!(stderr(&out), "");
    let expected = "[[20, 30], [10, 20], [40, 50], [10, 20, 30, 40, 50], [40, 50], [10], [], [], [10, 20]]\n\
        [20, 30]\ntrue false 4 -1\ntrue 1 true -1\ntrue false false true\n[\"y\", \"z\", \"w\"]\n[] true false\n";
    assert_eq!(stdout(&out), expected);
}

#[test]
fn list_operations_check_their_positions() {
    let empty = "    var a: list[int] = []\n    a.pop()";
    assert_panics(
        "popempty",
        empty,
        "cannot take an element from an empty list at t.aion:3:5",
    );
    for (test, line, message) in [
        ("popout", "a.pop(3)", "index out of range at t.aion:3:11"),
        (
            "popnegative",
            "a.pop(-1)",
            "index out of range at t.aion:3:11",
        ),
        (
            "insertout",
            "a.insert(4, 1)",
            "index out of range at t.aion:3:14",
        ),
        (
            "removeabsent",
            "a.remove(7)",
            "the list does not have this value at t.aion:3:5",
        ),
        (
            "sliceout",
            "println(a[1..4])",
            "index out of range at t.aion:3:18",
        ),
        (
            "slicenegative",
            "println(a[-1..])",
            "index out of range at t.aion:3:15",
        ),
        (
            "slicebackwards",
            "println(a[2..1])",
            "index out of range at t.aion:3:15",
        ),
    ] {
        let body = format!("    var a = [1, 2, 3]\n    {line}");
        assert_panics(test, &body, message);
    }
    let body = "    var a: list[u8] = [3, 1]\n    a.insert(a.pop(u64(0)), 2)\n    println(a)";
    assert_panics("insertorder", body, "index out of range at t.aion:3:14");
    let body = "    var a = [1, 2, 3]\n    a.insert(3, 4)\n    println(\"{a[1..]} {a[..2]} {a[4..4]} {a.pop(1)}\")";
    assert_eq!(output_of("goodpositions", body), "[2, 3, 4] [1, 2] [] 2\n");
}

#[test]
fn low_files_convert_like_rust() {
    let text = "levelDefine: low\nfn main() throws {\n    let a: i32 = 200;\n    println(a as u8);\n    \
                println(-7.9 as i64);\n    println(a as f64 / 3.0);\n    println(\" 42 \".parse::<i32>() + 1);\n    \
                println(\"2.5\".parse::<f64>());\n    \
                for text in [\"x\", \"300\"] { try { println(text.parse::<u8>()); } catch error { println(error); } }\n    \
                try { println(\"y\".parse::<i64>()); } catch error { println(error); }\n    \
                try { println(\"z\".parse::<f64>()); } catch error { println(error); }\n    \
                println((a + 100) as u8);\n}\n";
    let text = text.replacen('\n', "\nimport std.string\n", 1);
    let out = with_files("lowconvert", &[("a.aion", &text)], &["run", "a.aion"]);
    let expected = "200\n-7\n66.66666666666667\n43\n2.5\ncannot convert \"x\" to `u8`\n\
                    cannot convert \"300\" to `u8`\ncannot convert \"y\" to `i64`\ncannot convert \"z\" to `f64`\n";
    assert_eq!(stdout(&out), expected);
    assert_eq!(
        stderr(&out),
        "panic: value does not fit in `u8` at a.aion:13:13\n"
    );
}

#[test]
fn hints_for_low_files_work_in_low_files() {
    for (text, help) in [
        (
            "fn main() { let x: i64 = 1; let y: i32 = x; }",
            "convert it with `x as i32`",
        ),
        (
            "fn main() { let x: list[i32] = [1]; println(x[1.0]); }",
            "convert it with `x as i32`",
        ),
        (
            "fn main() { let x: list = [1]; }",
            "write it in brackets, as in `list[i32]`",
        ),
        (
            "fn main() { println([]); }",
            "write it, as in `items: list[i32] = []`",
        ),
        (
            "fn main() { println(1 as i64 + 1.5 as f64); }",
            "convert one side, as in `x as i64`",
        ),
        (
            "fn main() { }\nfn f(x) { }",
            "parameters need a type, as in `x: i32`; only high-level files can leave it out",
        ),
    ] {
        let text = format!("levelDefine: low\n{text}\n");
        let found = errors_with_files("lowhints", &[("a.aion", &text)], "a.aion");
        assert!(found.contains(&format!("= help: {help}\n")), "{found}");
    }
}

#[test]
fn structs_and_enums_are_compared_by_their_values() {
    let text = r#"struct Point { x: int, y: float }
    struct Tree { name: string, at: Point, below: list[Tree] }
    enum Shape { Empty, Round(name: string, size: float), Many(all: list[Shape]), Placed(at: Point) }
    fn Tree tree(name: string, x: int) {
        let leaf = Tree(name: name + "leaf", at: Point(x: x, y: 0.5), below: [])
        return Tree(name: name, at: Point(x: 1, y: 2.0), below: [leaf, leaf])
    }
    fn Shape round(name: string) { return Shape.Round(name + "!", 1.5) }
    fn main() {
        let p = Point(x: 1, y: 2.0)
        println("{p == Point(x: 1, y: 2.0)} {p != Point(x: 1, y: 2.5)} {p == Point(x: 2, y: 2.0)}")
        let nan = 0.0 / 0.0
        println("{Point(x: 1, y: nan) == Point(x: 1, y: nan)} {Point(x: 1, y: 0.0) == Point(x: 1, y: -0.0)}")
        println("{tree("a", 1) == tree("a", 1)} {tree("a", 1) == tree("a", 2)} {tree("a", 1) != tree("b", 1)}")
        println("{round("a") == round("a")} {round("a") == round("b")} {round("a") == Shape.Empty}")
        println("{Shape.Empty == Shape.Empty} {Shape.Many([round("a")]) == Shape.Many([round("a")])}")
        println("{Shape.Many([]) == Shape.Many([Shape.Empty])} {Shape.Placed(p) == Shape.Placed(p)}")
        var shapes = [Shape.Empty, round("a"), round("b"), round("a")]
        println("{shapes == shapes} {shapes.contains(round("b"))} {shapes.contains(round("c"))}")
        shapes.remove(round("a"))
        println("{shapes == [Shape.Empty, round("b"), round("a")]} {[p] == [Point(x: 1, y: 3.0)]}")
    }"#;
    assert_eq!(
        output_without_leaks("structequality", text),
        "true true false\nfalse true\ntrue false true\ntrue false false\ntrue true\n\
         false true\ntrue true false\ntrue false\n"
    );
}

#[test]
fn comparing_with_an_error_halfway_frees_the_other_side() {
    let text = r#"struct Named { name: string }
    fn Named fail() throws { throw "no{1}" }
    fn main() {
        try { println(Named(name: "a{1}") == fail()) } catch error { println(error) }
    }"#;
    assert_eq!(output_without_leaks("structequalityerror", text), "no1\n");
}

#[test]
fn comparing_values_too_deep_for_the_stack_panics() {
    let text = "struct Node { next: list[Node] }
    fn Node chain() {
        var node = Node(next: [])
        for i in 0..3000000 { node = Node(next: [node]) }
        return node
    }
    fn main() { let a = chain(); let b = chain(); println(a == b) }";
    let dir = workdir("deepequality");
    fs::write(dir.join("t.aion"), medium(text)).unwrap();
    let out = aion(&dir, &["run", "t.aion"]);
    assert_eq!(
        stderr(&out),
        "panic: stack overflow while comparing two values\n"
    );
    assert_eq!(out.status.code(), Some(101));
}

#[test]
fn finally_runs_however_its_block_ends() {
    let text = r#"levelDefine: high

fn leave(how):
    for i in 0..3:
        try:
            try:
                println("{how} {i}")
                if how == "return": return "returned {i}"
                if how == "break": break
                if how == "continue": continue
                if how == "raise": raise "raised {i}"
                if how == "handled": raise "inside"
                println("end")
            except error:
                if how != "handled": raise error
                println("handled {error}")
            finally:
                println("inner")
        finally:
            println("outer")
        println("after")
    return "done"

for how in ["return", "break", "continue", "handled", "nothing"]:
    println(leave(how))
try: leave("raise")
except error: println(error)

fn replaced():
    try: raise "first"
    finally: raise "second"
try: replaced()
except error: println(error)

fn nested():
    try: return "a{1}"
    finally:
        try: raise "b{2}"
        except error: println("in finally: {error}")
        finally: println("last")
println(nested())
"#;
    let out = with_files("finally", &[("a.aion", text)], &["run", "a.aion"]);
    assert_eq!(stderr(&out), "");
    let round = |how: &str, i: i32, rest: &str| format!("{how} {i}\n{rest}inner\nouter\n");
    let mut expected = round("return", 0, "") + "returned 0\n" + &round("break", 0, "") + "done\n";
    for (how, rest, after) in [
        ("continue", "", ""),
        ("handled", "handled inside\n", "after\n"),
        ("nothing", "end\n", "after\n"),
    ] {
        for i in 0..3 {
            expected += &(round(how, i, rest) + after);
        }
        expected += "done\n";
    }
    expected += &(round("raise", 0, "") + "raised 0\nsecond\n");
    expected += "in finally: b2\nlast\na1\n";
    assert_eq!(stdout(&out), expected);
}

#[test]
fn values_are_freed_when_a_finally_runs() {
    let text = r#"struct Pair { a: string, b: list[string] }
    fn main() {
        for i in 0..8 {
            try { println(f(i).a) } catch error { println("error {error}") }
        }
    }
    fn Pair f(i: int) throws {
        var n = 0
        loop {
            n += 1
            let kept = "kept{i}"
            try {
                if i == 0 { return Pair(a: "r{i}", b: [kept]) }
                if i == 1 { throw "t{i}" }
                if i == 2 { break }
                if i == 3 && n < 3 { continue }
                if i == 4 { return Pair(a: "lost{i}", b: [kept]) }
                if i == 5 { throw "lost{i}" }
                if i == 6 { try { return Pair(a: "x{i}", b: []) } finally { print("{kept} ") } }
                if i == 7 { println(fail("a{i}") + "b{i}") }
                if n == 3 { return Pair(a: "n{n}", b: []) }
            } finally {
                let text = "f{i}"
                print("{text} ")
                if i == 4 || i == 5 { throw "instead{i}" }
            }
        }
        return Pair(a: "broke{i}", b: [])
    }
    fn string fail(text: string) throws { throw text }"#;
    assert_eq!(
        output_without_leaks("finallyleaks", text),
        "f0 r0\nf1 error t1\nf2 broke2\nf3 f3 f3 n3\nf4 error instead4\n\
         f5 error instead5\nkept6 f6 x6\nf7 error a7\n"
    );
}

#[test]
fn an_error_keeps_its_place_through_a_finally() {
    let text = "levelDefine: high\ntry: raise \"a\"\nfinally:\n    try: raise \"b\"\n    except: println(\"c\")\n";
    let out = with_files("finallyplace", &[("a.aion", text)], &["run", "a.aion"]);
    assert_eq!(stdout(&out), "c\n");
    assert_eq!(stderr(&out), "unhandled error: a at a.aion:2:6\n");
}

#[test]
fn a_program_reads_its_arguments() {
    let high = "levelDefine: high\nimport std.env\nprintln(env.args())\n";
    let low = "levelDefine: low\nimport std.env\nimport std.string\nfn main() {\n    for arg in env.args() { println(arg); }\n}\n";
    let args = [
        "run",
        "a.aion",
        "one",
        "--two",
        "tr\u{ea}s \u{65e5}",
        "",
        "-",
    ];
    let out = with_files("arguments", &[("a.aion", high)], &args);
    assert_eq!(
        stdout(&out),
        "[\"one\", \"--two\", \"tr\u{ea}s \u{65e5}\", \"\", \"-\"]\n",
        "{}",
        stderr(&out)
    );
    let out = with_files("arguments", &[("a.aion", low)], &args);
    let lines = "one\n--two\ntr\u{ea}s \u{65e5}\n\n-\n";
    assert_eq!(stdout(&out), lines, "{}", stderr(&out));
    let out = with_files("arguments", &[("a.aion", high)], &["run", "a.aion"]);
    assert_eq!(stdout(&out), "[]\n");
}

#[test]
fn lists_are_joined_with_a_plus() {
    let text = r#"struct Bag { names: list[string] }
    fn main() {
        var a = ["a{1}"]
        let b = a + ["b{2}", "c{3}"]
        println("{a} {b} {[] + a} {a + []} {a + a}")
        for i in 0..3 { a += b }
        a += a
        println("{len(a)} {b}")
        var bags = [Bag(names: a), Bag(names: [])]
        bags[1].names += ["d{4}"] + ["e"]
        bags[1].names += bags[1].names
        println("{bags[1].names} {(bags + bags).contains(bags[1])}")
        let numbers: list[u8] = [1, 2] + [3]
        println(numbers + [255] + numbers)
        try { println(b + fail()) } catch error { println(error) }
        try { a += fail() } catch error { println(len(a)) }
    }
    fn list[string] fail() throws { throw "no{1}" }"#;
    assert_eq!(
        output_without_leaks("listjoin", text),
        "[\"a1\"] [\"a1\", \"b2\", \"c3\"] [\"a1\"] [\"a1\"] [\"a1\", \"a1\"]\n\
         20 [\"a1\", \"b2\", \"c3\"]\n[\"d4\", \"e\", \"d4\", \"e\"] true\n\
         [1, 2, 3, 255, 1, 2, 3]\nno1\n20\n"
    );
}

#[test]
fn maps_work_as_in_python() {
    let text = r#"levelDefine: high
ages = {"ana": 30, "bia": 25, "ana": 31}
println(ages)
saved = ages
ages["caio"] = 7
ages["bia"] += 1
ages.remove("ana")
println("{ages} {saved} {len(ages)}")
println(ages.contains("ana"))
println(ages.get("ana", -1) + ages.get("caio", -1))
for name in ages:
    ages["x" + name] = 0
println(ages.keys())
println(ages.values())
println({1: 2, 3: 4} == {3: 4, 1: 2})
println({1: 2} != {1: 3})
found = {}
for word in ["um", "oi", "um"]: found[word] = found.get(word, 0) + 1
println(found)
println([{true: [1]}, {}])
found.clear()
println(found)
"#;
    let out = with_files("maps", &[("a.aion", text)], &["run", "a.aion"]);
    assert_eq!(
        stdout(&out),
        "{\"ana\": 31, \"bia\": 25}\n\
         {\"bia\": 26, \"caio\": 7} {\"ana\": 31, \"bia\": 25} 2\nfalse\n6\n\
         [\"bia\", \"caio\", \"xbia\", \"xcaio\"]\n[26, 7, 0, 0]\ntrue\ntrue\n\
         {\"um\": 2, \"oi\": 1}\n[{true: [1]}, {}]\n{}\n",
        "{}",
        stderr(&out)
    );
}

#[test]
fn a_missing_key_panics() {
    for line in [
        "println(m[\"b\"])",
        "m.remove(\"b\")",
        "m[\"b\"] += 1",
        "println({\"a\": 1}[\"b\"])",
    ] {
        let text = format!("levelDefine: high\nm = {{\"a\": 1}}\n{line}\n");
        let out = with_files("nokey", &[("a.aion", &text)], &["run", "a.aion"]);
        let at = line.find("\"b\"").unwrap() + 1;
        assert_eq!(
            stderr(&out),
            format!("panic: the map does not have this key at a.aion:3:{at}\n")
        );
        assert_eq!(out.status.code(), Some(101));
    }
}

#[test]
fn maps_are_freed_exactly_once() {
    let text = r#"struct Person { name: string, friends: map[string, list[Person]] }
    enum Tree { Leaf, Node(inner: map[string, Tree]) }
    fn string fail(text: string) throws { throw "no {text}" }
    fn map[string, string] make(i: int) { return {"a{i}": "b{i}", "c": "d{i}"} }
    fn main() {
        for i in 0..3 {
            var all: map[string, map[string, string]] = {"x{i}": make(i)}
            all["y{i}"] = make(i)
            all["x{i}"]["new{i}"] = "value{i}"
            all["x{i}"]["new{i}"] += "!"
            println(make(i)["c"] + all["x{i}"]["new{i}"])
            try { all[fail("1")]["a{i}"] = "z{i}" } catch error { println(error) }
            try { all["x{i}"][fail("2")] = "z{i}" } catch error { println(error) }
            try { all["x{i}"]["k{i}"] = fail("3") } catch error { println(error) }
            try { println(make(i)[fail("4")]) } catch error { println(error) }
            try { println(make(i).get("q{i}", fail("5"))) } catch error { println(error) }
            try { let m = {"k{i}": "v{i}", "l{i}": fail("6")} } catch error { println(error) }
            try { all.remove(fail("7")) } catch error { println(error) }
            try { println(all["x{i}"][fail("8")]) } catch error { println(error) }
            println(make(i).get("c", "e{i}") + make(i).get("no", "e{i}"))
            let copy = all
            all.remove("x{i}")
            println("{len(copy)} {len(all)} {copy == all} {make(i) == make(i)}")
            var ana = Person(name: "Ana{i}", friends: {})
            ana.friends["school{i}"] = [ana, ana]
            ana.friends["school{i}"].append(ana)
            println(len(ana.friends["school{i}"]))
        }
    }"#;
    let mut expected = String::new();
    for i in 0..3 {
        expected += &format!(
            "d{i}value{i}!\nno 1\nno 2\nno 3\nno 4\nno 5\nno 6\nno 7\nno 8\n\
             d{i}e{i}\n2 1 false true\n3\n"
        );
    }
    assert_eq!(output_without_leaks("mapleaks", text), expected);
}

#[test]
fn calls_can_leave_out_parameters_with_a_default() {
    let files = [
        (
            "a.aion",
            "levelDefine: high\nimport lib\nfn both(a, b = \"x\", c: f32 = -1.5): println(\"{a} {b} {c}\")\n\
             both(1)\nboth(\"y\", 2)\nboth(true, false, 0.5)\nprintln(lib.add())\nprintln(lib.add(5))\n",
        ),
        (
            "lib.aion",
            "levelDefine: low\npublic fn i64 add(a: i64 = 2, b: i64 = -3) { return a * b; }\n",
        ),
    ];
    let out = with_files("defaults", &files, &["run", "a.aion"]);
    let expected = "1 x -1.5\ny 2 -1.5\ntrue false 0.5\n-6\n-15\n";
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
}

#[test]
fn input_asks_and_reads_the_answer() {
    let text = "levelDefine: high\nimport std.io\nname = io.input(\"Name: \")\n\
                println(\"<{name}> <{io.input()}>\")\n\
                try: io.input(\"More? \")\nexcept error: println(error)\n";
    let out = run_with_input("askinput", text, "José\n\n".as_bytes());
    let expected = "Name: <José> <>\nMore? there is no more input\n";
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
}

#[test]
fn errors_have_types() {
    let text = r#"levelDefine: high
enum FileError:
    NotFound(path: string)
    Broken
struct Bad:
    line: int
    words: list[string]
fn load(n):
    if n == 0: raise FileError.NotFound("a{n}")
    if n == 1: raise FileError.Broken
    if n == 2: raise Bad(line: 3, words: ["x{n}", "y"])
    if n == 3: raise "just {n}"
    return "ok{n}"
fn mid(n):
    held = ["h{n}"]
    try: return held + [load(n)]
    except Bad as error:
        held = error.words
        raise error
    except FileError: raise Bad(line: 1, words: held)
    finally: held.append("z{n}")
for n in 0..5:
    try: println(mid(n))
    except Bad as error: println("{error} {error.words}")
    except error:
        println(error)
        try: raise error
        except again: println(again)
    try:
        try: load(n)
        except FileError as e: println(e)
    except error: println("out {error}")
"#;
    let expected = "Bad(line: 1, words: [\"h0\"]) [\"h0\"]\nNotFound(path: \"a0\")\n\
                    Bad(line: 1, words: [\"h1\"]) [\"h1\"]\nBroken\n\
                    Bad(line: 3, words: [\"x2\", \"y\"]) [\"x2\", \"y\"]\n\
                    out Bad(line: 3, words: [\"x2\", \"y\"])\n\
                    just 3\njust 3\nout just 3\n[\"h4\", \"ok4\"]\n";
    assert_eq!(output_without_leaks("errortypes", text), expected);
}

#[test]
fn an_error_passes_a_try_that_is_not_for_it() {
    let text = "levelDefine: medium\nimport std.string\nstruct A { x: int }\n\
                enum B { None, Some(text: string) }\nfn main() throws {\n    \
                try {\n        throw B.Some(\"a\\\"b\")\n    } catch A {\n        \
                println(\"A\")\n    } finally {\n        \
                try { throw \"other\" } catch { }\n    }\n}\n";
    let out = with_files("passeson", &[("a.aion", text)], &["run", "a.aion"]);
    let expected = "unhandled error: Some(text: \"a\\\"b\") at a.aion:7:9\n";
    assert_eq!(stderr(&out), expected);
    assert_eq!(out.status.code(), Some(101));
}

#[test]
fn structs_and_enums_can_be_printed() {
    let text = "levelDefine: high\nstruct P:\n    x: int\n    names: list[string]\n    inner: list[P]\n\
                enum E:\n    A\n    B(p: P, f: f32)\n\
                p = P(x: -1, names: [\"a\"], inner: [P(x: 2, names: [], inner: [])])\n\
                println(p)\nprint(E.A)\nprintln(\" {E.B(p.inner[0], 0.5)}\")\nprintln({1: E.A})\n\
                println(string(p.inner[0]) + \"!\")\n";
    let small = "P(x: 2, names: [], inner: [])";
    let expected = format!(
        "P(x: -1, names: [\"a\"], inner: [{small}])\nA B(p: {small}, f: 0.5)\n{{1: A}}\n{small}!\n"
    );
    assert_eq!(output_without_leaks("printstruct", text), expected);
}

#[test]
fn pointers_lead_to_variables() {
    let text = r#"levelDefine: low
struct Node { value: i32, next: *Node }
struct Pair { a: u8, b: Node }
fn void swap(a: *i32, b: *i32) {
    unsafe {
        let old: i32 = *a
        *a = *b
        *b = old
    }
}
fn i32 sum(first: *Node) {
    var total: i32 = 0
    var at: *Node = first
    while at != null {
        unsafe {
            total += at.value
            at = at.next
        }
    }
    return total
}
fn i32 early(n: i32) {
    defer println("left")
    defer { println("closing") }
    if n > 1 { return n }
    println("whole")
    return 0
}
fn main() {
    var x: i32 = 1
    var y: i32 = 2
    swap(&x, &y)
    println(x)
    println(y)
    var c: Node = Node(value: 3, next: null)
    var b: Node = Node(value: 2, next: &c)
    var a: Node = Node(value: 1, next: &b)
    println(sum(&a))
    var p: Pair = Pair(a: 1, b: a)
    let v: *i32 = &p.b.value
    unsafe {
        *v = 40
        *v += 2
        a.next.next.value = 30
        (*a.next).value *= 5
        v[0] += 1
    }
    println(p.b.value)
    println(sum(&a))
    println(early(1))
    println(early(2))
    let n: *u8 = null
    println(n)
    println(n as u64)
    println(v as u64 % 4)
    println(v == &p.b.value)
    for i in 0..3 {
        defer println(i)
        if i == 1 { continue }
        println(i * 10)
    }
}
"#;
    assert_eq!(
        output_without_leaks("pointers", text),
        "2\n1\n6\n43\n41\nwhole\nclosing\nleft\n0\nclosing\nleft\n2\nnull\n0\n0\ntrue\n0\n0\n1\n20\n2\n"
    );
}

#[test]
fn defer_runs_however_a_block_ends() {
    let text = r#"levelDefine: low
import std.string
struct P { value: i32, next: *P }
fn string text(n: i32) throws {
    let s: string = "a{n}"
    defer println("end of {s}")
    let t: string = "b{n}"
    defer { println("after {t}") }
    if n == 1 { return s + t }
    if n == 2 { throw "bad {s}" }
    return t
}
fn main() {
    for n in 0..4 {
        defer { let q: string = "loop {n}"; println(q) }
        try { println(text(n)) } catch error { println(error) }
        if n == 2 { break }
    }
    var a: P = P(value: 1, next: null)
    a.next = &a
    let l: list[P] = [a, P(value: 5, next: &a)]
    unsafe {
        l[1].next.value = 9
        l[1].next.next.next.value += 1
        println(l[1].next.value)
        println(l[0].next.next.value)
    }
    var m: map[string, P] = {"k": a}
    unsafe { m["k"].next.value = 7 }
    println(a.value)
    println("{&a == a.next} {a.next != null} {null == a.next}")
    let ps: list[*P] = [&a, null]
    println(ps[1])
    println(len(ps))
    println(ps.contains(null))
    println(ps.find(&a))
    var x: i32 = 5
    var px: *i32 = &x
    var ppx: **i32 = &px
    unsafe { **ppx = 6; println(**ppx * 2); println(-*px); let u: *u8 = px as *u8; println(*u); println((px as u64 as *i32)[0]) }
    unsafe { let e: *i32 = px + 3; println((e - 3) == px); px += 2; px -= 2; println(px[0]) }
    println(m.contains("none"))
}
"#;
    assert_eq!(
        output_without_leaks("defer", text),
        "after b0\nend of a0\nb0\nloop 0\nafter b1\nend of a1\na1b1\nloop 1\nafter b2\n\
         end of a2\nbad a2\nloop 2\n10\n10\n7\ntrue true false\nnull\n2\ntrue\n0\n12\n-6\n\
         6\n6\ntrue\n6\nfalse\n"
    );
}

#[test]
fn using_a_null_pointer_panics() {
    let start = "levelDefine: low\nstruct P { value: i32, next: *P }\nfn main() {\n\
                 var a: P = P(value: 1, next: null)\nlet p: *i32 = null\nunsafe {\n";
    for (name, body, column) in [
        ("null_read", "println(*p)", 9),
        ("null_write", "*p = 1", 1),
        ("null_field", "println(a.next.value)", 9),
        ("null_part", "a.next.value = 2", 1),
        ("null_index", "println(p[3])", 11),
    ] {
        assert_program_panics(
            name,
            &format!("{start}{body}\n}}\n}}"),
            "",
            &format!("the pointer is `null` at t.aion:7:{column}"),
        );
    }
}

#[test]
fn only_an_installed_aion_is_updated() {
    let dir = workdir("update");
    for args in [&["update"][..], &["update", "--check"]] {
        let out = aion(&dir, args);
        assert_eq!(out.status.code(), Some(1));
        let error = stderr(&out);
        assert!(
            error.contains("was not put there by the installer"),
            "{error}"
        );
    }
    let out = aion(&dir, &["update", "now"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).starts_with("error: unexpected argument `now`\n"));
}

#[test]
fn memory_is_taken_and_given_back() {
    let text = r#"levelDefine: low
import std.memory
import std.memory.{alloc, size_of}
struct Node { value: i32, big: i128, next: *Node }
struct Stack { values: *i32, count: i64, room: i64 }
unsafe fn void push(s: *Stack, value: i32) {
    if s.count == s.room {
        s.room = s.room * 2 + 1
        s.values = memory.resize(s.values, s.room)
    }
    s.values[s.count] = value
    s.count += 1
}
fn main() {
    let p: *i32 = memory.alloc::<i32>(4)
    defer unsafe { memory.free(p) }
    unsafe {
        println(p[3])
        p[0] = 7
        p[1] = 8
        memory.copy(p, p + 1, 3)
        println(p[0]); println(p[1]); println(p[2]); println(p[3])
    }
    println(size_of::<Node>())
    println(memory.size_of::<bool>())
    println(size_of::<*Node>())
    var s: Stack = Stack(values: null, count: 0, room: 0)
    unsafe {
        for i in 0..1000 { push(&s, i as i32) }
        var sum: i32 = 0
        for i in 0..s.count { sum += s.values[i] }
        println(sum)
        memory.free(s.values)
    }
    var first: *Node = null
    for i in 0..5 {
        let n: *Node = alloc::<Node>(1)
        unsafe { n.value = i as i32; n.next = first }
        first = n
    }
    while first != null {
        unsafe {
            println(first.value)
            let next: *Node = first.next
            memory.free(first)
            first = next
        }
    }
    println(memory.try_alloc::<Node>(9000000000000000000) == null)
    let z: *u8 = alloc::<u8>(0)
    unsafe { memory.free(z) }
}
"#;
    assert_eq!(
        output_without_leaks("memory", text),
        "0\n7\n7\n8\n0\n48\n1\n8\n499500\n4\n3\n2\n1\n0\ntrue\n"
    );
    let start =
        "levelDefine: low\nimport std.memory\nfn main() {\nlet none: *u8 = null\nunsafe {\n";
    for (name, body, message) in [
        (
            "memory_out",
            "memory.alloc::<u8>(9000000000000000000)",
            "out of memory",
        ),
        (
            "memory_less",
            "memory.alloc::<u8>(-1)",
            "the number of values is negative",
        ),
        (
            "memory_null",
            "memory.copy(none, none, 1)",
            "the pointer is `null`",
        ),
        (
            "memory_wraps",
            "memory.copy(&many, &many, 4611686018427387904)",
            "there are too many values to copy",
        ),
    ] {
        let start = start.replace("let none", "var many: i32 = 0; let none");
        assert_program_panics(
            name,
            &format!("{start}{body}\n}}\n}}"),
            "",
            &format!("{message} at t.aion:6:1"),
        );
    }
}

#[test]
fn calls_that_change_variables_keep_the_order() {
    let text = r#"levelDefine: low
struct S { p: *i32, n: i32 }
fn i32 swap(q: **i32, y: *i32) {
    unsafe { *q = y }
    return 0
}
fn i32 set(x: *i32, value: i32) {
    unsafe { *x = value }
    return value
}
fn main() {
    var x: i32 = 1
    var y: i32 = 2
    var p: *i32 = &x
    unsafe { println(p[swap(&p, &y)]) }
    println(p == &y)
    var s: S = S(p: &x, n: 5)
    unsafe { println(s.p[swap(&s.p, &y)]) }
    println(s.p == &y)
    println(s.n + set(&s.n, 10) + s.n)
    let l: list[i32] = [x, set(&x, 7), x]
    println(l[0]); println(l[1]); println(l[2])
    x += set(&x, 100)
    println(x)
}
"#;
    assert_eq!(
        output_without_leaks("pointer_order", text),
        "1\ntrue\n1\ntrue\n25\n1\n7\n7\n107\n"
    );
}

#[test]
fn memory_functions_check_their_types() {
    let start = "levelDefine: low\nimport std.memory\nimport std.string\n\
                 unsafe fn void f() { }\nfn main() {\nlet a: *i32 = null\n";
    for (body, message) in [
        ("f()", "calling `f` needs `unsafe`"),
        ("memory.free(a)", "calling `free` needs `unsafe`"),
        ("memory.alloc(3)", "nothing tells the type for `alloc`"),
        (
            "let b: *i32 = memory.alloc::<u8>(3)",
            "expected `*i32`, found `*u8`",
        ),
        (
            "memory.alloc::<string>(3)",
            "a pointer cannot lead to `string`",
        ),
        ("memory.alloc::<u8>(true)", "expected `i64`, found `bool`"),
        (
            "unsafe { memory.free(3) }",
            "expected a pointer, found `i32`",
        ),
        (
            "unsafe { memory.copy(a, a as *u8, 1) }",
            "expected `*i32`, found `*u8`",
        ),
        (
            "unsafe { memory.copy(a, a) }",
            "`copy` takes 3 arguments, but 2 were given",
        ),
        ("unsafe { f::<u8>() }", "`f` does not take a type"),
    ] {
        let dir = workdir("memory_types");
        fs::write(dir.join("t.aion"), format!("{start}{body}\n}}")).unwrap();
        let out = aion(&dir, &["check", "t.aion"]);
        assert_eq!(
            stderr(&out).lines().next(),
            Some(&*format!("error: {message}")),
            "{body}"
        );
    }
}

/// The panic of a low-level `main` with these statements from line 3 on.
fn assert_low_panics(test: &str, body: &str, message: &str) {
    let text = format!("levelDefine: low\nfn main() {{\n{body}\n}}\n");
    assert_program_panics(test, &text, "", message);
}

#[test]
fn arrays_and_views_hold_plain_values() {
    let text = r#"levelDefine: low

import std.string
import std.memory

struct Packet {
    id: i32,
    data: [u8; 4],
    name: string,
}

struct Plain {
    grid: [[i32; 3]; 2],
    next: *Plain,
    rest: []u8,
}

fn [i32; 3] triple(x: i32) {
    return [x, x * 2, x * 3];
}

fn Packet packet(id: i32) throws {
    if id < 0 {
        throw "negative";
    }
    return Packet(id: id, data: [1, 2, 3, id as u8], name: "p" + string(id));
}

fn i64 sum(values: []u8) {
    var total: i64 = 0;
    for value in values {
        total += value as i64;
    }
    return total;
}

fn void fill(values: []u8, with: u8) {
    for i in 0..len(values) {
        values[i] = with;
    }
}

fn main() {
    var numbers: [i32; 4] = [1, 2, 3, 4];
    let copy: [i32; 4] = numbers;
    numbers[1] = 20;
    numbers[2] += 5;
    println(numbers);
    println(copy);
    println(numbers == copy);
    println(copy == [1, 2, 3, 4]);
    println(len(numbers));
    println(triple(5));
    println(triple(5)[2]);
    var big: [u8; 4096] = [7; 4096];
    println(big[4095]);
    unsafe {
        println(sum(big[..]));
        println(sum(big[0..2]));
        fill(big[10..20], 1);
        println(sum(big[..]));
    }
    var list: list[Packet] = [];
    try {
        list.append(packet(1));
        list.append(packet(2));
        list[0].data[3] = 9;
        println(list);
        var p: Packet = packet(3);
        let q: Packet = p;
        p.data[0] = 100;
        println("{p} {q} {p == q}");
        list.append(packet(-1));
    } catch problem {
        println(problem);
    }
    var plain: Plain = Plain(grid: [[0; 3]; 2], next: null, rest: b"hi\n");
    plain.grid[1][2] = 42;
    println(plain);
    for row in plain.grid {
        println(row);
    }
    unsafe {
        let p: *Plain = &plain;
        p.grid[0][0] = 5;
        println((*p).grid[0]);
        let cells: *[[i32; 3]; 2] = &plain.grid;
        println((*cells)[1]);
        let block: *i32 = memory.alloc::<i32>(10);
        defer memory.free(block);
        let view: []i32 = block[2..5];
        view[0] = 3;
        view[2] = 4;
        println(view);
        println(block[4]);
        println(view[1..]);
        println(len(view[..0]));
        }
    let text: []u8 = b"caf\u{e9} {x}";
    println(text);
    println(text == b"caf\u{e9} {x}");
    println(text[len(text) - 1] as i32);
    var many: map[string, [u8; 2]] = {"a": [1, 2]};
    many["b"] = [3; 2];
    println(many);
    println(many.get("c", [0, 9]));
    var flags: [bool; 3] = [true; 3];
    flags[1] = false;
    println(flags);
}
"#;
    let output = r#"[1, 20, 8, 4]
[1, 2, 3, 4]
false
true
4
[5, 10, 15]
15
7
28672
14
28612
[Packet(id: 1, data: [1, 2, 3, 9], name: "p1"), Packet(id: 2, data: [1, 2, 3, 2], name: "p2")]
Packet(id: 3, data: [100, 2, 3, 3], name: "p3") Packet(id: 3, data: [1, 2, 3, 3], name: "p3") false
negative
Plain(grid: [[0, 0, 0], [0, 0, 42]], next: null, rest: [104, 105, 10])
[0, 0, 0]
[0, 0, 42]
[5, 0, 0]
[0, 0, 42]
[3, 0, 4]
4
[0, 4]
0
[99, 97, 102, 195, 169, 32, 123, 120, 125]
true
125
{"a": [1, 2], "b": [3, 3]}
[0, 9]
[true, false, true]
"#;
    assert_eq!(output_without_leaks("arrays", text), output);
}

#[test]
fn views_keep_the_order_of_changes() {
    let text = r#"levelDefine: low
fn i32 change(v: *[]u8, a: *[u8; 2]) {
    unsafe {
        *v = b"xy"
        (*a)[0] = 9
    }
    return 0
}
fn main() {
    var v: []u8 = b"ab"
    var a: [u8; 2] = [1, 2]
    println(v[change(&v, &a)])
    println(v)
    println(a)
    var n: i32 = 0
    while n < 2 {
        let again: []u8 = b"xy"
        println(again)
        again[0] = 1
        n += 1
    }
}
"#;
    assert_eq!(
        output_without_leaks("views_order", text),
        "97\n[120, 121]\n[9, 2]\n[120, 121]\n[1, 121]\n"
    );
}

#[test]
fn arrays_and_views_check_their_indexes() {
    let array = "var a: [i32; 2] = [1; 2]";
    for (name, body, column) in [
        ("array_out", "a[2] = 1", 3),
        ("array_part", "unsafe { println(a[1..3]) }", 23),
        ("array_back", "unsafe { println(a[2..1]) }", 18),
        ("view_out", "unsafe { let v: []i32 = a[..]; v[-1] = 0 }", 34),
        (
            "pointer_part",
            "unsafe { let p: *i32 = &a[0]; println(p[2..1]) }",
            39,
        ),
    ] {
        let message = format!("index out of range at t.aion:4:{column}");
        assert_low_panics(name, &format!("{array}\n{body}"), &message);
    }
    assert_low_panics(
        "bytes_out",
        "println(b\"\"[0])",
        "index out of range at t.aion:3:13",
    );
}

#[test]
fn high_level_files_use_arrays_of_others() {
    let low = "levelDefine: low\npublic struct S { public data: [i32; 3] }\n\
               public fn S make() { return S(data: [1, 2, 3]) }\n\
               public fn [i32; 2] two() { return [7, 8] }\n\
               public fn []u8 text() { return b\"hey\" }\n";
    let high = "levelDefine: high\nimport m\ns = m.make()\nprintln(s.data[-1])\nt = m.two()\nt[-1] = 3\n\
                println(t)\nv = m.text()\nprintln(v[-2:])\nprintln(v[5:])\n\
                println(v[2:1])\nfor x in t:\n    println(x)\n";
    let out = with_files(
        "arrays_high",
        &[("m.aion", low), ("main.aion", high)],
        &["run", "main.aion"],
    );
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "3\n[7, 3]\n[101, 121]\n[]\n[]\n7\n3\n");
}

#[test]
fn arrays_and_views_check_their_types() {
    for (body, message) in [
        (
            "var a: [i32; 2] = [1, 2, 3]",
            "`[i32; 2]` has 2 elements, not 3",
        ),
        (
            "var a: [list[i32]; 2] = [[1]; 2]",
            "an array cannot hold `list[i32]`",
        ),
        ("var a: []error = b\"\"", "unknown type `error`"),
        (
            "let a: [i32; 2] = [1; 2]; a[0] = 1",
            "`a` is declared with `let` and cannot change",
        ),
        (
            "var a: [i32; 2] = [1; 2]; println(a[..])",
            "making a view of an array needs `unsafe`",
        ),
        (
            "unsafe { println([1; 2][..]) }",
            "only an array in a variable has views",
        ),
        (
            "let p: *u8 = null; unsafe { println(p[1..]) }",
            "a pointer does not know where its values end",
        ),
        (
            "let p: *u8 = null; println(p[1..2])",
            "making a view from a pointer needs `unsafe`",
        ),
        (
            "var a: [i64; 200000] = [0; 2]",
            "`[i64; 200000]` takes more than 262144 bytes",
        ),
        (
            "var a: [i64; 0] = [0; 2]",
            "an array has from 1 to 262144 elements",
        ),
        (
            "var l: list[[u8; 2]] = []; unsafe { println(l[0][..]) }",
            "a part of `list[[u8; 2]]` has no lasting address",
        ),
        (
            "var memory: i32 = 0; memory.alloc::<u8>(1)",
            "`alloc` does not take a type",
        ),
    ] {
        let text = format!("levelDefine: low\nimport std.memory\nfn main() {{ {body} }}\n");
        let out = with_files("array_types", &[("t.aion", &text)], &["check", "t.aion"]);
        let first = stderr(&out);
        let first = first.lines().next().unwrap_or_default();
        assert_eq!(first, format!("error: {message}"), "{body}");
    }
    let text = "levelDefine: low\nstruct A { a: [A; 2] }\nfn main() { }\n";
    let out = with_files("array_types", &[("t.aion", text)], &["check", "t.aion"]);
    assert!(stderr(&out).starts_with("error: struct `A` contains itself\n"));
    let out = with_files(
        "array_types",
        &[("t.aion", "levelDefine: high\nx: [int; 4] = [0; 4]\n")],
        &["check", "t.aion"],
    );
    assert_eq!(
        stderr(&out).matches("error: ").count(),
        2,
        "{}",
        stderr(&out)
    );
}

#[test]
fn files_are_read_and_written_in_pieces() {
    let text = r#"levelDefine: low

import std.io
import std.string

fn void copy(from: string, to: string) throws {
    let source: io.File = io.open(from);
    defer io.close(source);
    let target: io.File = io.create(to);
    defer io.close(target);
    var buffer: [u8; 8] = [0; 8];
    while true {
        unsafe {
            let count: i64 = io.read(source, buffer[..]);
            if count == 0 {
                break;
            }
            io.write(target, buffer[..count]);
        }
    }
}

fn main() {
    try {
        io.write_file("a.txt", "one line and another\n");
        copy("a.txt", "b.txt");
        let more: io.File = io.append("b.txt");
        io.write(more, b"end\n");
        io.close(more);
        print(io.read_file("b.txt"));
        var line: [u8; 16] = [0; 16];
        unsafe {
            var count: i64 = 1;
            while count > 0 {
                count = io.read(io.stdin(), line[..]);
                println(count);
                io.write(io.stdout(), line[..count]);
            }
        }
        io.close(io.stdout());
    } catch problem { println(problem); }
    try { copy("none", "x"); } catch { println("no source"); }
    try { copy("a.txt", "no/x"); } catch { println("no target"); }
    try { let f: io.File = io.open("a.txt"); io.close(f); io.close(f); } catch problem { println(problem); }
    try { io.write(io.stdin(), b"x"); } catch problem { println(problem); }
}
"#;
    let dir = workdir("io_pieces");
    fs::write(dir.join("t.aion"), text).unwrap();
    let input = "hello\nthis is longer than sixteen\nend";
    let out = aion_with_input(&dir, &["run", "t.aion"], input);
    assert_eq!(stderr(&out), "");
    assert_eq!(
        stdout(&out),
        "one line and another\nend\n6\nhello\n16\nthis is longer t12\nhan sixteen\n3\nend0\n\
         this file cannot do that\nno source\nno target\nthe file is closed\n\
         this file cannot do that\n"
    );
}

#[test]
fn an_empty_write_still_needs_an_open_file() {
    let text = "levelDefine: low\nimport std.io\nfn main() {\n    try {\n        let f: io.File = io.create(\"x\");\n        io.close(f);\n        io.write(f, b\"\");\n        println(\"written\");\n    } catch problem { println(problem); }\n}\n";
    let dir = workdir("io_empty_write");
    fs::write(dir.join("t.aion"), text).unwrap();
    let out = aion(&dir, &["run", "t.aion"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "the file is closed\n");
}

#[test]
fn the_size_of_an_array_counts_the_space_between_fields() {
    let text = "levelDefine: low\nstruct P { x: u8, y: i64 }\nfn main() {\n    var a: [P; 20000] = [P(x: 0, y: 0); 20000];\n    println(a[0].x);\n}\n";
    let shown = errors_with_files("array_padding", &[("t.aion", text)], "t.aion");
    assert!(shown.contains("takes more than 262144 bytes"), "{shown}");
}

#[test]
fn several_variables_get_values_at_once() {
    let text = "levelDefine: high
struct P:
    x: int
    name: string

fn show(x: int) -> int:
    print(\"show {x}\")
    return x

fn fail() -> string:
    raise \"no\"

a, b = 0, 1
for _ in 0..10:
    a, b = b, a + b
println(\"{a} {b}\")
one, two, three = \"1\", 2.5, [1]
one, three = one + one, three + [2]
println(\"{one} {two} {three}\")
left, right = \"left {a}\", \"right {b}\"
left, right = right, left
println(\"{left} {right}\")
xs = [1, 2, 3]
xs[0], xs[2] = xs[2], xs[0]
println(xs)
p = P(x: 1, name: \"p{a}\")
p.x, p.name, a = a, p.name + \"!\", p.x
println(\"{p} {a}\")
ages = {\"a\": 1}
ages[\"b\"], ages[\"a\"] = ages[\"a\"], 5
println(ages)
xs[show(1)], xs[show(0)] = show(7), show(8)
println(xs)
try:
    left, right = \"new {a}\", fail()
except:
    println(left)
empty, full = [], [\"x{a}\"]
empty.append(\"y\")
empty, full = full, empty
println(\"{empty} {full}\")
if a > 0: a, b = 3, 4
println(a * b)
";
    assert_eq!(
        output_without_leaks("together", text),
        "55 89\n11 2.5 [1, 2]\nright 89 left 55\n[3, 2, 1]\nP(x: 55, name: \"p55!\") 1\n\
         {\"a\": 5, \"b\": 1}\nshow 7show 8show 1show 0[8, 7, 1]\nright 89\n\
         [\"x1\"] [\"y\"]\n12\n"
    );
}

#[test]
fn wrong_assignments_of_several_variables_are_errors() {
    let cases = [
        ("a, b = 1", "2 variables, but 1 value"),
        ("a, b = 1, 2, 3", "2 variables, but 3 values"),
        ("a, a = 1, 2", "`a` is given two values at once"),
        ("a, b = 1, a", "`a` may have no value here"),
        (
            "a, 1 = 1, 2",
            "only a variable or a part of it can be assigned to",
        ),
        (
            "a = 1\nb = 2\na, b += 1, 2",
            "expected `=` after the variables",
        ),
        ("a = 1\na, b = \"x\", 2", "expected `int`, found `string`"),
        (
            "levelDefine: medium\nfn main() {\n    var a = 1\n    var b = 2\n    a, b = b, a\n}",
            "several variables get values at once only in high-level files",
        ),
    ];
    for (index, (text, message)) in cases.iter().enumerate() {
        let text = if text.starts_with("levelDefine") {
            format!("{text}\n")
        } else {
            format!("levelDefine: high\n{text}\n")
        };
        let shown = errors_with_files(&format!("together_{index}"), &[("t.aion", &text)], "t.aion");
        assert!(shown.contains(message), "{text}\n{shown}");
    }
}

#[test]
fn high_level_files_can_be_written_like_python() {
    let text = "levelDefine: high
n = 10
a, b = 0, 1

fibonacci_numbers = []

for _ in range(n):
    fibonacci_numbers.append(str(a))
    a, b = b, a + b

print(' '.join(fibonacci_numbers))
println('')
println('it\\'s \"{a}\" {'in {b}'} {\"x\"} \\\\')
println(\"it's {'a' + \"b\"}\")
for i in range(2, 5): print(i)
for i in range(5, 2): print(i)
for i in range(10, 0, -3): print(\" {i}\")
for i in range(0, 7, 3): print(\" {i}\")
for i in range(3, 3, 1): print(i)
for i in range(0, 5, -1): print(i)
for i in range(len(fibonacci_numbers)):
    if i == 1: continue
    if i == 3: break
    print(\" #{i}\")
println('')
small: u8 = 2
for i in range(small): print(i)
least: i8 = -128
most: i8 = 127
for i in range(least, most, 100): print(\" {i}\")
println('')
name = '  Ana Lima '
println(name.trim().upper() + '|' + name.lower())
println('{name.contains('Lima')} {name.find('Ana')} {'a-b-c'.split('-')} {'abc'.length()}')
println('abcdef'.slice(1, 3) + 'aXa'.replace('X', '-'))
println('{'abc'.starts_with('ab')} {'abc'.ends_with('ab')}')
words = {'k': 'v,w'}
for word in words['k'].split(','): print(word.upper())
println(shout('hey'))
println(str([1.5]) + str(true))

fn shout(text):
    return text.upper() + '!'
";
    assert_eq!(
        output_without_leaks("like_python", text),
        "0 1 1 2 3 5 8 13 21 34\nit's \"55\" in 89 x \\\nit's ab\n234 10 7 4 1 0 3 6 #0 #2\n\
         01 -128 -28 72\nANA LIMA|  ana lima \ntrue 2 [\"a\", \"b\", \"c\"] 3\nbca-a\ntrue false\nVW\
         HEY!\n[1.5]true\n"
    );
    let own = "levelDefine: high
println(range(3))
println(str(4))
for x in range(2): println(x)
fn range(n: int) -> list[int]: return [n, n]
fn str(n: int) -> int: return n + 1
";
    assert_eq!(output_without_leaks("own_range", own), "[3, 3]\n5\n2\n2\n");
    assert_program_panics(
        "range_by_zero",
        "levelDefine: high\nstep = 0\nfor i in range(0, 3, step): println(i)\n",
        "",
        "division by zero at t.aion:3:10",
    );
}

#[test]
fn mistakes_in_what_looks_like_python_are_explained() {
    let cases = [
        ("x = range(3)", "`range` is only for a `for`"),
        ("for i in range(): pass", "`range` takes 1 to 3 numbers"),
        (
            "for i in range(1, 2, 3, 4): pass",
            "`range` takes 1 to 3 numbers",
        ),
        ("for i in range(0, 3, 0): pass", "a range cannot go on by 0"),
        ("for i in range(1.5): pass", "float"),
        ("for i in range('a'): pass", "string"),
        (
            "x: u8 = 9\nfor i in range(x, 0, 1): pass",
            "cannot be of type `u8`",
        ),
        ("println(' a '.strip())", "it is called `trim`"),
        ("println(['a'].join(', '))", "write the separator first"),
        ("println('a'.upper(1))", "`upper` takes 0 arguments"),
        (
            "println(','.join([1, 2]))",
            "expected `string`, found `int`",
        ),
        ("println((5).upper())", "`int` has no `upper`"),
        ("println('a)", "unterminated string"),
        ("println('a {1')", "string interpolation is never closed"),
    ];
    for (index, (text, message)) in cases.iter().enumerate() {
        let text = format!("levelDefine: high\n{text}\n");
        let test = format!("python_{index}");
        let shown = errors_with_files(&test, &[("t.aion", &text)], "t.aion");
        assert!(shown.contains(message), "{text}\n{shown}");
    }
}

#[test]
fn structs_enums_and_functions_take_types() {
    let high = "levelDefine: high
struct Box[T]:
    value: T

struct Pair[A, B]:
    left: A
    right: B

enum Maybe[T]:
    Some(value: T)
    None

struct Tree[T]:
    value: T
    children: list[Tree[T]]

fn first[T](items: list[T]) -> Maybe[T]:
    if len(items) == 0: return Maybe.None
    return Maybe.Some(items[0])

fn swap[A, B](pair: Pair[A, B]) -> Pair[B, A]:
    return Pair(left: pair.right, right: pair.left)

fn or_else[T](found: Maybe[T], other: T) -> T:
    match found:
        Some(value): return value
        None: return other

fn total[T](tree: Tree[T]) -> T:
    sum = tree.value
    for child in tree.children: sum += total(child)
    return sum

fn twice(x): return Box(value: [x, x])

fn mix[T](a: T, b): return \"{a}{b}\"

b: Box[int] = Box(value: 5)
println(b)
println(Box(value: 'a').value + Box[string](value: 'b').value)
println(swap(Pair(left: 1, right: 'x')))
println(first([1.5, 2]))
println(first[string]([]))
println(or_else(first(['z']), 'none') + or_else(Maybe.None, 'none'))
println(or_else(Maybe[int].Some(3), 4) + or_else(Maybe[int].None, 4))
tree = Tree(value: 1, children: [Tree(value: 2, children: []), Tree(value: 3, children: [])])
println(total(tree))
nested = Box(value: Box(value: Maybe.Some([1])))
println(nested)
println(nested.value.value == Maybe.Some([1]))
println(twice('q'))
println(mix(1, true) + mix[string]('s', 2))
small: Box[u8] = Box(value: 200)
println(small)
several = {'a': Box(value: 1)}
several['b'] = Box(value: 2)
println(several)
items = [Maybe.Some(1), Maybe.None]
println(items)
x: float = or_else(Maybe.Some(1), 2)
println(x)
println(int(or_else(Maybe.Some(1.9), 2.5)))
index = 0
println(items[index])
";
    assert_eq!(
        output_without_leaks("types_high", high),
        "Box(value: 5)\nab\nPair(left: \"x\", right: 1)\nSome(value: 1.5)\nNone\nznone\n7\n6\n\
         Box(value: Box(value: Some(value: [1])))\ntrue\nBox(value: [\"q\", \"q\"])\n1trues2\n\
         Box(value: 200)\n{\"a\": Box(value: 1), \"b\": Box(value: 2)}\n[Some(value: 1), None]\n\
         1.0\n1\nSome(value: 1)\n"
    );
    let medium = "levelDefine: medium
import std.string
public struct Stack[T] { items: list[T] }
fn Stack[T] push[T](stack: Stack[T], item: T) {
    var items = stack.items
    items.append(item)
    return Stack(items: items)
}
fn largest[T](a: T, b: T) -> T { if a > b { return a }; return b }
fn show[T](x: T) { println(x) }
fn main() {
    var s: Stack[string] = Stack(items: [])
    s = push(push(s, \"a\"), \"b\")
    println(s)
    show(s.items[1])
    show[int](4)
}
"
    .replace(
        "fn largest[T](a: T, b: T) -> T {",
        "fn T largest[T](a: T, b: T) {",
    )
    .replace(
        "show(s.items[1])",
        "show(s.items[1]); println(largest(2, 7)); println(largest(2.5, 1))",
    );
    assert_eq!(
        output_without_leaks("types_medium", &medium),
        "Stack(items: [\"a\", \"b\"])\nb\n7\n2.5\n4\n"
    );
    let low = "levelDefine: low
import std.memory
struct Node[T] { value: T, next: *Node[T] }
fn *Node[T] push[T](next: *Node[T], value: T) {
    unsafe {
        var node: *Node[T] = memory.alloc[Node[T]](1)
        *node = Node(value: value, next: next)
        return node
    }
}
fn T sum[T](first: *Node[T], zero: T) {
    var total: T = zero
    var node: *Node[T] = first
    while node != null {
        unsafe {
            total += node.value
            let next: *Node[T] = node.next
            memory.free(node)
            node = next
        }
    }
    return total
}
fn T last[T](items: []T) { return items[len(items) - 1] }
fn main() {
    println(sum(push(push[f32](null, 1.5), 2), 0))
    println(sum(push(push(null, 7 as u8), 8), 0))
    var numbers: [i64; 3] = [1, 2, 3]
    unsafe { println(last(numbers[..])) }
    println(memory.size_of::<Node[u8]>())
}
";
    assert_eq!(output_without_leaks("types_low", low), "3.5\n15\n3\n16\n");
}

#[test]
fn things_that_take_types_work_across_files() {
    let shapes = "levelDefine: medium
public struct Box[T] { public value: T }
public enum Maybe[T] { Some(value: T), None }
public fn Box[T] wrap[T](value: T) { return Box(value: value) }
struct Hidden { x: int }
public struct Closed[T] { value: T }
public fn Closed[T] close[T](value: T) { return Closed(value: value) }
public fn bool same[T](a: T, b: T) { return a == b }
";
    let main = "levelDefine: high
import shapes
from shapes import Maybe, wrap
a: shapes.Box[int] = shapes.Box(value: 1)
b = shapes.Box[string](value: 'x')
println('{a} {b} {wrap(2.5)}')
c: Maybe[int] = Maybe.None
println('{c} {Maybe[int].Some(1)} {shapes.Maybe[string].None} {shapes.Maybe.Some(true)}')
println(shapes.close('q'))
println(shapes.same('a', 'a'))
";
    let main = main.replace(
        "from shapes import Maybe, wrap",
        "import shapes.{Maybe, wrap}",
    );
    let files = [("shapes.aion", shapes), ("t.aion", main.as_str())];
    let out = with_files("types_files", &files, &["run", "t.aion"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(
        stdout(&out),
        "Box(value: 1) Box(value: \"x\") Box(value: 2.5)\nNone Some(value: 1) None \
         Some(value: true)\nClosed(value: \"q\")\ntrue\n"
    );
}

#[test]
fn mistakes_with_types_in_brackets_are_explained() {
    let start = "levelDefine: high
struct Box[T]:
    value: T
struct Pair[A, B]:
    left: A
    right: B
enum Maybe[T]:
    Some(value: T)
    None
fn first[T](items: list[T]) -> T: return items[0]
fn add[T](a: T, b: T) -> T: return a + b
fn make[T]() -> list[T]: return []
";
    let cases = [
        ("a: Box = Box(value: 1)", "`Box` needs the type for `T`"),
        ("a: Pair[int] = 1", "`Pair` takes 2 types, but 1 was given"),
        ("a: int[int] = 1", "`int` takes no types"),
        ("a = Maybe.None", "nothing tells the type `T` of `Maybe`"),
        ("a = make()", "nothing tells the type `T` of `make`"),
        (
            "a: Box[string] = Box(value: 1)",
            "expected `string`, found `int`",
        ),
        ("a = add(1, 'a')", "expected `string`, found `int`"),
        ("a = first(5)", "nothing tells the type `T` of `first`"),
        ("a = first[int](['a'])", "expected `int`, found `string`"),
        ("a = add(true, false)", "here `T` is `bool`"),
        ("a = Box(1)", "the fields of `Box` must be given by name"),
        ("a = Box(other: 1)", "struct `Box` has no field `other`"),
        ("a = Pair(left: 1)", "field `right` of `Pair` has no value"),
        ("a = Maybe.Other", "enum `Maybe` has no variant `Other`"),
        (
            "a = Maybe.Some(1, 2)",
            "`Some` takes 1 argument, but 2 were given",
        ),
        (
            "a = Maybe.Some",
            "variant `Some` of `Maybe` needs its values",
        ),
        ("a = Maybe(1)", "`Maybe` is an enum"),
        (
            "a = [1]\nb = a[int, int]",
            "only something that takes types",
        ),
        ("a = len[int]([1])", "`len` does not take a type"),
        ("struct A[T, T]:\n    x: T", "type `T` is already declared"),
        ("struct A[int]:\n    x: int", "`int` is a built-in type"),
        ("struct A[T]:\n    x: Nothing", "unknown type `Nothing`"),
        (
            "struct A[T]:\n    x: map[T, int]\nfn f(a: A[float]): return a",
            "here `T` is `float`",
        ),
        (
            "struct A[T]:\n    x: A[T]\nfn f(a: A[int]): return a",
            "contains itself",
        ),
        (
            "struct A[T]:\n    x: list[A[list[T]]]\na = A[int](x: [])",
            "too many combinations",
        ),
        (
            "struct A[T]:\n    x: list[A[Pair[T, T]]]\na = A[int](x: [])",
            "too many combinations",
        ),
        ("fn f[T](x: T): f([x])\nf(1)", "too many combinations"),
        ("fn f[T](x: T): return y\n", "unknown name `y`"),
    ];
    for (index, (text, message)) in cases.iter().enumerate() {
        let text = format!("{start}{text}\nprintln(0)\n");
        let test = format!("brackets_{index}");
        let shown = errors_with_files(&test, &[("t.aion", &text)], "t.aion");
        assert!(shown.contains(message), "{text}\n{shown}");
        assert_eq!(shown.matches("error:").count(), 1, "{text}\n{shown}");
    }
}

#[test]
fn any_holds_a_value_of_any_type() {
    let medium = "levelDefine: medium
import std.string
struct Point { x: int, y: int }
enum Maybe[T] { Some(value: T), None }
fn any pick(n: int) {
    if n == 0 { return 7 }
    if n == 1 { return \"text\" }
    if n == 2 { return Point(x: 1, y: 2) }
    if n == 3 { return [1.5, 2] }
    if n == 4 { return Maybe.Some(true) }
    return pick(n - 5)
}
fn string name(value: any) {
    match value {
        int as n => return \"int {n + 1}\"
        string as s => return \"string {s}\"
        Point as p => return \"point {p.x + p.y}\"
        list[float] as items => return \"list {len(items)}\"
        Maybe[bool], bool => return \"yes or no\"
        else => return \"other\"
    }
}
fn void show(value: any) { println(value) }
fn main() {
    for n in 0..6 { show(pick(n)); println(name(pick(n))) }
    var x: any = 1
    x = \"now a text\"
    show(x)
    show(name(2.5))
    let several: list[any] = [1, \"a\", 2.5, [3], x]
    println(several)
    println(several[1])
    let ages: map[string, any] = {\"a\": 1, \"b\": \"two\"}
    println(ages)
    println(\"{x} {several[0]}\")
    println(pick(0) == 7)
    println(7 != pick(1))
    println(pick(2) == pick(7))
    println(pick(0) == \"7\")
    println(several == several + [1])
}
";
    assert_eq!(
        output_without_leaks("any_medium", medium),
        "7\nint 8\ntext\nstring text\nPoint(x: 1, y: 2)\npoint 3\n[1.5, 2.0]\nlist 2\n\
         Some(value: true)\nyes or no\n7\nint 8\nnow a text\nother\n\
         [1, \"a\", 2.5, [3], \"now a text\"]\na\n{\"a\": 1, \"b\": \"two\"}\nnow a text 1\n\
         true\ntrue\ntrue\nfalse\nfalse\n"
    );
    let low = "levelDefine: low
fn any pick(n: i32) {
    if n > 0 { return n }
    return 2.5
}
fn void twice(value: any) {
    match value {
        i32 as n => println(n * 2)
        f64 as x => println(x * 2.0)
        *u8 as p => println(p == null)
        else => println(\"?\")
    }
}
fn main() {
    twice(pick(4)); twice(pick(0)); twice(null as *u8); twice(1 as u8)
}
";
    assert_eq!(output_without_leaks("any_low", low), "8\n5.0\ntrue\n?\n");
    let high = "levelDefine: high
fn pick(n) -> any:
    if n: return 1
    return 'a'
x: any = pick(true)
match x:
    int as n: println(n + 1)
    else: println('other')
x = pick(false)
match x:
    int: println('int')
    string as s: println(s + '!')
    else: println('other')
println([pick(true), pick(false)])
";
    assert_eq!(
        output_without_leaks("any_high", high),
        "2\na!\n[1, \"a\"]\n"
    );
}

#[test]
fn an_any_can_be_as_deep_as_memory_allows() {
    let start = "levelDefine: high
fn deep(n: int) -> any:
    x: any = 0
    for i in range(n): x = [x]
    return x
";
    let fine = format!("{start}x = deep(300000)\nprintln('made')\n");
    assert_eq!(output_without_leaks("any_deep", &fine), "made\n");
    for (test, last, action) in [
        ("any_text", "println(str(deep(300000)))", "writing a value"),
        (
            "any_same",
            "println(deep(300000) == deep(300000))",
            "comparing two values",
        ),
    ] {
        let message = format!("stack overflow while {action}");
        assert_program_panics(test, &format!("{start}{last}\n"), "", &message);
    }
}

#[test]
fn mistakes_with_any_are_explained() {
    let cases = [
        (
            "println(x + 1)",
            "find out the type of an `any` with `match`",
        ),
        ("let y: int = x", "expected `int`, found `any`"),
        ("println(int(x))", "cannot convert `any` to `int`"),
        (
            "match x { int as n => println(n) }",
            "a `match` on `any` needs an `else`",
        ),
        (
            "match x { 1 => println(1), else => println(2) }",
            "tells types apart",
        ),
        (
            "match x { any => println(1), else => println(2) }",
            "has a type of its own",
        ),
        (
            "match x { int => println(1), int => println(2), else => println(3) }",
            "int",
        ),
        (
            "match 5 { list[int] => println(1), else => println(2) }",
            "is always `int`",
        ),
        (
            "match x { Nothing => println(1), else => println(2) }",
            "unknown type `Nothing`",
        ),
        (
            "match x { int as a, bool as b => println(1), else => println(2) }",
            "several patterns",
        ),
        ("let y: any = f()", "expected `any`, found `void`"),
    ];
    for (index, (text, message)) in cases.iter().enumerate() {
        let text = format!(
            "levelDefine: medium\nfn f() {{ }}\nfn main() {{\n    let x: any = 1\n    {text}\n}}\n"
        );
        let shown = errors_with_files(&format!("any_{index}"), &[("t.aion", &text)], "t.aion");
        assert!(shown.contains(message), "{text}\n{shown}");
    }
}

#[test]
fn structs_and_enums_have_methods() {
    let high = "levelDefine: high
struct Circle:
    radius: float

    fn area(self) -> float:
        return 3.0 * self.radius * self.radius

    fn scaled(self, by: float, more: float = 1): return Circle(radius: self.radius * by * more)

enum Maybe[T]:
    Some(value: T)
    None

    fn or_else(self, other: T) -> T:
        match self:
            Some(value): return value
            None: return other

    fn map(self, extra):
        match self:
            Some(value): return Maybe.Some(\"{value}{extra}\")
            None: return Maybe.None

struct Stack[T]:
    items: list[T]
    fn length(self): return len(self.items)
    fn insert(self, item: T) -> Stack[T]: return Stack(items: self.items + [item])
    fn contains(self, item: T) -> bool: return self.items.contains(item)
    fn main(self): return 'not the main of the file'

c = Circle(radius: 2)
println(c.area())
println(Circle(radius: 1).scaled(2).scaled(1.5, 2).area())
println(c)
println(Maybe.Some(4).or_else(5) + Maybe[int].None.or_else(5))
println(Maybe.Some(1).map('x').or_else('none'))
s = Stack(items: ['a'])
s = s.insert('b').insert('c')
println('{s.length()} {s.contains('b')} {s.contains('z')} {s.items.contains('a')}')
plain = [1]
plain.insert(0, 5)
println(plain)
println(s.main())
stacks = [s]
println(stacks[0].length())
println(' x '.trim().length())
";
    assert_eq!(
        output_without_leaks("methods_high", high),
        "12.0\n108.0\nCircle(radius: 2.0)\n9\n1x\n3 true false true\n[5, 1]\n\
         not the main of the file\n3\n1\n"
    );
    let medium = "levelDefine: medium
import shapes
import Circle
fn main() {
    let c = shapes.make(2.0)
    println(c.area())
    println(Circle.area())
    try { c.check(3.0) } catch e { println(e) }
}
";
    let shapes = "levelDefine: medium
public struct Circle {
    radius: float
    public fn float area(self) { return self.twice() * self.radius }
    fn float twice(self) { return self.radius * 2.0 }
    public fn void check(self, least: float) throws {
        if self.radius < least { throw \"too small\" }
    }
}
public fn Circle make(radius: float) { return Circle(radius: radius) }
";
    let circle = "levelDefine: medium\npublic fn int area() { return 1 }\n";
    let files = [
        ("t.aion", medium),
        ("shapes.aion", shapes),
        ("Circle.aion", circle),
    ];
    let out = with_files("methods_medium", &files, &["run", "t.aion"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "8.0\n1\ntoo small\n");
    let low = "levelDefine: low
struct Point {
    x: i32, y: i32
    fn i32 sum(self) { return self.x + self.y }
    unsafe fn void clear(self, p: *Point) { p.x = 0 }
}
fn main() {
    var p: Point = Point(x: 1, y: 2)
    let q: *Point = &p
    unsafe { println(q.sum()); p.clear(q) }
    println(p.sum())
}
";
    assert_eq!(output_without_leaks("methods_low", low), "3\n2\n");
}

#[test]
fn mistakes_with_methods_are_explained() {
    let start = "levelDefine: high
struct A:
    x: int
    fn one(self): return self.x
    fn two(self, n, m = 1): return n + m
a = A(x: 1)
";
    let cases = [
        ("a.three()", "`A` has no `three`"),
        ("println((5).one())", "`int` has no `one`"),
        ("a.one(1)", "`one` takes 0 arguments, but 1 was given"),
        ("a.two()", "`two` takes 1 to 2 arguments, but 0 were given"),
        ("println(a.one)", "`one` is a method"),
        (
            "fn f(self): return 1",
            "only the methods of a struct or enum take `self`",
        ),
        ("self = 1", "`self` is what a method is called on"),
        (
            "struct B:\n    x: int\n    fn f(a, self): return 1",
            "`self` is the first parameter of a method",
        ),
        (
            "struct B:\n    x: int\n    fn x(self): return 1",
            "already the name of a method",
        ),
        (
            "struct B:\n    x: int\n    fn f(self): return 1\n    fn f(self): return 2",
            "already has a method `f`",
        ),
        (
            "struct B:\n    x: int\n    fn f(self): self.x = 2",
            "`self` cannot change",
        ),
        (
            "struct B:\n    x: int\n    fn f(self: int): return 2",
            "the type of `self`",
        ),
    ];
    for (index, (text, message)) in cases.iter().enumerate() {
        let text = format!("{start}{text}\n");
        let shown = errors_with_files(&format!("methods_{index}"), &[("t.aion", &text)], "t.aion");
        assert!(shown.contains(message), "{text}\n{shown}");
        assert_eq!(shown.matches("error:").count(), 1, "{text}\n{shown}");
    }
}

#[test]
fn values_of_several_types_have_an_interface() {
    let high = "levelDefine: high
interface Shape:
    fn area(self) -> float
    fn scaled(self, by: float) -> Shape

interface Named:
    fn name(self) -> string

struct Circle(Shape, Named):
    radius: float
    fn area(self): return 3.0 * self.radius * self.radius
    fn scaled(self, by) -> Shape: return Circle(radius: self.radius * by)
    fn name(self): return 'circle'

enum Flat(Shape):
    Line
    Box(side: float)
    fn area(self) -> float:
        match self:
            Line: return 0
            Box(side): return side * side
    fn scaled(self, by: float) -> Shape:
        match self:
            Line: return self
            Box(side): return Flat.Box(side * by)

struct Pair[T](Named):
    first: T
    second: T
    fn name(self) -> string: return '{self.first} and {self.second}'

fn total(shapes: list[Shape]) -> float:
    sum = 0.0
    for shape in shapes: sum += shape.area()
    return sum

fn kind(shape: Shape):
    match shape:
        Circle as c: return 'circle of {c.radius}'
        else: return 'flat'

shapes: list[Shape] = [Circle(radius: 1), Flat.Box(2), Flat.Line]
println(total(shapes))
println(shapes)
for shape in shapes: println('{kind(shape)} {shape.scaled(2).area()}')
names: list[Named] = [Circle(radius: 1), Pair(first: 1, second: 2), Pair(first: 'a', second: 'b')]
for n in names: println(n.name())
println(shapes[0] == Circle(radius: 1))
println(shapes[0] == shapes[1])
x: any = shapes[0]
println(x)
";
    assert_eq!(
        output_without_leaks("interfaces_high", high),
        "7.0\n[Circle(radius: 1.0), Box(side: 2.0), Line]\n\
         circle of 1.0 12.0\nflat 16.0\nflat 0.0\n\
         circle\n1 and 2\na and b\ntrue\nfalse\nCircle(radius: 1.0)\n"
    );
    let medium = "levelDefine: medium
import shapes
struct Square(shapes.Shape) {
    side: float
    fn float area(self) { return self.side * self.side }
    fn void check(self) throws { throw \"square\" }
}
fn main() {
    let all: list[shapes.Shape] = [Square(side: 2), shapes.unit()]
    for shape in all {
        println(shape.area())
        try { shape.check() } catch e { println(e) }
    }
}
";
    let shapes = "levelDefine: medium
public interface Shape {
    fn float area(self)
    fn void check(self) throws
}
struct Unit(Shape) {
    n: int
    fn float area(self) { return 1.0 }
    fn void check(self) { println(\"fine\") }
}
public fn Shape unit() { return Unit(n: 1) }
";
    let files = [("t.aion", medium), ("shapes.aion", shapes)];
    let out = with_files("interfaces_medium", &files, &["run", "t.aion"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "4.0\nsquare\n1.0\nfine\n");
    let low = "levelDefine: low
interface Device {
    fn u32 read(self, at: u32)
}
struct Fixed(Device) { value: u32
    fn u32 read(self, at: u32) { return self.value + at }
}
struct Twice(Device) { value: u32
    fn u32 read(self, at: u32) { return self.value * at }
}
fn u32 use(d: Device) { return d.read(3) }
fn main() { println(use(Fixed(value: 4))); println(use(Twice(value: 4))) }
";
    assert_eq!(output_without_leaks("interfaces_low", low), "7\n12\n");
}

#[test]
fn mistakes_with_interfaces_are_explained() {
    let start = "levelDefine: high
interface Shape:
    fn area(self) -> float
struct A:
    x: int
struct B(Shape):
    x: int
    fn area(self): return 1.5
";
    let cases = [
        ("s: Shape = A(x: 1)", "declare it as `struct A(Shape)`"),
        ("s: Shape = 5", "expected `Shape`, found `int`"),
        (
            "struct C(Shape):\n    x: int",
            "`C` has no method `area`, which `Shape` needs",
        ),
        (
            "struct C(Shape):\n    x: int\n    fn area(self, n: int) -> float: return 1",
            "`area` takes 1, but 0 parameters",
        ),
        (
            "struct C(Shape):\n    x: int\n    fn area(self) -> int: return 1",
            "`area` is `int` here, but `float` in `Shape`",
        ),
        (
            "struct C(Shape):\n    x: int\n    fn area(self): return 1\ns: Shape = C(x: 1)\ns.area()",
            "`area` gives `int`, but `float` in `Shape`",
        ),
        ("struct C(A):\n    x: int", "`A` is not an interface"),
        (
            "struct C(Shape, Shape):\n    x: int\n    fn area(self) -> float: return 1",
            "`Shape` is named twice",
        ),
        (
            "interface D:\n    fn f(self): return 1",
            "the methods of an interface have no body",
        ),
        ("interface D:\n    x: int", "expected a method"),
        (
            "interface D:\n    fn f(self, x)",
            "the parameters of an interface need a type",
        ),
        (
            "interface D[T]:\n    fn f[U](self)",
            "a method of an interface cannot take types",
        ),
        ("Shape()", "`Shape` is an interface, not a value"),
        ("s: Shape = B(x: 1)\ns.x()", "`Shape` has no `x`"),
        ("s: Shape = B(x: 1)\nprintln(s.x)", "`Shape` has no fields"),
        (
            "s: Shape = B(x: 1)\nmatch s:\n    A: pass\n    else: pass",
            "a `Shape` is never `A`",
        ),
        (
            "s: Shape = B(x: 1)\nmatch s:\n    B: pass",
            "needs an `else`",
        ),
        ("struct Shape:\n    x: int", "`Shape` is already defined"),
    ];
    for (index, (text, message)) in cases.iter().enumerate() {
        let text = format!("{start}{text}\npass\n");
        let test = format!("interfaces_{index}");
        let shown = errors_with_files(&test, &[("t.aion", &text)], "t.aion");
        assert!(shown.contains(message), "{text}\n{shown}");
        assert_eq!(shown.matches("error:").count(), 1, "{text}\n{shown}");
    }
}

#[test]
fn objects_of_classes_are_shared() {
    let high = "levelDefine: high
class Counter:
    n: int
    names: list[string]
    fn add(self, by = 1):
        self.n += by
        return self.n
    fn note(self, name: string):
        self.names.append(name)
        self.names[0] = 'first ' + self.names[0]
    fn label(self): return 'n'
    fn joined(self):
        text = 'x'
        self.names[0] = self.names[0] + self.change()
        return self.names[0] + text
    fn change(self):
        self.names[0] = 'new'
        return ' end'

a = Counter(n: 1, names: [])
b = a
b.add()
b.n = b.n * 10
println(a.n)
println(a.add(5))
a.note('x')
println(b)
println(a == b)
println(a == Counter(n: 25, names: ['first x']))
println(b.joined())
all = [a, b, Counter(n: 0, names: [])]
for c in all: c.n += 1
println(all[0].n + all[2].n)
println(all.contains(b))
copy = all
copy[0].n = 7
println(all[1].n)
d = {'a': a}
d['a'].n = 8
println(a.n)
fn change(c: Counter): c.n = 100
change(a)
println(b.n)
x: any = a
println(x == b)
match x:
    Counter as c: c.n = 3
    else: pass
println(a.n)

struct Pair:
    left: Counter
    right: Counter
p = Pair(left: a, right: a)
q = p
q.left.n = 55
println(p.right.n)

enum Maybe[T]:
    Some(value: T)
    None
class Node:
    value: int
    next: Maybe[Node]
fn total(node: Node) -> int:
    match node.next:
        Some(next): return node.value + total(next)
        None: return node.value
first = Node(value: 1, next: Maybe.None)
first = Node(value: 2, next: Maybe.Some(first))
println(total(first))
class Stack[T]:
    items: list[T]
    fn push(self, item: T): self.items.append(item)
    fn pop(self) -> T: return self.items.pop()
s = Stack(items: ['a'])
s.push('b')
s.push('c')
println(s.pop() + s.pop())
";
    assert_eq!(
        output_without_leaks("classes_shared", high),
        "20\n25\nCounter(n: 25, names: [\"first x\"])\ntrue\nfalse\nfirst x endx\n28\ntrue\n\
         7\n8\n100\ntrue\n3\n55\n3\ncb\n"
    );
}

#[test]
fn classes_extend_others() {
    let high = "levelDefine: high
interface Named:
    fn name(self) -> string

class Animal(Named):
    age: int
    fn name(self) -> string: return 'animal'
    fn sound(self) -> string: return '...'
    fn talk(self): return '{self.name()} says {self.sound()} at {self.age}'

class Dog(Animal):
    fn name(self): return 'dog'
    fn sound(self): return 'woof'

class Puppy(Dog):
    toy: string
    fn sound(self): return super.sound() + ' ' + self.toy
    fn talk(self): return 'puppy: ' + super.talk()

fn hear(a: Animal): return a.talk()
fn kind(a: Animal):
    match a:
        Puppy as p: return 'puppy with {p.toy}'
        Dog: return 'dog'
        else: return 'animal'

all: list[Animal] = [Animal(age: 1), Dog(age: 2), Puppy(age: 3, toy: 'ball')]
for a in all: println('{hear(a)}, {kind(a)}')
println(all)
all[2].age += 1
names: list[Named] = [all[1], Puppy(age: 4, toy: 'rope'), all[2]]
for n in names: println(n.name())
dog: Dog = Puppy(age: 9, toy: 'x')
animal: Animal = dog
println(animal == dog)
x: any = dog
match x:
    Dog as d: println(d.talk())
    else: println('?')
";
    assert_eq!(
        output_without_leaks("classes_extend", high),
        "animal says ... at 1, animal\ndog says woof at 2, dog\n\
         puppy: dog says woof ball at 3, puppy with ball\n\
         [Animal(age: 1), Dog(age: 2), Puppy(age: 3, toy: \"ball\")]\n\
         dog\ndog\ndog\ntrue\npuppy: dog says woof x at 9\n"
    );
    let medium = "levelDefine: medium
import shapes
class Square(shapes.Shape) {
    side: float
    fn float area(self) { return self.side * self.side }
    fn void grow(self) throws { self.side += 1.0; if self.side > 3.0 { throw \"big\" } }
}
fn main() {
    let s = Square(name: 5, side: 2.0)
    let shape: shapes.Shape = s
    try { shape.grow(); println(shape.area()); shape.grow() } catch e { println(e) }
    println(shapes.twice(s))
    println(s.name)
}
";
    let shapes = "levelDefine: medium
public class Shape {
    public name: int
    public fn float area(self) { return 0.0 }
    public fn void grow(self) throws { }
}
public fn float twice(s: Shape) { s.name = 6; return s.area() * 2.0 }
";
    let files = [("t.aion", medium), ("shapes.aion", shapes)];
    let out = with_files("classes_medium", &files, &["run", "t.aion"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "9.0\nbig\n32.0\n6\n");
    let low = "levelDefine: low
class Device {
    base: u32
    data: [u8; 4]
    fn u32 read(self, at: u32) { return self.base + at }
    fn void set(self, v: u8) { self.data[1] = v }
}
class Fast(Device) { fn u32 read(self, at: u32) { return super.read(at) * 2 } }
fn main() {
    let d: Device = Fast(base: 4, data: [0; 4])
    d.set(9)
    d.base += 1
    println(d.read(1)); println(d.data[1]); println(d.data)
}
";
    assert_eq!(
        output_without_leaks("classes_low", low),
        "12\n9\n[0, 9, 0, 0]\n"
    );
}

#[test]
fn mistakes_with_classes_are_explained() {
    let start = "levelDefine: high
class A:
    x: int
    fn f(self) -> int: return self.x
    fn g(self, n): return n
    fn h(self): return super.f()
class B(A):
    y: int
struct S:
    x: int
b = B(x: 1, y: 2)
"
    .replace("    fn h(self): return super.f()\n", "");
    let cases = [
        ("B(y: 1)", "field `x` of `B` has no value"),
        ("a: B = A(x: 1)", "expected `B`, found `A`"),
        ("class C(A):\n    x: int", "`A` already has a field `x`"),
        ("class C(A):\n    f: int", "`A` already has a method `f`"),
        (
            "class C(A):\n    fn x(self): return 1",
            "`A` already has a field `x`",
        ),
        (
            "class C(A):\n    fn f(self) -> string: return 'a'",
            "`f` is `string` here, but `int` in `A`",
        ),
        (
            "class C(A):\n    fn f(self): return 'a'",
            "`f` gives `string`, but `int` in `A`",
        ),
        (
            "class C(A):\n    fn f(self, n: int) -> int: return 1",
            "`f` takes 1, but 0 parameters",
        ),
        (
            "class C(A):\n    fn g(self, n): return n",
            "`g` of `A` cannot be replaced",
        ),
        (
            "class C(A, B):\n    z: int",
            "a class can extend only one other",
        ),
        ("class C(C):\n    z: int", "class `C` extends itself"),
        (
            "class C(D):\n    z: int\nclass D(C):\n    w: int",
            "extends itself",
        ),
        (
            "struct T(A):\n    z: int",
            "a struct cannot extend the class `A`",
        ),
        ("class C(S):\n    z: int", "`S` is not an interface"),
        ("class C[T](A):\n    x: T", "`A` already has a field `x`"),
        ("b.z = 1", "class `B` has no field `z`"),
        ("b.x = 'a'", "expected `int`, found `string`"),
        (
            "class C:\n    z: int\n    fn f(self): return super.f()",
            "`super` is only for methods of a class that extends another",
        ),
        ("println(b < b)", "cannot be applied"),
        ("println(b == S(x: 1))", "cannot be applied to `B` and `S`"),
        ("match b:\n    A: pass\n    else: pass", "is always"),
        (
            "match b:\n    S: pass\n    else: pass",
            "a `B` is never `S`",
        ),
    ];
    for (index, (text, message)) in cases.iter().enumerate() {
        let text = format!("{start}{text}\npass\n");
        let test = format!("classes_{index}");
        let shown = errors_with_files(&test, &[("t.aion", &text)], "t.aion");
        assert!(shown.contains(message), "{text}\n{shown}");
        assert_eq!(shown.matches("error:").count(), 1, "{text}\n{shown}");
    }
}

#[test]
fn methods_can_change_an_object_while_it_is_read() {
    let text = r#"levelDefine: high
class Bag:
    items: list[string]
    name: string
    fn grow(self) -> int:
        self.items = ['new' + self.name, 'other' + self.name]
        self.name = self.name + '!'
        return 1
    fn all(self):
        println(self.items[self.grow()])
        self.items[self.grow()] = self.name + '?'
        self.name += str(self.grow())
        println(self.name)
        self.name, self.items = self.items[0], [self.name]
        println('{self.name} {self.items}')
        for x in self.items: self.items.append(x + 'z')
        println(self.items)
        println(self.items.contains(self.items[self.grow()]))
        println(len(self.items[0:self.grow()]))
        self.items.insert(self.grow(), str(self.grow()))
        println(self.items)
        self.items.remove('1')
        x = self.items.pop() + str(self.grow()) + self.items.pop()
        println(x)
b = Bag(items: ['a', 'b'], name: 'n')
b.all()
enum Maybe[T]:
    Some(value: T)
    None
class Node:
    n: int
    text: string
    next: Maybe[Node]
head = Node(n: 0, text: 'x{1}', next: Maybe.None)
for i in range(200000): head = Node(n: i, text: 'x{i}', next: Maybe.Some(head))
count = 0
node = head
while true:
    count += 1
    match node.next:
        Some(next): node = next
        None: break
println(count)
head.next = Maybe.None
class Tree[T]:
    value: T
    kids: list[Tree[T]]
    fn add(self, value: T) -> Tree[T]:
        kid = Tree(value: value, kids: [])
        self.kids.append(kid)
        return kid
    fn count(self) -> int:
        n = 1
        for kid in self.kids: n += kid.count()
        return n
t = Tree(value: 'r', kids: [])
c = t.add('a').add('b').add('c')
c.value = 'changed'
t.kids[0].kids[0].value += '!'
println(t)
println(t.count())
"#;
    let expected = r#"b
n!!1
newn!! ["n!!1"]
["n!!1", "n!!1z"]
true
1
["newnewn!!!!!", "1", "othernewn!!!!!"]
othernewn!!!!!1othernewn!!!!!!
200001
Tree(value: "r", kids: [Tree(value: "a", kids: [Tree(value: "b!", kids: [Tree(value: "changed", kids: [])])])])
4
"#;
    assert_eq!(output_without_leaks("classes_order", text), expected);
}

#[test]
fn replaced_methods_are_found_at_every_depth() {
    let text = r#"levelDefine: high
class Base:
    n: int
    fn step(self, by: int) -> int:
        if by == 9: raise 'nine'
        return self.n + by
    fn run(self): return self.step(1) + self.step(2)
class Mid(Base):
    fn step(self, by): return super.step(by) * 10
class Leaf(Mid):
    tag: string
    fn step(self, by): 
        if by == 5: raise self.tag
        return super.step(by) + 1
class Other(Base): pass
class Empty: pass
class Loud(Empty):
    fn hi(self): return 'hi'
things: list[Base] = [Base(n: 1), Mid(n: 1), Leaf(n: 1, tag: 't'), Other(n: 2)]
for t in things: println(t.run())
for t in things:
    try: println(t.step(5))
    except e: println(e)
    try: println(t.step(9))
    except e: println(e)
println(Empty())
println([Loud()])
println(Loud().hi())
println(Loud() == Loud())
l = [1, 2]
println({'k': things[2]}['k'].run())
a: any = [things[2]]
println(a)
interface Runs:
    fn run(self) -> int
class R(Base, Runs):
    z: int
r: Runs = R(n: 1, z: 2)
println(r.run())
println(r)
r2 = r
println(r == r2)
println(r == R(n: 1, z: 2))
"#;
    let expected = r#"5
50
52
7
6
nine
60
nine
t
nine
7
nine
Empty
[Loud]
hi
false
52
[Leaf(n: 1, tag: "t")]
5
R(n: 1, z: 2)
true
false
"#;
    assert_eq!(output_without_leaks("classes_depth", text), expected);
}

#[test]
fn an_object_in_itself_cannot_be_written() {
    let text = r#"levelDefine: high
class Node:
    n: int
    others: list[Node]
a = Node(n: 1, others: [])
a.others.append(a)
println(a.others[0].others[0].n)
println(a == a.others[0])
println(a)
"#;
    let message = "stack overflow while writing a value";
    assert_program_panics("classes_cycle", text, "1\ntrue\n", message);
}

#[test]
fn runs_the_shapes_example() {
    let out = aion(&repo_root(), &["run", "examples/shapes.aion"]);
    let expected = "point of 0.0\nwall of 12.0\ndoor of 8.0, open\n";
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
}

#[test]
fn objects_run_their_drop_once_nothing_leads_to_them() {
    let high = r#"levelDefine: high
class Noisy:
    name: string
    fn drop(self): println('drop ' + self.name)
    fn hi(self): return self.name
class Loud(Noisy):
    level: int
    fn drop(self): println('loud {self.level}')
class Quiet(Loud): pass
fn scope():
    a = Noisy(name: 'a')
    b = a
    println('in scope')
    return b.name + '!'
println(scope())
x = Noisy(name: 'x')
x = Noisy(name: 'y')
println('changed')
Noisy(name: 'temporary')
println(Noisy(name: 'read').hi())
all: list[Noisy] = [Loud(name: 'l', level: 1), Quiet(name: 'q', level: 2)]
all.pop()
println('popped')
all.clear()
println('cleared')
fn fail():
    n = Noisy(name: 'failing')
    raise 'broken'
try: fail()
except e: println(e)
class Careful:
    log: list[string]
    fn drop(self):
        try: raise 'inner'
        except e: println('caught ' + e)
        self.log.append('end')
        println(self.log)
fn outer():
    c = Careful(log: ['start'])
    raise 'outer'
try: outer()
except e: println(e)
class Owner:
    kids: map[string, Kid]
    log: list[string]
class Kid:
    name: string
    owner: list[Owner]
    fn drop(self):
        for o in self.owner:
            o.log.append(self.name)
            if o.kids.contains('c') and self.name == 'a': o.kids.remove('c')
            println('{self.name} sees {len(o.kids)}')
o = Owner(kids: {}, log: [])
o.kids['a'] = Kid(name: 'a', owner: [o])
o.kids['b'] = Kid(name: 'b', owner: [])
o.kids['c'] = Kid(name: 'c', owner: [o])
o.kids['d'] = Kid(name: 'd', owner: [])
o.kids.remove('a')
println(o.log)
println(o.kids['b'].name + o.kids['d'].name)
o.kids.clear()
class Box[T]:
    value: T
    fn drop(self): println('box of {self.value}')
fn boxes():
    p = Box(value: 3)
    q = Box(value: Noisy(name: 'inside'))
boxes()
class Chain:
    n: int
    next: list[Chain]
    fn drop(self):
        if self.n % 100000 == 0: println(self.n)
        self.next = []
chain = Chain(n: 0, next: [])
for i in range(1, 200001): chain = Chain(n: i, next: [chain])
chain = Chain(n: 7, next: [])
many: list[Chain] = []
for i in range(1, 200001): many.append(Chain(n: i, next: [Chain(n: 1, next: [])]))
many = []
class Self:
    home: list[Self]
    name: string
    fn leave(self, from: Home):
        from.guest = []
        self.name += '?'
        println('still ' + self.name)
    fn drop(self): println('left ' + self.name)
class Home:
    guest: list[Self]
h = Home(guest: [Self(home: [], name: 'guest')])
h.guest[0].leave(h)
fn pick(n: Noisy) -> int: return 0
words = ['p', 'q']
println(words[pick(Noisy(name: 'index'))])
a: any = Noisy(name: 'any')
a = 1
println('end')
"#;
    let expected = r#"in scope
drop a
a!
drop x
changed
drop temporary
drop read
read
loud 2
drop q
popped
loud 1
drop l
cleared
drop failing
broken
caught inner
["start", "end"]
outer
c sees 2
a sees 2
["a", "c"]
bd
box of Noisy(name: "inside")
drop inside
box of 3
200000
100000
0
200000
100000
still guest?
left guest?
drop index
p
drop any
end
drop y
"#;
    assert_eq!(output_without_leaks("drop_high", high), expected);
    let medium = r#"levelDefine: medium
import std.string
class Base { n: int; fn void drop(self) { println(self.n) } }
class File(Base) {
    public name: string
    fn void drop(self) { println(self.name) }
}
fn int use() { let f = File(n: 3, name: "f"); if f.n == 3 { return f.n * 2 }; return 0 }
fn main() { println(use()); if true { let g = File(n: 4, name: "g") }; println("after") }
"#;
    assert_eq!(
        output_without_leaks("drop_medium", medium),
        "f\n3\n6\ng\n4\nafter\n"
    );
    let low = r#"levelDefine: low
import std.memory
class Buffer {
    at: *u8
    fn void drop(self) { unsafe { memory.free(self.at) }; println("freed") }
}
fn main() {
    unsafe {
        let b: Buffer = Buffer(at: memory.alloc::<u8>(16))
        println("made")
    }
    println("end")
}
"#;
    assert_eq!(output_without_leaks("drop_low", low), "made\nfreed\nend\n");
}

#[test]
fn a_drop_cannot_keep_its_object_or_fail() {
    let kept = r#"levelDefine: high
saved: list[int] = []
class Holder:
    kept: list[Bad]
class Bad:
    where: Holder
    fn drop(self): self.where.kept.append(self)
h = Holder(kept: [])
Bad(where: h)
println('no')
"#;
    let message = "an object was kept by its own `drop`";
    assert_program_panics("drop_kept", kept, "", message);
    let failing = r#"levelDefine: high
class Bad:
    n: int
    fn drop(self):
        raise 'from drop'
Bad(n: 1)
println('no')
"#;
    let out = with_files("drop_fails", &[("t.aion", failing)], &["run", "t.aion"]);
    assert_eq!(stdout(&out), "");
    assert_eq!(stderr(&out), "unhandled error: from drop at t.aion:5:9\n");
}

#[test]
fn mistakes_with_drop_are_explained() {
    let high = [
        (
            "struct S:\n    x: int\n    fn drop(self): pass",
            "only a class can have a `drop`",
        ),
        (
            "class A:\n    x: int\n    fn drop(self, n: int): pass",
            "`drop` takes only `self`",
        ),
        (
            "class A:\n    x: int\n    fn drop(self) -> int: return 1",
            "`drop` cannot give a result",
        ),
        (
            "class A:\n    x: int\n    fn drop(self): return 1",
            "`drop` cannot give a result",
        ),
        (
            "class A[T]:\n    x: T\n    fn drop(self): return self.x\nA(x: 1)\nA(x: 'a')",
            "`drop` cannot give a result",
        ),
        (
            "class A:\n    x: int\n    fn drop(self): pass\nA(x: 1).drop()",
            "`drop` cannot be called",
        ),
        (
            "class A:\n    x: int\n    fn drop(self): pass\nclass B(A):\n    fn drop(self): super.drop()",
            "`drop` cannot be called",
        ),
        (
            "interface I:\n    fn drop(self)",
            "an interface cannot have a `drop`",
        ),
        (
            "class A:\n    x: int\n    fn drop(self): self.y = 1",
            "has no field `y`",
        ),
    ];
    let medium = [
        (
            "class A { x: int; fn void drop(self) throws { } }",
            "`drop` cannot fail",
        ),
        (
            "enum E { A; fn void drop(self) { } }",
            "only a class can have a `drop`",
        ),
    ];
    let high = high.map(|(text, message)| (format!("levelDefine: high\n{text}\npass\n"), message));
    let medium = medium.map(|(text, message)| {
        (
            format!("levelDefine: medium\n{text}\nfn main() {{ }}\n"),
            message,
        )
    });
    for (index, (text, message)) in high.iter().chain(&medium).enumerate() {
        let test = format!("drop_{index}");
        let shown = errors_with_files(&test, &[("t.aion", text)], "t.aion");
        assert!(shown.contains(message), "{text}\n{shown}");
        assert_eq!(shown.matches("error:").count(), 1, "{text}\n{shown}");
    }
}

#[test]
fn the_end_of_a_block_releases_its_variables() {
    let text = r#"levelDefine: medium
import std.string
class File {
    name: string
    fn void drop(self) { println("close " + self.name) }
}
fn void fail(n: int) throws { let f = File(name: "failing"); if n > 0 { throw "bad" } }
fn int early(n: int) {
    for i in 0..5 {
        let f = File(name: "early " + string(i))
        if i == n { return i }
    }
    return 9
}
fn main() {
    if true { let a = File(name: "a"); println(a.name) } else { let b = File(name: "b") }
    println("after if")
    for i in 0..4 {
        let c = File(name: "c" + string(i))
        if i == 1 { continue }
        if i == 2 { let d = File(name: "d"); break }
        println("round " + string(i))
    }
    println("after for")
    var n = 0
    while n < 2 { let e = File(name: "e"); n += 1 }
    println("after while")
    try { let g = File(name: "g"); fail(1); println("no") } catch e { println("caught " + e) }
    println(early(1))
    let files = [File(name: "x"), File(name: "y")]
    for f in files { println(f.name) }
    match n { 2 => { let m = File(name: "m"); try { println("match") } finally { println("finally " + m.name) } }, else => { } }
    var kept = File(name: "kept")
    if true { let h = File(name: "h"); kept = h }
    println("end " + kept.name)
}
"#;
    let expected = r#"a
close a
after if
round 0
close c0
close c1
close d
close c2
after for
close e
close e
after while
close failing
close g
caught bad
close early 0
close early 1
1
x
y
match
finally m
close m
close kept
end h
close h
close y
close x
"#;
    assert_eq!(output_without_leaks("drop_blocks", text), expected);
}

#[test]
fn loops_as_in_c_and_bits_work() {
    let dir = workdir("for_as_in_c");
    std::fs::write(
        dir.join("t.aion"),
        r#"levelDefine: low
import std.string
import std.io
fn i32 twice(n: i32)
fn main() throws {
    var x: i32
    if twice(2) > 3 { x = 1 } else { x = 2 }
    println(x)
    for var i: i32 = 0; i < 10; i++ {
        if i % 2 == 0 { continue }
        if i > 6 { break }
        print(i); print(" ")
    }
    println("")
    for (var a: i32 = 0, b: i32 = 10; a < b; a++, b--) { print(a * b); print(" ") }
    println("")
    var k: u8
    for k = 1; k != 0 && k < 128; k <<= 1 { print(k); print(",") }
    println("")
    println(0xF0 & 0x3C | 1); println(5 ^ 1); println(~5); println(-16 >> 2); println(1 + 2 << 3)
    var bits: u8 = ~0
    bits &= 0x0F; bits |= 0x80; bits ^= 1; bits >>= 1
    println(bits)
    for ;; { break }
    var n: i32 = io.input("? ").parse()
    println(n)
    let m: [i32; 3] = [5, 6, 7]
    for i, v in m { print(i); print("="); print(v); print(" ") }
    println("")
    let a: i32 = 1; let b: i32 = 3
    println(a - -b); println(a<<b); println(a--b)
}
fn i32 twice(n: i32) { return n * 2 }
"#,
    )
    .unwrap();
    std::fs::write(
        dir.join("fib.aion"),
        r#"DefineLevel: low
import std.string
import std.io

fn i128 fibonacci(n: i32);

fn void main()throws{
    var entrada: string = io.input("escolha a posição: ")
    var posicao: i32 = entrada.parse::<i32>()
    println("posição {posicao} da sequencia de fibonnaci: {fibonacci(posicao)}")
}

fn i128 fibonacci(n: i32){
    var cout: i32
    var x: i128 = 0
    var z: i128 = 1

    if (n % 2) == 0{
        for cout = 2; cout != n; cout = cout + 2 {
            x = x + z
            z = x + z
        }
        return z;
    }
    else
    {
        for cout = 1; cout != n; cout = cout + 2 {
            x = x + z
            z = x + z
        }
            return x;
    }
}
"#,
    )
    .unwrap();
    let out = aion_with_input(&dir, &["run", "t.aion"], "42\n");
    let expected = r#"1
1 3 5 
0 9 16 21 24 
1,2,4,8,16,32,64,
49
4
-6
-4
24
71
? 42
0=5 1=6 2=7 
4
8
4
"#;
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
    let out = aion_with_input(&dir, &["run", "fib.aion"], "100\n");
    let shown = stdout(&out);
    assert!(
        shown.ends_with(": 218922995834555169026\n"),
        "{shown}{}",
        stderr(&out)
    );
}

#[test]
fn high_level_files_use_other_levels_and_objects_as_errors() {
    let lo = "levelDefine: low\npublic fn i32 half(x: i32) { return x / 2 }\n";
    let text = r#"levelDefine: high
import lo
ages = {'ana': 3, 'bia': 5}
for name, age in ages: println('{name} {age}')
for name, age in ages.items(): println('{name} {age}')
for i, name in enumerate(['x', 'y']): println('{i} {name}')
x = 9
y = lo.half(x)
println(y + x)
total: int
total = y
println(total | 16)
if 'ana' in ages and 'z' not in ages: println('in')
if 3 in [1, 2]: println('no')
class NotFound:
    what: string
class Deep(NotFound):
    n: int
fn look(n: int):
    if n == 1: raise Deep(what: 'one', n: 1)
    if n == 2: raise NotFound(what: 'two')
    raise 'other'
for n in range(1, 4):
    try: look(n)
    except Deep as d: println('deep {d.n}')
    except NotFound as e: println(e.what)
    except e: println(e)
text = 'hello'
if 'ell' in text: println('text')
raise Deep(what: 'end', n: 2)
"#;
    let out = with_files(
        "levels_mixed",
        &[("t.aion", text), ("lo.aion", lo)],
        &["run", "t.aion"],
    );
    let expected = r#"ana 3
bia 5
ana 3
bia 5
0 x
1 y
13
20
in
deep 1
two
other
text
"#;
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
    let error = "unhandled error: Deep(what: \"end\", n: 2) at t.aion:30:1\n";
    assert_eq!(stderr(&out), error);
    let text = "levelDefine: high\nimport lo\nx = 3000000000\nprintln(lo.half(x))\n";
    let out = with_files(
        "levels_fit",
        &[("t.aion", text), ("lo.aion", lo)],
        &["run", "t.aion"],
    );
    assert!(stderr(&out).contains("panic"), "{}", stderr(&out));
}

#[test]
fn variables_need_a_value_before_they_are_read() {
    let fine = "var x: i32; if 1 < 2 { x = 1 } else { return }; println(x)
    var y: i32; loop { y = 4; break }; println(y)
    var z: i32; let p: *i32 = &z; unsafe { println(*p) }; println(z)
    for i in 0..2 { var s: string; s = \"a\"; println(s) }";
    let text = format!("levelDefine: low\nimport std.string\nfn main() {{ {fine} }}\n");
    assert_eq!(output_without_leaks("declare", &text), "1\n4\n0\n0\na\na\n");
    let cases = [
        ("var x: i32; println(x)", "`x` may not have a value yet"),
        (
            "var x: i32; if 1 < 2 { x = 1 }; println(x)",
            "`x` may not have a value yet",
        ),
        (
            "var x: i32; while 1 < 2 { x = 2 }; println(x)",
            "`x` may not have a value yet",
        ),
        (
            "var x: i32; for ;; { if 1 < 2 { break }; x = 1 }; println(x)",
            "`x` may not have a value yet",
        ),
        (
            "var x: i32; try { f(); x = 1 } catch { }; println(x)",
            "`x` may not have a value yet",
        ),
        (
            "for i in 0..2 { var x: i32; if i == 1 { println(x) }; x = 1 }",
            "`x` may not have a value yet",
        ),
        ("var m: [i32; 2]; m[0] = 1", "`m` may not have a value yet"),
        ("let x: i32", "`x` never gets a value"),
        ("for i = 0; i < 3; i++ { }", "unknown name `i`"),
        ("for let i: i32 = 0; i < 3; i++ { }", "has to change"),
        (
            "println(\"5\".parse())",
            "nothing tells the type to convert to",
        ),
        ("let x: f64 = 1.0 & 2.0", "cannot be applied"),
    ];
    for (index, (body, message)) in cases.iter().enumerate() {
        let text = format!(
            "levelDefine: low\nimport std.string\nfn void f() throws {{ }}\nfn main() {{ {body} }}\n"
        );
        let shown = errors_with_files(&format!("declare_{index}"), &[("t.aion", &text)], "t.aion");
        assert!(shown.contains(message), "{text}\n{shown}");
        assert_eq!(shown.matches("error:").count(), 1, "{text}\n{shown}");
    }
    let text = "levelDefine: low\nfn i32 f(a: i32);\nfn void g();\nfn i32 f(a: u8) { return 1 }\nfn main() { }\n";
    let shown = errors_with_files("prototypes", &[("t.aion", text)], "t.aion");
    assert!(shown.contains("`f` is defined in another way"), "{shown}");
    assert!(shown.contains("nothing defines it"), "{shown}");
}

#[test]
fn values_made_by_choices_and_loops() {
    assert_eq!(
        output_without_leaks(
            "choices_x1",
            r#"levelDefine: high
n = 5
println('big' if n > 3 else 'small', 1 if n > 9 else 2.5)
println(0 <= n < 10, 0 <= n < 5, 1 < 2 < 3 < 3)
println(2 ** 10, 2 ** 3 ** 2, -2 ** 2, 2.0 ** 0.5, n ** 2)
println([x * x for x in range(5) if x % 2], [x + y for x in [1, 2] for y in [10, 20]])
println({name: len(name) for name in ['ana', 'jo']})
println([c for c in 'ação'], len('ação'), 'ação'[-1], 'ação'[1:3], 'ação'[::-1])
println([1, 2, 3, 4, 5][::2], [1, 2, 3, 4, 5][1:4][::-1], [1, 2, 3][::9223372036854775807])
println(min(3, 1, 2), max([1.5, 2.5]), min('b', 'a'), sum(x for x in range(4)), abs(-3), abs(-2.5))
println(sorted(['b', 'a']), reversed([1, 2]), round(2.5), round(3.14159, 2), round(7), round(-1.6))
println(ord('é'), chr(233), chr(128512), ord('a') < ord('b'), 'a' < 'b' <= 'b')
println([0] * 3, 'ab' * 2, 2 * [1, 2], '-' * 0, 'x'.repeat(3))
println(list('abc'), list(range(3)), list({'k': 1}))
if 'a' and [1] and n: println('truth')
for a, b in zip([1, 2, 3], 'xy'): print(a, b, '')
println('')
for i, c in enumerate('hi'): print('{i}{c} ')
println('')
x = 1.5
println(x * n, n < x, n + 0.5)
grid = [[0] * 2 for _ in range(2)]
grid[0][1] = 7
println(grid)
x = 9
println([x for x in 1..=3], x)
"#
        ),
        r#"big 2.5
true false false
1024 512 -4 1.4142135623730951 25
[1, 9] [11, 21, 12, 22]
{"ana": 3, "jo": 2}
["a", "ç", "ã", "o"] 4 o çã oãça
[1, 3, 5] [4, 3, 2] [1]
1 2.5 a 6 3 2.5
["a", "b"] [2, 1] 2 3.14 7 -2
233 é 😀 true true
[0, 0, 0] abab [1, 2, 1, 2]  xxx
["a", "b", "c"] [0, 1, 2] ["k"]
truth
1 x 2 y 
0h 1i 
7.5 false 5.5
[[0, 7], [0, 0]]
[1, 2, 3] 9.0
"#
    );
    assert_eq!(
        output_without_leaks(
            "choices_x2",
            r#"levelDefine: medium
import std.string
fn main() {
    let items = [3, 1, 2]
    let best = items[0] if items[0] > items[1] else items[1]
    println(best)
    println([x * 2 for x in items if x > 1])
    println([i for i in 0..3])
    println("abc"[1])
    println(len("olá"))
    println("b" > "a")
    println(2 ** 5)
    for c in "ab" { println(c) }
    println("ação"[1..3])
    println(string.code("A"))
}
"#
        ),
        r#"3
[6, 4]
[0, 1, 2]
b
3
true
32
a
b
çã
65
"#
    );
    for (index, (line, message)) in [
        ("println('abc'[3])", "panic: index out of range at"),
        ("println(2 ** -1)", "to a negative power"),
        ("println(3 ** 50)", "panic: integer overflow"),
        (
            "x: list[int] = []; println(max(x))",
            "`max` needs at least one value",
        ),
        ("println(chr(-1))", "no character has this number"),
        ("println([1, 2][::0])", "cannot go on by 0"),
        (
            "println(max(['a'], ['b']))",
            "`max` takes a list of numbers, strings or tuples of them",
        ),
        (
            "println(sum(['a']))",
            "`sum` takes a list of numbers, found `list[string]`",
        ),
        ("x = 5 if true", "expected `else`"),
        ("println([1][1:2:-1])", "takes the whole list"),
        ("x = range(3)", "`range` is only for a `for`"),
        ("println([y for x in [1]])", "unknown name `y`"),
        ("println([x for x in [1]]); println(x)", "unknown name `x`"),
        ("import std.builtins", "has no module `std.builtins`"),
    ]
    .into_iter()
    .enumerate()
    {
        let text = format!("levelDefine: high\n{line}\n");
        let out = with_files(
            &format!("choices_{index}"),
            &[("t.aion", &text)],
            &["run", "t.aion"],
        );
        assert!(stderr(&out).contains(message), "{line}: {}", stderr(&out));
    }
}

#[test]
fn functions_share_the_variables_outside_them() {
    assert_eq!(
        output_without_leaks(
            "shared_high",
            r#"levelDefine: high

count = 0
memo: map[int, int] = {}
names = ["a"]
title = "T"

class Thing:
    name: string

    fn drop(self):
        println("drop", self.name)

thing = Thing(name: "global")

fn fib(n):
    if n < 2: return n
    if n in memo: return memo[n]
    memo[n] = fib(n - 1) + fib(n - 2)
    return memo[n]

fn next():
    global count
    count += 1
    return count

fn local():
    count = 100
    return count

fn grow(word):
    global title
    names.append(word)
    title += word
    return title

fn reset():
    global title, names, thing
    title = "new"
    names = []
    thing = Thing(name: "second")
    return "!"

fn show():
    for name in names:
        reset()
        print(name, "")
    println(title, len(names), thing.name)

println(fib(80), len(memo))
println(next(), next(), local(), count)
println(grow("b"), grow("c"), names)
title += reset()
println(title)
names = ["x", "y"]
show()
if count == 2:
    count = 7
println(next())
total = next() * 2
println(total)
"#
        ),
        r#"23416728348467685 79
1 2 100 2
Tb Tbc ["a", "b", "c"]
drop global
Tbc!
drop second
x drop second
y new 0 second
8
18
drop second
"#
    );
    let files = [
        (
            "t.aion",
            r#"levelDefine: medium

import std.string
import limits
import config

let limit = 3
var calls = 0
var log: list[string] = []
let start = limits.double(limit)

fn int hit(name: string) {
    calls += 1
    log.append(name)
    let limit = 50
    return calls + limit
}

fn main() {
    println(hit("a"))
    println(hit("b"))
    println(log)
    println(limit)
    println(start)
    println(config.greeting("you"))
    for calls in 0..2 { print(calls); }
    println(calls)
}
"#,
        ),
        (
            "limits.aion",
            r#"levelDefine: medium

var uses = 10

public fn int double(x: int) {
    uses += 1
    return x * 2 + uses
}
"#,
        ),
        (
            "config.aion",
            r#"levelDefine: high

import limits
word = "hello"
base = limits.double(1)

public fn greeting(name: string):
    return "{word} {name} {base}"
"#,
        ),
    ];
    let out = with_files("shared_medium", &files, &["run", "t.aion"]);
    assert_eq!(
        stdout(&out),
        r#"51
52
["a", "b"]
3
18
hello you 13
012
"#,
        "{}",
        stderr(&out)
    );
    let text = "levelDefine: high\nglobal = 3\nglobal += 1\nprintln(global)\n\
        alive = 0\nclass A:\n    n: int\n    fn drop(self):\n        global alive\n        \
        alive -= 1\n        println(alive)\nfn make():\n    global alive\n    alive += 1\n    \
        return A(n: 1)\na = make()\nb = make()\n";
    assert_eq!(output_without_leaks("shared_drop", text), "4\n1\n0\n");
    let cases = [
        (
            "high",
            "n = 1\nfn f():\n    n += 1\nf()",
            "to use the one outside, write `global n` first",
        ),
        (
            "high",
            "n = 1\nfn f():\n    println(n)\n    n = 2\nf()",
            "unknown name `n`",
        ),
        (
            "high",
            "fn f():\n    return names[0]\nprintln(f())\nnames = [1]",
            "`f` uses `names`, which has no value here yet",
        ),
        (
            "high",
            "fn f(): return g()\nfn g(): return x\nif true:\n    f()\nx = 1",
            "`f` uses `x`, which has no value here yet",
        ),
        (
            "high",
            "fn f(): return x + 1\nx = f()",
            "the type of `x` depends on itself",
        ),
        (
            "high",
            "if true:\n    x = 1\nfn f(): return x\nprintln(f())",
            "if it gets its first value outside of blocks",
        ),
        ("high", "x = 1\nglobal x", "`global` is only for functions"),
        (
            "high",
            "fn f():\n    global y\n    y = 1\nf()",
            "there is no variable `y` outside functions",
        ),
        (
            "high",
            "x = 1\nfn f(x):\n    global x\nf(2)",
            "`x` is also a parameter of this function",
        ),
        (
            "high",
            "x = 1\nfn f():\n    global x\n    x = \"a\"\nf()",
            "expected `int`, found `string`",
        ),
        (
            "high",
            "log = [1]\nclass A:\n    n: int\n    fn drop(self): println(len(log))\na = A(n: 1)",
            "`drop` uses `log`, which may be gone by then",
        ),
        (
            "medium",
            "let a = 1\nfn main() { a = 2 }",
            "`a` is declared with `let` and cannot change",
        ),
        (
            "medium",
            "var a: int\nfn main() { }",
            "`a` needs a first value",
        ),
        (
            "low",
            "var a: i32\nfn main() { }",
            "`a` needs a first value",
        ),
        (
            "medium",
            "let a = f()\nlet b = 2\nfn int f() { return b; }\nfn main() { }",
            "`f` uses `b`, which has no value here yet",
        ),
        (
            "medium",
            "let a = 1\nlet a = 2\nfn main() { }",
            "`a` is already declared",
        ),
        (
            "medium",
            "fn int f() throws { throw \"bad\"; }\nlet a = f()\nfn main() { }",
            "call it in a function that handles the error",
        ),
    ];
    for (index, (level, text, message)) in cases.into_iter().enumerate() {
        let text = format!("levelDefine: {level}\n{text}\n");
        let test = format!("shared_{index}");
        let out = with_files(&test, &[("t.aion", &text)], &["check", "t.aion"]);
        assert!(stderr(&out).contains(message), "{text}\n{}", stderr(&out));
    }
}

#[test]
fn objects_can_be_left_out_with_null() {
    assert_eq!(
        output_without_leaks(
            "null_h",
            r#"levelDefine: high

class Node:
    value: int
    next: Node?

class Stack:
    top: Node?
    size: int

    fn push(self, value: int):
        self.top = Node(value: value, next: self.top)
        self.size += 1

    fn pop(self):
        first = self.top
        if first == null:
            raise "the stack is empty"
        self.top = first.next
        self.size -= 1
        return first.value

class Tree:
    root: Branch?

    fn insert(self, key: int):
        self.root = grow(self.root, key)

class Branch:
    key: int
    left: Branch?
    right: Branch?

fn grow(branch: Branch?, key: int) -> Branch:
    if branch == null:
        return Branch(key: key)
    if key < branch.key:
        branch.left = grow(branch.left, key)
    elif key > branch.key:
        branch.right = grow(branch.right, key)
    return branch

fn height(branch: Branch?) -> int:
    if not branch: return 0
    return 1 + max(height(branch.left), height(branch.right))

fn walk(branch: Branch?, found: list[int]):
    if branch:
        found = walk(branch.left, found)
        found.append(branch.key)
        found = walk(branch.right, found)
    return found

fn find(branch: Branch?, key: int):
    while branch != null:
        if key == branch.key: return branch
        branch = branch.left if key < branch.key else branch.right
    return null

stack = Stack(size: 0)
for i in range(4): stack.push(i * i)
println(stack.pop(), stack.pop(), stack.size)
println(stack.top)
tree = Tree()
for key in [50, 30, 70, 20, 40, 60, 80, 30]: tree.insert(key)
println(walk(tree.root, []), height(tree.root))
println(find(tree.root, 60), find(tree.root, 65))
println(find(tree.root, 65) == null, find(tree.root, 40) != null, tree.root == find(tree.root, 50))
nodes: list[Node?] = [null] * 3
nodes[1] = Node(value: 7)
println(nodes, nodes == [null, nodes[1], null])
last: Node? = null
println(last, "{last}")
try:
    println(stack.pop(), stack.pop(), stack.pop())
except e:
    println(e)
"#
        ),
        r#"9 4 2
Node(value: 1, next: Node(value: 0, next: null))
[20, 30, 40, 50, 60, 70, 80] 3
Branch(key: 60, left: null, right: null) null
true true true
[null, Node(value: 7, next: null), null] true
null null
the stack is empty
"#
    );
    assert_eq!(
        output_without_leaks(
            "null_m",
            r#"levelDefine: medium
import std.string

class Animal {
    name: string
    fn string speak(self) { return "..."; }
}
class Dog(Animal) {
    friend: Animal?
    fn string speak(self) { return "woof"; }
}
fn Animal? pick(n: int) {
    if n == 0 { return null; }
    if n == 1 { return Animal(name: "cat"); }
    return Dog(name: "rex")
}
fn main() {
    for i in 0..3 {
        let found = pick(i)
        if found == null { println("none") } else { println("{found.name} {found.speak()}") }
    }
    let dog = Dog(name: "bo", friend: pick(1))
    println(dog)
    let same: Animal? = dog
    println(same == dog)
    println(dog == dog.friend)
    let whole: Animal = same
    println(whole.speak())
    var map: map[string, Animal?] = {"a": null, "b": dog}
    println(map["b"].speak())
}
"#
        ),
        r#"none
cat ...
rex woof
Dog(name: "bo", friend: Animal(name: "cat"))
true
false
woof
woof
"#
    );
    assert_eq!(
        output_without_leaks(
            "null_found",
            r#"levelDefine: high
class N:
    v: int
    next: N?
x = null
if x == null: x = N(v: 3)
while x:
    print(x.v, "")
    x = x.next
println(x)
fn last(n: N):
    here = n
    while here.next: here = here.next
    return here
fn g(n: N):
    if n.v > 1: return n.next
    return n
fn h(x):
    if x == 1: return N(v: x)
    return null
println(last(N(v: 1, next: N(v: 2))), g(N(v: 2)), g(N(v: 1)), h(1), h(2))
"#
        ),
        r#"3 null
N(v: 2, next: null) null N(v: 1, next: null) N(v: 1, next: null) null
"#
    );
    let class = "levelDefine: high\nclass N:\n    v: int\n    next: N?\n";
    for (index, (text, message)) in [
        ("x: int? = null", "`int` cannot be `null`"),
        ("x: N = null", "a `N` cannot be `null`"),
        (
            "fn f(n: N): return n.v\nf(null)",
            "write its type as `N?` to allow that",
        ),
        ("x = null", "nothing tells the type of this `null`"),
        (
            "fn f(): return null\nprintln(f())",
            "nothing tells the type of this `null`",
        ),
        (
            "fn f(n: N): return n.v\nx: N? = null\nprintln(f(x))",
            "panic: the object is `null` at t.aion:8:11",
        ),
        (
            "x: N? = null\nx.v = 3",
            "panic: the object is `null` at t.aion:7:1",
        ),
        (
            "x: N? = null\nprintln(x.next.v)",
            "panic: the object is `null` at t.aion:7:",
        ),
        ("x: N? = null\ny: any = x", "panic: the object is `null`"),
        (
            "x: N = N(v: 1)\ny: N? = null\nx = y",
            "panic: the object is `null` at t.aion:8:5",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let text = format!("{class}# Its use\n{text}\n");
        let out = with_files(
            &format!("null_{index}"),
            &[("t.aion", &text)],
            &["run", "t.aion"],
        );
        assert!(stderr(&out).contains(message), "{text}\n{}", stderr(&out));
    }
}

#[test]
fn classes_have_constructors_access_and_abstract_methods() {
    assert_eq!(
        output_without_leaks(
            "objects_high",
            r#"levelDefine: high

class Account:
    const LIMIT = 1000
    const NAMES: list[string] = ["a", "b"]
    private balance: float = 0
    protected log: list[string] = []
    owner: string

    fn init(self, owner, first: float = 5):
        self.owner = owner
        self.deposit(first)

    fn deposit(self, amount: float):
        if amount > Account.LIMIT: raise "too much for {self.owner}"
        self.balance += amount
        self.log.append("+{amount}")

    fn total(self): return self.balance

    fn open(owner):
        return Account(owner)

    private fn secret(self): return 42
    fn ask(self): return self.secret()

class Savings(Account):
    rate: float
    history: list[int] = []

    fn init(self, owner: string, rate: float):
        self.rate = rate
        super.init(owner, 100)

    fn grow(self):
        self.deposit(self.total() * self.rate)
        self.log.append("grown")
        return self.log

class Plain(Account):
    note: string = "none"

abstract class Shape:
    name: string = "shape"
    abstract fn area(self) -> float
    protected abstract fn sides(self) -> int
    fn show(self): return "{self.name}: {self.area()} with {self.sides()} sides"
    fn unit(): return Square(1)

class Square(Shape):
    side: float
    fn init(self, side: float):
        self.side = side
        self.name = "square"
    fn area(self): return self.side ** 2
    protected fn sides(self): return 4

class Circle(Shape):
    radius: float
    fn area(self): return 3 * self.radius * self.radius
    protected fn sides(self): return 0

class Box[T]:
    items: list[T] = []
    last: T
    fn init(self, first: T):
        self.last = first
        self.items.append(first)
    fn add(self, item: T):
        self.items.append(item)
        self.last = item
    fn of(a: T, b: T) -> Box[T]:
        box = Box(a)
        box.add(b)
        return box

enum Level:
    Low
    High
    const COUNT = 2
    fn parse(text: string) -> Level:
        return Level.High if text == "high" else Level.Low

struct Point:
    x: int
    y: int = 0
    fn origin() -> Point: return Point(x: 0)

a = Account("ana")
b = Account.open("bia")
b.deposit(20.5)
println(a.total(), b.total(), a.ask())
s = Savings("caio", 0.5)
println(s.grow(), s.total(), s.owner)
println(Plain("dora").note, Plain("eva", 1).total())
println(Account.LIMIT, Savings.LIMIT, Account.NAMES, Savings.open("x").owner)
shapes: list[Shape] = [Square(3), Circle(radius: 2), Shape.unit()]
for shape in shapes: println(shape.show())
box = Box("a")
box.add("b")
println(box.items, box.last, Box(3).last, Box.of(1, 2).items, Box[float](1).last)
println(Level.parse("high"), Level.COUNT, Point.origin(), Point(x: 1, y: 2))
try:
    a.deposit(5000)
except e:
    println(e)
println(a)
"#
        ),
        r#"5.0 25.5 42
["+100.0", "+50.0", "grown"] 150.0 caio
none 1.0
1000 1000 ["a", "b"] x
square: 9.0 with 4 sides
shape: 12.0 with 0 sides
square: 1.0 with 4 sides
["a", "b"] b 3 [1, 2] 1.0
High 2 Point(x: 0, y: 0) Point(x: 1, y: 2)
too much for ana
Account(balance: 5.0, log: ["+5.0"], owner: "ana")
"#
    );
    assert_eq!(
        output_without_leaks(
            "objects_fail",
            r#"levelDefine: medium
import std.string

class Base {
    name: string
    fn init(self, name: string, fails: bool) throws {
        self.name = name
        println("open {name}")
        if fails { throw "base failed" }
    }
    fn drop(self) { println("close {self.name}") }
}
class Part {
    id: int
    fn drop(self) { println("part {self.id} gone") }
}
class Child(Base) {
    part: Part
    size: int
    fn init(self, fails_first: bool, fails_last: bool) throws {
        self.part = Part(id: 7)
        super.init("child", fails_first)
        if fails_last { throw "child failed" }
        self.size = 3
    }
    fn drop(self) { println("child of size {self.size} ends") }
}
struct Vector {
    const ZERO: int = 0
    x: int = 1
    y: int = 2
    fn Vector unit() { return Vector() }
    fn int sum(self) { return self.x + self.y + Vector.ZERO }
}
fn void attempt(a: bool, b: bool) {
    try {
        let child = Child(a, b)
        println("made {child.size}")
    } catch error { println("caught {error}") }
}
fn main() {
    attempt(false, false)
    attempt(false, true)
    attempt(true, false)
    println(Vector.unit().sum() + Vector(x: 10).sum())
    var one: Part? = Part(id: 1)
    one = null
    println("end")
}
"#
        ),
        r#"open child
made 3
child of size 3 ends
close child
part 7 gone
open child
close child
part 7 gone
caught child failed
open child
part 7 gone
caught base failed
15
part 1 gone
end
"#
    );
    assert_eq!(
        output_without_leaks(
            "objects_low",
            r#"levelDefine: low
class C {
    x: i32
    protected y: i32 = 1
    const M: i32 = 4
    fn init(self, x: i32) { self.x = x + C.M; }
    fn void hi(self) { println(self.x + self.y); }
    fn C make() { return C(2); }
}
fn main() {
    let c: C = C.make();
    c.hi();
}
"#
        ),
        "7\n"
    );
    let out = aion(&repo_root(), &["run", "examples/bank_accounts.aion"]);
    assert!(
        stdout(&out).ends_with("Ana has only 149.0\n"),
        "{}",
        stderr(&out)
    );
}

#[test]
fn mistakes_with_the_members_of_classes_are_explained() {
    for (index, (text, message)) in [
        (
            "class C:\n    x: int\n    fn init(self): pass\nC()\n",
            "`init` can end without a value for `x` of `C`",
        ),
        (
            "class C:\n    x: int\n    fn init(self, a: int):\n        if a > 1: self.x = 1\nC(1)\n",
            "`init` can end without a value for `x` of `C`",
        ),
        (
            "class C:\n    x: int\n    fn init(self):\n        println(self.x)\n        self.x = 1\nC()\n",
            "`x` of `C` may not have a value yet",
        ),
        (
            "class C:\n    x: int\n    fn init(self):\n        self.go()\n        self.x = 1\n    fn go(self): pass\nC()\n",
            "`x` of `C` may not have a value yet",
        ),
        (
            "class C:\n    x: int\n    fn init(self): self.x = 1\nclass D(C):\n    fn init(self): self.x = 2\nD()\n",
            "this has to call `super.init(...)`, as `C` has an `init`",
        ),
        (
            "class C:\n    x: int\n    fn init(self): self.x = 1\nclass D(C):\n    fn init(self):\n        println(self)\n        super.init()\nD()\n",
            "`self` is used before `super.init(...)` made its part",
        ),
        (
            "class C:\n    x: int\n    fn init(self): self.x = 1\nclass D(C):\n    y: int\nD()\n",
            "`D` needs an `init`, as that of `C` gives `y` no value",
        ),
        (
            "class C:\n    x: int\n    fn init(self): self.x = 1\nC().init()\n",
            "`init` cannot be called on an object",
        ),
        (
            "class C:\n    x: int\n    fn init(self, x: int): self.x = x\nC(x: 1)\n",
            "write `C(x)`",
        ),
        (
            "class C:\n    x: int\n    fn init(self, x: int): self.x = x\nC()\nC(1, 2)\n",
            "`C` takes 1 argument, but 2 were given",
        ),
        (
            "class C:\n    x: int\n    fn init(self):\n        self.x = 1\n        return 5\nC()\n",
            "function `init` does not return a value",
        ),
        (
            "struct C:\n    x: int\n    fn init(self): pass\nprintln(C(x: 1))\n",
            "only a class can have an `init`",
        ),
        (
            "class C:\n    x: int = 0\nclass D(C):\n    fn init(self): super.init()\nD()\n",
            "`C` has no `init` to call",
        ),
        (
            "class C:\n    x: int = 0\n    fn init(self): pass\nclass D(C):\n    fn f(self): super.init()\nD().f()\n",
            "only an `init` can call `super.init(...)`",
        ),
        (
            "abstract class A:\n    abstract fn f(self) -> int\nA()\n",
            "`A` is abstract, so it has no objects of its own",
        ),
        (
            "abstract class A:\n    abstract fn f(self) -> int\nclass B(A):\n    x: int = 0\nB()\n",
            "`B` has no method `f`, which `A` leaves to it",
        ),
        (
            "abstract class A:\n    abstract fn f(self): pass\n",
            "an `abstract` method has no body",
        ),
        (
            "class A:\n    abstract fn f(self)\n",
            "only an `abstract class` can have `abstract` methods",
        ),
        (
            "abstract class A:\n    abstract fn f(self) -> int\nclass B(A):\n    fn f(self): return super.f()\nB().f()\n",
            "`f` of `A` is abstract, so it has nothing to run",
        ),
        (
            "abstract struct A:\n    x: int\n",
            "only a class, or a method of one, can be `abstract`",
        ),
        (
            "abstract class A:\n    abstract fn f(self, x)\n",
            "the parameters of an `abstract` method need a type",
        ),
        (
            "class C:\n    private x: int = 1\nprintln(C().x)\n",
            "field `x` of `C` is private",
        ),
        (
            "class C:\n    x: int = 1\n    private fn f(self): pass\nC().f()\n",
            "method `f` of `C` is private",
        ),
        (
            "class C:\n    private x: int = 1\nclass D(C):\n    fn f(self): return self.x\nD().f()\n",
            "field `x` of `D` is private",
        ),
        (
            "class C:\n    protected x: int = 1\nprintln(C().x)\n",
            "field `x` of `C` is protected",
        ),
        (
            "struct C:\n    protected x: int\n",
            "only what is in a class can be `protected`",
        ),
        (
            "class C:\n    private fn f(self): pass\nclass D(C):\n    fn f(self): pass\nD()\n",
            "`f` of `C` is private, so it cannot be replaced",
        ),
        (
            "class C:\n    fn f(self): pass\nclass D(C):\n    private fn f(self): pass\nD()\n",
            "`f` is private here, but not in `C`",
        ),
        (
            "class C:\n    x: int\n    private fn init(self): self.x = 1\nC()\n",
            "as its `init` is private",
        ),
        (
            "class C:\n    fn make(): return 1\n    const M = 3\n    fn g(self): return self.make() + self.M\nC().g()\n",
            "call it as `C.make(...)`",
        ),
        (
            "class C:\n    fn g(self): pass\nC.g()\nC.nope()\nC.g\n",
            "class `C` has no function or constant `nope`",
        ),
        (
            "fn f(): return 1\nclass C:\n    const M = f()\n    const M = 2\n    x: int = f()\n    y: int = \"a\"\nC()\n",
            "a constant has to be a plain value",
        ),
        (
            "const M = 1\n",
            "`const` is for the constants of a type",
        ),
        (
            "class Box[T]:\n    items: list[T] = []\n    fn empty() -> Box[T]: return Box[T]()\nprintln(Box[int].empty(), Box[string].empty().items)\nBox.empty()\n",
            "write it, as in `Box[int].empty`",
        ),
        (
            "class C:\n    x: int\n    fn init(self):\n        self.x = 1\n        self.go()\n    fn go(self): pass\nclass D(C):\n    y: int\n    fn init(self):\n        super.init()\n        self.y = 2\nD()\n",
            "the `init` of `C` uses the whole object, but `y` has no value yet",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let text = format!("levelDefine: high\n{text}");
        let out = with_files(&format!("members_{index}"), &[("t.aion", &text)], &["run", "t.aion"]);
        assert!(stderr(&out).contains(message), "{text}\n{}", stderr(&out));
    }
    let library = "levelDefine: high
public class C:
    x: int = 1
    public y: int = 2
    public const K = 9
public class D:
    x: int
    fn init(self, x: int): self.x = x
    public fn make(): return D(1)
";
    let main = "levelDefine: high
import lib
println(lib.C().y, lib.C.K, lib.D.make())
";
    let files = [("t.aion", main), ("lib.aion", library)];
    let out = with_files("members_public", &files, &["run", "t.aion"]);
    assert_eq!(stdout(&out), "2 9 D(x: 1)\n", "{}", stderr(&out));
    for (index, (text, message)) in [
        ("println(lib.C(x: 3))", "field `x` of `lib.C` is not public"),
        ("println(lib.C().x)", "field `x` of `lib.C` is not public"),
        (
            "println(lib.D(1))",
            "`lib.D` cannot be created here, as its `init` is not public",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let text = format!("levelDefine: high\nimport lib\n{text}\n");
        let files = [("t.aion", text.as_str()), ("lib.aion", library)];
        let out = with_files(&format!("members_lib_{index}"), &files, &["run", "t.aion"]);
        assert!(stderr(&out).contains(message), "{text}\n{}", stderr(&out));
    }
}

#[test]
fn tuples_hold_several_values() {
    assert_eq!(
        output_without_leaks(
            "tuples_high",
            r#"levelDefine: high
fn divide(a: int, b: int): return a // b, a % b
fn named(x: int) -> (string, list[int]): return "n{x}", [x, x + 1]
q, r = divide(17, 5)
println(q, r)
both = divide(9, 2)
println(both, both[0], both[-1], both == (4, 1), both < (4, 2), (1, "b") >= (1, "a"))
name, items = named(3)
println(name, items)
pairs = [(3, "c"), (1, "z"), (1, "a")]
pairs.sort()
println(pairs)
println(sorted([(2.5, 1), (0.5, 9)]), min(pairs), max((1, 2), (0, 5)))
for n, text in pairs: println(n, text)
for (n, text) in pairs[:1]: println(n, text)
for i, (n, text) in enumerate(pairs): println(i, n, text)
for a, b, c in [(1, 2, 3), (4, 5, 6)]: println(a + b + c)
ages = {"bia": 3, "ana": 7}
println(ages.items(), sorted(ages.items()))
println(enumerate(["x", "y"]), zip([1, 2, 3], "ab"))
println({k: v for k, v in pairs}, [n * 2 for n, t in pairs])
fn swap[A, B](p: (A, B)): return p[1], p[0]
println(swap((1, "one")), swap(("k", [1.5])))
empty: list[(int, string)] = []
empty.append((1, "q"))
println(empty)
x: (float, float) = (1, 2)
println(x)
nested = ((1, 2), ["a"])
p, l = nested
println(p[1], l)
low, high = 0, 10
low, high = high, low
println(low, high)
t = 1, 2, 3
println(t, len([t, t]))
class Holder:
    at: (int, int) = (0, 0)
    fn init(self): self.at = 4, 5
h = Holder()
h.at[0] = 9
println(h, h.at[0])
h.at, q = (7, 7), 1
println(h.at, q)
println([5, 6, 5].index(6), [5, 6, 5].count(5))
try: println([1].index(2))
except e: println(e)
"#
        ),
        r#"3 2
(4, 1) 4 1 true true true
n3 [3, 4]
[(1, "a"), (1, "z"), (3, "c")]
[(0.5, 9), (2.5, 1)] (1, "a") (1, 2)
1 a
1 z
3 c
1 a
0 1 a
1 1 z
2 3 c
6
15
[("bia", 3), ("ana", 7)] [("ana", 7), ("bia", 3)]
[(0, "x"), (1, "y")] [(1, "a"), (2, "b")]
{1: "z", 3: "c"} [2, 2, 6]
("one", 1) ([1.5], "k")
[(1, "q")]
(1.0, 2.0)
2 ["a"]
10 0
(1, 2, 3) 2
Holder(at: (9, 5)) 9
(7, 7) 1
1 2
the list does not have this value
"#
    );
    assert_eq!(
        output_without_leaks(
            "tuples_medium",
            r#"levelDefine: medium
import std.string
fn (int, string) both(n: int) throws {
    if n > 5 { throw "too big" }
    return (n, "v{n}")
}
struct Grid { size: (int, int) }
fn main() {
    try {
        let (n, text) = both(2)
        println("{n} {text}")
        var (a, b: string) = both(3)
        a += 1
        println("{a} {b}")
        let (x, y) = both(9)
        println(x)
    } catch error { println(error) }
    var a = 1
    var b = "s"
    try { a, b = both(4) } catch { }
    println("{a} {b}")
    let g = Grid(size: (2, 3))
    println(g.size[0] * g.size[1])
    println(g)
    for i, pair in [(1, "a"), (2, "b")] { println("{i} {pair}") }
    for (n, t) in [(1, "a"), (2, "b")] { println("{n}{t}") }
    var all = [(2, "b"), (2, "a"), (1, "z")]
    all.sort()
    println(all)
    println((1, 2) < (1, 3) && (2.0, "a") > (1.0, "b"))
}
"#
        ),
        r#"2 v2
4 v3
too big
4 v4
6
Grid(size: (2, 3))
0 (1, "a")
1 (2, "b")
1a
2b
[(1, "z"), (2, "a"), (2, "b")]
true
"#
    );
    assert_eq!(
        output_without_leaks(
            "tuples_low",
            r#"levelDefine: low
fn (i32, bool) half(n: i32) { return (n / 2, n % 2 == 0); }
fn main() {
    let (value: i32, even: bool) = half(9);
    println(value); println(even);
    let t: (u8, i64) = (1, 2);
    println(t[1]);
    for (a, b) in [(1, 2), (3, 4)] { println(a + b); }
    var pair: (i32, i32) = (1, 2);
    pair[1] = 7;
    println(pair);
}
"#
        ),
        r#"4
false
2
3
7
(1, 7)
"#
    );
}

#[test]
fn mistakes_with_tuples_are_explained() {
    for (index, (text, message)) in [
        (
            "levelDefine: high\nfn f(): return 1, 2\na, b, c = f()\n",
            "expected a tuple of 3 values, found `(int, int)`",
        ),
        (
            "levelDefine: high\na, b = [1, 2]\n",
            "expected a tuple of 2 values, found `list[int]`",
        ),
        (
            "levelDefine: high\nt = (1, 2)\nprintln(t[2])\n",
            "`(int, int)` has only 2 values",
        ),
        (
            "levelDefine: high\nt = (1, 2)\nprintln(t[-3])\n",
            "`(int, int)` has only 2 values",
        ),
        (
            "levelDefine: high\nt = (1, 2)\ni = 0\nprintln(t[i])\n",
            "has to be a plain number",
        ),
        (
            "levelDefine: high\nt = (1, 2)\nprintln(t.x)\n",
            "its values are `[0]`, `[1]` and so on",
        ),
        (
            "levelDefine: high\nt = (1,)\n",
            "a tuple has from 2 to 16 values",
        ),
        (
            "levelDefine: high\nt: (int, int) = (1, 2, 3)\n",
            "expected `(int, int)`, found `(int, int, int)`",
        ),
        (
            "levelDefine: high\nx = [(1, true)]\nx.sort()\n",
            "cannot sort values of type `(int, bool)`",
        ),
        (
            "levelDefine: high\nprintln((1, [2]) < (1, [3]))\n",
            "operator `<` cannot be applied",
        ),
        (
            "levelDefine: low\nfn main() { let (a, b: i32) = (1, 2); }\n",
            "write it, as in `a: i32`",
        ),
        (
            "levelDefine: medium\nfn main() { for a, b, c in [(1, 2, 3)] { } }\n",
            "write `for (a, b, c) in items`",
        ),
        (
            "levelDefine: medium\nfn main() {\n    var a = 1\n    var b = 2\n    a, b = b, a\n}\n",
            "only in high-level files",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let out = with_files(
            &format!("tuples_{index}"),
            &[("t.aion", text)],
            &["run", "t.aion"],
        );
        assert!(stderr(&out).contains(message), "{text}\n{}", stderr(&out));
    }
}

/// Each program of `examples/algorithms` writes what is in the folder `expected`.
#[test]
fn algorithms_give_the_right_answers() {
    let folder = repo_root().join("examples/algorithms");
    let mut count = 0;
    for entry in fs::read_dir(&folder).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|extension| extension != "aion") {
            continue;
        }
        let name = path.file_stem().unwrap().to_str().unwrap();
        let wanted = fs::read_to_string(folder.join(format!("expected/{name}.txt"))).unwrap();
        let text = fs::read_to_string(&path).unwrap();
        let found = output_without_leaks(&format!("algorithm_{name}"), &text);
        assert_eq!(found, wanted.replace("\r\n", "\n"), "{name}");
        count += 1;
    }
    assert!(count >= 9, "only {count} programs were found");
}

#[test]
fn classes_that_take_types_extend_others() {
    let high = r#"levelDefine: high
abstract class Container[T]:
    protected items: list[T] = []
    label: string

    fn init(self, label: string):
        self.label = label

    abstract fn put(self, item: T)
    abstract fn take(self) -> T

    fn size(self) -> int:
        return len(self.items)

    fn put_all(self, items: list[T]):
        for item in items:
            self.put(item)

    fn describe(self) -> string:
        return "{self.label} with {self.size()}"

class Stack[T](Container[T]):
    fn put(self, item: T):
        self.items.append(item)

    fn take(self) -> T:
        return self.items.pop()

class Loud[T](Stack[T]):
    count: int = 0

    fn init(self, label: string, start: T):
        super.init(label + "!")
        self.put(start)

    fn put(self, item: T):
        self.count += 1
        super.put(item)

    fn drop(self):
        println("bye {self.label}")

class Words(Loud[string]):
    fn describe(self) -> string:
        return "words: " + super.describe()

    fn put(self, item):
        super.put(item.upper())

fn drain[T](from: Container[T]) -> list[T]:
    out: list[T] = []
    while from.size() > 0:
        out.append(from.take())
    return out

numbers = Stack[int]("numbers")
numbers.put_all([1, 2, 3])
println(numbers.describe())
println(drain(numbers))

loud = Loud("loud", 1.5)
loud.put(2.5)
println(loud.count, loud.describe(), drain(loud))

words = Words("w", "a")
words.put_all(["b", "c"])
println(words.describe(), words.count)
all: list[Container[string]] = [words, Stack[string]("plain")]
all[1].put("z")
for one in all:
    println(one.describe(), drain(one))
match all[0]:
    Words as found:
        println("found", found.count)
    else:
        println("other")
"#;
    assert_eq!(
        output_without_leaks("generic_classes_extend_high", high),
        r#"numbers with 3
[3, 2, 1]
2 loud! with 2 [2.5, 1.5]
words: w! with 3 3
words: w! with 3 ["C", "B", "A"]
plain with 1 ["z"]
found 3
bye w!
bye loud!
"#
    );
    let medium = r#"levelDefine: medium
import std.string

class Box[T] {
    value: T
    fn T get(self) { return self.value }
    fn void set(self, value: T) { self.value = value }
    fn T twice(self) { self.set(self.get()); return self.get() }
    fn Box[T] of(value: T) { return Box(value: value) }
}

class Pair[A, B](Box[A]) {
    other: B
    fn Pair[B, A] swap(self) { return Pair(value: self.other, other: self.value) }
}

class Counted[T](Pair[T, int]) {
    fn T get(self) { self.other += 1; return super.get() }
}

class Named(Box[string]) {
    name: string
    fn void set(self, value: string) { super.set(self.name + value) }
}

class Animal {
    name: string
    fn string speak(self) { return "..." }
    fn string intro(self) { return self.name + " says " + self.speak() }
}

class Echo[T](Animal) {
    sound: T
    fn string speak(self) { return "{self.sound}" }
}

fn T open[T](box: Box[T]) { return box.get() }

fn main() {
    let pair = Pair(value: "a", other: 2)
    println("{pair.get()} {pair.other} {pair.swap().get()} {open(pair)} {open(pair.swap())}")
    let counted = Counted(value: 1.5, other: 0)
    println("{open(counted)} {counted.twice()} {counted.other}")
    let named = Named(value: "x", name: "n:")
    named.set("y")
    println("{named.get()} {named.twice()}")
    let box = Named.of("made")
    println(box.get())
    let animals: list[Animal] = [Echo(name: "one", sound: 1), Echo(name: "two", sound: true), Animal(name: "none")]
    for animal in animals { println(animal.intro()) }
    let any_box: Box[string] = named
    println("{any_box == named}")
}
"#;
    assert_eq!(
        output_without_leaks("generic_classes_extend_medium", medium),
        r"a 2 2 a 2
1.5 1.5 3
n:y n:n:y
made
one says 1
two says true
none says ...
true
"
    );
    let grandparent = "levelDefine: high
class A:
    n: int
    fn init(self, n): self.n = n
class B(A):
    fn hi(self): return self.n
class C(B):
    fn init(self): super.init(4)
println(C().hi())
";
    assert_eq!(output_without_leaks("inherited_init", grandparent), "4\n");
}

#[test]
fn mistakes_with_classes_that_take_types_are_explained() {
    let base = "levelDefine: high\nclass A[T]:\n    x: T\n    fn get(self) -> T: return self.x\n    fn set(self, x: T): self.x = x\n";
    for (text, message) in [
        ("class B(A): pass", "`A` needs the type for `T`"),
        (
            "class B[T](A[T, int]): pass",
            "`A` takes 1 type, but 2 were given",
        ),
        ("class B[T](B[T]): pass", "class `B` extends itself"),
        ("class B[T](A[T]):\n    x: T", "`A` already has a field `x`"),
        (
            "struct B[T](A[T]):\n    y: T",
            "a struct cannot extend the class `A`",
        ),
        (
            "class B(A[int]):\n    fn get(self) -> string: return 'a'\na: A[int] = B(x: 1)\nprintln(a.get())",
            "`get` gives `string`, but `int` in `A`",
        ),
        (
            "class B(A[int]):\n    fn set(self, x: string): pass\na: A[int] = B(x: 1)\na.set(2)",
            "`x` is `string` here, but `int` in `A`",
        ),
        (
            "abstract class C[T]:\n    abstract fn f(self) -> T\nclass B[T](C[T]):\n    y: T",
            "`B` has no method `f`, which `C` leaves to it",
        ),
        (
            "class C:\n    y: int\nclass B[T](C):\n    all: list[T] = []\nb = B(y: 1)",
            "nothing tells the type `T` of `B`",
        ),
        (
            "class B[T](A[T]):\n    y: T\na: A[string] = B(x: 1, y: 2)",
            "expected `A[string]`, found `B[int]`",
        ),
    ] {
        let program = format!("{base}{text}\n");
        let output = errors_with_files("generic_class_mistakes", &[("t.aion", &program)], "t.aion");
        assert!(output.contains(message), "{text}: {output}");
    }
}

#[test]
fn a_failed_init_drops_what_was_made_and_sorted_tuples_end_with_nan() {
    let high = r#"levelDefine: high
class Root:
    a: string = "root"
    fn drop(self): println("root {self.a}")
class Base(Root):
    name: string = "ready"
    fn drop(self): println("base {self.name}")
class Child(Base):
    n: int
    fn init(self, n):
        self.name = "set"
        if n > 1: raise "stop"
        self.n = n
    fn drop(self): println("child {self.n}")
class Last(Child):
    fn init(self): super.init(2)
    fn drop(self): println("last")
class Open:
    name: string
    fn drop(self): println("open {self.name}")
class Closed(Open):
    fn init(self): raise "none"
try: Child(2)
except e: println(e)
try: Last()
except e: println(e)
try: Closed()
except e: println(e)
Child(1)
n = 0.0 / 0.0
pairs = [(n, 3), (1.0, 2), (n, 1), (0.5, 9)]
pairs.sort()
println(pairs)
deep = [((n, 'b'), 1), ((n, 'a'), 2), ((2.0, 'c'), 3)]
deep.sort()
println(deep)
println((n, 1) < (1.0, 2), (n, 1) == (n, 1), (1.0, n) < (2.0, n))
"#;
    assert_eq!(
        output_without_leaks("made_by_defaults", high),
        r#"stop
stop
none
child 1
base set
root root
[(0.5, 9), (1.0, 2), (nan, 1), (nan, 3)]
[((2.0, "c"), 3), ((nan, "a"), 2), ((nan, "b"), 1)]
false false true
base set
root root
base set
root root
"#
    );
}

#[test]
fn interfaces_take_types_and_bounds_name_them() {
    let high = r#"levelDefine: high
interface Comparable[T]:
    fn compare(self, other: T) -> int

interface Named:
    fn name(self) -> string

interface Source[T]:
    fn next(self) -> T
    fn done(self) -> bool

struct Version(Comparable[Version], Named):
    major: int
    minor: int
    fn compare(self, other: Version) -> int:
        if self.major != other.major: return self.major - other.major
        return self.minor - other.minor
    fn name(self): return "{self.major}.{self.minor}"

fn largest[T: Comparable[T]](items: list[T]) -> T:
    best = items[0]
    for item in items:
        if item.compare(best) > 0: best = item
    return best

fn label[T: Named + Comparable[T]](a: T, b: T) -> string:
    if a.compare(b) == 0: return a.name() + " is the same"
    return a.name() + " and " + b.name()

class Numbers(Source[int]):
    n: int = 0
    fn next(self):
        self.n += 1
        return self.n
    fn done(self): return self.n >= 3

class Items[T](Source[T]):
    items: list[T]
    at: int = 0
    fn next(self) -> T:
        self.at += 1
        return self.items[self.at - 1]
    fn done(self) -> bool: return self.at == len(self.items)

fn collect[T](source: Source[T]) -> list[T]:
    out: list[T] = []
    while not source.done(): out.append(source.next())
    return out

class Sorted[T: Comparable[T]]:
    items: list[T] = []
    fn add(self, item: T):
        at = 0
        while at < len(self.items) and self.items[at].compare(item) < 0: at += 1
        self.items.insert(at, item)

abstract class Animal(Named):
    abstract fn name(self) -> string
    abstract fn legs(self) -> int
class Dog(Animal):
    fn name(self): return "dog"
    fn legs(self): return 4
fn walk[A: Animal](animals: list[A]): return [a.legs() for a in animals]

versions = [Version(major: 1, minor: 2), Version(major: 2, minor: 0), Version(major: 1, minor: 9)]
println(largest(versions).name())
println(label(versions[0], versions[1]), label(versions[0], versions[0]))
println(collect(Numbers()), collect(Items(items: ["a", "b"])))
sources: list[Source[int]] = [Numbers(), Items(items: [7, 8])]
for s in sources: println(collect(s))
s = Sorted[Version]()
for v in versions: s.add(v)
println([v.name() for v in s.items])
println(walk([Dog(), Dog()]))
c: Comparable[Version] = versions[1]
println(c.compare(versions[0]))
"#;
    assert_eq!(
        output_without_leaks("generic_interfaces_high", high),
        r#"2.0
1.2 and 2.0 1.2 is the same
[1, 2, 3] ["a", "b"]
[1, 2, 3]
[7, 8]
["1.2", "1.9", "2.0"]
[4, 4]
1
"#
    );
    let low = r#"levelDefine: low
import std.io

interface Shape[N] {
    fn N area(self);
}
struct Square(Shape[i32]) {
    side: i32
    fn i32 area(self) { return self.side * self.side }
}
struct Circle(Shape[f64]) {
    radius: f64
    fn f64 area(self) { return self.radius * self.radius * 3.0 }
}
enum Maybe[T](Shape[T]) {
    Some(value: T)
    fn T area(self) { match self { Some(value) => return value } }
}
fn N twice[N, S: Shape[N]](shape: S, zero: N) { return shape.area() + shape.area() + zero }
fn N one[N](shape: Shape[N]) { return shape.area() }
fn void main() {
    println("{twice(Square(side: 3), 0 as i32)} {twice(Circle(radius: 1.0), 0.5)}")
    println("{one(Square(side: 3))} {one(Maybe.Some(2.5))}")
    let shape: Shape[i32] = Maybe[i32].Some(4)
    println("{shape.area()}")
}
"#;
    assert_eq!(
        output_without_leaks("generic_interfaces_low", low),
        r#"18 6.5
9 2.5
4
"#
    );
    let out = aion(&repo_root(), &["run", "examples/containers.aion"]);
    assert_eq!(
        stdout(&out),
        r#"["1.2", "2.0", "1.9"]
["2.0", "1.9", "1.2"]
"#
    );
}

#[test]
fn mistakes_with_bounds_are_explained() {
    let start = "levelDefine: high\ninterface Named:\n    fn name(self) -> string\ninterface C[T]:\n    fn compare(self, other: T) -> int\nstruct P(C[P]):\n    x: int\n    fn compare(self, other: P) -> int: return self.x - other.x\nfn largest[T: C[T]](items: list[T]) -> T: return items[0]\n";
    for (text, message) in [
        (
            "println(largest([1]))",
            "`int` does not have the interface `C[int]`, which `T` of `largest` needs",
        ),
        (
            "struct Q:\n    y: int\nlargest([Q(y: 1)])",
            "to give it the interface, declare it as `struct Q(C[Q])`",
        ),
        (
            "struct Box[T: Named]:\n    v: T\nstruct W:\n    b: Box[P]",
            "`P` does not have the interface `Named`, which `T` of `Box` needs",
        ),
        (
            "class A:\n    x: int\nfn f[T: A](x: T): pass\nf(3)",
            "`int` does not extend the class `A`, which `T` of `f` needs",
        ),
        (
            "fn f[T: int](x: T): pass",
            "`int` has to be an interface or a class here",
        ),
        (
            "fn f[T: T](x: T): pass",
            "`T` has to be an interface or a class here",
        ),
        ("fn f[T: Nope](x: T): pass", "unknown type `Nope`"),
        ("fn f[T: C](x: T): pass", "`C` needs the type for `T`"),
        (
            "class A[T: A[T]]:\n    x: int\na: list[A[int]] = []",
            "`int` does not extend the class `A[int]`",
        ),
        (
            "class A[T: A[list[T]]]:\n    x: int\na: list[A[int]] = []",
            "the types that `A` takes need others without end",
        ),
        (
            "struct R(C[R]):\n    x: int",
            "`R` has no method `compare`, which `C` needs",
        ),
        (
            "struct R(C[int]):\n    x: int\n    fn compare(self, other: string) -> int: return 1",
            "`other` is `string` here, but `int` in `C`",
        ),
        (
            "struct R[T](C[T]):\n    x: T\n    fn compare(self, other: string) -> int: return 1\nr: C[int] = R(x: 1)\nr.compare(1)",
            "`other` is `string` here, but `int` in `C`",
        ),
        ("struct R[T](T):\n    x: T", "`T` is not an interface"),
        ("x = C[int]()", "`C` is an interface, not a value"),
        ("c: C[int] = P(x: 1)", "expected `C[int]`, found `P`"),
        (
            "abstract class A(Named):\n    abstract fn f(self)",
            "write it, or leave it to others as `abstract fn name`",
        ),
    ] {
        let program = format!("{start}{text}\nprintln(1)\n");
        let output = errors_with_files("bound_mistakes", &[("t.aion", &program)], "t.aion");
        assert!(output.contains(message), "{text}: {output}");
    }
}

#[test]
fn objects_that_lead_back_to_themselves_are_freed() {
    let program = r#"levelDefine: high
class Node:
    name: string
    next: Node?
    others: list[Node] = []
    by_name: map[string, Node] = {}
    extra: any = 0
    fn drop(self): println("drop {self.name}")

fn ring(names: list[string]):
    nodes = [Node(name: name) for name in names]
    for i in range(len(nodes)):
        nodes[i].next = nodes[(i + 1) % len(nodes)]

fn itself():
    a = Node(name: "list")
    a.others.append(a)
    b = Node(name: "map")
    b.by_name["me"] = b
    c = Node(name: "any")
    c.extra = c
    d = Node(name: "inside")
    d.extra = [d]

class Parent:
    children: list[Child] = []
class Child:
    parent: Parent?
    leaf: Leaf
class Leaf:
    text: string
    fn drop(self): println("leaf {self.text}")

fn family():
    p = Parent()
    for i in range(3): p.children.append(Child(parent: p, leaf: Leaf(text: "{i}")))

ring(["a", "b", "c"])
itself()
family()
kept = Node(name: "kept")
kept.next = kept
shared = [Node(name: "shared")]
shared[0].others = shared
println("end")
"#;
    assert_eq!(
        output_without_leaks("ways_back", program),
        r#"end
drop a
drop b
drop c
drop list
drop map
drop any
drop inside
drop kept
drop shared
leaf 0
leaf 1
leaf 2
"#
    );
    let program = r#"levelDefine: high
# Many cycles: the collector has to run on the way.
class Counter:
    dropped: int = 0
    most: int = 0
    made: int = 0
class Node:
    counter: Counter
    next: Node?
    data: list[int] = []
    fn drop(self): self.counter.dropped += 1
counter = Counter()
live = Node(counter: counter)
at = live
for i in range(2000):
    n = Node(counter: counter)
    at.next = n
    at = n
at.next = live
for i in range(100000):
    a = Node(counter: counter)
    b = Node(counter: counter, next: a)
    a.next = b
    a.data = [i, i + 1]
    counter.made += 2
    counter.most = max(counter.most, counter.made - counter.dropped)
println(counter.made, counter.most < 60000, counter.dropped > 100000)
count = 1
at = live.next
while at != live:
    count += 1
    at = at.next
println(count)
"#;
    assert_eq!(
        output_without_leaks("many_cycles", program),
        r#"200000 true true
2001
"#
    );
    let program = r#"levelDefine: high
# What a `drop` does while its cycle is taken apart.
class Log:
    lines: list[string] = []
class Node:
    name: string
    log: Log
    peer: Node?
    fn drop(self):
        other = self.peer
        if other != null:
            self.log.lines.append("{self.name} saw {other.name}")
            other.peer = null
        if len(self.name) < 3:
            extra = Node(name: self.name + "+", log: self.log)
            extra.peer = extra
fn make(log: Log):
    a = Node(name: "a", log: log)
    b = Node(name: "b", log: log, peer: a)
    a.peer = b
class Base:
    me: Base?
    fn drop(self): println("base")
class Sub(Base):
    text: string = "sub"
    fn init(self, fails: bool):
        self.me = self
        if fails: raise "no"
    fn drop(self): println(self.text)
log = Log()
make(log)
Sub(false)
try: Sub(true)
except e: println(e)
println(log.lines)
"#;
    assert_eq!(
        output_without_leaks("drops_in_cycles", program),
        r#"no
[]
sub
base
base
"#
    );
    let program = r#"levelDefine: medium
import std.string
interface Item { fn string name(self) }
class Holder(Item) {
    items: list[Item] = []
    failed: any = 0
    fn string name(self) { return "holder" }
    fn void drop(self) { println("dropped {len(self.items)}") }
}
class Tree[T] {
    value: T
    parent: Tree[T]?
    children: list[Tree[T]] = []
    fn Tree[T] add(self, value: T) {
        let child = Tree(value: value, parent: self)
        self.children.append(child)
        return child
    }
}
enum Link { None; To(holder: Holder, name: string) }
class Chain { link: Link; fn void drop(self) { println("chain") } }
class Odd(Holder) { chain: Chain? }
fn void deep(tree: Tree[string], depth: int) {
    if depth == 0 { return }
    for i in 0..3 { deep(tree.add("n{depth}{i}"), depth - 1) }
}
fn main() {
    let holder = Holder()
    holder.items.append(holder)
    let odd = Odd()
    odd.chain = Chain(link: Link.To(odd, "x"))
    let tree = Tree[string](value: "root")
    deep(tree, 7)
    var long = Tree(value: 0)
    for i in 0..30000 { long = long.add(i) }
    println("{len(tree.children)} {long.value}")
    for i in 0..3 {
        let round = Holder()
        round.failed = round
        println("round {i}")
    }
    println("end")
}
"#;
    assert_eq!(
        output_without_leaks("cycles_through_types", program),
        r#"3 29999
round 0
round 1
round 2
end
dropped 1
dropped 0
chain
dropped 0
dropped 0
dropped 0
"#
    );
    let program = r#"levelDefine: high
# The parts of a cycle that something else still uses stay.
class Node:
    name: string
    next: Node?
    items: list[Node] = []
    fn drop(self): println("drop {self.name}")
class Big:
    node: Node?
    fn drop(self): println("big")
fn part():
    a = Node(name: "a")
    b = Node(name: "b", next: a)
    a.next = b
    a.items = [a, b]
    return a.items
fn fill():
    for i in range(12000):
        n = Quiet()
        n.me = n
class Quiet:
    me: Quiet?
items = part()
fill()
println(len(items), items[0].name, items[1].next.name)
items = []
fill()
println("after")
"#;
    assert_eq!(
        output_without_leaks("cycles_in_use", program),
        r#"2 a a
drop a
drop b
after
"#
    );
    // A `drop` that makes a new cycle each time.
    let program = r#"levelDefine: high
class Count:
    made: int = 0
class Node:
    count: Count
    me: Node?
    fn drop(self):
        if self.count.made < 40:
            self.count.made += 1
            next = Node(count: self.count)
            next.me = next
        else: println("last")
fn make():
    node = Node(count: Count())
    node.me = node
make()
"#;
    assert_eq!(output_without_leaks("cycles_from_drops", program), "last\n");
    let kept = r#"levelDefine: high
class Log:
    nodes: list[Node] = []
class Node:
    log: Log
    next: Node?
    fn drop(self): self.log.nodes.append(self)
fn make(log: Log):
    a = Node(log: log)
    b = Node(log: log, next: a)
    a.next = b
log = Log()
for i in range(6000): make(log)
println("end")
"#;
    let out = with_files("kept_from_a_cycle", &[("t.aion", kept)], &["run", "t.aion"]);
    assert_eq!(
        stderr(&out),
        "panic: an object was kept by its own `drop`\n"
    );
    assert_eq!(out.status.code(), Some(101));
}

#[test]
fn tuples_can_be_the_keys_of_maps() {
    let program = r#"levelDefine: high
# The keys of a map can be tuples.
grid: map[(int, int), string] = {}
for x in range(30):
    for y in range(30):
        grid[(x, y)] = "{x}-{y}"
println(len(grid), grid[(3, 4)], (30, 0) in grid, grid.get((9, 99), "none"))
grid[(3, 4)] = "changed"
println(grid[(3, 4)], len(grid))
grid.remove((3, 4))
println((3, 4) in grid, grid[(29, 29)], len(grid))

# Texts, sizes that leave gaps, and tuples inside.
mixed: map[(string, bool, int), int] = {}
for i in range(200):
    mixed[("n" + "{i % 20}", i % 2 == 0, i % 5)] = i
println(len(mixed), mixed[("n7", false, 2)])
deep = {((1, "a"), true): [1], ((1, "b"), true): [2, 3]}
deep[((1, "a"), true)].append(9)
println(deep, ((1, "b"), false) in deep)
println(deep == {((1, "b"), true): [2, 3], ((1, "a"), true): [1, 9]})
for key in deep.keys():
    place, flag = key
    println(place, flag)

fn paths(rows: int, columns: int, known: map[(int, int), int]) -> int:
    if rows == 0 or columns == 0: return 1
    if (rows, columns) in known: return known[(rows, columns)]
    return paths(rows - 1, columns, known) + paths(rows, columns - 1, known)
println(paths(6, 6, {(2, 2): 6}))
words = "the cat and the dog and the cat".split(" ")
pairs: map[(string, string), int] = {}
for i in range(len(words) - 1):
    pair = (words[i], words[i + 1])
    pairs[pair] = pairs.get(pair, 0) + 1
println(pairs)
println({(i, i * i): i for i in range(3)})
"#;
    assert_eq!(
        output_without_leaks("tuple_keys", program),
        r#"900 3-4 false none
changed 900
false 29-29 899
20 187
{((1, "a"), true): [1, 9], ((1, "b"), true): [2, 3]} false
true
(1, "a") true
(1, "b") true
924
{("the", "cat"): 2, ("cat", "and"): 1, ("and", "the"): 2, ("the", "dog"): 1, ("dog", "and"): 1}
{(0, 0): 0, (1, 1): 1, (2, 4): 2}
"#
    );
}

#[test]
fn mistakes_with_the_keys_of_maps_are_explained() {
    let text = "levelDefine: high
a = {(1.5, 2): 1}
t: tuple[int, int] = (1, 2)
x = 1
g = {(1, 2): 3}
println(g[x, x])
class Box[T]:
    value: T
b = Box[(int, string)](value: (1, \"a\"))
println(g[(x, x)], b.value)
";
    let errors = errors_with_files("wrong_keys", &[("t.aion", text)], "t.aion");
    for part in [
        "the keys of a map cannot be `(float, int)`",
        "they can be integers, `bool`, `string`, or tuples of these",
        "unknown type `tuple`",
        "the type of a tuple is written `(int, string)`",
        "a key of several parts needs parentheses, as in `m[(a, b)]`",
    ] {
        assert!(errors.contains(part), "{part} is not in {errors}");
    }
    assert_eq!(errors.matches("error:").count(), 3, "{errors}");
}

#[test]
fn a_project_needs_no_file() {
    let dir = workdir("project");
    let made = aion(&dir, &["new", "my-app"]);
    assert_eq!(stderr(&made), "");
    assert!(stdout(&made).contains("The project `my-app` is ready."));
    let app = dir.join("my-app");
    let read = |path: &str| fs::read_to_string(app.join(path)).unwrap();
    assert_eq!(
        read("aion.toml"),
        "[package]\nname = \"my-app\"\nmain = \"src/main.aion\"\n"
    );
    assert_eq!(read(".gitignore"), "/build/\n");
    // The tests run inside the repository of the compiler.
    assert!(!app.join(".git").exists());

    assert_eq!(stdout(&aion(&app, &["run"])), "Hello, AION!\n");
    assert!(aion(&app, &["check"]).status.success());
    // It also works from inside, and builds in the same place.
    let built = aion(&app.join("src"), &["build"]);
    assert!(built.status.success(), "{}", stderr(&built));
    let name = format!("build/my-app{}", std::env::consts::EXE_SUFFIX);
    let out = Command::new(app.join(name)).output().unwrap();
    assert_eq!(stdout(&out), "Hello, AION!\n");

    let program = "levelDefine: high\nimport std.env\nprintln(env.args())\n";
    fs::write(app.join("src/main.aion"), program).unwrap();
    assert_eq!(
        stdout(&aion(&app, &["run", "--", "a", "--b"])),
        "[\"a\", \"--b\"]\n"
    );
    assert_eq!(stdout(&aion(&app, &["run", "--"])), "[]\n");

    fs::write(app.join("src/main.aion"), "println(x)\n").unwrap();
    let wrong = aion(&app, &["check"]);
    assert!(
        stderr(&wrong)
            .replace('\\', "/")
            .contains("--> src/main.aion:1:9"),
        "{}",
        stderr(&wrong)
    );
    fs::write(app.join("aion.toml"), "[package]\nversion = \"1\"\n").unwrap();
    for command in ["run", "build", "check"] {
        let out = aion(&app, &[command]);
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(
            stderr(&out),
            "error: `aion.toml`: line 2: unknown key `version`; there are `name` and `main`\n"
        );
    }
}

#[test]
fn a_project_keeps_what_is_there() {
    let dir = workdir("project_here");
    fs::write(dir.join("main.aion"), "println(\"mine\")\n").unwrap();
    fs::write(dir.join(".gitignore"), "*.log").unwrap();
    let made = aion(&dir, &["init"]);
    assert!(made.status.success(), "{}", stderr(&made));
    assert!(stdout(&made).contains("Kept    main.aion"));
    assert_eq!(stdout(&aion(&dir, &["run"])), "mine\n");
    assert!(!dir.join("src").exists());
    assert_eq!(
        fs::read_to_string(dir.join(".gitignore")).unwrap(),
        "*.log\n/build/\n"
    );

    for (args, code, message) in [
        (&["init"][..], 1, "`./aion.toml` already exists"),
        (&["new", "."], 1, "`.` already exists; run `aion init`"),
        (&["new"], 2, "`aion new` needs the name of a folder"),
        (&["init", "--level", "top"], 2, "`--level` needs `high`"),
        (&["init", "--fast"], 2, "unknown option `--fast`"),
        (&["init", "a", "b"], 2, "unexpected argument `b`"),
        (&["init", "my app"], 1, "Choose one with `--name`"),
    ] {
        let out = aion(&dir, args);
        assert_eq!(out.status.code(), Some(code), "{args:?}");
        let text = stderr(&out).replace('\\', "/");
        assert!(text.contains(message), "{args:?}: {text}");
    }
    assert!(!dir.join("my app").exists());

    for level in ["medium", "low"] {
        let args = ["init", "my app", "--name", level, "--level", level];
        let made = aion(&dir, &args);
        assert!(made.status.success(), "{}", stderr(&made));
        let app = dir.join("my app");
        assert_eq!(stdout(&aion(&app, &["run"])), "Hello, AION!\n");
        let text = fs::read_to_string(app.join("src/main.aion")).unwrap();
        assert!(text.starts_with(&format!("levelDefine: {level}\n")));
        fs::remove_dir_all(app).unwrap();
    }
}

#[test]
fn a_project_starts_a_repository() {
    let dir = std::env::temp_dir().join(format!("aion-init-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let with = aion(&dir, &["new", "with"]);
    let without = aion(&dir, &["new", "without", "--no-git"]);
    let found = (
        dir.join("with/.git").exists(),
        dir.join("without/.git").exists(),
    );
    fs::remove_dir_all(&dir).unwrap();
    assert!(with.status.success() && without.status.success());
    assert!(stdout(&with).contains("Started a Git repository"));
    assert_eq!(found, (true, false));
}

#[test]
fn high_level_files_can_loop_as_in_c() {
    let text = "levelDefine: high
fn fibonacci(n: i32):
    cout: i32
    x: i128 = 0; z: i128 = 1

    if (n % 2 ) == 0:
        for cout = 2; cout != n; cout = cout + 2:
            x = x + z
            z = x + z
        return z
    else:
        for cout = 1; cout != n; cout = cout + 2:
            x = x + z
            z = x + z
        return x

println(\"{fibonacci(10)} {fibonacci(11)}\")
for i = 0; i < 6; i++:
    if i == 1: continue
    if i == 4: break
    print(\"{i} \")
println('')
for (i = 0; i < 3; i += 1): print(i)
for k: u8 = 3; k > 0; k--: print(k)
println('')
for a = 0, b = 10; a < b; a++, b -= 2: print(\"{a},{b} \")
for a, b = 0, 1; a < 20; a, b = b, a + b: print(\"{a} \")
println('')
items = [4, 5, 6]
for i = 0; i < len(items) and 5 in items[i:]; i++:
    println(items[i])
for found = 5 in items; found; found = false: println('found')
for ;;: break
for i, x in enumerate(items): print(i + x)
println('')
i = 9
for i = 0; i < 3; i++: pass
for ; i < 5;:
    i++
println(i)
names = ['']
for s = 'a'; len(s) < 4; s = s + 'b': names.append(s)
for s = 'c'; len(s) < 2; s += 'd': names.append(s)
println(names)
for x in items: print(x)
println('')
";
    let expected = "34 55\n0 2 3 \n012321\n0,10 1,8 2,6 3,4 0 1 1 2 3 5 8 13 \n4\n5\nfound\n468\n5\n[\"\", \"a\", \"ab\", \"abb\", \"c\"]\n456\n";
    let out = with_files("high_as_in_c", &[("t.aion", text)], &["run", "t.aion"]);
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));

    for (index, (text, message)) in [
        ("for i = 0; i < 3: pass", "expected `;`"),
        ("for i = 0: pass", "to count, write `for i in range(10)`"),
        ("for i = 10: pass", "for i = 0; i < 10; i++"),
        ("for var i = 0; i < 3; i++: pass", "remove `var`"),
        ("for i = 0, 1; i < 3; i++: pass", "such as `i = 0`"),
        ("for i = 0; j < 3; i++: pass", "unknown name `j`"),
        (
            "for i = 0; i < 3; j = i: pass\nprintln(j)",
            "may have no value",
        ),
        ("for i = 0; i < 3; i++\n    pass", "expected `:`"),
        ("for i = 0; i < 3; i++: pass\nprintln(i)", "`i`"),
        ("for i = 0; i < 3; i++ { }", "blocks are written with `:`"),
        ("x = 1\ny = x++", "expected a line break or `;`"),
    ]
    .iter()
    .enumerate()
    {
        let text = format!("levelDefine: high\n{text}\n");
        let test = format!("high_as_in_c_{index}");
        let shown = errors_with_files(&test, &[("t.aion", &text)], "t.aion");
        assert!(shown.contains(message), "{text}\n{shown}");
        assert_eq!(shown.matches("error:").count(), 1, "{text}\n{shown}");
    }
}

#[test]
fn async_runs_a_function_in_another_thread() {
    let high = "levelDefine: high
fn add(start: int, end: int) -> int:
    total = 0
    for i = start; i < end; i++: total += i
    return total
a = async add(0, 1000)
b = async add(1000, 2000)
println(await a + await b)
println(await a)
fn hello(name): println(\"hi {name}\")
await async hello('ana')
tasks = [async add(0, n) for n in [1, 10, 100]]
for task in tasks: println(await task)
";
    let medium = "levelDefine: medium
fn int add(start: int, end: int) {
    var total = 0
    for i in start..end { total += i }
    return total
}
fn main() throws {
    let a: Task[int] = async add(0, 1000)
    let b = async add(1000, 2000)
    println(await a + await b)
}
";
    let low = "levelDefine: low
fn i64 add(start: i64, end: i64) {
    var total: i64 = 0;
    for i in start..end { total += i; }
    return total;
}
fn main() throws {
    let a: Task[i64] = async add(0, 1000);
    let b: Task[i64] = async add(1000, 2000);
    println(await a + await b);
}
";
    for (name, text, expected) in [
        ("async_high", high, "1999000\n499500\nhi ana\n0\n45\n4950\n"),
        ("async_medium", medium, "1999000\n"),
        ("async_low", low, "1999000\n"),
    ] {
        let out = with_files(name, &[("t.aion", text)], &["run", "t.aion"]);
        assert_eq!(stdout(&out), expected, "{}", stderr(&out));
    }
}

#[test]
fn an_error_in_a_thread_appears_where_it_is_awaited() {
    let text = "levelDefine: high
struct Missing:
    name: string
fn load(name):
    if name == 'x': raise Missing(name: name)
    if name == 'y': raise 'no ' + name
    return name + '!'
task = async load('x')
try: println(await task)
except Missing as error: println('missing ' + error.name)
try: println(await async load('y'))
except error: println(error)
println(await async load('z'))
";
    let out = with_files("async_errors", &[("t.aion", text)], &["run", "t.aion"]);
    assert_eq!(stdout(&out), "missing x\nno y\nz!\n", "{}", stderr(&out));

    // Nothing else would tell that it failed.
    let text = "levelDefine: high
fn fail(): raise 'lost'
async fail()
";
    let out = with_files("async_lost", &[("t.aion", text)], &["run", "t.aion"]);
    assert_eq!(out.status.code(), Some(101));
    assert!(
        stderr(&out).contains("unhandled error: lost"),
        "{}",
        stderr(&out)
    );
}

#[test]
fn threads_get_copies_of_what_they_are_given() {
    let text = "levelDefine: high
class Node:
    value: int
    next: Node?
fn change(node, items, names):
    node.value += 1
    node.next.value += 10
    items.append(4)
    names['b'] = [2]
    return (node, items, names)
first = Node(value: 1, next: null)
first.next = first
items = [1, 2, 3]
names = {'a': [1]}
result = await async change(first, items, names)
println(first.value, items, names)
println(result[0].value, result[0].next.value, result[1], result[2])
";
    let out = with_files("async_copies", &[("t.aion", text)], &["run", "t.aion"]);
    let expected = "1 [1, 2, 3] {\"a\": [1]}\n12 12 [1, 2, 3, 4] {\"a\": [1], \"b\": [2]}\n";
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
}

#[test]
fn async_takes_only_calls_that_a_thread_can_run() {
    for (index, (text, message)) in [
        ("x = 1\ny = async x", "`async` takes a call"),
        ("x = await 5", "`await` takes a task"),
        ("async = 1", "async"),
        (
            "total = 0\nfn add():\n    global total\n    total += 1\nawait async add()",
            "`total`",
        ),
        (
            "class File:\n    id: int\n    fn drop(self): pass\nfn use(it: File): pass\nasync use(File(id: 1))",
            "`drop`",
        ),
    ]
    .iter()
    .enumerate()
    {
        let text = format!("levelDefine: high\n{text}\n");
        let test = format!("async_wrong_{index}");
        let shown = errors_with_files(&test, &[("t.aion", &text)], "t.aion");
        assert!(shown.contains(message), "{text}\n{shown}");
    }
}

#[test]
fn threads_share_a_value_that_one_uses_at_a_time() {
    let high = "levelDefine: high
total = Shared(0)
names = Shared(['z'])
fn add(times):
    for i in range(times):
        lock n in total: n += 1
    lock all in names: all.append(str(times))
tasks = [async add(500), async add(600), async add(700)]
for task in tasks: await task
println(total.get(), len(names.get()))
total.set(5)
println(total.get())
fn early(shared):
    lock n in shared:
        n = 8
        if n > 7: return n * 2
    return 0
println(early(total), total.get())
fn wrong(shared):
    lock n in shared:
        n = 9
        raise 'stop'
try: wrong(total)
except error: println(error, total.get())
copy = names.get()
copy.append('mine')
println(len(copy), len(names.get()))
for i in range(3):
    lock n in total:
        if i == 1: continue
        n += 1
println(total.get())
";
    let medium = "levelDefine: medium
fn add(total: Shared[int], times: int) {
    for i in 0..times { lock n in total { n += 1 } }
}
fn main() throws {
    let total = Shared(0)
    let a = async add(total, 1000)
    let b = async add(total, 1000)
    await a
    await b
    println(total.get())
}
";
    let low = "levelDefine: low
fn add(total: Shared[i64], times: i64) {
    for i in 0..times { lock n in total { n += 1; } }
}
fn main() throws {
    let total: Shared[i64] = Shared(0);
    let a: Task[void] = async add(total, 1000);
    let b: Task[void] = async add(total, 1000);
    await a;
    await b;
    println(total.get());
}
";
    for (name, text, expected) in [
        ("shared_high", high, "1800 4\n5\n16 8\nstop 9\n5 4\n11\n"),
        ("shared_medium", medium, "2000\n"),
        ("shared_low", low, "2000\n"),
    ] {
        let out = with_files(name, &[("t.aion", text)], &["run", "t.aion"]);
        assert_eq!(stdout(&out), expected, "{}", stderr(&out));
    }
}

#[test]
fn channels_take_values_from_one_thread_to_another() {
    let high = "levelDefine: high
fn produce(numbers, count):
    for i in range(count): numbers.send([i, i * i])
    numbers.close()
numbers = Channel[list[int]](2)
async produce(numbers, 5)
for pair in numbers: print(pair[1], '')
println('')
try: numbers.receive()
except error: println(error)
words = Channel[string]()
words.send('one' + '!')
words.send('two')
println(words.receive(), words.receive())
";
    let low = "levelDefine: low
fn produce(numbers: Channel[i32]) {
    for i in 0 as i32..4 { numbers.send(i); }
    numbers.close();
}
fn main() throws {
    let numbers: Channel[i32] = Channel[i32](1);
    let task: Task[void] = async produce(numbers);
    println(numbers.receive());
    for n in numbers { print(n); }
    println(\"\");
    await task;
}
";
    for (name, text, expected) in [
        (
            "channel_high",
            high,
            "0 1 4 9 16 \nthe channel is closed\none! two\n",
        ),
        ("channel_low", low, "0\n123\n"),
    ] {
        let out = with_files(name, &[("t.aion", text)], &["run", "t.aion"]);
        assert_eq!(stdout(&out), expected, "{}", stderr(&out));
    }
}

#[test]
fn a_program_that_can_never_go_on_ends() {
    for (index, (text, message)) in [
        ("c = Channel[int]()\nc.receive()", "deadlock"),
        (
            "c = Channel[int]()\nfn wait(c): c.receive()\nasync wait(c)",
            "deadlock",
        ),
        (
            "s = Shared(1)\nlock n in s: println(s.get())",
            "the `lock` around this already has the value",
        ),
        (
            "c = Channel[int]()\nc.close()\nc.send(1)",
            "cannot send to a closed channel",
        ),
        ("c = Channel[int](0)", "room for at least one value"),
        (
            "class File:\n    id: int\n    fn drop(self): pass\nfn use(it: any): pass\nit: any = File(id: 1)\nasync use(it)",
            "`drop` cannot go to another thread",
        ),
        (
            "fn deep(n) -> int: return deep(n + 1) + 1\nawait async deep(0)",
            "stack overflow",
        ),
    ]
    .iter()
    .enumerate()
    {
        let text = format!("levelDefine: high\n{text}\n");
        let test = format!("threads_stuck_{index}");
        let out = with_files(&test, &[("t.aion", &text)], &["run", "t.aion"]);
        assert_eq!(out.status.code(), Some(101), "{text}\n{}", stderr(&out));
        assert!(stderr(&out).contains(message), "{text}\n{}", stderr(&out));
    }
}

#[test]
fn threads_leave_nothing_behind() {
    let text = r#"class Node {
        value: int
        next: Node?
    }
    fn Node ring(size: int) {
        let first = Node(value: 0, next: null)
        var last = first
        for i in 1..size {
            let node = Node(value: i, next: first)
            last.next = node
            last = node
        }
        return first
    }
    fn list[string] work(node: Node, names: list[string], ages: map[string, list[int]]) throws {
        var all = names
        all.append("{node.value} {ages["ana"]}")
        if len(names) > 2 { throw "too many {names}" }
        return all
    }
    fn send(nodes: Channel[Node], count: int) {
        for i in 0..count { nodes.send(ring(i + 1)) }
        nodes.close()
    }
    fn main() throws {
        let name = "a" + "{1}"
        let ages = ["ana": [1, 2], name: [3]]
        let task = async work(ring(3), [name, name], ages)
        println(await task)
        println(await task)
        try { println(await async work(ring(1), [name, name, name], ages)) }
        catch error { println(error) }
        async work(ring(2), [name], ages)
        let nodes: Channel[Node] = Channel(3)
        let sender = async send(nodes, 20)
        var total = 0
        for node in nodes { total += node.value + 1 }
        await sender
        nodes.close()
        println(total)
        let left = Channel[any]()
        left.send(ring(4))
        left.send(name)
        let shared = Shared(ring(5))
        lock node in shared { node.next = ring(2) }
        shared.set(shared.get())
        println(shared.get().value)
    }"#;
    let text = text.replace(
        "[\"ana\": [1, 2], name: [3]]",
        "{\"ana\": [1, 2], name: [3]}",
    );
    assert_eq!(
        output_without_leaks("threads_leaks", &text),
        "[\"a1\", \"a1\", \"0 [1, 2]\"]\n[\"a1\", \"a1\", \"0 [1, 2]\"]\n\
         too many [\"a1\", \"a1\", \"a1\"]\n20\n0\n"
    );
}

#[test]
fn std_math_works_at_every_level() {
    let high = "levelDefine: high
import std.math
println(math.sqrt(16), math.PI, math.TAU == 2 * math.PI, math.log(math.E))
println(math.floor(-2.5), math.ceil(-2.5), math.trunc(-2.5), math.round(2.5))
println(math.gcd(12, -18), math.lcm(4, 6), math.factorial(5), math.hypot(3, 4))
println(math.log(8, 2), math.log2(8), math.log10(1000), math.cbrt(27))
println(math.degrees(math.PI), math.radians(180) == math.PI, math.atan2(1, 1) * 4 == math.PI)
println(math.min(2, 1), math.max(1.5, 2.5), math.abs(-3), math.clamp(12, 0, 10))
println(math.is_nan(math.sqrt(-1)), math.is_finite(math.INFINITY), -math.INFINITY)
println(math.sin(0), math.cos(0), math.tan(0), math.exp(0), math.pow(2, 0.5) == math.sqrt(2))
println(math.gcd(0, 0), math.lcm(0, 5))
try: math.factorial(-1)
except error: println(error)
";
    let expected = "4.0 3.141592653589793 true 1.0\n-3 -2 -2 2\n6 12 120 5.0\n3.0 3.0 3.0 3.0\n\
                    180.0 true true\n1 2.5 3 10\ntrue false -inf\n0.0 1.0 0.0 1.0 true\n0 0\n\
                    `factorial` needs a number that is not negative\n";
    let medium = "levelDefine: medium
import std.math
fn main() { println(math.sqrt(2.25)) println(math.floor(2.5) + 1) println(math.max(1, 2)) }
";
    let low = "levelDefine: low
import std.math
import std.math.{sqrt}
fn main() {
    let small: i32 = -3;
    let area: f64 = math.PI * 2.0;
    println(math.abs(small));
    println(sqrt(area * area) == area);
}
";
    let medium = medium.replace(") println", ")\n println");
    for (name, text, expected) in [
        ("math_high", high, expected),
        ("math_medium", &medium, "1.5\n3\n2\n"),
        ("math_low", low, "3\ntrue\n"),
    ] {
        let out = with_files(name, &[("t.aion", text)], &["run", "t.aion"]);
        assert_eq!(stdout(&out), expected, "{}", stderr(&out));
    }
}

#[test]
fn std_math_explains_wrong_names() {
    for (index, (text, message)) in [
        ("println(math.pi)", "write `math.PI`"),
        (
            "println(math.nothing)",
            "module `std.math` has no `nothing`",
        ),
        ("println(math.PI())", "`PI` is a constant, not a function"),
        ("println(math.sqrt)", "function `sqrt` must be called"),
        ("math.PI = 3.0", "what module `math` has cannot change"),
    ]
    .iter()
    .enumerate()
    {
        let text = format!("levelDefine: high\nimport std.math\n{text}\n");
        let test = format!("math_wrong_{index}");
        let out = with_files(&test, &[("t.aion", &text)], &["check", "t.aion"]);
        assert_eq!(out.status.code(), Some(1), "{text}");
        assert!(stderr(&out).contains(message), "{text}\n{}", stderr(&out));
    }
}

/// Runs a program for each level, each with what it prints.
fn assert_levels(test: &str, programs: [(&str, &str, &str); 3]) {
    for (level, text, expected) in programs {
        let text = format!("levelDefine: {level}\n{text}");
        let out = with_files(
            &format!("{test}_{level}"),
            &[("t.aion", &text)],
            &["run", "t.aion"],
        );
        assert_eq!(stdout(&out), expected, "{level}: {}", stderr(&out));
        assert_eq!(out.status.code(), Some(0), "{level}: {}", stderr(&out));
    }
}

#[test]
fn std_time_works_at_every_level() {
    let high = "import std.time
day = time.utc(1766498709)
println(day, day.year, day.month, day.day, day.hour, day.minute, day.second)
println(day.text(), day.weekday(), day.day_of_year(), day.timestamp() == 1766498709)
println(day.format('%d/%m/%Y %H:%M:%S 100%%'), time.utc(-1).text(), time.utc(-62135596800).text())
println(time.utc(951782400).text(), time.utc(4107542400).text(), time.utc(0.9).text())
christmas = time.date(2026, 12, 25)
println(christmas.timestamp() - day.timestamp())
println(time.parse('2026-12-25') == christmas, time.parse('2024-02-29 23:59:58').text())
far = time.parse('2026-12-25T10:00:00-03:00')
println(far.text(), far.offset, time.utc(far.timestamp()).text(), time.parse('2026-12-25T10:00:00Z').hour)
start = time.monotonic()
before = time.now()
time.sleep(0.05)
passed = time.monotonic() - start
println(passed >= 0.05, passed < 5, time.now() - before > 0.04, before > 1766000000)
time.sleep(0)
time.sleep(-1)
today = time.today()
println(today.timestamp() >= before // 1, today == time.local(today.timestamp()))
for text in ['', '2026-13-01', '2026-02-29', '2026-1-1', '2026-12-25x', '2026-12-25 24:00:00', '2026-12-25T10:00:00+3']:
    try: time.parse(text)
    except error: println(error)
try: time.date(2026, 0, 1)
except error: println(error)
try: day.format('%Q')
except error: println(error)
";
    let expected = "DateTime(year: 2025, month: 12, day: 23, hour: 14, minute: 5, second: 9, offset: 0) \
                    2025 12 23 14 5 9\n\
                    2025-12-23 14:05:09 2 357 true\n\
                    23/12/2025 14:05:09 100% 1969-12-31 23:59:59 0001-01-01 00:00:00\n\
                    2000-02-29 00:00:00 2100-03-01 00:00:00 1970-01-01 00:00:00\n\
                    31658091.0\ntrue 2024-02-29 23:59:58\n\
                    2026-12-25 10:00:00 -10800 2026-12-25 13:00:00 10\n\
                    true true true true\ntrue true\n\
                    `` is not a date, as in `2026-12-25` or `2026-12-25 14:30:00`\n\
                    there is no month 13\nmonth 2 of 2026 has no day 29\n\
                    `2026-1-1` is not a date, as in `2026-12-25` or `2026-12-25 14:30:00`\n\
                    `2026-12-25x` is not a date, as in `2026-12-25` or `2026-12-25 14:30:00`\n\
                    `24:00:00` is not a time of the day\n\
                    `2026-12-25T10:00:00+3` is not a date, as in `2026-12-25` or `2026-12-25 14:30:00`\n\
                    there is no month 0\n\
                    `%Q` has no meaning in a format of dates\n";
    assert_levels(
        "std_time",
        [
            ("high", high, expected),
            (
                "medium",
                "import std.time
fn main() throws {
    let day = time.date(2026, 12, 25, 8)
    println(day.year + 1)
    println(day.text())
    println(time.utc(day.timestamp() + 86400.0).day)
}
",
                "2027\n2026-12-25 08:00:00\n26\n",
            ),
            (
                "low",
                "import std.time
fn main() throws {
    let start: f64 = time.monotonic();
    time.sleep(0.01);
    println(time.monotonic() - start >= 0.01);
    let day: time.DateTime = time.utc(0.0);
    println(day.weekday());
}
",
                "true\n4\n",
            ),
        ],
    );
}

#[test]
fn std_random_works_at_every_level() {
    let high = "import std.random
random.seed(7)
first = [random.between(1, 1000) for i in range(5)]
parts = [random.fraction() for i in range(3)]
random.seed(7)
println(first == [random.between(1, 1000) for i in range(5)], parts == [random.fraction() for i in range(3)])
println(first, parts)
counts = [0, 0, 0, 0, 0, 0]
for i in range(60000): counts[random.between(6, 1) - 1] += 1
println([c > 9500 and c < 10500 for c in counts])
println(random.between(5, 5), random.between(-9223372036854775808, 9223372036854775807) != random.between(-9223372036854775808, 9223372036854775807))
cards = ['a', 'b', 'c', 'd']
mixed = random.shuffled(cards)
println(sorted(mixed), cards, random.choice(cards) in cards, len(random.sample(cards, 2)))
println(random.chance(0), random.chance(1), len(random.token()), len(random.token(4)), random.token() != random.token())
try: random.choice(['a'][1:])
except error: println(error)
try: random.sample(cards, 5)
except error: println(error)
";
    let expected = "true true\n[995, 675, 639, 665, 665] \
                    [0.872773938745132, 0.060752079492816136, 0.1044357892428116]\n[true, true, true, true, true, true]\n5 true\n\
                    [\"a\", \"b\", \"c\", \"d\"] [\"a\", \"b\", \"c\", \"d\"] true 2\n\
                    false true 32 8 true\n\
                    an empty list has nothing to choose\n\
                    a sample of 5 needs more than the 4 values of the list\n";
    assert_levels(
        "std_random",
        [
            ("high", high, expected),
            (
                "medium",
                "import std.random
fn main() throws {
    let dice = random.between(1, 6)
    println(dice >= 1 && dice <= 6)
    println(random.choice([3, 3]))
}
",
                "true\n3\n",
            ),
            (
                "low",
                "import std.random
fn main() throws {
    let part: f64 = random.fraction();
    println(part >= 0.0 && part < 1.0);
}
",
                "true\n",
            ),
        ],
    );
}

/// Each thread has numbers of its own, so none waits for another.
#[test]
fn threads_have_their_own_random_numbers() {
    let text = "levelDefine: high
import std.random
fn some(seed):
    if seed > 0: random.seed(seed)
    return [random.between(1, 1000000) for i in range(4)]
a = async some(0)
b = async some(0)
c = async some(3)
d = async some(3)
println(await a != await b, await c == await d)
";
    let out = with_files("random_threads", &[("t.aion", text)], &["run", "t.aion"]);
    assert_eq!(stdout(&out), "true true\n", "{}", stderr(&out));
}

#[test]
fn std_path_takes_paths_apart() {
    let high = "import std.path
for text in ['a/b/song.tar.gz', 'song', '/', '/song.mp3', 'a/b/', '.hidden', 'a/.', '', 'a//b', 'x.']:
    println([path.name(text), path.folder(text), path.stem(text), path.extension(text)])
println(path.join('a', 'b'), path.join('a/', 'b'), path.join('', 'b'), path.join('a', ''), path.join('a', '/b'))
println(path.is_absolute('//a/b'), path.is_absolute('a'), path.is_absolute(path.absolute('a')), path.name(path.absolute('a/b')))
";
    let expected = r#"["song.tar.gz", "a/b", "song.tar", "gz"]
["song", "", "song", ""]
["", "/", "", ""]
["song.mp3", "/", "song", "mp3"]
["b", "a", "b", ""]
[".hidden", "", ".hidden", ""]
[".", "a", ".", ""]
["", "", "", ""]
["b", "a", "b", ""]
["x.", "", "x", ""]
a/b a/b b a /b
true false true b
"#;
    assert_levels(
        "std_path",
        [
            ("high", high, expected),
            (
                "medium",
                "import std.path\nfn main() { println(path.extension(\"a/b.txt\")) }\n",
                "txt\n",
            ),
            (
                "low",
                "import std.path\nfn main() { println(path.join(\"a\", \"b.txt\")); }\n",
                "a/b.txt\n",
            ),
        ],
    );
}

#[test]
fn std_io_works_with_folders() {
    let high = "import std.io
import std.time
io.create_folder('music/rock/old')
io.create_folder('music/rock')
io.write_file('music/rock/song.txt', 'la la')
io.write_file('music/list.txt', 'one')
println(io.exists('music'), io.is_folder('music'), io.is_file('music'), io.exists('none'), io.is_file('music/list.txt'))
println(io.file_size('music/rock/song.txt'), time.now() - io.modified('music/list.txt') < 60)
println(io.walk('music'), io.list_folder('music'))
io.copy_file('music/rock/song.txt', 'music/copy.txt')
io.rename('music/copy.txt', 'music/list.txt')
println(io.read_file('music/list.txt'), io.exists('music/copy.txt'))
io.rename('music/rock', 'music/pop')
println(io.walk('music'), len(io.current_folder()) > 0)
for attempt in range(8):
    try:
        if attempt == 0: io.delete_folder('music')
        elif attempt == 1: io.file_size('none')
        elif attempt == 2: io.copy_file('music/list.txt', 'music/../music/list.txt')
        elif attempt == 3: io.create_folder('music/list.txt/deep')
        elif attempt == 4: io.rename('none', 'other')
        elif attempt == 5: io.copy_file('music/pop', 'other')
        elif attempt == 6: io.create_folder('music/list.txt')
        else: io.delete_folder('music/list.txt', true)
        println('no error', attempt)
    except error: println(str(error).split(': ')[0])
println(io.read_file('music/list.txt'))
io.delete_folder('music', true)
println(io.exists('music'))
";
    let expected = "true true false false true\n5 true\n\
                    [\"music/list.txt\", \"music/rock/song.txt\"] [\"list.txt\", \"rock\"]\n\
                    la la false\n[\"music/list.txt\", \"music/pop/song.txt\"] true\n\
                    cannot delete \"music\"\ncannot read \"none\"\n\
                    cannot copy \"music/list.txt\"\ncannot create \"music/list.txt/deep\"\n\
                    cannot rename \"none\"\ncannot copy \"music/pop\"\n\
                    cannot create \"music/list.txt\"\ncannot delete \"music/list.txt\"\n\
                    la la\nfalse\n";
    assert_levels(
        "std_io_folders",
        [
            ("high", high, expected),
            (
                "medium",
                "import std.io
fn main() throws {
    io.create_folder(\"a/b\")
    println(io.is_folder(\"a/b\"))
    io.delete_folder(\"a\", true)
    println(io.exists(\"a\"))
}
",
                "true\nfalse\n",
            ),
            (
                "low",
                "import std.io
fn main() throws {
    io.write_file(\"a.txt\", \"four\");
    let size: i64 = io.file_size(\"a.txt\");
    println(size);
}
",
                "4\n",
            ),
        ],
    );
}

/// Deleting a folder deletes the links in it, and never what they lead to.
#[cfg(unix)]
#[test]
fn deleting_a_folder_leaves_what_its_links_lead_to() {
    let dir = workdir("delete_links");
    fs::create_dir_all(dir.join("kept/inner")).unwrap();
    fs::write(dir.join("kept/inner/file.txt"), "kept").unwrap();
    fs::create_dir_all(dir.join("gone")).unwrap();
    std::os::unix::fs::symlink("../kept", dir.join("gone/link")).unwrap();
    std::os::unix::fs::symlink("nowhere", dir.join("gone/broken")).unwrap();
    std::os::unix::fs::symlink("kept", dir.join("outer")).unwrap();
    let text = "import std.io
println(io.walk('gone'))
io.delete_folder('gone', true)
io.delete_folder('outer', true)
println(io.exists('gone'), io.exists('outer'), io.read_file('kept/inner/file.txt'))
";
    fs::write(dir.join("t.aion"), text).unwrap();
    let out = aion(&dir, &["run", "t.aion"]);
    let expected = "[\"gone/broken\", \"gone/link\"]\nfalse false kept\n";
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
}

#[test]
fn std_env_reads_variables() {
    let dir = workdir("env_get");
    let text = "import std.env
println(env.get('AION_TEST_A'), env.get('AION_TEST_B', 'other'), env.has('AION_TEST_A'), env.has('AION_TEST_B'))
println('[' + env.get('AION_TEST_EMPTY', 'other') + ']', env.has('AION_TEST_EMPTY'))
";
    fs::write(dir.join("t.aion"), text).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_aion"))
        .args(["run", "t.aion"])
        .current_dir(&dir)
        .env("AION_TEST_A", "olá")
        .env("AION_TEST_EMPTY", "")
        .env_remove("AION_TEST_B")
        .output()
        .unwrap();
    assert_eq!(
        stdout(&out),
        "olá other true false\n[] true\n",
        "{}",
        stderr(&out)
    );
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

#[test]
fn std_process_runs_programs() {
    let dir = workdir("std_process");
    fs::write(dir.join("helper.aion"), HELPER).unwrap();
    let built = aion(&dir, &["build", "helper.aion", "-o", "helper.exe"]);
    assert!(built.status.success(), "{}", stderr(&built));
    fs::create_dir(dir.join("inside")).unwrap();
    fs::write(dir.join("inside/only.txt"), "").unwrap();
    let text = r#"import std.process
import std.path
helper = path.absolute('helper.exe')
strange = ['', 'a b', '"quoted"', 'back\\', 'a\\"b c\\\\', '$HOME', '%PATH%', '*', 'olá', '&& echo no']
found = process.run(helper, ['args'] + strange)
println(found.output == str(strange) + '\n', found.code, found.ok())
println(process.run(helper, ['echo'], 'hello\n'))
println(process.run(helper, ['fail', '7']))
crash = process.run(helper, ['crash'])
println(crash.code, crash.ok(), crash.errors.starts_with('panic: '), crash.output == '')
println(len(process.run(helper, ['much'], 'x').output))
println(process.run(helper, ['folder'], '', 'inside').output.trim())
try: process.run('no-such-program-here', [])
except error: println(str(error).split(': ')[0])
try: process.run('some.BAT', ['x'])
except error: println(error)
child = process.start(helper, ['args', 'from a child'])
println(child.wait(), child.wait(), child.is_running())
busy = process.start(helper, ['forever'])
println(busy.is_running())
busy.stop()
println(busy.wait() != 0, busy.is_running())
busy.stop()
println(process.id() > 0)
print('the end')
process.exit(3)
"#;
    fs::write(dir.join("t.aion"), text).unwrap();
    let out = aion(&dir, &["run", "t.aion"]);
    let script = if cfg!(windows) {
        "scripts of `cmd` do not take arguments safely; start `cmd` with them"
    } else {
        "No such file or directory"
    };
    let expected = format!(
        "true 0 true\n\
        Output(code: 0, output: \"got hello!\\n\", errors: \"\")\n\
        Output(code: 7, output: \"partly\", errors: \"\")\n\
        101 false true true\n3000000\n[\"only.txt\"]\n\
        cannot start \"no-such-program-here\"\n\
        cannot start \"some.BAT\": {script}\n\
        [\"from a child\"]\n0 0 false\ntrue\ntrue false\ntrue\nthe end"
    );
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
    assert_eq!(out.status.code(), Some(3));
}

#[test]
fn programs_run_from_many_threads() {
    let dir = workdir("process_threads");
    fs::write(dir.join("helper.aion"), HELPER).unwrap();
    let built = aion(&dir, &["build", "helper.aion", "-o", "helper.exe"]);
    assert!(built.status.success(), "{}", stderr(&built));
    let text = "import std.process
import std.path
fn ask(helper, n):
    return process.run(helper, ['echo'], str(n)).output.trim()
helper = path.absolute('helper.exe')
tasks = [async ask(helper, n) for n in range(12)]
println([await task for task in tasks] == ['got ' + str(n) + '!' for n in range(12)])
";
    fs::write(dir.join("t.aion"), text).unwrap();
    let out = aion(&dir, &["run", "t.aion"]);
    assert_eq!(stdout(&out), "true\n", "{}", stderr(&out));
}

#[test]
fn std_net_connects_programs() {
    let high = "import std.net
fn answer(client):
    while true:
        try: line = client.read_line()
        except error: break
        client.send('you said ' + line + '\\n')
    client.close()
fn serve(server, count):
    tasks = []
    for i in range(count): tasks.append(async answer(server.accept()))
    for task in tasks: await task
fn talk(port, name):
    connection = net.connect('localhost', port)
    connection.send(name + '\\r\\nsecond ' + name + '\\nrest')
    first = connection.read_line()
    connection.finish()
    return first + '|' + connection.read_all()
server = net.listen(0)
port = server.port()
serving = async serve(server, 5)
tasks = [async talk(port, 'olá ' + str(n)) for n in range(5)]
for task in tasks: println((await task).replace('\\n', '/'))
await serving
println(port > 0, server.address() == '127.0.0.1:' + str(port))
server.close()
try: net.connect('127.0.0.1', port)
except error: println(str(error).split(': ')[0] == 'cannot connect to \"127.0.0.1:' + str(port) + '\"')
";
    let expected = "you said olá 0|you said second olá 0/you said rest/\n\
                    you said olá 1|you said second olá 1/you said rest/\n\
                    you said olá 2|you said second olá 2/you said rest/\n\
                    you said olá 3|you said second olá 3/you said rest/\n\
                    you said olá 4|you said second olá 4/you said rest/\n\
                    true true\ntrue\n";
    assert_levels(
        "std_net",
        [
            ("high", high, expected),
            (
                "medium",
                "import std.net
import std.string
fn void greet(server: net.Server) throws {
    let client = server.accept()
    client.send(\"hi\\n\")
    client.close()
}
fn main() throws {
    let server = net.listen(0)
    let task = async greet(server)
    let connection = net.connect(\"127.0.0.1\", server.port())
    println(connection.read_line())
    await task
    connection.close()
}
",
                "hi\n",
            ),
            (
                "low",
                "import std.net
fn void send(server: net.Server) throws {
    let client: net.Connection = server.accept();
    var bytes: [u8; 4] = [0, 255, 10, 7];
    unsafe { client.write(bytes[..]); }
    client.close();
}
fn main() throws {
    let server: net.Server = net.listen(0);
    let task: Task[void] = async send(server);
    let connection: net.Connection = net.connect(\"127.0.0.1\", server.port());
    var bytes: [u8; 16] = [0; 16];
    var total: i64 = 0;
    while true {
        var count: i64 = 0;
        unsafe { count = connection.read(bytes[total..]); }
        if count == 0 { break; }
        total += count;
    }
    println(\"{total} {bytes[1]} {bytes[3]}\");
    await task;
}
",
                "4 255 7\n",
            ),
        ],
    );
}

#[test]
fn connections_fail_and_end_clearly() {
    let text = "levelDefine: high
import std.net
import std.time
fn wait_for(server): return server.accept()
fn read(connection): return connection.read_line()
fn attempt(what, server, connection):
    if what == 0: net.connect('127.0.0.1', 70000)
    elif what == 1: net.connect('no-such-host.invalid', 80)
    elif what == 2: connection.read_line()
    elif what == 3: connection.send('x')
    elif what == 4: net.listen(server.port())
    else: server.accept()
server = net.listen(0)
connection = net.connect('127.0.0.1', server.port())
other = server.accept()
connection.limit(0.05)
start = time.monotonic()
for what in range(3):
    try: attempt(what, server, connection)
    except error: println(str(error).replace(str(server.port()), 'PORT').split(': ')[0] if what != 2 else error)
println(time.monotonic() - start >= 0.05)
connection.limit(0)
reading = async read(connection)
time.sleep(0.05)
connection.close()
connection.close()
try: await reading
except error: println(error)
try: attempt(3, server, connection)
except error: println(error)
try: attempt(4, server, connection)
except error: println(str(error).replace(str(server.port()), 'PORT').split(': ')[0])
try: println('[' + other.read_all() + ']')
except error: println(error)
waiting = async wait_for(server)
time.sleep(0.05)
server.close()
try: await waiting
except error: println(error)
try: attempt(5, server, connection)
except error: println(error)
";
    let out = with_files("net_fails", &[("t.aion", text)], &["run", "t.aion"]);
    let expected = "a port is a number from 1 to 65535, not 70000\n\
                    cannot connect to \"no-such-host.invalid:80\"\n\
                    nothing arrived in the time that the connection waits\ntrue\n\
                    the connection is closed\nthe connection is closed\n\
                    cannot listen at \"127.0.0.1:PORT\"\n[]\n\
                    the server is closed\nthe server is closed\n";
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
}

/// Both sides send more than the system keeps, so that each has to wait for the other.
#[test]
fn large_texts_cross_a_connection() {
    let text = "levelDefine: high
import std.net
fn serve(server):
    client = server.accept()
    text = client.read_all()
    client.send(text)
    client.close()
    return len(text)
server = net.listen(0)
task = async serve(server)
connection = net.connect('127.0.0.1', server.port())
text = 'água ' * 1000000
connection.send(text)
connection.finish()
println(connection.read_all() == text, await task)
small = async serve(server)
connection = net.connect('127.0.0.1', server.port())
connection.send('x' * 2000000)
try: connection.finish()
except error: println(error)
println(await small)
try: println(len(connection.read_line()))
except error: println(error)
";
    let out = with_files("net_large", &[("t.aion", text)], &["run", "t.aion"]);
    let expected = "true 5000000\n2000000\n\
                    a line has more than 1048576 bytes\n";
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
}

/// What the program does not use of the library stays out of it. On macOS, the parts of a file
/// are so large that small programs have the same size.
#[cfg(not(target_os = "macos"))]
#[test]
fn executables_have_only_the_parts_they_use() {
    let dir = workdir("small_programs");
    let size = |name: &str, text: &str| {
        fs::write(dir.join("t.aion"), text).unwrap();
        let built = aion(&dir, &["build", "t.aion", "-o", name]);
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
                "t.aion",
                "levelDefine: low\nextern \"C\" from \"leave.c\" { fn leave(); }\nfn main() { unsafe { leave(); } }\n",
            ),
        ],
        &["run", "t.aion"],
    );
    let code = if cfg!(windows) { 70007 } else { 70007 & 255 };
    assert_eq!(out.status.code(), Some(code), "{}", stderr(&out));
}

#[test]
fn a_line_of_the_longest_length_arrives() {
    let text = "levelDefine: high
import std.net
import std.string
fn give(port, extra):
    connection = net.connect('127.0.0.1', port)
    connection.send(string.repeat('x', 1048576 + extra) + '\\n')
    connection.close()
server = net.listen(0)
for extra in range(2):
    sending = async give(server.port(), extra)
    connection = server.accept()
    try: println(len(connection.read_line()))
    except error: println(error)
    connection.close()
    try: await sending
    except error: pass
";
    let out = with_files("longest_line", &[("t.aion", text)], &["run", "t.aion"]);
    assert_eq!(
        stdout(&out),
        "1048576\na line has more than 1048576 bytes\n",
        "{}",
        stderr(&out)
    );
}

/// The system keeps a program that ended until someone asks how it did.
#[test]
#[cfg(target_os = "linux")]
fn programs_that_nobody_waits_for_leave_nothing_behind() {
    let text = "levelDefine: high
import std.process
import std.time
for i in range(5): process.start('true', [])
time.sleep(0.3)
last = process.start('true', [])
last.wait()
found = process.run('sh', ['-c', 'cat /proc/[0-9]*/stat 2>/dev/null | grep -c \") Z ' + str(process.id()) + ' \"'])
println(found.output.trim())
";
    let out = with_files("no_zombies", &[("t.aion", text)], &["run", "t.aion"]);
    // The last one ended after the others were looked at, but `wait` asked for it.
    assert_eq!(stdout(&out), "0\n", "{}", stderr(&out));
}

/// A signal that arrives while a connection is being made does not mean that it is there.
#[test]
#[cfg(target_os = "linux")]
fn signals_do_not_make_a_connection_look_ready() {
    let c = r#"#include <arpa/inet.h>
#include <fcntl.h>
#include <signal.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/time.h>
static void ignore(int number) { (void)number; }
/* The port of a server that has no room for more connections. */
int full_server(void) {
    struct sockaddr_in at = {.sin_family = AF_INET};
    at.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    socklen_t size = sizeof at;
    int server = socket(AF_INET, SOCK_STREAM, 0);
    bind(server, (struct sockaddr *)&at, size);
    listen(server, 0);
    getsockname(server, (struct sockaddr *)&at, &size);
    for (int i = 0; i < 4; i++) {
        int other = socket(AF_INET, SOCK_STREAM | SOCK_NONBLOCK, 0);
        connect(other, (struct sockaddr *)&at, size);
    }
    struct sigaction action;
    memset(&action, 0, sizeof action);
    action.sa_handler = ignore;
    sigaction(SIGALRM, &action, NULL);
    struct itimerval often = {{0, 20000}, {0, 20000}};
    setitimer(ITIMER_REAL, &often, NULL);
    return ntohs(at.sin_port);
}
"#;
    let text = "levelDefine: low
import std.net
extern \"C\" from \"full.c\" { fn i32 full_server(); }
fn attempt(port: i64) throws { let made: net.Connection = net.connect(\"127.0.0.1\", port, 0.3); println(made.address()); }
fn main() {
    var port: i64 = 0;
    unsafe { port = full_server() as i64; }
    try { attempt(port); } catch error { println(\"no connection\"); }
}
";
    let out = with_files(
        "signals_connect",
        &[("full.c", c), ("t.aion", text)],
        &["run", "t.aion"],
    );
    assert_eq!(stdout(&out), "no connection\n", "{}", stderr(&out));
}

/// What a function keeps in its variables can be larger than the reserve of the stack.
#[test]
fn functions_with_large_variables_report_a_stack_overflow() {
    for size in [1000, 100_000, 200_000] {
        let text = format!(
            "levelDefine: low
fn i64 deep(n: i64) {{
    var room: [u8; {size}] = [0; {size}];
    room[n % 10] = 1;
    return deep(n + 1) + room[3] as i64;
}}
fn main() {{ println(deep(0)); }}
"
        );
        let out = with_files(
            &format!("large_frames_{size}"),
            &[("t.aion", &text)],
            &["run", "t.aion"],
        );
        assert_eq!(out.status.code(), Some(101), "{size}: {}", stderr(&out));
        assert!(
            stderr(&out).contains("panic: stack overflow in `deep`"),
            "{size}: {}",
            stderr(&out)
        );
    }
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
fn check_sees_every_file_that_is_open_in_an_editor() {
    let files = [
        ("main.aion", "levelDefine: high\nimport lib\nimport a.b\n"),
        ("lib.aion", "levelDefine: high\npublic fn old(): return 1\n"),
        (
            "a/b.aion",
            "levelDefine: high\npublic fn kept(): return 2\n",
        ),
    ];
    with_files("open_files", &files, &["check", "main.aion"]);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("open_files");
    let whole = dir.join("lib.aion");
    let main = "import lib\nimport a.b\nimport fresh\nprintln(lib.new(), b.kept(), fresh.é())\n";
    let args = ["check", "main.aion", "--open-files"];
    let input = open_files(&[
        ("main.aion", main),
        (whole.to_str().unwrap(), "public fn new(): return 'olá'\n"),
        // Not on the disk yet.
        ("fresh.aion", "public fn é(): return 1\n"),
    ]);
    let out = aion_with_input(&dir, &args, &input);
    assert_eq!(stderr(&out), "");
    assert!(out.status.success());

    // Errors in them are found too, at their places.
    let input = open_files(&[
        ("main.aion", main),
        ("lib.aion", "public fn new(): return nope\n"),
        ("fresh.aion", "public fn é(): return 1\n"),
    ]);
    let out = aion_with_input(&dir, &args, &input);
    assert!(
        stderr(&out).contains("unknown name `nope`\n --> lib.aion:1:25\n"),
        "{}",
        stderr(&out)
    );

    let input = open_files(&[
        ("main.aion", "import lib\nprintln(lib.n)\n"),
        ("lib.aion", "public fn newest(): return 1\n"),
    ]);
    let args = ["complete", "main.aion", "--open-files", "--at", "2:14"];
    let out = aion_with_input(&dir, &args, &input);
    assert!(
        stdout(&out).contains("\"label\":\"newest\""),
        "{}",
        stderr(&out)
    );

    for input in ["", "x main.aion\n", "9 main.aion\nab", "1 main.aion\né"] {
        let out = aion_with_input(&dir, &["check", "main.aion", "--open-files"], input);
        assert_eq!(out.status.code(), Some(1), "{input:?}");
        assert!(
            stderr(&out).starts_with("error: standard input does not have the open files"),
            "{input:?}: {}",
            stderr(&out)
        );
    }
    let out = aion(&dir, &["check", "main.aion", "--open-files", "--stdin"]);
    assert_eq!(out.status.code(), Some(2));
}

/// Found by the fuzzer: both used to end the compiler.
#[test]
fn several_variables_outside_functions_get_values_at_once() {
    let medium = "levelDefine: medium
import std.string
fn (int, int) ends() { return (4, 19) }
let (low, high) = ends()
var (a, b) = (low + 1, \"b\")
fn main() { a += high; println(\"{low} {high} {a} {b}\") }
";
    let out = with_files("unpack_globals", &[("t.aion", medium)], &["run", "t.aion"]);
    assert_eq!(stdout(&out), "4 19 24 b\n", "{}", stderr(&out));
    let low = "levelDefine: low
let (x: i32, y: i32) = (2, 3);
fn main() { println(x); }
";
    let found = errors_with_files("unpack_globals_low", &[("t.aion", low)], "t.aion");
    assert!(
        found.contains(
            "error: variables outside functions get their values one by one in low-level files
 --> t.aion:2:1"
        ),
        "{found}"
    );
}
