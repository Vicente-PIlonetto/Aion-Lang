<!-- english: 8ca353d99dec -->

# std.math no nível médio

Raízes, logaritmos, ângulos e números inteiros. Importe-a com `import std.math`. Ela tem as mesmas funções nos níveis [alto](std-math-high.md) e [baixo](std-math-low.md).

| Função | Dá | |
| --- | --- | --- |
| `math.sqrt(x)` | `float` | A raiz quadrada |
| `math.cbrt(x)` | `float` | A raiz cúbica |
| `math.pow(base, exponent)` | `float` | `base` elevado a `exponent` |
| `math.exp(x)` | `float` | `E` elevado a `x` |
| `math.log(x)` | `float` | O logaritmo natural. `log(x, base)` recebe outra base |
| `math.log2(x)` | `float` | O logaritmo na base 2, mais exato que `log(x, 2)` |
| `math.log10(x)` | `float` | O mesmo para a base 10 |
| `math.hypot(x, y)` | `float` | O comprimento da linha de `(0, 0)` a `(x, y)` |
| `math.sin(x)` | `float` | O seno, com o ângulo em radianos. Também `cos` e `tan` |
| `math.asin(x)` | `float` | O ângulo com esse seno. Também `acos` e `atan` |
| `math.atan2(y, x)` | `float` | O ângulo do ponto `(x, y)` |
| `math.sinh(x)` | `float` | O seno hiperbólico. Também `cosh` e `tanh` |
| `math.degrees(x)` | `float` | De radianos para graus |
| `math.radians(x)` | `float` | De graus para radianos |
| `math.floor(x)` | `int` | Para baixo, até um número inteiro |
| `math.ceil(x)` | `int` | Para cima, até um número inteiro |
| `math.round(x)` | `int` | Para o mais próximo, com metades para o vizinho par |
| `math.trunc(x)` | `int` | Sem a fração |
| `math.round_to(x, places)` | `decimal` | Um `decimal` com no máximo essa quantidade de dígitos depois do ponto |
| `math.abs(x)` | O mesmo tipo | O número sem o sinal |
| `math.min(a, b)` | O mesmo tipo | O menor |
| `math.max(a, b)` | O mesmo tipo | O maior |
| `math.clamp(x, low, high)` | O mesmo tipo | `x`, ou o limite que ele passou |
| `math.gcd(a, b)` | `int` | O maior número que divide os dois |
| `math.lcm(a, b)` | `int` | O menor número que os dois dividem |
| `math.factorial(n)` | `int` | O produto dos números de 1 a `n`. Falha se `n` for negativo |
| `math.is_nan(x)` | `bool` | Se não é um número |
| `math.is_finite(x)` | `bool` | Se não é infinito nem NaN |

| Constante | |
| --- | --- |
| `math.PI` | 3.141592653589793 |
| `math.TAU` | Uma volta inteira, `2 * math.PI` |
| `math.E` | 2.718281828459045 |
| `math.INFINITY` | Maior que qualquer outro número |

```isimud
~ "area {math.PI * radius ** 2.0}" => "área {math.PI * radius ** 2.0}"
~ "boxes for 25 eggs {math.ceil(25.0 / 12.0)}" => "caixas para 25 ovos {math.ceil(25.0 / 12.0)}"
~ "largest {math.max(7, 4)}" => "maior {math.max(7, 4)}"
```

```output
área 12.566370614359172
diagonal 5.0
caixas para 25 ovos 3
maior 7
```

## O que não tem resultado

A raiz de um número negativo não existe. Como em todo número com fração, isso não é um pânico nem um erro: o resultado é `nan`, que `math.is_nan` reconhece.

```isimud
```

```output
```

- `floor`, `ceil`, `round` e `trunc` dão um número inteiro e causam um pânico se ele não couber em um `int`. O mesmo vale para `factorial` e `lcm`.
- `math.min`, `math.max`, `math.clamp` e `math.abs` funcionam com qualquer tipo de número. Os valores precisam ter o mesmo.
- `math.factorial` pode falhar, então precisa de um `try` ou de `throws`.
- O último dígito de `sin`, `pow` e funções parecidas pode variar entre sistemas, pois cada um tem a própria biblioteca do C.
