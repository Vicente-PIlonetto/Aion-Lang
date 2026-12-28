# Libraries of other languages

A program in Isimud can use what was already written for Python, JavaScript, TypeScript, C and Rust. This page shows how to choose, install and use them. Each language has a page with all the details.

| Language | In the program | What it needs | A call takes about |
| --- | --- | --- | --- |
| [Python](std-python-high.md) | `import python.numpy as np` | Python 3.8 or newer, also where the program runs | 10 millionths of a second |
| [JavaScript and TypeScript](std-javascript-high.md) | `import javascript.lodash` | Node 20 or newer, also where the program runs. For TypeScript, 22.18 | 10 millionths of a second |
| [C](c-and-rust.md) | `extern "C"`, or the file that `isimud bind` writes | Nothing where the program runs, if the library is part of it | As a function of Isimud |
| [Rust](packages.md#rust-of-a-project) | `extern "C"` | Cargo, to build | As a function of Isimud |

Python and JavaScript work at every level. C and Rust are called from low-level files, which the others import.

## Which one to use

1. Look at the [standard library](libraries-high.md) and at [packages of Isimud](packages.md) first. They need nothing else.
2. For data, science and artificial intelligence, Python has the most. For the web and texts, JavaScript has a lot.
3. For what is called millions of times, or for programs that people run without installing anything else, use C or Rust.

## Python

In a [project](command-line.md#projects), `isimud add` installs a package with pip and notes it in `isimud.toml`:

```bash
isimud add python.numpy
```

Then import them. This program uses a module that comes with Python and a file of its own, in the folder where it runs:

```isimud file=main.imud
import python.statistics
import python.text_tools as tools

grades = [7.5, 9.0, 6.0]
mean: float = statistics.mean(grades)
println(mean, tools.initials("ada lovelace", separator: "."))
```

```python file=text_tools.py
def initials(name, separator=""):
    return separator.join(word[0].upper() for word in name.split())
```

```output
7.5 A.L
```

What Python gives stays there until a type asks for it, as `mean: float` does. More is in [std.python](std-python-high.md).

## JavaScript and TypeScript

`isimud add` installs packages of npm too:

```bash
isimud add javascript.lodash
```

This program uses what comes with JavaScript and a file in TypeScript. An argument with a name becomes the object with options that functions there take:

```isimud file=main.imud
import javascript.Intl
import javascript.prices

money = Intl.NumberFormat("en-US", style: "currency", currency: "USD")
total: float = prices.withTax([10, 32.5], rate: 0.2)
println(money.format(total))
```

```ts file=prices.ts
type Options = { rate: number };

export function withTax(prices: number[], options: Options): number {
  const sum = prices.reduce((all, price) => all + price, 0);
  return sum * (1 + options.rate);
}
```

```output
$51.00
```

For something that takes time, such as a request, `await` waits for its result: `page = await fetch(address)`. More is in [std.javascript](std-javascript-high.md).

## C and Rust

`isimud bind` reads the header of a library in C and writes its functions in Isimud. For one that is installed in the system:

```bash
isimud bind /usr/include/sqlite3.h --from sqlite3 -o sqlite3.imud
```

Your own files in C and Rust go in [`isimud.toml`](packages.md#c-of-a-project), and are built with the program. [C and Rust](c-and-rust.md) shows both.

## Several in one program

A value goes from one language to another through a type of Isimud. The compiler refuses to give a value of Python to JavaScript as it is:

```isimud
import python.statistics
import javascript.JSON

ages: map[string, int] = JSON.parse("\{\"Ana\": 30, \"Bia\": 25}")
middle: float = statistics.median(ages.values())
println(JSON.stringify({"people": len(ages), "median": middle}))
```

```output
{"people":2,"median":27.5}
```

## How to install

| What | Command | Where it is noted |
| --- | --- | --- |
| A package of Isimud | `isimud add https://github.com/user/shapes` | `isimud.toml` and `isimud.lock` |
| A package of Python | `isimud add python.numpy` | `isimud.toml` and `python.lock` |
| A package of JavaScript | `isimud add javascript.lodash` | `isimud.toml` and `javascript.lock` |

Keep these files with the project, so that others get the same versions with `isimud fetch`, or by running it. [Packages](packages.md#packages-of-python-and-javascript) has the details. Without a project, install them as always, with `pip install` in an environment that is active, or with `npm install`. A package runs with all the rights of your program, whatever its language, so only install those you trust.

## Make it fast

Python and JavaScript run in processes of their own. Each use of one of their values is a message, and what matters is how many there are, not how much each one carries: a million numbers take a few hundredths of a second in a single call.

- Give a whole list to one function, as `fsum` below, instead of calling one for each element.
- Give a type to what comes back before a loop over it. From then on it is of Isimud.

```isimud
import python.math

numbers = [1.0, 4.0, 9.0]
total = 0.0
for number in numbers:
    total += float(math.sqrt(number))
println(total)

one: float = math.fsum(numbers)
println(one)
```

```output
6.0
14.0
```

## If something goes wrong

| What you see | What to do |
| --- | --- |
| `no Python 3.8 or newer was found` | Install it, or put its path in `ISIMUD_PYTHON` |
| `no Node 20 or newer was found` | Install it, or put its path in `ISIMUD_NODE` |
| `ModuleNotFoundError`, or `no module ... was found` | Install the package with `isimud add`, and run the program in the folder of the project |
| `cannot take a value of type` | Pass numbers, texts, lists or maps, such as the fields of a struct one by one |
| `Python can fail here`, or `JavaScript can fail here` | At the medium and low levels, write `throws` in the function, or use `try` |
