# Tuples

A tuple holds a few values together, each with a type of its own, without a name for them:

<!-- high -->

```isimud
person = ("Ana", 30)
println(person)
println(person[0])

name, age = person
println("{name} is {age}")
```

```output
("Ana", 30)
Ana
Ana is 30
```

<!-- medium -->

```isimud
levelDefine: medium
import std.string

fn main() {
    let person = ("Ana", 30)
    println(person)
    println(person[0])

    let (name, age) = person
    println("{name} is {age}")
}
```

```output
("Ana", 30)
Ana
Ana is 30
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    let point: (i32, f64) = (3, 0.5)
    println(point)
    println(point[0])

    let (x: i32, y: f64) = point
    println("{x} and {y}")
}
```

```output
(3, 0.5)
3
3 and 0.5
```

<!-- all -->

The number in the brackets has to be written in the code, as each position has its own type. For more than two or three values, a [struct](structs.md) is easier to read, since its fields have names.

## Several results

A function can give more than one value:

<!-- high -->

```isimud
fn smallest_and_largest(items: list[int]):
    return min(items), max(items)

low, high = smallest_and_largest([4, 9, 2])
println("from {low} to {high}")
```

```output
from 2 to 9
```

<!-- medium -->

```isimud
levelDefine: medium

fn (int, int) divide(a: int, b: int) {
    return (a / b, a % b)
}

fn main() {
    let (times, rest) = divide(17, 5)
    println("{times} times, and {rest} left")
}
```

```output
3 times, and 2 left
```

<!-- low -->

```isimud
levelDefine: low

fn (i32, i32) divide(a: i32, b: i32) {
    return (a / b, a % b)
}

fn main() {
    let (times: i32, rest: i32) = divide(17, 5)
    println("{times} times, and {rest} left")
}
```

```output
3 times, and 2 left
```

<!-- all -->

The type of a tuple is written like the tuple: `(int, string)`.

<!-- high -->

## Several variables at once

The same works without a function. All values are found before any variable changes, so two variables can trade places:

```isimud
a, b = 1, 2
a, b = b, a
println(a, b)
```

```output
2 1
```

<!-- all -->

## In lists

Tuples are compared by their first value, then by the next one if those are equal. So a list of them can be sorted:

<!-- high -->

```isimud
scores = [(7, "Leo"), (9, "Ana"), (7, "Bia")]
scores.sort()
for points, name in scores:
    println("{name}: {points}")
```

```output
Bia: 7
Leo: 7
Ana: 9
```

<!-- medium -->

```isimud
levelDefine: medium
import std.string

fn main() {
    var scores = [(7, "Leo"), (9, "Ana"), (7, "Bia")]
    scores.sort()
    for (points, name) in scores {
        println("{name}: {points}")
    }
}
```

```output
Bia: 7
Leo: 7
Ana: 9
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    var points: list[(i32, i32)] = [(2, 1), (1, 9), (1, 3)]
    points.sort()
    for (x, y) in points {
        println("{x}, {y}")
    }
}
```

```output
1, 3
1, 9
2, 1
```

<!-- all -->

## As keys

Tuples of whole numbers, `bool` and `string` can be the keys of a [map](maps.md), as for the places of a board:

<!-- high -->

```isimud
board = {(0, 0): "X", (1, 1): "O"}
row, column = 1, 1
if (row, column) in board:
    println(board[(row, column)])
```

```output
O
```

<!-- medium -->

```isimud
levelDefine: medium
import std.string

fn main() {
    let board = {(0, 0): "X", (1, 1): "O"}
    println(board[(1, 1)])
    println(board.contains((0, 1)))
}
```

```output
O
false
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    let heights: map[(i32, i32), i32] = {(0, 0): 5, (1, 1): 8}
    println(heights[(1, 1)])
    println(heights.contains((0, 1)))
}
```

```output
8
false
```

<!-- all -->

The parentheses are needed: `board[(1, 1)]`.
