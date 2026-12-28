<!-- english: cd95c7fbf386 -->

# Números

<!-- high medium -->

`int` es el tipo habitual para números enteros, y `float`, para números con fracción. Un `int` tiene 64 bits en todos los sistemas.

<!-- low -->

Todos los tipos de número dicen su tamaño: `i8`, `i16`, `i32`, `i64` e `i128` para números enteros, los mismos con `u` para los que no tienen signo, y `f32` y `f64` para números con fracción. Un número entero que nada más define es un `i32`.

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

<!-- high -->

`/` divide y siempre da un `float`. `//` divide y redondea hacia abajo, a un número entero, y `%` da el resto. Funcionan como en Python, así que `-7 // 2` es `-4` y `-7 % 2` es `1`.

<!-- medium low -->

`/` entre números enteros quita la fracción, y `%` da el resto, con el signo del lado izquierdo. Funcionan como en Rust y C, así que `-7 % 2` es `-1`. Usa números con fracción para conservarla.

<!-- all -->

## Un desbordamiento detiene el programa

Un resultado que no cabe en su tipo nunca da la vuelta. El programa se detiene e indica la línea:

<!-- high -->

```isimud panic
```

```output
```

<!-- medium -->

```isimud panic
```

```output
```

<!-- low -->

```isimud panic
```

```output
```

<!-- high -->

Dividir por un número entero igual a cero también detiene el programa. En cambio, dividir por un `float` sigue el estándar IEEE 754: nunca se detiene, y `1.0 / 0.0` es infinito.

<!-- medium low -->

Dividir por un número entero igual a cero también detiene el programa. En cambio, dividir por un número con fracción sigue el estándar IEEE 754: nunca se detiene, y `1.0 / 0.0` es infinito.

<!-- all -->

## Los tipos no se mezclan solos

<!-- high -->

Los números enteros y con fracción se mezclan. El resultado tiene fracción:

<!-- medium low -->

Los dos lados de un operador tienen que ser del mismo tipo.

<!-- high -->

```isimud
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

<!-- high -->

Convierte un valor usando el tipo como una función:

<!-- medium -->

Convierte uno de los lados usando el tipo como una función:

<!-- low -->

Convierte uno de los lados con `as`:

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

<!-- high medium -->

Convertir a un número entero quita la fracción. Si el valor no cabe en el tipo nuevo, el programa se detiene, como en un desbordamiento.

<!-- low -->

Convertir a un número entero quita la fracción. Si el valor no cabe en el tipo nuevo, el programa se detiene, como en un desbordamiento. En Rust y C, el valor cambiaría.

<!-- high medium -->

Un texto que contiene un número también se puede convertir, como el que [alguien escribe](std-io.md#read-line). Si no lo contiene, es un [error](errors.md) que `try` puede tratar:

<!-- low -->

`parse` lee un número de un texto, como el que [alguien escribe](std-io.md#read-line). Si el texto no contiene uno, es un [error](errors.md) que `try` puede tratar:

<!-- high -->

```isimud
~ "forty-two" => "cuarenta y dos"
```

```output
43
cannot convert "cuarenta y dos" to `int`
```

<!-- medium -->

```isimud
~ "forty-two" => "cuarenta y dos"
```

```output
43
cannot convert "cuarenta y dos" to `int`
```

<!-- low -->

```isimud
~ "forty-two" => "cuarenta y dos"
```

```output
43
cannot convert "cuarenta y dos" to `i32`
```

<!-- high -->

Los números escritos en el código se adaptan a lo que los rodea, así que `half: float = 1 / 2` es `0.5`, e `items + 1` funciona con cualquier tipo de número entero.

<!-- medium -->

Los números escritos en el código se adaptan a lo que los rodea, así que `let half: float = 1` funciona, y también `items + 1` con cualquier tipo de número entero.

<!-- low -->

Los números escritos en el código se adaptan a lo que los rodea, así que `let half: f64 = 1` funciona, y también `items + 1` con cualquier tipo de número entero.

<!-- all -->

## Decimales exactos

Un `float` no puede guardar la mayoría de las fracciones con exactitud, así que se acumulan pequeños errores. Un `decimal` conserva los dígitos como los escribes, que es lo que necesitan los precios:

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

- Guarda hasta 38 dígitos, con hasta 38 de ellos después del punto. `1.50` y `1.5` son iguales, pero cada uno se muestra como se escribió.
- `+`, `-` y `*` son exactos mientras el resultado quepa. Los dígitos después del punto que no caben se redondean, como los infinitos de `1 / 3`. Un resultado demasiado grande antes del punto detiene el programa.
- Las mitades se redondean al vecino par, así que `2.665` con dos cifras es `2.66`.
- Ocupa 24 bytes, y los cálculos son más lentos que con un `float`.

<!-- high -->

Los números enteros se mezclan con él. Un `float` no, pues no es exacto: escribe `decimal(x)` para usar los dígitos con los que se muestra, o `float(price)` para el camino inverso. `decimal("19.90")` lee un texto.

<!-- medium -->

Un `float` no se mezcla con él, pues no es exacto: escribe `decimal(x)` para usar los dígitos con los que se muestra, o `float(price)` para el camino inverso. `decimal("19.90")` lee un texto, y `decimal(n)` recibe un número entero.

<!-- low -->

Un `f64` no se mezcla con él, pues no es exacto: escribe `x as decimal` para usar los dígitos con los que se muestra, o `price as f64` para el camino inverso. `text.parse::<decimal>()` lee un texto.

<!-- all -->

Un `decimal` no puede ser la clave de un mapa, y `**` no lo acepta. Una `const` puede contener uno, pero no calcular con él.

## Otros tamaños

<!-- high medium -->

`i8`, `i16`, `i32`, `i64` e `i128` contienen números enteros de esa cantidad de bits, y de `u8` a `u128`, los que no tienen signo. `int` es otro nombre de `i64`, y `uint`, de `u64`.

`f32` ocupa la mitad de memoria que un `float` y conserva unos 7 dígitos en vez de 15. Dividir dos de ellos da un `f32`:

<!-- low -->

| Tipo | Menor | Mayor |
| --- | --- | --- |
| `i8` | -128 | 127 |
| `i16` | -32,768 | 32,767 |
| `i32` | -2,147,483,648 | 2,147,483,647 |
| `i64` | Cerca de -9,2 × 10¹⁸ | Cerca de 9,2 × 10¹⁸ |
| `i128` | Cerca de -1,7 × 10³⁸ | Cerca de 1,7 × 10³⁸ |
| `u8` | 0 | 255 |
| `u16` | 0 | 65,535 |
| `u32` | 0 | 4,294,967,295 |
| `u64` | 0 | Cerca de 1,8 × 10¹⁹ |
| `u128` | 0 | Cerca de 3,4 × 10³⁸ |

`f32` ocupa la mitad de memoria que un `f64` y conserva unos 7 dígitos en vez de 15:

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

Multiplicar y dividir números de 128 bits tarda varias veces más que con 64 bits.

<!-- low -->

Los archivos de nivel alto y medio llaman `int` y `float` a `i64` y `f64`. Son los mismos tipos, así que los valores pasan de un archivo a otro sin conversión.

<!-- all -->

## Formas de escribirlos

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

`_` separa dígitos y no cambia el valor.

<!-- all -->

## Bits

Estos operadores trabajan con los bits de los números enteros: `&` conserva los que tienen los dos, `|`, los que tiene al menos uno, y `^`, los que tiene solo uno. `~` los invierte todos, y `<<` y `>>` los desplazan:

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
