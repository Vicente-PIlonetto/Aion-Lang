# Arrays and views

An array holds a fixed number of values inside the variable itself. A view is a pointer together with a length, and gives access to values that are somewhere else. Only the low level has them.

```isimud
levelDefine: low

fn i64 sum(values: []u8) {
    var total: i64 = 0
    for value in values {
        total += value as i64
    }
    return total
}

fn main() {
    var data: [u8; 4] = [1, 2, 3, 4]
    data[0] = 10
    println(data)
    unsafe { println(sum(data[1..])) }
}
```

```output
[10, 2, 3, 4]
9
```

- `[u8; 4]` is the type of an array of four `u8`.
- `[]u8` is the type of a view of any number of them.

Both can hold numbers, `bool`, pointers, views, and arrays and structs of only these. For strings, or a number of values that changes, use a [list](lists.md).

## Arrays

`[0; 64]` is an array with the same value 64 times. The length is a number written in the program, or the name of a [constant](constants.md).

An array is copied as a whole, like a number: when it goes to another variable, into a function or into a struct. It takes no memory from the system, which makes it good for small buffers. One can take up to 256 KiB, as it is kept in the stack. For more, use [`memory.alloc`](std-memory-low.md#alloc).

```isimud
levelDefine: low

struct Packet {
    kind: i32
    data: [u8; 3]
}

fn main() {
    var first: Packet = Packet(kind: 1, data: [0; 3])
    let second: Packet = first
    first.data[2] = 7
    println(first)
    println(second)
    println(first == second)
    var grid: [[i32; 3]; 2] = [[0; 3]; 2]
    grid[1][0] = 5
    println(grid)
}
```

```output
Packet(kind: 1, data: [0, 0, 7])
Packet(kind: 1, data: [0, 0, 0])
false
[[0, 0, 0], [5, 0, 0]]
```

Indexes are checked. One outside the array stops the program and shows the line:

```isimud panic
levelDefine: low

fn main() {
    var data: [i32; 2] = [1, 2]
    for i in 0..3 {
        println(data[i])
    }
}
```

```output
1
2
panic: index out of range at main.imud:6:22
```

`len(data)` gives the length, and `for value in data` goes through the values.

## Views

`data[1..3]` is a view of the second and third values of `data`. Each end can be left out, so `data[..]` is all of it. A view copies nothing: a change through it is a change of the original.

```isimud
levelDefine: low

fn void fill(values: []i32, with: i32) {
    for i in 0..len(values) {
        values[i] = with
    }
}

fn main() {
    var data: [i32; 5] = [0; 5]
    unsafe { fill(data[1..4], 8) }
    println(data)
}
```

```output
[0, 8, 8, 8, 0]
```

Making a view needs [`unsafe`](pointers.md#unsafe), because nothing detects if the view is used after the array is gone. Returning a view of a variable of the function is an error. Using a view does not need it, since its indexes are checked.

A pointer gives a view too, as in `p[0..count]`. Here the end is needed, since a pointer knows no length. A part of a view is a view and needs no `unsafe`.

`==` compares the values of two views, not where they are.

## Text as bytes

`b"text"` is a view of the UTF-8 bytes of a text. It needs no [`std.string`](std-string-low.md). Braces have no meaning inside it.

```isimud
levelDefine: low

fn main() {
    let word: []u8 = b"caf\u{e9}"
    println(word)
    println(len(word))
}
```

```output
[99, 97, 102, 195, 169]
5
```

The bytes are in the program itself, so the view is always good. They are there only once: if the program changes them, the same `b"text"` has the changed bytes the next time it runs.

[`std.io`](std-io-low.md#read) reads and writes files through views of bytes.
