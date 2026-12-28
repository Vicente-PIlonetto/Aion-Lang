# Practice: memory

Activities about pointers, arrays, views and `defer`. Only the low level has them.

Write each program in a file and start it with `isimud run`. Compare what it prints with what is here, and only then look at the solution. There are other good ways to write most of them.

What you finish is kept in this browser.

## Follow a pointer

```isimud predict
levelDefine: low

fn main() {
    var a: i32 = 1;
    var b: i32 = 10;
    var p: *i32 = &a;
    unsafe {
        *p += 5;
        p = &b;
        *p += 5;
    }
    println("{a} {b}");
}
```

```output
6 15
```

## Wait until the end

```isimud predict
levelDefine: low

fn main() {
    defer println("first");
    defer println("second");
    for n in 0..2 {
        defer println("end of {n}");
        println("start of {n}");
    }
    println("last line");
}
```

```output
start of 0
end of 0
start of 1
end of 1
last line
second
first
```

## Change through a view

```isimud predict
levelDefine: low

fn main() {
    var data: [i32; 4] = [1, 2, 3, 4];
    let copy: [i32; 4] = data;
    unsafe {
        let middle: []i32 = data[1..3];
        middle[0] = 20;
        println(len(middle));
    }
    println(data);
    println(copy);
}
```

```output
2
[1, 20, 3, 4]
[1, 2, 3, 4]
```

## Swap two variables

Write a function `swap` that exchanges the values of two variables of its caller. Start with 3 and 8, and print both after the call.

```hint
The function needs the addresses, so its parameters are `*i32`. Keep one value in a variable while you change the first.
```

```isimud solution
levelDefine: low

fn swap(a: *i32, b: *i32) {
    unsafe {
        let old: i32 = *a;
        *a = *b;
        *b = old;
    }
}

fn main() {
    var left: i32 = 3;
    var right: i32 = 8;
    swap(&left, &right);
    println("{left} {right}");
}
```

```output
8 3
```

## Turn an array around

Write a function that takes a view and puts its elements in the opposite order, without a second array. Use it with `[1, 2, 3, 4, 5]`.

```hint
Exchange the first with the last, then the second with the one before the last, and stop in the middle.
```

```isimud solution
levelDefine: low

fn turn_around(items: []i32) {
    var start: i64 = 0;
    var end: i64 = len(items) - 1;
    while start < end {
        let old: i32 = items[start];
        items[start] = items[end];
        items[end] = old;
        start += 1;
        end -= 1;
    }
}

fn main() {
    var numbers: [i32; 5] = [1, 2, 3, 4, 5];
    unsafe { turn_around(numbers[..]); }
    println(numbers);
}
```

```output
[5, 4, 3, 2, 1]
```

## Take memory and give it back

Take room for ten numbers with `std.memory`, fill it with the squares of 0 to 9, and print their sum. The memory has to be given back.

```hint
Write the `defer` with `memory.free` right after `memory.alloc`, so that it cannot be forgotten.
```

```isimud solution
levelDefine: low

import std.memory

fn main() {
    unsafe {
        let squares: *i32 = memory.alloc::<i32>(10);
        defer memory.free(squares);
        for n in 0..10 { squares[n] = n * n; }
        var sum: i32 = 0;
        for n in 0..10 { sum += squares[n]; }
        println(sum);
    }
}
```

```output
285
```
