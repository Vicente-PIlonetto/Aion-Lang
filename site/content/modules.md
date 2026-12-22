# Modules

Each file is a module, found by its path. `import shapes` reads `shapes.aion` in the same folder as the main file, and `import app.math` reads `app/math.aion`.

```aion file=main.aion
import shapes

fn main() {
    let garden = shapes.square(4)
    print("{garden.name}: {shapes.area(garden)}")
}
```

```aion file=shapes.aion
public struct Shape {
    public name: string
    width: int
    height: int
}

public fn square(side: int) -> Shape {
    return Shape(name: "square", width: side, height: side)
}

public fn area(shape: Shape) -> int {
    return shape.width * shape.height
}
```

```output
square: 16
```

Other files see only what is `public`. Here `main.aion` can read `garden.name`, but not `garden.width`, and it must call `square` to create a `Shape`.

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

```aion file=src/app/main.aion
namespace app.main

import app.math.{square}

fn main() {
    print(square(5))
}
```

```aion file=src/app/math.aion
namespace app.math

public fn square(n: int) -> int {
    return n * n
}
```

```output
25
```

The namespace has to match the path of the file. Upper and lower case count, even on systems that ignore them.
