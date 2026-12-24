# ADR 0062: Faster maps

Status: accepted

## Context

Counting a million numbers in a map took twice as long as in Rust. Measured apart, the time went to four things: the
runtime found out for each key what kind of key it is, it read the secrets of the hash through a check of whether they
were chosen, it calculated the hash of a new key twice (once to look for it and once to add it), and a map that grew
waited for the memory of each key in turn.

## Decision

- The compiler passes the description of a map to each search. With `--release` the search becomes part of the
  program, so LLVM knows the kind of the keys and leaves the rest out. Keys of 8 bytes and strings have a search of
  their own.
- Each thread remembers the last key of 8 bytes that it did not find, with its hash. Adding that key next, to any map,
  does not calculate it again. Only the hash is kept, as it depends on nothing but the key. The free place in the table
  would save more, but another map could be at the same address by then.
- A map that grows calculates the hashes of 32 keys at a time and asks for the memory of their places early.
- Strings of up to 7 bytes are compared and hashed as one number, without a call.
- The hash stays SipHash with secrets that are chosen for each run, so nobody can choose keys that make a map slow.

## Results

Medians on the computer of `benchmarks/README.md`:

| | 0.9 | Now | Rust |
| --- | --- | --- | --- |
| maps | 46 ms | 33 ms | 23 ms |
| text | 48 ms | 44 ms | 33 ms |

## Limits

- What is left next to Rust is mostly memory: a map that grows is copied to a new place, and each string has its own
  counter, length and capacity before its bytes.
- Tuples as keys still take the general way.
