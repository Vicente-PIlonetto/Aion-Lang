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
| fib | 40 | 37 | 21 | 22 | 40 | 1044 |
| sieve | 28 | 15 | 16 | 15 | 16 | 582 |
| matrix | 9 | 8 | 7 | 17 | 14 | 438 |
| nbody | 45 | 28 | 25 | 29 | 35 | 2643 |
| sort | 55 | 49 | 38 | 53 | 58 | 2015 |
| maps | 68 | 74 |  | 25 | 30 | 568 |
| text | 53 |  |  | 34 | 40 | 139 |
| trees | 74 |  | 35 | 52 | 23 | 359 |
| threads | 9 |  |  | 9 | 13 |  |

Most memory in MB:

| | AION high | AION low | C | Rust | Go | Python |
| --- | --- | --- | --- | --- | --- | --- |
| fib | 2.3 | 2.3 | 2.4 | 2.5 | 1.9 | 9.9 |
| sieve | 11.8 | 6.9 | 6.8 | 7.1 | 7.0 | 48.2 |
| matrix | 3.6 | 3.1 | 3.4 | 3.4 | 4.5 | 14.7 |
| nbody | 2.4 | 2.4 | 2.4 | 2.5 | 1.9 | 10.3 |
| sort | 6.3 | 6.1 | 6.1 | 6.3 | 16.4 | 29.3 |
| maps | 10.4 | 10.3 |  | 8.8 | 8.4 | 30.5 |
| text | 36.7 |  |  | 21.3 | 25.0 | 48.7 |
| trees | 7.4 |  | 4.4 | 5.3 | 8.0 | 13.1 |
| threads | 3.0 |  |  | 2.9 | 2.2 |  |

Compiling, with the runtime of AION already compiled once:

| | Milliseconds | Size in KB |
| --- | --- | --- |
| AION | 58 to 253 | 16 to 28 |
| AION, without `--release` | 46 to 53 | 22 to 43 |
| C | 49 to 74 | 16 to 16 |
| Rust | 111 to 306 | 3882 to 3925 |
| Go | 88 to 241 | 2351 to 2372 |

Before this work, without `--release`, and with it, for the high level in milliseconds:

| | Before | Now | With `--release` |
| --- | --- | --- | --- |
| fib | 69 | 72 | 40 |
| sieve | 84 | 91 | 28 |
| matrix | 42 | 43 | 9 |
| nbody | 308 | 318 | 45 |
| sort | over 60,000 | 221 | 55 |
| maps | 375 | 243 | 68 |
| text | 168 | 119 | 53 |
| trees | 135 | 132 | 74 |
| threads | 17 | 17 | 9 |

## What they do not say

- Programs this small do not tell how a large one behaves.
- The computer was also doing other things, so differences of a few percent mean nothing.
- The programs are written alike, not as each language does it fastest. Rust and AION check indexes. AION also
  checks every overflow of integers, which none of the others does with these options.
- AION is slowest next to Rust where it looks for keys in maps, and where it calls functions that do little, as
  each call checks that there is stack left.
