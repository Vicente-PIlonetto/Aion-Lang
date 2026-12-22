# Strings

A string is text in UTF-8, between double quotes. Put any expression between `{` and `}` to write its value inside:

```aion body
let name = "Ana"
let year = 2026
print("Hello, {name}! Next year is {year + 1}.")
```

```output
Hello, Ana! Next year is 2027.
```

## Join and compare

`+` joins two strings, `+=` appends to one, and `==` and `!=` compare them:

```aion body
var line = "="
for i in 0..3 {
    line += line
}
print(line)
print(line + ">")
print(line == "========")
```

```output
========
========>
true
```

Only strings can be joined to strings. Turn other values into text with `string(...)`, or put them between braces:

```aion body
print("Total: " + string(42))
print("Total: {42}")
```

```output
Total: 42
Total: 42
```

## Special characters

| Written | Means |
| --- | --- |
| `\n`, `\r`, `\t` | Line feed, carriage return, tab |
| `\"`, `\\` | A quote, a backslash |
| `\{`, `\}` | A brace that does not start or end a value |
| `\0` | The character with code zero |
| `\u{1F980}` | Any Unicode character, by its code |

```aion body
print("A brace: \{ and a crab: \u{1F980}")
```

```output
A brace: { and a crab: 🦀
```

## Memory

You do not free strings. Variables that hold the same text share it, and it is freed when the last one lets go. There is no garbage collector.

A string never changes in place as far as your program can tell. After `b = a`, appending to `b` leaves `a` as it was.

## Not there yet

There is no way to get the length of a string, take a part of it or search in it. The [roadmap](roadmap.md) shows what comes when.
