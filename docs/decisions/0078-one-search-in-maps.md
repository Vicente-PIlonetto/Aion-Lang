# ADR 0078: One search to change a value in a map

Status: accepted

## Context

The last step of ADR 0074 was to count references less, using the MIR, if benchmarks show it to be faster. Since then ADR 0063
removed most of the counting by looking at what each function does with a variable.

What was left in the loops of the benchmarks was measured first. In `text`, the program with the most of it, taking
out by hand what `counts[word] += 1` counts changed the time from 45.3 to 45.1 ms, less than the runs differ. The same
line also looked for its key twice, once to read the number and once to write it. Without the second time it took
43.0 ms.

## Decision

- **References are counted as before.** The compiler does not use the MIR for it, as there is nothing to gain in the
  programs that are measured. The MIR stays what it is, a way to check memory.
- **`counts[key] += 1` looks for the key once.** This goes for every operator that calculates with numbers, and for maps
  inside others or in fields. The key has to be a variable or written there, and the other side can neither call
  a function nor change something, as the map could then be another one before the number is there.

Nothing changes in what programs do. A key that is missing still ends the program before the other side is calculated.

## Alternatives

- **The same for lists**, as in `items[i] += 1`. It was tried: `nbody` took as long as before, and the other programs were
  the same byte for byte. LLVM already joins the two checks of the index (ADR 0076).
- **Remembering the last key in the runtime.** It does so already, which is why the second search cost only a tenth and not half.

## Results

Medians of 150 runs, the old and the new compiler in turns:

| | Before | Now |
| --- | --- | --- |
| maps | 38.5 ms | 34.5 ms |
| text | 46.3 ms | 43.7 ms |
