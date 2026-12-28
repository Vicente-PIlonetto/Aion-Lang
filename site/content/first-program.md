# A first program

Create a file called `hello.imud`:

<!-- high -->

```isimud
println("Hello, Isimud!")
```

```output
Hello, Isimud!
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    println("Hello, Isimud!")
}
```

```output
Hello, Isimud!
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    println("Hello, Isimud!")
}
```

```output
Hello, Isimud!
```

<!-- all -->

Run it:

```bash
isimud run hello.imud
```

For something larger, `isimud new` makes a folder with all that a [project](command-line.md#projects) needs.

<!-- high -->

The statements of a file run from top to bottom. `println` writes one value and ends the line. `print` does the same without ending it.

<!-- medium low -->

The first line chooses the [level](levels.md) of the file. The program starts in `main`, and everything else goes inside functions too. `println` writes one value and ends the line. `print` does the same without ending it.

<!-- all -->

## Something with more to it

This program counts the primes up to 30:

<!-- high -->

```isimud
count = 0
for n in 2..=30:
    if is_prime(n):
        count += 1
println("Found {count} primes")

fn is_prime(n: int) -> bool:
    divisor = 2
    while divisor * divisor <= n:
        if n % divisor == 0:
            return false
        divisor += 1
    return n > 1
```

```output
Found 10 primes
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    var count = 0
    for n in 2..=30 {
        if is_prime(n) {
            count += 1
        }
    }
    println("Found {count} primes")
}

fn bool is_prime(n: int) {
    var divisor = 2
    while divisor * divisor <= n {
        if n % divisor == 0 {
            return false
        }
        divisor += 1
    }
    return n > 1
}
```

```output
Found 10 primes
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    var count: i32 = 0
    for n in 2..=30 {
        if is_prime(n) {
            count += 1
        }
    }
    println("Found {count} primes")
}

fn bool is_prime(n: i32) {
    var divisor: i32 = 2
    while divisor * divisor <= n {
        if n % divisor == 0 {
            return false
        }
        divisor += 1
    }
    return n > 1
}
```

```output
Found 10 primes
```

<!-- all -->

A few things to notice:

<!-- high -->

- A line that ends with `:` starts a block, and the lines of the block have more indentation.
- `count = 0` creates a variable. No declaration is needed.

<!-- medium low -->

- A block goes between `{` and `}`. The indentation is only for whoever reads it.

<!-- medium -->

- `var` declares a variable that can change, and `let` one that cannot.

<!-- low -->

- `var` declares a variable that can change, and `let` one that cannot. Both have their type written.
- `i32` is a whole number of 32 bits. Numbers at this level always say their size.

<!-- medium -->

- Parameters have their type after the name, as variables do, and functions before it: `fn bool is_prime(n: int)`.

<!-- low -->

- Parameters have their type after the name, as variables do, and functions before it: `fn bool is_prime(n: i32)`.

<!-- all -->

- `2..=30` includes 30. Written `2..30`, it would stop at 29.
- `"Found {count} primes"` puts a value inside a string.
- `is_prime` can be used before the line that declares it.

## Keep the executable

`isimud run` compiles and runs in one go. To keep the result, build it:

```bash
isimud build hello.imud
./build/hello
```

The file in `build` is a native executable. It runs without Isimud installed.

After the first pages about the language, try the [activities](practice-basics.md), or read some [whole programs](examples.md).
