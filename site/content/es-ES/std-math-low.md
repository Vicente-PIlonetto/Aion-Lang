<!-- english: 8b95e86371e0 -->

# std.math en el nivel bajo

Raíces, logaritmos, ángulos y números enteros. Impórtala con `import std.math`. Tiene las mismas funciones en los niveles [alto](std-math-high.md) y [medio](std-math-medium.md).

| Función | Da | |
| --- | --- | --- |
| `math.sqrt(x)` | `f64` | La raíz cuadrada |
| `math.cbrt(x)` | `f64` | La raíz cúbica |
| `math.pow(base, exponent)` | `f64` | `base` elevado a `exponent` |
| `math.exp(x)` | `f64` | `E` elevado a `x` |
| `math.log(x)` | `f64` | El logaritmo natural. `log(x, base)` recibe otra base |
| `math.log2(x)` | `f64` | El logaritmo en base 2, más exacto que `log(x, 2)` |
| `math.log10(x)` | `f64` | Lo mismo en base 10 |
| `math.hypot(x, y)` | `f64` | La longitud de la línea de `(0, 0)` a `(x, y)` |
| `math.sin(x)` | `f64` | El seno, con el ángulo en radianes. También `cos` y `tan` |
| `math.asin(x)` | `f64` | El ángulo con ese seno. También `acos` y `atan` |
| `math.atan2(y, x)` | `f64` | El ángulo del punto `(x, y)` |
| `math.sinh(x)` | `f64` | El seno hiperbólico. También `cosh` y `tanh` |
| `math.degrees(x)` | `f64` | De radianes a grados |
| `math.radians(x)` | `f64` | De grados a radianes |
| `math.floor(x)` | `i64` | Hacia abajo, a un número entero |
| `math.ceil(x)` | `i64` | Hacia arriba, a un número entero |
| `math.round(x)` | `i64` | Al más cercano, con las mitades al vecino par |
| `math.trunc(x)` | `i64` | Sin la fracción |
| `math.round_to(x, places)` | `decimal` | Un `decimal` con esa cantidad de dígitos como máximo después del punto |
| `math.abs(x)` | El mismo tipo | El número sin su signo |
| `math.min(a, b)` | El mismo tipo | El menor |
| `math.max(a, b)` | El mismo tipo | El mayor |
| `math.clamp(x, low, high)` | El mismo tipo | `x`, o el límite que ha pasado |
| `math.gcd(a, b)` | `i64` | El mayor número que divide a los dos |
| `math.lcm(a, b)` | `i64` | El menor número al que dividen los dos |
| `math.factorial(n)` | `i64` | El producto de los números del 1 a `n`. Falla si `n` es negativo |
| `math.is_nan(x)` | `bool` | Si no es un número |
| `math.is_finite(x)` | `bool` | Si no es infinito ni NaN |

| Constante | |
| --- | --- |
| `math.PI` | 3.141592653589793 |
| `math.TAU` | Una vuelta entera, `2 * math.PI` |
| `math.E` | 2.718281828459045 |
| `math.INFINITY` | Mayor que cualquier otro número |

```isimud
~ "area {math.PI * radius * radius}" => "área {math.PI * radius * radius}"
~ "boxes for 25 eggs {math.ceil(25.0 / 12.0)}" => "cajas para 25 huevos {math.ceil(25.0 / 12.0)}"
~ "without sign {math.abs(small)}" => "sin signo {math.abs(small)}"
```

```output
área 12.566370614359172
diagonal 5.0
cajas para 25 huevos 3
sin signo 7
```

## Lo que no tiene resultado

La raíz de un número negativo no existe. Como con todo número con fracción, eso no es un pánico ni un error: el resultado es `nan`, que `math.is_nan` reconoce.

```isimud
```

```output
```

- `floor`, `ceil`, `round` y `trunc` dan un número entero, y provocan un pánico si no cabe en un `i64`. Lo mismo hacen `factorial` y `lcm`.
- `math.min`, `math.max`, `math.clamp` y `math.abs` funcionan con cualquier tipo de número. Los valores tienen que ser del mismo.
- Las demás reciben `f64` e `i64`. Convierte otros tipos, como en `math.sqrt(n as f64)`.
- `math.factorial` puede fallar, así que necesita un `try` o `throws`.
- Un programa [sin un sistema operativo](kernels.md) no puede usar este módulo.
- El último dígito de `sin`, `pow` y funciones parecidas puede variar entre sistemas, pues cada uno tiene su propia biblioteca de C.
