# Packages

A [project](command-line.md#projects) can use code of other projects, and build the C and Rust files that it has. All of it is in `aion.toml`.

## Make a library

A project that others can use has a `lib` instead of a `main`, or both:

```bash
aion new shapes --lib
```

`lib` names the file that others import. They can use what it declares with `public`. This is a whole library, with two files and a program that uses it:

```aion file=app/src/main.aion
import shapes
import shapes.circle

println(shapes.square(4))
println(circle.area(2))
```

```toml file=app/aion.toml
[package]
name = "app"

[dependencies]
shapes = { path = "../shapes" }
```

```toml file=shapes/aion.toml
[package]
name = "shapes"
version = "1.0.0"
lib = "src/lib.aion"
```

```aion file=shapes/src/lib.aion
public fn square(side: int): return side * side
```

```aion file=shapes/src/circle.aion
public fn area(radius: int): return 3 * radius * radius
```

```output
16
12
```

`import shapes` leads to its `lib`, and `import shapes.circle` to another file next to that one. The names of two files never get in the way of each other, even if the program has a `circle.aion` too.

`aion test` and `aion check` work in a library. There is nothing to run in it.

## Use a package

| Command | What it does |
| --- | --- |
| `aion add ../shapes` | Uses a package from a folder |
| `aion add https://github.com/user/shapes` | Uses a package from a Git repository |
| `aion remove shapes` | Stops using it |
| `aion fetch` | Downloads what is missing. `run`, `build`, `test` and `check` do that too |
| `aion fetch --update` | Looks for newer commits |

`aion add` takes these options:

| Option | What it does |
| --- | --- |
| `--tag v1.0` | Uses a tag. There is also `--branch`, and `--rev` for a commit. Without them it is the main branch |
| `--name geo` | Imports the package by another name |
| `--allow-build` | Lets its Rust code be built. [Read why](#rust-of-a-project) first |

They write what you could also write yourself:

```toml
[dependencies]
shapes = { path = "../shapes" }
json = { git = "https://github.com/user/json", tag = "v1.2.0" }
```

A package only sees the packages in its own `aion.toml`, and so does your project. There is no registry of packages of AION yet.

## Versions stay the same

`aion.lock` has the commit of each package from Git. Keep it with the project, so that everyone builds the same code. Only `aion fetch --update`, or a change of the dependency itself, picks another commit.

A program can have only one package of each name. If two packages want different versions of a third one, that is an error, and they have to agree.

Downloads go to a folder of your user, next to the [compiled runtime](command-line.md#environment), and are shared by all projects. `AION_PACKAGES` chooses another folder.

## Packages of Python and JavaScript

`aion add` also installs packages of pip and npm, for [use in the program](other-languages.md):

| Command | What it does |
| --- | --- |
| `aion add python.numpy` | Installs a package of Python |
| `aion add javascript.lodash` | Installs a package of JavaScript |
| `aion add python.numpy --version 2.1.0` | The same, in a version that you choose. `">=2.1"` and the like work too |
| `aion remove python.numpy` | Takes it out |

They have tables of their own in `aion.toml`, with the versions that pip and npm understand:

```toml
[python]
numpy = ">=2.1.0"
zstandard = { version = "0.23.0", allow-build = true }

[javascript]
lodash = "^4.17.21"
"@types/node" = "*"
```

- The packages go to `.venv` and `node_modules` in the project, which editors know. If one of these folders is yours already, AION leaves it as it is and says so.
- `python.lock` and `javascript.lock` have the exact versions of everything. Keep them with the project. `aion run` and the other commands install what is missing by them, and `aion fetch --update` looks for newer ones.
- Run the program in the folder of the project, or in one inside it, so that it finds them.
- Code of a package does not run while it is installed. If a package needs it, pip or npm fails, or the package does not work: `--allow-build` allows it for that one.
- If the project has a `package.json`, npm takes care of its packages, with `npm install`.

## C of a project

```toml
[c]
sources = ["native/*.c"]
include = ["native/include"]
libraries = ["m"]
```

| Key | What it has |
| --- | --- |
| `sources` | The C and assembly files to build. `*` stands for anything in the name of a file |
| `include` | Folders where `#include` looks |
| `libraries` | Libraries installed in the system. `m` works on Windows too, where it is part of the C library |

A low-level file declares the functions in a block `extern "C"` without `from`, and [calls them](c-and-rust.md) as any other. This program has all its parts:

```aion file=src/main.aion
levelDefine: low

extern "C" {
    fn i32 twice(x: i32);
}

fn main() {
    unsafe { println(twice(21)); }
}
```

```toml file=aion.toml
[package]
name = "app"

[c]
sources = ["native/*.c"]
```

```c file=native/twice.c
#include <stdint.h>

int32_t twice(int32_t x) { return x * 2; }
```

```output
42
```

AION builds a file again only if it, a header that it uses or the compiler changed. C++ is not supported yet.

## Rust of a project

```toml
[rust]
crates = ["native/fast"]
```

Each folder has a `Cargo.toml`. AION builds it with Cargo as a static library, whatever its `crate-type` is, and with `--release` if the program is. The functions need `#[unsafe(no_mangle)]` and `extern "C"`, as in [Call Rust](c-and-rust.md#call-rust). This needs Rust on your computer, and works only for programs with an operating system.

> Cargo can run any code while it builds. A package from Git with Rust in it, or one that it brings along, is only built if your project says that you trust it:

```toml
[dependencies]
fast = { git = "https://github.com/user/fast", allow-build = true }
```

This is not a sandbox: a program that uses a package runs all its code with your rights, whatever language it is in.

## Delete what was built

Everything that a project builds goes to its folder `build`. `aion clean` deletes it.
