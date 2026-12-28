# Syntax of the high level

The way to write most programs, and what a file uses if it does not say otherwise. It is close to Python. Compare it with the [medium](syntax-medium.md) and [low](syntax-low.md) levels.

## A whole program

```isimud
levelDefine: high

fn average(a: float, b: float, c: float):
    return (a + b + c) / 3

final_grade = average(10, 8, 6)
println("The final grade is {final_grade}")
```

```output
The final grade is 8.0
```

- Statements outside functions run from top to bottom. No `main` is needed.
- Functions read the variables outside them, and write `global` before they [give them another value](variables.md#outside-functions).
- Variables are created by assigning to them, and the type of a result is found from its `return`.
- A parameter with a type takes only that type. [Without one](functions.md), it takes any that works.
- `println` writes a value and ends the line, and `print` leaves it open. `{ }` inside a string shows a value.

## Variables

```isimud
count = 1
count += 1
small: u8 = 200
println("{count} {small}")
```

```output
2 200
```

A variable keeps its first type. Write the type after `:` to choose another one.

## Conditions and loops

```isimud
for n in 1..=4:
    if n == 1:
        println("one")
    elif n == 2 or n == 3:
        println("some")
    else:
        println("many")

left = 2
while left > 0:
    left -= 1

loop:
    left += 1
    if not left < 3: break
println(left)
```

```output
one
some
some
many
3
```

`1..=4` includes the 4, and `1..4` does not. `continue` goes on with the next round.

## Constants and choices

```isimud
const LIMIT = square(3)

const fn square(n: int) -> int:
    return n * n

switch LIMIT:
    case 0: println("nothing")
    case 1..=8: println("little")
    default: println("enough")

n = 0
do:
    n += 1
while n < 5

size = match n:
    1..5: "small"
    else: "large"
println(size)

search: for a in 1..10:
    for b in 1..10:
        if a * b == 42:
            println(a, b)
            break search
```

```output
enough
large
6 7
```

The value of a [constant](constants.md) is found while compiling. A `case` never goes on with the next one.

## Your own types

```isimud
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

p = apply(Point(x: 1, y: 2), Move.By(Point(x: 3, y: 4)))
println("{p.x} {p.y}")
```

```output
4 6
```

## Classes, interfaces and types in brackets

```isimud
interface Shape:
    fn area(self) -> float

class Square(Shape):
    private side: float
    fn init(self, side: float): self.side = side
    fn area(self) -> float: return self.side ** 2
    fn grow(self, by: float): self.side += by

fn first[T](items: list[T]) -> T: return items[0]

square = Square(2)
square.grow(1)
println(square.area(), first(["a", "b"]))
```

```output
9.0 a
```

[Classes](classes.md), [Extend a class](inheritance.md), [Interfaces](interfaces.md) and [Types that take types](generics.md) explain them.

## Lists

```isimud
items = [1, 2]
items.append(3)
items[0] = 10
println(items.pop())
items.insert(0, 7)
items.sort()
println("{items[1:]} {items.contains(7)}")
for item in items: println(item)
empty: list[int] = []
println(len(empty))
```

```output
3
[7, 10] true
2
7
10
0
```

## Maps

```isimud
ages = {"ana": 30}
ages["bia"] = 25
ages["ana"] += 1
println("{ages} {len(ages)}")
println("{ages.get("caio", 0)} {ages.contains("caio")}")
for name in ages: println(name)
empty: map[string, int] = {}
```

```output
{"ana": 31, "bia": 25} 2
0 false
ana
bia
```

## Errors

```isimud
try:
    println(half(10))
    println(half(7))
except error:
    println("Sorry: {error}")

fn half(n: int):
    if n % 2 != 0: raise "{n} is odd"
    return n // 2
```

```output
5
Sorry: 7 is odd
```

[Errors and panics](errors.md) explains them.

## Threads

```isimud
fn double(n): return n * 2

task = async double(21)
total = Shared(0)
lock n in total: n += await task
println(total.get())

words = Channel[string]()
words.send("one")
words.close()
for word in words: println(word)
```

```output
42
one
```

`async` runs a call in another thread, and `await` gives its result. [Threads](threads.md) says more.

## Operators

From the one that binds tightest to the loosest:

| Operators | Meaning |
| --- | --- |
| `a.b`, `a[i]`, `f(x)` | Field, element, call |
| `a ** b` | Power, from right to left: `2 ** 3 ** 2` is `2 ** 9` |
| `-a`, `~a` | Negative, all bits the other way |
| `*`, `/`, `//`, `%` | Multiply, divide, divide and round down, remainder |
| `+`, `-` | Add or join strings, subtract |
| `<<`, `>>` | Move the bits to the left or to the right |
| `&` | Bits that both have |
| `^` | Bits that only one has |
| `\|` | Bits that at least one has |
| `==`, `!=`, `<`, `<=`, `>`, `>=` | Compare numbers or strings, also in a chain such as `0 <= x < 10` |
| `in`, `not in` | Whether a list, a map or a text has something. They bind like the comparisons |
| `not` | Not |
| `and` | And |
| `or` | Or |
| `a if c else b` | `a` if `c` is true, otherwise `b` |

`=`, `+=`, `-=`, `*=`, `/=`, `//=`, `%=`, `&=`, `|=`, `^=`, `<<=` and `>>=` are statements, so they cannot be used inside an expression. The power goes first, so `-2 ** 2` is `-4`.

## Lines and blocks

A block follows a `:`. Its lines have more indentation than the line that starts it, in spaces or tabs, and all the same. A block of simple statements can also stay on the same line. `pass` does nothing, for a block that would be empty.

```isimud
for i in 0..3:
    if i == 1: continue
    println(i)
```

```output
0
2
```

A line break ends a statement. To continue on the next line, stay inside parentheses or brackets:

```isimud
total = (1 +
    2)
println(total); println("done")
```

```output
3
done
```

As shown, a `;` separates statements on one line.

## Comments

A comment goes from `#` to the end of the line.

## Names

Names use letters of any alphabet, digits and `_`, and cannot start with a digit. `snake_case`, `camelCase` and `PascalCase` all work for every name. These pages use `snake_case` for variables and functions, and `PascalCase` for types. Some words are reserved for features to come, such as `trait` and `macro`. Using one is an error today.
