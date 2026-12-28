<!-- english: c697fc9a8cf0 -->

# std.math no nível alto

Raízes, logaritmos, ângulos e números inteiros. Importe-a com `import std.math`. Ela tem as mesmas funções nos níveis [médio](std-math-medium.md) e [baixo](std-math-low.md).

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
~ "area" => "área"
~ "sine of 30 degrees" => "seno de 30 graus"
~ "boxes for 25 eggs" => "caixas para 25 ovos"
```

```output
área 12.566370614359172
diagonal 5.0
seno de 30 graus 0.5
caixas para 25 ovos 3
```

## O que não tem resultado

A raiz de um número negativo não existe. Como em todo número com fração, isso não é um pânico nem um erro: o resultado é `nan`, que `math.is_nan` reconhece.

```isimud
```

```output
```

- `floor`, `ceil`, `round` e `trunc` dão um número inteiro e causam um pânico se ele não couber em um `int`. O mesmo vale para `factorial` e `lcm`.
- `abs`, `max`, `min`, `round`, `sum` e `**` não precisam de import neste nível. `max` e `min` sem `math.` recebem uma lista.
- O último dígito de `sin`, `pow` e funções parecidas pode variar entre sistemas, pois cada um tem a própria biblioteca do C.
