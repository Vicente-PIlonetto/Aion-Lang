# Values of any type

A variable of the type `any` can hold a value of every type, and another one later:

<!-- high -->

```isimud
box: any = 42
println(box)
box = "text"
println(box)
mixed: list[any] = [1, "two", 3.5, [4]]
println(mixed)
```

```output
42
text
[1, "two", 3.5, [4]]
```

<!-- medium -->

```isimud
levelDefine: medium
import std.string

fn main() {
    var box: any = 42
    println(box)
    box = "text"
    println(box)
    let mixed: list[any] = [1, "two", 3.5]
    println(mixed)
}
```

```output
42
text
[1, "two", 3.5]
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    let first: i32 = 42
    var box: any = first
    println(box)
    box = true
    println(box)
}
```

```output
42
true
```

<!-- all -->

## Find out what is inside

Little can be done with an `any` before its type is known, as the compiler cannot check it. A `match` finds the type and gives the value a name:

<!-- high -->

```isimud
fn describe(value: any) -> string:
    match value:
        int as n: return "the number {n}, and {n + 1} comes next"
        string as text: return "a text with {len(text)} letters"
        else: return "something else"

println(describe(7))
println(describe("hello"))
println(describe([1, 2]))
```

```output
the number 7, and 8 comes next
a text with 5 letters
something else
```

<!-- medium -->

```isimud
levelDefine: medium
import std.string

fn string describe(value: any) {
    match value {
        int as n => return "the number {n}, and {n + 1} comes next"
        string as text => return "a text with {len(text)} letters"
        else => return "something else"
    }
}

fn main() {
    println(describe(7))
    println(describe("hello"))
    println(describe([1, 2]))
}
```

```output
the number 7, and 8 comes next
a text with 5 letters
something else
```

<!-- low -->

```isimud
levelDefine: low

fn i32 double(value: any) {
    match value {
        i32 as n => return n * 2
        bool as flag => return 2 if flag else 0
        else => return -1
    }
}

fn main() {
    let number: i32 = 21
    println(double(number))
    println(double(true))
    println(double(0.5))
}
```

```output
42
2
-1
```

<!-- all -->

A `match` on an `any` needs an `else`, since there is always another type.

## Prefer something else where you can

With `any`, a mistake shows only when the program runs. Most of the time, there is a type that says more:

- [`T` in brackets](generics.md), if it can be any type but stays the same.
- An [interface](interfaces.md), if all have some methods.
- An [enum](enums.md), if you know all the cases.
