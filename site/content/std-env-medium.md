# std.env at the medium level

Tells what a program was started with. Import it with `import std.env`.

| Function | Gives |
| --- | --- |
| [`env.args()`](std-env-medium.md#args) | `list[string]` |

The function is the same at the [high](std-env-high.md) and [low](std-env-low.md) levels.

## args

`env.args() -> list[string]` returns what was written after the name of the program, without the name itself: Its elements are strings, so a file that names them also imports [`std.string`](std-string-medium.md).

```aion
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
aion run main.aion Ana "João Silva"
```

```output
Hello, Ana!
Hello, João Silva!
```

A program made with `aion build` gets them in the same way, as in `build/main Ana "João Silva"`.

- The list is empty if there are none. Check its length before taking an element.
- To get a number from one, convert it: `int(env.args()[0])`. That can fail, as every conversion of a text can.
- An argument that is not UTF-8 text, which some systems allow, is a panic.
