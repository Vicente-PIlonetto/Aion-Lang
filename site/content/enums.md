# Enums and match

An enum is a type whose value is one of a few variants. Each variant can hold values of its own:

<!-- high -->

```isimud
enum Shape:
    Circle(radius: float)
    Rect(width: float, height: float)
    Empty

println(area(Shape.Circle(2)))
println(area(Shape.Rect(3, 4)))
println(area(Shape.Empty))

fn area(shape: Shape) -> float:
    match shape:
        Circle(r): return 3.14 * r * r
        Rect(w, h): return w * h
        Empty: return 0
```

```output
12.56
12.0
0.0
```

<!-- medium -->

```isimud
levelDefine: medium

enum Shape {
    Circle(radius: float)
    Rect(width: float, height: float)
    Empty
}

fn main() {
    println(area(Shape.Circle(2)))
    println(area(Shape.Rect(3, 4)))
    println(area(Shape.Empty))
}

fn float area(shape: Shape) {
    match shape {
        Circle(r) => return 3.14 * r * r
        Rect(w, h) => return w * h
        Empty => return 0
    }
}
```

```output
12.56
12.0
0.0
```

<!-- low -->

```isimud
levelDefine: low

enum Shape {
    Circle(radius: f64)
    Rect(width: f64, height: f64)
    Empty
}

fn main() {
    println(area(Shape.Circle(2)))
    println(area(Shape.Rect(3, 4)))
    println(area(Shape.Empty))
}

fn f64 area(shape: Shape) {
    match shape {
        Circle(r) => return 3.14 * r * r
        Rect(w, h) => return w * h
        Empty => return 0
    }
}
```

```output
12.56
12.0
0.0
```

<!-- all -->

Create a variant with the name of the enum, a dot, and its values in order. A variant without values takes no parentheses.

`match` runs the case that fits. `Circle(r)` gives the name `r` to the value inside, for that case only. Use `_` for a value you do not need, as in `Rect(w, _)`.

## No case is forgotten

A `match` has to handle every variant. When you add one to an enum, the compiler shows each place that must learn about it:

<!-- high -->

```isimud error
enum Light:
    Red
    Yellow
    Green

light = Light.Red
match light:
    Red: println("stop")
    Green: println("go")
```

```output
error: this `match` does not cover `Yellow`
 --> main.imud:7:7
  |
7 | match light:
  |       ^^^^^
  = help: add what is missing, or an `else`
```

<!-- medium -->

```isimud error
levelDefine: medium

enum Light {
    Red
    Yellow
    Green
}

fn main() {
    let light = Light.Red
    match light {
        Red => println("stop")
        Green => println("go")
    }
}
```

```output
error: this `match` does not cover `Yellow`
  --> main.imud:11:11
   |
11 |     match light {
   |           ^^^^^
   = help: add what is missing, or an `else`
```

<!-- low -->

```isimud error
levelDefine: low

enum Light {
    Red
    Yellow
    Green
}

fn main() {
    let light: Light = Light.Red
    match light {
        Red => println("stop")
        Green => println("go")
    }
}
```

```output
error: this `match` does not cover `Yellow`
  --> main.imud:11:11
   |
11 |     match light {
   |           ^^^^^
   = help: add what is missing, or an `else`
```

<!-- all -->

Use `else` to handle all the others at once.

## Match on other values

<!-- high -->

`match` also works on whole numbers, strings and `bool`. One case can list several values, and a case with more than one statement has them on lines of their own:

<!-- medium low -->

`match` also works on whole numbers, strings and `bool`. One case can list several values, and a case with more than one statement has them between braces:

<!-- high -->

```isimud
for day in 5..=8:
    println("{day}: {kind(day)}")

fn kind(day: int) -> string:
    match day:
        1, 7: return "weekend"
        2, 3, 4, 5, 6: return "weekday"
        else:
            message = "no such day"
            return message
```

```output
5: weekday
6: weekday
7: weekend
8: no such day
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    for day in 5..=8 {
        println("{day}: {hours(day)}")
    }
}

fn int hours(day: int) {
    match day {
        1, 7 => return 0
        2, 3, 4, 5, 6 => return 8
        else => {
            println("There is no day {day}")
            return 0
        }
    }
}
```

```output
5: 8
6: 8
7: 0
There is no day 8
8: 0
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    for day in 5..=8 {
        println("{day}: {hours(day)}")
    }
}

fn i32 hours(day: i32) {
    match day {
        1, 7 => return 0
        2, 3, 4, 5, 6 => return 8
        else => {
            println("There is no day {day}")
            return 0
        }
    }
}
```

```output
5: 8
6: 8
7: 0
There is no day 8
8: 0
```

<!-- all -->

Numbers and strings always need an `else`, as nobody can list them all.

## Copied like structs

An enum is copied when you assign or pass it, and the names in a pattern are copies too. An enum cannot contain itself, except in a [list](lists.md) or [map](maps.md).

Put `public` before an enum to use it in other files. All its variants come along. From another file, a variant is written `shapes.Shape.Empty`.

## Compare

`==` tells whether two values are of the same variant and hold equal values:

<!-- high -->

```isimud
enum Shape:
    Empty
    Circle(radius: float)

shape = Shape.Circle(1.5)
println(shape == Shape.Circle(1.5))
println(shape == Shape.Circle(2.0))
println(shape != Shape.Empty)
```

```output
true
false
true
```

<!-- medium -->

```isimud
levelDefine: medium

enum Shape {
    Empty
    Circle(radius: float)
}

fn main() {
    let shape = Shape.Circle(1.5)
    println(shape == Shape.Circle(1.5))
    println(shape == Shape.Circle(2.0))
    println(shape != Shape.Empty)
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

enum Shape {
    Empty
    Circle(radius: f64)
}

fn main() {
    let shape: Shape = Shape.Circle(1.5)
    println(shape == Shape.Circle(1.5))
    println(shape == Shape.Circle(2.0))
    println(shape != Shape.Empty)
}
```

```output
true
false
true
```

<!-- all -->

## Not there yet

`match` cannot look inside a variant within a variant.

<!-- all -->

## Ranges and conditions

A range such as `1..10` fits every number in it. With `if`, a case only fits when the condition is true too, and can give the value a name for it.

<!-- high -->

```isimud
for n in [0, 7, 40, 41]:
    match n:
        0: println("nothing")
        1..10: println("a few")
        n if n % 2 == 0: println("many, and even")
        else: println("many")
```

```output
nothing
a few
many, and even
many
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    for n in [0, 7, 40, 41] {
        match n {
            0 => println("nothing")
            1..10 => println("a few")
            n if n % 2 == 0 => println("many, and even")
            else => println("many")
        }
    }
}
```

```output
nothing
a few
many, and even
many
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    for n in [0, 7, 40, 41] {
        match n {
            0 => println("nothing")
            1..10 => println("a few")
            n if n % 2 == 0 => println("many, and even")
            else => println("many")
        }
    }
}
```

```output
nothing
a few
many, and even
many
```

<!-- all -->

Variants can have conditions as well, as in `Circle(r) if r > 10`. Such a case does not count when the compiler checks that nothing is forgotten.

## A match as a value

Where a value goes, `match` gives the one of the case that fits.

<!-- high -->

```isimud
day = 6
kind = match day:
    6, 7: "weekend"
    else: "work"
println(kind)
```

```output
weekend
```

<!-- medium -->

```isimud
levelDefine: medium

import std.string

fn main() {
    let day = 6
    let kind = match day {
        6, 7 => "weekend"
        else => "work"
    }
    println(kind)
}
```

```output
weekend
```

<!-- low -->

```isimud
levelDefine: low

import std.string

fn main() {
    let day: i32 = 6
    let kind: string = match day {
        6, 7 => "weekend"
        else => "work"
    }
    println(kind)
}
```

```output
weekend
```
