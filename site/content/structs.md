# Structs

A struct groups values under one name. Create one by giving every field a value, in any order:

```aion
struct Point:
    x: int
    y: int

start = Point(x: 1, y: 2)
println("{start.x}, {start.y}")
```

```output
1, 2
```

## Structs are copied

Assigning a struct, passing it to a function or returning it makes a copy. Changing the copy leaves the original alone:

```aion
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

## Structs inside structs

A field can be another struct. Reach into it with more dots:

```aion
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

A struct cannot contain itself, as it would never end. It can hold a [list](lists.md) or [map](maps.md) of itself.

## Compare

`==` tells whether all the fields are equal, and `!=` whether any is not:

```aion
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

Both sides must be of the same struct. There is no order, so `<` does not work.

## Used from other files

Put `public` before a struct to use it in other files, and before each field they may read or change. A struct with a private field can only be created in its own file, so that file controls what goes into it. [Modules](modules.md) has an example.

## Print

`print`, `println` and `string` write a struct with the names of its fields, which helps to find mistakes:

```aion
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

An [enum](enums.md) is written as its variant, as in `Circle(radius: 2.0)`.

## Not there yet

Structs cannot have methods.
