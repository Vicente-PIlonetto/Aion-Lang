# Levels

Isimud can be written in three ways. The first line of a file chooses one:

| First line | Blocks | Variables |
| --- | --- | --- |
| `levelDefine: high`, or nothing | Indentation, as in Python | Created by assigning to them |
| `levelDefine: medium` | Braces | Declared with `let` or `var` |
| `levelDefine: low` | Braces | Declared, always with their type |

`levelDefine: <low>`, `level_define: low`, `LevelDefine: low` and `defineLevel: low` mean the same. Only comments can come before this line.

The level changes how a file is written and how it divides and counts from the end of a list. Checks are the same, so choosing one costs no safety.

## Choose one to learn

Each level has its own lessons, with every example written for it. You need only one to start, and can switch at the top of any lesson:

| Level | Choose it if you | Lessons | In short |
| --- | --- | --- | --- |
| High | Are new to programming, or like Python | [Start](first-program-high.md) | [Syntax](syntax-high.md) |
| Medium | Want to say what can change and see where each block ends | [Start](first-program-medium.md) | [Syntax](syntax-medium.md) |
| Low | Know Rust or C, or need the size of every value | [Start](first-program-low.md) | [Syntax](syntax-low.md) |

## The same program three times

High, for programs that are quick to write and read:

```isimud
println(sum(4))

fn sum(limit: int):
    total = 0
    for i in 1..=limit:
        if i != 3 and i > 0:
            total += i
    return total
```

```output
7
```

Medium, for when you want to say what can change:

```isimud
levelDefine: medium

fn main() {
    println(sum(4))
}

fn int sum(limit: int) {
    var total = 0
    for i in 1..=limit {
        if i != 3 && i > 0 {
            total += i
        }
    }
    return total
}
```

```output
7
```

Low, for code where the size of every value matters:

```isimud
levelDefine: low

fn main() {
    println(sum(4))
}

fn i32 sum(limit: i32) {
    var total: i32 = 0
    for i in 1..=limit {
        if i != 3 && i > 0 {
            total += i
        }
    }
    return total
}
```

```output
7
```

The low level also has [pointers](pointers.md) and [arrays of a fixed size](arrays.md). With [`std.memory`](std-memory-low.md), a program takes memory and gives it back itself, or has [owners](owners.md) do it. It can also call [C and Rust](c-and-rust.md), and run [without an operating system](kernels.md).

## Use them together

Files of different levels can [import](modules.md) each other. Write most of a program at the high level and move only the parts that need it to another:

```isimud file=main.imud
import colors

println(colors.mix(200, 100))
```

```isimud file=colors.imud
levelDefine: low

public fn u8 mix(a: u8, b: u8) {
    let total: u16 = a as u16 + b as u16
    return (total / 2) as u8
}
```

```output
150
```

[`isimud convert`](command-line.md#change-the-level-of-a-file) writes a file at another level for you.

## What changes

| | High | Medium and low |
| --- | --- | --- |
| Block | `if a:` and indented lines | `if a { }` |
| Otherwise, if | `elif b:` | `else if b { }` |
| Empty block | `pass` | `{ }` |
| Case of a `match` | `Circle(r): return r` | `Circle(r) => return r` |
| Strings | Always there | Need [`import std.string`](std-string-medium.md), except to print a text |
| Report an error | `raise "text"` | `throw "text"`, in a function with `throws` |
| Handle an error | `try:`, `except error:` and `finally:` | `try { } catch error { } finally { }` |
| And, or, not | `and`, `or`, `not` | `&&`, `\|\|`, `!` |
| Comment | `#` | `//` and `/* */` |
| `7 / 2` | `3.5` | `3` |
| `-7 / 2` | `-3.5` | `-3`, cut off |
| `-7 // 2` | `-4`, rounded down | `//` starts a comment |
| `-7 % 2` | `1` | `-1` |
| `items[-1]` | The last element | Stops the program |
| Usual types of numbers | `int`, `float` | The same at medium. Low has only names with a size, such as `i32` and `f64` |
| Convert a number | `u8(x)` | The same at medium, `x as u8` at low |
| Number in a text | `int(text)` | The same at medium, `text.parse::<i32>()` at low |
| New variable | `x = 1`, `x: u8 = 1` | `var x = 1`, `let x = 1` |
| Start of the program | Statements outside functions, or `main` | `main` |
| Parameters | Can change, and can leave out their type | Cannot change, and need a type |
| Type of a result | Found from the first `return`, or written at the end, as in `fn half(n: int) -> int:` | Written before the name, as in `fn int half(n: int)` |

`!` binds tighter than a comparison, and `not` does not: `not a == b` means `not (a == b)`.

In medium and low files, a variable lives until the end of the block that declares it. In high files it can also be used [after an `if`](variables.md) in which every path sets it.

## Reserved words in Portuguese and Spanish

`import language.portuguese` or `import language.spanish` gives a file its reserved words in that language, at any level. It comes before other code:

```isimud
import language.portuguese

fn situação(nota: float):
    se nota >= 7: retorne "aprovado"
    senao se nota >= 5: retorne "recuperação"
    senao: retorne "reprovado"

para nota em [8.5, 6.0, 3.0]:
    println(situação(nota))
```

```output
aprovado
recuperação
reprovado
```

The words in English still work there. They have no accents. If you write one, as in `senão`, it works too, and [`isimud fmt`](command-line.md) takes it out. The names of types and of the library stay the same. The errors of the compiler are in the language of the file.

| English | Portuguese | Spanish |
| --- | --- | --- |
| `abstract` | `abstrata` | `abstracta` |
| `and` | `e` | `y` |
| `as` | `como` | `como` |
| `async` | `assincrona` | `asincrona` |
| `await` | `espere` | `espera` |
| `break` | `pare` | `rompe` |
| `catch` | `capture` | `captura` |
| `class` | `classe` | `clase` |
| `const` | `constante` | `constante` |
| `continue` | `continue` | `continua` |
| `defer` | `adie` | `aplaza` |
| `elif` | `senao se` | `sino si` |
| `else` | `senao` | `sino` |
| `enum` | `enumeracao` | `enumeracion` |
| `except` | `capture` | `captura` |
| `extern` | `externa` | `externa` |
| `false` | `falso` | `falso` |
| `finally` | `finalmente` | `finalmente` |
| `fn` | `fn` | `fn` |
| `for` | `para` | `para` |
| `if` | `se` | `si` |
| `import` | `importe` | `importa` |
| `in` | `em` | `en` |
| `interface` | `interface` | `interfaz` |
| `let` | `seja` | `sea` |
| `loop` | `repita` | `repite` |
| `match` | `escolha` | `segun` |
| `namespace` | `espaco` | `espacio` |
| `not` | `nao` | `no` |
| `null` | `nulo` | `nulo` |
| `or` | `ou` | `o` |
| `pass` | `passe` | `pasa` |
| `private` | `privado` | `privado` |
| `protected` | `protegido` | `protegido` |
| `public` | `publico` | `publico` |
| `raise` | `lance` | `lanza` |
| `return` | `retorne` | `devuelve` |
| `struct` | `estrutura` | `estructura` |
| `throw` | `lance` | `lanza` |
| `throws` | `lanca` | `arroja` |
| `true` | `verdadeiro` | `verdadero` |
| `try` | `tente` | `intenta` |
| `unsafe` | `inseguro` | `inseguro` |
| `var` | `variavel` | `variable` |
| `while` | `enquanto` | `mientras` |

The words for `and`, `or` and `not` are only for high-level files, where a variable cannot be called `e` in Portuguese, or `y` or `o` in Spanish. Fields can: `point.y` works.
