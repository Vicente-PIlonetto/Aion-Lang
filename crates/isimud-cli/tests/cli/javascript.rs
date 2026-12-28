//! `import javascript.name`. The tests use only modules that come with Node, and files of their
//! own.

use super::library::assert_levels;
use super::*;

fn run_files(test: &str, text: &str, others: &[(&str, &str)]) -> Output {
    let text = format!("levelDefine: high\n{text}");
    let mut files = vec![("t.imud", text.as_str())];
    files.extend(others);
    with_files(test, &files, &["run", "t.imud"])
}

/// What a high-level program writes.
fn high_with(test: &str, text: &str, others: &[(&str, &str)]) -> String {
    let out = run_files(test, text, others);
    assert_eq!(stderr(&out), "");
    assert_eq!(out.status.code(), Some(0));
    stdout(&out).replace("\r\n", "\n")
}

fn high(test: &str, text: &str) -> String {
    high_with(test, text, &[])
}

#[test]
fn modules_of_javascript_are_imported() {
    let text = "import javascript.path
import javascript.fs.promises
import javascript.util as tools
import javascript.url.{URL}
import javascript.Math
import javascript.JSON

println(Math.sqrt(16), Math.PI > 3)
println(path.basename('a/b.txt'))
println(tools.format('%s-%d', 'a', 5))
println(URL('https://isimud.dev/docs?x=1').searchParams.get('x'))
println(JSON.stringify({'b': [1, 'two', null, 2.5], 'a': (true, 'x')}))
println(promises.readFile != null)
";
    assert_eq!(
        high("javascript_import", text),
        "4 true\nb.txt\na-5\n1\n{\"b\":[1,\"two\",null,2.5],\"a\":[true,\"x\"]}\ntrue\n"
    );
}

#[test]
fn values_of_javascript_work_like_others() {
    let text = "import javascript.JSON
import javascript.Map

data = JSON.parse('\\{\"name\": \"Ana\", \"ages\": [3, 1, 10, 2]}')
ages = data['ages']
println(len(ages), sum(ages), max(ages), sorted(ages), ages[0:2], ages[::-1], ages[-1])
for age in ages:
    if age == 1: continue
    if age == 10: break
    println('age {age}')
for key in data: println(key)
for key, value in data.items(): println(key, value)
for i, age in enumerate(ages): println(i, age)
for a, b in zip(ages, ['x', 'y']): println(a, b)
println([age * 2 for age in ages if age > 1])
println(1 in ages, 9 in ages, 9 not in ages, 'name' in data, 0 < ages[0] < 4)
first, second, third, fourth = ages
println(first + second * fourth, -first, first // 2, 7 % first, 2 ** first, first / 2)
if ages and not data.none: println('yes')
println(data.none == null, data != null, data.name == 'Ana')
counter = Map()
counter['l'] = 1
counter['l'] += 5
println(counter['l'], len(counter), 'l' in counter)
data.place = {'inner': {'y': 2}}
data.place.inner.y *= 4
data.list = [1, 2]
data.list.push(3)
data.list[0] = 'a'
data.list[-1] = 'z'
println(data.list, data.place.inner.y, data.name.toUpperCase())
println(data)
println(round(ages[0] / 2))
";
    let expected = "4 16 10 [ 1, 2, 3, 10 ] [ 3, 1 ] [ 2, 10, 1, 3 ] 2
age 3
name
ages
name Ana
ages [ 3, 1, 10, 2 ]
0 3
1 1
2 10
3 2
3 x
1 y
[6, 20, 4]
true false true true true
5 -3 1 1 8 1.5
yes
true true true
6 1 true
[ 'a', 2, 'z' ] 8 ANA
{
  name: 'Ana',
  ages: [ 3, 1, 10, 2 ],
  place: { inner: { y: 8 } },
  list: [ 'a', 2, 'z' ]
}
2
";
    assert_eq!(high("javascript_values", text), expected);
    assert_eq!(
        output_without_leaks("javascript_leaks", &format!("levelDefine: high\n{text}")),
        expected
    );
}

#[test]
fn values_of_javascript_become_values_of_isimud() {
    let text = "import std.javascript
import std.javascript.{evaluate}

whole: int = evaluate('2 ** 40')
wide: int = evaluate('2n ** 62n')
small: u8 = evaluate('255')
real: float = evaluate('3')
yes: bool = evaluate('1 < 2')
text: string = evaluate('\"olá\".repeat(30000)')
names: list[string] = evaluate('new Set([\"a\", \"b\"])')
numbers: list[float] = evaluate('[1, 2.5]')
bytes: list[u8] = evaluate('new Uint8Array([97, 98])')
nested: list[list[int]] = evaluate('[[1], [], [2, -3]]')
ages: map[string, int] = evaluate('\\{\"ana\": 30, \"bia\": 25}')
keyed: map[int, string] = evaluate('new Map([[1, \"x\"]])')
pair: (int, string) = evaluate('[7, \"x\"]')
kept: list[javascript.Object] = evaluate('[1, undefined]')
println(whole, wide, small, real, yes, len(text), names, numbers, bytes)
println(nested, ages, keyed, pair, kept)
println(int(evaluate('\"12\"')) + int(evaluate('2.9')), float(evaluate('\"1.5\"')), str(evaluate('null')), bool(evaluate('[]')))
for code in ['300', '-1', '\"x\"', 'null', 'true', '1.5', 'undefined', 'Promise.resolve(1)']:
    try:
        small = evaluate(code)
    except error: println(error)
try:
    println(int(evaluate('\"x\"')))
except error: println(error)
try:
    names = evaluate('[1]')
except error: println(error)
try:
    names = evaluate('\"ab\"')
except error: println(error)
try:
    ages = evaluate('[1]')
except error: println(error)
try:
    pair = evaluate('[1, \"a\", 2]')
except error: println(error)
";
    let expected =
        "1099511627776 4611686018427387904 255 3.0 true 90000 [\"a\", \"b\"] [1.0, 2.5] [97, 98]
[[1], [], [2, -3]] {\"ana\": 30, \"bia\": 25} {1: \"x\"} (7, \"x\") [1, undefined]
14 1.5 null true
RangeError: 300 does not fit in u8
RangeError: -1 does not fit in u8
TypeError: expected a whole number, found string
TypeError: expected a whole number, found null
TypeError: expected a whole number, found boolean
TypeError: expected a whole number, found 1.5
TypeError: expected a whole number, found undefined
TypeError: expected a whole number, found Promise; `await` gives its result
TypeError: 'x' is not a number
TypeError: expected a text, found number
TypeError: expected a list, found string
TypeError: expected an object, found Array
RangeError: expected 2 values, found 3
";
    assert_eq!(high("javascript_types", text), expected);
    assert_eq!(
        output_without_leaks(
            "javascript_types_leaks",
            &format!("levelDefine: high\n{text}")
        ),
        expected
    );
}

#[test]
fn values_of_isimud_go_to_javascript() {
    let text = "import javascript.util.{inspect}

big: u64 = 18446744073709551615
wide: i128 = -170141183460469231731687303715884105728
small: list[u8] = [1, 2]
shorts: list[i16] = [-1, 2]
singles: list[f32] = [0.5]
longs = [-5, 9007199254740993]
flags = [true, false]
words = {'a': [1.5], 'b': []}
none: list[int] = []
ages = {1: 'x'}
some: any = 'any'
println(inspect(big), inspect(wide), inspect(small), inspect(shorts), inspect(singles), inspect(longs))
println(inspect(flags), inspect(words), inspect(none), inspect(ages), inspect(-7), inspect({'__proto__': 1}))
println(inspect(some), inspect(('a', 1)), inspect([(1, 'x')]), inspect('a\\0é'), inspect(['a', null]))
println(inspect({1: 'a', 'b': 2}), inspect([[1, 2], [3]]))
println(inspect([1, [2, [3]]], depth: 0, compact: true))
";
    let expected = "18446744073709551615n -170141183460469231731687303715884105728n [ 1, 2 ] [ -1, 2 ] [ 0.5 ] [ -5, 9007199254740993n ]
[ true, false ] { a: [ 1.5 ], b: [] } [] Map(1) { 1 => 'x' } -7 { ['__proto__']: 1 }
'any' [ 'a', 1 ] [ [ 1, 'x' ] ] 'a\\x00é' [ 'a', null ]
Map(2) { 1 => 'a', 'b' => 2 } [ [ 1, 2 ], [ 3 ] ]
[ 1, [Array] ]
";
    assert_eq!(high("javascript_given", text), expected);
    assert_eq!(
        output_without_leaks(
            "javascript_given_leaks",
            &format!("levelDefine: high\n{text}")
        ),
        expected
    );
}

#[test]
fn promises_are_waited_for() {
    let text = "import javascript.fs.promises
import javascript.timers.promises as timers
import javascript.jobs

text: string = await promises.readFile('data.txt', 'utf8')
println(text)
println(await timers.setTimeout(5, 'later'), await jobs.plain())
first = jobs.failing()
println(await timers.setTimeout(20, 'still here'))
try: await first
except error: println(error)
";
    let jobs = "exports.plain = () => 7;
exports.failing = async () => { throw new RangeError('too far', { cause: new Error('why') }); };
";
    assert_eq!(
        high_with(
            "javascript_await",
            text,
            &[("data.txt", "written"), ("jobs.js", jobs)]
        ),
        "written\nlater 7\nstill here\nRangeError: too far: why\n"
    );
    let text = "levelDefine: medium
import javascript.jobs
fn main() { println(await jobs.plain()) }
";
    let errors = errors_with_files("javascript_await_error", &[("t.imud", text)], "t.imud");
    let expected = "JavaScript can fail here, but nothing handles its error";
    assert_eq!(errors.matches(expected).count(), 1, "{errors}");
    assert!(!errors.contains("`give`"), "{errors}");
}

#[test]
fn classes_of_javascript_are_called_without_new() {
    let text = "import javascript.shop
import javascript.shop.{Item, old}
import javascript.Date
import javascript.String
import javascript.events.{EventEmitter}

item = Item('pen', price: 2, tax: 0.5)
println(item.total(), item)
println(Date(0).toISOString(), String(5) + 'x')
println(EventEmitter().listenerCount('x'), old('a').name, shop('b'), shop.twice(4))
";
    let shop = "class Item {
  constructor(name, options) { this.name = name; Object.assign(this, options); }
  total() { return this.price * (1 + this.tax); }
  toString() { return `<${this.name}>`; }
}
function old(name) { if (!new.target) throw new Error('needs new'); this.name = name; }
old.prototype.hello = function () {};
module.exports = (name) => `shop of ${name}`;
Object.assign(module.exports, { Item, old, twice(x) { return x * 2; } });
";
    assert_eq!(
        high_with("javascript_classes", text, &[("shop.js", shop)]),
        "3 <pen>\n1970-01-01T00:00:00.000Z 5x\n0 a shop of b 8\n"
    );
}

#[test]
fn files_of_typescript_are_modules() {
    let text = "import javascript.lib.prices
import javascript.lib.prices.{Shop}

println(prices.total([{'value': 1.5}, {'value': 2.5}], 2))
println(Shop('Ana').hello(), prices('Bia').hello())
";
    let prices = "type Price = { value: number };
export function total(prices: Price[], tax: number): number {
  return prices.reduce((sum, price) => sum + price.value, 0) * tax;
}
export class Shop {
  private name: string;
  constructor(name: string) { this.name = name; }
  hello(): string { return `hello from ${this.name}`; }
}
export default Shop;
";
    let files = [("lib/prices.ts", prices)];
    let out = run_files("javascript_typescript", text, &files);
    if stderr(&out).contains("needs Node 22.18 or newer") {
        // The Node of this computer is older, and the error says so. CI has to run the rest.
        assert!(std::env::var_os("CI").is_none(), "{}", stderr(&out));
        return;
    }
    assert_eq!(
        stdout(&out),
        "8\nhello from Ana hello from Bia\n",
        "{}",
        stderr(&out)
    );
}

#[test]
fn packages_of_javascript_are_found() {
    let text = "import javascript.left_pad
import javascript.only_modules
import javascript.only_modules.extra

println(left_pad('a', 3), only_modules.name, only_modules.other, extra.deep)
";
    let files = [
        (
            "node_modules/left-pad/package.json",
            "{\"name\": \"left-pad\", \"main\": \"lib.js\"}",
        ),
        (
            "node_modules/left-pad/lib.js",
            "module.exports = (text, size) => text.padStart(size, '.');\n",
        ),
        (
            "node_modules/only_modules/package.json",
            "{\"name\": \"only_modules\", \"type\": \"module\", \
             \"exports\": {\".\": {\"import\": \"./a.js\"}, \"./extra\": \"./b.js\"}}",
        ),
        (
            "node_modules/only_modules/a.js",
            "export const name = 'own';\nexport default { other: 'from default' };\n",
        ),
        (
            "node_modules/only_modules/b.js",
            "export const deep = true;\n",
        ),
    ];
    assert_eq!(
        high_with("javascript_packages", text, &files),
        "..a own from default true\n"
    );
}

#[test]
fn errors_of_javascript_are_errors() {
    let text = "import javascript.JSON
import javascript.no_such_module
import javascript.fs
import javascript.fs.{nothing_there}
import std.javascript
import std.string

fn failing(f):
    try: f()
    except error: println(error)

failing(fn(): JSON.parse('x'))
failing(fn(): no_such_module.f())
failing(fn(): fs.no_such_name())
failing(fn(): nothing_there())
failing(fn(): fs.nothing.more)
failing(fn(): javascript.run('throw new KeyError'))
failing(fn(): javascript.run('throw 5'))
println(string.contains(str(javascript.traceback()), '5'))
javascript.run('const f = (x) => x + 1')
println(javascript.evaluate('f(1)'), javascript.evaluate('\\{a: 1}').a)
println(javascript.load('node:path').join('a', 'b') != '', javascript.version() != '')
JSON.parse('x')
";
    let out = run_files("javascript_errors", text, &[]);
    let lines = stdout(&out);
    let lines: Vec<_> = lines.lines().collect();
    assert!(lines[0].starts_with("SyntaxError: "), "{lines:?}");
    assert_eq!(
        lines[1],
        "Error: no module 'no_such_module' was found; `isimud add` or `npm install` adds packages"
    );
    assert_eq!(lines[2], "TypeError: no_such_name is not a function");
    assert_eq!(
        lines[3],
        "SyntaxError: the module 'fs' has nothing with the name 'nothing_there'"
    );
    assert!(lines[4].starts_with("TypeError: "), "{lines:?}");
    assert_eq!(
        &lines[5..],
        [
            "ReferenceError: KeyError is not defined",
            "Error: 5",
            "true",
            "2 1",
            "true true"
        ]
    );
    assert_eq!(out.status.code(), Some(101));
    assert!(stderr(&out).contains("SyntaxError: "), "{}", stderr(&out));
}

#[test]
fn javascript_can_be_missing_or_end() {
    let dir = workdir("javascript_missing");
    let text = "levelDefine: high
import javascript.process
try: println(process.pid > 0)
except error: println(error)
try: process.exit(3)
except error: println(error)
try: println(process.pid)
except error: println(error)
";
    fs::write(dir.join("t.imud"), text).unwrap();
    let run = |node: Option<&str>| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_isimud"));
        command.current_dir(&dir).args(["run", "t.imud"]);
        if let Some(node) = node {
            command.env("ISIMUD_NODE", node);
        }
        stdout(&command.output().unwrap()).replace("\r\n", "\n")
    };
    assert_eq!(
        run(None),
        "true\nJavaScript ended before it answered\nJavaScript has ended, so its values are gone\n"
    );
    let wrong = "the program in `ISIMUD_NODE` does not work as Node 20 or newer\n";
    assert_eq!(run(Some("no-such-node")), wrong.repeat(3));
    // One that is something else.
    assert_eq!(run(Some(env!("CARGO_BIN_EXE_isimud"))), wrong.repeat(3));
}

#[test]
fn javascript_and_the_program_share_the_screen_in_order() {
    let text = "import javascript.console
import javascript.process
import std.javascript

println('one')
console.log('two')
print('three ')
process.stdout.write('four\\n')
println('five')
javascript.run('setTimeout(() => console.log(\"after\"), 1)')
long = 'x' * 300000
console.log(long)
println('six')
";
    let expected = format!(
        "one\ntwo\nthree four\nfive\n{}\nsix\nafter\n",
        "x".repeat(300_000)
    );
    assert!(high("javascript_screen", text) == expected);
}

#[test]
fn javascript_works_at_each_level() {
    let medium = "import javascript.Math
import javascript.Map
import javascript.JSON
fn main() throws {
    let root = Math.sqrt(16)
    var c = Map()
    c[\"l\"] = 1
    c[\"l\"] += 2
    let list: list[int] = JSON.parse(\"[1, 2]\")
    let (a, b) = JSON.parse(\"[0.5, 2]\")
    let letter: char = JSON.parse(\"\\\"é\\\"\")
    println(\"{letter} {JSON.stringify([letter])}\")
    println(\"{root} {c[\"l\"]} {list} {a} {b}\")
}
";
    let low = "import javascript.Math
import std.javascript
fn main() throws {
    let root: javascript.Object = Math.sqrt(16);
    let real: f64 = root;
    let whole: i64 = Math.floor(2.5) as i64;
    if root > 3 { println(\"{real} {whole}\"); }
}
";
    assert_levels(
        "javascript_levels",
        [
            ("medium", medium, "é [\"é\"]\n4 3 [1, 2] 0.5 2\n"),
            ("low", low, "4.0 2\n"),
            (
                "high",
                "import javascript.Math\nprintln(Math.floor(2.5))\n",
                "2\n",
            ),
        ],
    );
}

#[test]
fn threads_can_use_javascript() {
    let text = "import javascript.Math

fn work(n):
    total = 0
    for i in range(50):
        found: int = Math.floor(n + 0.5)
        total += found
    return total

tasks = [async work(n) for n in range(4)]
println([await task for task in tasks])
";
    assert_eq!(high("javascript_threads", text), "[0, 50, 100, 150]\n");
}

#[test]
fn python_and_javascript_work_in_one_program() {
    let text = "import python.math
import javascript.Math

root: float = math.sqrt(16)
println(root + float(Math.sqrt(9)), math.floor(2.5), Math.floor(3.5))
";
    assert_eq!(high("javascript_python", text), "7.0 2 3\n");
    let text = "levelDefine: high
import python.math
import javascript.Math
Math.floor(math.pi)
";
    let errors = errors_with_files("javascript_python_mixed", &[("t.imud", text)], "t.imud");
    assert!(
        errors.contains("JavaScript cannot take a value of type"),
        "{errors}"
    );
}

#[test]
fn what_javascript_cannot_do_is_an_error() {
    let check = |test: &str, text: &str| {
        let text = format!("levelDefine: high\n{text}");
        errors_with_files(test, &[("t.imud", &text)], "t.imud")
    };
    let errors = check(
        "javascript_wrong",
        "import javascript.Math
struct Point:
    x: int
price: decimal = 1.5
Math.sqrt(Point(x: 1))
Math.sqrt(price)
p: Point = Math.PI
d: decimal = Math.PI
Math.sqrt(x: 1, 2)
",
    );
    for expected in [
        "JavaScript cannot take a value of type `Point`",
        "JavaScript cannot take a value of type `decimal`",
        "a value of JavaScript cannot become `Point`",
        "a value of JavaScript cannot become `decimal`",
        "a value without a name cannot follow one with a name",
    ] {
        assert!(errors.contains(expected), "{expected}: {errors}");
    }
    let errors = check("javascript_alone", "import javascript\nprintln(1)\n");
    assert!(
        errors.contains("needs the name of a module of JavaScript"),
        "{errors}"
    );
    let text = "import javascript.Math\nprice: decimal = 1.5\nsome: any = price\ntry: Math.sqrt(some)\nexcept error: println(error)\n";
    assert_eq!(
        high("javascript_any", text),
        "JavaScript takes numbers, texts, lists, maps and tuples of them, and its own values\n"
    );
}
