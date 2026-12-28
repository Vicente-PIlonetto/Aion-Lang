# std.python at the low level

Modules of Python can be used from Isimud. `import python.` before the name of a module is all it takes, for those that come with Python and those that you installed. It works the same at the [high](std-python-high.md) and [medium](std-python-medium.md) levels.

Any use of Python can fail, so the function around it has `throws`, or handles the error with `try`. A file that compares texts also needs [`std.string`](std-string-low.md).

```isimud
levelDefine: low

import python.statistics

fn main() throws {
    let grades: list[f64] = [7.5, 9.0, 6.0];
    println(statistics.mean(grades));
}
```

```output
7.5
```

The first use starts the Python of your computer, which has to be 3.8 or newer. The program looks for it in this order:

1. The program in the variable `ISIMUD_PYTHON`.
2. The `.venv` of the project that the program runs in.
3. The virtual environment in use, if `VIRTUAL_ENV` has one.
4. `python3`, then `python`.

A package such as numpy is installed with [`isimud add python.numpy`](packages.md#packages-of-python-and-javascript) in a project, or with `pip install numpy`, and then `import python.numpy as np` finds it. Whoever runs the program needs Python and the package too. Files such as `prices.py` in the folder where the program runs are modules too: `import python.prices`.

## Ways to import

| Import | Then |
| --- | --- |
| `import python.math` | `math.sqrt(2)` |
| `import python.numpy as np` | `np.zeros(3)` |
| `import python.os.path` | `path.basename(name)` |
| `import python.decimal.{Decimal}` | `Decimal("1.10")` |

If a module of Python and one of Isimud have the same name, as `math` does, give one another name with `as`. A folder of your project named `python` comes before all of this.

## Values of Python

What Python gives stays in Python, and its type here is `python.Object`. Attributes, methods, indexes, operators, comparisons and `for` do what they do there. Arguments can have names, written `name: value`:

```isimud
levelDefine: low

import python.collections
import python.json
import std.python

fn main() throws {
    var words: python.Object = collections.Counter(["the", "cat", "the"]);
    words["cat"] += 1;
    for word, count in words.items() {
        println("{word} {count}");
    }
    println(json.dumps(words, sort_keys: true));
}
```

```output
the 2
cat 2
{"cat": 2, "the": 2}
```

`len` works too. Others, such as `sum` and `sorted`, are in `import python.builtins`. A comparison gives another value of Python, which `if` and `while` take as Python does: an empty list is false. `x == null` tells whether it is `None`.

## From Python to Isimud

Where the type is known, a value of Python becomes one of Isimud: a variable with a type, an argument, a field, or what a function returns.

```isimud
levelDefine: low

import python.json
import std.python

fn main() throws {
    let data: python.Object = json.loads("[3, 1, 2]");
    let numbers: list[i64] = data;
    let first: i64 = data[0];
    println("{numbers} {first + 1}");
}
```

```output
[3, 1, 2] 4
```

| Type | From |
| --- | --- |
| `i64` and the other whole numbers | An `int` that fits |
| `f64` | A `float` or an `int` |
| `decimal` | A `Decimal` or an `int` |
| `bool` | A `bool` |
| `string`, `char` | A `str`. A `char` takes one with a single character |
| `list[T]` | What `for` goes through, except a `str` |
| `map[string, T]` | A `dict` |
| A tuple | A list or tuple with as many values |

Any other value is an error, which `try` handles: the text `"12"` does not become a number by itself. `string(x)`, `i64(x)` and `f64(x)` change it as Python would.

## From Isimud to Python

Numbers, texts, `bool`, `null`, `decimal`, lists, maps and tuples can be arguments, with values of Python among them. A list or map written in the call can mix types, as in `json.dumps([1, "two", null])`. Structs, classes and functions cannot, and the compiler says so.

## Errors

An exception of Python is an [error](errors.md) with its name and message:

```isimud
levelDefine: low

import python.json

fn main() throws {
    try {
        json.loads("[1, 2");
    } catch error {
        println("Not JSON");
    }
}
```

```output
Not JSON
```

## Functions of std.python

`import std.python` gives the type `python.Object` a name in the file, and these functions:

| Function | Gives | |
| --- | --- | --- |
| `python.run(code)` |  | Runs lines of Python. The names they define stay |
| `python.evaluate(code)` | `python.Object` | The value of an expression, which sees those names |
| `python.load(name)` | `python.Object` | A module whose name is only known when the program runs |
| `python.version()` | `python.Object` | The version in use, such as `3.14.2` |
| `python.traceback()` | `python.Object` | Where the last error came from, as Python writes it |

Never put text from others in `run`, `evaluate` or `load`: they run it with all the rights of the program. Give it as an argument of a function instead.

## Limits

- Python runs in a process of its own, so each call takes about 10 millionths of a second. Let one call do the work on a whole list, instead of one call for each element.
- Mistakes in the names of Python are found when the program runs, not when it is compiled.
- Threads share one Python, which answers one of them at a time.
- What Python gives cannot be called where it is made: put it in a variable before `f(3)`.
- Of several indexes, none can be a part: write `m[i, j]`, and `m[builtins.slice(0, 2), 1]` with `import python.builtins`.
- Programs without an operating system cannot use Python.
