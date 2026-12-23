//! Pointers, arrays, views and memory by hand.

use super::*;

/// The panic of a low-level `main` with these statements from line 3 on.
fn assert_low_panics(test: &str, body: &str, message: &str) {
    let text = format!("levelDefine: low\nfn main() {{\n{body}\n}}\n");
    assert_program_panics(test, &text, "", message);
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
            // Without its use, a release leaves out the memory, and with it the panic.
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
        if is_release() && name == "memory_out" {
            continue;
        }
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
fn the_size_of_an_array_counts_the_space_between_fields() {
    let text = "levelDefine: low\nstruct P { x: u8, y: i64 }\nfn main() {\n    var a: [P; 20000] = [P(x: 0, y: 0); 20000];\n    println(a[0].x);\n}\n";
    let shown = errors_with_files("array_padding", &[("t.aion", text)], "t.aion");
    assert!(shown.contains("takes more than 262144 bytes"), "{shown}");
}

/// The code of a function in the LLVM IR of a program.
fn code_of(test: &str, text: &str, function: &str) -> String {
    let out = with_files(
        test,
        &[("t.aion", text)],
        &["build", "t.aion", "--emit-llvm"],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    let ir = stdout(&out);
    let start = ir.find(&format!("@\"aion.{function}\"(")).unwrap();
    let start = ir[..start].rfind("\ndefine").unwrap();
    ir[start..].split("\n}\n").next().unwrap().to_string()
}

/// In `items = change(items)` the list goes to the function and comes back, so that nothing
/// shares it and it is changed in place.
#[test]
fn a_list_given_to_what_replaces_it_is_not_copied() {
    let text = "\
levelDefine: medium
fn list[int] change(items: list[int], at: int) { var own = items; own[at] += 1; return own }
fn main() {
    var items = [1, 2, 3]
    for i in 0..3 { items = change(items, i) }
    items = change(items, 2 - 1)
    println(items)
}
";
    // The one that is left is for `println`.
    for (function, count) in [("main", 1), ("change", 0)] {
        let code = code_of("moved", text, function);
        let found = code.matches("@aion_rt_list_retain").count();
        assert_eq!(found, count, "{code}");
    }
    assert_eq!(output_without_leaks("moved", text), "[2, 4, 4]\n");
}

#[test]
fn a_list_that_is_still_needed_is_copied() {
    let text = "\
levelDefine: high
struct Both:
    names: list[string]
    count: int
fn change(items: list[int], at: int) -> list[int]:
    items[at] += 1
    return items
fn join(left: list[int], right: list[int]) -> list[int]:
    left[0] = 9
    return left + right
fn fail(items: list[int]) -> list[int]:
    items[0] = 7
    if len(items) > 1: raise 'no'
    return items
fn check(value: int) -> int:
    if value > 1: raise 'no'
    return value
fn more(both: Both) -> Both:
    both.names.append('b')
    both.count += 1
    return both
fn twice(text: string) -> string: return text + text
shared = [1, 2]
fn with_shared(items: list[int]) -> list[int]:
    items[0] = 5
    return items + shared
fn finish(items: list[int]) -> list[int]:
    try: return items
    finally: println('last', items)
fn rounds(items: list[int]):
    for i in 0..2:
        own = items
        own[0] += 10
        println(own)
fn work():
    items = [1, 2, 3]
    other = items
    items = change(items, 0)
    println(items, other)
    items = join(items, items)
    println(items)
    try: items = fail(items)
    except e: println('failed', items)
    try: items = change(items, check(5))
    except e: println('failed', items)
    try: items = change(items, int('x'))
    except e: println('failed', items)
    items = finish(items)
    rounds(items)
    println(items)
    both = Both(names: ['a'], count: 0)
    before = both
    both = more(both)
    both = more(both)
    println(both.names, both.count, before.names, before.count)
    text = 'a'
    for i in 0..3: text = twice(text)
    println(text)
work()
shared = with_shared(shared)
println(shared)
";
    let expected = "\
[2, 2, 3] [1, 2, 3]
[9, 2, 3, 2, 2, 3]
failed [9, 2, 3, 2, 2, 3]
failed [9, 2, 3, 2, 2, 3]
failed [9, 2, 3, 2, 2, 3]
last [9, 2, 3, 2, 2, 3]
[19, 2, 3, 2, 2, 3]
[19, 2, 3, 2, 2, 3]
[9, 2, 3, 2, 2, 3]
[\"a\", \"b\", \"b\"] 2 [\"a\"] 0
aaaaaaaa
[5, 2, 1, 2]
";
    assert_eq!(output_without_leaks("still_needed", text), expected);
}

/// `drop` runs when the variable gets its new value, not in the function.
#[test]
fn objects_are_dropped_as_late_as_before() {
    let text = "\
levelDefine: high
class File:
    id: int
    fn drop(self): println('drop', self.id)
fn renew(it: File) -> File:
    it = File(id: it.id + 1)
    println('renewed')
    return it
fn work():
    it = File(id: 1)
    it = renew(it)
    println('end')
work()
";
    let expected = "renewed\ndrop 1\nend\ndrop 2\n";
    assert_eq!(output_without_leaks("late_drop", text), expected);
}

#[test]
fn a_value_with_a_pointer_into_it_stays_in_its_variable() {
    let text = "\
levelDefine: low
struct Both { names: list[i64], count: i64 }
fn Both change(both: Both, at: *i64) {
    var own: Both = both;
    unsafe { own.names.append(*at); }
    return own;
}
fn main() {
    var both: Both = Both(names: [1], count: 7);
    let at: *i64 = &both.count;
    both = change(both, at);
    println(both.names);
    println(both.count);
}
";
    assert_eq!(output_without_leaks("pointed", text), "[1, 7]\n7\n");
}

/// Looking at a value needs no reference of its own, unless something can free it meanwhile.
#[test]
fn comparing_counts_no_references() {
    let text = "\
levelDefine: high
class Node:
    next: Node?
    name: string
fn is_last(node: Node, names: map[string, int]) -> bool:
    if node.name in names: return false
    return node.next == null and node.name != 'x'
println(is_last(Node(name: 'a'), {'b': 1}))
";
    let code = code_of("looks", text, "is_last");
    assert!(!code.contains("_retain("), "{code}");
    assert_eq!(output_without_leaks("looks", text), "true\n");
}

#[test]
fn a_value_that_is_replaced_during_a_comparison_stays_until_its_end() {
    let text = "\
levelDefine: high
class Box:
    name: string
    names: map[string, int]
    fn change(self) -> string:
        self.name = 'new' + 'er'
        self.names = {}
        return 'ol' + 'd'
fn work():
    box = Box(name: 'ol' + 'd', names: {'o' + 'ld': 7})
    println(box.name == box.change(), box.name)
    box = Box(name: 'ol' + 'd', names: {'o' + 'ld': 7})
    println(box.change() in box.names)
    box = Box(name: 'ol' + 'd', names: {'o' + 'ld': 7})
    println(box.names[box.change()], len(box.names))
work()
";
    assert_eq!(
        output_without_leaks("replaced", text),
        "true newer\ntrue\n7 0\n"
    );
}

/// The runtime keeps the memory of objects for the next ones.
#[test]
fn objects_made_after_others_were_freed_are_new() {
    let text = "\
levelDefine: high
class Small:
    next: Small?
    count: int
class Large:
    next: Large?
    a: int
    b: string = ''
    c: list[int] = []
    d: float = 0.0
fn chain(n: int) -> Small?:
    first: Small? = null
    for i in 0..n: first = Small(next: first, count: i)
    return first
fn total(node: Small?) -> int:
    sum = 0
    while node != null:
        sum += node.count
        node = node.next
    return sum
fn work(n: int) -> int:
    sum = 0
    for round in 0..3:
        sum += total(chain(n))
        large = Large(a: round)
        if large.b != '' or len(large.c) != 0 or large.d != 0.0 or large.next != null: println('old')
        large.b = 'text' + ''
        large.c.append(round)
        large.d = 1.5
        large.next = large
    return sum
println(work(1000))
tasks = [async work(500) for i in 0..4]
println([await task for task in tasks])
";
    let expected = "1498500\n[374250, 374250, 374250, 374250]\n";
    assert_eq!(output_without_leaks("reused", text), expected);
}

/// An index that is never negative needs no code for those that count from the end.
#[test]
fn only_indexes_that_can_be_negative_count_from_the_end() {
    let text = "\
levelDefine: high
fn sum_up(items: list[int]) -> int:
    total = 0
    k = 0
    for i in 0..len(items):
        for j in i + 1..len(items): total += items[i] * items[j]
        total += items[k] + items[(i * 3) % len(items)]
        k += 1
    return total
fn go_down(items: list[int]) -> int:
    total = 0
    i = 2
    while i >= -3:
        total = total * 10 + items[i]
        i -= 1
    return total
fn follow(items: list[int]) -> int:
    a = 0
    b = 0
    for round in 0..2:
        a = b
        b = 0 - 1
    return items[a]
fn given(items: list[int], i: int) -> int:
    return items[i]
println(sum_up([1, 2, 3]), go_down([1, 2, 3]), follow([1, 2, 3]), given([1, 2, 3], -2))
";
    let code = code_of("never_negative", text, "sum_up");
    assert!(!code.contains("outside"), "{code}");
    for name in ["go_down", "follow", "given"] {
        let code = code_of("never_negative", text, name);
        assert!(code.contains("outside"), "{code}");
    }
    assert_eq!(
        output_without_leaks("never_negative", text),
        "20 321321 3 2\n"
    );
}
