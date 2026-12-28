# std.string at the high level

Works with text: searches, cuts, joins and changes it.

At the high level, strings are always there: `"a" + "b"` and `"{name}"` need no import. Import `std.string` for its functions. At the [medium](std-string-medium.md) and [low](std-string-low.md) levels, strings themselves need it.

| Function | Gives | |
| --- | --- | --- |
| `string.length(text)` | `int` | How many characters the text has |
| `string.find(text, part)` | `int` | The position of the first `part`, or `-1` |
| `string.contains(text, part)` | `bool` | Whether `part` is in the text |
| `string.starts_with(text, part)` | `bool` | Whether the text starts with `part` |
| `string.ends_with(text, part)` | `bool` | Whether the text ends with `part` |
| `string.slice(text, start, end)` | `string` | The characters from `start` up to `end`, without `end` |
| `string.split(text, separator)` | `list[string]` | The parts between separators |
| `string.join(parts, separator)` | `string` | The parts of a list as one text |
| `string.replace(text, old, new)` | `string` | The text with each `old` changed to `new` |
| `string.trim(text)` | `string` | The text without the spaces and line breaks around it |
| `string.upper(text)` | `string` | The text in upper case |
| `string.lower(text)` | `string` | The text in lower case |
| `string.repeat(text, times)` | `string` | The text so many times |
| `string.code(text)` | `int` | The number of the first character in Unicode, or `-1` |
| `string.from_code(code)` | `string` | The character with this number, or an empty text |

None of them can fail.

## Search

```isimud
levelDefine: high

import std.string

text = "bread, milk, eggs"
println(string.length(text))
println(string.find(text, "milk"))
println(string.find(text, "tea"))
println(string.contains(text, "eggs"))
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
levelDefine: high

import std.string

text = "bread, milk, eggs"
println(string.slice(text, 0, 5))
items = string.split(text, ", ")
println(items)
println(string.join(items, " and "))
```

```output
bread
["bread", "milk", "eggs"]
bread and milk and eggs
```

`slice` leaves out what is outside the text instead of failing. `split` with an empty separator gives each character.

## Change

```isimud
levelDefine: high

import std.string

name = string.trim("  José da Silva ")
println(name)
println(string.upper(name))
println(string.lower(name))
println(string.replace(name, "da ", ""))
```

```output
José da Silva
JOSÉ DA SILVA
josé da silva
José Silva
```

A text never changes: each function returns a new one. `replace` changes every place, and nothing if `old` is empty. `upper` and `lower` know the letters of every alphabet, also with accents. A few stay as they are, such as the German `ß`, whose upper case is two letters.
