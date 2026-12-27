<p align="center">
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="docs/images/banner-light.svg">
    <img src="docs/images/banner-dark.svg" alt="AION Lang. One language. Every level." width="100%">
  </picture>
</p>

<p align="center">
  <b>A compiled, general-purpose language meant to reach from applications down to kernels.</b><br>
  Early days: version 0.9.0 compiles small programs to native executables.
</p>

<p align="center">
  <a href="https://github.com/Vicente-PIlonetto/Aion-Lang/actions/workflows/ci.yml"><img alt="CI status" src="https://img.shields.io/github/actions/workflow/status/Vicente-PIlonetto/Aion-Lang/ci.yml?branch=main&style=flat-square&label=CI&labelColor=10141c"></a>
  <img alt="Version 0.9.0" src="https://img.shields.io/badge/version-0.9.0-8bbcea?style=flat-square&labelColor=10141c">
  <img alt="Written in Rust 1.85 or newer" src="https://img.shields.io/badge/Rust-1.85+-8bbcea?style=flat-square&labelColor=10141c&logo=rust&logoColor=f1f5f9">
  <img alt="LLVM backend" src="https://img.shields.io/badge/backend-LLVM-8bbcea?style=flat-square&labelColor=10141c&logo=llvm&logoColor=f1f5f9">
  <a href="#license"><img alt="License: MIT or Apache-2.0" src="https://img.shields.io/badge/license-MIT%20or%20Apache--2.0-8bbcea?style=flat-square&labelColor=10141c"></a>
</p>

<p align="center">
  <a href="https://vicente-pilonetto.github.io/Aion-Lang/">Documentation</a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="#what-works-today">What works</a> ·
  <a href="#how-it-compiles">How it compiles</a> ·
  <a href="docs/roadmap.md">Roadmap</a> ·
  <a href="assets/branding/BRANDING.md">Branding</a> ·
  <a href="CONTRIBUTING.md">Contributing</a>
</p>

```python
# Counts and prints the primes up to 30.
count = 0
for n in 2..=30:
    if is_prime(n):
        println(n)
        count += 1
println(count)

fn is_prime(n):
    divisor = 2
    while divisor * divisor <= n:
        if n % divisor == 0:
            return false
        divisor += 1
    return n > 1
```

Files can also start with `levelDefine: medium`, for braces and `let` or `var`, or `levelDefine: low`, where
every `let` and `var` has its type written. Files of [different levels](https://vicente-pilonetto.github.io/Aion-Lang/levels.html)
work together in one program.

## Quick start

You need clang 18 or newer. On Linux and macOS, this gets the newest release and adds `aion` to your `PATH`:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://raw.githubusercontent.com/Vicente-PIlonetto/Aion-Lang/main/install.sh | sh
```

On Windows, download and open
[aion-setup.exe](https://github.com/Vicente-PIlonetto/Aion-Lang/releases/latest/download/aion-setup.exe). The
[install page](https://vicente-pilonetto.github.io/Aion-Lang/install.html) covers each system, building from the source,
updating and removing. Then, in a new terminal and in a copy of this repository:

```bash
aion run examples/high/primes.aion     # compile and run
aion build examples/hello.aion    # write build/hello
aion check examples/hello.aion    # only report errors
aion build --release examples/hello.aion    # optimized; --small for a small executable
aion test                         # run the tests of a project
aion fmt                          # format its files
aion add ../shapes                # use a package
aion add python.numpy             # use a package of Python, or of npm with javascript.lodash
aion convert main.aion --to low    # write a file at another level
aion debug examples/hello.aion    # stop at a line, with gdb
```

## Errors that show the problem

Every error names the file, line and column and underlines the code. The compiler
reports several mistakes in one go and suggests a fix when it knows one.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="docs/images/errors-light.svg">
    <img src="docs/images/errors-dark.svg" alt="Terminal running aion check: total is declared with let and cannot change, with the suggestion to use var, and operator + cannot be applied to int and bool" width="840">
  </picture>
</p>

Integer overflow, dividing an integer by zero, endless recursion and conversions that do not fit
stop the program with a location too, instead of giving a wrong result.

## What works today

| | Supported | Not yet |
| --- | --- | --- |
| **Functions** | Parameters with defaults and names, results, recursion, functions as values | |
| **Types** | `int`, `i8` to `u128`, `float`, `f32`, `decimal`, `bool`, `char`, `string`, structs, enums, classes, interfaces, tuples, lists, maps, generics, `any` | |
| **Operators** | `+ - * / % **`, bits, comparisons, `&& \|\| !`, joining and interpolating strings, slices of lists, `==` on any type | |
| **Statements** | `let`, `var`, assignment, `return`, `if`, `while`, `loop`, `for` over ranges, lists and maps, `match`, `try` with types of errors and `finally` | |
| **Modules** | One per file, `import`, `public` functions and types, packages from folders and Git | A registry of packages |
| **Library** | `print`, `println`, `std.io` for the keyboard and files, `std.string` for text, `std.env`, `std.math`, `std.time`, `std.random`, `std.os` with `std.os.linux` and `std.os.windows`, `std.path`, `std.process`, modules of Python with `import python.name`, and of JavaScript and TypeScript with `import javascript.name`, `std.net` for TCP and TLS, `std.http`, `std.db` for SQLite, Firebird, PostgreSQL and MySQL, `std.vytra` for programs with windows on Linux | Encrypted servers and UDP |
| **Memory at the low level** | Pointers, arrays, views, owners and loans that the compiler checks | |
| **Threads** | `async`, `await`, `Shared`, `Channel` | Waiting for many connections at once |
| **Platforms** | x86_64 Linux; macOS and Windows in CI | Everything else is untested |

The compiler rejects what is missing with an error. `aion build --release` optimizes the
executable, and [benchmarks](benchmarks/README.md) compare it with other languages.

## How it compiles

```mermaid
flowchart LR
  A["source"] --> B["lexer"] --> C["parser"] --> D["type checker"] --> E["LLVM IR"] --> F["clang"] --> G["native executable"]
```

The compiler is a Cargo workspace with no external crates and no `unsafe` code.

| Document | Contents |
| --- | --- |
| [Language guide](https://vicente-pilonetto.github.io/Aion-Lang/) | How to write AION, with tested examples |
| [Practice](https://vicente-pilonetto.github.io/Aion-Lang/practice-basics-high.html) | Activities to learn it, with solutions |
| [Examples](examples) | Programs to read and change |
| [Architecture](docs/architecture.md) | The stages and the decisions behind them |
| [Grammar](docs/grammar/aion.ebnf) | The formal syntax |
| [Roadmap](docs/roadmap.md) | From 0.1 to the first stable version and beyond |
| [Changelog](CHANGELOG.md) | What changed |

## License

Your choice of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE). Unless you say
otherwise, any [contribution](CONTRIBUTING.md) you submit is licensed the same way.

---

<p align="center">
  <sub>Made by <b>Vicente Pilonetto</b> · Images styled with <a href="https://github.com/Vicente-PIlonetto/VytraUI">Vytra UI</a></sub>
</p>
