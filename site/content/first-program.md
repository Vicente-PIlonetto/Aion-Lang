# A first program

Create a file called `hello.aion`:

```aion
fn main() {
    print("Hello, AION!")
}
```

```output
Hello, AION!
```

Run it:

```bash
aion run hello.aion
```

Every program starts in `main`. `print` writes one value and ends the line. Statements end with the line, so semicolons are optional.

## Something with more to it

This program counts the primes up to 30:

```aion
fn main() {
    var count = 0
    for n in 2..=30 {
        if is_prime(n) {
            count += 1
        }
    }
    print("Found {count} primes")
}

fn is_prime(n: int) -> bool {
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

A few things to notice:

- `let` declares a variable that stays the same, and `var` one that can change.
- `2..=30` includes 30. Written `2..30`, it would stop at 29.
- `"Found {count} primes"` puts a value inside a string.
- `is_prime` can be used before the line that declares it.

## Keep the executable

`aion run` compiles and runs in one go. To keep the result, build it:

```bash
aion build hello.aion
./build/hello
```

The file in `build` is a native executable. It runs without AION installed.
