//! `type_name(value)` and `for field in fields(value)`.

use super::*;

#[test]
fn types_have_names() {
    let high = "\
levelDefine: high
struct Point:
    x: int
class Box[T]:
    held: T
fn describe(value): return type_name(value)
println(type_name(3), type_name('a'), type_name(2.5), type_name([1]), type_name({'a': true}))
println(type_name(Point(x: 1)), describe(Box(held: 'a')), describe((1, 'a')))
fn loud(): 
    println('called')
    return 1
println(type_name(loud()))
";
    let expected = "int string float list[int] map[string, bool]\nPoint Box[string] (int, string)\ncalled\nint\n";
    assert_eq!(output_without_leaks("type_name", high), expected);
    let own = "levelDefine: high\nfn type_name(n): return n + 1\nfn fields(n): return [n]\nprintln(type_name(1))\nfor f in fields(4): println(f)\n";
    assert_eq!(output_without_leaks("type_name_own", own), "2\n4\n");
}

#[test]
fn programs_go_through_fields() {
    let high = "\
levelDefine: high
struct Point:
    x: int
    label: string
    path: list[int]
class Animal:
    name: string
    protected age: int = 3
    private secret: int = 7
    fn show(self):
        for field in fields(self): println('own {field.name} {field.value}')
class Dog(Animal):
    friend: Dog?
fn show(item):
    print(type_name(item) + ':')
    for field in fields(item):
        value = field.value
        print(' {field.name}={value} ({type_name(field.value)})')
    println()
fn encode(value: any) -> string:
    match value:
        int as n: return '{n}'
        string as text: return '\"' + text + '\"'
        else: return '?'
fn json(item) -> string:
    parts: list[string] = []
    for field in fields(item):
        parts.append('\"{field.name}\": ' + encode(field.value))
    return '\\{' + ', '.join(parts) + '\\}'
point = Point(x: 1, label: 'a', path: [1, 2])
show(point)
dog = Dog(name: 'Rex')
show(dog)
dog.show()
println(json(point))
total = 0
for field in fields(point):
    if field.name == 'label': continue
    total += len(field.name)
    point = Point(x: 9, label: 'b', path: [])
    println(field.value)
println(total, point.x)
for field in fields(point):
    if field.name == 'label': break
    println(field.name)
else:
    println('not here')
for field in fields(point):
    if field.name == 'none': break
else:
    println('all')
outer: for i in 0..3:
    for field in fields(point):
        if i == 1: break outer
        for other in fields(point):
            if other.name == 'label': continue outer
            println(i, field.name, other.name)
";
    let expected = "\
Point: x=1 (int) label=a (string) path=[1, 2] (list[int])
Dog: name=Rex (string) friend=null (Dog?)
own name Rex
own age 3
own secret 7
{\"x\": 1, \"label\": \"a\", \"path\": ?}
1
[1, 2]
5 9
x
all
0 x x
";
    assert_eq!(output_without_leaks("fields_high", high), expected);
    let medium = "\
levelDefine: medium
struct Size { width: int, height: float }
fn show[T](item: T) {
    for field in fields(item) { println(\"{field.name}: {field.value}\") }
}
fn main() {
    show(Size(width: 2, height: 1.5))
}
";
    let expected = "width: 2\nheight: 1.5\n";
    assert_eq!(output_without_leaks("fields_medium", medium), expected);
    let low = "\
levelDefine: low
struct Header { kind: u8, size: u32, data: [u8; 4] }
fn main() {
    var header: Header = Header(kind: 1, size: 70000, data: [1, 2, 3, 4]);
    for field in fields(header) {
        print(field.name); print(\" \"); println(type_name(field.value));
    }
    let at: *Header = &header;
    var sum: u64 = 0;
    unsafe { for field in fields(*at) { if field.name != \"data\" { println(field.value); } } }
}
";
    let expected = "kind u8\nsize u32\ndata [u8; 4]\n1\n70000\n";
    let low = low.replace("    var sum: u64 = 0;\n", "").replace(
        "if field.name != \"data\" { println(field.value); }",
        "println(field.value);",
    );
    let expected = expected.to_string() + "[1, 2, 3, 4]\n";
    assert_eq!(output_of_program("fields_low", &low), expected);
}

#[test]
fn constants_can_come_from_fields() {
    let text = "\
levelDefine: high
struct Point:
    x: int
    y: int
const NAMES = names(Point(x: 1, y: 2))
const fn names[T](item: T) -> list[string]:
    found: list[string] = []
    for field in fields(item): found.append('{field.name}{field.value}')
    return found
println(NAMES)
";
    let expected = "[\"x1\", \"y2\"]\n";
    assert_eq!(output_without_leaks("fields_const", text), expected);
}

#[test]
fn fields_of_other_files_stay_hidden() {
    let library = "levelDefine: high\npublic struct Account:\n    public owner: string\n    balance: int\npublic struct Key:\n    value: int\npublic fn account(): return Account(owner: 'Ana', balance: 3)\npublic fn key(): return Key(value: 3)\n";
    let main =
        "levelDefine: high\nimport lib\nfor field in fields(lib.account()): println(field.name)\n";
    let files = [("t.aion", main), ("lib.aion", library)];
    let out = with_files("fields_files", &files, &["run", "t.aion"]);
    assert_eq!(stdout(&out), "owner\n", "{}", stderr(&out));
    let main =
        "levelDefine: high\nimport lib\nfor field in fields(lib.key()): println(field.name)\n";
    let files = [("t.aion", main), ("lib.aion", library)];
    let found = errors_with_files("fields_hidden", &files, "t.aion");
    assert!(
        found.contains("no field of `lib.Key` can be used here"),
        "{found}"
    );
}

#[test]
fn mistakes_with_fields_are_explained() {
    let start = "levelDefine: high\nstruct P:\n    x: int\n    s: string\np = P(x: 1, s: 'a')\n";
    for (index, (text, message)) in [
        (
            "for f in fields(3): println(f.name)\n",
            "`int` has no fields",
        ),
        ("x = fields(p)\n", "`fields` is only for a `for`"),
        (
            "for f in fields(p): println(f)\n",
            "`f` is a field, and not a value",
        ),
        (
            "for f in fields(p): println(f.size)\n",
            "a field has a `name` and a `value`",
        ),
        ("for f in fields(p): f.value = 2\n", "`f` cannot change"),
        ("for f in fields(p): f = 2\n", "`f` cannot change"),
        (
            "for f in fields(p): f.value.append(2)\n",
            "`f` cannot change",
        ),
        (
            "for f in fields(p): f()\n",
            "`f` is a field, and not a value",
        ),
        (
            "for f in fields(p): println(f.value + 1)\n",
            "`f.name` is `s`",
        ),
        (
            "for f in fields(): println(1)\n",
            "`fields` takes 1 argument",
        ),
        ("println(type_name())\n", "`type_name` takes 1 argument"),
        (
            "for i, f in fields(p): println(1)\n",
            "`fields` gives one name",
        ),
        (
            "println([f.name for f in fields(p)])\n",
            "`fields` is only for a `for`",
        ),
        (
            "enum E:\n    A\nfor f in fields(E.A): println(1)\n",
            "`E` has no fields",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let text = format!("{start}{text}");
        let name = format!("fields_wrong_{index}");
        let found = errors_with_files(&name, &[("t.aion", &text)], "t.aion");
        assert!(found.contains(message), "{text}\n{found}");
        assert_eq!(found.matches("error:").count(), 1, "{text}\n{found}");
    }
}

/// Each round has variables of its own, also where a later use gives them their type.
#[test]
fn rounds_have_variables_of_their_own() {
    let text = "\
levelDefine: high
struct Point:
    x: int
    label: string
class Node:
    next: Node?
class Pair:
    left: Node
    right: Point
fn walk(item, depth: int):
    for field in fields(item):
        seen = []
        seen.append(field.value)
        value = field.value
        println(depth, field.name, seen, value)
point = Point(x: 1, label: 'a')
walk(point, 1)
for field in fields(Pair(left: Node(next: null), right: point)):
    for inner in fields(field.value):
        value = inner.value
        println(field.name, inner.name, value)
tasks: list[Task[string]] = []
fn loud(text: string): return text + '!'
for field in fields(point): tasks.append(async loud(field.name))
for task in tasks: println(await task)
value = 3
for field in fields(point): value += len(field.name)
println(value)
";
    let expected =
        "1 x [1] 1\n1 label [\"a\"] a\nleft next null\nright x 1\nright label a\nx!\nlabel!\n9\n";
    assert_eq!(output_without_leaks("fields_rounds", text), expected);
}
