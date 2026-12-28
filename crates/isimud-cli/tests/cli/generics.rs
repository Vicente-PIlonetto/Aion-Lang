//! Functions and types that take types.

use super::*;

#[test]
fn structs_enums_and_functions_take_types() {
    let high = "levelDefine: high
struct Box[T]:
    value: T

struct Pair[A, B]:
    left: A
    right: B

enum Maybe[T]:
    Some(value: T)
    None

struct Tree[T]:
    value: T
    children: list[Tree[T]]

fn first[T](items: list[T]) -> Maybe[T]:
    if len(items) == 0: return Maybe.None
    return Maybe.Some(items[0])

fn swap[A, B](pair: Pair[A, B]) -> Pair[B, A]:
    return Pair(left: pair.right, right: pair.left)

fn or_else[T](found: Maybe[T], other: T) -> T:
    match found:
        Some(value): return value
        None: return other

fn total[T](tree: Tree[T]) -> T:
    sum = tree.value
    for child in tree.children: sum += total(child)
    return sum

fn twice(x): return Box(value: [x, x])

fn mix[T](a: T, b): return \"{a}{b}\"

b: Box[int] = Box(value: 5)
println(b)
println(Box(value: 'a').value + Box[string](value: 'b').value)
println(swap(Pair(left: 1, right: 'x')))
println(first([1.5, 2]))
println(first[string]([]))
println(or_else(first(['z']), 'none') + or_else(Maybe.None, 'none'))
println(or_else(Maybe[int].Some(3), 4) + or_else(Maybe[int].None, 4))
tree = Tree(value: 1, children: [Tree(value: 2, children: []), Tree(value: 3, children: [])])
println(total(tree))
nested = Box(value: Box(value: Maybe.Some([1])))
println(nested)
println(nested.value.value == Maybe.Some([1]))
println(twice('q'))
println(mix(1, true) + mix[string]('s', 2))
small: Box[u8] = Box(value: 200)
println(small)
several = {'a': Box(value: 1)}
several['b'] = Box(value: 2)
println(several)
items = [Maybe.Some(1), Maybe.None]
println(items)
x: float = or_else(Maybe.Some(1), 2)
println(x)
println(int(or_else(Maybe.Some(1.9), 2.5)))
index = 0
println(items[index])
";
    assert_eq!(
        output_without_leaks("types_high", high),
        "Box(value: 5)\nab\nPair(left: \"x\", right: 1)\nSome(value: 1.5)\nNone\nznone\n7\n6\n\
         Box(value: Box(value: Some(value: [1])))\ntrue\nBox(value: [\"q\", \"q\"])\n1trues2\n\
         Box(value: 200)\n{\"a\": Box(value: 1), \"b\": Box(value: 2)}\n[Some(value: 1), None]\n\
         1.0\n1\nSome(value: 1)\n"
    );
    let medium = "levelDefine: medium
import std.string
public struct Stack[T] { items: list[T] }
fn Stack[T] push[T](stack: Stack[T], item: T) {
    var items = stack.items
    items.append(item)
    return Stack(items: items)
}
fn largest[T](a: T, b: T) -> T { if a > b { return a }; return b }
fn show[T](x: T) { println(x) }
fn main() {
    var s: Stack[string] = Stack(items: [])
    s = push(push(s, \"a\"), \"b\")
    println(s)
    show(s.items[1])
    show[int](4)
}
"
    .replace(
        "fn largest[T](a: T, b: T) -> T {",
        "fn T largest[T](a: T, b: T) {",
    )
    .replace(
        "show(s.items[1])",
        "show(s.items[1]); println(largest(2, 7)); println(largest(2.5, 1))",
    );
    assert_eq!(
        output_without_leaks("types_medium", &medium),
        "Stack(items: [\"a\", \"b\"])\nb\n7\n2.5\n4\n"
    );
    let low = "levelDefine: low
import std.memory
struct Node[T] { value: T, next: *Node[T] }
fn *Node[T] push[T](next: *Node[T], value: T) {
    unsafe {
        var node: *Node[T] = memory.alloc[Node[T]](1)
        *node = Node(value: value, next: next)
        return node
    }
}
fn T sum[T](first: *Node[T], zero: T) {
    var total: T = zero
    var node: *Node[T] = first
    while node != null {
        unsafe {
            total += node.value
            let next: *Node[T] = node.next
            memory.free(node)
            node = next
        }
    }
    return total
}
fn T last[T](items: []T) { return items[len(items) - 1] }
fn main() {
    println(sum(push(push[f32](null, 1.5), 2), 0))
    println(sum(push(push(null, 7 as u8), 8), 0))
    var numbers: [i64; 3] = [1, 2, 3]
    unsafe { println(last(numbers[..])) }
    println(memory.size_of::<Node[u8]>())
}
";
    assert_eq!(output_without_leaks("types_low", low), "3.5\n15\n3\n16\n");
}

#[test]
fn things_that_take_types_work_across_files() {
    let shapes = "levelDefine: medium
public struct Box[T] { public value: T }
public enum Maybe[T] { Some(value: T), None }
public fn Box[T] wrap[T](value: T) { return Box(value: value) }
struct Hidden { x: int }
public struct Closed[T] { value: T }
public fn Closed[T] close[T](value: T) { return Closed(value: value) }
public fn bool same[T](a: T, b: T) { return a == b }
";
    let main = "levelDefine: high
import shapes
from shapes import Maybe, wrap
a: shapes.Box[int] = shapes.Box(value: 1)
b = shapes.Box[string](value: 'x')
println('{a} {b} {wrap(2.5)}')
c: Maybe[int] = Maybe.None
println('{c} {Maybe[int].Some(1)} {shapes.Maybe[string].None} {shapes.Maybe.Some(true)}')
println(shapes.close('q'))
println(shapes.same('a', 'a'))
";
    let main = main.replace(
        "from shapes import Maybe, wrap",
        "import shapes.{Maybe, wrap}",
    );
    let files = [("shapes.imud", shapes), ("t.imud", main.as_str())];
    let out = with_files("types_files", &files, &["run", "t.imud"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(
        stdout(&out),
        "Box(value: 1) Box(value: \"x\") Box(value: 2.5)\nNone Some(value: 1) None \
         Some(value: true)\nClosed(value: \"q\")\ntrue\n"
    );
}

#[test]
fn mistakes_with_types_in_brackets_are_explained() {
    let start = "levelDefine: high
struct Box[T]:
    value: T
struct Pair[A, B]:
    left: A
    right: B
enum Maybe[T]:
    Some(value: T)
    None
fn first[T](items: list[T]) -> T: return items[0]
fn add[T](a: T, b: T) -> T: return a + b
fn make[T]() -> list[T]: return []
";
    let cases = [
        ("a: Box = Box(value: 1)", "`Box` needs the type for `T`"),
        ("a: Pair[int] = 1", "`Pair` takes 2 types, but 1 was given"),
        ("a: int[int] = 1", "`int` takes no types"),
        ("a = Maybe.None", "nothing tells the type `T` of `Maybe`"),
        ("a = make()", "nothing tells the type `T` of `make`"),
        (
            "a: Box[string] = Box(value: 1)",
            "expected `string`, found `int`",
        ),
        ("a = add(1, 'a')", "expected `string`, found `int`"),
        ("a = first(5)", "nothing tells the type `T` of `first`"),
        ("a = first[int](['a'])", "expected `int`, found `string`"),
        ("a = add(true, false)", "here `T` is `bool`"),
        ("a = Box(1)", "the fields of `Box` must be given by name"),
        ("a = Box(other: 1)", "struct `Box` has no field `other`"),
        ("a = Pair(left: 1)", "field `right` of `Pair` has no value"),
        ("a = Maybe.Other", "enum `Maybe` has no variant `Other`"),
        (
            "a = Maybe.Some(1, 2)",
            "`Some` takes 1 argument, but 2 were given",
        ),
        (
            "a = Maybe.Some",
            "variant `Some` of `Maybe` needs its values",
        ),
        ("a = Maybe(1)", "`Maybe` is an enum"),
        (
            "a = [1]\nb = a[int, int]",
            "only something that takes types",
        ),
        ("a = len[int]([1])", "`len` does not take a type"),
        ("struct A[T, T]:\n    x: T", "type `T` is already declared"),
        ("struct A[int]:\n    x: int", "`int` is a built-in type"),
        ("struct A[T]:\n    x: Nothing", "unknown type `Nothing`"),
        (
            "struct A[T]:\n    x: map[T, int]\nfn f(a: A[float]): return a",
            "here `T` is `float`",
        ),
        (
            "struct A[T]:\n    x: A[T]\nfn f(a: A[int]): return a",
            "contains itself",
        ),
        (
            "struct A[T]:\n    x: list[A[list[T]]]\na = A[int](x: [])",
            "too many combinations",
        ),
        (
            "struct A[T]:\n    x: list[A[Pair[T, T]]]\na = A[int](x: [])",
            "too many combinations",
        ),
        ("fn f[T](x: T): f([x])\nf(1)", "too many combinations"),
        ("fn f[T](x: T): return y\n", "unknown name `y`"),
    ];
    for (index, (text, message)) in cases.iter().enumerate() {
        let text = format!("{start}{text}\nprintln(0)\n");
        let test = format!("brackets_{index}");
        let shown = errors_with_files(&test, &[("t.imud", &text)], "t.imud");
        assert!(shown.contains(message), "{text}\n{shown}");
        assert_eq!(shown.matches("error:").count(), 1, "{text}\n{shown}");
    }
}

#[test]
fn classes_that_take_types_extend_others() {
    let high = r#"levelDefine: high
abstract class Container[T]:
    protected items: list[T] = []
    label: string

    fn init(self, label: string):
        self.label = label

    abstract fn put(self, item: T)
    abstract fn take(self) -> T

    fn size(self) -> int:
        return len(self.items)

    fn put_all(self, items: list[T]):
        for item in items:
            self.put(item)

    fn describe(self) -> string:
        return "{self.label} with {self.size()}"

class Stack[T](Container[T]):
    fn put(self, item: T):
        self.items.append(item)

    fn take(self) -> T:
        return self.items.pop()

class Loud[T](Stack[T]):
    count: int = 0

    fn init(self, label: string, start: T):
        super.init(label + "!")
        self.put(start)

    fn put(self, item: T):
        self.count += 1
        super.put(item)

    fn drop(self):
        println("bye {self.label}")

class Words(Loud[string]):
    fn describe(self) -> string:
        return "words: " + super.describe()

    fn put(self, item):
        super.put(item.upper())

fn drain[T](from: Container[T]) -> list[T]:
    out: list[T] = []
    while from.size() > 0:
        out.append(from.take())
    return out

numbers = Stack[int]("numbers")
numbers.put_all([1, 2, 3])
println(numbers.describe())
println(drain(numbers))

loud = Loud("loud", 1.5)
loud.put(2.5)
println(loud.count, loud.describe(), drain(loud))

words = Words("w", "a")
words.put_all(["b", "c"])
println(words.describe(), words.count)
all: list[Container[string]] = [words, Stack[string]("plain")]
all[1].put("z")
for one in all:
    println(one.describe(), drain(one))
match all[0]:
    Words as found:
        println("found", found.count)
    else:
        println("other")
"#;
    assert_eq!(
        output_without_leaks("generic_classes_extend_high", high),
        r#"numbers with 3
[3, 2, 1]
2 loud! with 2 [2.5, 1.5]
words: w! with 3 3
words: w! with 3 ["C", "B", "A"]
plain with 1 ["z"]
found 3
bye w!
bye loud!
"#
    );
    let medium = r#"levelDefine: medium
import std.string

class Box[T] {
    value: T
    fn T get(self) { return self.value }
    fn void set(self, value: T) { self.value = value }
    fn T twice(self) { self.set(self.get()); return self.get() }
    fn Box[T] of(value: T) { return Box(value: value) }
}

class Pair[A, B](Box[A]) {
    other: B
    fn Pair[B, A] swap(self) { return Pair(value: self.other, other: self.value) }
}

class Counted[T](Pair[T, int]) {
    fn T get(self) { self.other += 1; return super.get() }
}

class Named(Box[string]) {
    name: string
    fn void set(self, value: string) { super.set(self.name + value) }
}

class Animal {
    name: string
    fn string speak(self) { return "..." }
    fn string intro(self) { return self.name + " says " + self.speak() }
}

class Echo[T](Animal) {
    sound: T
    fn string speak(self) { return "{self.sound}" }
}

fn T open[T](box: Box[T]) { return box.get() }

fn main() {
    let pair = Pair(value: "a", other: 2)
    println("{pair.get()} {pair.other} {pair.swap().get()} {open(pair)} {open(pair.swap())}")
    let counted = Counted(value: 1.5, other: 0)
    println("{open(counted)} {counted.twice()} {counted.other}")
    let named = Named(value: "x", name: "n:")
    named.set("y")
    println("{named.get()} {named.twice()}")
    let box = Named.of("made")
    println(box.get())
    let animals: list[Animal] = [Echo(name: "one", sound: 1), Echo(name: "two", sound: true), Animal(name: "none")]
    for animal in animals { println(animal.intro()) }
    let any_box: Box[string] = named
    println("{any_box == named}")
}
"#;
    assert_eq!(
        output_without_leaks("generic_classes_extend_medium", medium),
        r"a 2 2 a 2
1.5 1.5 3
n:y n:n:y
made
one says 1
two says true
none says ...
true
"
    );
    let grandparent = "levelDefine: high
class A:
    n: int
    fn init(self, n): self.n = n
class B(A):
    fn hi(self): return self.n
class C(B):
    fn init(self): super.init(4)
println(C().hi())
";
    assert_eq!(output_without_leaks("inherited_init", grandparent), "4\n");
}

#[test]
fn mistakes_with_classes_that_take_types_are_explained() {
    let base = "levelDefine: high\nclass A[T]:\n    x: T\n    fn get(self) -> T: return self.x\n    fn set(self, x: T): self.x = x\n";
    for (text, message) in [
        ("class B(A): pass", "`A` needs the type for `T`"),
        (
            "class B[T](A[T, int]): pass",
            "`A` takes 1 type, but 2 were given",
        ),
        ("class B[T](B[T]): pass", "class `B` extends itself"),
        ("class B[T](A[T]):\n    x: T", "`A` already has a field `x`"),
        (
            "struct B[T](A[T]):\n    y: T",
            "a struct cannot extend the class `A`",
        ),
        (
            "class B(A[int]):\n    fn get(self) -> string: return 'a'\na: A[int] = B(x: 1)\nprintln(a.get())",
            "`get` gives `string`, but `int` in `A`",
        ),
        (
            "class B(A[int]):\n    fn set(self, x: string): pass\na: A[int] = B(x: 1)\na.set(2)",
            "`x` is `string` here, but `int` in `A`",
        ),
        (
            "abstract class C[T]:\n    abstract fn f(self) -> T\nclass B[T](C[T]):\n    y: T",
            "`B` has no method `f`, which `C` leaves to it",
        ),
        (
            "class C:\n    y: int\nclass B[T](C):\n    all: list[T] = []\nb = B(y: 1)",
            "nothing tells the type `T` of `B`",
        ),
        (
            "class B[T](A[T]):\n    y: T\na: A[string] = B(x: 1, y: 2)",
            "expected `A[string]`, found `B[int]`",
        ),
    ] {
        let program = format!("{base}{text}\n");
        let output = errors_with_files("generic_class_mistakes", &[("t.imud", &program)], "t.imud");
        assert!(output.contains(message), "{text}: {output}");
    }
}

#[test]
fn interfaces_take_types_and_bounds_name_them() {
    let high = r#"levelDefine: high
interface Comparable[T]:
    fn compare(self, other: T) -> int

interface Named:
    fn name(self) -> string

interface Source[T]:
    fn next(self) -> T
    fn done(self) -> bool

struct Version(Comparable[Version], Named):
    major: int
    minor: int
    fn compare(self, other: Version) -> int:
        if self.major != other.major: return self.major - other.major
        return self.minor - other.minor
    fn name(self): return "{self.major}.{self.minor}"

fn largest[T: Comparable[T]](items: list[T]) -> T:
    best = items[0]
    for item in items:
        if item.compare(best) > 0: best = item
    return best

fn label[T: Named + Comparable[T]](a: T, b: T) -> string:
    if a.compare(b) == 0: return a.name() + " is the same"
    return a.name() + " and " + b.name()

class Numbers(Source[int]):
    n: int = 0
    fn next(self):
        self.n += 1
        return self.n
    fn done(self): return self.n >= 3

class Items[T](Source[T]):
    items: list[T]
    at: int = 0
    fn next(self) -> T:
        self.at += 1
        return self.items[self.at - 1]
    fn done(self) -> bool: return self.at == len(self.items)

fn collect[T](source: Source[T]) -> list[T]:
    out: list[T] = []
    while not source.done(): out.append(source.next())
    return out

class Sorted[T: Comparable[T]]:
    items: list[T] = []
    fn add(self, item: T):
        at = 0
        while at < len(self.items) and self.items[at].compare(item) < 0: at += 1
        self.items.insert(at, item)

abstract class Animal(Named):
    abstract fn name(self) -> string
    abstract fn legs(self) -> int
class Dog(Animal):
    fn name(self): return "dog"
    fn legs(self): return 4
fn walk[A: Animal](animals: list[A]): return [a.legs() for a in animals]

versions = [Version(major: 1, minor: 2), Version(major: 2, minor: 0), Version(major: 1, minor: 9)]
println(largest(versions).name())
println(label(versions[0], versions[1]), label(versions[0], versions[0]))
println(collect(Numbers()), collect(Items(items: ["a", "b"])))
sources: list[Source[int]] = [Numbers(), Items(items: [7, 8])]
for s in sources: println(collect(s))
s = Sorted[Version]()
for v in versions: s.add(v)
println([v.name() for v in s.items])
println(walk([Dog(), Dog()]))
c: Comparable[Version] = versions[1]
println(c.compare(versions[0]))
"#;
    assert_eq!(
        output_without_leaks("generic_interfaces_high", high),
        r#"2.0
1.2 and 2.0 1.2 is the same
[1, 2, 3] ["a", "b"]
[1, 2, 3]
[7, 8]
["1.2", "1.9", "2.0"]
[4, 4]
1
"#
    );
    let low = r#"levelDefine: low
import std.io

interface Shape[N] {
    fn N area(self);
}
struct Square(Shape[i32]) {
    side: i32
    fn i32 area(self) { return self.side * self.side }
}
struct Circle(Shape[f64]) {
    radius: f64
    fn f64 area(self) { return self.radius * self.radius * 3.0 }
}
enum Maybe[T](Shape[T]) {
    Some(value: T)
    fn T area(self) { match self { Some(value) => return value } }
}
fn N twice[N, S: Shape[N]](shape: S, zero: N) { return shape.area() + shape.area() + zero }
fn N one[N](shape: Shape[N]) { return shape.area() }
fn void main() {
    println("{twice(Square(side: 3), 0 as i32)} {twice(Circle(radius: 1.0), 0.5)}")
    println("{one(Square(side: 3))} {one(Maybe.Some(2.5))}")
    let shape: Shape[i32] = Maybe[i32].Some(4)
    println("{shape.area()}")
}
"#;
    assert_eq!(
        output_without_leaks("generic_interfaces_low", low),
        r#"18 6.5
9 2.5
4
"#
    );
    let out = isimud(&repo_root(), &["run", "examples/high/containers.imud"]);
    assert_eq!(
        stdout(&out),
        r#"["1.2", "2.0", "1.9"]
["2.0", "1.9", "1.2"]
"#
    );
}

#[test]
fn mistakes_with_bounds_are_explained() {
    let start = "levelDefine: high\ninterface Named:\n    fn name(self) -> string\ninterface C[T]:\n    fn compare(self, other: T) -> int\nstruct P(C[P]):\n    x: int\n    fn compare(self, other: P) -> int: return self.x - other.x\nfn largest[T: C[T]](items: list[T]) -> T: return items[0]\n";
    for (text, message) in [
        (
            "println(largest([1]))",
            "`int` does not have the interface `C[int]`, which `T` of `largest` needs",
        ),
        (
            "struct Q:\n    y: int\nlargest([Q(y: 1)])",
            "to give it the interface, declare it as `struct Q(C[Q])`",
        ),
        (
            "struct Box[T: Named]:\n    v: T\nstruct W:\n    b: Box[P]",
            "`P` does not have the interface `Named`, which `T` of `Box` needs",
        ),
        (
            "class A:\n    x: int\nfn f[T: A](x: T): pass\nf(3)",
            "`int` does not extend the class `A`, which `T` of `f` needs",
        ),
        (
            "fn f[T: int](x: T): pass",
            "`int` has to be an interface or a class here",
        ),
        (
            "fn f[T: T](x: T): pass",
            "`T` has to be an interface or a class here",
        ),
        ("fn f[T: Nope](x: T): pass", "unknown type `Nope`"),
        ("fn f[T: C](x: T): pass", "`C` needs the type for `T`"),
        (
            "class A[T: A[T]]:\n    x: int\na: list[A[int]] = []",
            "`int` does not extend the class `A[int]`",
        ),
        (
            "class A[T: A[list[T]]]:\n    x: int\na: list[A[int]] = []",
            "the types that `A` takes need others without end",
        ),
        (
            "struct R(C[R]):\n    x: int",
            "`R` has no method `compare`, which `C` needs",
        ),
        (
            "struct R(C[int]):\n    x: int\n    fn compare(self, other: string) -> int: return 1",
            "`other` is `string` here, but `int` in `C`",
        ),
        (
            "struct R[T](C[T]):\n    x: T\n    fn compare(self, other: string) -> int: return 1\nr: C[int] = R(x: 1)\nr.compare(1)",
            "`other` is `string` here, but `int` in `C`",
        ),
        ("struct R[T](T):\n    x: T", "`T` is not an interface"),
        ("x = C[int]()", "`C` is an interface, not a value"),
        ("c: C[int] = P(x: 1)", "expected `C[int]`, found `P`"),
        (
            "abstract class A(Named):\n    abstract fn f(self)",
            "write it, or leave it to others as `abstract fn name`",
        ),
    ] {
        let program = format!("{start}{text}\nprintln(1)\n");
        let output = errors_with_files("bound_mistakes", &[("t.imud", &program)], "t.imud");
        assert!(output.contains(message), "{text}: {output}");
    }
}

#[test]
fn an_object_tells_the_types_of_its_methods() {
    let program = "levelDefine: medium

class Stack[T] {
    private items: list[T] = []
    fn push(self, item: T) { self.items.append(item) }
    fn T pop(self) { return self.items.pop() }
}

fn main() {
    let bytes = Stack[u8]()
    bytes.push(200)
    let halves = Stack[float]()
    halves.push(1)
    println(\"{bytes.pop()} {halves.pop()}\")
}
";
    assert_eq!(output_of_program("types_of_methods", program), "200 1.0\n");
    let mistake = program.replace("push(200)", "push(300)");
    let output = errors_with_files("types_of_methods_wrong", &[("t.imud", &mistake)], "t.imud");
    assert!(output.contains("does not fit in `u8`"), "{output}");
}
