# AION Lang

*One language. Every level.*

AION aims to be a compiled, general-purpose language that reaches from
applications down to kernels. It is at the very beginning: version 0.1.0-dev
compiles expressions and calls between simple functions to native executables.

```
namespace examples.hello

fn main() {
    print("Hello, AION!")
}
```

## Try it

You need Rust 1.85 and clang (15 or newer expected, 23 tested).

    cargo build --release
    target/release/aion run examples/hello.aion
    target/release/aion build examples/hello.aion    # writes build/hello

## What works today

- Functions without parameters or results, which can call each other.
- `int` (64-bit), `bool` and string literals.
- `+ - * / %`, comparisons, `&& || !`, with overflow and division checks.
- `print` for one `int`, `bool` or string.
- The commands `build`, `run` and `check`.

## What does not

Everything else in the [roadmap](ROADMAP.md), including variables, parameters,
return values, control flow, imports, floating point, and all operations on strings
except printing. The compiler rejects these with an error.

- Tested only on x86_64 Linux.
- Endless recursion overflows the stack and crashes the program.
- Executables are built without optimization or debug information.

## Documentation

- [Grammar](docs/grammar/aion-v0.1.ebnf)
- [Architecture](ARCHITECTURE.md)
- [Working on the compiler](AGENTS.md)
