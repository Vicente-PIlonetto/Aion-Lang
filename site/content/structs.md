# Structs

A struct groups values under one name. Create one by giving every field a value, in any order:

<!-- high -->

```isimud
struct Point:
    x: int
    y: int

start = Point(x: 1, y: 2)
println("{start.x}, {start.y}")
```

```output
1, 2
```

<!-- medium -->

```isimud
levelDefine: medium

struct Point {
    x: int
    y: int
}

fn main() {
    let start = Point(x: 1, y: 2)
    println("{start.x}, {start.y}")
}
```

```output
1, 2
```

<!-- low -->

```isimud
levelDefine: low

struct Point {
    x: i32
    y: i32
}

fn main() {
    let start: Point = Point(x: 1, y: 2)
    println("{start.x}, {start.y}")
}
```

```output
1, 2
```

<!-- medium -->

Fields can also go on one line, with commas between them: `struct Point { x: int, y: int }`.

<!-- low -->

Fields can also go on one line, with commas between them: `struct Point { x: i32, y: i32 }`.

<!-- all -->

## Structs are copied

Assigning a struct, passing it to a function or returning it makes a copy. Changing the copy leaves the original alone:

<!-- high -->

```isimud
struct Point:
    x: int
    y: int

a = Point(x: 1, y: 2)
b = a
b.x = 10
println("a.x is {a.x} and b.x is {b.x}")
```

```output
a.x is 1 and b.x is 10
```

<!-- medium -->

```isimud
levelDefine: medium

struct Point { x: int, y: int }

fn main() {
    let a = Point(x: 1, y: 2)
    var b = a
    b.x = 10
    println("a.x is {a.x} and b.x is {b.x}")
}
```

```output
a.x is 1 and b.x is 10
```

<!-- low -->

```isimud
levelDefine: low

struct Point { x: i32, y: i32 }

fn main() {
    let a: Point = Point(x: 1, y: 2)
    var b: Point = a
    b.x = 10
    println("a.x is {a.x} and b.x is {b.x}")
}
```

```output
a.x is 1 and b.x is 10
```

<!-- medium low -->

Only the fields of a `var` can change.

<!-- all -->

## Structs inside structs

A field can be another struct. Reach into it with more dots:

<!-- high -->

```isimud
struct Point:
    x: float
    y: float

struct Circle:
    name: string
    center: Point
    radius: float

sun = Circle(name: "sun", center: Point(x: 0, y: 0), radius: 5)
sun.center.x += 2.5
sun.name += "!"
println(describe(sun))

fn describe(c: Circle) -> string:
    return "{c.name} at ({c.center.x}, {c.center.y})"
```

```output
sun! at (2.5, 0.0)
```

<!-- medium -->

```isimud
levelDefine: medium

struct Point { x: float, y: float }

struct Circle {
    center: Point
    radius: float
}

fn main() {
    var sun = Circle(center: Point(x: 0, y: 0), radius: 5)
    sun.center.x += 2.5
    describe(sun)
}

fn describe(c: Circle) {
    println("({c.center.x}, {c.center.y}), radius {c.radius}")
}
```

```output
(2.5, 0.0), radius 5.0
```

<!-- low -->

```isimud
levelDefine: low

struct Point { x: f64, y: f64 }

struct Circle {
    center: Point
    radius: f64
}

fn main() {
    var sun: Circle = Circle(center: Point(x: 0, y: 0), radius: 5)
    sun.center.x += 2.5
    describe(sun)
}

fn describe(c: Circle) {
    println("({c.center.x}, {c.center.y}), radius {c.radius}")
}
```

```output
(2.5, 0.0), radius 5.0
```

<!-- all -->

A struct cannot contain itself, as it would never end. It can hold a [list](lists.md) or [map](maps.md) of itself.

## Compare

`==` tells whether all the fields are equal, and `!=` whether any is not:

<!-- high -->

```isimud
struct Point:
    x: int
    y: int

start = Point(x: 1, y: 2)
end = Point(x: 1, y: 2)
println(start == end)
end.x = 5
println(start == end)
println([start, end].contains(Point(x: 5, y: 2)))
```

```output
true
false
true
```

<!-- medium -->

```isimud
levelDefine: medium

struct Point { x: int, y: int }

fn main() {
    let start = Point(x: 1, y: 2)
    var end = Point(x: 1, y: 2)
    println(start == end)
    end.x = 5
    println(start == end)
    println([start, end].contains(Point(x: 5, y: 2)))
}
```

```output
true
false
true
```

<!-- low -->

```isimud
levelDefine: low

struct Point { x: i32, y: i32 }

fn main() {
    let start: Point = Point(x: 1, y: 2)
    var end: Point = Point(x: 1, y: 2)
    println(start == end)
    end.x = 5
    println(start == end)
    println([start, end].contains(Point(x: 5, y: 2)))
}
```

```output
true
false
true
```

<!-- all -->

Both sides must be of the same struct. There is no order, so `<` does not work.

## Used from other files

Put `public` before a struct to use it in other files, and before each field they may read or change. A struct with a private field can only be created in its own file, so that file controls what goes into it. [Modules](modules.md) has an example.

## Print

<!-- high -->

`print`, `println` and `string` write a struct with the names of its fields, which helps to find mistakes:

<!-- medium low -->

`print` and `println` write a struct with the names of its fields, which helps to find mistakes. So does `string`, with [`std.string`](std-string.md):

<!-- high -->

```isimud
struct Point:
    x: int
    y: int

println(Point(x: 1, y: 2))
println("from {Point(x: 0, y: 0)}")
```

```output
Point(x: 1, y: 2)
from Point(x: 0, y: 0)
```

<!-- medium -->

```isimud
levelDefine: medium

struct Point { x: int, y: int }

fn main() {
    println(Point(x: 1, y: 2))
    println("from {Point(x: 0, y: 0)}")
}
```

```output
Point(x: 1, y: 2)
from Point(x: 0, y: 0)
```

<!-- low -->

```isimud
levelDefine: low

struct Point { x: i32, y: i32 }

fn main() {
    println(Point(x: 1, y: 2))
    println("from {Point(x: 0, y: 0)}")
}
```

```output
Point(x: 1, y: 2)
from Point(x: 0, y: 0)
```

<!-- all -->

An [enum](enums.md) is written as its variant, as in `Circle(radius: 2.0)`.

## Methods

A function inside a struct that takes `self` is a method. It is called on a value, after a dot:

<!-- high -->

```isimud
struct Box:
    width: float
    height: float
    fn area(self): return self.width * self.height
    fn is_larger(self, other: Box): return self.area() > other.area()

a = Box(width: 2, height: 3)
b = Box(width: 4, height: 1)
println(a.area(), a.is_larger(b))
```

```output
6.0 true
```

<!-- medium -->

```isimud
levelDefine: medium

struct Box {
    width: float
    height: float
    fn float area(self) { return self.width * self.height }
    fn bool is_larger(self, other: Box) { return self.area() > other.area() }
}

fn main() {
    let a = Box(width: 2, height: 3)
    let b = Box(width: 4, height: 1)
    println("{a.area()} {a.is_larger(b)}")
}
```

```output
6.0 true
```

<!-- low -->

```isimud
levelDefine: low

struct Box {
    width: f64
    height: f64
    fn f64 area(self) { return self.width * self.height }
    fn bool is_larger(self, other: Box) { return self.area() > other.area() }
}

fn main() {
    let a: Box = Box(width: 2, height: 3)
    let b: Box = Box(width: 4, height: 1)
    println("{a.area()} {a.is_larger(b)}")
}
```

```output
6.0 true
```

<!-- all -->

Since structs are copied, a method cannot change the value it is called on. For things that change, use a [class](classes.md).

[Enums](enums.md) can have methods too.
