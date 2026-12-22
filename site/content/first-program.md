# A first program

Create a file called `hello.aion`:

```aion
println("Hello, AION!")
```

```output
Hello, AION!
```

Run it:

```bash
aion run hello.aion
```

The statements of a file run from top to bottom. `println` writes one value and ends the line. `print` does the same without ending it.

## Something with more to it

This program counts the primes up to 30:

```aion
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

A few things to notice:

- A line that ends with `:` starts a block, and the lines of the block have more indentation.
- `count = 0` creates a variable. No declaration is needed.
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
