//! What differs between levels, and files of several together.

use super::*;

#[test]
fn high_level_programs_run() {
    let text = r#"levelDefine: high
# Statements outside functions run from top to bottom.
struct Point:
    x: float
    y: float

enum Shape:
    Circle(center: Point, radius: float)
    Square(side: float)
    Empty

fn area(shape: Shape):
    match shape:
        Circle(_, r): return 3 * r * r
        Square(side):
            twice = side * side
            return twice
        Empty: return 0

total = 0.0
for i in 0..3:
    if i == 0: s = Shape.Circle(Point(x: 1, y: 2), 2)
    elif i == 1: s = Shape.Square(1.5)
    else:
        s = Shape.Empty
    total += area(s)
    println("{i}: {area(s)}")
println(total)

name = "a"
while not (name == "aaaa"):
    name += "a"
    if name == "aaa" and total > 1: continue
    println(name)

p = Point(x: 1, y: 1)
q = p
q.x = 5
println(p.x + q.x)
small: u8 = 200
println(small)
println(countdown(3))

fn countdown(n: int):
    text = ""
    loop:
        if n == 0 or n < 0: break
        text += "{n} "
        n -= 1
    return text + "go"
"#;
    assert_eq!(
        output_of_program("high", text),
        "0: 12.0\n1: 2.25\n2: 0.0\n14.25\naa\naaaa\n6.0\n200\n3 2 1 go\n"
    );
}

#[test]
fn files_of_different_levels_work_together() {
    let files = [
        (
            "main.imud",
            "import middle\nimport low.{Pair, sum}\nprintln(middle.twice(sum(Pair(a: 1, b: 2))))\n",
        ),
        (
            "middle.imud",
            "levelDefine: medium\nimport top\npublic fn int twice(n: int) { let r = top.add(n, n); return r }\n",
        ),
        (
            "top.imud",
            "levelDefine: high\npublic fn add(a: int, b: int): return a + b\n",
        ),
        (
            "low.imud",
            "levelDefine: low\npublic struct Pair { public a: i64, public b: i64 }
            public fn i64 sum(p: Pair) { let s: i64 = p.a + p.b; return s }\n",
        ),
    ];
    // Without a level, as `with_files` would add one.
    let dir = workdir("levels");
    for (name, text) in files {
        fs::write(dir.join(name), text).unwrap();
    }
    let out = isimud(&dir, &["run", "main.imud"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "6\n");
}

#[test]
fn strings_in_high_level_programs_are_freed_exactly_once() {
    let text = r#"levelDefine: high
struct Tag:
    text: string
fn grow(text: string, tag: Tag):
    text += "!"
    text = text + tag.text
    tag.text = text + "?"
    tag = Tag(text: tag.text + "{1}")
    return tag.text
for i in 0..4:
    if i % 2 == 0: word = "even{i}"
    else:
        word = "odd{i}"
        if i == 3: break
    println(grow(word, Tag(text: "t{i}")))
println(grow("a", Tag(text: "b")))
word = "after"
println(word)
"#;
    assert_eq!(
        output_without_leaks("high_leaks", text),
        "even0!t0?1\nodd1!t1?1\neven2!t2?1\na!b?1\nafter\n"
    );
}

#[test]
fn errors_in_high_level_programs_point_at_the_code() {
    let dir = workdir("high_errors");
    fs::write(
        dir.join("a.imud"),
        "x = 1\nif x > 0:\n    y = 2\nprintln(y)\n",
    )
    .unwrap();
    let out = isimud(&dir, &["check", "a.imud"]);
    assert_eq!(
        stderr(&out),
        "error: `y` may have no value here
 --> a.imud:4:9
  |
4 | println(y)
  |         ^
  = help: give it a value before, so that every path to this line sets it
"
    );
}

#[test]
fn hints_for_low_files_work_in_low_files() {
    for (text, help) in [
        (
            "fn main() { let x: i64 = 1; let y: i32 = x; }",
            "convert it with `x as i32`",
        ),
        (
            "fn main() { let x: list[i32] = [1]; println(x[1.0]); }",
            "convert it with `x as i32`",
        ),
        (
            "fn main() { let x: list = [1]; }",
            "write it in brackets, as in `list[i32]`",
        ),
        (
            "fn main() { println([]); }",
            "write it, as in `items: list[i32] = []`",
        ),
        (
            "fn main() { println(1 as i64 + 1.5 as f64); }",
            "convert one side, as in `x as i64`",
        ),
        (
            "fn main() { }\nfn f(x) { }",
            "parameters need a type, as in `x: i32`; only high-level files can leave it out",
        ),
    ] {
        let text = format!("levelDefine: low\n{text}\n");
        let found = errors_with_files("lowhints", &[("a.imud", &text)], "a.imud");
        assert!(found.contains(&format!("= help: {help}\n")), "{found}");
    }
}

#[test]
fn high_level_files_can_be_written_like_python() {
    let text = "levelDefine: high
n = 10
a, b = 0, 1

fibonacci_numbers = []

for _ in range(n):
    fibonacci_numbers.append(str(a))
    a, b = b, a + b

print(' '.join(fibonacci_numbers))
println('')
println('it\\'s \"{a}\" {'in {b}'} {\"x\"} \\\\')
println(\"it's {'a' + \"b\"}\")
for i in range(2, 5): print(i)
for i in range(5, 2): print(i)
for i in range(10, 0, -3): print(\" {i}\")
for i in range(0, 7, 3): print(\" {i}\")
for i in range(3, 3, 1): print(i)
for i in range(0, 5, -1): print(i)
for i in range(len(fibonacci_numbers)):
    if i == 1: continue
    if i == 3: break
    print(\" #{i}\")
println('')
small: u8 = 2
for i in range(small): print(i)
least: i8 = -128
most: i8 = 127
for i in range(least, most, 100): print(\" {i}\")
println('')
name = '  Ana Lima '
println(name.trim().upper() + '|' + name.lower())
println('{name.contains('Lima')} {name.find('Ana')} {'a-b-c'.split('-')} {'abc'.length()}')
println('abcdef'.slice(1, 3) + 'aXa'.replace('X', '-'))
println('{'abc'.starts_with('ab')} {'abc'.ends_with('ab')}')
words = {'k': 'v,w'}
for word in words['k'].split(','): print(word.upper())
println(shout('hey'))
println(str([1.5]) + str(true))

fn shout(text):
    return text.upper() + '!'
";
    assert_eq!(
        output_without_leaks("like_python", text),
        "0 1 1 2 3 5 8 13 21 34\nit's \"55\" in 89 x \\\nit's ab\n234 10 7 4 1 0 3 6 #0 #2\n\
         01 -128 -28 72\nANA LIMA|  ana lima \ntrue 2 [\"a\", \"b\", \"c\"] 3\nbca-a\ntrue false\nVW\
         HEY!\n[1.5]true\n"
    );
    let own = "levelDefine: high
println(range(3))
println(str(4))
for x in range(2): println(x)
fn range(n: int) -> list[int]: return [n, n]
fn str(n: int) -> int: return n + 1
";
    assert_eq!(output_without_leaks("own_range", own), "[3, 3]\n5\n2\n2\n");
    assert_program_panics(
        "range_by_zero",
        "levelDefine: high\nstep = 0\nfor i in range(0, 3, step): println(i)\n",
        "",
        "division by zero at t.imud:3:10",
    );
}

#[test]
fn mistakes_in_what_looks_like_python_are_explained() {
    let cases = [
        ("x = range(3)", "`range` is only for a `for`"),
        ("for i in range(): pass", "`range` takes 1 to 3 numbers"),
        (
            "for i in range(1, 2, 3, 4): pass",
            "`range` takes 1 to 3 numbers",
        ),
        ("for i in range(0, 3, 0): pass", "a range cannot go on by 0"),
        ("for i in range(1.5): pass", "float"),
        ("for i in range('a'): pass", "string"),
        (
            "x: u8 = 9\nfor i in range(x, 0, 1): pass",
            "cannot be of type `u8`",
        ),
        ("println(' a '.strip())", "it is called `trim`"),
        ("println(['a'].join(', '))", "write the separator first"),
        ("println('a'.upper(1))", "`upper` takes 0 arguments"),
        (
            "println(','.join([1, 2]))",
            "expected `string`, found `int`",
        ),
        ("println((5).upper())", "`int` has no `upper`"),
        ("println('a)", "unterminated string"),
        ("println('a {1')", "string interpolation is never closed"),
    ];
    for (index, (text, message)) in cases.iter().enumerate() {
        let text = format!("levelDefine: high\n{text}\n");
        let test = format!("python_{index}");
        let shown = errors_with_files(&test, &[("t.imud", &text)], "t.imud");
        assert!(shown.contains(message), "{text}\n{shown}");
    }
}

#[test]
fn high_level_files_use_other_levels_and_objects_as_errors() {
    let lo = "levelDefine: low\npublic fn i32 half(x: i32) { return x / 2 }\n";
    let text = r#"levelDefine: high
import lo
ages = {'ana': 3, 'bia': 5}
for name, age in ages: println('{name} {age}')
for name, age in ages.items(): println('{name} {age}')
for i, name in enumerate(['x', 'y']): println('{i} {name}')
x = 9
y = lo.half(x)
println(y + x)
total: int
total = y
println(total | 16)
if 'ana' in ages and 'z' not in ages: println('in')
if 3 in [1, 2]: println('no')
class NotFound:
    what: string
class Deep(NotFound):
    n: int
fn look(n: int):
    if n == 1: raise Deep(what: 'one', n: 1)
    if n == 2: raise NotFound(what: 'two')
    raise 'other'
for n in range(1, 4):
    try: look(n)
    except Deep as d: println('deep {d.n}')
    except NotFound as e: println(e.what)
    except e: println(e)
text = 'hello'
if 'ell' in text: println('text')
raise Deep(what: 'end', n: 2)
"#;
    let out = with_files(
        "levels_mixed",
        &[("t.imud", text), ("lo.imud", lo)],
        &["run", "t.imud"],
    );
    let expected = r#"ana 3
bia 5
ana 3
bia 5
0 x
1 y
13
20
in
deep 1
two
other
text
"#;
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
    let error = "unhandled error: Deep(what: \"end\", n: 2) at t.imud:30:1\n";
    assert_eq!(stderr(&out), error);
    let text = "levelDefine: high\nimport lo\nx = 3000000000\nprintln(lo.half(x))\n";
    let out = with_files(
        "levels_fit",
        &[("t.imud", text), ("lo.imud", lo)],
        &["run", "t.imud"],
    );
    assert!(stderr(&out).contains("panic"), "{}", stderr(&out));
}
