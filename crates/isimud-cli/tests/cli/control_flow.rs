//! `if`, loops, `match` and what runs at the end of a block.

use super::*;

#[test]
fn nothing_after_a_return_runs() {
    let text = "fn main() { println(1); return; println(2); return }";
    assert_eq!(output_of_program("after_return", text), "1\n");
}

#[test]
fn if_runs_the_first_true_branch() {
    let text = "fn main() { grade(95); grade(75); grade(10); if false { println(1) }; println(2) }
    fn grade(n: int) {
        if n >= 90 { println(\"A\") }
        else if n >= 70 { println(\"B\") }
        else { println(\"C\") }
    }";
    assert_eq!(output_of_program("if", text), "A\nB\nC\n2\n");
}

#[test]
fn loops_repeat_break_and_continue() {
    let body = "var i = 0
    while i < 5 {
        i = i + 1
        if i == 2 { continue }
        if i == 4 { break }
        println(i)
    }
    loop {
        i = i + 10
        if i > 30 && i % 2 == 0 { break }
    }
    println(i)";
    assert_eq!(output_of("loops", body), "1\n3\n34\n");
}

#[test]
fn break_and_continue_act_on_the_innermost_loop() {
    let body = "var a = 0
    while a < 3 {
        a = a + 1
        var b = 0
        loop {
            b = b + 1
            if b < 2 { continue }
            break
        }
        println(a * 10 + b)
    }";
    assert_eq!(output_of("nested_loops", body), "12\n22\n32\n");
}

#[test]
fn a_block_that_only_leaves_is_valid_everywhere() {
    let text =
        "fn main() { println(f(true)); println(f(false)); loop { return; break }; println(9) }
    fn int f(b: bool) {
        loop {
            if b { return 1 } else { break }
            println(8)
        }
        return 2
        while true { return 3 }
    }";
    assert_eq!(output_of_program("leaving", text), "1\n2\n");
}

#[test]
fn for_counts_through_exclusive_and_inclusive_ranges() {
    let body = "for i in 0..3 { println(i) }
    for i in -1..=1 { println(i) }
    for i in 5..5 { println(100) }
    for i in 5..=4 { println(200) }
    for i in 7..=7 { println(i) }";
    assert_eq!(output_of("for", body), "0\n1\n2\n-1\n0\n1\n7\n");
}

#[test]
fn for_supports_break_continue_and_nesting() {
    let body = "for i in 1..=3 {
        for j in 1..10 {
            if j == 2 { continue }
            if j == 4 { break }
            println(i * 10 + j)
        }
        if i == 2 { break }
    }";
    assert_eq!(output_of("for_nested", body), "11\n13\n21\n23\n");
}

#[test]
fn for_evaluates_its_bounds_once_in_order() {
    let text = "fn main() {
        var end = 2
        for i in say(0)..say(end) { end += 1; println(end) }
    }
    fn int say(n: int) { println(n); return n }";
    assert_eq!(output_of_program("for_bounds", text), "0\n2\n3\n4\n");
}

#[test]
fn a_range_may_reach_the_limits_of_int() {
    let body = "for i in 9223372036854775806..=9223372036854775807 { println(i); continue }
    for i in 9223372036854775806..9223372036854775807 { println(i) }
    for i in 9223372036854775807..=-9223372036854775808 { println(1) }";
    assert_eq!(
        output_of("for_limits", body),
        "9223372036854775806\n9223372036854775807\n9223372036854775806\n"
    );
}

#[test]
fn a_for_body_that_always_leaves_is_valid() {
    let body = "for i in 0..3 { println(i); break }\nfor i in 0..3 { return }";
    assert_eq!(output_of("for_leaves", body), "0\n");
}

#[test]
fn a_long_loop_does_not_grow_the_stack() {
    let body = "var i = 0
    var last = \"\"
    while i < 3000000 {
        let now = \"x\"
        last = now
        i = i + 1
    }
    println(i)";
    assert_eq!(output_of("long_loop", body), "3000000\n");
}

#[test]
fn deeply_nested_blocks_compile_or_are_rejected() {
    let nested = |n: usize| format!("{}println(1){}", "if true { ".repeat(n), " }".repeat(n));
    assert_eq!(output_of("nested_blocks", &nested(100)), "1\n");
    let out = run_main("too_nested", &nested(100_000));
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(stderr(&out).matches("error:").count(), 1);
    assert!(stderr(&out).starts_with("error: blocks are nested too deeply"));

    let chain = format!(
        "if false {{}}{} else {{ println(2) }}",
        " else if false {}".repeat(20_000)
    );
    assert_eq!(output_of("long_else_if", &chain), "2\n");
}

#[test]
fn logic_operators_skip_the_right_side_when_they_can() {
    let body = "println(false && 1 / 0 == 1)\nprintln(true || 1 / 0 == 1)\n\
                println(true && (false || true))";
    assert_eq!(output_of("short_circuit", body), "false\ntrue\ntrue\n");
    assert_panics(
        "no_short_circuit",
        "true && 1 / 0 == 1",
        "division by zero at t.imud:2:9",
    );
}

#[test]
fn match_runs_the_case_of_the_variant() {
    let text = "enum Shape {
        Circle(radius: float)
        Rect(width: float, height: float), Empty
    }
    enum Tree { Leaf(shape: Shape); Pair(left: Shape, right: Shape) }
    fn main() {
        let shapes = Tree.Pair(Shape.Rect(2, 3), Shape.Circle(1.5))
        show(shapes)
        show(Tree.Leaf(Shape.Empty))
        var s = Shape.Empty
        for i in 0..3 {
            match s {
                Empty => s = Shape.Circle(float(i) + 1)
                Circle(r) => {
                    s = Shape.Rect(r, r)
                    println(\"was {r}\")
                }
                Rect(_, h) => { println(h); break }
            }
        }
    }
    fn show(t: Tree) {
        match t {
            Leaf(s) => println(\"leaf {area(s)}\")
            Pair(a, b) => println(\"pair {area(a)} {area(b)}\")
        }
    }
    fn float area(s: Shape) {
        match s {
            Circle(r) => return r * r * 3
            Rect(w, h) => return w * h
            else => return 0
        }
    }";
    assert_eq!(
        output_of_program("enums", text),
        "pair 6.0 6.75\nleaf 0.0\nwas 1.0\n1.0\n"
    );
}

#[test]
fn match_compares_numbers_strings_and_bools() {
    let text = "fn main() {
        for n in -2..=4 { println(name(i8(n))) }
        println(code(\"get\") + code(\"p\" + \"ut\") + code(\"\") + code(\"x\"))
        match next(\"once\") == 1 { true => println(\"yes\"), false => println(\"no\") }
        match 7 { else => println(\"always\") }
    }
    fn string name(n: i8) {
        match n {
            -2 => return \"minus two\"
            0, 1 => return \"small\"
            2 => {}
            else => return \"other\"
        }
        return \"two\"
    }
    fn int code(s: string) {
        match s { \"get\", \"put\" => return 1; \"\" => return 10; else => return 100 }
    }
    fn int next(s: string) { println(s); return 1 }";
    assert_eq!(
        output_of_program("match_values", text),
        "minus two\nother\nsmall\nsmall\ntwo\nother\nother\n112\nonce\nyes\nalways\n"
    );
}

#[test]
fn defer_runs_however_a_block_ends() {
    let text = r#"levelDefine: low
import std.string
struct P { value: i32, next: *P }
fn string text(n: i32) throws {
    let s: string = "a{n}"
    defer println("end of {s}")
    let t: string = "b{n}"
    defer { println("after {t}") }
    if n == 1 { return s + t }
    if n == 2 { throw "bad {s}" }
    return t
}
fn main() {
    for n in 0..4 {
        defer { let q: string = "loop {n}"; println(q) }
        try { println(text(n)) } catch error { println(error) }
        if n == 2 { break }
    }
    var a: P = P(value: 1, next: null)
    a.next = &a
    let l: list[P] = [a, P(value: 5, next: &a)]
    unsafe {
        l[1].next.value = 9
        l[1].next.next.next.value += 1
        println(l[1].next.value)
        println(l[0].next.next.value)
    }
    var m: map[string, P] = {"k": a}
    unsafe { m["k"].next.value = 7 }
    println(a.value)
    println("{&a == a.next} {a.next != null} {null == a.next}")
    let ps: list[*P] = [&a, null]
    println(ps[1])
    println(len(ps))
    println(ps.contains(null))
    println(ps.find(&a))
    var x: i32 = 5
    var px: *i32 = &x
    var ppx: **i32 = &px
    unsafe { **ppx = 6; println(**ppx * 2); println(-*px); let u: *u8 = px as *u8; println(*u); println((px as u64 as *i32)[0]) }
    unsafe { let e: *i32 = px + 3; println((e - 3) == px); px += 2; px -= 2; println(px[0]) }
    println(m.contains("none"))
}
"#;
    assert_eq!(
        output_without_leaks("defer", text),
        "after b0\nend of a0\nb0\nloop 0\nafter b1\nend of a1\na1b1\nloop 1\nafter b2\n\
         end of a2\nbad a2\nloop 2\n10\n10\n7\ntrue true false\nnull\n2\ntrue\n0\n12\n-6\n\
         6\n6\ntrue\n6\nfalse\n"
    );
}

#[test]
fn the_end_of_a_block_releases_its_variables() {
    let text = r#"levelDefine: medium
import std.string
class File {
    name: string
    fn void drop(self) { println("close " + self.name) }
}
fn void fail(n: int) throws { let f = File(name: "failing"); if n > 0 { throw "bad" } }
fn int early(n: int) {
    for i in 0..5 {
        let f = File(name: "early " + string(i))
        if i == n { return i }
    }
    return 9
}
fn main() {
    if true { let a = File(name: "a"); println(a.name) } else { let b = File(name: "b") }
    println("after if")
    for i in 0..4 {
        let c = File(name: "c" + string(i))
        if i == 1 { continue }
        if i == 2 { let d = File(name: "d"); break }
        println("round " + string(i))
    }
    println("after for")
    var n = 0
    while n < 2 { let e = File(name: "e"); n += 1 }
    println("after while")
    try { let g = File(name: "g"); fail(1); println("no") } catch e { println("caught " + e) }
    println(early(1))
    let files = [File(name: "x"), File(name: "y")]
    for f in files { println(f.name) }
    match n { 2 => { let m = File(name: "m"); try { println("match") } finally { println("finally " + m.name) } }, else => { } }
    var kept = File(name: "kept")
    if true { let h = File(name: "h"); kept = h }
    println("end " + kept.name)
}
"#;
    let expected = r#"a
close a
after if
round 0
close c0
close c1
close d
close c2
after for
close e
close e
after while
close failing
close g
caught bad
close early 0
close early 1
1
x
y
match
finally m
close m
close kept
end h
close h
close y
close x
"#;
    assert_eq!(output_without_leaks("drop_blocks", text), expected);
}

#[test]
fn loops_as_in_c_and_bits_work() {
    let dir = workdir("for_as_in_c");
    std::fs::write(
        dir.join("t.imud"),
        r#"levelDefine: low
import std.string
import std.io
fn i32 twice(n: i32)
fn main() throws {
    var x: i32
    if twice(2) > 3 { x = 1 } else { x = 2 }
    println(x)
    for var i: i32 = 0; i < 10; i++ {
        if i % 2 == 0 { continue }
        if i > 6 { break }
        print(i); print(" ")
    }
    println("")
    for (var a: i32 = 0, b: i32 = 10; a < b; a++, b--) { print(a * b); print(" ") }
    println("")
    var k: u8
    for k = 1; k != 0 && k < 128; k <<= 1 { print(k); print(",") }
    println("")
    println(0xF0 & 0x3C | 1); println(5 ^ 1); println(~5); println(-16 >> 2); println(1 + 2 << 3)
    var bits: u8 = ~0
    bits &= 0x0F; bits |= 0x80; bits ^= 1; bits >>= 1
    println(bits)
    for ;; { break }
    var n: i32 = io.input("? ").parse()
    println(n)
    let m: [i32; 3] = [5, 6, 7]
    for i, v in m { print(i); print("="); print(v); print(" ") }
    println("")
    let a: i32 = 1; let b: i32 = 3
    println(a - -b); println(a<<b); println(a--b)
}
fn i32 twice(n: i32) { return n * 2 }
"#,
    )
    .unwrap();
    std::fs::write(
        dir.join("fib.imud"),
        r#"DefineLevel: low
import std.string
import std.io

fn i128 fibonacci(n: i32);

fn void main()throws{
    var entrada: string = io.input("escolha a posição: ")
    var posicao: i32 = entrada.parse::<i32>()
    println("posição {posicao} da sequencia de fibonnaci: {fibonacci(posicao)}")
}

fn i128 fibonacci(n: i32){
    var cout: i32
    var x: i128 = 0
    var z: i128 = 1

    if (n % 2) == 0{
        for cout = 2; cout != n; cout = cout + 2 {
            x = x + z
            z = x + z
        }
        return z;
    }
    else
    {
        for cout = 1; cout != n; cout = cout + 2 {
            x = x + z
            z = x + z
        }
            return x;
    }
}
"#,
    )
    .unwrap();
    let out = isimud_with_input(&dir, &["run", "t.imud"], "42\n");
    let expected = r#"1
1 3 5 
0 9 16 21 24 
1,2,4,8,16,32,64,
49
4
-6
-4
24
71
? 42
0=5 1=6 2=7 
4
8
4
"#;
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
    let out = isimud_with_input(&dir, &["run", "fib.imud"], "100\n");
    let shown = stdout(&out);
    assert!(
        shown.ends_with(": 218922995834555169026\n"),
        "{shown}{}",
        stderr(&out)
    );
}

#[test]
fn values_made_by_choices_and_loops() {
    assert_eq!(
        output_without_leaks(
            "choices_x1",
            r#"levelDefine: high
n = 5
println('big' if n > 3 else 'small', 1 if n > 9 else 2.5)
println(0 <= n < 10, 0 <= n < 5, 1 < 2 < 3 < 3)
println(2 ** 10, 2 ** 3 ** 2, -2 ** 2, 2.0 ** 0.5, n ** 2)
println([x * x for x in range(5) if x % 2], [x + y for x in [1, 2] for y in [10, 20]])
println({name: len(name) for name in ['ana', 'jo']})
println([c for c in 'ação'], len('ação'), 'ação'[-1], 'ação'[1:3], 'ação'[::-1])
println([1, 2, 3, 4, 5][::2], [1, 2, 3, 4, 5][1:4][::-1], [1, 2, 3][::9223372036854775807])
println(min(3, 1, 2), max([1.5, 2.5]), min('b', 'a'), sum(x for x in range(4)), abs(-3), abs(-2.5))
println(sorted(['b', 'a']), reversed([1, 2]), round(2.5), round(3.14159, 2), round(7), round(-1.6))
println(ord('é'), chr(233), chr(128512), ord('a') < ord('b'), 'a' < 'b' <= 'b')
println([0] * 3, 'ab' * 2, 2 * [1, 2], '-' * 0, 'x'.repeat(3))
println(list('abc'), list(range(3)), list({'k': 1}))
if 'a' and [1] and n: println('truth')
for a, b in zip([1, 2, 3], 'xy'): print(a, b, '')
println('')
for i, c in enumerate('hi'): print('{i}{c} ')
println('')
x = 1.5
println(x * n, n < x, n + 0.5)
grid = [[0] * 2 for _ in range(2)]
grid[0][1] = 7
println(grid)
x = 9
println([x for x in 1..=3], x)
"#
        ),
        r#"big 2.5
true false false
1024 512 -4 1.4142135623730951 25
[1, 9] [11, 21, 12, 22]
{"ana": 3, "jo": 2}
["a", "ç", "ã", "o"] 4 o çã oãça
[1, 3, 5] [4, 3, 2] [1]
1 2.5 a 6 3 2.5
["a", "b"] [2, 1] 2 3.14 7 -2
233 é 😀 true true
[0, 0, 0] abab [1, 2, 1, 2]  xxx
["a", "b", "c"] [0, 1, 2] ["k"]
truth
1 x 2 y 
0h 1i 
7.5 false 5.5
[[0, 7], [0, 0]]
[1, 2, 3] 9.0
"#
    );
    assert_eq!(
        output_without_leaks(
            "choices_x2",
            r#"levelDefine: medium
import std.string
fn main() {
    let items = [3, 1, 2]
    let best = items[0] if items[0] > items[1] else items[1]
    println(best)
    println([x * 2 for x in items if x > 1])
    println([i for i in 0..3])
    println("abc"[1])
    println(len("olá"))
    println("b" > "a")
    println(2 ** 5)
    for c in "ab" { println(c) }
    println("ação"[1..3])
    println(string.code("A"))
}
"#
        ),
        r#"3
[6, 4]
[0, 1, 2]
b
3
true
32
a
b
çã
65
"#
    );
    for (index, (line, message)) in [
        ("println('abc'[3])", "panic: index out of range at"),
        ("println(2 ** -1)", "to a negative power"),
        ("println(3 ** 50)", "panic: integer overflow"),
        (
            "x: list[int] = []; println(max(x))",
            "`max` needs at least one value",
        ),
        ("println(chr(-1))", "no character has this number"),
        ("println([1, 2][::0])", "cannot go on by 0"),
        (
            "println(max(['a'], ['b']))",
            "`max` takes a list of numbers, strings or tuples of them",
        ),
        (
            "println(sum(['a']))",
            "`sum` takes a list of numbers, found `list[string]`",
        ),
        ("x = 5 if true", "expected `else`"),
        ("println([1][1:2:-1])", "takes the whole list"),
        ("x = range(3)", "`range` is only for a `for`"),
        ("println([y for x in [1]])", "unknown name `y`"),
        ("println([x for x in [1]]); println(x)", "unknown name `x`"),
        ("import std.builtins", "has no module `std.builtins`"),
    ]
    .into_iter()
    .enumerate()
    {
        let text = format!("levelDefine: high\n{line}\n");
        let out = with_files(
            &format!("choices_{index}"),
            &[("t.imud", &text)],
            &["run", "t.imud"],
        );
        assert!(stderr(&out).contains(message), "{line}: {}", stderr(&out));
    }
}

#[test]
fn high_level_files_can_loop_as_in_c() {
    let text = "levelDefine: high
fn fibonacci(n: i32):
    cout: i32
    x: i128 = 0; z: i128 = 1

    if (n % 2 ) == 0:
        for cout = 2; cout != n; cout = cout + 2:
            x = x + z
            z = x + z
        return z
    else:
        for cout = 1; cout != n; cout = cout + 2:
            x = x + z
            z = x + z
        return x

println(\"{fibonacci(10)} {fibonacci(11)}\")
for i = 0; i < 6; i++:
    if i == 1: continue
    if i == 4: break
    print(\"{i} \")
println('')
for (i = 0; i < 3; i += 1): print(i)
for k: u8 = 3; k > 0; k--: print(k)
println('')
for a = 0, b = 10; a < b; a++, b -= 2: print(\"{a},{b} \")
for a, b = 0, 1; a < 20; a, b = b, a + b: print(\"{a} \")
println('')
items = [4, 5, 6]
for i = 0; i < len(items) and 5 in items[i:]; i++:
    println(items[i])
for found = 5 in items; found; found = false: println('found')
for ;;: break
for i, x in enumerate(items): print(i + x)
println('')
i = 9
for i = 0; i < 3; i++: pass
for ; i < 5;:
    i++
println(i)
names = ['']
for s = 'a'; len(s) < 4; s = s + 'b': names.append(s)
for s = 'c'; len(s) < 2; s += 'd': names.append(s)
println(names)
for x in items: print(x)
println('')
";
    let expected = "34 55\n0 2 3 \n012321\n0,10 1,8 2,6 3,4 0 1 1 2 3 5 8 13 \n4\n5\nfound\n468\n5\n[\"\", \"a\", \"ab\", \"abb\", \"c\"]\n456\n";
    let out = with_files("high_as_in_c", &[("t.imud", text)], &["run", "t.imud"]);
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));

    for (index, (text, message)) in [
        ("for i = 0; i < 3: pass", "expected `;`"),
        ("for i = 0: pass", "to count, write `for i in range(10)`"),
        ("for i = 10: pass", "for i = 0; i < 10; i++"),
        ("for var i = 0; i < 3; i++: pass", "remove `var`"),
        ("for i = 0, 1; i < 3; i++: pass", "such as `i = 0`"),
        ("for i = 0; j < 3; i++: pass", "unknown name `j`"),
        (
            "for i = 0; i < 3; j = i: pass\nprintln(j)",
            "may have no value",
        ),
        ("for i = 0; i < 3; i++\n    pass", "expected `:`"),
        ("for i = 0; i < 3; i++: pass\nprintln(i)", "`i`"),
        ("for i = 0; i < 3; i++ { }", "blocks are written with `:`"),
        ("x = 1\ny = x++", "expected a line break or `;`"),
    ]
    .iter()
    .enumerate()
    {
        let text = format!("levelDefine: high\n{text}\n");
        let test = format!("high_as_in_c_{index}");
        let shown = errors_with_files(&test, &[("t.imud", &text)], "t.imud");
        assert!(shown.contains(message), "{text}\n{shown}");
        assert_eq!(shown.matches("error:").count(), 1, "{text}\n{shown}");
    }
}

#[test]
fn a_switch_runs_one_case() {
    let high = "\
levelDefine: high
enum Light:
    Red
    Green(count: int)
fn name(day: int) -> string:
    switch day:
        case 1: return 'mon'
        case 6, 7:
            return 'off'
        default: return 'other'
println(name(1), name(6), name(7), name(3))
switch 'b':
    case 'a': println('a')
switch Light.Green(3):
    case Green(n): println(n)
switch = 1
case = 2
default = switch + case
println(default)
";
    assert_eq!(
        output_of_program("switch_high", high),
        "mon off off other\n3\n3\n"
    );
    for level in ["medium", "low"] {
        let text = format!(
            "levelDefine: {level}
fn show(day: i32) {{
    switch (day) {{
        case 1:
            println(\"one\");
            println(\"first\");
            break;
        case 2, 3: {{ println(\"few\"); }}
        case 4: break;
        case 5:
            if day == 5 {{ break; }}
            println(\"never\");
        default: println(\"many\");
    }}
    println(\"-\");
}}
fn main() {{
    for i: i32 = 1; i < 7; i++ {{
        switch i {{
            case 3: continue;
        }}
        show(i);
    }}
}}
"
        );
        let expected = "one\nfirst\n-\nfew\n-\n-\n-\nmany\n-\n";
        assert_eq!(output_of_program("switch_braces", &text), expected);
    }
}

#[test]
fn cases_can_be_ranges_and_have_conditions() {
    let high = "\
levelDefine: high
enum Shape:
    Circle(radius: int)
    Empty
fn size(n: int) -> string:
    match n:
        0: return 'none'
        -5..0: return 'below'
        1..=9: return 'small'
        n if n % 2 == 0: return 'even {n}'
        10..20, 31 if n > 12: return 'some'
        else: return 'large'
fn describe(shape: Shape) -> string:
    match shape:
        Circle(r) if r > 10: return 'big'
        Circle(r): return 'circle {r}'
        Empty: return 'empty'
fn kind(value: any) -> string:
    match value:
        int as n if n > 3: return 'more'
        int: return 'int'
        else: return '?'
for n in [0, -5, -1, -6, 1, 9, 10, 11, 13, 31, 33]: println(size(n))
println(describe(Shape.Circle(11)), describe(Shape.Circle(2)), describe(Shape.Empty))
println(kind(4), kind(2), kind('x'))
word = 'hel' + 'lo'
match word:
    w if len(w) > 9: println('long')
    w if w == 'hello': println('hi ' + w)
    else: println('?')
";
    let expected = "none\nbelow\nbelow\neven -6\nsmall\nsmall\neven 10\nlarge\nsome\nsome\nlarge\n\
                    big circle 2 empty\nmore int ?\nhi hello\n";
    assert_eq!(output_without_leaks("guards", high), expected);
    let low = "\
levelDefine: low
fn main() {
    for n in 0..4 {
        switch n {
            case 0..=1: println(\"a\");
            case x if x == 2: println(\"b\");
            default: println(\"c\");
        }
        match n { 0..2 => println(\"d\"), else => println(\"e\") }
    }
}
";
    assert_eq!(
        output_of_program("ranges_low", low),
        "a\nd\na\nd\nb\ne\nc\ne\n"
    );
}

#[test]
fn a_match_can_give_a_value() {
    let high = "\
levelDefine: high
enum Shape:
    Circle(radius: float)
    Empty
fn area(shape: Shape) -> float:
    return match shape:
        Circle(r): 3.0 * r
        Empty: 0
x = 2
name = match x:
    1: 'one'
    2, 3: 'fe' + 'w'
    else: 'many'
println(name, area(Shape.Circle(2.0)), area(Shape.Empty))
size: i64 = match name:
    'few': 5
    else: 6
println(size)
";
    assert_eq!(
        output_without_leaks("match_value", high),
        "few 6.0 0.0\n5\n"
    );
    let low = "\
levelDefine: low
fn u8 pick(n: i32) {
    return match n { 0 => 7, k if k > 5 => k as u8, else => 9 };
}
fn main() {
    let big: u64 = 5000000000;
    let x: u64 = match pick(6) { 6 => big, else => 1 };
    println(x);
    println(pick(0) + pick(1));
}
";
    assert_eq!(
        output_of_program("match_value_low", low),
        "5000000000\n16\n"
    );
}

#[test]
fn a_do_runs_before_its_condition() {
    let high = "\
levelDefine: high
i = 10
do:
    i += 1
    next = i * 2
while next < 10
println(i, next)
do:
    i += 1
    if i % 2 == 0: continue
    if i > 15: break
while i < 100
println(i)
";
    assert_eq!(output_of_program("do_high", high), "11 22\n17\n");
    let low = "\
levelDefine: low
fn main() {
    var i: i32 = 0;
    do { i++; } while i < 3;
    do {
        i++;
    } while (i < 3);
    println(i);
}
";
    assert_eq!(output_of_program("do_low", low), "4\n");
}

#[test]
fn a_label_tells_which_loop_to_leave() {
    let high = "\
levelDefine: high
rows: for row in 0..4:
    for name in ['a' + 'b', 'c' + 'd']:
        text = name + '{row}'
        if row == 1: continue rows
        if row == 2: break rows
        try:
            if row == 0 and name == 'cd': continue rows
        finally:
            println('left', text)
    println('never')
println('end')
";
    let expected = "left ab0\nleft cd0\nend\n";
    assert_eq!(output_without_leaks("labels_high", high), expected);
    let low = "\
levelDefine: low
fn main() {
    var n: i32 = 0;
    outer: while true {
        defer { println(\"round\"); }
        loop {
            n++;
            switch n {
                case 1: continue outer;
                case 2: break;
                case 3: break outer;
            }
            println(n);
        }
    }
    all: for i: i32 = 0; i < 3; i++ {
        do { if i == 1 { continue all; }; println(i); } while false;
    }
}
";
    assert_eq!(
        output_of_program("labels_low", low),
        "round\n2\nround\n0\n2\n"
    );
}

#[test]
fn else_after_a_loop_runs_unless_a_break_left_it() {
    let text = "\
levelDefine: high
fn find(items: list[int], wanted: int):
    for i, item in enumerate(items):
        if item == wanted:
            println('at', i)
            break
    else:
        println('not there')
find([4, 5], 5)
find([4, 5], 6)
n = 0
while n < 2: n += 1
else: println('done', n)
for i in 0..3:
    for j in 0..3:
        if j == i: continue
        if j == 2: break
    else:
        println('whole', i)
fn first() -> int:
    for i in 0..3:
        if i == 7: break
    else:
        return 1
    return 2
println(first())
";
    assert_eq!(
        output_of_program("loop_else", text),
        "at 1\nnot there\ndone 2\nwhole 2\n1\n"
    );
}

#[test]
fn mistakes_with_loops_and_cases_are_explained() {
    let high = "levelDefine: high\nn = 3\n";
    let low = "levelDefine: low\nfn main() {\nlet n: i32 = 3;\n";
    for (start, body, wanted) in [
        (
            high,
            "for i in 0..2: break out\n",
            "no loop around this is called `out`",
        ),
        (
            high,
            "a: for i in 0..2:\n    a: for j in 0..2: break a\n",
            "`a` is already the name of a loop around this",
        ),
        (
            high,
            "switch n:\n    case 1: continue\n",
            "`continue` outside of a loop",
        ),
        (
            high,
            "match n:\n    m: pass\n    else: pass\n",
            "`m` is a variant of an enum, but this `match` is on `int`",
        ),
        (
            high,
            "match n:\n    5..2: pass\n    else: pass\n",
            "no number is in this range",
        ),
        (
            high,
            "match 'a':\n    1..2: pass\n    else: pass\n",
            "a range is a pattern for integers",
        ),
        (
            high,
            "match n:\n    m if m > 1: pass\n",
            "a `match` on `int` needs an `else`",
        ),
        (
            high,
            "x = match n:\n    1: 'a'\n    else: 2\n",
            "expected `string`, found `int`",
        ),
        (
            high,
            "x = match n:\n    1: 'a'\n",
            "a `match` on `int` needs an `else`",
        ),
        (
            high,
            "switch n:\n    case 1: pass\n    case 1: pass\n",
            "`1` is already covered",
        ),
        (
            high,
            "switch n:\n    default: pass\n    case 1: pass\n",
            "`default` must be the last case of a `switch`",
        ),
        (
            high,
            "switch n:\n    1: pass\n",
            "expected `case` or `default`",
        ),
        (
            low,
            "switch n { case 1: case 2: println(1); }\n}\n",
            "this case does nothing",
        ),
        (
            low,
            "do { } \n}\n",
            "expected `while` after the block of `do`",
        ),
        (
            low,
            "while false { } else { }\n}\n",
            "only high-level files have an `else` after a loop",
        ),
    ] {
        let found = errors_with_files("cases", &[("t.imud", &format!("{start}{body}"))], "t.imud");
        assert!(found.contains(wanted), "{body}\n{found}");
    }
}

#[test]
fn labels_and_else_work_for_every_kind_of_loop() {
    let text = "\
levelDefine: high
class Noisy:
    name: string
    fn drop(self): println('drop', self.name)
fn work(n: int):
    a: for key, value in {'x': 1, 'y': 2}:
        b: for letter in 'pq':
            for l, r in zip([1, 2], ['k', 'l']):
                if value == 2: break a
                if letter == 'q': continue a
                if l == 2: continue b
                println(key, letter, l, r)
    else: println('never')
    c: for i in range(10, 0, -3):
        d: for x, y in [(1, 2), (3, 4)]:
            noisy = Noisy(name: 'n{i}')
            switch i:
                case 10: continue d
                case 7: continue c
                default:
                    if x == 3: break c
        println('row', i)
    e: do:
        n -= 1
        for z in {1: 'o'}:
            if n == 3: continue e
            if n == 1: break e
        println('n', n)
    while n > 0
    else: println('never')
    do: n += 5
    while n < 0
f: loop:
    while true:
        switch 'x' + '':
            case 'x': break f
work(5)
";
    let text = text.replace("    do: n += 5\n", "    do:\n        n += 5\n");
    let expected = "x p 1 k\nrow 10\nn 4\nn 2\ndrop n4\n";
    let found = output_without_leaks("every_loop", &text);
    let (drops, rest): (Vec<_>, Vec<_>) = found.lines().partition(|line| line.starts_with("drop"));
    let wanted = expected.lines().filter(|line| !line.starts_with("drop"));
    assert_eq!(rest, wanted.collect::<Vec<_>>());
    assert_eq!(drops.len(), 5, "{found}");
}

#[test]
fn a_switch_can_leave_blocks_that_have_an_end() {
    let text = "\
levelDefine: low
fn i32 pick(n: i32) throws { if n > 2 { throw \"big\"; }; return n; }
fn i32 run(n: i32) {
    var total: i32 = 0;
    switch n {
        case 1..=3: {
            defer { println(\"end\"); }
            try {
                total = match pick(n) { 1 => 10, k if k == 2 => k * 100, else => 0 };
                if total == 10 { break; }
                total++;
            } catch error { total = -1; } finally { println(\"finally\"); }
        }
        default: return 7;
    }
    return total;
}
fn main() { println(run(1)); println(run(2)); println(run(3)); println(run(4)); }
";
    let expected = "finally\nend\n10\nfinally\nend\n201\nfinally\nend\n-1\n7\n";
    assert_eq!(output_of_program("switch_ends", text), expected);
}

/// What a round or a case may not have given a value cannot be read.
#[test]
fn variables_from_blocks_that_may_be_left_early_are_unknown_afterwards() {
    for (text, name) in [
        (
            "switch n:\n    case 1:\n        if n > 0: break\n        x = 1\n    default: x = 2\nprintln(x)\n",
            "x",
        ),
        ("switch n:\n    case 1: x = 1\nprintln(x)\n", "x"),
        ("do:\n    if n > 0: continue\n    x = 1\nwhile x < 1\n", "x"),
        (
            "do:\n    if n > 0: break\n    x = 1\nwhile x < 1\nprintln(x)\n",
            "x",
        ),
    ] {
        let text = format!("levelDefine: high\nn = 1\n{text}");
        let found = errors_with_files("left_early", &[("t.imud", &text)], "t.imud");
        assert!(found.contains(&format!("`{name}`")), "{text}\n{found}");
    }
    let low = "levelDefine: low\nfn main() {\nvar x: i32;\nlet n: i32 = 1;\nswitch n { case 1: if n > 0 { break; }\n x = 1;\ndefault: x = 2; }\nprintln(x);\n}\n";
    let found = errors_with_files("left_early", &[("t.imud", low)], "t.imud");
    assert!(found.contains("`x`"), "{found}");
    let fine = "levelDefine: high\nn = 1\nswitch n:\n    case 1: x = 1; break\n    default: x = 2\nprintln(x)\n";
    assert_eq!(output_of_program("left_early", fine), "1\n");
}
