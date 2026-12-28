//! Functions without a name, and sorting by what one gives.

use super::*;

fn prints(test: &str, text: &str, wanted: &str) {
    assert_eq!(
        output_without_leaks(test, &at_level(text)),
        wanted,
        "{text}"
    );
}

/// High, if the text does not say another.
fn at_level(text: &str) -> String {
    if text.starts_with("levelDefine") {
        text.to_string()
    } else {
        format!("levelDefine: high\n{text}")
    }
}

fn check_fails(test: &str, text: &str, message: &str) {
    let errors = errors_with_files(test, &[("main.imud", &at_level(text))], "main.imud");
    assert!(errors.contains(message), "{errors}");
}

const PEOPLE: &str = "struct Person:\n    name: string\n    age: int\n\npeople = [Person(name: \"Ana\", age: 30), Person(name: \"Bia\", age: 25), Person(name: \"Caio\", age: 30)]\n";

#[test]
fn lists_are_sorted_by_what_a_function_gives() {
    let show = "for p in people:\n    println(p.name)\n";
    prints(
        "closures_1",
        &format!("{PEOPLE}people.sort(by: fn(p): p.age)\n{show}"),
        "Bia\nAna\nCaio\n",
    );
    // Those that are alike stay in their order.
    prints(
        "closures_2",
        &format!("{PEOPLE}people.sort(by: fn(p): -p.age)\n{show}"),
        "Ana\nCaio\nBia\n",
    );
}

#[test]
fn a_function_with_a_name_is_a_value_too() {
    prints(
        "closures_3",
        &format!(
            "fn age_of(p: Person) -> int:\n    return p.age\n\n{PEOPLE}people.sort(by: age_of)\nprintln(people[0].name)\n"
        ),
        "Bia\n",
    );
}

#[test]
fn a_function_without_a_name_can_change_an_object() {
    let person = "class Person:\n    name: string = \"\"\n    age: int = 1\n\nfn use(f: fn(string)): f(\"Ana\")\n\np = Person()\n";
    prints(
        "closures_assign",
        &format!(
            "{person}use(fn(x): p.name = x)\nuse(fn(x): p.age += len(x))\nolder = fn(): p.age *= 2\nolder()\nprintln(p.name, p.age)\n"
        ),
        "Ana 8\n",
    );
    // Its own copy of a variable is not the variable.
    check_fails(
        "closures_assign_copy",
        "count = 0\nadd = fn(): count += 1\nadd()\n",
        "count",
    );
}

#[test]
fn functions_keep_a_copy_of_the_variables_they_use() {
    prints(
        "closures_4",
        "fn apply(f: fn int(int), x: int) -> int:\n    return f(x)\n\nstep = 10\nadd = fn(x: int): x + step\nstep = 99\nprintln(apply(add, 1))\nprintln(add(2))\n",
        "11\n12\n",
    );
}

#[test]
fn functions_without_a_name_have_a_block_at_the_other_levels() {
    prints(
        "closures_5",
        "levelDefine: medium\nimport std.string\n\nfn main() {\n    let words = [\"ccc\", \"a\", \"bb\"]\n    var sorted = words\n    sorted.sort(by: fn(word) { return len(word) })\n    for word in sorted { println(word) }\n}\n",
        "a\nbb\nccc\n",
    );
}

#[test]
fn wrong_functions_without_a_name_are_errors() {
    check_fails(
        "closures_6",
        "f = fn(x): x + 1\n",
        "nothing tells the type of `x`",
    );
    check_fails(
        "closures_7",
        &format!("{PEOPLE}people.sort(by: fn(p): p)\n"),
        "cannot sort by values of type `Person`",
    );
    check_fails(
        "closures_8",
        &format!("{PEOPLE}people.sort(by: fn(a, b): a.age)\n"),
        "expected a function with 1 parameter, found one with 2",
    );
}

#[test]
fn objects_can_keep_what_to_do() {
    prints(
        "closures_button",
        r#"class Button:
    label: string
    action: fn()
    fn click(self):
        self.action()

class Counter:
    total: int = 0
    fn add(self, n):
        self.total += n
    fn button(self):
        return Button(label: "more", action: fn(): self.add(2))

c = Counter()
b = c.button()
b.click()
b.click()
b.action()
println(c.total)
hello = Button(label: "hi", action: fn(): println("hello"))
hello.click()
"#,
        "6\nhello\n",
    );
    prints(
        "closures_cycle",
        r#"class Node:
    name: string
    act: fn()

n = Node(name: "x", act: fn(): println("none"))
n.act = fn(): println("I am {n.name}")
n.act()
"#,
        "I am x\n",
    );
}

#[test]
fn the_other_values_of_a_call_tell_the_types_of_a_function() {
    prints(
        "closures_generic",
        r#"fn map[T, R](items: list[T], f: fn R(T)) -> list[R]:
    result: list[R] = []
    for item in items:
        result.append(f(item))
    return result

fn keep(items, wanted):
    return [x for x in items if wanted(x)]

fn double(x):
    return x * 2

println(map([1, 2, 3], fn(x): "n{x}"))
println(map(["a", "bb"], fn(x): len(x)))
println(map([1, 2], double))
println(keep([1, 2, 3, 4], fn(x: int): x % 2 == 0))
"#,
        "[\"n1\", \"n2\", \"n3\"]\n[1, 2]\n[2, 4]\n[2, 4]\n",
    );
}

#[test]
fn functions_can_make_and_hold_others() {
    prints(
        "closures_nested",
        r#"fn adder(n: int):
    return fn(x: int): x + n

fn both(n: int):
    return fn(a: int): adder(a + n)

add = adder(5)
println(add(1))
f = both(10)
g = f(1)
println(g(100))
ops = {"up": fn(s: string): s.upper(), "low": fn(s: string): s.lower()}
up = ops["up"]
println(up("Hey"))
fs = [fn(x: int): x + 1, fn(x: int): x * 10]
for h in fs:
    println(h(5))
println(sorted(["bb", "a", "ccc"], by: fn(s): -len(s)))
"#,
        "6\n111\nHEY\n6\n50\n[\"ccc\", \"bb\", \"a\"]\n",
    );
}

#[test]
fn the_place_of_a_sorted_list_is_found_once() {
    prints(
        "closures_once",
        r#"fn row():
    println("row")
    return 0

grid = [[3, 1, 2]]
grid[row()].sort(by: fn(x): x)
println(grid)
m = {"a": [2, 1]}
m["a"].sort(by: fn(x): x)
println(m)
"#,
        "row\n[[1, 2, 3]]\n{\"a\": [1, 2]}\n",
    );
}

#[test]
fn errors_leave_functions_without_a_name() {
    prints(
        "closures_fails",
        r#"fn check(x):
    if x == 2:
        raise "two is bad"
    return x

items = [3, 2, 1]
try:
    items.sort(by: fn(x): check(x))
except error:
    println("error:", error)
println(items)
"#,
        "error: two is bad\n[3, 2, 1]\n",
    );
    prints(
        "closures_hard",
        r#"class Person:
    private _age: int
    fn init(self, age):
        self._age = age
    fn sorter(self):
        return fn(x: int): x * self._age

fn careful(x):
    if x == 0:
        raise "zero"
    return x

total = 0
fn bump():
    global total
    total += 1

fn each(items, f):
    for item in items:
        f(item)

p = Person(3)
s = p.sorter()
println(s(4))
each([1, 2], fn(x: int): println(x))
again = fn(): bump()
again()
again()
println(total)
fn fact(n: int) -> int:
    f = fn(m: int): 1 if m <= 1 else m * fact(m - 1)
    return f(n)
println(fact(5))
words = {"b": 2, "a": 1}
pairs = [("x", 2), ("y", 1)]
pairs.sort(by: fn(p): p[1])
println(pairs)
"#,
        "12\n1\n2\n2\n120\n[(\"y\", 1), (\"x\", 2)]\n",
    );
    check_fails(
        "closures_unhandled",
        r#"levelDefine: medium
import std.string
fn int twice(f: fn int(int)) { return f(f(1)) }
fn int risky(x: int) throws { if x > 1 { throw "big" }; return x + 1 }
fn main() { println(twice(fn(x) { return risky(x) })) }
"#,
        "a function given here can fail, but nothing handles its error",
    );
}

#[test]
fn threads_can_call_functions_without_a_name() {
    prints(
        "closures_threads",
        r#"fn work(f: fn int(int), n: int) -> int:
    return f(n)

k = 7
t = async work(fn(x: int): x * k, 6)
println(await t)
"#,
        "42\n",
    );
}

#[test]
fn low_level_files_still_have_pointers_to_functions() {
    prints(
        "closures_low",
        r#"levelDefine: low
import std.string

extern "C" fn i32 plus(x: i32) { return x + 1 }
fn i32 twice(f: fn i32(i32), x: i32) { unsafe { return f(f(x)) } }
fn main() {
    var w: list[string] = ["ccc", "a"]
    w.sort(by: fn(s) { return len(s) })
    println(w[0])
    println(twice(&plus, 1))
}
"#,
        "a\n3\n",
    );
}

#[test]
fn copies_cannot_change() {
    check_fails(
        "closures_copies",
        "levelDefine: medium\nfn main() {\n    var total = 0\n    let add = fn(i: int) { total += i }\n    add(1)\n}\n",
        "`total` is a copy in this function, so it cannot change",
    );
    check_fails(
        "closures_text",
        "f = fn(x: int): x\nprintln(f)\n",
        "cannot print a value of type `fn int(int)`",
    );
    check_fails(
        "closures_key",
        "xs = [1]\nxs.sort(key: fn(x): x)\n",
        "`sort` only takes `by`",
    );
}

#[test]
fn functions_go_through_generic_classes_and_recursion() {
    prints(
        "closures_edges",
        r#"class Box[T]:
    value: T
    fn with(self, f: fn T(T)):
        return Box(value: f(self.value))

println(Box(value: 2).with(fn(x): x + 1).value)
println(Box(value: "a").with(fn(x): x + "b").value)
println([f(2) for f in [fn(x: int): x * i for i in range(1, 4)]])

fn deeper(n: int, f: fn int(int)) -> int:
    if n == 0: return f(0)
    return deeper(n - 1, fn(x): f(x) + 1)

println(deeper(5, fn(x): x))
"#,
        "3\nab\n[2, 4, 6]\n5\n",
    );
}

#[test]
fn a_function_alone_is_a_forgotten_call() {
    check_fails(
        "closures_forgotten",
        "fn save():\n    println(1)\nsave\n",
        "function `save` must be called",
    );
}

#[test]
fn append_can_be_all_that_a_function_without_a_name_does() {
    let text = "levelDefine: high

class Bag:
    things: list[string] = []
    fn append(self, x: string):
        self.things.append(\"own {x}\")
        return len(self.things)

class App:
    names: list[string] = []
    bag: Bag
    fn init(self): self.bag = Bag()
    fn calls(self) -> list[fn(string)]:
        return [fn(x): self.names.append(x), fn(x): self.names.append(x + \"!\")]
    fn count(self): return fn(x: string): self.bag.append(x)

app = App()
for call in app.calls(): call(\"Ana\")
app.bag.append(\"first\")
count = app.count()
println(app.names, count(\"a\"), app.bag.things)
";
    let out = with_files("closure_append", &[("t.imud", text)], &["run", "t.imud"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(
        stdout(&out),
        "[\"Ana\", \"Ana!\"] 2 [\"own first\", \"own a\"]\n"
    );
}
