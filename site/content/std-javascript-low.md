# std.javascript at the low level

Modules of JavaScript and TypeScript can be used from Isimud. `import javascript.` before the name of a module is all it takes, for those that come with Node, the packages of npm that you installed, and your own files. It works the same at the [high](std-javascript-high.md) and [medium](std-javascript-medium.md) levels.

Any use of JavaScript can fail, so the function around it has `throws`, or handles the error with `try`. A file that compares texts also needs [`std.string`](std-string-low.md).

```isimud
levelDefine: low

import javascript.path

fn main() throws {
    println(path.extname("photos/cat.png"));
}
```

```output
.png
```

The first use starts the Node of your computer, which has to be 20 or newer: the program in the variable `ISIMUD_NODE`, or else `node`. Whoever runs the program needs Node too.

## Ways to import

| Import | Then |
| --- | --- |
| `import javascript.path` | `path.join("a", "b")` |
| `import javascript.fs.promises` | `promises.readFile(name)`, of the module `fs/promises` |
| `import javascript.lodash as _` | `_.chunk(items, 2)` |
| `import javascript.date_fns` | The package `date-fns`, as a name here cannot have a `-` |
| `import javascript.url.{URL}` | `URL("https://isimud.dev")` |
| `import javascript.Math` | `Math.sqrt(2)`, as for all that JavaScript has without an import |
| `import javascript.prices` | What the file `prices.js` or `prices.ts` exports |

A name is looked for among the files in the folder where the program runs, then the modules of Node and the packages in `node_modules`, and at last what is there without an import. A package is installed there with [`isimud add javascript.lodash`](packages.md#packages-of-python-and-javascript) in a project, or with `npm install lodash`. For a name that cannot be written, such as `@scope/name`, there is [`javascript.load`](#functions-of-std-javascript). A folder of your project named `javascript` comes before all of this.

If something is not among what a module exports, it is looked for in what it exports by default. Calling the module calls that.

## TypeScript

Files that end in `.ts` are modules too, with Node 22.18 or newer. Node runs them without checking their types, which `tsc` does.

```isimud file=main.imud
levelDefine: low

import javascript.shop.{Cart}
import std.javascript

fn main() throws {
    let cart: javascript.Object = Cart("Ana");
    cart.add("pen", price: 2.5, count: 4);
    let total: f64 = cart.total();
    println("{cart.owner} {total}");
}
```

```ts file=shop.ts
type Line = { price: number; count: number };

export class Cart {
  owner: string;
  lines: Line[] = [];

  constructor(owner: string) {
    this.owner = owner;
  }

  add(name: string, line: Line): void {
    this.lines.push(line);
  }

  total(): number {
    return this.lines.reduce((sum, line) => sum + line.price * line.count, 0);
  }
}
```

```output
Ana 10.0
```

## Values of JavaScript

What JavaScript gives stays there, and its type here is `javascript.Object`. Attributes, methods, indexes, operators and `for` do what they do there:

```isimud
levelDefine: low

import javascript.JSON
import javascript.Map
import std.javascript

fn main() throws {
    var stock: javascript.Object = Map();
    stock["pen"] = 3;
    stock["pen"] += 2;
    var order: javascript.Object = JSON.parse("\{\"item\": \"pen\", \"sizes\": [2, 1]}");
    order.total = stock[order.item] * 2;
    for size in order.sizes {
        println(size);
    }
    println(JSON.stringify(order, null, 2));
}
```

```output
2
1
{
  "item": "pen",
  "sizes": [
    2,
    1
  ],
  "total": 10
}
```

- Classes are called without `new`, as in `Map()` or `Date(2027, 0, 1)`.
- Arguments with names become an object at the end, which is how functions of JavaScript take options: `f(1, size: 2)` calls `f(1, { size: 2 })`.
- `==` is the `===` of JavaScript. `x == null` is also true for `undefined`.
- Below zero, an index of a list counts from the end. With a `Map`, an index is a key.
- `in` looks for a value in a list, a text or a `Set`, and for a key in a `Map` or an object.
- `if` and `while` take values as JavaScript does, so an empty list is true.
- `len` works too. Others, such as `sum` and `sorted`, are in [`std.javascript`](#functions-of-std-javascript).

## Promises

`await` waits for a promise and gives its result, in any function:

```isimud
levelDefine: low

import javascript.timers.promises

fn main() throws {
    println("Waiting");
    println(await promises.setTimeout(10, "Done"));
}
```

```output
Waiting
Done
```

JavaScript only goes on while the program waits for something from it. A server written in JavaScript answers during an `await`, and not while the program does something else. When the program ends, what JavaScript still has to do is done first.

## From JavaScript to Isimud

Where the type is known, a value of JavaScript becomes one of Isimud: a variable with a type, an argument, a field, or what a function returns.

```isimud
levelDefine: low

import javascript.JSON
import std.javascript

fn main() throws {
    let data: javascript.Object = JSON.parse("[3, 1, 2]");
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
| `i64` and the other whole numbers | A `number` without a fraction, or a `bigint`, that fits |
| `f64` | A `number` |
| `bool` | A `boolean` |
| `string`, `char` | A `string`. A `char` takes one with a single character |
| `list[T]` | An array, a `Set` or anything else that `for` goes through, except a text |
| `map[string, T]` | An object or a `Map` |
| A tuple | An array with as many values |

Any other value is an error, which `try` handles: the text `"12"` does not become a number by itself. `i64(x)` and `f64(x)` change it, and `string(x)` writes any value.

## From Isimud to JavaScript

Numbers, texts, `bool`, `null`, lists, maps and tuples can be arguments, with values of JavaScript among them. A map whose keys are texts becomes an object, and any other a `Map`. A whole number that a `number` cannot hold exactly, above 9007199254740991, becomes a `bigint`.

Structs, classes, functions and `decimal` cannot, and the compiler says so. For a function that JavaScript calls, write it in a file of JavaScript, or with `javascript.evaluate("(x) => x * 2")`.

## Errors

An exception of JavaScript is an [error](errors.md) with its name and message:

```isimud
levelDefine: low

import javascript.JSON

fn main() throws {
    try {
        JSON.parse("[1, 2");
    } catch error {
        println("Not JSON");
    }
}
```

```output
Not JSON
```

## Functions of std.javascript

`import std.javascript` gives the type `javascript.Object` a name in the file, and these functions:

| Function | Gives | |
| --- | --- | --- |
| `javascript.run(code)` |  | Runs lines of JavaScript. The names they define stay |
| `javascript.evaluate(code)` | `javascript.Object` | The value of an expression, which sees those names |
| `javascript.load(name)` | `javascript.Object` | A module by its name in JavaScript, such as `node:path` or `@scope/name` |
| `javascript.version()` | `javascript.Object` | The version of Node in use, such as `24.11.0` |
| `javascript.traceback()` | `javascript.Object` | Where the last error came from, as JavaScript writes it |

These do what the high level writes in another way:

| Function | Gives |
| --- | --- |
| `sum(x)`, `max(x)`, `min(x)`, `sorted(x)`, `reversed(x)`, `to_list(x)` | What a list has together, its ends, or a new list |
| `enumerate(x)`, `zip(x, y)` | Pairs, for a `for` |
| `abs(x)`, `round(x, digits)`, `floor_divide(x, y)`, `power(x, y)` | Numbers |
| `chr(x)`, `ord(x)` | A character by its number, and the other way |
| `has(x, item)` | Whether something is in a list, a text, a `Set`, a `Map` or an object |
| `part(x, start, end, step)` | Each `step`-th value. The ends can be `null` |

Never put text from others in `run`, `evaluate` or `load`: they run it with all the rights of the program. Give it as an argument of a function instead.

## Limits

- Node runs in a process of its own, so each call takes about 10 millionths of a second. Let one call do the work on a whole list, instead of one call for each element.
- Mistakes in the names of JavaScript are found when the program runs, not when it is compiled. Types of TypeScript are not known here.
- Threads share one JavaScript, which answers one of them at a time, also during an `await`.
- What JavaScript gives cannot be called where it is made: put it in a variable before `f(3)`.
- Programs without an operating system cannot use JavaScript.
