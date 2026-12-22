# Syntax at a glance

The whole language as it works today, on one page. The [grammar](grammar.md) has every detail.

## Declarations

```aion
struct Point { x: int, y: int }

enum Move { Stay, By(offset: Point) }

fn apply(p: Point, move_by: Move) -> Point {
    match move_by {
        Stay => return p
        By(offset) => return add(p, offset)
    }
}

fn add(a: Point, b: Point) -> Point {
    return Point(x: a.x + b.x, y: a.y + b.y)
}

fn main() {
    let fixed = 1
    var changing: u8 = 2
    changing += 1
    let p = apply(Point(x: fixed, y: 2), Move.By(Point(x: 3, y: 4)))
    print("{p.x} {p.y} {changing}")
}
```

```output
4 6 3
```

## Operators

From the one that binds tightest to the loosest:

| Operators | Meaning |
| --- | --- |
| `a.b`, `f(x)` | Field, call |
| `-a`, `!a` | Negative, not |
| `*`, `/`, `%` | Multiply, divide, remainder |
| `+`, `-` | Add or join strings, subtract |
| `==`, `!=`, `<`, `<=`, `>`, `>=` | Compare. They cannot be chained |
| `&&` | And |
| `\|\|` | Or |

`=`, `+=`, `-=`, `*=`, `/=` and `%=` are statements, so they cannot be used inside an expression.

## Lines

A line break ends a statement once it is complete. To continue on the next line, end the line with an operator or stay inside parentheses:

```aion body
let total = 1 +
    2
let more = (total
    + 10)
print(more)
```

```output
13
```

A `;` can separate statements on one line.

## Comments

```aion body
// To the end of the line.
/* Over several lines,
   /* even nested. */ */
print("done")
```

```output
done
```

## Names

Names use letters of any alphabet, digits and `_`, and cannot start with a digit. Some words are reserved for features to come, such as `class`, `trait` and `async`. Using one is an error today.
