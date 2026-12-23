//! Variables, inside and outside functions.

use super::*;

#[test]
fn variables_hold_and_change_values_of_every_type() {
    let body = "let a = 2\nvar b = a * 10\nb = b + a\nprintln(b)\n\
                var s = \"one\"\nprintln(s)\ns = \"three\"\nprintln(s)\n\
                var t = a == 2\nt = !t\nprintln(t)";
    assert_eq!(output_of("variables", body), "22\none\nthree\nfalse\n");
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

/// The variables of a low-level file always have a value, unlike those of a high-level one.
#[test]
fn shared_variables_work_next_to_those_of_a_low_level_file() {
    let low = "levelDefine: low\nlet MOST: i64 = 3\npublic fn i64 most() { return MOST; }\n";
    let high = "levelDefine: high\nimport limits\nname = 'Ana'\nfn show(): println(name)\n\
                println(limits.most())\nshow()\n";
    let files = [("limits.aion", low), ("t.aion", high)];
    let out = with_files("shared_next_to_low", &files, &["run", "t.aion"]);
    assert_eq!(stdout(&out), "3\nAna\n", "{}", stderr(&out));
}
