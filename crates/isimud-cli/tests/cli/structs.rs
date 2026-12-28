//! Structs and their methods.

use super::*;

#[test]
fn structs_are_copied_by_value() {
    let text = "struct Point { x: int, y: int }
    struct Line {
        from: Point
        to: Point; name: string
    }
    fn main() {
        var a = Point(y: 2, x: 1)
        var b = a
        b.x = 10
        b.y += 5
        println(\"{a.x} {a.y} {b.x} {b.y}\")
        var line = Line(from: a, to: b, name: \"l\")
        let old = line
        line.to.x -= 3
        line.from = Point(x: 0, y: line.to.x)
        line.name += \"{line.from.y}\"
        show(line); show(old); show(flip(line))
        println(flip(line).to.y + (flip(old)).from.x)
        a = b
        println(a.x == b.x && a.y == b.y)
        for i in 0..3 { let p = Point(x: i, y: i * i); a.x += p.y }
        println(a.x)
    }
    fn Line flip(l: Line) { return Line(from: l.to, to: l.from, name: \"-\" + l.name) }
    fn show(l: Line) { println(\"{l.name}: {l.from.x},{l.from.y} {l.to.x},{l.to.y}\") }";
    assert_eq!(
        output_of_program("structs", text),
        "1 2 10 7\nl7: 0,7 7,7\nl: 1,2 10,7\n-l7: 7,7 0,7\n17\ntrue\n15\n"
    );
}

#[test]
fn struct_fields_hold_every_type_and_run_in_written_order() {
    let text = "struct All { a: i8, b: u64, c: float, d: bool, e: string }
    fn main() {
        let all = All(e: say(\"e\"), a: -128, d: say(\"d\") == \"d\", c: 1, b: 18446744073709551615)
        println(\"{all.a} {all.b} {all.c} {all.d} {all.e}\")
        var small = all
        small.a -= 1
    }
    fn string say(s: string) { println(s); return s }";
    assert_program_panics(
        "all_fields",
        text,
        "e\nd\n-128 18446744073709551615 1.0 true e\n",
        "integer overflow at t.imud:6:9",
    );
}

#[test]
fn structs_can_be_used_across_modules() {
    let files = [
        (
            "main.imud",
            "import geo
            import geo.{Size, unit}
            struct Pair { first: geo.Point, size: Size }
            fn main() {
                let p = Pair(first: geo.Point(x: 1, y: 2), size: unit())
                var size: geo.Size = p.size
                size = geo.doubled(size)
                println(\"{p.first.y} {geo.area(size)} {geo.area(p.size)} {geo.unit().label}\")
            }",
        ),
        (
            "geo.imud",
            "public struct Point { public x: int, public y: int }
            public struct Size {
                side: int
                public label: string
            }
            public fn Size unit() { return Size(side: 1, label: \"u\") }
            public fn Size doubled(s: Size) { return Size(side: s.side * 2, label: s.label) }
            public fn int area(s: Size) { return s.side * s.side }",
        ),
    ];
    let out = with_files("struct_modules", &files, &["run", "main.imud"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "2 4 1 u\n");
}

#[test]
fn structs_and_enums_are_compared_by_their_values() {
    let text = r#"struct Point { x: int, y: float }
    struct Tree { name: string, at: Point, below: list[Tree] }
    enum Shape { Empty, Round(name: string, size: float), Many(all: list[Shape]), Placed(at: Point) }
    fn Tree tree(name: string, x: int) {
        let leaf = Tree(name: name + "leaf", at: Point(x: x, y: 0.5), below: [])
        return Tree(name: name, at: Point(x: 1, y: 2.0), below: [leaf, leaf])
    }
    fn Shape round(name: string) { return Shape.Round(name + "!", 1.5) }
    fn main() {
        let p = Point(x: 1, y: 2.0)
        println("{p == Point(x: 1, y: 2.0)} {p != Point(x: 1, y: 2.5)} {p == Point(x: 2, y: 2.0)}")
        let nan = 0.0 / 0.0
        println("{Point(x: 1, y: nan) == Point(x: 1, y: nan)} {Point(x: 1, y: 0.0) == Point(x: 1, y: -0.0)}")
        println("{tree("a", 1) == tree("a", 1)} {tree("a", 1) == tree("a", 2)} {tree("a", 1) != tree("b", 1)}")
        println("{round("a") == round("a")} {round("a") == round("b")} {round("a") == Shape.Empty}")
        println("{Shape.Empty == Shape.Empty} {Shape.Many([round("a")]) == Shape.Many([round("a")])}")
        println("{Shape.Many([]) == Shape.Many([Shape.Empty])} {Shape.Placed(p) == Shape.Placed(p)}")
        var shapes = [Shape.Empty, round("a"), round("b"), round("a")]
        println("{shapes == shapes} {shapes.contains(round("b"))} {shapes.contains(round("c"))}")
        shapes.remove(round("a"))
        println("{shapes == [Shape.Empty, round("b"), round("a")]} {[p] == [Point(x: 1, y: 3.0)]}")
    }"#;
    assert_eq!(
        output_without_leaks("structequality", text),
        "true true false\nfalse true\ntrue false true\ntrue false false\ntrue true\n\
         false true\ntrue true false\ntrue false\n"
    );
}

#[test]
fn comparing_with_an_error_halfway_frees_the_other_side() {
    let text = r#"struct Named { name: string }
    fn Named fail() throws { throw "no{1}" }
    fn main() {
        try { println(Named(name: "a{1}") == fail()) } catch error { println(error) }
    }"#;
    assert_eq!(output_without_leaks("structequalityerror", text), "no1\n");
}

#[test]
fn comparing_values_too_deep_for_the_stack_panics() {
    let text = "struct Node { next: list[Node] }
    fn Node chain() {
        var node = Node(next: [])
        for i in 0..3000000 { node = Node(next: [node]) }
        return node
    }
    fn main() { let a = chain(); let b = chain(); println(a == b) }";
    let dir = workdir("deepequality");
    fs::write(dir.join("t.imud"), medium(text)).unwrap();
    let out = isimud(&dir, &["run", "t.imud"]);
    assert_eq!(
        stderr(&out),
        "panic: stack overflow while comparing two values\n"
    );
    assert_eq!(out.status.code(), Some(101));
}

#[test]
fn structs_and_enums_can_be_printed() {
    let text = "levelDefine: high\nstruct P:\n    x: int\n    names: list[string]\n    inner: list[P]\n\
                enum E:\n    A\n    B(p: P, f: f32)\n\
                p = P(x: -1, names: [\"a\"], inner: [P(x: 2, names: [], inner: [])])\n\
                println(p)\nprint(E.A)\nprintln(\" {E.B(p.inner[0], 0.5)}\")\nprintln({1: E.A})\n\
                println(string(p.inner[0]) + \"!\")\n";
    let small = "P(x: 2, names: [], inner: [])";
    let expected = format!(
        "P(x: -1, names: [\"a\"], inner: [{small}])\nA B(p: {small}, f: 0.5)\n{{1: A}}\n{small}!\n"
    );
    assert_eq!(output_without_leaks("printstruct", text), expected);
}

#[test]
fn structs_and_enums_have_methods() {
    let high = "levelDefine: high
struct Circle:
    radius: float

    fn area(self) -> float:
        return 3.0 * self.radius * self.radius

    fn scaled(self, by: float, more: float = 1): return Circle(radius: self.radius * by * more)

enum Maybe[T]:
    Some(value: T)
    None

    fn or_else(self, other: T) -> T:
        match self:
            Some(value): return value
            None: return other

    fn map(self, extra):
        match self:
            Some(value): return Maybe.Some(\"{value}{extra}\")
            None: return Maybe.None

struct Stack[T]:
    items: list[T]
    fn length(self): return len(self.items)
    fn insert(self, item: T) -> Stack[T]: return Stack(items: self.items + [item])
    fn contains(self, item: T) -> bool: return self.items.contains(item)
    fn main(self): return 'not the main of the file'

c = Circle(radius: 2)
println(c.area())
println(Circle(radius: 1).scaled(2).scaled(1.5, 2).area())
println(c)
println(Maybe.Some(4).or_else(5) + Maybe[int].None.or_else(5))
println(Maybe.Some(1).map('x').or_else('none'))
s = Stack(items: ['a'])
s = s.insert('b').insert('c')
println('{s.length()} {s.contains('b')} {s.contains('z')} {s.items.contains('a')}')
plain = [1]
plain.insert(0, 5)
println(plain)
println(s.main())
stacks = [s]
println(stacks[0].length())
println(' x '.trim().length())
";
    assert_eq!(
        output_without_leaks("methods_high", high),
        "12.0\n108.0\nCircle(radius: 2.0)\n9\n1x\n3 true false true\n[5, 1]\n\
         not the main of the file\n3\n1\n"
    );
    let medium = "levelDefine: medium
import shapes
import Circle
fn main() {
    let c = shapes.make(2.0)
    println(c.area())
    println(Circle.area())
    try { c.check(3.0) } catch e { println(e) }
}
";
    let shapes = "levelDefine: medium
public struct Circle {
    radius: float
    public fn float area(self) { return self.twice() * self.radius }
    fn float twice(self) { return self.radius * 2.0 }
    public fn void check(self, least: float) throws {
        if self.radius < least { throw \"too small\" }
    }
}
public fn Circle make(radius: float) { return Circle(radius: radius) }
";
    let circle = "levelDefine: medium\npublic fn int area() { return 1 }\n";
    let files = [
        ("t.imud", medium),
        ("shapes.imud", shapes),
        ("Circle.imud", circle),
    ];
    let out = with_files("methods_medium", &files, &["run", "t.imud"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "8.0\n1\ntoo small\n");
    let low = "levelDefine: low
struct Point {
    x: i32, y: i32
    fn i32 sum(self) { return self.x + self.y }
    unsafe fn void clear(self, p: *Point) { p.x = 0 }
}
fn main() {
    var p: Point = Point(x: 1, y: 2)
    let q: *Point = &p
    unsafe { println(q.sum()); p.clear(q) }
    println(p.sum())
}
";
    assert_eq!(output_without_leaks("methods_low", low), "3\n2\n");
}

#[test]
fn mistakes_with_methods_are_explained() {
    let start = "levelDefine: high
struct A:
    x: int
    fn one(self): return self.x
    fn two(self, n, m = 1): return n + m
a = A(x: 1)
";
    let cases = [
        ("a.three()", "`A` has no `three`"),
        ("println((5).one())", "`int` has no `one`"),
        ("a.one(1)", "`one` takes 0 arguments, but 1 was given"),
        ("a.two()", "`two` takes 1 to 2 arguments, but 0 were given"),
        ("println(a.one)", "`one` is a method"),
        (
            "fn f(self): return 1",
            "only the methods of a struct or enum take `self`",
        ),
        ("self = 1", "`self` is what a method is called on"),
        (
            "struct B:\n    x: int\n    fn f(a, self): return 1",
            "`self` is the first parameter of a method",
        ),
        (
            "struct B:\n    x: int\n    fn x(self): return 1",
            "already the name of a method",
        ),
        (
            "struct B:\n    x: int\n    fn f(self): return 1\n    fn f(self): return 2",
            "already has a method `f`",
        ),
        (
            "struct B:\n    x: int\n    fn f(self): self.x = 2",
            "`self` cannot change",
        ),
        (
            "struct B:\n    x: int\n    fn f(self: int): return 2",
            "the type of `self`",
        ),
    ];
    for (index, (text, message)) in cases.iter().enumerate() {
        let text = format!("{start}{text}\n");
        let shown = errors_with_files(&format!("methods_{index}"), &[("t.imud", &text)], "t.imud");
        assert!(shown.contains(message), "{text}\n{shown}");
        assert_eq!(shown.matches("error:").count(), 1, "{text}\n{shown}");
    }
}
