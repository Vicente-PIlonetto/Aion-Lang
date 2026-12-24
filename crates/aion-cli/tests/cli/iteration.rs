//! `for` over objects, and types given to methods.

use super::*;

const COUNTDOWN: &str = "levelDefine: medium
import std.string

public class Countdown {
    left: int
    public fn init(self, left: int) { self.left = left + 1 }
    public fn bool next(self) { self.left -= 1; return self.left > 0 }
    public fn int item(self) { return self.left }
    fn drop(self) { println(\"done at {self.left}\") }
}

public class Failing {
    public round: int = 0
    public fn bool next(self) throws {
        self.round += 1
        if self.round == 3 { throw \"the third is broken\" }
        return true
    }
    public fn string item(self) { return \"round {self.round}\" }
}
";

#[test]
fn for_goes_through_objects_that_give_one_value_at_a_time() {
    let high = "levelDefine: high
import count
for n in count.Countdown(3): println(n)
for n in count.Countdown(9):
    if n == 8: continue
    if n == 6: break
    for m in count.Countdown(1): println(n, m)
println(\"after\")
println([n * n for n in count.Countdown(3) if n != 2])
try:
    for text in count.Failing(): println(text)
except error:
    println(error)
fn first():
    for n in count.Countdown(5): return n
    return 0
println(first())
kept = count.Countdown(2)
for n in kept: println(n)
println(kept.next())
";
    let out = with_files(
        "for_objects",
        &[("main.aion", high), ("count.aion", COUNTDOWN)],
        &["run", "main.aion"],
    );
    assert_eq!(stderr(&out), "");
    assert_eq!(
        stdout(&out),
        "3\n2\n1\ndone at 0\n9 1\ndone at 0\n7 1\ndone at 0\ndone at 6\nafter\ndone at 0\n[9, 1]\n\
         round 1\nround 2\nthe third is broken\ndone at 5\n5\n2\n1\nfalse\ndone at -1\n"
    );
    let low = "levelDefine: low
import count
fn main() {
    var total: i64 = 0;
    for n in count.Countdown(4) { total += n; }
    println(total);
}
";
    let out = with_files(
        "for_objects_low",
        &[("main.aion", low), ("count.aion", COUNTDOWN)],
        &["run", "main.aion"],
    );
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "done at 0\n10\n");
}

#[test]
fn for_tells_what_an_object_lacks() {
    for (members, message) in [
        ("    x: int = 1\n", "cannot go through `C`"),
        (
            "    fn next(self) -> bool: return false\n",
            "cannot go through `C`",
        ),
        (
            "    fn next(self) -> int: return 1\n    fn item(self) -> int: return 1\n",
            "`next` of `C` has to give a `bool`",
        ),
        (
            "    fn next(self) -> bool: return false\n    fn item(self): pass\n",
            "`item` of `C` gives no value",
        ),
        (
            "    fn next(self, x: int) -> bool: return false\n    fn item(self) -> int: return 1\n",
            "`next` takes 1 argument, but 0 were given",
        ),
    ] {
        let text = format!("levelDefine: high\nclass C:\n{members}for x in C(): println(x)\n");
        let out = with_files("for_lacks", &[("t.aion", &text)], &["check", "t.aion"]);
        assert!(stderr(&out).contains(message), "{text}\n{}", stderr(&out));
    }
}

#[test]
fn methods_take_types() {
    let library = "levelDefine: medium
public class Store {
    text: string
    public fn T read[T](self, name: string) { return build[T](Reader(text: \"{self.text}/{name}\")) }
    public fn string plain(self) { return self.text }
}
public class Box[A] {
    public value: A
    public fn (A, B) with[B](self, other: B) { return (self.value, other) }
}
struct Reader {
    text: string
    fn string string(self, name: string) { return \"{self.text}/{name}\" }
}
public fn Store store(text: string) { return Store(text: text) }
"
    .replace("levelDefine: medium\n", "levelDefine: medium\nimport std.string\n");
    let high = "levelDefine: high
import store
struct User:
    name: string
struct Holder:
    inner: store.Store
s = store.store(\"a\")
println(s.read[User](\"b\"))
println(store.store(\"c\").read[User](\"d\").name)
println(Holder(inner: s).inner.read[User](\"e\"))
h = Holder(inner: s)
println(h.inner.read[User](name: \"f\"))
box = store.Box[int](value: 4)
println(box.with(1.5), box.with[string](\"x\"))
fn inside(): return s.read[User](\"g\")
println(inside())
";
    let out = with_files(
        "method_types",
        &[("main.aion", high), ("store.aion", &library)],
        &["run", "main.aion"],
    );
    assert_eq!(stderr(&out), "");
    assert_eq!(
        stdout(&out),
        "User(name: \"a/b/name\")\nc/d/name\nUser(name: \"a/e/name\")\nUser(name: \"a/f/name\")\n\
         (4, 1.5) (4, \"x\")\nUser(name: \"a/g/name\")\n"
    );
    let low = "levelDefine: low
import store
import std.string
struct User { name: string }
fn main() {
    let s: store.Store = store.store(\"a\");
    println(s.read::<User>(\"b\"));
    println(store.store(\"c\").read::<User>(\"d\").name);
}
";
    let out = with_files(
        "method_types_low",
        &[("main.aion", low), ("store.aion", &library)],
        &["run", "main.aion"],
    );
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "User(name: \"a/b/name\")\nc/d/name\n");
    for (line, message) in [
        ("s.plain[int]()", "`plain` does not take a type"),
        (
            "s.read[int, int](\"x\")",
            "`read` takes 1 type, but 2 were given",
        ),
        ("s.missing[int]()", "`store.Store` has no `missing`"),
        ("s.read(\"x\")", "nothing tells the type `T` of `read`"),
        ("[1].append[int](2)", "`append` does not take a type"),
    ] {
        let text = format!("levelDefine: high\nimport store\ns = store.store(\"a\")\n{line}\n");
        let out = with_files(
            "method_types_wrong",
            &[("main.aion", &text), ("store.aion", &library)],
            &["check", "main.aion"],
        );
        assert!(stderr(&out).contains(message), "{line}\n{}", stderr(&out));
    }
}

#[test]
fn parameters_can_have_an_empty_list_as_default() {
    let text = "levelDefine: medium
import std.string
fn int count(name: string, values: list[any] = [], more: map[string, int] = {}, few: list[int] = [1, 2]) {
    return len(values) + len(more) * 10 + len(few) * 100
}
fn main() {
    println(count(\"a\"))
    println(count(\"a\", [1, \"b\", 2.5]))
    println(count(\"a\", few: []))
}
";
    let out = with_files("list_defaults", &[("t.aion", text)], &["run", "t.aion"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "200\n203\n0\n");
}

#[test]
fn a_list_made_with_for_can_have_several_lines() {
    let text = r#"levelDefine: high
numbers = [1, 2, 3, 4]
squares = [
    n * n
    for n in numbers
    if n % 2 == 0
]
println(squares)
size = (
    "many"
    if len(numbers) > 3
    else "few"
)
println(size)
"#;
    let out = with_files("lines_of_a_list", &[("t.aion", text)], &["run", "t.aion"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "[4, 16]\nmany\n");
}
