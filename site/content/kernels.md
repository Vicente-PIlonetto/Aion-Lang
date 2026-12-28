# Without a system

A kernel, or a program for a small machine, runs with no operating system below it. Low-level files can be built for that, for 64-bit x86 and ARM processors.

## Build

```sh
isimud build kernel.imud --target x86_64-none
isimud build kernel.imud --target aarch64-none
```

This writes `build/kernel.elf`. It needs `ld.lld`, which comes with LLVM. On macOS, install LLVM or `lld`, as the tools of Apple do not have it.

`isimud check kernel.imud --target x86_64-none` reports what a program uses that is not there:

| There | Not there |
| --- | --- |
| Integers of up to 64 bits, `bool`, pointers | `f32`, `f64`, `i128`, `u128` |
| Structs, enums, arrays, views, `b"text"` | Strings, lists, maps |
| Functions, `match`, loops, `defer` | Errors, with `throw` and `try` |
| `copy`, `size_of` and volatile access of [`std.memory`](std-memory-low.md) | Memory to take, `std.io`, `print` |

Overflow, indexes, `null` and division of integers by zero are checked as always.

## How it starts

There is no `main`. Each machine starts a program in its own way, so a project brings a file in assembly for that, and a linker script that says where each part goes in memory. Name both in [`from`](c-and-rust.md#your-own-c-files):

```rust
extern "C" from "boot.s", "kernel.ld" {}

public extern "C" fn kernel_main() {
    // The assembly calls this, once there is a stack.
}
```

The folder [`examples/kernel`](https://github.com/Vicente-PIlonetto/Isimud/tree/main/examples/kernel) has a small kernel for each processor, with these files. They write to the serial port and turn the machine off. To start one in QEMU:

```sh
isimud build examples/kernel/x86_64/kernel.imud --target x86_64-none
qemu-system-x86_64 -kernel build/kernel.elf -serial stdio
```

To put a function in a section that the linker script names, write it before `fn`, as in `extern "C" section ".text.boot" fn first()`.

## Panics

A panic calls this function, if the program has it, and then stops the processor:

```rust
public extern "C" fn isimud_panic(message: *u8, length: i64) {
    unsafe { write(message[0..length]); }
}
```

## Devices

Many devices have registers at fixed addresses. [`memory.read_volatile` and `memory.write_volatile`](std-memory-low.md#volatile) use them exactly as written. `asm` runs instructions of the processor:

```rust
fn out8(port: u16, value: u8) {
    unsafe { asm("out dx, al", dx: port, al: value); }
}

fn u8 in8(port: u16) {
    unsafe { return asm::<u8>("in al, dx", out: "al", dx: port); }
}
```

- Each named value goes in the register of that name.
- `out` names the register with the result, whose type goes in `::<...>`.
- `changes: "rcx r11"` names other registers that the instructions change. Name a register there too if it has a value and the instructions change it.
- `\n` separates instructions. On x86, `asm` uses the syntax of Intel, and files in assembly use that of AT&T.

`asm` works in programs with a system too. The compiler does not check the instructions, so a wrong one is reported without its line.

## Shared state

Interrupts and the rest of a kernel share [variables outside functions](pointers.md#variables-outside-functions). Read one that an interrupt changes with `memory.read_volatile(&ticks)`, or the compiler may read it only once.

Endless recursion is not detected without a system. Leave a page that cannot be written below the stack, to find it.
