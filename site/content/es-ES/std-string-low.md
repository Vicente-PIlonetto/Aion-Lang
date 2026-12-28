<!-- english: 7f4a1f673604 -->

# std.string en el nivel bajo

Trabaja con texto: busca, corta, une y cambia.

En este nivel, los textos vienen de esta biblioteca. Impórtala con `import std.string` para usar el tipo `string` y las funciones de abajo. Son las mismas en los niveles [alto](std-string-high.md) y [medio](std-string-medium.md).

| Función | Da | |
| --- | --- | --- |
| `string.length(text)` | `i64` | Cuántos caracteres tiene el texto |
| `string.find(text, part)` | `i64` | La posición del primer `part`, o `-1` |
| `string.contains(text, part)` | `bool` | Si `part` está en el texto |
| `string.starts_with(text, part)` | `bool` | Si el texto empieza con `part` |
| `string.ends_with(text, part)` | `bool` | Si el texto termina con `part` |
| `string.slice(text, start, end)` | `string` | Los caracteres de `start` hasta `end`, sin `end` |
| `string.split(text, separator)` | `list[string]` | Las partes entre los separadores |
| `string.chars(text)` | `list[char]` | Cada carácter como un [`char`](strings.md). También `text.chars()` |
| `string.join(parts, separator)` | `string` | Las partes de una lista como un solo texto |
| `string.replace(text, old, new)` | `string` | El texto con cada `old` cambiado por `new` |
| `string.trim(text)` | `string` | El texto sin los espacios y saltos de línea de los extremos |
| `string.upper(text)` | `string` | El texto en mayúsculas |
| `string.lower(text)` | `string` | El texto en minúsculas |
| `string.repeat(text, times)` | `string` | El texto repetido esa cantidad de veces |
| `string.code(text)` | `i64` | El número del primer carácter en Unicode, o `-1` |
| `string.from_code(code)` | `string` | El carácter con ese número, o un texto vacío |
| `string.from_bytes(bytes)` | `string` | El texto que son estos bytes en UTF-8. Solo este nivel la tiene |

Solo `from_bytes` puede fallar, si los bytes no son un texto.

## Lo que necesita el import

En este nivel, un archivo solo puede usar textos si tiene `import std.string`. Eso incluye el tipo `string`, guardar un texto en una variable, unir con `+`, comparar, y `{ }` dentro de un texto que no se muestra al momento:

```isimud error
~ "Hello, " => "Hola, "
```

```output
```

Sin él, un texto todavía se puede escribir, lanzar como un [error](errors.md) y pasar a una función. `println` escribe las partes de un texto una a una, sin construir un texto en la memoria:

```isimud
~ "{n} times 2 is {n * 2}" => "{n} por 2 es {n * 2}"
```

```output
1 por 2 es 2
2 por 2 es 4
3 por 2 es 6
```

## Busca

```isimud
~ "bread, milk, eggs" => "pan, leche, huevos"
~ "milk" => "leche"
~ "tea" => "té"
~ "eggs" => "huevos"
```

```output
18
5
-1
true
```

Las posiciones cuentan caracteres desde cero, así que `é` es uno como cualquier otro.

## Corta y une

```isimud
~ "bread, milk, eggs" => "pan, leche, huevos"
~ " and " => " y "
```

```output
pan, 
["pan", "leche", "huevos"]
pan y leche y huevos
```

`slice` deja fuera lo que está más allá del texto en vez de fallar. `split` con un separador vacío da cada carácter.

## Cambia

```isimud
```

```output
```

Un texto nunca cambia: cada función devuelve uno nuevo. `replace` cambia todos los lugares, y nada si `old` está vacío. `upper` y `lower` conocen las letras de todos los alfabetos, también con acentos. Algunas quedan como están, como la `ß` alemana, cuya mayúscula son dos letras.

## Desde bytes

```isimud
```

```output
```

`é` ocupa dos bytes, así que los cuatro primeros no son un texto entero.
