# Syntax at a glance

The language as it works today, on one page, written at the high level. [Levels](levels.md) shows how the others differ. The [grammar](grammar.md) has every detail.

## Declarations

```aion
struct Point:
    x: int
    y: int

enum Move:
    Stay
    By(offset: Point)

fn apply(p: Point, move_by: Move) -> Point:
    match move_by:
        Stay: return p
        By(offset): return add(p, offset)

fn add(a: Point, b: Point) -> Point:
    return Point(x: a.x + b.x, y: a.y + b.y)

fixed = 1
changing: u8 = 2
changing += 1
p = apply(Point(x: fixed, y: 2), Move.By(Point(x: 3, y: 4)))
print("{p.x} {p.y} {changing}")
```

```output
4 6 3
```

## Operators

From the one that binds tightest to the loosest:

| Operators | Meaning |
| --- | --- |
| `a.b`, `f(x)` | Field, call |
| `-a` | Negative |
| `*`, `/`, `%` | Multiply, divide, remainder |
| `+`, `-` | Add or join strings, subtract |
| `==`, `!=`, `<`, `<=`, `>`, `>=` | Compare. They cannot be chained |
| `not` | Not |
| `and` | And |
| `or` | Or |

`=`, `+=`, `-=`, `*=`, `/=` and `%=` are statements, so they cannot be used inside an expression.

## Lines and blocks

A block follows a `:`. Its lines have more indentation than the line that starts it, in spaces or tabs, and all the same. A block of simple statements can also stay on the same line. `pass` does nothing, for a block that would be empty.

```aion
for i in 0..3:
    if i == 1: continue
    print(i)
```

```output
0
2
```

A line break ends a statement. To continue on the next line, stay inside parentheses:

```aion
total = (1 +
    2)
print(total); print("done")
```

```output
3
done
```

As shown, a `;` separates statements on one line.

## Comments

A comment goes from `#` to the end of the line.

## Names

Names use letters of any alphabet, digits and `_`, and cannot start with a digit. `snake_case`, `camelCase` and `PascalCase` all work for every name. These pages use `snake_case` for variables and functions, and `PascalCase` for types. Some words are reserved for features to come, such as `class`, `trait` and `async`. Using one is an error today.
