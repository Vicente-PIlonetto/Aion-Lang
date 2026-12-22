# Functions

A function lists its parameters with their types, and the type of its result after `->`:

```aion
fn main() {
    print(area(6, 7))
    greet("Ana")
}

fn area(width: int, height: int) -> int {
    return width * height
}

fn greet(name: string) {
    print("Hello, {name}!")
}
```

```output
42
Hello, Ana!
```

Without `->`, a function returns nothing. The order of the functions in a file does not matter.

## Every path must return

A function with a result has to return one whichever way it runs. The compiler checks that:

```aion error
fn main() {
    print(sign(5))
}

fn sign(n: int) -> int {
    if n > 0 {
        return 1
    } else if n < 0 {
        return -1
    }
}
```

```output
error: function `sign` can end without returning `int`
  --> main.aion:11:1
   |
11 | }
   | ^
```

## Parameters do not change

A function cannot assign to its parameters. Copy one into a `var` when you need to change it:

```aion
fn main() {
    print(digits(2026))
}

fn digits(n: int) -> int {
    var rest = n
    var count = 1
    while rest >= 10 {
        rest /= 10
        count += 1
    }
    return count
}
```

```output
4
```

## Recursion

A function can call itself. If it never stops, the program ends with a clear message instead of a crash:

```aion panic
fn main() {
    print(endless(1))
}

fn endless(n: int) -> int {
    return endless(n) + 1
}
```

```output
panic: stack overflow in `endless` at main.aion:5:4
```
