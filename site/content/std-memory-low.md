# std.memory at the low level

Takes memory from the system and gives it back. Import it with `import std.memory`. Only the low level has it, as it works with [pointers](pointers.md).

| Function | Gives | Needs `unsafe` |
| --- | --- | --- |
| [`memory.alloc::<T>(count)`](std-memory-low.md#alloc) | `*T` | No |
| [`memory.try_alloc::<T>(count)`](std-memory-low.md#try-alloc) | `*T` | No |
| [`memory.free(pointer)`](std-memory-low.md#free) | | Yes |
| [`memory.resize(pointer, count)`](std-memory-low.md#resize) | `*T` | Yes |
| [`memory.own::<T>(count)`](std-memory-low.md#own) | `own []T` | No |
| [`memory.new(value)`](std-memory-low.md#new) | `own *T` | No |
| [`memory.take(place)`](std-memory-low.md#take) | the owner | No |
| [`memory.release(owner)`](std-memory-low.md#release-and-adopt) | `*T` | Yes |
| [`memory.adopt(pointer, count)`](std-memory-low.md#release-and-adopt) | `own []T` | Yes |
| [`memory.copy(from, to, count)`](std-memory-low.md#copy) | | Yes |
| [`memory.size_of::<T>()`](std-memory-low.md#size-of) | `i64` | No |
| [`memory.read_volatile(from)`](std-memory-low.md#volatile) | `T` | Yes |
| [`memory.write_volatile(to, value)`](std-memory-low.md#volatile) | | Yes |

`T` stands for the type of the values, which can be a number, `bool`, a pointer, a [view](arrays.md#views), or an array or struct of only these. Counts are of values, not of bytes.

[Lists](lists.md) and strings take and give back their memory by themselves. Use this module when you need control over it.

## alloc

`*T memory.alloc::<T>(count: i64)` gives memory for `count` values side by side, all zero. If there is not enough, the program stops.

```isimud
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

```isimud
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

After it, the memory belongs to someone else. Using the pointer again, or giving it back twice, breaks the program.

## Mistakes that the compiler finds

The compiler follows each pointer through its function. Using memory that every path has freed, or freeing it twice, is an error:

```isimud error
levelDefine: low

import std.memory

fn main() {
    let numbers: *i32 = memory.alloc::<i32>(3)
    unsafe {
        memory.free(numbers)
        println(numbers[0])
    }
}
```

```output
error: `numbers` is used after its memory was freed
 --> main.imud:9:17
  |
9 |         println(numbers[0])
  |                 ^^^^^^^^^^
  = help: it was freed in line 8
```

What may be wrong is a [warning](command-line.md#warnings), and the program runs. So it is when only some paths freed the memory, or when nothing frees it:

```isimud
levelDefine: low

import std.memory

fn main() {
    let numbers: *i32 = memory.alloc::<i32>(3)
    unsafe { println(numbers[0]) }
}
```

```output
0
warning: nothing frees the memory of `numbers`
 --> main.imud:6:25
  |
6 |     let numbers: *i32 = memory.alloc::<i32>(3)
  |                         ^^^^^^^^^^^^^^^^^^^^^^
  = help: write `defer unsafe { memory.free(numbers) }` after it
```

It does not see everything. What a function does with a pointer that it is given, pointers in structs, and variables that lead to the same memory on some paths only are not followed.

## resize

`*T memory.resize(pointer: *T, count: i64)` makes room for more or fewer values and keeps the ones that fit. New ones are zero. The values can move, so use only the pointer it gives. With `null`, it works like `alloc`.

```isimud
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

## own

`own []T memory.own::<T>(count: i64)` gives `count` values, all zero, that are freed when nobody has them anymore. [Owners](owners.md) tells how they work.

```isimud
levelDefine: low

import std.memory

fn main() {
    let squares: own []i32 = memory.own::<i32>(5)
    for i in 0..5 { squares[i] = (i * i) as i32 }
    println(squares[4])
}
```

```output
16
```

`memory.resize(owner, count)` makes room for more or fewer values and `memory.free(owner)` frees them earlier. With an owner, neither needs `unsafe`:

```isimud
levelDefine: low

import std.memory

fn main() {
    var nums: own []i32 = memory.own::<i32>(2)
    nums = memory.resize(nums, 10)
    println(len(nums))
    memory.free(nums)
}
```

```output
10
```

## new

`own *T memory.new(value: T)` moves a value to memory of its own, and gives its owner.

```isimud
levelDefine: low

import std.memory

struct Point { x: i32, y: i32 }

fn main() {
    let point: own *Point = memory.new(Point(x: 3, y: 4))
    println(point.x + point.y)
}
```

```output
7
```

## take

`memory.take(place)` moves an owner out of a variable, a field or an element, and leaves `null` or no values there.

```isimud
levelDefine: low

import std.memory

struct Box { nums: own []i32 }

fn main() {
    var box: Box = Box(nums: memory.own::<i32>(3))
    let nums: own []i32 = memory.take(box.nums)
    println(len(nums))
    println(len(box.nums))
}
```

```output
3
0
```

## release and adopt

`*T memory.release(owner)` gives the pointer of an owner, which nothing frees anymore. `own []T memory.adopt(pointer: *T, count: i64)` makes an owner of memory from `alloc`, `try_alloc` or `resize`. Both need `unsafe`. [Owners](owners.md#with-pointers) has an example.

## copy

`memory.copy(from: *T, to: *T, count: i64)` copies values from one place to another, which can overlap.

```isimud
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

```isimud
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

```isimud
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
