# std.env at the medium level

Tells what a program was started with, and what the system tells it. Import it with `import std.env`.

| Function | Gives |
| --- | --- |
| [`env.args()`](std-env-medium.md#args) | `list[string]` |
| [`env.get(name, otherwise)`](std-env-medium.md#get) | `string` |
| [`env.has(name)`](std-env-medium.md#get) | `bool` |
| [`env.set(name, value)`](std-env-medium.md#set) |  |
| [`env.remove(name)`](std-env-medium.md#set) |  |

The functions are the same at the [high](std-env-high.md) and [low](std-env-low.md) levels.

## args

`list[string] env.args()` returns what was written after the name of the program, without the name itself: Its elements are strings, so a file that names them also imports [`std.string`](std-string-medium.md).

```isimud
levelDefine: medium

import std.env
import std.string

fn main() {
    var names = env.args()
    if len(names) == 0 { names = ["nobody"] }
    for name in names { println("Hello, {name}!") }
}
```

```arguments
isimud run main.imud Ana "João Silva"
```

```output
Hello, Ana!
Hello, João Silva!
```

A program made with `isimud build` gets them in the same way, as in `build/main Ana "João Silva"`.

- The list is empty if there are none. Check its length before taking an element.
- To get a number from one, convert it: `int(env.args()[0])`. That can fail, as every conversion of a text can.
- An argument that is not UTF-8 text, which some systems allow, is a panic.

## get

`env.get(name)` returns what a variable of the system holds, such as `PATH`. If there is none, it returns the second argument, or an empty text without one. `env.has(name)` tells whether there is one.

```isimud
levelDefine: medium

import std.env

fn main() {
    println(env.get("ISIMUD_COLOR", "blue"))
    println(env.has("ISIMUD_COLOR"))
}
```

```output
blue
false
```

A variable with an empty text is there: `has` gives `true` and `get` gives the empty text.

## set

`env.set(name, value)` changes a variable, and `env.remove(name)` takes it away:

```isimud
levelDefine: medium

import std.env

fn main() throws {
    env.set("ISIMUD_COLOR", "green")
    println(env.get("ISIMUD_COLOR", "blue"))
    env.remove("ISIMUD_COLOR")
    println(env.get("ISIMUD_COLOR", "blue"))
}
```

```output
green
blue
```

- This is for the program itself and for those that it [starts](std-process-medium.md) afterwards. The terminal keeps its own.
- A name that is empty or has a `=` in it is an [error](errors.md).
- In a program with [threads](threads.md), change variables before the first thread starts. C libraries may read them at any time.
