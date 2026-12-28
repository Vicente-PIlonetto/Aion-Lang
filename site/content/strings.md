# Strings

<!-- high -->

A string is text in UTF-8, between double quotes. Put any expression between `{` and `}` to write its value inside.

<!-- medium low -->

A string is text in UTF-8, between double quotes. Put any expression between `{` and `}` to write its value inside. To print a text, a file needs nothing else. For every other use, such as a variable that holds one, it needs `import std.string`.

<!-- high -->

```isimud
name = "Ana"
year = 2026
println("Hello, {name}! Next year is {year + 1}.")
```

```output
Hello, Ana! Next year is 2027.
```

<!-- medium -->

```isimud
levelDefine: medium

import std.string

fn main() {
    let name = "Ana"
    let year = 2026
    println("Hello, {name}! Next year is {year + 1}.")
}
```

```output
Hello, Ana! Next year is 2027.
```

<!-- low -->

```isimud
levelDefine: low

import std.string

fn main() {
    let name: string = "Ana"
    let year: i32 = 2026
    println("Hello, {name}! Next year is {year + 1}.")
}
```

```output
Hello, Ana! Next year is 2027.
```

<!-- medium low -->

Without the import, the compiler says what is missing:

<!-- medium -->

```isimud error
levelDefine: medium

fn main() {
    let name = "Ana"
    println(name)
}
```

```output
error: strings need `import std.string` at this level
 --> main.imud:4:9
  |
4 |     let name = "Ana"
  |         ^^^^
  = help: without it, text can only be printed, thrown or passed on
```

<!-- low -->

```isimud error
levelDefine: low

fn main() {
    let name: string = "Ana"
    println(name)
}
```

```output
error: strings need `import std.string` at this level
 --> main.imud:4:15
  |
4 |     let name: string = "Ana"
  |               ^^^^^^
  = help: without it, text can only be printed, thrown or passed on
```

<!-- all -->

## Join and compare

`+` joins two strings, `+=` appends to one, and `==` and `!=` compare them:

<!-- high -->

```isimud
line = "="
for i in 0..3:
    line += line
println(line)
println(line + ">")
println(line == "========")
```

```output
========
========>
true
```

<!-- medium -->

```isimud
levelDefine: medium

import std.string

fn main() {
    var line = "="
    for i in 0..3 {
        line += line
    }
    println(line)
    println(line + ">")
    println(line == "========")
}
```

```output
========
========>
true
```

<!-- low -->

```isimud
levelDefine: low

import std.string

fn main() {
    var line: string = "="
    for i in 0..3 {
        line += line
    }
    println(line)
    println(line + ">")
    println(line == "========")
}
```

```output
========
========>
true
```

<!-- all -->

Only strings can be joined to strings. Turn other values into text with `string(...)`, or put them between braces:

<!-- high -->

```isimud
println("Total: " + string(42))
println("Total: {42}")
```

```output
Total: 42
Total: 42
```

<!-- medium -->

```isimud
levelDefine: medium

import std.string

fn main() {
    println("Total: " + string(42))
    println("Total: {42}")
}
```

```output
Total: 42
Total: 42
```

<!-- low -->

```isimud
levelDefine: low

import std.string

fn main() {
    println("Total: " + string(42))
    println("Total: {42}")
}
```

```output
Total: 42
Total: 42
```

<!-- all -->

## Special characters

| Written | Means |
| --- | --- |
| `\n`, `\r`, `\t` | Line feed, carriage return, tab |
| `\"`, `\\` | A quote, a backslash |
| `\{`, `\}` | A brace that does not start or end a value |
| `\0` | The character with code zero |
| `\u{1F980}` | Any Unicode character, by its code |

<!-- high -->

```isimud
println("A brace: \{ and a crab: \u{1F980}")
```

```output
A brace: { and a crab: 🦀
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    println("A brace: \{ and a crab: \u{1F980}")
}
```

```output
A brace: { and a crab: 🦀
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    println("A brace: \{ and a crab: \u{1F980}")
}
```

```output
A brace: { and a crab: 🦀
```

<!-- all -->

<!-- medium low -->

## A single character

A `char` is one character of Unicode, between single quotes. It takes 4 bytes and no memory of its own, so it is lighter than a text with one character. `text.chars()` gives those of a text, while `for c in text` gives a string for each:

<!-- medium -->

```isimud
levelDefine: medium

import std.string

fn string kind(c: char) {
    return match c {
        'a'..='z', 'A'..='Z' => "letter"
        '0'..='9' => "digit"
        else => "other"
    }
}

fn main() {
    for c in "a7!".chars() {
        println("{c} -> {kind(c)}")
    }
    let next = char(int('a') + 1)
    println(string(next) + "!")
}
```

```output
a -> letter
7 -> digit
! -> other
b!
```

`int(c)` is the number of the character in Unicode, and `char(n)` the character with that number, which stops the program if there is none. So `int('5')` is 53, while `int("5")` is 5.

<!-- low -->

```isimud
levelDefine: low

import std.string

fn bool is_digit(c: char) {
    return c >= '0' && c <= '9';
}

fn main() {
    let text: string = "a7é";
    for c in text.chars() {
        println("{c} {c as u32} {is_digit(c)}");
    }
    let next: char = ('a' as u32 + 1) as char;
    println(next);
}
```

```output
a 97 false
7 55 true
é 233 false
b
```

`c as u32` is the number of the character in Unicode, and `n as char` the character with that number, which stops the program if there is none.

<!-- medium low -->

`char`s can be compared, be the keys of a [map](maps.md) and the cases of a `match`. The escapes above also work in them, as in `'\n'`, and a brace needs none.

<!-- all -->

## Memory

You do not free strings. Variables that hold the same text share it, and it is freed when the last one lets go. There is no garbage collector.

A string never changes in place as far as your program can tell. After `b = a`, appending to `b` leaves `a` as it was.

## Search, cut and change

<!-- high -->

[`std.string`](std-string.md) has functions for that:

<!-- medium low -->

[`std.string`](std-string.md) also has functions for that:

<!-- high -->

```isimud
import std.string

name = "ana"
println(string.length(name))
println(string.upper(string.slice(name, 0, 1)) + string.slice(name, 1, 3))
```

```output
3
Ana
```

<!-- medium -->

```isimud
levelDefine: medium

import std.string

fn main() {
    let name = "ana"
    println(string.length(name))
    println(string.upper(string.slice(name, 0, 1)) + string.slice(name, 1, 3))
}
```

```output
3
Ana
```

<!-- low -->

```isimud
levelDefine: low

import std.string

fn main() {
    let name: string = "ana"
    println(string.length(name))
    println(string.upper(string.slice(name, 0, 1)) + string.slice(name, 1, 3))
}
```

```output
3
Ana
```
