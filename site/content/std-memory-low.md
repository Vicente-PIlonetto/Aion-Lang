# std.memory at the low level

Takes memory from the system and gives it back. Import it with `import std.memory`. Only the low level has it, as it works with [pointers](pointers.md).

| Function | Gives | Needs `unsafe` |
| --- | --- | --- |
| [`memory.alloc::<T>(count)`](std-memory-low.md#alloc) | `*T` | No |
| [`memory.try_alloc::<T>(count)`](std-memory-low.md#try-alloc) | `*T` | No |
| [`memory.free(pointer)`](std-memory-low.md#free) | | Yes |
| [`memory.resize(pointer, count)`](std-memory-low.md#resize) | `*T` | Yes |
| [`memory.copy(from, to, count)`](std-memory-low.md#copy) | | Yes |
| [`memory.size_of::<T>()`](std-memory-low.md#size-of) | `i64` | No |
| [`memory.read_volatile(from)`](std-memory-low.md#volatile) | `T` | Yes |
| [`memory.write_volatile(to, value)`](std-memory-low.md#volatile) | | Yes |

`T` stands for the type of the values, which can be a number, `bool`, a pointer, a [view](arrays.md#views), or an array or struct of only these. Counts are of values, not of bytes.

[Lists](lists.md) and strings take and give back their memory by themselves. Use this module when you need control over it.

## alloc

`*T memory.alloc::<T>(count: i64)` gives memory for `count` values side by side, all zero. If there is not enough, the program stops.

```aion
levelDefine: low

import std.memory

fn main() {
    let squares: *i32 = memory.alloc::<i32>(5)
    defer unsafe { memory.free(squares) }
    unsafe {
        for i in 0..5 {
            squares[i] = (i * i) as i32
        }
        println(squares[4])
    }
}
```

```output
16
```

Write the `free` right after the `alloc`, with [`defer`](pointers.md#defer). Then it runs however the function ends.

## try_alloc

`*T memory.try_alloc::<T>(count: i64)` does the same, but gives `null` when there is not enough memory, so that the program can go on.

```aion
levelDefine: low

import std.memory

fn main() {
    let huge: *u8 = memory.try_alloc::<u8>(9000000000000000000)
    println(huge == null)
}
```

```output
true
```

## free

`memory.free(pointer: *T)` gives memory back. It takes the pointer that `alloc`, `try_alloc` or `resize` gave, and does nothing with `null`.

After it, the memory belongs to someone else. Using the pointer again, or giving it back twice, breaks the program in ways that nothing detects.

## resize

`*T memory.resize(pointer: *T, count: i64)` makes room for more or fewer values and keeps the ones that fit. New ones are zero. The values can move, so use only the pointer it gives. With `null`, it works like `alloc`.

```aion
levelDefine: low

import std.memory

struct Stack {
    values: *i32
    count: i64
    room: i64
}

unsafe fn void push(stack: *Stack, value: i32) {
    if stack.count == stack.room {
        stack.room = stack.room * 2 + 1
        stack.values = memory.resize(stack.values, stack.room)
    }
    stack.values[stack.count] = value
    stack.count += 1
}

fn main() {
    var stack: Stack = Stack(values: null, count: 0, room: 0)
    unsafe {
        for i in 0..100 {
            push(&stack, i as i32)
        }
        println(stack.values[99])
        println(stack.room)
        memory.free(stack.values)
    }
}
```

```output
99
127
```

## copy

`memory.copy(from: *T, to: *T, count: i64)` copies values from one place to another, which can overlap.

```aion
levelDefine: low

import std.memory

fn main() {
    var x: i32 = 5
    var y: i32 = 0
    unsafe { memory.copy(&x, &y, 1) }
    println(y)
}
```

```output
5
```

## size_of

`i64 memory.size_of::<T>()` tells how many bytes a value takes in memory. In a struct, it includes the space that keeps each field aligned.

```aion
levelDefine: low

import std.memory

struct Pair {
    small: u8
    large: u32
}

fn main() {
    println(memory.size_of::<u32>())
    println(memory.size_of::<Pair>())
}
```

```output
4
8
```

## Volatile

`T memory.read_volatile(from: *T)` and `memory.write_volatile(to: *T, value: T)` read and write a number, `bool` or pointer exactly once and in the order written. The compiler may leave out other reads and writes that seem useless, which is wrong for the registers of a device or a value that an interrupt changes.

```aion
levelDefine: low

import std.memory

fn main() {
    var ready: bool = false
    unsafe {
        memory.write_volatile(&ready, true)
        println(memory.read_volatile(&ready))
    }
}
```

```output
true
```

They work in programs [without a system](kernels.md) too, as do `copy` and `size_of`.
