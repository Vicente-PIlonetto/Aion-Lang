<!-- english: 9606463fa15e -->

# std.math en el nivel medio

Raíces, logaritmos, ángulos y números enteros. Impórtala con `import std.math`. Tiene las mismas funciones en los niveles [alto](std-math-high.md) y [bajo](std-math-low.md).

| Función | Da | |
| --- | --- | --- |
| `math.sqrt(x)` | `float` | La raíz cuadrada |
| `math.cbrt(x)` | `float` | La raíz cúbica |
| `math.pow(base, exponent)` | `float` | `base` elevado a `exponent` |
| `math.exp(x)` | `float` | `E` elevado a `x` |
| `math.log(x)` | `float` | El logaritmo natural. `log(x, base)` recibe otra base |
| `math.log2(x)` | `float` | El logaritmo en base 2, más exacto que `log(x, 2)` |
| `math.log10(x)` | `float` | Lo mismo en base 10 |
| `math.hypot(x, y)` | `float` | La longitud de la línea de `(0, 0)` a `(x, y)` |
| `math.sin(x)` | `float` | El seno, con el ángulo en radianes. También `cos` y `tan` |
| `math.asin(x)` | `float` | El ángulo con ese seno. También `acos` y `atan` |
| `math.atan2(y, x)` | `float` | El ángulo del punto `(x, y)` |
| `math.sinh(x)` | `float` | El seno hiperbólico. También `cosh` y `tanh` |
| `math.degrees(x)` | `float` | De radianes a grados |
| `math.radians(x)` | `float` | De grados a radianes |
| `math.floor(x)` | `int` | Hacia abajo, a un número entero |
| `math.ceil(x)` | `int` | Hacia arriba, a un número entero |
| `math.round(x)` | `int` | Al más cercano, con las mitades al vecino par |
| `math.trunc(x)` | `int` | Sin la fracción |
| `math.round_to(x, places)` | `decimal` | Un `decimal` con esa cantidad de dígitos como máximo después del punto |
| `math.abs(x)` | El mismo tipo | El número sin su signo |
| `math.min(a, b)` | El mismo tipo | El menor |
| `math.max(a, b)` | El mismo tipo | El mayor |
| `math.clamp(x, low, high)` | El mismo tipo | `x`, o el límite que ha pasado |
| `math.gcd(a, b)` | `int` | El mayor número que divide a los dos |
| `math.lcm(a, b)` | `int` | El menor número al que dividen los dos |
| `math.factorial(n)` | `int` | El producto de los números del 1 a `n`. Falla si `n` es negativo |
| `math.is_nan(x)` | `bool` | Si no es un número |
| `math.is_finite(x)` | `bool` | Si no es infinito ni NaN |

| Constante | |
| --- | --- |
| `math.PI` | 3.141592653589793 |
| `math.TAU` | Una vuelta entera, `2 * math.PI` |
| `math.E` | 2.718281828459045 |
| `math.INFINITY` | Mayor que cualquier otro número |

```isimud
~ "area {math.PI * radius ** 2.0}" => "área {math.PI * radius ** 2.0}"
~ "boxes for 25 eggs {math.ceil(25.0 / 12.0)}" => "cajas para 25 huevos {math.ceil(25.0 / 12.0)}"
~ "largest {math.max(7, 4)}" => "mayor {math.max(7, 4)}"
```

```output
área 12.566370614359172
diagonal 5.0
cajas para 25 huevos 3
mayor 7
```

## Lo que no tiene resultado

La raíz de un número negativo no existe. Como con todo número con fracción, eso no es un pánico ni un error: el resultado es `nan`, que `math.is_nan` reconoce.

```isimud
```

```output
```

- `floor`, `ceil`, `round` y `trunc` dan un número entero, y provocan un pánico si no cabe en un `int`. Lo mismo hacen `factorial` y `lcm`.
- `math.min`, `math.max`, `math.clamp` y `math.abs` funcionan con cualquier tipo de número. Los valores tienen que ser del mismo.
- `math.factorial` puede fallar, así que necesita un `try` o `throws`.
- El último dígito de `sin`, `pow` y funciones parecidas puede variar entre sistemas, pues cada uno tiene su propia biblioteca de C.
