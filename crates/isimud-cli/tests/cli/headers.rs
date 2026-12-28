//! `isimud bind`, which writes the declarations of a C header in Isimud.

use super::*;

const HEADER: &str = r#"#ifndef STOCK_H
#define STOCK_H
#include <stddef.h>
#include <stdint.h>
#include "units.h"
#define STOCK_MAX 10
#define STOCK_FLAG (1u << 3)
#define STOCK_BIG 5000000000
#define STOCK_NAME "a \"stock\"\n"
#define STOCK_RATE (-2.5)
#define STOCK_TWICE(x) ((x) * 2)
#define STOCK_EMPTY
#define STOCK_WORD static
typedef struct stock stock;
typedef struct { double x, y; } point;
struct item { struct item *next; const char *name; int32_t amount; };
struct pair { int a; uint8_t bytes[4]; point place; int (*change)(void *, int); };
struct flags { int one : 3; };
#pragma pack(push, 1)
struct packed { char a; int b; };
#pragma pack(pop)
typedef struct { char a; } aligned __attribute__((aligned(16)));
union number { int whole; double part; };
enum color { RED, GREEN = 5, BLUE };
typedef enum { LOW = -1, HIGH } level;
typedef int (*visitor)(void *user, int code);
int stock_open(const char *path, stock **out);
void stock_each(int count, visitor visit, void *user);
size_t stock_length(const char *text);
point stock_middle(point a, point b);
double stock_area(const point *corner);
int stock_total(const struct pair *pair, enum color color, level level);
int stock_log(const char *format, ...);
int stock_match(int type, int in, int);
unsigned char stock_first(const unsigned char *text);
void stock_none(void);
_Bool stock_is(meters far);
extern int stock_count;
static inline int stock_inline(int x) { return x; }
#endif
"#;

const SOURCE: &str = r#"#include "stock.h"
#include <string.h>
void stock_each(int count, visitor visit, void *user) {
    for (int i = 0; i < count; i++) visit(user, i);
}
size_t stock_length(const char *text) { return strlen(text); }
double stock_area(const point *corner) { return corner->x * corner->y; }
int stock_total(const struct pair *pair, enum color color, level level) {
    return pair->a + pair->bytes[3] + pair->change(0, color) + level;
}
"#;

fn header(test: &str) -> PathBuf {
    let dir = workdir(test);
    fs::write(dir.join("stock.h"), HEADER).unwrap();
    fs::write(
        dir.join("units.h"),
        "typedef float meters;\nint units_all(void);\n",
    )
    .unwrap();
    fs::write(dir.join("stock.c"), SOURCE).unwrap();
    dir
}

#[test]
fn a_header_becomes_declarations() {
    let dir = header("headers_text");
    let out = isimud(&dir, &["bind", "stock.h", "--from", "stock.c"]);
    assert!(out.status.success(), "{}", stderr(&out));
    let text = stdout(&out).replace('\r', "");
    for line in [
        "extern \"C\" from \"stock.c\" {",
        "    public fn i32 stock_open(path: *u8, out: **stock)",
        "    public fn stock_each(count: i32, visit: fn i32(*u8, i32), user: *u8)",
        "    public fn u64 stock_length(text: *u8)",
        "    public fn f64 stock_area(corner: *point)",
        "    public fn i32 stock_total(pair: *pair, color: i32, level: i32)",
        "    public fn i32 stock_log(format: *u8, ...)",
        "    public fn i32 stock_match(type_: i32, in_: i32, value3: i32)",
        "    public fn u8 stock_first(text: *u8)",
        "    public fn stock_none()",
        "    public fn bool stock_is(far: f32)",
        "    public fn i32 units_all()",
        "public const STOCK_MAX: i32 = 10",
        "public const STOCK_FLAG: u32 = 8",
        "public const STOCK_BIG: i64 = 5000000000",
        "public const STOCK_RATE: f64 = -2.5",
        "public fn []u8 STOCK_NAME() {",
        "    return b\"a \\\"stock\\\"\\n\\0\"",
        "public const GREEN: i32 = 5",
        "public const LOW: i32 = -1",
        "    public bytes: [u8; 4]",
        "    public change: fn i32(*u8, i32)",
        "    public next: *item",
        "    private unknown: u8",
    ] {
        assert!(
            text.lines().any(|found| found == line),
            "{line}\n---\n{text}"
        );
    }
    // What is left out says why.
    for part in [
        "stock_middle",
        "stock_count",
        "stock_inline",
        "STOCK_TWICE",
        "flags",
        "packed",
        "aligned",
    ] {
        let is_told = |line: &str| line.starts_with("//") && line.contains(part);
        assert!(text.lines().any(is_told), "{part}\n---\n{text}");
    }
    assert!(!text.contains("max_align_t"), "{text}");
}

#[test]
fn a_program_can_use_the_declarations() {
    let dir = header("headers_run");
    let out = isimud(
        &dir,
        &["bind", "stock.h", "--from", "stock.c", "-o", "stock.imud"],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    let program = r#"levelDefine: low
import stock

extern "C" fn i32 show(user: *u8, code: i32) {
    println(code)
    return code * 100
}

fn main() {
    var corner: stock.point = stock.point(x: 2.0, y: 3.0)
    var bytes: [u8; 4] = [0, 0, 0, 7]
    var pair: stock.pair = stock.pair(a: 1, bytes: bytes, place: corner, change: &show)
    unsafe {
        stock.stock_each(2, &show, null)
        println(stock.stock_area(&corner))
        println(stock.stock_length(stock.STOCK_NAME() as *u8))
        println(stock.stock_total(&pair, stock.GREEN, stock.LOW))
    }
}
"#;
    fs::write(dir.join("main.imud"), program).unwrap();
    let out = isimud(&dir, &["run", "main.imud"]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(stdout(&out), "0\n1\n6.0\n10\n5\n507\n");
    // It already is as `isimud fmt` writes it.
    let out = isimud(&dir, &["fmt", "stock.imud", "--check"]);
    assert!(out.status.success(), "{}{}", stdout(&out), stderr(&out));
}

#[test]
fn headers_of_the_system_and_options_of_clang() {
    let dir = workdir("headers_system");
    let out = isimud(&dir, &["bind", "string.h"]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(stdout(&out).contains(" strlen("), "{}", stdout(&out));

    // Its functions are in another file on Linux.
    let out = isimud(&dir, &["bind", "math.h"]);
    assert!(stdout(&out).contains("fn f64 cos("), "{}", stdout(&out));

    fs::write(
        dir.join("a.h"),
        "#ifdef MORE\nint more(void);\n#endif\n#include <deep.h>\n",
    )
    .unwrap();
    fs::create_dir(dir.join("inc")).unwrap();
    fs::write(
        dir.join("inc/deep.h"),
        "typedef struct deep { int x; } deep;\n",
    )
    .unwrap();
    let out = isimud(&dir, &["bind", "a.h", "--", "-DMORE", "-Iinc"]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(stdout(&out).contains("fn i32 more()"), "{}", stdout(&out));

    // What comes before it is not part of it.
    fs::write(dir.join("b.h"), "int needs(size_t size);\n").unwrap();
    let out = isimud(&dir, &["bind", "b.h", "--", "-include", "stddef.h"]);
    assert!(out.status.success(), "{}", stderr(&out));
    let text = stdout(&out);
    assert!(text.contains("needs(size: u64)"), "{text}");
    assert!(!text.contains("struct"), "{text}");
}

#[test]
fn files_of_others_are_not_written_over() {
    let dir = header("headers_over");
    fs::write(dir.join("mine.imud"), "println(1)\n").unwrap();
    let out = isimud(&dir, &["bind", "stock.h", "-o", "mine.imud"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        stderr(&out).contains("`mine.imud` was not made by `isimud bind`"),
        "{}",
        stderr(&out)
    );
    assert_eq!(
        fs::read_to_string(dir.join("mine.imud")).unwrap(),
        "println(1)\n"
    );
    // Its own it does.
    for _ in 0..2 {
        let out = isimud(&dir, &["bind", "stock.h", "-o", "own.imud"]);
        assert!(out.status.success(), "{}", stderr(&out));
    }

    fs::write(dir.join("bad.h"), "int broken(;\n").unwrap();
    for (name, message) in [("bad.h", "error: expected"), ("none.h", "none.h")] {
        let out = isimud(&dir, &["bind", name]);
        assert_eq!(out.status.code(), Some(1), "{name}");
        assert!(stderr(&out).contains(message), "{}", stderr(&out));
    }
}
