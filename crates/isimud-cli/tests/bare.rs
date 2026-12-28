//! Tests of what programs without an operating system need. `scripts/test/kernel.sh` starts
//! whole kernels.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn folder(test: &str, text: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("bare_{test}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("t.imud"), format!("levelDefine: low\n{text}")).unwrap();
    dir
}

fn isimud(dir: &Path, args: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_isimud"));
    command.current_dir(dir).args(args).output().unwrap()
}

fn text_of(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace("\r\n", "\n")
}

fn run(test: &str, text: &str) -> String {
    let out = isimud(&folder(test, text), &["run", "t.imud"]);
    assert!(out.status.success(), "{}", text_of(&out.stderr));
    text_of(&out.stdout)
}

/// The errors of a program that must have some, with these options of `check`.
fn errors(test: &str, text: &str, options: &[&str]) -> String {
    let mut args = vec!["check", "t.imud"];
    args.extend(options);
    let out = isimud(&folder(test, text), &args);
    assert_eq!(out.status.code(), Some(1), "{text}");
    text_of(&out.stderr)
}

#[test]
fn asm_reads_and_changes_registers() {
    let body = if cfg!(target_arch = "x86_64") {
        r#"
        let a: u64 = 40;
        let b: u64 = 2;
        println(asm::<u64>("add rcx, rdx\nmov rax, rcx", out: "rax", rcx: a, rdx: b, changes: "rcx r10"));
        println(asm::<u8>("mov al, cl", out: "al", cl: 7 as u8));
        println(a);
        asm("nop");
        "#
    } else if cfg!(target_arch = "aarch64") {
        r#"
        let a: u64 = 40;
        let b: u64 = 2;
        println(asm::<u64>("add x9, x9, x10\nmov x0, x9", out: "x0", x9: a, x10: b, changes: "x9 x11"));
        println(asm::<u8>("mov w0, w9", out: "w0", w9: 7 as u8));
        println(a);
        asm("nop");
        "#
    } else {
        return;
    };
    let text = format!("fn main() {{ unsafe {{ {body} }} }}\n");
    assert_eq!(run("asm", &text), "42\n7\n40\n");
}

#[test]
fn volatile_access_works_on_plain_values() {
    let text = "import std.memory
fn main() {
    var x: u16 = 1;
    var on: bool = false;
    unsafe {
        memory.write_volatile(&x, 500);
        memory.write_volatile(&on, true);
        println(memory.read_volatile(&x));
        println(memory.read_volatile(&on));
    }
}\n";
    assert_eq!(run("volatile", text), "500\ntrue\n");
    let ir = isimud(
        &folder("volatile_ir", text),
        &["build", "t.imud", "--emit-llvm"],
    );
    let ir = text_of(&ir.stdout);
    assert!(ir.contains("store volatile i16 500"), "{ir}");
    assert!(ir.contains("load volatile i16"), "{ir}");

    let null = "import std.memory\nfn main() {\n    let p: *u8 = null;\n    unsafe { memory.write_volatile(p, 1); }\n}\n";
    let out = isimud(&folder("volatile_null", null), &["run", "t.imud"]);
    assert_eq!(out.status.code(), Some(101));
}

#[test]
fn wrong_asm_is_an_error() {
    let cases = [
        ("asm(\"nop\");", "`asm` needs `unsafe`"),
        ("unsafe { asm(); }", "needs the instructions"),
        (
            "unsafe { asm(\"nop\", 1); }",
            "each value goes in a register",
        ),
        ("unsafe { asm(\"{x}\"); }", "without values in it"),
        (
            "unsafe { asm(\"nop\", rax: 1.5); }",
            "`f64` does not go in a register",
        ),
        (
            "unsafe { asm(\"nop\", rax: 1, rax: 2); }",
            "`rax` already has a value",
        ),
        (
            "unsafe { asm(\"nop\", rax: 1, al: 2 as u8); }",
            "`al` is in the same register as `rax`",
        ),
        (
            "unsafe { asm(\"nop\", RAX: 1); }",
            "`RAX` is not the name of a register",
        ),
        (
            "unsafe { asm(\"nop\", changes: \"rax,rbx\"); }",
            "`rax,rbx` is not the name",
        ),
        (
            "unsafe { asm(\"nop\", out: \"rax\"); }",
            "a result needs both",
        ),
        (
            "unsafe { println(asm::<u64>(\"nop\")); }",
            "a result needs both",
        ),
        (
            "unsafe { println(asm::<f64>(\"nop\", out: \"rax\")); }",
            "`f64` does not go in a register",
        ),
        ("unsafe { println(asm(\"nop\")); }", "void"),
    ];
    for (index, (body, message)) in cases.iter().enumerate() {
        let text = format!("fn main() {{ let x: i32 = 1; println(x); {body} }}\n");
        let shown = errors(&format!("asm_{index}"), &text, &[]);
        assert!(shown.contains(message), "{body}\n{shown}");
    }
}

#[test]
fn a_function_named_asm_still_works() {
    assert_eq!(
        run(
            "own_asm",
            "fn i32 asm(x: i32) { return x + 1; }\nfn main() { println(asm(1)); }\n"
        ),
        "2\n"
    );
}

#[test]
fn functions_go_in_the_section_they_name() {
    let text = "extern \"C\" section \".text.boot\" fn first() {}\npublic extern \"C\" fn start() { first(); }\n";
    for target in ["x86_64-none", "aarch64-none"] {
        let dir = folder(&format!("section_{target}"), text);
        let args = ["build", "t.imud", "--emit-llvm", "--target", target];
        let out = isimud(&dir, &args);
        assert!(out.status.success(), "{}", text_of(&out.stderr));
        let ir = text_of(&out.stdout);
        assert!(ir.contains("section \".text.boot\""), "{ir}");
        assert!(!ir.contains("@main"), "{ir}");
    }
    let wrong = errors(
        "section_name",
        "extern \"C\" section \"a b\" fn f() {}\nfn main() {}\n",
        &[],
    );
    assert!(
        wrong.contains("`a b` is not the name of a section"),
        "{wrong}"
    );
}

#[test]
fn what_needs_a_system_is_an_error_without_one() {
    let cases = [
        (
            "println(1);",
            "`print` and `println` need an operating system",
        ),
        (
            "let x: f64 = 1.5;",
            "numbers with a fraction are not available",
        ),
        ("let x: i128 = 1;", "numbers of 128 bits are not available"),
        ("let x: string = \"a\";", "strings need an operating system"),
        (
            "let x: list[i32] = [1];",
            "lists and maps need an operating system",
        ),
        (
            "let x: *u8 = memory.alloc::<u8>(1);",
            "take or give back memory need an operating system",
        ),
        (
            "io.stdout();",
            "functions such as `stdout` need an operating system",
        ),
        (
            "let x: bool = b\"a\" == b\"b\";",
            "arrays and views cannot be compared",
        ),
        (
            "try { throw \"a\"; } catch {}",
            "errors need an operating system",
        ),
    ];
    for (index, (body, message)) in cases.iter().enumerate() {
        let text = format!(
            "import std.io\nimport std.memory\nimport std.string\npublic extern \"C\" fn start() {{\n    {body}\n}}\n"
        );
        let test = format!("missing_{index}");
        let shown = errors(&test, &text, &["--target", "x86_64-none"]);
        assert!(shown.contains(message), "{body}\n{shown}");
        assert!(shown.contains("t.imud:6:"), "{body}\n{shown}");
    }
    let handler = errors(
        "handler",
        "public extern \"C\" fn isimud_panic(x: i32) {}\n",
        &["--module"],
    );
    assert!(
        handler.contains("this name is for what handles panics"),
        "{handler}"
    );
}

#[test]
fn targets_have_names() {
    let dir = folder("targets", "public extern \"C\" fn start() {}\n");
    let checked = isimud(&dir, &["check", "t.imud", "--target", "aarch64-none"]);
    assert!(checked.status.success());
    for (args, message) in [
        (
            &["build", "t.imud", "--target", "z80"][..],
            "unknown target `z80`",
        ),
        (&["build", "t.imud", "--target"], "`--target` needs a name"),
        (
            &["build", "t.imud", "--shared", "--target", "x86_64-none"],
            "cannot be combined",
        ),
    ] {
        let out = isimud(&dir, args);
        assert_eq!(out.status.code(), Some(2));
        assert!(text_of(&out.stderr).contains(message));
    }
    let dir = folder("targets_empty", "fn main() {}\n");
    let out = isimud(&dir, &["build", "t.imud", "--target", "x86_64-none"]);
    assert!(text_of(&out.stderr).contains("nothing could start or call it"));
}

#[test]
fn what_no_function_uses_needs_no_runtime() {
    let text = "import std.string\nstruct S { x: string }\nstruct T { s: S, y: f64 }\npublic extern \"C\" fn start() {}\n";
    let dir = folder("unused", text);
    let args = ["build", "t.imud", "--emit-llvm", "--target", "x86_64-none"];
    let ir = text_of(&isimud(&dir, &args).stdout);
    assert!(
        ir.contains("@\"start\"") && !ir.contains("@isimud.equal."),
        "{ir}"
    );
    let text =
        "import std.io\npublic extern \"C\" fn start() {\n    let f: fn i64() = &io.stdout;\n}\n";
    let shown = errors("runtime_address", text, &["--target", "x86_64-none"]);
    assert!(
        shown.contains("`stdout` has no address that C can call"),
        "{shown}"
    );
}

/// All that a program without an operating system can use.
const WIDE: &str = r#"import std.memory
enum Shape { Dot, Box(w: i32, h: i32) }
struct P { a: u8, b: i64 }
struct Big { v: [u64; 300], p: P }
fn i32 area(s: Shape) { match s { Dot => { return 0; }, Box(w, h) => { return w * h; } } }
fn Big make(x: u64) { return Big(v: [x; 300], p: P(a: 1, b: 2)); }
extern "C" fn i32 twice(x: i32) { return x * 2; }
public extern "C" fn i64 _start() {
    var b: Big = make(3);
    let c: Big = b;
    b.v[1] = 9;
    var total: i64 = c.v[1] as i64;
    if P(a: 1, b: 2) == c.p { total += 1; }
    if Shape.Dot == Shape.Box(1, 2) { total += 100; }
    total += area(Shape.Box(3, 4)) as i64;
    let f: fn i32(i32) = &twice;
    unsafe {
        total += f(4) as i64;
        memory.copy(&b, &b, 1);
        let view: []u64 = b.v[1..5];
        for x in view { total += x as i64; }
        total += *(&b.v[0]) as i64;
        total += memory.size_of::<Big>();
    }
    for i in 0..3 { defer { total += 1; }; if i == 1 { continue; } }
    total = total / 2 % 7 - (total as i32) as i64;
    return total;
}
"#;

#[test]
fn the_rest_of_the_language_needs_only_the_small_runtime() {
    let runtime = include_str!("../../../library/runtime/isimud_rt_bare.c");
    for target in ["x86_64-none", "aarch64-none"] {
        let dir = folder(&format!("wide_{target}"), WIDE);
        let out = isimud(
            &dir,
            &["build", "t.imud", "--emit-llvm", "--target", target],
        );
        assert!(out.status.success(), "{}", text_of(&out.stderr));
        for line in text_of(&out.stdout).lines() {
            let used = line.split("@isimud_rt_").nth(1);
            let Some(used) = used.filter(|_| line.starts_with("  ")) else {
                continue;
            };
            let end = used.find(|c: char| !c.is_ascii_alphanumeric() && c != '_');
            let name = format!("isimud_rt_{}", &used[..end.unwrap_or(used.len())]);
            assert!(
                runtime.contains(&name),
                "the runtime has no `{name}`: {line}"
            );
        }
        assert!(!text_of(&out.stdout).contains("@isimud.list."));
    }
    // The same code gives the same result with a system.
    let text = WIDE.replace("public extern \"C\" fn i64 _start", "fn i64 go");
    assert_eq!(
        run("wide", &format!("{text}\nfn main() {{ println(go()); }}\n")),
        "-2464\n"
    );
}

#[test]
fn variables_outside_functions_are_shared() {
    let text = "import other

struct Point { x: i32, y: i64 }

let PRIMES: [u8; 4] = [2, 3, 5, 7];
var count: i64 = -1;
var points: [Point; 2] = [Point(x: 1, y: 2); 2];
var text: []u8 = b\"hi\";
var next: *Point = null;
var room: [u64; 1000] = [0; 1000];
var ready: bool = true;
var half: f32 = 0.5;
let LOW: [f64; 2] = [-1.25, -0.0];
let SMALL: f32 = -2.5;
let LEAST: i8 = -128;
var change: fn i32(i32) = &twice;
var device: *u8 = 4096 as *u8;
var table: [[i32; 2]; 2] = [[1, 2], [3, 4]];

extern \"C\" fn i32 twice(x: i32) { return x * 2; }

fn add(by: i64) { unsafe { count += by; } }

fn main() {
    println(PRIMES);
    println(PRIMES[2]);
    for prime in PRIMES { print(prime); }
    println(len(PRIMES));
    add(5);
    add(6);
    unsafe {
        println(count);
        points[1].x = 9;
        next = &points[1];
        next.y = 8;
        println(points);
        println(text);
        room[999] = 4;
        println(room[999] + room[0]);
        println(ready);
        println(half);
        println(LOW);
        println(SMALL);
        println(LEAST);
        println(change(21));
        println(device as u64);
        let row: []i32 = table[1][0..2];
        row[0] = 30;
        println(table);
        let at: *i64 = &count;
        *at = 100;
        println(count);
    }
    other.show();
}\n";
    let other =
        "levelDefine: low\nvar count: i32 = 7;\npublic fn show() { unsafe { println(count); } }\n";
    let dir = folder("globals", text);
    fs::write(dir.join("other.imud"), other).unwrap();
    let out = isimud(&dir, &["run", "t.imud"]);
    assert_eq!(text_of(&out.stderr), "");
    assert_eq!(
        text_of(&out.stdout),
        "[2, 3, 5, 7]\n5\n23574\n10\n[Point(x: 1, y: 2), Point(x: 9, y: 8)]\n\
         [104, 105]\n4\ntrue\n0.5\n[-1.25, -0.0]\n-2.5\n-128\n42\n4096\n[[1, 2], [30, 4]]\n100\n7\n"
    );
}

#[test]
fn wrong_variables_outside_functions_are_errors() {
    let cases = [
        (
            "let x: []u8 = b\"hi\";\nfn main() { x[0] = 65; }",
            "using `x`, which all functions share, needs `unsafe`",
        ),
        (
            "let x: []u8 = b\"hi\";\nfn main() { let y: []u8 = x; }",
            "using `x`, which all functions share, needs `unsafe`",
        ),
        (
            "struct S { v: []u8 }\nlet x: [S; 1] = [S(v: b\"hi\")];\nfn main() { x[0].v[0] = 65; }",
            "using `x`, which all functions share, needs `unsafe`",
        ),
        (
            "var x: i32 = 1;\nfn main() { println(x); }",
            "using `x`, which all functions share, needs `unsafe`",
        ),
        (
            "var x: i32 = 1;\nfn main() { x = 2; }",
            "using `x`, which all functions share, needs `unsafe`",
        ),
        (
            "let x: i32 = 1;\nfn main() { x = 2; }",
            "`x` is declared with `let` and cannot change",
        ),
        (
            "let x: i32 = 1;\nfn main() { let p: *i32 = &x; }",
            "`x` is declared with `let` and cannot change",
        ),
        (
            "var x = 1;\nfn main() {}",
            "variables need a type in low-level files",
        ),
        (
            "var x: i32 = true;\nfn main() {}",
            "expected `i32`, found `bool`",
        ),
        ("var x: i32 = 1 + 2;\nfn main() {}", "must be known"),
        (
            "fn i32 f() { return 1; }\nvar x: i32 = f();\nfn main() {}",
            "must be known",
        ),
        (
            "var x: i32 = 1;\nvar y: i32 = x;\nfn main() {}",
            "unknown name `x`",
        ),
        (
            "var x: i32 = 1;\nvar x: i32 = 1;\nfn main() {}",
            "`x` is already defined",
        ),
        (
            "fn x() {}\nvar x: i32 = 1;\nfn main() {}",
            "`x` is already defined",
        ),
        (
            "var x: i32 = 1;\nfn f(x: i32) {}\nfn main() {}",
            "`x` is also a parameter of `f`",
        ),
        (
            "var x: i32 = 1;\nfn main() { var x: i32 = 2; }",
            "`x` is already declared",
        ),
        (
            "import std.string\nvar x: string = \"a\";\nfn main() {}",
            "string",
        ),
        ("var x: list[i32] = [1];\nfn main() {}", "list"),
    ];
    for (index, (text, message)) in cases.iter().enumerate() {
        let shown = errors(&format!("global_{index}"), &format!("{text}\n"), &[]);
        assert!(shown.contains(message), "{text}\n{shown}");
    }
    let main = "import count\npublic extern \"C\" fn start() { count.next(); }\n";
    let dir = folder("global_medium", main);
    let count = "levelDefine: medium\nvar x = 1\npublic fn next() { x += 1; }\n";
    fs::write(dir.join("count.imud"), count).unwrap();
    let out = isimud(&dir, &["check", "t.imud", "--target", "x86_64-none"]);
    let shown = text_of(&out.stderr);
    assert!(
        shown.contains("that are not in a low-level file need an operating system"),
        "{shown}"
    );
}
