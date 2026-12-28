//! `import python.name`. The tests use only modules that come with Python.

use super::library::assert_levels;
use super::*;

/// What a high-level program writes.
fn high(test: &str, text: &str) -> String {
    let text = format!("levelDefine: high\n{text}");
    let out = with_files(test, &[("t.imud", &text)], &["run", "t.imud"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(out.status.code(), Some(0));
    stdout(&out).replace("\r\n", "\n")
}

#[test]
fn modules_of_python_are_imported() {
    let text = "import python.math
import python.os.path
import python.json as js
import python.decimal.{Decimal, ROUND_DOWN}
import python.re

println(math.sqrt(16), math.pi > 3)
println(path.basename('a/b.txt'))
println(js.dumps({'b': [1, 'two', null, 2.5], 'a': (true, 'x')}, sort_keys: true))
println(Decimal('1.10') + 1, Decimal('1.19').quantize(Decimal('0.1'), rounding: ROUND_DOWN))
println(re.match('a(b+)', 'abbb').group(1))
";
    assert_eq!(
        high("python_import", text),
        "4.0 True\nb.txt\n{\"a\": [true, \"x\"], \"b\": [1, \"two\", null, 2.5]}\n2.10 1.1\nbbb\n"
    );
}

#[test]
fn values_of_python_work_like_others() {
    let text = "import python.collections
import python.json
import python.types.{SimpleNamespace}

data = json.loads('\\{\"name\": \"Ana\", \"ages\": [3, 1, 2]}')
ages = data['ages']
println(len(ages), sum(ages), max(ages), sorted(ages), ages[0:2], ages[::-1], ages[-1])
for age in ages:
    if age == 1: continue
    if age == 2: break
    println('age {age}')
for key, value in data.items(): println(key, value)
for i, age in enumerate(ages): println(i, age)
for a, b in zip(ages, ['x', 'y']): println(a, b)
println([age * 2 for age in ages if age > 1])
println(1 in ages, 9 in ages, 9 not in ages, 0 < ages[0] < 4)
first, second, third = ages
println(first + second * third, -first, first // 2, 7 % first, 2 ** first)
if ages and not data.get('none'): println('yes')
println(data.get('none') == null, data != null)
counter = collections.Counter('hello')
counter['l'] += 5
counter['z'] = 1
println(counter['l'], counter['z'])
place = SimpleNamespace(x: 1, inner: SimpleNamespace(y: 2))
place.inner.y *= 4
place.x = [1, 2]
place.x.append(3)
place.x[0] = 'a'
println(place.x, place.inner.y)
same = place.x
same += [4]
println(place.x)
grid = collections.OrderedDict([((0, 1), 'here')])
println(json.dumps([grid[0, 1]]))
";
    let expected = "3 6 3 [1, 2, 3] [3, 1] [2, 1, 3] 2
age 3
name Ana
ages [3, 1, 2]
0 3
1 1
2 2
3 x
1 y
[6, 4]
true false true true
5 -3 1 1 8
yes
True True
7 1
['a', 2, 3] 8
['a', 2, 3, 4]
[\"here\"]
";
    assert_eq!(high("python_values", text), expected);
    assert_eq!(
        output_without_leaks("python_leaks", &format!("levelDefine: high\n{text}")),
        expected
    );
}

#[test]
fn values_of_python_become_values_of_isimud() {
    let text = "import python.builtins.{eval}
import std.python

struct Person:
    name: string

fn half(x: float) -> float: return x / 2

whole: int = eval('2 ** 40')
small: u8 = eval('255')
real: float = eval('3')
exact: decimal = eval('__import__(\"decimal\").Decimal(\"1.10\")')
yes: bool = eval('1 < 2')
text: string = eval('\"olá\" * 30000')
names: list[string] = eval('(\"a\", \"b\")')
numbers: list[float] = eval('[1, 2.5]')
bytes: list[u8] = eval('b\"ab\"')
nested: list[list[int]] = eval('[[1], [], [2, 3]]')
ages: map[string, int] = eval('\\{\"ana\": 30, \"bia\": 25}')
pair: (int, string) = eval('[7, \"x\"]')
kept: list[python.Object] = eval('[1, None]')
println(whole, small, real, exact, yes, len(text), names, numbers, bytes)
println(nested, ages, pair, kept, half(eval('5')))
println(int(eval('\"12\"')) + int(eval('2.9')), float(eval('\"1.5\"')), str(eval('None')), bool(eval('[]')))
person = Person(name: eval('\"Ana\"'))
println(person)
for code in ['300', '-1', '\"x\"', 'None', 'True', '1.5']:
    try:
        small = eval(code)
    except error: println(error)
try:
    names = eval('[1]')
except error: println(error)
try:
    names = eval('\"ab\"')
except error: println(error)
try:
    ages = eval('[1]')
except error: println(error)
try:
    pair = eval('(1, \"a\", 2)')
except error: println(error)
try:
    exact = eval('1.5')
except error: println(error)
";
    let expected = "1099511627776 255 3.0 1.10 true 90000 [\"a\", \"b\"] [1.0, 2.5] [97, 98]
[[1], [], [2, 3]] {\"ana\": 30, \"bia\": 25} (7, \"x\") [1, None] 2.5
14 1.5 None false
Person(name: \"Ana\")
OverflowError: 300 does not fit in u8
OverflowError: -1 does not fit in u8
TypeError: expected a whole number, found str
TypeError: expected a whole number, found NoneType
TypeError: expected a whole number, found bool
TypeError: expected a whole number, found float
TypeError: expected a text, found int
TypeError: expected a list, found str
TypeError: expected a dict, found list
ValueError: expected 2 values, found 3
TypeError: expected a Decimal, found float
";
    assert_eq!(high("python_types", text), expected);
    assert_eq!(
        output_without_leaks("python_types_leaks", &format!("levelDefine: high\n{text}")),
        expected
    );
}

#[test]
fn values_of_isimud_go_to_python() {
    let text = "import python.builtins
import python.builtins.{repr}

big: u64 = 18446744073709551615
wide: i128 = -170141183460469231731687303715884105728
small: list[u8] = [1, 2]
flags = [true, false]
words = {'a': [1.5], 'b': []}
none: list[int] = []
ages = {1: 'x'}
price: decimal = 1.10
some: any = 'any'
println(repr(big), repr(wide), repr(small), repr(flags), repr(words), repr(none), repr(ages))
println(repr(price), repr(some), repr(('a', 1)), repr([(1, 'x')]), repr('a\\0é'), repr(['a', null]))
println(repr({1: 'a', 'b': 2}), builtins.type([some]).__name__, repr([[1, 2], [3]]))
println(repr([price]))
";
    let expected =
        "18446744073709551615 -170141183460469231731687303715884105728 [1, 2] [True, False] \
                    {'a': [1.5], 'b': []} [] {1: 'x'}
Decimal('1.10') 'any' ('a', 1) [(1, 'x')] 'a\\x00é' ['a', None]
{1: 'a', 'b': 2} list [[1, 2], [3]]
[Decimal('1.10')]
";
    assert_eq!(high("python_given", text), expected);
    assert_eq!(
        output_without_leaks("python_given_leaks", &format!("levelDefine: high\n{text}")),
        expected
    );
}

#[test]
fn errors_of_python_are_errors() {
    let text = "levelDefine: high
import python.math
import python.no_such_module
import python.sys
import std.python
import std.string

fn failing(f):
    try: f()
    except error: println(error)

failing(fn(): math.factorial(-1))
failing(fn(): no_such_module.f())
failing(fn(): math.no_such_name)
failing(fn(): python.run('raise KeyError'))
failing(fn(): sys.exit(3))
println(string.contains(str(python.traceback()), 'SystemExit'))
python.run('def f(x):\\n    return x + 1')
println(python.evaluate('f(1)'))
println(python.load('os.path').join('a', 'b') != '', python.version() != '')
math.sqrt('x')
";
    let out = with_files("python_errors", &[("t.imud", text)], &["run", "t.imud"]);
    let lines = stdout(&out);
    let lines: Vec<_> = lines.lines().collect();
    assert!(lines[0].starts_with("ValueError: "), "{lines:?}");
    assert_eq!(
        lines[1],
        "ModuleNotFoundError: No module named 'no_such_module'"
    );
    assert!(lines[2].starts_with("AttributeError: "), "{lines:?}");
    assert_eq!(
        &lines[3..],
        ["KeyError", "SystemExit: 3", "true", "2", "True True"]
    );
    assert_eq!(out.status.code(), Some(101));
    assert!(stderr(&out).contains("TypeError: "), "{}", stderr(&out));
}

#[test]
fn python_can_be_missing_or_end() {
    let dir = workdir("python_missing");
    let text = "levelDefine: high
import python.os
try: println(os.name != '')
except error: println(error)
try: os._exit(3)
except error: println(error)
try: println(os.name)
except error: println(error)
";
    fs::write(dir.join("t.imud"), text).unwrap();
    let run = |python: Option<&str>| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_isimud"));
        command.current_dir(&dir).args(["run", "t.imud"]);
        if let Some(python) = python {
            command.env("ISIMUD_PYTHON", python);
        }
        stdout(&command.output().unwrap()).replace("\r\n", "\n")
    };
    assert_eq!(
        run(None),
        "True\nPython ended before it answered\nPython has ended, so its values are gone\n"
    );
    let wrong = "the program in `ISIMUD_PYTHON` does not work as Python 3.8 or newer\n";
    assert_eq!(run(Some("no-such-python")), wrong.repeat(3));
    // One that is something else.
    assert_eq!(run(Some(env!("CARGO_BIN_EXE_isimud"))), wrong.repeat(3));
}

#[test]
fn python_and_the_program_share_the_screen_in_order() {
    let text = "import python.builtins
import python.sys

println('one')
builtins.print('two')
print('three ')
sys.stdout.write('four\\n')
println('five')
builtins.print('six', end: '!\\n')
";
    assert_eq!(
        high("python_screen", text),
        "one\ntwo\nthree four\nfive\nsix!\n"
    );
}

#[test]
fn python_works_at_each_level() {
    let medium = "import python.math
import python.collections
import python.builtins
fn main() throws {
    let root = math.sqrt(16)
    var c = collections.Counter(\"hello\")
    c[\"l\"] += 1
    for i, x in [1, 2] { c[x] = i }
    let list: list[int] = c.values()
    let (a, b) = math.modf(2.5)
    let letter: char = builtins.chr(233)
    println(\"{letter} {builtins.ord(letter)} {builtins.repr([letter])}\")
    println(\"{root} {c[\"l\"]} {list} {a} {b}\")
}
";
    let low = "import python.math
import std.python
fn main() throws {
    let root: python.Object = math.sqrt(16);
    let real: f64 = root;
    let whole: i64 = math.floor(2.5) as i64;
    if root > 3 { println(\"{real} {whole}\"); }
}
";
    assert_levels(
        "python_levels",
        [
            (
                "medium",
                medium,
                "é 233 ['é']\n4.0 3 [1, 1, 3, 1, 0, 1] 0.5 2.0\n",
            ),
            ("low", low, "4.0 2\n"),
            (
                "high",
                "import python.math\nprintln(math.floor(2.5))\n",
                "2\n",
            ),
        ],
    );
}

#[test]
fn threads_can_use_python() {
    let text = "import python.math

fn work(n):
    total = 0
    for i in range(50):
        found: int = math.floor(n + 0.5)
        total += found
    return total

tasks = [async work(n) for n in range(4)]
println([await task for task in tasks])
";
    assert_eq!(high("python_threads", text), "[0, 50, 100, 150]\n");
}

#[test]
fn what_python_cannot_do_is_an_error() {
    let check = |test: &str, text: &str| {
        let text = format!("levelDefine: high\n{text}");
        errors_with_files(test, &[("t.imud", &text)], "t.imud")
    };
    let errors = check(
        "python_wrong",
        "import python.math
struct Point:
    x: int
fn f(): pass
math.sqrt(Point(x: 1))
p: Point = math.pi
all: list[any] = math.pi
math.sqrt(x: 1, 2)
",
    );
    for expected in [
        "Python cannot take a value of type `Point`",
        "a value of Python cannot become `Point`",
        "a value of Python cannot become `list[any]`",
        "a value without a name cannot follow one with a name",
    ] {
        assert!(errors.contains(expected), "{expected}: {errors}");
    }
    let errors = check("python_alone", "import python\nprintln(1)\n");
    assert!(
        errors.contains("needs the name of a module of Python"),
        "{errors}"
    );
    let errors = check(
        "python_twice",
        "import python.math\nimport std.math\nprintln(1)\n",
    );
    assert!(errors.contains("already"), "{errors}");
    let errors = check(
        "python_twice_too",
        "import std.math\nimport python.math\nprintln(1)\n",
    );
    assert!(errors.contains("already"), "{errors}");
    // A folder of the project comes first.
    let out = with_files(
        "python_folder",
        &[
            (
                "t.imud",
                "levelDefine: high\nimport python.math\nprintln(math.own())\n",
            ),
            (
                "python/math.imud",
                "levelDefine: high\npublic fn own(): return 5\n",
            ),
        ],
        &["run", "t.imud"],
    );
    assert_eq!(stdout(&out), "5\n", "{}", stderr(&out));
}

#[test]
fn a_program_without_a_system_has_no_python() {
    let text = "levelDefine: low\nimport python.math\n\
                public extern \"C\" fn start() { try { math.floor(2.5); } catch error { } }\n";
    let args = ["check", "t.imud", "--target", "x86_64-none"];
    let out = with_files("python_bare", &[("t.imud", text)], &args);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
}

#[test]
fn names_after_a_dot_can_be_reserved_words() {
    let text = "import python.re\n\nprintln(re.match(\"a\", \"abc\").end())\n";
    assert_eq!(high("python_reserved", text), "1\n");
    let text = format!("levelDefine: high\n{text}");
    let out = with_files("python_format", &[("t.imud", &text)], &["fmt", "t.imud"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let written = fs::read_to_string(workdir_of("python_format").join("t.imud")).unwrap();
    assert_eq!(written, text);
}

#[test]
fn a_file_of_python_beside_the_program_is_a_module() {
    let text =
        "levelDefine: high\nimport python.prices\nprintln(prices.total([1.5, 2.5], tax: 2))\n";
    let python = "def total(prices, tax):\n    return sum(prices) * tax\n";
    let files = [("t.imud", text), ("prices.py", python)];
    let out = with_files("python_file", &files, &["run", "t.imud"]);
    assert_eq!(stdout(&out), "8.0\n", "{}", stderr(&out));
}
