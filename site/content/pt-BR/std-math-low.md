<!-- english: b50988196ed4 -->

# std.math no nível baixo

Raízes, logaritmos, ângulos e números inteiros. Importe-a com `import std.math`. Ela tem as mesmas funções nos níveis [alto](std-math-high.md) e [médio](std-math-medium.md).

| Função | Dá | |
| --- | --- | --- |
| `math.sqrt(x)` | `f64` | A raiz quadrada |
| `math.cbrt(x)` | `f64` | A raiz cúbica |
| `math.pow(base, exponent)` | `f64` | `base` elevado a `exponent` |
| `math.exp(x)` | `f64` | `E` elevado a `x` |
| `math.log(x)` | `f64` | O logaritmo natural. `log(x, base)` recebe outra base |
| `math.log2(x)` | `f64` | O logaritmo na base 2, mais exato que `log(x, 2)` |
| `math.log10(x)` | `f64` | O mesmo para a base 10 |
| `math.hypot(x, y)` | `f64` | O comprimento da linha de `(0, 0)` a `(x, y)` |
| `math.sin(x)` | `f64` | O seno, com o ângulo em radianos. Também `cos` e `tan` |
| `math.asin(x)` | `f64` | O ângulo com esse seno. Também `acos` e `atan` |
| `math.atan2(y, x)` | `f64` | O ângulo do ponto `(x, y)` |
| `math.sinh(x)` | `f64` | O seno hiperbólico. Também `cosh` e `tanh` |
| `math.degrees(x)` | `f64` | De radianos para graus |
| `math.radians(x)` | `f64` | De graus para radianos |
| `math.floor(x)` | `i64` | Para baixo, até um número inteiro |
| `math.ceil(x)` | `i64` | Para cima, até um número inteiro |
| `math.round(x)` | `i64` | Para o mais próximo, com metades para o vizinho par |
| `math.trunc(x)` | `i64` | Sem a fração |
| `math.round_to(x, places)` | `decimal` | Um `decimal` com no máximo essa quantidade de dígitos depois do ponto |
| `math.abs(x)` | O mesmo tipo | O número sem o sinal |
| `math.min(a, b)` | O mesmo tipo | O menor |
| `math.max(a, b)` | O mesmo tipo | O maior |
| `math.clamp(x, low, high)` | O mesmo tipo | `x`, ou o limite que ele passou |
| `math.gcd(a, b)` | `i64` | O maior número que divide os dois |
| `math.lcm(a, b)` | `i64` | O menor número que os dois dividem |
| `math.factorial(n)` | `i64` | O produto dos números de 1 a `n`. Falha se `n` for negativo |
| `math.is_nan(x)` | `bool` | Se não é um número |
| `math.is_finite(x)` | `bool` | Se não é infinito nem NaN |

| Constante | |
| --- | --- |
| `math.PI` | 3.141592653589793 |
| `math.TAU` | Uma volta inteira, `2 * math.PI` |
| `math.E` | 2.718281828459045 |
| `math.INFINITY` | Maior que qualquer outro número |

```isimud
~ "area {math.PI * radius * radius}" => "área {math.PI * radius * radius}"
~ "boxes for 25 eggs {math.ceil(25.0 / 12.0)}" => "caixas para 25 ovos {math.ceil(25.0 / 12.0)}"
~ "without sign {math.abs(small)}" => "sem sinal {math.abs(small)}"
```

```output
área 12.566370614359172
diagonal 5.0
caixas para 25 ovos 3
sem sinal 7
```

## O que não tem resultado

A raiz de um número negativo não existe. Como em todo número com fração, isso não é um pânico nem um erro: o resultado é `nan`, que `math.is_nan` reconhece.

```isimud
```

```output
```

- `floor`, `ceil`, `round` e `trunc` dão um número inteiro e causam um pânico se ele não couber em um `i64`. O mesmo vale para `factorial` e `lcm`.
- `math.min`, `math.max`, `math.clamp` e `math.abs` funcionam com qualquer tipo de número. Os valores precisam ter o mesmo.
- As outras recebem `f64` e `i64`. Converta outros tipos, como em `math.sqrt(n as f64)`.
- `math.factorial` pode falhar, então precisa de um `try` ou de `throws`.
- Um programa [sem um sistema operacional](kernels.md) não pode usar este módulo.
- O último dígito de `sin`, `pow` e funções parecidas pode variar entre sistemas, pois cada um tem a própria biblioteca do C.
