//! Lists.

use super::*;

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
fn a_repeated_list_has_references_of_its_own() {
    let text = "\
levelDefine: high
fn times(n) -> int:
    println('times')
    return n
fn work():
    names = ['a' + 'b', 'c'] * 3
    names[0] = 'x'
    println(names, len([0] * 1000), [1.5] * -2)
    grid = [[0] * 2] * times(2)
    grid[1][0] = 5
    println(grid)
    row = ['q' + 'r']
    println(row * 1, row * 0, 2 * row, row)
    println([true] * 3, [(1, 'z')] * 2)
work()
";
    let expected = "\
[\"x\", \"c\", \"ab\", \"c\", \"ab\", \"c\"] 1000 []
times
[[0, 0], [5, 0]]
[\"qr\"] [] [\"qr\", \"qr\"] [\"qr\"]
[true, true, true] [(1, \"z\"), (1, \"z\")]
";
    assert_eq!(output_without_leaks("repeated", text), expected);
    assert_program_panics(
        "repeated_too_often",
        "levelDefine: high\nn = 9000000000000000000\nprintln(len([1, 2] * n))\n",
        "",
        "list is too long",
    );
}

#[test]
fn indexes_count_from_the_end_only_within_the_list() {
    let start = "levelDefine: high\nitems = [1, 2, 3]\n";
    let text = format!("{start}println([items[i] for i in [0, 2, -1, -3]])\n");
    assert_eq!(output_without_leaks("from_end", &text), "[1, 3, 3, 1]\n");
    for index in ["3", "-4", "9223372036854775807", "-9223372036854775808"] {
        assert_program_panics(
            "outside",
            &format!("{start}i = {index}\nprintln(items[i])\n"),
            "",
            "index out of range at t.aion:4:15",
        );
    }
}

#[test]
fn maps_find_every_key_while_they_grow_and_shrink() {
    let text = "\
levelDefine: high
fn check(numbers: map[int, int], names: map[string, int], first: int, end: int):
    if len(numbers) != end - first or len(names) != end - first: println('length')
    for i in 0..end + 50:
        is_in = i >= first and i < end
        if (i * 65536 in numbers) != is_in or ('n{i}' in names) != is_in: println('wrong', i)
        if is_in and (numbers[i * 65536] != i or names['n{i}'] != i): println('value', i)
fn work():
    numbers: map[int, int] = {}
    names: map[string, int] = {}
    for i in 0..600:
        numbers[i * 65536] = i
        names['n{i}'] = i
        if i % 97 == 0: check(numbers, names, 0, i + 1)
    kept = numbers
    for i in 0..500:
        numbers.remove(i * 65536)
        names.remove('n{i}')
        if i % 97 == 0: check(numbers, names, i + 1, 600)
    println(len(kept), kept[0], len(numbers), len(names))
work()
";
    assert_eq!(
        output_without_leaks("grow_and_shrink", text),
        "600 0 100 100\n"
    );
}

/// LLVM leaves out checks that it takes to be repeated, so these change between them what they
/// look at.
#[test]
fn lists_that_change_between_two_indexes_are_checked_again() {
    let program = r#"
struct Pair { left: int; right: int; }
fn list[Pair] twice(pairs: list[Pair], i: int) {
    var all = pairs;
    all[i].left += 1;
    let before = all;
    all[i].right += all[i].left;
    all.append(before[i]);
    all[len(all) - 1].left = 9;
    all[i].left = len(all);
    println(before);
    return all;
}
fn main() {
    var pairs = [Pair(left: 1, right: 2), Pair(left: 3, right: 4)];
    let first = pairs;
    pairs = twice(pairs, 1);
    println(first);
    println(pairs);
    var rows = [[1, 2], [3]];
    let shared = rows;
    rows[0][1] = 5;
    rows[0].append(6);
    rows[0][2] += len(rows[0]);
    rows[1] = rows[0];
    rows[1][0] = 7;
    println("{shared} {rows}");
    var numbers = [2, 1, 0];
    numbers[0] = 0;
    numbers.pop();
    numbers.pop();
    numbers[numbers[0]] = 1;
    println(numbers);
    println(numbers[numbers[0]]);
}
"#;
    assert_program_panics(
        "lists_checked_again",
        program,
        "[Pair(left: 1, right: 2), Pair(left: 4, right: 4)]\n\
         [Pair(left: 1, right: 2), Pair(left: 3, right: 4)]\n\
         [Pair(left: 1, right: 2), Pair(left: 3, right: 8), Pair(left: 9, right: 4)]\n\
         [[1, 2], [3]] [[1, 5, 9], [7, 5, 9]]\n[1]\n",
        "index out of range at t.aion:34:21",
    );
}
