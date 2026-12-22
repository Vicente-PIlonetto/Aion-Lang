# ADR 0023: Manual memory at the low level

Status: accepted and implemented, 2026-12-22.

## Decision

Low-level files get pointers and memory that the program takes and gives back itself. The
medium and high levels do not have them. They call functions of low-level files that wrap
them.

### Pointers

```rust
var count: i32 = 1;
let p: *i32 = &count;
unsafe {
    *p += 1;
}
println(count);        // 2
```

- `*T` is a pointer to a `T`. `&x` gives the address of a `var`, or of a part of one.
- `*p` reads or writes what it points to. For a struct, `p.x` means `(*p).x`.
- `null` points to nothing. Any pointer can be `null`, and `p == null` tests it.
- `p as *u8` changes the type of a pointer, and `p as u64` gives its address.

### `unsafe`

- Using what a pointer points to, moving a pointer, changing its type and giving memory back
  need a block `unsafe { }`. Making a pointer and comparing it do not.
- Reading through `null` stops the program with its line, as other mistakes do. Nothing
  detects a pointer to memory that is already gone.
- A function that contains `unsafe` can be called normally. It answers for being safe. One that
  cannot is declared as `unsafe fn`, and its calls need `unsafe` too.

### Taking and giving back memory

```rust
import std.memory

fn main() {
    let numbers: *i32 = memory.alloc::<i32>(100);
    defer unsafe { memory.free(numbers); }
    unsafe {
        numbers[0] = 42;
        println(numbers[0]);
    }
}
```

- `memory.alloc::<T>(count)` gives zeroed memory for `count` values, and stops the program if
  there is none. `memory.try_alloc` gives `null` instead, for kernels.
- `memory.free`, `memory.resize` and `memory.copy` do what their names say, and
  `memory.size_of::<T>()` gives a size in bytes.
- `p[i]` is the value `i` places after `p`. It is not checked, since a pointer knows no
  length.
- `defer` runs a statement when its block ends, whichever way that happens: at the end, by
  `return`, `break` or an error. Several run from the last to the first.

### Arrays and views

- `[i32; 4]` is an array of a fixed size, kept inside the variable. Its indexes are checked.
- `[]u8` is a view: a pointer together with a length, so its indexes are checked too. It is
  how low-level code passes text and buffers around. `b"text"` is a view of bytes in the
  program itself, which needs no `std.string`.

- Making a view needs `unsafe`, since nothing detects its use after the values are gone. Using
  one does not. `p[0..n]` makes one from a pointer and `a[..]` one from an array in a variable.
- The bytes of `b"text"` can be changed, as a view does not tell which ones cannot. The program
  holds them once.
- Arrays are kept in the stack, so one takes at most 256 KiB.

### What pointers may point to

At first only numbers, `bool`, pointers, and structs and arrays of them. Strings and lists
count their references, and a raw copy of one would break the count.

## Why

- `*p`, `&x`, `unsafe` and `[T; N]` are what people who know C and Rust expect.
- `unsafe` marks the few places to look at when memory goes wrong. In C that is everywhere.
- `defer` puts the release next to the request, without destructors.
- Rust also checks who owns each value and how long a reference lives. That is much larger
  than all of the above, and calling C or writing a kernel does not depend on it. It is
  planned with destructors, after this.

## Not included

- Pointers to functions, which come with the C ABI.
- Volatile access and memory without an operating system, which come with version 0.5.
- Checked ownership and lifetimes.

## Order

1. `*T`, `&x`, `*p`, `null` and `unsafe`.
2. `defer` and `std.memory`.
3. Arrays and views.
4. The ADR of the C ABI, which builds on all three.
