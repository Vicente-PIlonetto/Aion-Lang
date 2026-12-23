//! Interfaces.

use super::*;

#[test]
fn values_of_several_types_have_an_interface() {
    let high = "levelDefine: high
interface Shape:
    fn area(self) -> float
    fn scaled(self, by: float) -> Shape

interface Named:
    fn name(self) -> string

struct Circle(Shape, Named):
    radius: float
    fn area(self): return 3.0 * self.radius * self.radius
    fn scaled(self, by) -> Shape: return Circle(radius: self.radius * by)
    fn name(self): return 'circle'

enum Flat(Shape):
    Line
    Box(side: float)
    fn area(self) -> float:
        match self:
            Line: return 0
            Box(side): return side * side
    fn scaled(self, by: float) -> Shape:
        match self:
            Line: return self
            Box(side): return Flat.Box(side * by)

struct Pair[T](Named):
    first: T
    second: T
    fn name(self) -> string: return '{self.first} and {self.second}'

fn total(shapes: list[Shape]) -> float:
    sum = 0.0
    for shape in shapes: sum += shape.area()
    return sum

fn kind(shape: Shape):
    match shape:
        Circle as c: return 'circle of {c.radius}'
        else: return 'flat'

shapes: list[Shape] = [Circle(radius: 1), Flat.Box(2), Flat.Line]
println(total(shapes))
println(shapes)
for shape in shapes: println('{kind(shape)} {shape.scaled(2).area()}')
names: list[Named] = [Circle(radius: 1), Pair(first: 1, second: 2), Pair(first: 'a', second: 'b')]
for n in names: println(n.name())
println(shapes[0] == Circle(radius: 1))
println(shapes[0] == shapes[1])
x: any = shapes[0]
println(x)
";
    assert_eq!(
        output_without_leaks("interfaces_high", high),
        "7.0\n[Circle(radius: 1.0), Box(side: 2.0), Line]\n\
         circle of 1.0 12.0\nflat 16.0\nflat 0.0\n\
         circle\n1 and 2\na and b\ntrue\nfalse\nCircle(radius: 1.0)\n"
    );
    let medium = "levelDefine: medium
import shapes
struct Square(shapes.Shape) {
    side: float
    fn float area(self) { return self.side * self.side }
    fn void check(self) throws { throw \"square\" }
}
fn main() {
    let all: list[shapes.Shape] = [Square(side: 2), shapes.unit()]
    for shape in all {
        println(shape.area())
        try { shape.check() } catch e { println(e) }
    }
}
";
    let shapes = "levelDefine: medium
public interface Shape {
    fn float area(self)
    fn void check(self) throws
}
struct Unit(Shape) {
    n: int
    fn float area(self) { return 1.0 }
    fn void check(self) { println(\"fine\") }
}
public fn Shape unit() { return Unit(n: 1) }
";
    let files = [("t.aion", medium), ("shapes.aion", shapes)];
    let out = with_files("interfaces_medium", &files, &["run", "t.aion"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "4.0\nsquare\n1.0\nfine\n");
    let low = "levelDefine: low
interface Device {
    fn u32 read(self, at: u32)
}
struct Fixed(Device) { value: u32
    fn u32 read(self, at: u32) { return self.value + at }
}
struct Twice(Device) { value: u32
    fn u32 read(self, at: u32) { return self.value * at }
}
fn u32 use(d: Device) { return d.read(3) }
fn main() { println(use(Fixed(value: 4))); println(use(Twice(value: 4))) }
";
    assert_eq!(output_without_leaks("interfaces_low", low), "7\n12\n");
}

#[test]
fn mistakes_with_interfaces_are_explained() {
    let start = "levelDefine: high
interface Shape:
    fn area(self) -> float
struct A:
    x: int
struct B(Shape):
    x: int
    fn area(self): return 1.5
";
    let cases = [
        ("s: Shape = A(x: 1)", "declare it as `struct A(Shape)`"),
        ("s: Shape = 5", "expected `Shape`, found `int`"),
        (
            "struct C(Shape):\n    x: int",
            "`C` has no method `area`, which `Shape` needs",
        ),
        (
            "struct C(Shape):\n    x: int\n    fn area(self, n: int) -> float: return 1",
            "`area` takes 1, but 0 parameters",
        ),
        (
            "struct C(Shape):\n    x: int\n    fn area(self) -> int: return 1",
            "`area` is `int` here, but `float` in `Shape`",
        ),
        (
            "struct C(Shape):\n    x: int\n    fn area(self): return 1\ns: Shape = C(x: 1)\ns.area()",
            "`area` gives `int`, but `float` in `Shape`",
        ),
        ("struct C(A):\n    x: int", "`A` is not an interface"),
        (
            "struct C(Shape, Shape):\n    x: int\n    fn area(self) -> float: return 1",
            "`Shape` is named twice",
        ),
        (
            "interface D:\n    fn f(self): return 1",
            "the methods of an interface have no body",
        ),
        ("interface D:\n    x: int", "expected a method"),
        (
            "interface D:\n    fn f(self, x)",
            "the parameters of an interface need a type",
        ),
        (
            "interface D[T]:\n    fn f[U](self)",
            "a method of an interface cannot take types",
        ),
        ("Shape()", "`Shape` is an interface, not a value"),
        ("s: Shape = B(x: 1)\ns.x()", "`Shape` has no `x`"),
        ("s: Shape = B(x: 1)\nprintln(s.x)", "`Shape` has no fields"),
        (
            "s: Shape = B(x: 1)\nmatch s:\n    A: pass\n    else: pass",
            "a `Shape` is never `A`",
        ),
        (
            "s: Shape = B(x: 1)\nmatch s:\n    B: pass",
            "needs an `else`",
        ),
        ("struct Shape:\n    x: int", "`Shape` is already defined"),
    ];
    for (index, (text, message)) in cases.iter().enumerate() {
        let text = format!("{start}{text}\npass\n");
        let test = format!("interfaces_{index}");
        let shown = errors_with_files(&test, &[("t.aion", &text)], "t.aion");
        assert!(shown.contains(message), "{text}\n{shown}");
        assert_eq!(shown.matches("error:").count(), 1, "{text}\n{shown}");
    }
}
