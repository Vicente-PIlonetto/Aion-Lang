# Install

AION has no packaged release yet, so you build the compiler from its source. That takes one command once the tools below are installed.

## What you need

- [Rust](https://rustup.rs) 1.85 or newer, to build the compiler.
- [clang](https://clang.llvm.org), which the compiler uses to produce the executable. Version 23 is tested. Versions from 15 on should work, but are not tested.

| System | State |
| --- | --- |
| Linux on x86_64 | Tested on every change, and required to pass |
| macOS on Apple silicon | Tested on every change |
| Windows | Tested on every change |
| Anything else | Untested |

## Build the compiler

```bash
git clone https://github.com/Vicente-PIlonetto/Aion-Lang.git
cd Aion-Lang
cargo build --release
```

The compiler is now at `target/release/aion`. Check that it works:

```bash
target/release/aion run examples/hello.aion
```

You should see `Hello, AION!`.

## Use it from any folder

Add `target/release` to your `PATH`, or copy the `aion` file into a folder that is already there. The rest of these pages assume you can type `aion`.

If clang has another name or place on your system, set `AION_CLANG`:

```bash
AION_CLANG=clang-23 aion run hello.aion
```

Next, [write a first program](first-program.md).
