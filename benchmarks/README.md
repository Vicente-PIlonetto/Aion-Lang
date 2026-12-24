# Benchmarks

The same small programs in AION, C, C++, Rust, Go and Python. `run.py` compiles them, runs each several times, and
checks that all print the same:

```bash
cargo build --release
python3 benchmarks/run.py
```

For each program it shows the median time and how much slower the slowest run was. It writes the processor, the system and the versions above the numbers. Languages that are not installed are left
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
| graph | Finds the shortest ways through a graph of 100,000 nodes, ten times |
| shapes | Calls methods of 1,000 objects of two classes, 20,000 times |
| files | Writes 300,000 numbers to a file and reads them again |
| trees | Makes and frees trees of objects |
| threads | Finds prime numbers in several threads |

## Results

Measured on 2026-12-24. Each number is the median of 7 runs, or 3 for Python.

| | |
| --- | --- |
| Processor | 11th Gen Intel(R) Core(TM) i5-11320H @ 3.20GHz, 8 threads |
| System | Linux 7.3.4-arch1-2 |
| Compilers | clang version 23.1.7; rustc 1.85.0 (4d91de4e4 2025-02-17); go version go1.27.5-X:nodwarf5 linux/amd64; Python 3.15.2 |
| Options | `aion build --release`, `clang -O2`, `clang++ -O2`, `rustc -O`, `go build` |

"Rust, checked" has `-C overflow-checks=on`: like AION, it then panics if an integer does not fit.

Time in milliseconds, with the start of the program:

| | AION high | AION low | C | C++ | Rust | Rust, checked | Go | Python |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| fib | 38 | 37 | 21 |  | 21 | 43 | 41 | 980 |
| sieve | 19 | 16 | 15 |  | 16 | 15 | 16 | 600 |
| matrix | 9 | 8 | 7 |  | 17 | 17 | 14 | 441 |
| nbody | 43 | 29 | 25 |  | 27 | 28 | 33 | 2706 |
| sort | 48 | 49 | 37 |  | 48 | 55 | 56 | 2030 |
| maps | 33 | 36 |  | 35 | 23 | 22 | 31 | 533 |
| text | 46 |  |  |  | 36 | 35 | 39 | 152 |
| graph | 75 |  |  | 50 | 51 | 62 | 74 | 1074 |
| shapes | 205 |  |  | 103 | 95 | 95 | 106 | 2683 |
| files | 33 |  |  |  | 27 | 27 | 32 | 110 |
| trees | 45 |  | 37 |  | 54 | 53 | 23 | 362 |
| threads | 9 |  |  |  | 9 | 9 | 13 |  |

Most memory in MB:

| | AION high | AION low | C | C++ | Rust | Rust, checked | Go | Python |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| fib | 2.4 | 2.4 | 2.4 |  | 2.4 | 2.4 | 1.9 | 9.8 |
| sieve | 6.8 | 6.9 | 6.9 |  | 7.1 | 7.1 | 7.2 | 48.0 |
| matrix | 3.6 | 3.1 | 3.4 |  | 3.3 | 3.4 | 4.5 | 14.6 |
| nbody | 2.4 | 2.4 | 2.4 |  | 2.4 | 2.4 | 1.9 | 10.1 |
| sort | 6.3 | 6.1 | 6.1 |  | 6.2 | 6.3 | 16.7 | 29.3 |
| maps | 10.4 | 10.4 |  | 13.0 | 8.9 | 8.9 | 8.3 | 30.4 |
| text | 36.7 |  |  |  | 21.3 | 21.3 | 21.5 | 48.4 |
| graph | 16.1 |  |  | 16.3 | 13.8 | 13.8 | 28.4 | 40.6 |
| shapes | 2.5 |  |  | 4.2 | 2.5 | 2.4 | 2.0 | 10.0 |
| files | 35.9 |  |  |  | 20.0 | 20.0 | 22.6 | 29.7 |
| trees | 7.4 |  | 4.4 |  | 5.3 | 5.3 | 7.5 | 13.0 |
| threads | 2.9 |  |  |  | 3.0 | 3.0 | 2.2 |  |

Compiling, with the runtime of AION already compiled once:

| | Milliseconds | Size in KB |
| --- | --- | --- |
| AION | 54 to 221 | 16 to 32 |
| AION, without `--release` | 43 to 82 | 22 to 43 |
| C | 49 to 128 | 16 to 16 |
| C++ | 353 to 434 | 17 to 17 |
| Rust | 110 to 284 | 3882 to 3925 |
| Go | 87 to 197 | 2351 to 2388 |

The high level in milliseconds: before any of this work, with it but without `--release`, with the first version
of `--release` (ADR 0050), with what ADR 0051 added (0.9), and with ADR 0062:

| | Before | Without `--release` | First `--release` | 0.9 | Now |
| --- | --- | --- | --- | --- | --- |
| fib | 69 | 73 | 40 | 42 | 38 |
| sieve | 84 | 54 | 28 | 21 | 19 |
| matrix | 42 | 41 | 9 | 10 | 9 |
| nbody | 308 | 331 | 45 | 46 | 43 |
| sort | over 60,000 | 202 | 55 | 50 | 48 |
| maps | 375 | 199 | 68 | 49 | 33 |
| text | 168 | 111 | 53 | 52 | 46 |
| trees | 135 | 113 | 74 | 47 | 45 |
| threads | 17 | 17 | 9 | 9 | 9 |

## What they do not say

- Programs this small do not tell how a large one behaves.
- The computer was also doing other things, so differences of a few percent mean nothing.
- The programs are written alike, not as each language does it fastest. Rust, Go and AION check indexes.
  AION also checks every overflow of integers, as only the column of checked Rust does.
- AION is slowest next to Rust where it goes through objects and lists of lists, as it counts who uses each one.
- Zig is missing, as it was not installed on this computer.
