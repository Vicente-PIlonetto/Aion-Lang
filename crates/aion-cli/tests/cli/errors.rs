//! Errors that a program handles.

use super::*;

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
