# ADR 0049: How the compiler and the runtime are checked

Status: accepted, 2026-12-23

## Decision

- **The runtime** is C, so nothing about it is safe by its language. CI runs every program of the tests with
  AddressSanitizer and UndefinedBehaviorSanitizer, and those with threads with ThreadSanitizer. The code of the
  programs is instrumented too, not only the runtime.
- **The contract** between both is what the compiler declares in LLVM IR. A test compares it, function by
  function, with what clang makes of the C.
- **The compiler** is fuzzed as a whole, up to the LLVM IR, guided by the code that each input reaches. Half of
  the changes are to words and lines, as changes to bytes hardly ever parse.
- The fuzzer uses the libFuzzer of clang and stable Rust. It is a crate apart, with the only `unsafe` code in Rust
  of the project, which the compiler does not contain.
- **Clang 18** is the oldest that Isimud accepts, and CI runs the tests with it. Before it, LLVM placed `i128` at
  multiples of 8 bytes on x86-64 and C at multiples of 16, so a struct with one was read wrong on the other
  side. The runtime refuses to compile with an older one.

## What Isimud promises today

- At the high and medium levels, and at the low one outside `unsafe`: indexes, `null`, overflow, division of
  integers by zero, and the end of the stack are checked, and end the program with a place. Memory is freed by
  counting references, and a collector finds objects that lead back to themselves.
- Inside `unsafe`, and in C that a program calls, nothing is promised.
- These checks are tested, not proven. Isimud does not claim the guarantees of Rust: it checks many things while the
  program runs that Rust checks before, and it has no checker of ownership.

## Consequences

- A sanitizer only sees what a test runs. A bug in a path without a test stays unseen.
- The test that asks for more memory than there is does not run under AddressSanitizer, which reports it.
- Nothing checks yet that a program gives the right result with every version of clang between the oldest and the
  newest.
