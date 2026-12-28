<!-- english: c1c37b9ea64d -->

# Sintaxis del nivel bajo

Para código donde importa el tipo de cada valor, como el código de sistemas. Se parece a Rust y C, y es igual al nivel [medio](syntax-medium.md), salvo que cada variable lleva su tipo escrito y que los números dicen su tamaño y se convierten como en Rust. También tiene lo que no tienen los otros niveles: [punteros](pointers.md), [arrays y views](arrays.md), [funciones de C](c-and-rust.md) y [programas sin un sistema operativo](kernels.md).

## Un programa completo

```isimud
~ "The final grade is {final_grade}" => "La nota final es {final_grade}"
```

```output
La nota final es 8.0
```

- Todo va dentro de funciones, y el programa empieza en `main`.
- `let` declara una variable que no cambia, y `var`, una que puede cambiar. Las dos necesitan un tipo.
- Los parámetros necesitan un tipo y no llevan `let`. No pueden cambiar.
- El tipo de un resultado va antes del nombre de la función, como en C. Sin él, la función no devuelve nada.
- Los otros archivos solo pueden usar lo que es `public`. Escribir `private` es opcional.
- `println` escribe un valor y termina la línea, y `print` la deja abierta. `{ }` dentro de un texto muestra un valor.
- Mostrar un texto no necesita nada más. Otros usos de los textos necesitan [`import std.string`](std-string-low.md).
- Un `;` al final de una línea es opcional.

## Variables

```isimud
```

```output
```

Omitir un tipo es un error:

```isimud error
```

```output
```

## Números

Los tipos son `i8`, `i16`, `i32`, `i64` e `i128`, los mismos con `u` para números sin signo, y `f32` y `f64` para números con fracción. Aquí no hay `int` ni `float`. Un número entero que nada más define es un `i32`.

`as` convierte un número a otro tipo, y `parse` lee un número de un texto:

```isimud
```

```output
```

A diferencia de Rust, `as` detiene el programa si el valor no cabe en el tipo nuevo, en vez de cambiarlo. Un texto que no contiene un número es un [error](errors.md) que hay que tratar.

## Condiciones y bucles

```isimud
~ "one" => "uno"
~ "some" => "algunos"
~ "many" => "muchos"
```

```output
uno
algunos
algunos
muchos
3
```

`1..=4` incluye el 4, y `1..4` no. `continue` sigue con la próxima vuelta.

## Constantes y elecciones

```isimud
~ "nothing" => "nada"
~ "little" => "poco"
~ "enough" => "suficiente"
```

```output
suficiente
5
6 7
```

El valor de una [constante](constants.md) se calcula durante la compilación. Un `case` nunca sigue con el siguiente.

## Tus propios tipos

```isimud
```

```output
```

Los campos también pueden ir en una línea, separados por comas: `struct Point { x: i32, y: i32 }`.

## Clases, interfaces y tipos entre corchetes

```isimud
```

```output
```

[Clases](classes.md), [Extiende una clase](inheritance.md), [Interfaces](interfaces.md) y [Tipos que reciben tipos](generics.md) los explican.

## Listas

```isimud
```

```output
```

## Mapas

```isimud
```

```output
```

## Errores

```isimud
~ "Sorry: {error}" => "Lo siento: {error}"
~ "the number is odd" => "el número es impar"
```

```output
5
Lo siento: el número es impar
```

Una función que puede fallar lo dice con `throws`. [Errores y pánicos](errors.md) lo explica.

## Punteros

```isimud
```

```output
```

`defer` ejecuta una instrucción cuando termina su bloque. [Punteros](pointers.md) explica los dos.

## Arrays y views

`[T; n]` contiene `n` valores, y `[]T` lleva a cualquier cantidad de ellos. `b"text"` es una view de bytes:

```isimud
```

```output
```

[Arrays y views](arrays.md) los explica.

## Funciones de C

Un bloque `extern "C"` declara funciones de C, y `extern "C" fn` crea una a la que C puede llamar. `fn i32(i32)` es el tipo de un puntero a una función:

```isimud
```

```output
```

[C y Rust](c-and-rust.md) lo explica.

## Hilos

```isimud
```

```output
```

`async` ejecuta una llamada en otro hilo, y `await` da su resultado o su error. [Hilos](threads.md) dice más.

## Operadores

Del que tiene más prioridad al que tiene menos:

| Operadores | Significado |
| --- | --- |
| `a.b`, `a[i]`, `f(x)` | Campo, elemento, llamada |
| `-a`, `!a`, `~a`, `*p`, `&a` | Negativo, no, todos los bits invertidos, aquello a lo que apunta un puntero, dirección |
| `a as i32` | Convierte un número o un puntero |
| `*`, `/`, `%` | Multiplica, divide, resto. Entre números enteros, `/` quita la fracción |
| `+`, `-` | Suma, o une textos con `std.string`, resta |
| `<<`, `>>` | Mueve los bits a la izquierda o a la derecha |
| `&` | Bits que tienen los dos |
| `^` | Bits que solo tiene uno |
| `\|` | Bits que tiene al menos uno |
| `==`, `!=`, `<`, `<=`, `>`, `>=` | Compara números o textos. No se pueden encadenar |
| `&&` | Y |
| `\|\|` | O |
| `a if c else b` | `a` si `c` es verdadero, si no `b` |

`=`, `+=`, `-=`, `*=`, `/=`, `%=`, `&=`, `|=`, `^=`, `<<=` y `>>=` son instrucciones, así que no se pueden usar dentro de una expresión.

No hay `**` en este nivel. [`std.math`](std-math-low.md) tiene `pow`.

## Comentarios

Un comentario va de `//` al final de la línea, o de `/*` a `*/`, que puede contener otros.
