<!-- english: 0d88d0be4f30 -->

# Niveles

Isimud se puede escribir de tres formas. La primera línea de un archivo elige una:

| Primera línea | Bloques | Variables |
| --- | --- | --- |
| `levelDefine: high`, o nada | Sangría, como en Python | Se crean al recibir un valor |
| `levelDefine: medium` | Llaves | Se declaran con `let` o `var` |
| `levelDefine: low` | Llaves | Se declaran, siempre con su tipo |

`levelDefine: <low>`, `level_define: low`, `LevelDefine: low` y `defineLevel: low` significan lo mismo. Solo puede haber comentarios antes de esta línea.

El nivel cambia cómo se escribe un archivo y cómo divide y cuenta desde el final de una lista. Las comprobaciones son las mismas, así que elegir uno no cuesta seguridad.

## Elige uno para aprender

Cada nivel tiene sus propias lecciones, con todos los ejemplos escritos para él. Solo necesitas uno para empezar, y puedes cambiar en la parte superior de cualquier lección:

| Nivel | Elígelo si | Lecciones | En resumen |
| --- | --- | --- | --- |
| Alto | Empiezas a programar o te gusta Python | [Empezar](first-program-high.md) | [Sintaxis](syntax-high.md) |
| Medio | Quieres decir qué puede cambiar y ver dónde termina cada bloque | [Empezar](first-program-medium.md) | [Sintaxis](syntax-medium.md) |
| Bajo | Conoces Rust o C, o necesitas el tamaño de cada valor | [Empezar](first-program-low.md) | [Sintaxis](syntax-low.md) |

## El mismo programa tres veces

Alto, para programas rápidos de escribir y leer:

```isimud
```

```output
```

Medio, para cuando quieres decir qué puede cambiar:

```isimud
```

```output
```

Bajo, para código donde importa el tamaño de cada valor:

```isimud
```

```output
```

El nivel bajo también tiene [punteros](pointers.md) y [arrays de tamaño fijo](arrays.md). Con [`std.memory`](std-memory-low.md), un programa toma memoria y la devuelve él mismo, o lo deja a los [dueños](owners.md). También puede llamar a [C y Rust](c-and-rust.md) y funcionar [sin un sistema operativo](kernels.md).

## Úsalos juntos

Archivos de distintos niveles se pueden [importar](modules.md) unos a otros. Escribe la mayor parte de un programa en el nivel alto y pasa a otro solo las partes que lo necesiten:

```isimud file=main.imud
```

```isimud file=colors.imud
```

```output
```

[`isimud convert`](command-line.md#change-the-level-of-a-file) escribe un archivo en otro nivel por ti.

## Qué cambia

| | Alto | Medio y bajo |
| --- | --- | --- |
| Bloque | `if a:` y líneas con sangría | `if a { }` |
| Si no, si | `elif b:` | `else if b { }` |
| Bloque vacío | `pass` | `{ }` |
| Caso de un `match` | `Circle(r): return r` | `Circle(r) => return r` |
| Textos | Siempre disponibles | Necesitan [`import std.string`](std-string-medium.md), salvo para mostrar un texto |
| Informar de un error | `raise "text"` | `throw "text"`, en una función con `throws` |
| Tratar un error | `try:`, `except error:` y `finally:` | `try { } catch error { } finally { }` |
| Y, o, no | `and`, `or`, `not` | `&&`, `\|\|`, `!` |
| Comentario | `#` | `//` y `/* */` |
| `7 / 2` | `3.5` | `3` |
| `-7 / 2` | `-3.5` | `-3`, sin la fracción |
| `-7 // 2` | `-4`, redondeado hacia abajo | `//` empieza un comentario |
| `-7 % 2` | `1` | `-1` |
| `items[-1]` | El último elemento | Detiene el programa |
| Tipos de número habituales | `int`, `float` | Los mismos en el medio. El bajo solo tiene nombres con un tamaño, como `i32` y `f64` |
| Convertir un número | `u8(x)` | Igual en el medio, `x as u8` en el bajo |
| Número en un texto | `int(text)` | Igual en el medio, `text.parse::<i32>()` en el bajo |
| Variable nueva | `x = 1`, `x: u8 = 1` | `var x = 1`, `let x = 1` |
| Inicio del programa | Instrucciones fuera de las funciones, o `main` | `main` |
| Parámetros | Pueden cambiar, y pueden omitir su tipo | No pueden cambiar, y necesitan un tipo |
| Tipo de un resultado | Lo da el primer `return`, o se escribe al final, como en `fn half(n: int) -> int:` | Se escribe antes del nombre, como en `fn int half(n: int)` |

`!` tiene más prioridad que una comparación, y `not` no: `not a == b` significa `not (a == b)`.

En archivos de nivel medio y bajo, una variable vive hasta el final del bloque que la declara. En los de nivel alto también se puede usar [después de un `if`](variables.md) en el que todos los caminos le dan un valor.

## Palabras reservadas en portugués y español

`import language.portuguese` o `import language.spanish` da a un archivo las palabras reservadas en ese idioma, en cualquier nivel. Va antes del resto del código:

```isimud
```

```output
```

Las palabras en inglés siguen funcionando ahí. No llevan acentos. Si escribes uno, como en `según`, también funciona, y [`isimud fmt`](command-line.md) lo quita. Los nombres de los tipos y de la biblioteca no cambian. Los errores del compilador están en el idioma del archivo.

| Inglés | Portugués | Español |
| --- | --- | --- |
| `abstract` | `abstrata` | `abstracta` |
| `and` | `e` | `y` |
| `as` | `como` | `como` |
| `async` | `assincrona` | `asincrona` |
| `await` | `espere` | `espera` |
| `break` | `pare` | `rompe` |
| `catch` | `capture` | `captura` |
| `class` | `classe` | `clase` |
| `const` | `constante` | `constante` |
| `continue` | `continue` | `continua` |
| `defer` | `adie` | `aplaza` |
| `elif` | `senao se` | `sino si` |
| `else` | `senao` | `sino` |
| `enum` | `enumeracao` | `enumeracion` |
| `except` | `capture` | `captura` |
| `extern` | `externa` | `externa` |
| `false` | `falso` | `falso` |
| `finally` | `finalmente` | `finalmente` |
| `fn` | `fn` | `fn` |
| `for` | `para` | `para` |
| `if` | `se` | `si` |
| `import` | `importe` | `importa` |
| `in` | `em` | `en` |
| `interface` | `interface` | `interfaz` |
| `let` | `seja` | `sea` |
| `loop` | `repita` | `repite` |
| `match` | `escolha` | `segun` |
| `namespace` | `espaco` | `espacio` |
| `not` | `nao` | `no` |
| `null` | `nulo` | `nulo` |
| `or` | `ou` | `o` |
| `pass` | `passe` | `pasa` |
| `private` | `privado` | `privado` |
| `protected` | `protegido` | `protegido` |
| `public` | `publico` | `publico` |
| `raise` | `lance` | `lanza` |
| `return` | `retorne` | `devuelve` |
| `struct` | `estrutura` | `estructura` |
| `throw` | `lance` | `lanza` |
| `throws` | `lanca` | `arroja` |
| `true` | `verdadeiro` | `verdadero` |
| `try` | `tente` | `intenta` |
| `unsafe` | `inseguro` | `inseguro` |
| `var` | `variavel` | `variable` |
| `while` | `enquanto` | `mientras` |

Las palabras para `and`, `or` y `not` son solo para archivos de nivel alto, donde una variable no puede llamarse `e` en portugués, ni `y` u `o` en español. Los campos sí: `point.y` funciona.
