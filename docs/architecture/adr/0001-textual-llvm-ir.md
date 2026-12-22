# ADR 0001: Generate LLVM IR as text and compile it with clang

Status: accepted, 2026-12-22

## Context

The first backend is LLVM. It can be reached through its C API (for example with
the `inkwell` or `llvm-sys` crates) or by writing textual IR for an LLVM tool.

## Decision

`aion-codegen` produces textual IR with no dependencies. `aion-driver` passes it
and the C runtime to `clang`, which generates machine code and links it.

## Consequences

- The result is ordinary native code, produced by LLVM. Nothing is interpreted.
- Building the compiler needs neither LLVM libraries nor `unsafe` code, and does
  not tie it to one LLVM version.
- Users need `clang` to build programs. The IR uses opaque pointers, so clang 15
  is the expected minimum. Only clang 23 has been tested.
- Mistakes in the IR surface when clang runs, not through a typed API. The
  end-to-end tests exist to catch them.
- Starting a process per build costs time. Revisit this decision if that matters,
  or when a JIT or debug information calls for the API.
- `aion_sema::hir` is independent of LLVM, so another backend can consume it.
