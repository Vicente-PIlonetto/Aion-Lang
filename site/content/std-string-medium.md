# std.string at the medium level

Works with text: searches, cuts, joins and changes it.

Strings at this level come from this library. Import it with `import std.string` to use the type `string` and the functions below. They are the same at the [high](std-string-high.md) and [low](std-string-low.md) levels.

| Function | Gives | |
| --- | --- | --- |
| `string.length(text)` | `int` | How many characters the text has |
| `string.find(text, part)` | `int` | The position of the first `part`, or `-1` |
| `string.contains(text, part)` | `bool` | Whether `part` is in the text |
| `string.starts_with(text, part)` | `bool` | Whether the text starts with `part` |
| `string.ends_with(text, part)` | `bool` | Whether the text ends with `part` |
| `string.slice(text, start, end)` | `string` | The characters from `start` up to `end`, without `end` |
| `string.split(text, separator)` | `list[string]` | The parts between separators |
| `string.chars(text)` | `list[char]` | Each character as a [`char`](strings.md). Also `text.chars()` |
| `string.join(parts, separator)` | `string` | The parts of a list as one text |
| `string.replace(text, old, new)` | `string` | The text with each `old` changed to `new` |
| `string.trim(text)` | `string` | The text without the spaces and line breaks around it |
| `string.upper(text)` | `string` | The text in upper case |
| `string.lower(text)` | `string` | The text in lower case |
| `string.repeat(text, times)` | `string` | The text so many times |
| `string.code(text)` | `int` | The number of the first character in Unicode, or `-1` |
| `string.from_code(code)` | `string` | The character with this number, or an empty text |

None of them can fail.

## What needs the import

At this level a file cannot use strings unless it has `import std.string`. That covers the type `string`, keeping a text in a variable, joining with `+`, comparing, and `{ }` inside a text that is not printed at once:

```isimud error
levelDefine: medium

fn main() {
    let name = "Ana"
    println("Hello, " + name)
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

Without it, a text can still be written, thrown as an [error](errors.md) and passed to a function. `println` writes the parts of a text one by one, without building a string in memory:

```isimud
levelDefine: medium

fn main() {
    for n in 1..=3 {
        println("{n} times 2 is {n * 2}")
    }
}
```

```output
1 times 2 is 2
2 times 2 is 4
3 times 2 is 6
```

## Search

```isimud
levelDefine: medium

import std.string

fn main() {
    let text = "bread, milk, eggs"
    println(string.length(text))
    println(string.find(text, "milk"))
    println(string.find(text, "tea"))
    println(string.contains(text, "eggs"))
}
```

```output
17
7
-1
true
```

Positions count characters from zero, so `é` is one like any other.

## Cut and join

```isimud
levelDefine: medium

import std.string

fn main() {
    let text = "bread, milk, eggs"
    println(string.slice(text, 0, 5))
    let items = string.split(text, ", ")
    println(items)
    println(string.join(items, " and "))
}
```

```output
bread
["bread", "milk", "eggs"]
bread and milk and eggs
```

`slice` leaves out what is outside the text instead of failing. `split` with an empty separator gives each character.

## Change

```isimud
levelDefine: medium

import std.string

fn main() {
    let name = string.trim("  José da Silva ")
    println(name)
    println(string.upper(name))
    println(string.lower(name))
    println(string.replace(name, "da ", ""))
}
```

```output
José da Silva
JOSÉ DA SILVA
josé da silva
José Silva
```

A text never changes: each function returns a new one. `replace` changes every place, and nothing if `old` is empty. `upper` and `lower` know the letters of every alphabet, also with accents. A few stay as they are, such as the German `ß`, whose upper case is two letters.
