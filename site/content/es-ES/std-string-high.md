<!-- english: 78c28191d434 -->

# std.string en el nivel alto

Trabaja con texto: busca, corta, une y cambia.

En el nivel alto, los textos siempre están disponibles: `"a" + "b"` y `"{name}"` no necesitan import. Importa `std.string` para usar sus funciones. En los niveles [medio](std-string-medium.md) y [bajo](std-string-low.md), los propios textos la necesitan.

| Función | Da | |
| --- | --- | --- |
| `string.length(text)` | `int` | Cuántos caracteres tiene el texto |
| `string.find(text, part)` | `int` | La posición del primer `part`, o `-1` |
| `string.contains(text, part)` | `bool` | Si `part` está en el texto |
| `string.starts_with(text, part)` | `bool` | Si el texto empieza con `part` |
| `string.ends_with(text, part)` | `bool` | Si el texto termina con `part` |
| `string.slice(text, start, end)` | `string` | Los caracteres de `start` hasta `end`, sin `end` |
| `string.split(text, separator)` | `list[string]` | Las partes entre los separadores |
| `string.join(parts, separator)` | `string` | Las partes de una lista como un solo texto |
| `string.replace(text, old, new)` | `string` | El texto con cada `old` cambiado por `new` |
| `string.trim(text)` | `string` | El texto sin los espacios y saltos de línea de los extremos |
| `string.upper(text)` | `string` | El texto en mayúsculas |
| `string.lower(text)` | `string` | El texto en minúsculas |
| `string.repeat(text, times)` | `string` | El texto repetido esa cantidad de veces |
| `string.code(text)` | `int` | El número del primer carácter en Unicode, o `-1` |
| `string.from_code(code)` | `string` | El carácter con ese número, o un texto vacío |

Ninguna de ellas puede fallar.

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
