# C and Rust

A program can call functions of C, and of any language that can make functions for C, such as Rust. C can call functions of AION too. Only low-level files can do it. The other levels call a low-level function that does.

## Call C

A block `extern "C"` declares functions that are written in C. These are of the C library, which every program already has:

```aion
levelDefine: low

extern "C" {
    fn i32 abs(x: i32)
    fn u64 strlen(text: *u8)
}

fn main() {
    let name: []u8 = b"AION\0"
    unsafe {
        println(abs(-5))
        println(strlen(name as *u8))
    }
}
```

```output
5
4
```

- The calls need [`unsafe`](pointers.md#unsafe). The compiler believes the declaration, and a wrong one breaks the program.
- Texts of C end with a byte `0`, so write `\0` at the end of the bytes.
- `...` as the last parameter takes any number of values, as in `fn i32 printf(format: *u8, ...)`.

## Your own C files

`from` names what has the functions. A C file is compiled together with the program:

```aion file=main.aion
levelDefine: low

extern "C" from "shapes.c" {
    fn grow(shape: *Shape, by: f64)
}

struct Shape {
    width: f64
    height: f64
}

fn main() {
    var shape: Shape = Shape(width: 2.0, height: 3.0)
    unsafe { grow(&shape, 10.0) }
    println(shape)
}
```

```c file=shapes.c
typedef struct {
    double width;
    double height;
} Shape;

void grow(Shape *shape, double by) {
    shape->width *= by;
    shape->height *= by;
}
```

```output
Shape(width: 20.0, height: 30.0)
```

`from` takes one or more names, with commas between them:

| Name | What it is |
| --- | --- |
| `"shapes.c"` | A C file, compiled with the program |
| `"libshapes.a"`, `"shapes.lib"`, `"shapes.o"` | Code that is already compiled |
| `"libshapes.so"`, `"libshapes.dylib"` | A shared library |
| `"m"`, `"sqlite3"` | A library installed in the system |

Paths start from the folder of the AION file. A project can also list its C files [in `aion.toml`](packages.md#c-of-a-project), and then `from` is not needed.

## Types

| AION | C |
| --- | --- |
| `i8`, `i16`, `i32`, `i64` | `int8_t`, `int16_t`, `int32_t`, `int64_t` |
| `u8`, `u16`, `u32`, `u64` | `uint8_t`, `uint16_t`, `uint32_t`, `uint64_t` |
| `f32`, `f64` | `float`, `double` |
| `bool` | `bool` |
| `*T` | `T *` |
| `fn i32(i32)` | `int32_t (*)(int32_t)` |

Nothing else can be a parameter or a result. Pass a struct or an array with a pointer to it. A struct has the same layout as one of C with the same fields in the same order. For a view, pass `view as *u8` and its length.

Whoever takes memory gives it back. Memory that C took with `malloc` goes back with its `free`, and not with [`std.memory`](std-memory-low.md).

## Functions that C calls

`extern "C"` before `fn` makes a function that is called as C does. `&name` is a pointer to it, which C can keep and call:

```aion
levelDefine: low

extern "C" {
    fn qsort(base: *u8, count: u64, size: u64, compare: fn i32(*u8, *u8))
}

extern "C" fn i32 compare(a: *u8, b: *u8) {
    unsafe { return *(a as *i32) - *(b as *i32) }
}

fn main() {
    var values: [i32; 4] = [5, -2, 9, 0]
    unsafe { qsort(&values[0] as *u8, 4, 4, &compare) }
    println(values)
}
```

```output
[-2, 0, 5, 9]
```

A program can call through such a pointer too, in an `unsafe` block. It can be `null`, and calling that stops the program.

These functions cannot have `throws`, as an error cannot go through C. Handle it inside, and return a number that says what happened. A panic ends the program as always.

## A library for other programs

With `public`, C also finds the function by its name:

```aion file=shapes.aion
levelDefine: low

public extern "C" fn f64 area(width: f64, height: f64) {
    return width * height
}

fn main() {
    println(area(2.0, 3.0))
}
```

```output
6.0
```

`aion build shapes.aion --shared` makes a shared library of these functions: `libshapes.so` on Linux, `libshapes.dylib` on macOS and `shapes.dll` on Windows. The file needs no `main` for that. Declare them in C with the types of the table, as in `double area(double, double);`.

## Call Rust

Rust can build a library with functions for C. In `Cargo.toml`, ask for a static one:

```toml
[lib]
crate-type = ["staticlib"]
```

Mark each function, so that it keeps its name and is called as in C:

```rust
#[unsafe(no_mangle)]
pub extern "C" fn cube(x: i64) -> i64 {
    x * x * x
}
```

After `cargo build --release`, name the file it made:

```rust
extern "C" from "shapes/target/release/libshapes.a" {
    fn i64 cube(x: i64)
}
```

On Windows, Rust names the file `shapes.lib`, and AION finds it by the same name. A single file does not run Cargo, so build the library again after changing it. In a project, [AION runs Cargo](packages.md#rust-of-a-project) for you.

## Use it from other levels

Put the declarations in a low-level file, with a function that does the unsafe part. Any file can import it:

```aion file=main.aion
import native

print(native.distance(-7))
```

```aion file=native.aion
levelDefine: low

extern "C" {
    fn i32 abs(x: i32)
}

public fn i32 distance(x: i32) {
    unsafe { return abs(x) }
}
```

```output
7
```
