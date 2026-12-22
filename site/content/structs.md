# Structs

A struct groups values under one name. Create one by giving every field a value, in any order:

```aion
struct Point {
    x: int
    y: int
}

fn main() {
    let start = Point(x: 1, y: 2)
    print("{start.x}, {start.y}")
}
```

```output
1, 2
```

Fields can also go on one line, separated by commas: `struct Point { x: int, y: int }`.

## Structs are copied

Assigning a struct, passing it to a function or returning it makes a copy. Changing the copy leaves the original alone:

```aion
struct Point { x: int, y: int }

fn main() {
    let a = Point(x: 1, y: 2)
    var b = a
    b.x = 10
    print("a.x is {a.x} and b.x is {b.x}")
}
```

```output
a.x is 1 and b.x is 10
```

Whether fields can change depends on the variable. In a `let`, nothing inside the struct can change:

```aion error
struct Point { x: int, y: int }

fn main() {
    let a = Point(x: 1, y: 2)
    a.x = 10
}
```

```output
error: `a` is declared with `let` and cannot change
 --> main.aion:5:5
  |
5 |     a.x = 10
  |     ^
  = help: declare it with `var` instead
```

## Structs inside structs

A field can be another struct. Reach into it with more dots:

```aion
struct Point { x: float, y: float }

struct Circle {
    name: string
    center: Point
    radius: float
}

fn main() {
    var sun = Circle(name: "sun", center: Point(x: 0, y: 0), radius: 5)
    sun.center.x += 2.5
    sun.name += "!"
    print(describe(sun))
}

fn describe(c: Circle) -> string {
    return "{c.name} at ({c.center.x}, {c.center.y})"
}
```

```output
sun! at (2.5, 0.0)
```

A struct cannot contain itself, as it would never end.

## Used from other files

Put `public` before a struct to use it in other files, and before each field they may read or change. A struct with a private field can only be created in its own file, so that file controls what goes into it. [Modules](modules.md) has an example.

## Not there yet

Structs cannot have methods, and `==` and `print` do not accept them. Print the fields instead.
