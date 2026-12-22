# Enums and match

An enum is a type whose value is one of a few variants. Each variant can hold values of its own:

```aion
enum Shape {
    Circle(radius: float)
    Rect(width: float, height: float)
    Empty
}

fn main() {
    print(area(Shape.Circle(2)))
    print(area(Shape.Rect(3, 4)))
    print(area(Shape.Empty))
}

fn area(shape: Shape) -> float {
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

Create a variant with the name of the enum, a dot, and its values in order. A variant without values takes no parentheses.

`match` runs the case that fits. `Circle(r)` gives the name `r` to the value inside, for that case only. Use `_` for a value you do not need, as in `Rect(w, _)`.

## No case is forgotten

A `match` has to handle every variant. When you add one to an enum, the compiler shows each place that must learn about it:

```aion error
enum Light { Red, Yellow, Green }

fn main() {
    let light = Light.Red
    match light {
        Red => print("stop")
        Green => print("go")
    }
}
```

```output
error: this `match` does not cover `Yellow`
 --> main.aion:5:11
  |
5 |     match light {
  |           ^^^^^
  = help: add what is missing, or an `else`
```

Use `else` to handle all the others at once.

## Match on other values

`match` also works on whole numbers, strings and `bool`. One case can list several values, and a case with more than one statement uses braces:

```aion
fn main() {
    for day in 5..=8 {
        print("{day}: {kind(day)}")
    }
}

fn kind(day: int) -> string {
    match day {
        1, 7 => return "weekend"
        2, 3, 4, 5, 6 => return "weekday"
        else => {
            let message = "no such day"
            return message
        }
    }
}
```

```output
5: weekday
6: weekday
7: weekend
8: no such day
```

Numbers and strings always need an `else`, as nobody can list them all.

## Copied like structs

An enum is copied when you assign or pass it, and the names in a pattern are copies too. An enum cannot contain itself.

Put `public` before an enum to use it in other files. All its variants come along. From another file, a variant is written `shapes.Shape.Empty`.

## Not there yet

`==` and `print` do not accept enums, and `match` cannot look inside a variant within a variant or give a value.
