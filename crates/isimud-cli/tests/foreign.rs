//! Tests with code in C and Rust: calling it, being called by it, and linking.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// An empty directory of this test's own with these files.
fn folder(test: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("foreign_{test}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    for (name, text) in files {
        let path = dir.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    dir
}

fn isimud(dir: &Path, args: &[&str]) -> Output {
    let mut args = args.to_vec();
    // One of the jobs of the CI compiles everything so.
    if std::env::var_os("ISIMUD_TEST_RELEASE").is_some() && matches!(args[0], "build" | "run") {
        args.insert(1, "--release");
    }
    let mut command = Command::new(env!("CARGO_BIN_EXE_isimud"));
    command.current_dir(dir).args(args).output().unwrap()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).replace('\\', "/")
}

/// The output of a program that must work.
fn output(out: &Output) -> String {
    assert!(out.status.success(), "{}", stderr(out));
    assert_eq!(stderr(out), "");
    String::from_utf8(out.stdout.clone())
        .unwrap()
        .replace("\r\n", "\n")
}

fn run(test: &str, files: &[(&str, &str)]) -> String {
    output(&isimud(&folder(test, files), &["run", "main.imud"]))
}

/// The messages of the errors in a file at the low level.
fn errors(test: &str, text: &str) -> String {
    let files = [("main.imud", &*format!("levelDefine: low\n{text}"))];
    let out = isimud(&folder(test, &files), &["check", "main.imud"]);
    assert_eq!(out.status.code(), Some(1));
    stderr(&out)
}

fn clang() -> Command {
    Command::new(std::env::var_os("ISIMUD_CLANG").unwrap_or_else(|| "clang".into()))
}

fn succeed(command: &mut Command) {
    let out = command.output().unwrap();
    assert!(out.status.success(), "{}", stderr(&out));
}

const MIXED_C: &str = r#"
#include <stdbool.h>
#include <stdint.h>
#include <stddef.h>

typedef struct { uint8_t kind; int64_t count; bool on; float weight; } Item;

int8_t negate(int8_t x) { return (int8_t)-x; }
uint16_t next(uint16_t x) { return (uint16_t)(x + 1); }
bool both(bool a, bool b) { return a && b; }
float half(float x) { return x / 2; }
double sum(int8_t a, uint8_t b, int16_t c, uint32_t d, int64_t e, float f, double g,
           bool h, uint64_t i, int8_t j) {
    return a + b + c + d + (double)e + f + g + h + (double)i + j;
}
void change(Item *item) { item->count += item->kind; item->on = !item->on; item->weight *= 2; }
size_t item_size(void) { return sizeof(Item); }
int64_t total(const int32_t *values, int64_t count) {
    int64_t sum = 0;
    for (int64_t i = 0; i < count; i++) sum += values[i];
    return sum;
}
void each(int32_t count, void (*visit)(void *, int32_t), void *data) {
    for (int32_t i = 0; i < count; i++) visit(data, i);
}
typedef int32_t (*Binary)(int32_t, int32_t);
static int32_t add(int32_t a, int32_t b) { return a + b; }
Binary find(bool exists) { return exists ? add : NULL; }
"#;

#[test]
fn a_program_calls_the_c_files_it_names() {
    let text = r#"levelDefine: low

import std.memory

extern "C" from "native/mixed.c" {
    fn i8 negate(x: i8);
    fn u16 next(x: u16)
    fn bool both(a: bool, b: bool)
    fn f32 half(x: f32)
    fn f64 sum(a: i8, b: u8, c: i16, d: u32, e: i64, f: f32, g: f64, h: bool, i: u64, j: i8)
    fn change(item: *Item)
    fn u64 item_size()
    fn i64 total(values: *i32, count: i64)
    fn each(count: i32, visit: fn(*u8, i32), data: *u8)
    fn fn i32(i32, i32) find(exists: bool)
}

struct Item { kind: u8, count: i64, on: bool, weight: f32 }

struct Table { run: fn i32(i32, i32) }

extern "C" fn add_to(data: *u8, value: i32) {
    unsafe {
        let sum: *i32 = data as *i32;
        *sum += value;
    }
}

extern "C" fn i32 times(a: i32, b: i32) { return a * b; }

fn main() {
    unsafe {
        println("{negate(100)} {negate(-128)} {next(65535)} {next(7)}");
        println("{both(true, true)} {both(true, false)} {half(3.0)}");
        println(sum(-1, 255, -300, 4000000000, -5, 0.5, 0.25, true, 7, -8));
        var item: Item = Item(kind: 5, count: 10, on: false, weight: 1.5);
        change(&item);
        println("{item} {item_size() as i64 == memory.size_of::<Item>()}");
        var values: [i32; 4] = [1, 2, 3, 4];
        println("{total(&values[0], 4)} {total(values[1..3] as *i32, 2)}");
        var sum_of: i32 = 0;
        each(5, &add_to, &sum_of as *u8);
        println(sum_of);
        let added: fn i32(i32, i32) = find(true);
        let table: Table = Table(run: &times);
        println("{added(2, 3)} {table.run(4, 5)} {find(false) == null} {added == null}");
    }
}
"#;
    assert_eq!(
        run("mixed", &[("main.imud", text), ("native/mixed.c", MIXED_C)]),
        "-100 -128 0 8\ntrue false 1.5\n3999999949.75\n\
         Item(kind: 5, count: 15, on: true, weight: 3.0) true\n10 5\n10\n5 20 true false\n"
    );
}

#[test]
fn a_program_calls_the_c_library() {
    let text = r#"levelDefine: low

extern "C" {
    fn i32 snprintf(into: *u8, size: u64, format: *u8, ...)
    fn u64 strlen(text: *u8)
    fn i32 abs(x: i32)
    fn qsort(base: *u8, count: u64, size: u64, compare: fn i32(*u8, *u8))
}

extern "C" fn i32 compare(a: *u8, b: *u8) {
    unsafe { return *(a as *i32) - *(b as *i32); }
}

fn main() {
    unsafe {
        var text: [u8; 64] = [0; 64];
        let small: i8 = -3;
        let half: f32 = 0.5;
        let format: []u8 = b"%d %d %.2f %lld\0";
        let big: i64 = 1099511627776;
        println(snprintf(&text[0], 64, format as *u8, small, true, half, big));
        println("{strlen(&text[0])} {text[..4]} {abs(-9)}");
        var values: [i32; 5] = [5, -2, 9, 0, 3];
        qsort(&values[0] as *u8, 5, 4, &compare);
        println(values);
    }
}
"#;
    assert_eq!(
        run("libc", &[("main.imud", text)]),
        "23\n23 [45, 51, 32, 49] 9\n[-2, 0, 3, 5, 9]\n"
    );
}

#[test]
fn other_levels_use_foreign_code_through_a_module() {
    let math = r#"levelDefine: low
namespace native.math

extern "C" from "math.c", "../native/math.c" { public fn i64 cube(x: i64) }

public fn i64 cubed(x: i64) { unsafe { return cube(x); } }
"#;
    let main = "import native.math\nprintln(math.cubed(3))\n";
    let c = "#include \"cube.h\"\nlong long cube(long long x) { return CUBE(x); }\n";
    let files = [
        ("native/math.imud", math),
        ("native/math.c", c),
        ("native/cube.h", "#define CUBE(x) ((x) * (x) * (x))\n"),
        ("main.imud", main),
    ];
    assert_eq!(run("module", &files), "27\n");

    let direct = "import native.math\nprintln(math.cube(3))\n";
    let dir = folder("module_direct", &files);
    fs::write(dir.join("main.imud"), direct).unwrap();
    let out = isimud(&dir, &["check", "main.imud"]);
    assert!(stderr(&out).contains("unsafe"), "{}", stderr(&out));
}

#[test]
fn c_calls_what_a_program_exports() {
    let text = r#"levelDefine: low

extern "C" from "caller.c" { fn i32 ask(x: i32) }

public extern "C" fn i32 answer(x: i32, exact: bool) {
    if exact { return x * 2; }
    return 0;
}

fn main() { unsafe { println(ask(21)); } }
"#;
    let c = "#include <stdbool.h>\nint answer(int, bool);\nint ask(int x) { return answer(x, true); }\n";
    assert_eq!(
        run("exports", &[("main.imud", text), ("caller.c", c)]),
        "42\n"
    );
}

#[test]
fn a_panic_ends_the_program_from_inside_c() {
    let text = r#"levelDefine: low
extern "C" from "caller.c" { fn call(run: fn()) }
extern "C" fn fail() { let none: [i32; 1] = [1]; var i: i64 = 1; println(none[i]); }
fn main() {
    unsafe { call(&fail); }
    println("not here");
}
"#;
    let c = "void call(void (*run)(void)) { run(); }\n";
    let dir = folder("panic", &[("main.imud", text), ("caller.c", c)]);
    let out = isimud(&dir, &["run", "main.imud"]);
    assert_eq!(out.status.code(), Some(101));
    assert_eq!(out.stdout, b"");
    assert!(stderr(&out).starts_with("panic: "), "{}", stderr(&out));
}

#[test]
fn calling_a_null_function_panics() {
    let text = "levelDefine: low\nfn main() {\n    let none: fn i32(i32) = null;\n    unsafe { println(none(1)); }\n}\n";
    let out = isimud(
        &folder("null", &[("main.imud", text)]),
        &["run", "main.imud"],
    );
    assert_eq!(out.status.code(), Some(101));
    assert!(stderr(&out).contains("null"), "{}", stderr(&out));
    assert!(stderr(&out).contains("main.imud:4:"), "{}", stderr(&out));
}

#[test]
fn a_program_uses_a_static_library_of_rust() {
    let rust = r#"
/// # Safety
/// `values` must lead to `count` values.
#[no_mangle]
pub unsafe extern "C" fn largest(values: *const i32, count: usize) -> i32 {
    let values = unsafe { std::slice::from_raw_parts(values, count) };
    let mut sorted = values.to_vec();
    sorted.sort();
    std::panic::catch_unwind(|| *sorted.last().unwrap()).unwrap_or(-1)
}
"#;
    let text = r#"levelDefine: low
extern "C" from "libshapes.a" { fn i32 largest(values: *i32, count: u64) }
fn main() {
    var values: [i32; 3] = [4, 11, 7];
    unsafe { println(largest(&values[0], 3)); }
}
"#;
    let dir = folder("rust", &[("main.imud", text), ("shapes.rs", rust)]);
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    succeed(Command::new(rustc).current_dir(&dir).args([
        "--edition=2021",
        "--crate-type=staticlib",
        "-Cpanic=unwind",
        "shapes.rs",
    ]));
    assert_eq!(output(&isimud(&dir, &["run", "main.imud"])), "11\n");
}

#[test]
fn c_uses_a_shared_library_of_isimud() {
    let text = r#"levelDefine: low
import std.string
import count

public extern "C" fn i64 fib(n: i64) {
    if n < 2 { return n; }
    return fib(n - 1) + fib(n - 2);
}

public extern "C" fn greet(times: i32) {
    for i in 0..times { println("hello {i} {count.next()}"); }
}

fn unused() {}
"#;
    let c = r#"
#include <stdint.h>
int64_t fib(int64_t);
void greet(int32_t);
int main(void) { greet(2); return fib(10) == 55 ? 0 : 1; }
"#;
    let count = r#"levelDefine: medium
var made = [7]
public fn int next() {
    made.append(len(made))
    return made[len(made) - 1] + made[0]
}
"#;
    let files = [("lib.imud", text), ("count.imud", count), ("host.c", c)];
    let dir = folder("shared", &files);
    let library = if cfg!(windows) {
        "lib.dll"
    } else {
        "liblib.so"
    };
    let library = if cfg!(target_os = "macos") {
        "liblib.dylib"
    } else {
        library
    };
    let built = isimud(&dir, &["build", "lib.imud", "--shared", "-o", library]);
    assert!(built.status.success(), "{}", stderr(&built));
    let linked = if cfg!(windows) { "lib.lib" } else { library };
    let exe = dir.join(format!("host{}", std::env::consts::EXE_SUFFIX));
    let mut command = clang();
    command.current_dir(&dir).arg("host.c").arg("-o").arg(&exe);
    let mut path = OsString::from(if cfg!(windows) { "" } else { "./" });
    path.push(linked);
    succeed(command.arg(path));
    let out = Command::new(&exe).current_dir(&dir).output().unwrap();
    assert_eq!(output(&out), "hello 0 8\nhello 1 9\n");

    let empty = "levelDefine: low\nfn main() {}\n";
    fs::write(dir.join("empty.imud"), empty).unwrap();
    let out = isimud(&dir, &["build", "empty.imud", "--shared"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("no `public extern \"C\" fn`"));
}

#[test]
fn what_is_missing_is_reported_where_it_is_named() {
    let text = "levelDefine: low\nextern \"C\" from \"no/file.c\", \"m; rm\" {}\nfn main() {}\n";
    let dir = folder("missing", &[("main.imud", text)]);
    // Editors check files whose libraries may not be built yet.
    assert!(isimud(&dir, &["check", "main.imud"]).status.success());
    let out = isimud(&dir, &["build", "main.imud"]);
    assert_eq!(out.status.code(), Some(1));
    let shown = stderr(&out);
    assert!(shown.contains("there is no file `no/file.c`"), "{shown}");
    assert!(shown.contains("main.imud:2:17"), "{shown}");
    assert!(
        shown.contains("`m; rm` is not the name of a library"),
        "{shown}"
    );
}

#[test]
fn declarations_that_c_cannot_have_are_errors() {
    let cases = [
        (
            "extern \"C\" { fn f(x: []u8) }",
            "`[]u8` cannot go to or come from C",
        ),
        (
            "extern \"C\" { fn i128 f() }",
            "`i128` cannot go to or come from C",
        ),
        (
            "struct P { x: i32 }\nextern \"C\" fn f(p: P) {}",
            "`P` cannot go to or come from C",
        ),
        (
            "import std.string\nextern \"C\" { fn f(x: string) }",
            "`string` cannot go to or come from C",
        ),
        (
            "fn f(run: fn([i32; 2])) {}",
            "`[i32; 2]` cannot go to or come from C",
        ),
        (
            "extern \"C\" fn f() throws {}",
            "an error cannot go through C",
        ),
        (
            "public extern \"C\" fn isimud_rt_x() {}",
            "C already has a `isimud_rt_x`",
        ),
        (
            "extern \"C\" { fn f() {} }",
            "this function is defined in another language",
        ),
        (
            "extern \"Rust\" { fn f() }",
            "unknown kind of function `Rust`",
        ),
        (
            "public extern \"C\" { fn f() }",
            "each function of the block is public or private",
        ),
        ("extern fn f() {}", "expected `\"C\"`"),
    ];
    for (index, (text, message)) in cases.iter().enumerate() {
        let shown = errors(
            &format!("error_{index}"),
            &format!("{text}\nfn main() {{}}\n"),
        );
        assert!(shown.contains(message), "{text}\n{shown}");
    }
    let calls = [
        ("abs(1);", "`abs` needs `unsafe`"),
        ("unsafe { println(abs()); }", "takes 1 argument"),
        (
            "unsafe { printf(); }",
            "`printf` takes 1 arguments or more, but 0 were given",
        ),
        (
            "unsafe { printf(null, b\"x\"); }",
            "`[]u8` cannot go to or come from C",
        ),
        (
            "let f: fn() = &plain;",
            "`plain` has no address that C can call",
        ),
        ("let f: fn() = null; f();", "needs `unsafe`"),
        ("let f: fn() = null; unsafe { f(1); }", "takes 0 arguments"),
        ("let f: fn() = &abs;", "expected"),
    ];
    for (index, (text, message)) in calls.iter().enumerate() {
        let text = format!(
            "extern \"C\" {{\n fn i32 abs(x: i32)\n fn i32 printf(f: *u8, ...)\n}}\nfn plain() {{}}\nfn main() {{ {text} }}\n"
        );
        let shown = errors(&format!("call_{index}"), &text);
        assert!(shown.contains(message), "{text}\n{shown}");
    }
}

#[test]
fn files_must_agree_about_the_functions_of_c() {
    let main = "levelDefine: low\nimport a\nimport b\nfn main() { a.f(); b.f(); }\n";
    let module = |body: &str| format!("levelDefine: low\n{body}\npublic fn f() {{}}\n");
    let check = |test: &str, a: &str, b: &str| {
        let (a, b) = (module(a), module(b));
        let files = [("main.imud", main), ("a.imud", &*a), ("b.imud", &*b)];
        isimud(&folder(test, &files), &["run", "main.imud"])
    };
    let abs = "extern \"C\" { fn i32 abs(x: i32) }";
    output(&check("agree", abs, abs));
    let wrong = "extern \"C\" { fn i64 abs(x: i64) }";
    let shown = stderr(&check("disagree", abs, wrong));
    assert!(
        shown.contains("`abs` of C has other types in another file"),
        "{shown}"
    );
    let declared = format!("levelDefine: low\nimport a\nimport b\n{abs}\nfn main() {{}}\n");
    let defined = module("public extern \"C\" fn i32 abs(x: i32) { return x; }");
    let files = [
        ("main.imud", &*declared),
        ("a.imud", &*defined),
        ("b.imud", &*defined),
    ];
    let shown = stderr(&isimud(
        &folder("twice_declared", &files),
        &["check", "main.imud"],
    ));
    assert!(
        shown.contains("two files define a function `abs` for C"),
        "{shown}"
    );
    let mine = "public extern \"C\" fn mine() {}";
    let shown = stderr(&check("twice", mine, mine));
    assert!(
        shown.contains("two files define a function `mine` for C"),
        "{shown}"
    );
}

#[test]
fn c_finds_wide_integers_inside_structs() {
    let c = "#include <stdint.h>
struct P { unsigned char small; __int128 big; };
int64_t look(const struct P *p) { return (int64_t)(p->big >> 64) + (int64_t)p->big; }
";
    let main = "levelDefine: low
struct P { small: u8, big: i128 }
extern \"C\" from \"p.c\" { fn i64 look(p: *P) }
fn main() {
    var p: P = P(small: 1, big: (5 as i128 << 64) + 77);
    unsafe { println(look(&p)); }
}
";
    assert_eq!(run("wide", &[("p.c", c), ("main.imud", main)]), "82\n");
}
