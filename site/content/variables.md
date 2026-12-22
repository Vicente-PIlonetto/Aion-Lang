# Variables

`let` declares a variable that cannot change. `var` declares one that can.

```aion body
let name = "Ana"
var score = 10
score = score + 5
score *= 2
print("{name} has {score} points")
```

```output
Ana has 30 points
```

Every variable needs a value from the start, so none is ever read before it has one. Changing a `let` is an error, and the message says what to do:

```aion error
fn main() {
    let score = 10
    score = 20
}
```

```output
error: `score` is declared with `let` and cannot change
 --> main.aion:3:5
  |
3 |     score = 20
  |     ^^^^^
  = help: declare it with `var` instead
```

## Types

The compiler works out the type from the value. You can also write it:

```aion body
let age: u8 = 42
let height: float = 1.7
let is_member: bool = true
let city = "Curitiba"
print("{age}, {height}, {is_member}, {city}")
```

```output
42, 1.7, true, Curitiba
```

| Type | Holds |
| --- | --- |
| `int`, `uint` | Whole numbers of 64 bits, with and without a sign |
| `i8` to `i64`, `u8` to `u64` | Whole numbers of a given size |
| `float` | Numbers with a fraction, of 64 bits |
| `bool` | `true` or `false` |
| `string` | Text |

You can add your own types with [structs](structs.md) and [enums](enums.md).

## Where a name is visible

A variable lives until the end of the block, between `{` and `}`, that declares it. A name that is visible cannot be declared again, which avoids mixing up two variables:

```aion error
fn main() {
    let total = 1
    if total == 1 {
        let total = 2
        print(total)
    }
}
```

```output
error: `total` is already declared
 --> main.aion:4:13
  |
4 |         let total = 2
  |             ^^^^^
```

Blocks that are not inside each other can use the same name.
