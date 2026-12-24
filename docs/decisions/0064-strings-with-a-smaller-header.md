# ADR 0064: Strings with a smaller header

Status: accepted. Replaces how ADR 0008 lays out strings.

## Context

Before its bytes, each string had a count, a length and a capacity of 8 bytes each. Most C libraries hand out memory in
steps of 16 bytes and keep 8 for themselves, so a word of five letters took 48 bytes. Programs that work with many words
spent much of their time on memory that the system had to hand out.

## Decision

The header has 16 bytes: a count of 32 bits, the room for bytes, in eights, in another 32, and the length in 64. The
same word takes 32 bytes.

- A count that goes past the largest number becomes negative, like that of a literal. Such a string is never freed,
  which is safe.
- A string holds up to 32 GiB. A longer one ends the program with `string is too long`.

## Alternatives

- **Short strings without memory of their own**, inside the 16 or 24 bytes of the variable. Every string would then be
  larger than a pointer, in lists and in calls, and each use would first ask which kind it is. It may still be worth it
  one day, but it changes all code that touches strings, also C code.
- **A length of 32 bits** would only help texts of up to four letters.

## Results

The benchmark `text` takes 26 % fewer pages of memory from the system (6631 instead of 8976), and its median went from
43.6 to 42.7 ms in 21 runs of each, in turns. The other programs did not change by more than the runs differ.
