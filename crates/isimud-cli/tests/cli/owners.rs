//! Owners and loans: what they free, and the uses that the compiler refuses.

use super::*;

/// The code after it begins in line 13.
const START: &str = "levelDefine: low
import std.memory
struct Node { value: i32, next: own *Node }
struct Pair { left: own []i32, right: own []i32 }
fn void consume(nums: own []i32) { }
fn void look(nums: ref []i32) { }
fn void change(nums: ref var []i32) { }
fn void both(to: ref var []i32, from: ref []i32) { }
fn void mix(from: ref []i32, nums: own []i32) { }
fn i32 count(nums: own []i32) { return len(nums) as i32 }
fn void drop(node: own *Node) { }
fn void fail(n: i32) throws { if n > 0 { throw \"no\" } }
";

/// The problems in the body of a `main` with some owners, whose first line is 1.
fn problems(test: &str, body: &str) -> Vec<String> {
    let dir = workdir(test);
    let before = "fn main() {\nvar nums: own []i32 = memory.own::<i32>(4)\n\
                  var node: own *Node = memory.new(Node(value: 1, next: null))\nlet early: bool = len(nums) > 2\n";
    fs::write(dir.join("t.imud"), format!("{START}{before}{body}\n}}\n")).unwrap();
    let out = isimud(&dir, &["check", "t.imud"]);
    let text = stderr(&out);
    let lines: Vec<_> = text.lines().collect();
    let titles = lines
        .windows(2)
        .filter(|pair| pair[1].contains("--> t.imud:"));
    let found: Vec<_> = titles
        .map(|pair| {
            let line: usize = pair[1].split(':').nth(1).unwrap().parse().unwrap();
            format!("{}: {}", line - 16, pair[0].trim_start_matches("error: "))
        })
        .collect();
    assert_eq!(out.status.success(), found.is_empty(), "{text}");
    found
}

#[track_caller]
fn refuses(test: &str, cases: &[(&str, &str)]) {
    let wrong: Vec<_> = cases
        .iter()
        .map(|(body, expected)| (body, expected, problems(test, body)))
        .filter(|(_, expected, found)| *found != [**expected])
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[track_caller]
fn accepts(test: &str, cases: &[&str]) {
    let wrong: Vec<_> = cases
        .iter()
        .map(|body| (body, problems(test, body)))
        .filter(|(_, found)| !found.is_empty())
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn owners_free_what_they_have_at_each_exit() {
    assert_eq!(output_without_leaks("owners_all", PROGRAM), OUTPUT);
}

#[test]
fn owners_are_freed_when_a_block_is_left_early() {
    let text = "levelDefine: low
import std.io
import std.memory
struct Node { value: i32, next: own *Node }
fn own *Node make(value: i32) { return memory.new(Node(value: value, next: memory.new(Node(value: value + 1, next: null)))) }
fn void fail(n: i32) throws { if n > 1 { throw \"no\" } }
fn void two(a: own *Node, b: own *Node) throws { fail(b.value) }
fn own *Node risky(value: i32) throws { fail(value); return make(value) }
fn i32 early(n: i32) {
    let kept: own *Node = make(n)
    defer { println(\"deferred {kept.value}\") }
    if n > 3 { return kept.next.value }
    let more: own *Node = make(n)
    return more.value
}
fn main() {
    for i in 0..6 {
        let node: own *Node = make(i as i32)
        if i == 1 { continue }
        if i == 4 { break }
        println(node.next.value)
    }
    println(early(2))
    println(early(5))
    try { two(make(1), make(2)) } catch error { println(error) }
    try { two(make(1), risky(9)) } catch error { println(error) }
    var node: own *Node = make(7)
    try { node = risky(3) } catch error { println(error) }
    println(node.value)
    var picked: own *Node = null
    if node.value > 3 { picked = node }
    println(picked.next.value)
    make(1)
}";
    assert_eq!(
        output_without_leaks("owners_exits", text),
        "1\n3\n4\ndeferred 2\n2\ndeferred 5\n6\nno\nno\nno\n7\n8\n"
    );
}

#[test]
fn wrong_uses_of_what_an_owner_has_panic() {
    let start = "levelDefine: low\nimport std.memory\nfn main() {\n";
    for (test, body, message) in [
        (
            "owners_outside",
            "let a: own []i32 = memory.own::<i32>(2)\nlet at: i64 = 2\nprintln(a[at])",
            "index out of range at t.imud:6:11",
        ),
        (
            "owners_null",
            "let a: own *i32 = null\nprintln(*a)",
            "the pointer is `null` at t.imud:5:9",
        ),
        (
            "owners_negative",
            "let n: i64 = -1\nlet a: own []i32 = memory.own::<i32>(n)",
            "the number of values is negative at t.imud:5:20",
        ),
    ] {
        assert_program_panics(test, &format!("{start}{body}\n}}\n"), "", message);
    }
}

#[test]
fn owners_given_away_cannot_be_used() {
    refuses(
        "owners_moved",
        &[
            (
                "consume(nums)\nprintln(nums[0])",
                "2: `nums` was given away and cannot be used",
            ),
            (
                "consume(nums)\nconsume(nums)",
                "2: `nums` was given away and cannot be used",
            ),
            (
                "consume(nums)\nnums[0] = 1",
                "2: `nums` was given away and cannot be used",
            ),
            (
                "let other: own []i32 = nums\nprintln(len(nums))",
                "2: `nums` was given away and cannot be used",
            ),
            (
                "if early { consume(nums) }\nlook(nums)",
                "2: `nums` may have been given away and cannot be used",
            ),
            (
                "while early {\nconsume(nums)\n}",
                "2: `nums` may have been given away and cannot be used",
            ),
            (
                "nums[0] = count(nums)",
                "1: `nums` was given away and cannot be used",
            ),
            ("mix(nums, nums)", "1: `nums` is still lent here"),
            (
                "try { consume(nums); fail(1) } catch error { look(nums) }",
                "1: `nums` was given away and cannot be used",
            ),
            (
                "defer { println(nums[0]) }\nconsume(nums)",
                "1: `nums` was given away and cannot be used",
            ),
            (
                "let a: Pair = Pair(left: nums, right: memory.own::<i32>(1))\nlet b: Pair = a\nprintln(a.left[0])",
                "3: `a` was given away and cannot be used",
            ),
            (
                "memory.free(node)\nprintln(node.value)",
                "2: `node` was given away and cannot be used",
            ),
            (
                "unsafe { let p: *i32 = memory.release(nums); memory.free(p) }\nlook(nums)",
                "2: `nums` was given away and cannot be used",
            ),
        ],
    );
    accepts(
        "owners_moved_fine",
        &[
            "consume(nums)\nnums = memory.own::<i32>(2)\nprintln(nums[0])",
            "if early { consume(nums) } else { look(nums) }",
            "if early { consume(nums)\nreturn }\nlook(nums)",
            "while early {\nconsume(nums)\nnums = memory.own::<i32>(1)\n}\nlook(nums)",
            "while early {\nconsume(nums)\nbreak\n}",
            "for i in 0..3 { let a: own []i32 = memory.own::<i32>(i as i64)\nconsume(a) }",
            "consume(memory.take(nums))\nprintln(len(nums))",
            "node = memory.take(node.next)",
            "nums = memory.resize(nums, 9)\nprintln(nums[8])",
        ],
    );
}

#[test]
fn what_is_lent_cannot_change_or_go() {
    refuses(
        "owners_lent",
        &[
            (
                "let x: ref []i32 = nums\nconsume(nums)\nprintln(x[0])",
                "2: `nums` cannot be given away while `x` lends it",
            ),
            (
                "let x: ref []i32 = nums\nnums = memory.own::<i32>(1)\nprintln(x[0])",
                "2: `nums` cannot change while `x` lends it",
            ),
            (
                "let x: ref []i32 = nums\nnums[0] = 1\nprintln(x[0])",
                "2: `nums` cannot change while `x` lends it",
            ),
            (
                "let x: ref var []i32 = nums\nprintln(nums[0])\nx[0] = 1",
                "2: `nums` cannot be used while `x` can change it",
            ),
            (
                "let x: ref var []i32 = nums\nlook(nums)\nx[0] = 1",
                "2: `nums` cannot be used while `x` can change it",
            ),
            (
                "let x: ref *Node = node.next\nnode.next = null\nprintln(x.value)",
                "2: `node` cannot change while `x` lends it",
            ),
            (
                "let x: ref *Node = node.next\nlet y: own *Node = memory.take(node.next)\nprintln(x.value)",
                "2: `node` cannot change while `x` lends it",
            ),
            (
                "var x: ref *Node = node\nx = x.next\ndrop(node)\nprintln(x == null)",
                "3: `node` cannot be given away while `x` lends it",
            ),
            (
                "let x: ref *Node = node\nlet y: ref *Node = x.next\ndrop(node)\nprintln(y.value)",
                "3: `node` cannot be given away while `y` lends it",
            ),
            (
                "var x: ref []i32 = nums\nif early {\nlet a: own []i32 = memory.own::<i32>(1)\nx = a\nprintln(1)\n}\nprintln(x[0])",
                "4: `a` is gone at the end of its block, but `x` still lends it",
            ),
            (
                "var x: ref []i32 = nums\nwhile early {\nprintln(x[0])\nconsume(nums)\nbreak\n}\nprintln(x[0])",
                "4: `nums` cannot be given away while `x` lends it",
            ),
            (
                "for x in nums { println(x)\nnums = memory.own::<i32>(1) }",
                "2: `nums` cannot change while a loop goes through it",
            ),
            (
                "for x in nums { println(x)\nif x > 1 { continue }\nnums[0] = 2 }",
                "3: `nums` cannot change while a loop goes through it",
            ),
            (
                "var pair: Pair = Pair(left: nums, right: memory.own::<i32>(1))\nlet x: ref []i32 = pair.left\nconsume(memory.take(pair.left))\nprintln(x[0])",
                "3: `pair` cannot change while `x` lends it",
            ),
            (
                "for i, x in nums { nums[i] = x + 1 }",
                "1: `nums` cannot change while a loop goes through it",
            ),
            (
                "let x: ref *Node = node\nmemory.free(node)\nprintln(x.value)",
                "2: `node` cannot be given away while `x` lends it",
            ),
            (
                "let x: ref []i32 = nums\nnums = memory.resize(nums, 9)\nprintln(x[0])",
                "2: `nums` cannot be given away while `x` lends it",
            ),
            (
                "for x in nums { println(x)\nconsume(nums) }",
                "2: `nums` cannot be given away while a loop goes through it",
            ),
            ("both(nums, nums)", "1: `nums` is still lent here"),
            ("both(nums, nums[0..2])", "1: `nums` is still lent here"),
            (
                "var n: i32 = 1\nlet x: ref var *i32 = &n\nn = 2\n*x = 3",
                "3: `n` cannot change while `x` lends it",
            ),
        ],
    );
    accepts(
        "owners_lent_fine",
        &[
            "let x: ref []i32 = nums\nprintln(x[0])\nconsume(nums)",
            "let x: ref []i32 = nums\nlet y: ref []i32 = nums\nprintln(x[0] + y[0] + nums[0])",
            "let x: ref var []i32 = nums\nx[0] = 1\nchange(x)\nprintln(x[0])\nnums[1] = 2",
            "var at: ref var *Node = node\nwhile at.next != null { at = at.next }\nat.next = memory.new(Node(value: 9, next: null))\nprintln(node.value)",
            "var at: ref *Node = node\nlet first: ref *Node = at\nat = at.next\nprintln(first.value)",
            "let other: own []i32 = memory.own::<i32>(1)\nboth(nums, other)\nboth(other, nums)",
            "for x in nums { println(x + nums[0]) }",
            "for i, x in nums { println(nums[i] + x) }",
            "for i in 0..len(nums) { nums[i] = nums[0] + 1 }",
            "change(nums)\nchange(nums[1..2])\nlook(nums)",
            "while early { change(nums) }",
            "var one: [i32; 2] = [1, 2]\nwhile early { change(&one) }\nfor i in 0..2 { both(&one, nums) }",
            "var x: ref var []i32 = nums\nfor i in 0..3 { x = nums }\nx[0] = 1",
        ],
    );
}

#[test]
fn owners_are_followed_in_functions_of_any_size() {
    let mut body = String::new();
    for index in 0..1500 {
        body.push_str(&format!(
            "var v{index}: i32 = 1\nif early {{ v{index} = nums[0] }}\n"
        ));
    }
    body.push_str("consume(nums)\nlook(nums)");
    let expected = "3002: `nums` was given away and cannot be used";
    assert_eq!(problems("owners_large", &body), [expected]);
}

const PROGRAM: &str = r#"levelDefine: low
import std.io;
import std.memory;

struct Node {
    value: i32
    next: own *Node
}
struct Tree { value: i32, left: own *Tree, right: own *Tree }
struct Pair { left: own []i32, names: own []own *i32 }

fn own *Node add(first: own *Node, value: i32) {
    return memory.new(Node(value: value, next: first));
}
fn void show(first: ref *Node) {
    var node: ref *Node = first;
    while node != null {
        print("{node.value} -> ");
        node = node.next;
    }
    println("null");
}
fn i64 total(nums: ref []i32) {
    var sum: i64 = 0;
    for x in nums { sum += x as i64; }
    return sum;
}
fn void fill(nums: ref var []i32, value: i32) {
    for i in 0..len(nums) { nums[i] = value; }
}
fn void consume(nums: own []i32) { println(len(nums)); }
fn own *Tree grow(depth: i32) {
    if depth == 0 { return null; }
    return memory.new(Tree(value: depth, left: grow(depth - 1), right: grow(depth - 1)));
}
fn void bump(x: ref var *i32) { *x += 1; }
fn void fails(n: i32) throws {
    let kept: own []i32 = memory.own::<i32>(n as i64);
    if n > 2 { throw "too many"; }
    println(len(kept));
}

fn main() {
    var list: own *Node = null;
    for i in 0..5 { list = add(memory.take(list), i as i32); }
    show(list);
    list = memory.take(list.next);
    show(list);
    let nums: own []i32 = memory.own::<i32>(4);
    nums[0] = 42;
    fill(nums[1..3], 7);
    println(total(nums));
    for x in nums { print("{x} "); }
    println("");
    let bigger: own []i32 = memory.resize(nums, 6);
    println(total(bigger));
    var pair: Pair = Pair(left: bigger, names: memory.own::<own *i32>(3));
    pair.names[1] = memory.new(9 as i32);
    pair.names[2] = memory.new(8 as i32);
    println(*pair.names[1]);
    bump(pair.names[1]);
    println(*pair.names[1]);
    pair.names = memory.resize(memory.take(pair.names), 2);
    println(len(pair.names));
    let other: Pair = pair;
    println(len(other.left));
    let tree: own *Tree = grow(4);
    println(tree.left.right.value);
    var x: i32 = 1;
    bump(&x);
    println(x);
    var fixed: [i32; 3] = [1, 2, 3];
    fill(&fixed, 5);
    println(total(&fixed));
    try { fails(1); fails(3); } catch error { println(error); }
    unsafe {
        let raw: *i32 = memory.release(memory.own::<i32>(3));
        raw[1] = 6;
        let back: own []i32 = memory.adopt(raw, 3);
        println(total(back));
        consume(back);
    }
    var long: own *Node = null;
    for i in 0..1000000 { long = add(memory.take(long), 1); }
    println(long.value);
    memory.free(long);
    println("end");
}
"#;

const OUTPUT: &str = "4 -> 3 -> 2 -> 1 -> 0 -> null
3 -> 2 -> 1 -> 0 -> null
56
42 7 7 0 \n56
9
10
2
6
2
2
15
1
too many
6
3
1
end
";
