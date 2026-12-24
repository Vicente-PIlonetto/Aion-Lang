//! Calls, recursion, parameters and the end of the stack.

use super::*;

#[test]
fn functions_take_and_return_values_of_every_type() {
    let text = "fn main() {
        println(sub(10, 4))
        println(second(true, \"no\", \"yes\"))
        println(flip(false))
    }
    fn int sub(a: int, b: int) { return a - b }
    fn string second(flag: bool, a: string, b: string) {
        let kept = b
        return kept
    }
    fn bool flip(b: bool) { return !b }";
    assert_eq!(output_of_program("functions", text), "6\nyes\ntrue\n");
}

#[test]
fn recursion_stops_through_short_circuit() {
    let text = "fn main() { println(even(10)); println(even(7)) }
    fn bool even(n: int) { return n == 0 || n > 1 && even(n - 2) }";
    assert_eq!(output_of_program("recursion", text), "true\nfalse\n");
}

#[test]
fn operands_and_arguments_run_from_left_to_right() {
    let text = "fn main() { println(add(say(1), say(2)) + say(3)) }
    fn int say(n: int) { println(n); return n }
    fn int add(a: int, b: int) { return a + b }";
    assert_eq!(output_of_program("order", text), "1\n2\n3\n6\n");
}

#[test]
fn output_before_a_panic_is_kept() {
    let out = run_main("flush", "println(\"before\")\n1 / 0\nprintln(\"after\")");
    assert_eq!(stdout(&out), "before\n");
}

#[test]
fn endless_recursion_panics_and_names_the_function() {
    assert_program_panics(
        "endless",
        "fn main() {\n    println(\"before\")\n    println(down(1))\n}\nfn int down(n: int) { return down(n) + 1 }",
        "before\n",
        "stack overflow in `down` at t.aion:5:8",
    );
    assert_program_panics(
        "endless_main",
        "fn main() { main() }",
        "",
        "stack overflow in `main` at t.aion:1:25",
    );
}

#[test]
fn endless_recursion_through_large_frames_and_strings_panics() {
    // Each call takes far more stack than the runtime keeps in reserve.
    let variables: Vec<_> = (0..30000).map(|i| format!("let v{i} = n\n")).collect();
    let variables = variables.concat();
    assert_program_panics(
        "large_frames",
        &format!("fn main() {{ large(1) }}\nfn large(n: int) {{\n{variables}large(n)\n}}"),
        "",
        "stack overflow in `large` at t.aion:2:4",
    );
    assert_program_panics(
        "endless_strings",
        "fn main() { println(grow(\"a\")) }\nfn string grow(s: string) { return grow(\"{s == s}{1.5}\") + s }",
        "",
        "stack overflow in `grow` at t.aion:2:11",
    );
}

#[test]
fn deep_recursion_that_ends_still_works() {
    let text = "fn main() { println(depth(5000)) }
    fn int depth(n: int) { if n == 0 { return 0 }; return depth(n - 1) + 1 }";
    assert_eq!(output_of_program("deep", text), "5000\n");
}

#[test]
fn a_function_can_call_itself_before_its_first_return() {
    let text = "\
levelDefine: high
println(f(1))
println(even(7))
println(first(3))

fn first(n: int):
    return second(n)

fn second(n: int):
    if n > 0:
        rest = first(n - 1)
        return rest + 1
    return 10

fn f(n: int):
    if n > 0:
        if f(n - 1) == 1:
            return 2
        return 3
    return 1

fn even(n: int):
    if n > 0:
        before = odd(n - 1)
        if before: return true
        return false
    return true

fn odd(n: int):
    if n > 0:
        before = even(n - 1)
        if before: return true
        return false
    return false
";
    let out = with_files("early", &[("a.aion", text)], &["run", "a.aion"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "2\nfalse\n13\n");
}

#[test]
fn parameters_can_leave_out_their_types() {
    let main = "\
levelDefine: high
import lib
struct Point:
    x: int
println(add(1, 2))
println(add(1.5, 2.0))
println(add(\"a\", \"b\"))
println(add(add(1, 2), 3))
println(size(4, \"four\"))
println(size(\"four\", 4))
println(power(2.0, 10))
println(power(3, 4))
println(same(Point(x: 7)).x)
println(lib.twice(21))
println(lib.twice(\"ab\"))
println(even(10))
shout(\"hi\")
shout(true)
println(scaled(3, 0.5))

fn add(a, b): return a + b
fn size(a, b): return \"{a} is {b}\"
fn power(base, times: int):
    if times == 0: return base // base
    return base * power(base, times - 1)
fn same(p): return p
fn even(n):
    if n == 0: return true
    return odd(n - 1)
fn odd(n):
    if n == 0: return false
    return even(n - 1)
fn shout(what):
    what = same(what)
    println(\"{what}!\")
fn scaled(n: float, by) -> float: return n * by
";
    let files = [
        ("main.aion", main),
        (
            "lib.aion",
            "levelDefine: high\npublic fn twice(x): return x + x\n",
        ),
    ];
    let out = with_files("untyped", &files, &["run", "main.aion"]);
    assert_eq!(stderr(&out), "");
    let expected =
        "3\n3.5\nab\n6\n4 is four\nfour is 4\n1024.0\n81\n7\n42\nabab\ntrue\nhi!\ntrue!\n1.5\n";
    assert_eq!(stdout(&out), expected);
}

#[test]
fn calls_can_leave_out_parameters_with_a_default() {
    let files = [
        (
            "a.aion",
            "levelDefine: high\nimport lib\nfn both(a, b = \"x\", c: f32 = -1.5): println(\"{a} {b} {c}\")\n\
             both(1)\nboth(\"y\", 2)\nboth(true, false, 0.5)\nprintln(lib.add())\nprintln(lib.add(5))\n",
        ),
        (
            "lib.aion",
            "levelDefine: low\npublic fn i64 add(a: i64 = 2, b: i64 = -3) { return a * b; }\n",
        ),
    ];
    let out = with_files("defaults", &files, &["run", "a.aion"]);
    let expected = "1 x -1.5\ny 2 -1.5\ntrue false 0.5\n-6\n-15\n";
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
}

/// What a function keeps in its variables can be larger than the reserve of the stack.
#[test]
fn functions_with_large_variables_report_a_stack_overflow() {
    for size in [1000, 100_000, 200_000] {
        let text = format!(
            "levelDefine: low
fn i64 deep(n: i64) {{
    var room: [u8; {size}] = [0; {size}];
    room[n % 10] = 1;
    return deep(n + 1) + room[3] as i64;
}}
fn main() {{ println(deep(0)); }}
"
        );
        let out = with_files(
            &format!("large_frames_{size}"),
            &[("t.aion", &text)],
            &["run", "t.aion"],
        );
        assert_eq!(out.status.code(), Some(101), "{size}: {}", stderr(&out));
        assert!(
            stderr(&out).contains("panic: stack overflow in `deep`"),
            "{size}: {}",
            stderr(&out)
        );
    }
}

/// Found by the fuzzer: checking a default that calls its own function never ended.
#[test]
fn defaults_that_need_themselves_are_errors() {
    for (name, text) in [
        ("function", "fn f(x = f()): return x\nprintln(f())\n"),
        (
            "two",
            "fn f(x = g()): return x\nfn g(y = f()): return y\nprintln(f())\n",
        ),
        (
            "generic",
            "fn f[T](x: T, y: int = f(1)) -> T: return x\nprintln(f(1))\n",
        ),
        ("struct", "struct S:\n    x: list[S] = [S()]\ny = S()\n"),
        ("class", "class A:\n    x: A = A()\ny = A()\n"),
        (
            "init",
            "class A:\n    x: int\n    fn init(self, n: int = A().x): self.x = n\ny = A()\n",
        ),
        (
            "method",
            "class A:\n    fn m(self, n: int = A().m()) -> int: return n\nprintln(A().m())\n",
        ),
        (
            "base",
            "class A:\n    x: B? = B()\nclass B(A):\n    y: int = 1\nz = B()\n",
        ),
    ] {
        let text = format!("levelDefine: high\n{text}");
        let found = errors_with_files(&format!("defaults_{name}"), &[("t.aion", &text)], "t.aion");
        let expected = "error: a default has to be a plain value";
        assert!(found.starts_with(expected), "{name}: {found}");
    }
}

#[test]
fn arguments_can_have_names() {
    let program = r#"
fn string show(name: string, size: int = 1, color: string = "red", bold: bool = false) {
    return "{name} {size} {color} {bold}";
}
fn string pair[T](first: T, second: T, note: string = "none") { return "{first} {second} {note}"; }
struct Point {
    x: int, y: int,
    fn int moved(self, by: int = 1, times: int = 1) { return self.x + by * times; }
}
class Account {
    owner: string; balance: int;
    fn init(self, owner: string, balance: int = 5, extra: int = 0) {
        self.owner = owner;
        self.balance = balance + extra;
    }
    fn int after(self, add: int = 0, take: int = 0) { return self.balance + add - take; }
}
class Box[T] {
    item: T; note: string;
    fn init(self, item: T, count: int = 1, note: string = "-") {
        self.item = item;
        self.note = "{note}{count}";
    }
}
interface Speaks { fn string say(self, text: string, loud: bool); }
class Dog(Speaks) {
    fn string say(self, text: string, loud: bool) { return "{text} {loud}"; }
}
fn string ask(who: Speaks) { return who.say("woof", loud: true); }
fn int said(n: int) { print("{n} "); return n; }
fn main() throws {
    println(show("a", bold: true));
    println(show(name: "b", color: "blue"));
    println(show("c", 2, "green", bold: true));
    println(pair(1, second: 2));
    println(pair(first: "x", second: "y", note: "z"));
    let point = Point(x: 1, y: 2);
    println(point.moved(times: 3));
    let account = Account("Ana", extra: 2);
    println("{account.owner} {account.balance} {account.after(take: 3)}");
    let box = Box(true, note: "n");
    println("{box.item} {box.note}");
    println(ask(Dog()));
    println(point.moved(by: said(2), times: said(4)));
    println(await async show("d", bold: true));
}
"#;
    let expected = "a 1 red true\nb 1 blue false\nc 2 green true\n1 2 none\nx y z\n4\n\
                    Ana 7 4\ntrue n1\nwoof true\n2 4 9\nd 1 red true\n";
    assert_eq!(output_of_program("named_arguments", program), expected);
    let high = "levelDefine: high
import std.time
fn area(width, height = 2, unit: string = 'm'): return str(width * height) + unit
println(area(3, unit: 'cm'), area(width: 1.5, height: 2.0))
if area(1, unit: 'x') == '2x': println(time.date(2026, 12, 25, minute: 30))
";
    let out = output_of_program("named_arguments_high", high);
    assert!(out.starts_with("6cm 3.0m\n"), "{out}");
    assert!(out.contains("minute: 30"), "{out}");
}
