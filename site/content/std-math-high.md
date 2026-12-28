# std.math at the high level

Roots, logarithms, angles and whole numbers. Import it with `import std.math`. It has the same functions at the [medium](std-math-medium.md) and [low](std-math-low.md) levels.

| Function | Gives | |
| --- | --- | --- |
| `math.sqrt(x)` | `float` | The square root |
| `math.cbrt(x)` | `float` | The cube root |
| `math.pow(base, exponent)` | `float` | `base` to the power of `exponent` |
| `math.exp(x)` | `float` | `E` to the power of `x` |
| `math.log(x)` | `float` | The natural logarithm. `log(x, base)` takes another base |
| `math.log2(x)` | `float` | The logarithm to base 2, more exact than `log(x, 2)` |
| `math.log10(x)` | `float` | The same for base 10 |
| `math.hypot(x, y)` | `float` | The length of the line from `(0, 0)` to `(x, y)` |
| `math.sin(x)` | `float` | Sine, with the angle in radians. Also `cos` and `tan` |
| `math.asin(x)` | `float` | The angle with this sine. Also `acos` and `atan` |
| `math.atan2(y, x)` | `float` | The angle of the point `(x, y)` |
| `math.sinh(x)` | `float` | Hyperbolic sine. Also `cosh` and `tanh` |
| `math.degrees(x)` | `float` | Radians to degrees |
| `math.radians(x)` | `float` | Degrees to radians |
| `math.floor(x)` | `int` | Down to a whole number |
| `math.ceil(x)` | `int` | Up to a whole number |
| `math.round(x)` | `int` | To the nearest one, with halves to the even neighbor |
| `math.trunc(x)` | `int` | Without the fraction |
| `math.round_to(x, places)` | `decimal` | A `decimal` with at most so many digits after the point |
| `math.abs(x)` | The same type | The number without its sign |
| `math.min(a, b)` | The same type | The smaller one |
| `math.max(a, b)` | The same type | The larger one |
| `math.clamp(x, low, high)` | The same type | `x`, or the limit that it is past |
| `math.gcd(a, b)` | `int` | The largest number that divides both |
| `math.lcm(a, b)` | `int` | The smallest number that both divide |
| `math.factorial(n)` | `int` | The product of the numbers from 1 to `n`. Fails if `n` is negative |
| `math.is_nan(x)` | `bool` | Whether it is not a number |
| `math.is_finite(x)` | `bool` | Whether it is neither infinite nor NaN |

| Constant | |
| --- | --- |
| `math.PI` | 3.141592653589793 |
| `math.TAU` | A whole turn, `2 * math.PI` |
| `math.E` | 2.718281828459045 |
| `math.INFINITY` | Larger than any other number |

```isimud
levelDefine: high

import std.math

radius = 2
println("area", math.PI * radius ** 2)
println("diagonal", math.hypot(3, 4))
println("sine of 30 degrees", math.round(math.sin(math.radians(30)) * 100) / 100)
println("boxes for 25 eggs", math.ceil(25 / 12))
```

```output
area 12.566370614359172
diagonal 5.0
sine of 30 degrees 0.5
boxes for 25 eggs 3
```

## What has no result

A root of a negative number does not exist. As with every number that has a fraction, that is no panic and no error: the result is `nan`, which `math.is_nan` finds.

```isimud
levelDefine: high

import std.math

println(math.sqrt(-1), math.log(0))

lowest = math.INFINITY
for price in [12.5, 9.9, 30.0]: lowest = math.min(lowest, price)
println(lowest)

try: println(math.factorial(-1))
except error: println(error)
```

```output
nan -inf
9.9
`factorial` needs a number that is not negative
```

- `floor`, `ceil`, `round` and `trunc` give a whole number, and panic if it does not fit in an `int`. So do `factorial` and `lcm`.
- `abs`, `max`, `min`, `round`, `sum` and `**` need no import at this level. `max` and `min` without `math.` take a list.
- The last digit of `sin`, `pow` and similar functions can differ between systems, as each has its own C library.
