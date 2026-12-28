<!-- english: fbe1fc5d1374 -->

# Constantes

Una constante es un nombre para un valor que nunca cambia. El valor se calcula durante la compilación, así que no cuesta nada cuando el programa se ejecuta:

<!-- high -->

```isimud
```

```output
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

<!-- all -->

Las constantes van fuera de las funciones o en un [tipo](classes.md#functions-and-constants-of-the-class). Las mayúsculas son una costumbre, no una regla. Todas las funciones del archivo pueden usarlas y, con `public const`, también otros archivos.

<!-- low -->

El tipo siempre se escribe. El tamaño de un array puede ser el nombre de una constante, como en `[i32; LIMIT]`.

<!-- all -->

Dar otro valor a una constante es un error:

<!-- high -->

```isimud error
```

```output
```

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

## Funciones que se ejecutan durante la compilación

Una función con `const` antes de `fn` puede dar el valor de una constante. El compilador la ejecuta, y el programa contiene solo el resultado:

<!-- high -->

```isimud
```

```output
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

<!-- all -->

Sigue siendo una función como cualquier otra y se puede llamar mientras el programa se ejecuta.

Un error en ella se encuentra antes de que exista el programa:

<!-- high -->

```isimud error
```

```output
```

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

## Lo que no se puede ejecutar durante la compilación

El resultado tiene que ser el mismo en todos los equipos y cualquier día. Por eso, una `const fn` no puede escribir ni leer nada, mirar el reloj ni usar variables de fuera de las funciones, y solo llama a otras funciones con `const`:

<!-- high -->

```isimud error
~ "Hello, {name}" => "Hola, {name}"
```

```output
error: `println` cannot run while compiling
 --> main.imud:2:5
  |
2 |     println("Hola, {name}")
  |     ^^^^^^^^^^^^^^^^^^^^^^^
```

<!-- medium -->

```isimud error
~ "Hello, all {count}" => "Hola a los {count}"
```

```output
error: `println` cannot run while compiling
 --> main.imud:4:5
  |
4 |     println("Hola a los {count}")
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

<!-- low -->

```isimud error
```

```output
```

<!-- all -->

Los objetos de clases, `try` y la conversión de un texto en número tampoco funcionan ahí todavía. El compilador dice qué parte lo impide.

<!-- high medium -->

`min`, `max`, `sum`, `abs`, `sorted`, `reversed` y algunas funciones de `std.math`, como `gcd` y `factorial`, se pueden ejecutar durante la compilación.

<!-- all -->

Una constante que necesita más de 20 millones de pasos es un error, así que un bucle sin fin no puede bloquear el compilador.

## En `match` y `switch`

El nombre de una constante es un patrón:

<!-- high -->

```isimud
~ "small" => "pequeño"
~ "large" => "grande"
~ "other" => "otro"
```

```output
pequeño otro
```

<!-- medium -->

```isimud
~ "small" => "pequeño"
~ "large" => "grande"
~ "other" => "otro"
```

```output
pequeño
otro
```

<!-- low -->

```isimud
```

```output
```

