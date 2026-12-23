//! Values of any type.

use super::*;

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
