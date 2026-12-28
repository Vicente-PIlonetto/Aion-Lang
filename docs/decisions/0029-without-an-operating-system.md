# ADR 0029: Programs without an operating system

Status: accepted and implemented, 2026-12-22.

## Decision

### Targets

`isimud build kernel.imud --target x86_64-none` makes an ELF file for a machine without an
operating system, and `aarch64-none` does so for 64-bit ARM. `isimud check --target` reports what
such a program cannot use. The two are the ones that CI starts in QEMU.

The program has no `main`. The machine starts it where the linker script or its assembly says,
and that calls a `public extern "C" fn`. The compiler adds no startup code, as each machine and
loader needs its own.

### Files

The `from` of a block `extern "C"` (ADR 0028) also takes assembly, `.s` and `.S`, and a linker
script, `.ld`, which says where each part goes in memory.

### What is there

| There | Not there |
| --- | --- |
| Integers of up to 64 bits, `bool`, pointers | `f32`, `f64`, `i128`, `u128` |
| Structs, enums, arrays, views, `b"text"` | Strings, lists, maps |
| Functions, `match`, loops, `defer` | Errors |
| `memory.copy`, `size_of` and volatile access | Memory to take, `std.io`, `print` |

What is not there is an error where it is used. All checks stay: overflow, indexes, `null` and
division by zero.

Numbers with a fraction use registers that a kernel has to save by itself on each interrupt, so
the compiler does not touch those registers. On x86-64 it also does not use the space below the
stack, which an interrupt overwrites.

### Variables outside functions

Low-level files can have them, as interrupts and the rest of a kernel share state:

```rust
let PRIMES: [u8; 4] = [2, 3, 5, 7];
var ticks: u64 = 0;
```

- They hold what a pointer can lead to, and their first value is made of literals, so nothing
  runs before the program.
- Only the functions of the same file see them. Others go through a function.
- Reading or changing a `var` needs `unsafe`, since an interrupt or a thread may do so at the same
  time. A `let` never changes, so it does not, unless it has a view, whose elements can change.
- A variable that an interrupt changes is read with `memory.read_volatile(&ticks)`.

### Panics

A panic calls `public extern "C" fn isimud_panic(message: *u8, length: i64)`, if the program has
one, and then stops the processor. A panic inside it stops the processor at once.

### Devices

- `memory.read_volatile(from)` and `memory.write_volatile(to, value)` read and write one number,
  `bool` or pointer. The compiler never removes, repeats or reorders them.
- `asm("out dx, al", dx: port, al: value)` runs instructions. Each named value goes in the
  register of that name. `asm::<u8>("in al, dx", out: "al", dx: port)` gives what a register
  holds afterwards, and `changes: "rcx r11"` names others that change.
- x86-64 uses the syntax of Intel in `asm`, and that of AT&T in `.s` files, which is what clang
  takes there.
- `extern "C" section ".text.boot" fn` puts a function in a section, for the linker script.

`asm` and volatile access need `unsafe`. They also work in programs with a system.

## Why

- `asm` as a call uses the arguments with names and the `::<T>` that the language already has.
  Naming registers, instead of letting the compiler pick them, needs no small language inside
  the string. It costs some speed that matters little for what kernels use it for.
- Any memory can change during `asm`, as far as the compiler knows. That is slower than telling
  it exactly, but cannot be forgotten.
- Using the programs' own linker script and assembly keeps the compiler out of how machines
  start, of which there are too many.

## Consequences

- The compiler does not measure the stack, so endless recursion overwrites what is below it. A
  kernel should leave a page there that cannot be written.
- A wrong instruction or register is reported by clang, without the line in the Isimud file.
- Building needs `ld.lld`, which comes with LLVM but not with the tools of Apple.
