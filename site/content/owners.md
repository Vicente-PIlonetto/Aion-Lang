# Owners

An owner is the one that frees some memory. It does so by itself, and the compiler finds every use after that. Code with owners needs no `free` and no [`unsafe`](pointers.md#unsafe). Only the low level has them.

- `own []T` has values side by side and knows how many. [`memory.own`](std-memory-low.md#own) makes one.
- `own *T` has one value, or is `null`. [`memory.new`](std-memory-low.md#new) makes one.

They are used like [views](arrays.md#views) and [pointers](pointers.md): `nums[0]`, `len(nums)`, `node.value`. Indexes are checked, and `null` stops the program.

## One owner at a time

Storing an owner in another variable, returning it, or passing it to a parameter with an `own` type gives it away. The variable that had it cannot be used until it gets another value:

```isimud error
levelDefine: low

import std.memory

fn void consume(nums: own []i32) {
    println(len(nums))
}

fn main() {
    let nums: own []i32 = memory.own::<i32>(100)
    nums[0] = 42
    consume(nums)
    println(nums[0])
}
```

```output
error: `nums` was given away and cannot be used
  --> main.imud:13:13
   |
13 |     println(nums[0])
   |             ^^^^
   = help: it was given away in line 12
```

If only some paths give it away, it cannot be used after they meet.

The memory is freed when the block of the variable ends, also with `return` or an error, and when the variable gets another value. A struct with an owner in a field is given away as a whole too, never copied, and frees what it has.

## Loans

Most functions only look at a value. `ref` lends it to them, and the owner stays where it was:

```isimud
levelDefine: low

import std.memory

fn i64 total(nums: ref []i32) {
    var sum: i64 = 0
    for num in nums { sum += num as i64 }
    return sum
}

fn void fill(nums: ref var []i32, value: i32) {
    for i in 0..len(nums) { nums[i] = value }
}

fn main() {
    let nums: own []i32 = memory.own::<i32>(4)
    fill(nums, 10)
    fill(nums[0..2], 1)
    println(total(nums))
}
```

```output
22
```

- `ref []T` and `ref *T` only read. `ref var []T` and `ref var *T` can change the values too.
- An owner is lent by its name or a part of it, as in `nums[0..2]`. A variable is lent with `&x`.
- A loan can only be a parameter or a variable of a function. It cannot be returned, or be in a struct or a list.

While a loan is still used later, what it lends cannot change, be given away or reach the end of its block. While a `ref var` is, nothing else can use what it lends:

```isimud error
levelDefine: low

import std.memory

fn main() {
    var nums: own []i32 = memory.own::<i32>(4)
    let first: ref []i32 = nums[0..2]
    nums = memory.own::<i32>(8)
    println(first[0])
}
```

```output
error: `nums` cannot change while `first` lends it
 --> main.imud:8:5
  |
8 |     nums = memory.own::<i32>(8)
  |     ^^^^
  = help: `first` is used again in line 9
```

## Owners in structs

A struct can own the next one, which makes a list that is freed as a whole. An owner only leaves a field with [`memory.take`](std-memory-low.md#take), which leaves `null` there:

```isimud
levelDefine: low

import std.memory

struct Node {
    value: i32
    next: own *Node
}

fn own *Node add(first: own *Node, value: i32) {
    return memory.new(Node(value: value, next: first))
}

fn void show(first: ref *Node) {
    var node: ref *Node = first
    while node != null {
        print("{node.value} ")
        node = node.next
    }
    println("")
}

fn main() {
    var list_start: own *Node = null
    for n in 1..=3 { list_start = add(list_start, n) }
    show(list_start)
    list_start = memory.take(list_start.next)
    show(list_start)
}
```

```output
3 2 1 
2 1 
```

## With pointers

Code that needs a pointer, as for C, gets it in `unsafe`. `memory.release` gives the pointer of an owner, and from then on you free it. `memory.adopt` makes an owner of what `alloc` gave:

```isimud
levelDefine: low

import std.memory

fn main() {
    let nums: own []i32 = memory.own::<i32>(3)
    nums[1] = 7
    unsafe {
        let raw: *i32 = memory.release(nums)
        println(raw[1])
        let back: own []i32 = memory.adopt(raw, 3)
        println(len(back))
    }
}
```

```output
7
3
```

`unsafe` does not turn off what this page tells about owners and loans.

## What they cannot do

- An owner leads to what a [pointer](pointers.md) can, or to other owners. It has no lists or strings.
- Lists, maps, arrays, tuples, enums, classes and variables outside functions cannot have owners.
- [Functions for any type](generics.md), functions without a name and other [threads](threads.md) cannot take them.
- A [method](structs.md) gets its struct as a value, so calling one gives away a struct with an owner. Write a function that takes a `ref` instead.
- Two parts of the same memory cannot be lent with `ref var` at once, even if they do not overlap.

Some correct programs are refused because of these rules. They can use pointers.
