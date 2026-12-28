# ADR 0009: Functions check the stack

Status: accepted, 2026-12-22

## Decision

Every function compares its stack pointer with a limit on entry and panics if it is
past it: ``stack overflow in `f` at file:line:column``. The runtime sets the limit at
startup, from the size the operating system allows.

The alternative was to let the program touch the guard page and handle the signal. It
costs nothing while running, but the handler may interrupt `printf`, so it cannot safely
write out buffered output, it cannot easily tell which function overflowed, and it needs
separate code for each operating system.

## Consequences

- Each call costs a load, a comparison and a branch.
- 128 KiB are kept in reserve for the C library, or half of a very small stack. On Linux and macOS a quarter of the
  stack is also left unused, since arguments and environment variables may take it.
- An unlimited stack counts as 1 GiB.
- The limit is one global variable, and each thread has its own (ADR 0047).
- The check runs once the frame exists. A function whose variables may take more than 32 KiB looks for
  room before it reserves any, as there may be none left even for the panic.
- Windows 8 is the oldest version the runtime can support.
- C code called from Isimud is not checked.
