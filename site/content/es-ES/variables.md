<!-- english: b9bec53727a1 -->

# Variables

<!-- high -->

La primera asignación a un nombre crea una variable, y las siguientes la cambian:

<!-- medium -->

`var` declara una variable que puede cambiar, y `let`, una que no:

<!-- low -->

`var` declara una variable que puede cambiar, y `let`, una que no. Las dos llevan su tipo escrito:

<!-- high -->

```isimud
~ "{name} has {score} points" => "{name} tiene {score} puntos"
```

```output
Ana tiene 30 puntos
```

<!-- medium -->

```isimud
~ "Ana has {score} points" => "Ana tiene {score} puntos"
```

```output
Ana tiene 30 puntos
```

<!-- low -->

```isimud
~ "Ana has {score} points" => "Ana tiene {score} puntos"
```

```output
Ana tiene 30 puntos
```

<!-- medium low -->

Usa `let`, salvo que la variable tenga que cambiar. Cambiar una es un error:

<!-- medium -->

```isimud error
```

```output
```

<!-- low -->

```isimud error
```

```output
```

<!-- all -->

## El tipo no cambia

<!-- high -->

Una variable conserva el tipo de su primer valor. Isimud es compilado, así que un valor de otro tipo es un error antes de que el programa se ejecute:

<!-- medium -->

El tipo viene del primer valor y no cambia. Un valor de otro tipo es un error antes de que el programa se ejecute:

<!-- low -->

Una variable solo acepta valores de su tipo. Otro es un error antes de que el programa se ejecute:

<!-- high -->

```isimud error
~ "ten" => "diez"
```

```output
error: expected `int`, found `string`
 --> main.imud:2:9
  |
2 | score = "diez"
  |         ^^^^^^
```

<!-- medium -->

```isimud error
~ "ten" => "diez"
```

```output
error: expected `int`, found `string`
 --> main.imud:5:13
  |
5 |     score = "diez"
  |             ^^^^^^
```

<!-- low -->

```isimud error
~ "ten" => "diez"
```

```output
error: expected `i32`, found `string`
 --> main.imud:5:13
  |
5 |     score = "diez"
  |             ^^^^^^
```

Omitir el tipo también es un error:

<!-- low -->

```isimud error
```

```output
```

<!-- all -->

## Tipos

<!-- high -->

El compilador deduce el tipo a partir del valor. También puedes escribirlo:

<!-- medium -->

El compilador deduce el tipo a partir del valor. También puedes escribirlo, algo que este nivel solo necesita para listas y mapas vacíos:

<!-- low -->

Un número escrito en el código toma el tipo de la variable:

<!-- high -->

```isimud
~ "Curitiba" => "Sevilla"
```

```output
42, 1.7, true, Sevilla
```

<!-- medium -->

```isimud
```

```output
```

<!-- low -->

```isimud
```

```output
```

<!-- high medium -->

| Tipo | Contiene |
| --- | --- |
| `int`, `uint` | Números enteros de 64 bits, con y sin signo |
| `i8` a `i128`, `u8` a `u128` | Números enteros de un tamaño dado |
| `f32` | Un número con fracción, en la mitad de la memoria |
| `float` | Números con fracción, de 64 bits |
| `bool` | `true` o `false` |
| `char` | Un [carácter](strings.md), como en `'a'` |
| `string` | [Texto](strings.md) |

<!-- low -->

| Tipo | Contiene |
| --- | --- |
| `i8`, `i16`, `i32`, `i64`, `i128` | Números enteros de esa cantidad de bits |
| `u8`, `u16`, `u32`, `u64`, `u128` | Números enteros sin signo |
| `f32`, `f64` | Números con fracción |
| `bool` | `true` o `false` |
| `char` | Un [carácter](strings.md), como en `'a'` |
| `string` | [Texto](strings.md), con `import std.string` |

<!-- all -->

Puedes añadir tus propios tipos con [structs](structs.md) y [enums](enums.md).

<!-- high -->

## Un valor en todos los caminos

Una variable se puede usar cuando todos los caminos hasta esa línea le han dado un valor. Después de un `if` con un `else`, no importa qué bloque se ejecutó:

```isimud
~ "take a coat" => "lleva un abrigo"
~ "enjoy the sun" => "disfruta del sol"
```

```output
lleva un abrigo
```

Sin el `else`, hay un camino sin valor, y el compilador lo dice:

```isimud error
~ "take a coat" => "lleva un abrigo"
```

```output
```

Lo mismo ocurre con una variable creada dentro de un bucle, pues el bucle puede no ejecutarse nunca.

<!-- medium low -->

## Dónde vive una variable

Una variable vive hasta el final del bloque que la declara. Para usar un valor después de un `if`, declara la variable antes:

<!-- medium -->

```isimud
~ "Heat for {hours} hours" => "Calentar durante {hours} horas"
```

```output
Calentar durante 3 horas
```

<!-- low -->

```isimud
~ "Heat for {hours} hours" => "Calentar durante {hours} horas"
```

```output
Calentar durante 3 horas
```

<!-- all -->

## Fuera de las funciones

<!-- high -->

Una variable que recibe su valor fuera de las funciones está disponible para todas las funciones del archivo. Pueden leerla y cambiar lo que contiene. Para darle otro valor, una función dice antes `global`; sin eso, el nombre es una variable propia, que termina con la función:

```isimud
```

```output
```

<!-- medium -->

Un `let` o `var` fuera de las funciones está disponible para todas las funciones del archivo y dura tanto como el programa. Uno dentro de una función termina con ella, y puede tener el mismo nombre:

```isimud
```

```output
```

<!-- low -->

Un `let` o `var` fuera de las funciones está disponible para todas las funciones del archivo. Su valor se tiene que conocer durante la compilación, y usar un `var` necesita `unsafe`, como explica [Punteros](pointers.md#variables-outside-functions):

```isimud
```

```output
```

<!-- high medium -->

Los valores se dan de arriba abajo antes de que algo los use. Una llamada que usaría uno demasiado pronto es un error. Los otros archivos no ven estas variables, pero pueden llamar a funciones que las usan.

<!-- all -->

## Dentro de las funciones

<!-- high -->

Las funciones no ven las variables de otras funciones. Pásales lo que necesitan como [parámetros](functions.md).

Para declarar variables que no pueden cambiar, usa el [nivel medio o bajo](levels.md).

<!-- medium low -->

Las funciones no ven las variables de otras funciones. Pásales lo que necesitan como [parámetros](functions.md).
