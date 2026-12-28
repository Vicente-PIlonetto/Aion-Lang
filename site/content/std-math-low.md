# std.math at the low level

Roots, logarithms, angles and whole numbers. Import it with `import std.math`. It has the same functions at the [high](std-math-high.md) and [medium](std-math-medium.md) levels.

| Function | Gives | |
| --- | --- | --- |
| `math.sqrt(x)` | `f64` | The square root |
| `math.cbrt(x)` | `f64` | The cube root |
| `math.pow(base, exponent)` | `f64` | `base` to the power of `exponent` |
| `math.exp(x)` | `f64` | `E` to the power of `x` |
| `math.log(x)` | `f64` | The natural logarithm. `log(x, base)` takes another base |
| `math.log2(x)` | `f64` | The logarithm to base 2, more exact than `log(x, 2)` |
| `math.log10(x)` | `f64` | The same for base 10 |
| `math.hypot(x, y)` | `f64` | The length of the line from `(0, 0)` to `(x, y)` |
| `math.sin(x)` | `f64` | Sine, with the angle in radians. Also `cos` and `tan` |
| `math.asin(x)` | `f64` | The angle with this sine. Also `acos` and `atan` |
| `math.atan2(y, x)` | `f64` | The angle of the point `(x, y)` |
| `math.sinh(x)` | `f64` | Hyperbolic sine. Also `cosh` and `tanh` |
| `math.degrees(x)` | `f64` | Radians to degrees |
| `math.radians(x)` | `f64` | Degrees to radians |
| `math.floor(x)` | `i64` | Down to a whole number |
| `math.ceil(x)` | `i64` | Up to a whole number |
| `math.round(x)` | `i64` | To the nearest one, with halves to the even neighbor |
| `math.trunc(x)` | `i64` | Without the fraction |
| `math.round_to(x, places)` | `decimal` | A `decimal` with at most so many digits after the point |
| `math.abs(x)` | The same type | The number without its sign |
| `math.min(a, b)` | The same type | The smaller one |
| `math.max(a, b)` | The same type | The larger one |
| `math.clamp(x, low, high)` | The same type | `x`, or the limit that it is past |
| `math.gcd(a, b)` | `i64` | The largest number that divides both |
| `math.lcm(a, b)` | `i64` | The smallest number that both divide |
| `math.factorial(n)` | `i64` | The product of the numbers from 1 to `n`. Fails if `n` is negative |
| `math.is_nan(x)` | `bool` | Whether it is not a number |
| `math.is_finite(x)` | `bool` | Whether it is neither infinite nor NaN |

| Constant | |
| --- | --- |
| `math.PI` | 3.141592653589793 |
| `math.TAU` | A whole turn, `2 * math.PI` |
| `math.E` | 2.718281828459045 |
| `math.INFINITY` | Larger than any other number |

```isimud
levelDefine: low

import std.math

fn main() {
    let radius: f64 = 2.0;
    println("area {math.PI * radius * radius}");
    println("diagonal {math.hypot(3.0, 4.0)}");
    println("boxes for 25 eggs {math.ceil(25.0 / 12.0)}");
    let small: i32 = -7;
    println("without sign {math.abs(small)}");
}
```

```output
area 12.566370614359172
diagonal 5.0
boxes for 25 eggs 3
without sign 7
```

## What has no result

A root of a negative number does not exist. As with every number that has a fraction, that is no panic and no error: the result is `nan`, which `math.is_nan` finds.

```isimud
levelDefine: low

import std.math

fn main() throws {
    println(math.sqrt(-1.0));
    var lowest: f64 = math.INFINITY;
    for price in [12.5, 9.9, 30.0] { lowest = math.min(lowest, price); }
    println(lowest);
    println(math.factorial(5));
}
```

```output
nan
9.9
120
```

- `floor`, `ceil`, `round` and `trunc` give a whole number, and panic if it does not fit in an `i64`. So do `factorial` and `lcm`.
- `math.min`, `math.max`, `math.clamp` and `math.abs` work with any type of number. The values need the same one.
- The others take `f64` and `i64`. Convert other types, as in `math.sqrt(n as f64)`.
- `math.factorial` can fail, so it needs a `try` or `throws`.
- A program [without an operating system](kernels.md) cannot use this module.
- The last digit of `sin`, `pow` and similar functions can differ between systems, as each has its own C library.
