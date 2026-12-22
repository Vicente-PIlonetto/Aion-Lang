<p align="center">
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="docs/images/banner-light.svg">
    <img src="docs/images/banner-dark.svg" alt="AION Lang. One language. Every level." width="100%">
  </picture>
</p>

<p align="center">
  <b>A compiled, general-purpose language meant to reach from applications down to kernels.</b><br>
  Early days: version 0.1.0-dev compiles small programs to native executables.
</p>

<p align="center">
  <a href="https://github.com/Vicente-PIlonetto/Aion-Lang/actions/workflows/ci.yml"><img alt="CI status" src="https://img.shields.io/github/actions/workflow/status/Vicente-PIlonetto/Aion-Lang/ci.yml?branch=main&style=flat-square&label=CI&labelColor=10141c&color=8bbcea"></a>
  <img alt="Version 0.1.0-dev" src="https://img.shields.io/badge/version-0.1.0--dev-8bbcea?style=flat-square&labelColor=10141c">
  <img alt="Written in Rust 1.85 or newer" src="https://img.shields.io/badge/Rust-1.85+-8bbcea?style=flat-square&labelColor=10141c&logo=rust&logoColor=f1f5f9">
  <img alt="LLVM backend" src="https://img.shields.io/badge/backend-LLVM-8bbcea?style=flat-square&labelColor=10141c&logo=llvm&logoColor=f1f5f9">
  <a href="#license"><img alt="License: MIT or Apache-2.0" src="https://img.shields.io/badge/license-MIT%20or%20Apache--2.0-8bbcea?style=flat-square&labelColor=10141c"></a>
</p>

<p align="center">
  <a href="#quick-start">Quick start</a> ·
  <a href="#what-works-today">What works</a> ·
  <a href="#how-it-compiles">How it compiles</a> ·
  <a href="ROADMAP.md">Roadmap</a> ·
  <a href="AGENTS.md">Contributing</a>
</p>

```rust
namespace examples.hello

fn main() {
    print("Hello, AION!")
}
```

## Quick start

You need Rust 1.85 and clang (15 or newer expected, 23 tested).

```bash
git clone https://github.com/Vicente-PIlonetto/Aion-Lang.git
cd Aion-Lang
cargo build --release

target/release/aion run examples/hello.aion      # compile and run
target/release/aion build examples/hello.aion    # write build/hello
target/release/aion check examples/hello.aion    # only report errors
```

## Errors that show the problem

Every error names the file, line and column and underlines the code. The compiler
reports several mistakes in one go.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="docs/images/errors-light.svg">
    <img src="docs/images/errors-dark.svg" alt="Terminal running aion check: unknown function prnt at line 3, and operator + cannot be applied to int and bool at line 4" width="840">
  </picture>
</p>

Overflow and division by zero stop the program with a location too, instead of
giving a wrong result.

## What works today

| | Supported | Not yet |
| --- | --- | --- |
| **Functions** | Declaring and calling them | Parameters and results |
| **Types** | `int` (64-bit), `bool`, string literals | Floating point, structs, classes, generics |
| **Operators** | `+ - * / %`, comparisons, `&& \|\| !` | Anything on strings |
| **Statements** | Calls and expressions | Variables, `if`, loops |
| **Output** | `print` for one value | Files, input, formatting |
| **Platforms** | x86_64 Linux | Everything else is untested |

The compiler rejects what is missing with an error. Two more limits to know about:
endless recursion crashes the program, and executables are built without optimization
or debug information.

## How it compiles

```mermaid
flowchart LR
  A["source"] --> B["lexer"] --> C["parser"] --> D["type checker"] --> E["LLVM IR"] --> F["clang"] --> G["native executable"]
```

The compiler is a Cargo workspace with no external crates and no `unsafe` code.

| Document | Contents |
| --- | --- |
| [Architecture](ARCHITECTURE.md) | The stages and the decisions behind them |
| [Grammar](docs/grammar/aion-v0.1.ebnf) | The formal syntax |
| [Roadmap](ROADMAP.md) | From 0.1 to self-hosting |
| [Changelog](CHANGELOG.md) | What changed |

## License

Your choice of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE). Unless you say
otherwise, any contribution you submit is licensed the same way.

---

<p align="center">
  <sub>Made by <b>Vicente Pilonetto</b> · Images styled with <a href="https://github.com/Vicente-PIlonetto/VytraUI">Vytra UI</a></sub>
</p>
