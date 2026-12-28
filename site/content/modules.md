# Modules

Each file is a module, found by its path. `import shapes` reads `shapes.imud` in the same folder as the main file, and `import app.math` reads `app/math.imud`.

<!-- high -->

```isimud file=main.imud
import shapes

garden = shapes.square(4)
println("{garden.name}: {shapes.area(garden)}")
```

```isimud file=shapes.imud
public struct Shape:
    public name: string
    width: int
    height: int

public fn square(side: int) -> Shape:
    return Shape(name: "square", width: side, height: side)

public fn area(shape: Shape) -> int:
    return shape.width * shape.height
```

```output
square: 16
```

<!-- medium -->

```isimud file=main.imud
levelDefine: medium

import shapes

fn main() {
    let garden = shapes.square(4)
    println("The side is {garden.side} and the area {shapes.area(garden)}")
}
```

```isimud file=shapes.imud
levelDefine: medium

public struct Shape {
    public side: int
    border: int
}

public fn Shape square(side: int) {
    return Shape(side: side, border: 1)
}

public fn int area(shape: Shape) {
    let whole = shape.side + 2 * shape.border
    return whole * whole
}
```

```output
The side is 4 and the area 36
```

<!-- low -->

```isimud file=main.imud
levelDefine: low

import shapes

fn main() {
    let garden: shapes.Shape = shapes.square(4)
    println("The side is {garden.side} and the area {shapes.area(garden)}")
}
```

```isimud file=shapes.imud
levelDefine: low

public struct Shape {
    public side: i32
    border: i32
}

public fn Shape square(side: i32) {
    return Shape(side: side, border: 1)
}

public fn i32 area(shape: Shape) {
    let whole: i32 = shape.side + 2 * shape.border
    return whole * whole
}
```

```output
The side is 4 and the area 36
```

<!-- high -->

Other files see only what is `public`. Here `main.imud` can read `garden.name`, but not `garden.width`, and it must call `square` to create a `Shape`.

<!-- medium low -->

Other files see only what is `public`. Here `main.imud` can read `garden.side`, but not `garden.border`, and it must call `square` to create a `Shape`.

<!-- all -->

Without `public`, everything is private: functions, structs, enums and fields. You can also write `private`, which changes nothing and shows that it is on purpose.

The files of a program can be of different [levels](levels.md#use-them-together).

## Three ways to import

| Written | Used as |
| --- | --- |
| `import app.math` | `math.square(2)` |
| `import app.math as m` | `m.square(2)` |
| `import app.math.{square, half}` | `square(2)` |

The braces work for functions, structs and enums. Imports come before everything else in a file, after the namespace.

An import is only for the file that writes it. Files can import each other, and importing a file does not run anything.

## Programs in a deeper folder

Paths start from the folder of the main file. If that file is inside a package, say so with a `namespace`, and paths start from the folder above the package:

<!-- high -->

```isimud file=src/app/main.imud
namespace app.main

import app.math.{square}

println(square(5))
```

```isimud file=src/app/math.imud
namespace app.math

public fn square(n: int) -> int:
    return n * n
```

```output
25
```

<!-- medium -->

```isimud file=src/app/main.imud
levelDefine: medium

namespace app.main

import app.math.{square}

fn main() {
    println(square(5))
}
```

```isimud file=src/app/math.imud
levelDefine: medium

namespace app.math

public fn int square(n: int) {
    return n * n
}
```

```output
25
```

<!-- low -->

```isimud file=src/app/main.imud
levelDefine: low

namespace app.main

import app.math.{square}

fn main() {
    println(square(5))
}
```

```isimud file=src/app/math.imud
levelDefine: low

namespace app.math

public fn i32 square(n: i32) {
    return n * n
}
```

```output
25
```

<!-- all -->

The namespace has to match the path of the file. Upper and lower case count, even on systems that ignore them.
