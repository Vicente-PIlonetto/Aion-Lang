//! Tuples.

use super::*;

#[test]
fn tuples_hold_several_values() {
    assert_eq!(
        output_without_leaks(
            "tuples_high",
            r#"levelDefine: high
fn divide(a: int, b: int): return a // b, a % b
fn named(x: int) -> (string, list[int]): return "n{x}", [x, x + 1]
q, r = divide(17, 5)
println(q, r)
both = divide(9, 2)
println(both, both[0], both[-1], both == (4, 1), both < (4, 2), (1, "b") >= (1, "a"))
name, items = named(3)
println(name, items)
pairs = [(3, "c"), (1, "z"), (1, "a")]
pairs.sort()
println(pairs)
println(sorted([(2.5, 1), (0.5, 9)]), min(pairs), max((1, 2), (0, 5)))
for n, text in pairs: println(n, text)
for (n, text) in pairs[:1]: println(n, text)
for i, (n, text) in enumerate(pairs): println(i, n, text)
for a, b, c in [(1, 2, 3), (4, 5, 6)]: println(a + b + c)
ages = {"bia": 3, "ana": 7}
println(ages.items(), sorted(ages.items()))
println(enumerate(["x", "y"]), zip([1, 2, 3], "ab"))
println({k: v for k, v in pairs}, [n * 2 for n, t in pairs])
fn swap[A, B](p: (A, B)): return p[1], p[0]
println(swap((1, "one")), swap(("k", [1.5])))
empty: list[(int, string)] = []
empty.append((1, "q"))
println(empty)
x: (float, float) = (1, 2)
println(x)
nested = ((1, 2), ["a"])
p, l = nested
println(p[1], l)
low, high = 0, 10
low, high = high, low
println(low, high)
t = 1, 2, 3
println(t, len([t, t]))
class Holder:
    at: (int, int) = (0, 0)
    fn init(self): self.at = 4, 5
h = Holder()
h.at[0] = 9
println(h, h.at[0])
h.at, q = (7, 7), 1
println(h.at, q)
println([5, 6, 5].index(6), [5, 6, 5].count(5))
try: println([1].index(2))
except e: println(e)
"#
        ),
        r#"3 2
(4, 1) 4 1 true true true
n3 [3, 4]
[(1, "a"), (1, "z"), (3, "c")]
[(0.5, 9), (2.5, 1)] (1, "a") (1, 2)
1 a
1 z
3 c
1 a
0 1 a
1 1 z
2 3 c
6
15
[("bia", 3), ("ana", 7)] [("ana", 7), ("bia", 3)]
[(0, "x"), (1, "y")] [(1, "a"), (2, "b")]
{1: "z", 3: "c"} [2, 2, 6]
("one", 1) ([1.5], "k")
[(1, "q")]
(1.0, 2.0)
2 ["a"]
10 0
(1, 2, 3) 2
Holder(at: (9, 5)) 9
(7, 7) 1
1 2
the list does not have this value
"#
    );
    assert_eq!(
        output_without_leaks(
            "tuples_medium",
            r#"levelDefine: medium
import std.string
fn (int, string) both(n: int) throws {
    if n > 5 { throw "too big" }
    return (n, "v{n}")
}
struct Grid { size: (int, int) }
fn main() {
    try {
        let (n, text) = both(2)
        println("{n} {text}")
        var (a, b: string) = both(3)
        a += 1
        println("{a} {b}")
        let (x, y) = both(9)
        println(x)
    } catch error { println(error) }
    var a = 1
    var b = "s"
    try { a, b = both(4) } catch { }
    println("{a} {b}")
    let g = Grid(size: (2, 3))
    println(g.size[0] * g.size[1])
    println(g)
    for i, pair in [(1, "a"), (2, "b")] { println("{i} {pair}") }
    for (n, t) in [(1, "a"), (2, "b")] { println("{n}{t}") }
    var all = [(2, "b"), (2, "a"), (1, "z")]
    all.sort()
    println(all)
    println((1, 2) < (1, 3) && (2.0, "a") > (1.0, "b"))
}
"#
        ),
        r#"2 v2
4 v3
too big
4 v4
6
Grid(size: (2, 3))
0 (1, "a")
1 (2, "b")
1a
2b
[(1, "z"), (2, "a"), (2, "b")]
true
"#
    );
    assert_eq!(
        output_without_leaks(
            "tuples_low",
            r#"levelDefine: low
fn (i32, bool) half(n: i32) { return (n / 2, n % 2 == 0); }
fn main() {
    let (value: i32, even: bool) = half(9);
    println(value); println(even);
    let t: (u8, i64) = (1, 2);
    println(t[1]);
    for (a, b) in [(1, 2), (3, 4)] { println(a + b); }
    var pair: (i32, i32) = (1, 2);
    pair[1] = 7;
    println(pair);
}
"#
        ),
        r#"4
false
2
3
7
(1, 7)
"#
    );
}

#[test]
fn mistakes_with_tuples_are_explained() {
    for (index, (text, message)) in [
        (
            "levelDefine: high\nfn f(): return 1, 2\na, b, c = f()\n",
            "expected a tuple of 3 values, found `(int, int)`",
        ),
        (
            "levelDefine: high\na, b = [1, 2]\n",
            "expected a tuple of 2 values, found `list[int]`",
        ),
        (
            "levelDefine: high\nt = (1, 2)\nprintln(t[2])\n",
            "`(int, int)` has only 2 values",
        ),
        (
            "levelDefine: high\nt = (1, 2)\nprintln(t[-3])\n",
            "`(int, int)` has only 2 values",
        ),
        (
            "levelDefine: high\nt = (1, 2)\ni = 0\nprintln(t[i])\n",
            "has to be a plain number",
        ),
        (
            "levelDefine: high\nt = (1, 2)\nprintln(t.x)\n",
            "its values are `[0]`, `[1]` and so on",
        ),
        (
            "levelDefine: high\nt = (1,)\n",
            "a tuple has from 2 to 16 values",
        ),
        (
            "levelDefine: high\nt: (int, int) = (1, 2, 3)\n",
            "expected `(int, int)`, found `(int, int, int)`",
        ),
        (
            "levelDefine: high\nx = [(1, true)]\nx.sort()\n",
            "cannot sort values of type `(int, bool)`",
        ),
        (
            "levelDefine: high\nprintln((1, [2]) < (1, [3]))\n",
            "operator `<` cannot be applied",
        ),
        (
            "levelDefine: low\nfn main() { let (a, b: i32) = (1, 2); }\n",
            "write it, as in `a: i32`",
        ),
        (
            "levelDefine: medium\nfn main() { for a, b, c in [(1, 2, 3)] { } }\n",
            "write `for (a, b, c) in items`",
        ),
        (
            "levelDefine: medium\nfn main() {\n    var a = 1\n    var b = 2\n    a, b = b, a\n}\n",
            "only in high-level files",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let out = with_files(
            &format!("tuples_{index}"),
            &[("t.aion", text)],
            &["run", "t.aion"],
        );
        assert!(stderr(&out).contains(message), "{text}\n{}", stderr(&out));
    }
}
