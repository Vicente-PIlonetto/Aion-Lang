# Benchmarks

The same small programs in AION, C, Rust, Go and Python. `run.py` compiles them, runs each several times, and
checks that all print the same:

```bash
cargo build --release
python3 benchmarks/run.py
```

It writes the processor, the system and the versions above the numbers. Languages that are not installed are left
out. CI runs `run.py --check`, which fails if AION takes much longer than Rust on the same machine
(`limits.json`).

| | What it does |
| --- | --- |
| fib | Calls a function that calls itself, 30 million times |
| sieve | Finds prime numbers in a list of `bool` |
| matrix | Multiplies matrices of `float` |
| nbody | Moves planets, with structs of `float` in a list |
| sort | Sorts 500,000 numbers with a heap sort written in the language |
| maps | Counts a million numbers in a map |
| text | Joins, splits and counts 300,000 words |
| trees | Makes and frees trees of objects |
| threads | Finds prime numbers in several threads |

## Results

Measured on 2026-12-23. Each number is the median of 7 runs.

| | |
| --- | --- |
| Processor | 11th Gen Intel(R) Core(TM) i5-11320H @ 3.20GHz, 8 threads |
| System | Linux 7.3.4-arch1-2 |
| Compilers | clang version 23.1.7; rustc 1.85.0 (4d91de4e4 2025-02-17); go version go1.27.5-X:nodwarf5 linux/amd64; Python 3.15.2 |
| Options | `aion build --release`, `clang -O2`, `rustc -O`, `go build` |

Time in milliseconds, with the start of the program:

| | AION high | AION low | C | Rust | Go | Python |
| --- | --- | --- | --- | --- | --- | --- |
| fib | 42 | 42 | 22 | 25 | 47 | 1190 |
| sieve | 21 | 15 | 16 | 16 | 15 | 623 |
| matrix | 10 | 8 | 8 | 20 | 15 | 490 |
| nbody | 46 | 33 | 28 | 33 | 34 | 2896 |
| sort | 50 | 49 | 37 | 56 | 58 | 2107 |
| maps | 49 | 49 |  | 23 | 32 | 599 |
| text | 52 |  |  | 37 | 41 | 153 |
| trees | 47 |  | 39 | 54 | 25 | 377 |
| threads | 9 |  |  | 9 | 13 |  |

Most memory in MB:

| | AION high | AION low | C | Rust | Go | Python |
| --- | --- | --- | --- | --- | --- | --- |
| fib | 2.3 | 2.3 | 2.3 | 2.4 | 1.9 | 9.9 |
| sieve | 6.9 | 6.9 | 6.9 | 7.1 | 7.2 | 48.0 |
| matrix | 3.6 | 3.1 | 3.3 | 3.4 | 4.5 | 14.6 |
| nbody | 2.4 | 2.4 | 2.3 | 2.4 | 1.9 | 10.2 |
| sort | 6.2 | 6.1 | 6.1 | 6.2 | 17.5 | 29.3 |
| maps | 10.4 | 10.4 |  | 8.9 | 8.3 | 30.4 |
| text | 36.8 |  |  | 21.3 | 24.0 | 48.4 |
| trees | 7.4 |  | 4.3 | 5.3 | 7.7 | 13.0 |
| threads | 2.9 |  |  | 2.9 | 2.2 |  |

Compiling, with the runtime of AION already compiled once:

| | Milliseconds | Size in KB |
| --- | --- | --- |
| AION | 55 to 273 | 16 to 28 |
| AION, without `--release` | 43 to 82 | 22 to 43 |
| C | 51 to 93 | 16 to 16 |
| Rust | 112 to 335 | 3882 to 3925 |
| Go | 88 to 264 | 2351 to 2372 |

The high level in milliseconds: before any of this work, with it but without `--release`, with the first version
of `--release` (ADR 0050), and with what ADR 0051 added:

| | Before | Without `--release` | First `--release` | Now |
| --- | --- | --- | --- | --- |
| fib | 69 | 73 | 40 | 42 |
| sieve | 84 | 54 | 28 | 21 |
| matrix | 42 | 41 | 9 | 10 |
| nbody | 308 | 331 | 45 | 46 |
| sort | over 60,000 | 202 | 55 | 50 |
| maps | 375 | 199 | 68 | 49 |
| text | 168 | 111 | 53 | 52 |
| trees | 135 | 113 | 74 | 47 |
| threads | 17 | 17 | 9 | 9 |

## What they do not say

- Programs this small do not tell how a large one behaves.
- The computer was also doing other things, so differences of a few percent mean nothing.
- The programs are written alike, not as each language does it fastest. Rust and AION check indexes. AION also
  checks every overflow of integers, which none of the others does with these options.
- AION is slowest next to Rust where it looks for keys in maps, and where it calls functions that do little, as
  each call checks that there is stack left.
