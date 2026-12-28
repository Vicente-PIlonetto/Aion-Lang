<!-- english: 19a2163c7efa -->

# Sintaxis del nivel medio

Para programas que deben decir qué puede cambiar y dónde termina cada bloque. Los tipos todavía se pueden omitir en las variables. Compárala con los niveles [alto](syntax-high.md) y [bajo](syntax-low.md).

## Un programa completo

```isimud
~ "The final grade is {final_grade}" => "La nota final es {final_grade}"
```

```output
La nota final es 8.0
```

- Todo va dentro de funciones, y el programa empieza en `main`.
- `let` declara una variable que no cambia, y `var`, una que puede cambiar. El tipo lo da el valor.
- Los parámetros necesitan un tipo y no llevan `let`. No pueden cambiar.
- El tipo de un resultado va antes del nombre de la función, como en C. Sin él, la función no devuelve nada.
- Los otros archivos solo pueden usar lo que es `public`. Escribir `private` es opcional.
- `println` escribe un valor y termina la línea, y `print` la deja abierta. `{ }` dentro de un texto muestra un valor.
- Mostrar un texto no necesita nada más. Otros usos de los textos necesitan [`import std.string`](std-string-medium.md).
- Un `;` al final de una línea es opcional.

## Variables

```isimud
```

```output
```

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

Los campos también pueden ir en una línea, separados por comas: `struct Point { x: int, y: int }`.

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
| `a ** b` | Potencia, de derecha a izquierda: `2 ** 3 ** 2` es `2 ** 9` |
| `-a`, `!a`, `~a` | Negativo, no, todos los bits invertidos |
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

`=`, `+=`, `-=`, `*=`, `/=`, `%=`, `&=`, `|=`, `^=`, `<<=` y `>>=` son instrucciones, así que no se pueden usar dentro de una expresión. La potencia va primero, así que `-2 ** 2` es `-4`.

## Comentarios

Un comentario va de `//` al final de la línea, o de `/*` a `*/`, que puede contener otros.
