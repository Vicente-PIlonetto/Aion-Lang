# Pointers

A pointer holds the address of a value instead of the value. With one, a function can change a variable of its caller, and values can link to each other. Only the low level has pointers.

```isimud
levelDefine: low

fn void swap(a: *i32, b: *i32) {
    unsafe {
        let old: i32 = *a
        *a = *b
        *b = old
    }
}

fn main() {
    var x: i32 = 1
    var y: i32 = 2
    swap(&x, &y)
    println(x)
    println(y)
}
```

```output
2
1
```

- `*i32` is the type of a pointer to an `i32`.
- `&x` gives a pointer to `x`, which must be a `var`, or to a part of one, as in `&point.x`.
- `*a` is what `a` points to. It can be read and written.

A pointer can lead to numbers, `bool`, other pointers, [views](arrays.md#views), and arrays and structs of only these. Lists and strings keep count of who uses them, and a pointer would break the count.

## unsafe

The compiler cannot know if what a pointer points to still exists. So everything that depends on it must be in a block `unsafe`, which marks where to look when memory goes wrong:

```isimud error
levelDefine: low

fn main() {
    var x: i32 = 1
    let p: *i32 = &x
    println(*p)
}
```

```output
error: using what a pointer points to needs `unsafe`
 --> main.imud:6:13
  |
6 |     println(*p)
  |             ^^
  = help: put it in a block, as in `unsafe { ... }`
```

These need it:

- Using what a pointer points to: `*p`, `p.x` and `p[i]`.
- Moving a pointer: `p + 1` and `p - 1`.
- Making a view, as in `p[0..10]`.
- Changing its type, as in `p as *u8`, and making one from an address, as in `4096 as *u8`.

Making a pointer with `&x`, comparing two with `==`, and reading the address with `p as u64` do not.

A pointer to a variable is good only until the block of that variable ends. Returning its address is an error, but nothing detects other uses after that. For values that live longer, take memory with [`std.memory`](std-memory-low.md). [Owners](owners.md) free it by themselves, without `unsafe`.

A function that cannot promise to be safe is declared as `unsafe fn`. Its calls need `unsafe` too, and its body is already such a block.

## null

`null` is a pointer to nothing. Test for it with `==`. Using it stops the program and shows the line, instead of going on with garbage:

```isimud panic
levelDefine: low

fn main() {
    let p: *i32 = null
    println(p == null)
    unsafe { println(*p) }
}
```

```output
true
panic: the pointer is `null` at main.imud:6:22
```

## Structs

`p.x` is short for `(*p).x`. A struct can have a pointer to its own type, which makes a chain of values:

```isimud
levelDefine: low

struct Node {
    value: i32
    next: *Node
}

fn i32 sum(first: *Node) {
    var total: i32 = 0
    var at: *Node = first
    while at != null {
        unsafe {
            total += at.value
            at = at.next
        }
    }
    return total
}

fn main() {
    var last: Node = Node(value: 30, next: null)
    var first: Node = Node(value: 12, next: &last)
    println(sum(&first))
}
```

```output
42
```

## Values side by side

`p[i]` is the value `i` places after `p`, and `p + i` is a pointer to it. A pointer knows no length, so the index is not checked. [Arrays and views](arrays.md) check theirs.

```isimud
levelDefine: low

fn main() {
    var number: u32 = 258
    unsafe {
        let bytes: *u8 = &number as *u8
        println(bytes[0])
        println(bytes[1])
    }
}
```

```output
2
1
```

## Variables outside functions

Low-level files can have variables outside functions. All functions of the file share them, and they last as long as the program:

```isimud
levelDefine: low

let PRIMES: [i32; 4] = [2, 3, 5, 7]
var total: i32 = 0

fn add(value: i32) {
    unsafe { total += value }
}

fn main() {
    for prime in PRIMES { add(prime) }
    unsafe { println(total) }
}
```

```output
17
```

- Their first value must be made of literals, as nothing runs before `main`.
- A `var` needs `unsafe`, since C, a thread or an interrupt can change it at any time. A `let` never changes and does not, unless it has a view, whose elements can change.
- They hold what a pointer can lead to, so no strings or lists.
- Other files do not see them. Give those a public function.

## defer

`defer` runs a statement when the block it is in ends: at its last line, by `return`, `break` or `continue`, or by an [error](errors.md). It keeps what must be undone next to what was done. Several run from the last to the first.

```isimud
levelDefine: low

import std.string

fn void work(stop: bool) {
    println("open")
    defer println("close")
    if stop {
        return
    }
    println("write")
}

fn main() {
    work(false)
    work(true)
}
```

```output
open
write
close
open
close
```

A `return` or `break` cannot leave the statement of a `defer`. A panic does not run it, since a panic ends the program at once.
