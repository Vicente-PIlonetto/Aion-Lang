# ADR 0051: Values that are only looked at, memory that is used again, and maps with part of the hash

Status: accepted, 2026-12-23

## Context

After [ADR 0050](0050-performance.md) the slowest programs next to Rust were those with objects, maps, and lists made
with `[x] * n`. Measuring one change at a time showed why:

- `node == null` counted a reference to the object, and released it right afterwards.
- Each object asked the system for memory, and gave it back.
- `[false] * n` added the elements one by one, so the list grew again and again and ended up twice as large.
- Every collision in the table of a map read the key of another entry, which is rarely in the cache.
- Every index at the high level had code for counting from the end.

## Decision

- **Comparing and looking for a key count no references** of what they read from a variable, if evaluating both sides
  runs nothing that could change it. A call on either side is enough to count as before.
- **Memory of objects waits for the next object of its size**, in chains that each thread has for itself, with at most
  4 MB in them. Only for classes whose objects can lead to others of the same kind, which programs make in large
  numbers. With the address sanitizer all memory goes back at once, or it would not see an object used too late.
- **`[x] * n` has its size from the start.** A list that would be too long ends the program with `list is too long`.
- **The table of a map keeps part of the hash** in the bits that the position leaves free, so it takes no more memory.
  Other keys are nearly always told apart without a look at them. The hash is still SipHash-1-3 with a secret, as a
  faster one would let others choose keys that make a program slow.
- **Indexes that are never negative** need no code for counting from the end. A variable is one if everything that the
  function stores in it is: numbers, lengths, sums and products of such, and the counter of a `for` that starts at one.
  Every index is still checked against the length, so a mistake in this could not read outside a list.
- **Copying a list is kept out of loops** in the machine code. Each change asks whether a copy is needed, and few are.

## Consequences

- A thread can keep up to 4 MB that it does not use. It gives them back when it ends.
- [The benchmarks](https://github.com/Vicente-PIlonetto/Aion-Lang/blob/main/benchmarks/README.md) have the numbers before and after.
- Maps still take about twice the time of those in Rust, whose tables have one byte for each place and so fit in
  faster caches. Order costs a second look in memory.
- Calls of small functions still pay for the check of the stack and of overflow. The first needs an analysis of all
  calls, which waits for a representation between HIR and LLVM IR, after the first stable version.
