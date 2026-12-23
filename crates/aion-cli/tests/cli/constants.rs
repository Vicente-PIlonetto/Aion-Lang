//! Constants outside types, and functions that run while compiling.

use super::*;

#[test]
fn functions_can_run_while_compiling() {
    let text = "\
levelDefine: high
const SIZE = square(16)
const PRIMES = primes(30)
const NAMES = {'a': 1, 'b': SIZE}
const TITLE = 'size ' + '{SIZE}'
const ORIGIN = Point(x: 1, y: twice(2))
const PAIR = divide(17, 5)
const LIGHT = next(Light.Red)
const fn square(n: int) -> int: return n * n
const fn twice(n: int): return n * 2
const fn divide(a: int, b: int): return a // b, a % b
const fn primes(limit: int) -> list[int]:
    found: list[int] = []
    for n in 2..limit:
        for other in found:
            if n % other == 0: break
        else:
            found.append(n)
    return found
const fn next(light: Light) -> Light:
    match light:
        Red: return Light.Green(3)
        Green(n): return Light.Red
struct Point:
    x: int
    y: int
enum Light:
    Red
    Green(seconds: int)
println(SIZE, PRIMES, PRIMES[-1], NAMES['b'])
println(TITLE, ORIGIN, PAIR, LIGHT)
n = 5
println(square(n), primes(n))
copy = PRIMES
copy.append(1)
println(len(PRIMES), len(copy))
switch 256:
    case SIZE: println('size')
";
    let expected = "256 [2, 3, 5, 7, 11, 13, 17, 19, 23, 29] 29 256\nsize 256 Point(x: 1, y: 4) (3, 2) Green(seconds: 3)\n25 [2, 3]\n10 11\nsize\n";
    assert_eq!(output_without_leaks("const_high", text), expected);
}

/// The program has the results, and nothing that finds them.
#[test]
fn only_the_result_is_in_the_program() {
    let text = "\
levelDefine: low
const SIZE: i32 = 4 * 4;
const LENGTH: i32 = doubled(SIZE);
const TABLE: [u32; 256] = make_table();
const fn i32 doubled(n: i32) { return n * 2; }
const fn [u32; 256] make_table() {
    var table: [u32; 256] = [0; 256];
    for i in 0..256 {
        var value: u32 = i as u32;
        for _ in 0..8 {
            if value & 1 == 1 { value = (value >> 1) ^ 0xEDB88320; } else { value >>= 1; }
        }
        table[i] = value;
    }
    return table;
}
struct Block { data: [u8; SIZE] }
fn u32 crc(text: []u8) {
    var value: u32 = 0xFFFFFFFF;
    for i in 0..len(text) {
        value = (value >> 8) ^ TABLE[(value ^ text[i] as u32) & 255];
    }
    return ~value;
}
fn main() {
    var room: [i32; LENGTH] = [7; LENGTH];
    room[1] = 8;
    let block: Block = Block(data: [1; SIZE]);
    println(len(room)); println(len(block.data)); println(room[1] + room[31]);
    println(crc(b\"123456789\"));
}
";
    assert_eq!(
        output_of_program("const_low", text),
        "32\n16\n15\n3421780262\n"
    );
    let args = ["build", "t.aion", "--emit-llvm"];
    let ir = stdout(&with_files("const_low_ir", &[("t.aion", text)], &args));
    assert!(!ir.contains("make_table"), "{ir}");
    assert!(!ir.contains("doubled"), "{ir}");
}

/// The same operations give the same results in both ways.
#[test]
fn both_ways_to_run_agree() {
    let high = "\
levelDefine: high
const RESULT = work()
const fn work() -> list[string]:
    out: list[string] = []
    for a in [7, -7, 0, 9223372036854775807, -9223372036854775808]:
        for b in [3, -3, 1, 64]:
            out.append('{a // b} {a % b} {a & b} {a | b} {a ^ b} {~a} {a < b} {a >= b}')
            out.append('{(a >> 62) << 3} {(a % 1000) ** 3} {a / b < 1.5} {float(a) // 2.5 == -3.0}')
    for a in [7.5, -7.5, 0.0]:
        for b in [2.0, -2.5]:
            out.append('{int(a)} {int(a // b)} {int(a % b * 10.0)} {a % b < b} {a == b}')
    words = ['pear', 'fig', 'apple', 'äö€']
    words.sort()
    for word in words: out.append(word)
    words.reverse()
    words.insert(1, 'kiwi')
    out.append('{words.pop()} {len(words)} {words[-1]} {words[1..3][0]}')
    words.remove('fig')
    out.append(words[0] + words[-1])
    out.append('äö€'[1] + 'abc'[0..2])
    seen: map[string, int] = {}
    for word in ['a', 'b', 'a', 'c']:
        seen[word] = seen.get(word, 0) + 1
    seen.remove('b')
    for word, count in seen: out.append('{word}{count}')
    out.append('{'b' in seen} {'a' in seen} {len(seen)} {(1, 'x') == (1, 'x')}')
    total = 0
    i = 0
    while true:
        i += 1
        if i % 2 == 0: continue
        if i > 20: break
        total += i if i > 5 else -i
    grid = [[0, 0], [0, 0]]
    other = grid
    grid[1][0] = total
    out.append('{grid[1][0]} {other[1][0]} {grid == other}')
    return out
assert_same = work() == RESULT
println(assert_same, len(RESULT))
for line in RESULT: println(line)
";
    let found = output_without_leaks("const_same_high", high);
    assert!(found.starts_with("true "), "{found}");
    assert!(found.contains("\nc1\n") && found.contains("ö"), "{found}");
    let low = "\
levelDefine: low
const RESULT: [i64; 24] = work();
const WIDE: u128 = wide(3);
const SMALL: f32 = third(1.0);
const fn u128 wide(n: u32) { return (~(0 as u128)) / (n as u128) + (1 << 127); }
const fn f32 third(n: f32) { return n / 3.0 + 0.1; }
const fn [i64; 24] work() {
    var out: [i64; 24] = [0; 24];
    var at: i32 = 0;
    let bytes: [i8; 4] = [-128, 127, -1, 5];
    for i in 0..4 {
        let b: i8 = bytes[i];
        out[at] = (b >> 1) as i64; at++;
        out[at] = (b << 3) as i64; at++;
        out[at] = (b as i64) / 3; at++;
        out[at] = (b as i64) % 3; at++;
        out[at] = ~b as i64; at++;
        out[at] = (b as f32 * 1.7) as i64; at++;
    }
    return out;
}
fn main() {
    let again: [i64; 24] = work();
    for i in 0..24 { if again[i] != RESULT[i] { println(i); } }
    println(WIDE == wide(3)); println(SMALL == third(1.0)); println(RESULT[0]); println(RESULT[1]); println(WIDE);
}
";
    let expected = "true\ntrue\n-64\n0\n283568639100782052886145506193140176213\n";
    assert_eq!(output_of_program("const_same_low", low), expected);
}

#[test]
fn constants_are_used_from_other_files() {
    let library = "levelDefine: medium\npublic const LIMIT = area(3, 4)\nconst HIDDEN = 5\npublic const fn int area(a: int, b: int) { return a * b + HIDDEN - 5 }\n";
    let main = "levelDefine: high\nimport lib\nimport lib.{LIMIT, area}\nconst MORE = lib.LIMIT + LIMIT + area(1, 1)\nclass Box:\n    const MAX = lib.area(2, 5) + MORE\nprintln(MORE, LIMIT, Box.MAX)\n";
    let files = [("t.aion", main), ("lib.aion", library)];
    let out = with_files("const_files", &files, &["run", "t.aion"]);
    assert_eq!(stdout(&out), "25 12 35\n", "{}", stderr(&out));
    let main = "levelDefine: high\nimport lib\nprintln(lib.HIDDEN)\n";
    let files = [("t.aion", main), ("lib.aion", library)];
    let found = errors_with_files("const_hidden", &files, "t.aion");
    assert!(
        found.contains("`HIDDEN` of module `lib` is not public"),
        "{found}"
    );
    assert!(found.contains("public const HIDDEN"), "{found}");
}

#[test]
fn what_cannot_run_while_compiling_is_explained() {
    for (index, (text, message)) in [
        (
            "const A = f(3)\nfn f(n: int): return n\n",
            "`f` is not a `const fn`",
        ),
        (
            "const fn f(): println(1)\nf()\n",
            "`println` cannot run while compiling",
        ),
        (
            "import std.io\nconst A = io.input('?')\n",
            "`input` is not a `const fn`",
        ),
        ("const A = 9223372036854775807 + 1\n", "integer overflow"),
        (
            "const A = f([1, 2], 5)\nconst fn f(a: list[int], i: int) -> int: return a[i]\n",
            "index out of range",
        ),
        (
            "const A = 1 // f()\nconst fn f() -> int: return 0\n",
            "division by zero",
        ),
        (
            "const A = f()\nconst fn f() -> int:\n    while true: pass\n    return 1\n",
            "takes too long",
        ),
        (
            "const A = f(1)\nconst fn f(n: int) -> int: return f(n + 1)\n",
            "calls itself too deeply",
        ),
        (
            "const A = B\nconst B = A + 1\n",
            "the value of `A` depends on itself",
        ),
        (
            "const A = f()\nconst fn f() -> int: return A\n",
            "the value of `A` depends on itself",
        ),
        (
            "const A = f()\nconst fn f() -> int: raise 'bad luck'\n",
            "bad luck",
        ),
        ("const A = 1\nA = 2\n", "`A` is a constant"),
        (
            "const A = 1\nfn f():\n    A = 2\n    println(A)\nf()\n",
            "`A` is a constant",
        ),
        ("const A = 1\nconst A = 2\n", "`A` is already defined"),
        ("const A = 1\nfn A(): pass\n", "`A` is already defined"),
        (
            "total = 3\nconst fn f() -> int: return total\nprintln(f())\n",
            "a variable outside functions",
        ),
        (
            "class C:\n    x: int = 1\nconst A = C()\n",
            "a `C` cannot exist while compiling",
        ),
        (
            "fn f():\n    const A = 1\nf()\n",
            "a constant goes outside functions",
        ),
        (
            "const A = f('x')\nconst fn f(s: string) -> int: return int(s)\n",
            "cannot run while compiling",
        ),
        (
            "const A = sorted([(1, 2)])\n",
            "sorting anything but numbers and strings cannot run",
        ),
        ("const A: string = 3\n", "expected `string`, found `int`"),
    ]
    .into_iter()
    .enumerate()
    {
        let text = format!("levelDefine: high\n{text}");
        let found = errors_with_files(
            &format!("const_wrong_{index}"),
            &[("t.aion", &text)],
            "t.aion",
        );
        assert!(found.contains(message), "{text}\n{found}");
        assert!(!found.contains("panicked"), "{text}\n{found}");
    }
    for (index, (text, message)) in [
        ("const N: i32 = 0;\nfn main() { let a: [i32; N] = [0; N]; }", "from 1 to"),
        ("fn main() { let n: i32 = 3; let a: [i32; n] = [0; 3]; }", "`n` is not a constant"),
        ("const N: i32 = f();\nstruct S { a: [i32; N] }\nconst fn i32 f() { return 3; }\nfn main() { }", "is found too late"),
        ("const N = 3;\nfn main() { }", "`N` needs its type"),
        ("const N: u8 = 200 + 100;\nfn main() { }", "integer overflow"),
    ]
    .into_iter()
    .enumerate()
    {
        let text = format!("levelDefine: low\n{text}\n");
        let found = errors_with_files(&format!("const_low_{index}"), &[("t.aion", &text)], "t.aion");
        assert!(found.contains(message), "{text}\n{found}");
    }
}

#[test]
fn constants_can_be_everywhere_a_value_goes() {
    let text = "\
levelDefine: high
import std.math
const TOP = max([3, 7]) + math.gcd(12, 18) + abs(-1)
const BIG = [i * i for i in 0..1000]
const SUM = sum(BIG)
const NESTED = {'a': [1, 2], 'b': []}
const TREE = Node(value: 1, children: [Node(value: 2, children: [])])
const LIMIT = 10
const NAME = 'ana'
struct Node:
    value: int
    children: list[Node]
enum Shape:
    const SIDES = twice(3)
    Dot
const fn twice(n: int): return n * 2
fn kind(n: int): return match n:
    LIMIT: 'limit'
    1..LIMIT: 'below'
    else: 'above'
fn change(items: list[int]):
    items[0] = 5
    items.append(1)
    return items
println(TOP, SUM, TREE, Shape.SIDES, kind(10), kind(3), kind(11))
for i in 0..2:
    copy = NESTED
    copy['a'].append(i)
    println(copy, NESTED, change(BIG)[0], BIG[0])
if NAME == 'ana': println(NAME + '!')
";
    let expected = "14 332833500 Node(value: 1, children: [Node(value: 2, children: [])]) 6 limit below above\n{\"a\": [1, 2, 0], \"b\": []} {\"a\": [1, 2], \"b\": []} 5 0\n{\"a\": [1, 2, 1], \"b\": []} {\"a\": [1, 2], \"b\": []} 5 0\nana!\n";
    assert_eq!(output_without_leaks("const_places", text), expected);
}

/// Threads get their own copies, also of what the executable itself holds.
#[test]
fn threads_can_use_constants() {
    let text = "\
levelDefine: high
const WORDS = ['a', 'b', 'c']
fn join(words: list[string], n: int) -> string:
    words[0] = '{n}'
    text = ''
    for word in words: text += word
    return text
tasks = [async join(WORDS, i) for i in 0..4]
for task in tasks: println(await task)
println(WORDS)
";
    let expected = "0bc\n1bc\n2bc\n3bc\n[\"a\", \"b\", \"c\"]\n";
    assert_eq!(output_without_leaks("const_threads", text), expected);
}
