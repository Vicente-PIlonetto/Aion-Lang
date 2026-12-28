# Benchmarks

The same small programs in Isimud, C, C++, Rust, Go and Python. `run.py` compiles them, runs each several times, and
checks that all print the same:

```bash
cargo build --release
python3 benchmarks/run.py
```

For each program it shows the median time and how much slower the slowest run was. It writes the processor, the system and the versions above the numbers. Languages that are not installed are left
out. CI runs `run.py --check`, which fails if Isimud takes much longer than Rust on the same machine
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

Measured on 2026-12-26. Each number is the median of 7 runs, or 3 for Python.

| | |
| --- | --- |
| Processor | 11th Gen Intel(R) Core(TM) i5-11320H @ 3.20GHz, 8 threads |
| System | Linux 7.3.4-arch1-2 |
| Compilers | clang version 23.1.7; rustc 1.85.0 (4d91de4e4 2025-02-17); go version go1.27.5-X:nodwarf5 linux/amd64; Python 3.15.2 |
| Options | `isimud build --release`, `clang -O2`, `clang++ -O2`, `rustc -O`, `go build` |

"Rust, checked" has `-C overflow-checks=on`: like Isimud, it then panics if an integer does not fit.

Time in milliseconds, with the start of the program:

| | Isimud high | Isimud low | C | C++ | Rust | Rust, checked | Go | Python |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| fib | 42 | 38 | 21 |  | 22 | 46 | 42 | 1042 |
| sieve | 19 | 16 | 16 |  | 16 | 15 | 16 | 656 |
| matrix | 10 | 10 | 9 |  | 18 | 18 | 15 | 495 |
| nbody | 31 | 30 | 28 |  | 28 | 28 | 45 | 2872 |
| sort | 52 | 55 | 41 |  | 53 | 58 | 65 | 2244 |
| maps | 30 | 31 |  | 38 | 24 | 23 | 30 | 572 |
| text | 46 |  |  |  | 40 | 39 | 42 | 168 |
| graph | 65 |  |  | 48 | 52 | 52 | 72 | 1151 |
| shapes | 27 |  |  | 109 | 102 | 98 | 114 | 3024 |
| files | 31 |  |  |  | 31 | 30 | 32 | 122 |
| trees | 50 |  | 39 |  | 58 | 60 | 27 | 390 |
| threads | 10 |  |  |  | 9 | 10 | 17 |  |

Most memory in MB:

| | Isimud high | Isimud low | C | C++ | Rust | Rust, checked | Go | Python |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| fib | 2.3 | 2.3 | 2.3 |  | 2.5 | 2.4 | 1.9 | 9.7 |
| sieve | 6.9 | 6.8 | 6.9 |  | 7.1 | 7.1 | 7.1 | 48.1 |
| matrix | 3.3 | 3.1 | 3.3 |  | 3.4 | 3.4 | 4.5 | 14.4 |
| nbody | 2.4 | 2.4 | 2.4 |  | 2.5 | 2.5 | 1.9 | 10.3 |
| sort | 6.3 | 6.1 | 6.2 |  | 6.2 | 6.2 | 16.4 | 29.3 |
| maps | 10.4 | 10.4 |  | 12.9 | 8.9 | 8.9 | 8.4 | 30.5 |
| text | 27.6 |  |  |  | 21.3 | 21.3 | 28.4 | 48.5 |
| graph | 16.1 |  |  | 16.2 | 13.8 | 13.8 | 27.0 | 40.7 |
| shapes | 2.5 |  |  | 4.1 | 2.4 | 2.5 | 2.0 | 10.1 |
| files | 26.8 |  |  |  | 20.0 | 20.0 | 21.7 | 29.7 |
| trees | 7.4 |  | 4.4 |  | 5.3 | 5.3 | 8.2 | 13.0 |
| threads | 2.8 |  |  |  | 2.9 | 3.1 | 2.2 |  |

Compiling, with the runtime of Isimud already compiled once:

| | Milliseconds | Size in KB |
| --- | --- | --- |
| Isimud | 58 to 241 | 16 to 32 |
| Isimud, without `--release` | 45 to 61 | 31 to 59 |
| C | 50 to 92 | 16 to 16 |
| C++ | 369 to 463 | 17 to 17 |
| Rust | 119 to 329 | 3882 to 3925 |
| Go | 88 to 244 | 2351 to 2388 |

The high level in milliseconds: before any of this work, with it but without `--release`, with the first version
of `--release` (ADR 0050), with what ADR 0051 added (0.9), and with ADRs 0062,
0063, 0076 and 0078:

| | Before | Without `--release` | First `--release` | 0.9 | Now |
| --- | --- | --- | --- | --- | --- |
| fib | 69 | 82 | 40 | 42 | 42 |
| sieve | 84 | 45 | 28 | 21 | 19 |
| matrix | 42 | 46 | 9 | 10 | 10 |
| nbody | 308 | 329 | 45 | 46 | 31 |
| sort | over 60,000 | 208 | 55 | 50 | 52 |
| maps | 375 | 157 | 68 | 49 | 30 |
| text | 168 | 101 | 53 | 52 | 46 |
| trees | 135 | 111 | 74 | 47 | 50 |
| threads | 17 | 20 | 9 | 9 | 10 |

## What they do not say

- Programs this small do not tell how a large one behaves.
- The computer was also doing other things, so differences of a few percent mean nothing.
- The programs are written alike, not as each language does it fastest. Rust, Go and Isimud check indexes.
  Isimud also checks every overflow of integers, as only the column of checked Rust does.
- In `shapes` the compiler knows all classes, so it can put the methods in the place of the calls. With many classes, or
  methods that do more, the difference to C++ and Rust would be smaller.
- Isimud is slowest next to Rust with calls that do little, as in `fib`, where most of it is the check of overflow, and
  where strings and lists of lists take memory.
- Zig is missing, as it was not installed on this computer.
