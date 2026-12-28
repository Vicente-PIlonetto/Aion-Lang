//! What a debugger finds in a program.

use std::process::Command;

use super::*;
#[cfg(not(target_os = "linux"))]
use crate::packages::fails;
use crate::packages::{files, isimud_in, works};

/// Runs a program with `isimud debug` and gives gdb these commands. Returns what it says.
fn gdb(name: &str, text: &str, commands: &str) -> Option<String> {
    let found = Command::new("gdb").arg("--version").output();
    if found.is_err() || is_release() || !cfg!(target_os = "linux") {
        // CI installs it, so that the tests cannot be left out there.
        let is_needed = std::env::var_os("ISIMUD_TEST_GDB").is_some();
        assert!(!is_needed || found.is_ok(), "gdb is missing");
        return None;
    }
    let dir = files(name, &[("main.imud", text)]);
    let commands = format!("set debuginfod enabled off\nset confirm off\n{commands}\n");
    let output = isimud_with_input(&dir, &["debug", "main.imud", "one"], &commands);
    Some(stdout(&output) + &stderr(&output))
}

fn has(said: &str, all: &[&str]) {
    for wanted in all {
        assert!(said.contains(wanted), "no `{wanted}` in:\n{said}");
    }
}

#[test]
fn a_program_stops_at_a_line_and_shows_its_variables() {
    let text = "\
fn area(width: int, height: int) -> int:
    result = width * height
    return result

name = \"box\"
sizes = [3, 4]
println(area(sizes[0], sizes[1]))
println(name)
";
    let commands = "\
break main.imud:3
run
info args
info locals
backtrace
finish
next
info locals
";
    let Some(said) = gdb("debugger_lines", text, commands) else {
        return;
    };
    has(
        &said,
        &[
            "area (width=3, height=4) at main.imud:3",
            "result = 12",
            "main () at main.imud:7",
            "name = \"box\"",
            "sizes = {3, 4}",
        ],
    );
}

#[test]
fn a_debugger_shows_what_is_in_values() {
    let text = "\
enum Shape:
    Circle(radius: int)
    Box(width: int, height: int)
    Nothing

struct Point:
    x: int
    y: float

class Node:
    name: string
    next: Node?

    fn init(self, name: string):
        self.name = name
        self.next = null

fn work(items: list[string], count: int) -> int:
    ages = {\"ana\": 30, \"zé\": 41}
    empty: list[int] = []
    p = Point(x: 1, y: 2.5)
    shape = Shape.Box(3, 4)
    node = Node(\"first\")
    node.next = Node(\"second\")
    points = [p, Point(x: 7, y: 8.0)]
    grid = [[1, 2], [3]]
    ok = true
    price: decimal = -0.050
    text = \"\"
    if count > 1:
        late = \"é\"
    else:
        late = \"no\"
    for i in 0..2:
        println(i)
    return count

total = 5
println(work([\"a\", \"bcd\"], total))
";
    let commands = "\
break main.imud:36
run
info locals
info args
print *node
print *node.next
";
    let Some(said) = gdb("debugger_values", text, commands) else {
        return;
    };
    has(
        &said,
        &[
            "items = {\"a\", \"bcd\"}",
            "text = \"\"",
            "ok = true",
            "price = -0.050",
            "grid = {{1, 2}, {3}}",
            "points = {{x = 1, y = 2.5}, {x = 7, y = 8}}",
            "shape = {variant = Box, radius = 0, width = 3, height = 4}",
            "empty = {}",
            "ages = {[\"ana\"] = 30, [\"zé\"] = 41}",
            "late = \"é\"",
            "{name = \"first\", next = 0x",
            "{name = \"second\", next = 0x0}",
        ],
    );
}

#[test]
fn chars_are_shown_as_they_are_written() {
    let text = "\
levelDefine: medium
import std.string
struct Key { c: char, n: int }
fn main() {
    let c = 'é'
    let key = Key(c: 'z', n: 1)
    let all = \"a\\n\".chars()
    let counts = {'x': 2}
    println(c)
    println(\"{key} {all} {counts}\")
}
";
    let commands = "break main.imud:9\nrun\ninfo locals\n";
    let Some(said) = gdb("debugger_chars", text, commands) else {
        return;
    };
    has(
        &said,
        &[
            "c = 'é'",
            "key = {c = 'z', n = 1}",
            "all = {'a', '\\n'}",
            "counts = {['x'] = 2}",
        ],
    );
}

#[test]
fn each_block_has_its_own_variables() {
    let text = "\
levelDefine: low

var counter: i32 = 7;

fn i32 twice(x: i32) {
    let y: i32 = x * 2;
    return y;
}

fn main() {
    var x: i32 = 1;
    let small: u8 = 200;
    let wide: u128 = 9;
    let items: [u16; 3] = [1, 2, 3];
    let at: *i32 = &x;
    let flag: bool = true;
    if flag {
        let half: f32 = 1.5;
        println(half);
    }
    if flag {
        let half: i64 = 5;
        println(half);
    }
    unsafe {
        counter = twice(x);
        println(counter);
    }
}
";
    let commands = "\
break main.imud:19
break main.imud:23
run
info locals
print counter
continue
info locals
next
print *at
info locals
";
    let Some(said) = gdb("debugger_blocks", text, commands) else {
        return;
    };
    let (first, rest) = said.split_once("Continuing.").expect("it goes on");
    has(
        first,
        &["half = 1.5", "items = {1, 2, 3}", "wide = 9", "= 7\n"],
    );
    let (second, last) = rest.split_once("counter = twice(x)").expect("a next line");
    has(second, &["half = 5"]);
    has(last, &["= 1\n", "flag = true"]);
    assert!(!last.contains("half"), "{last}");
}

#[test]
#[cfg(not(target_os = "linux"))]
fn elsewhere_other_debuggers_open_the_program() {
    let dir = files("debugger_elsewhere", &[("main.imud", "println(1)\n")]);
    let error = fails(&isimud_in(&dir, ".", &["debug", "main.imud"]));
    assert!(error.contains("in another debugger"), "{error}");
    // What debuggers for Windows read.
    assert!(!cfg!(windows) || dir.join("build/main.pdb").is_file());
}

#[test]
fn only_builds_to_follow_have_lines() {
    let dir = files("debugger_builds", &[("main.imud", "println(1)\n")]);
    let ir = works(&isimud_in(
        &dir,
        ".",
        &["build", "main.imud", "--emit-llvm"],
    ));
    assert!(!ir.contains("!dbg"), "{ir}");
    let script = works(&isimud_in(&dir, ".", &["debug", "--script"]));
    assert!(script.contains("isimud.list"), "{script}");
}

#[test]
fn unusual_programs_can_be_built_to_follow() {
    // LLVM takes no larger columns, and cannot handle so many blocks in each other.
    let wide = format!("{}println(1)\n", "pass; ".repeat(12_000));
    let many: Vec<_> = (0..30_000).map(|i| format!("let v{i} = n\n")).collect();
    let many = many.concat();
    let many = format!("levelDefine: medium\nfn main() {{\nlet n = 1\n{many}println(v29999)\n}}\n");
    for (name, text) in [("debugger_wide", wide), ("debugger_many", many)] {
        let dir = files(name, &[("main.imud", &text)]);
        works(&isimud_in(&dir, ".", &["build", "main.imud"]));
    }
}
