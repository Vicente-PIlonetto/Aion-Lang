<!-- english: f0cd045bc755 -->

# Listas

Una lista contiene cualquier cantidad de valores de un tipo, en orden:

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

`append` añade un valor al final, y `len` dice cuántos hay.

<!-- medium low -->

`append` añade un valor al final, y `len` dice cuántos hay. Una lista que cambia tiene que estar en un `var`.

<!-- all -->

## Elementos

<!-- high -->

El primer elemento tiene el índice 0. Un índice negativo cuenta desde el final:

<!-- medium low -->

El primer elemento tiene el índice 0, y el último, `len(list) - 1`:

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

Un índice que no está en la lista detiene el programa:

<!-- medium low -->

Un índice que no está en la lista detiene el programa, y uno negativo también:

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

<!-- all -->

## Añade y quita

| Llamada | Qué hace |
| --- | --- |
| `items.append(value)` | Añade un valor al final |
| `items.insert(position, value)` | Añade un valor antes del elemento de una posición |
| `items.pop()` | Quita el último elemento y lo da |
| `items.pop(position)` | Quita el elemento de una posición y lo da |
| `items.remove(value)` | Quita el primer elemento igual a un valor |
| `items.clear()` | Lo quita todo |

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

El programa se detiene si `pop` no encuentra un elemento ahí, o si `remove` no encuentra el valor. Las llamadas cambian una variable, así que la lista tiene que estar en una.

## Ordena

`sort` pone en orden números y textos, y `reverse` invierte una lista:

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

Los textos siguen los códigos de sus caracteres: las mayúsculas van antes que las minúsculas, y las letras con acento, después de las dos.

Para ordenar por otra cosa, como un campo, da una [función](functions.md) que recibe un elemento y devuelve un número, un texto o una tupla de ellos. Los elementos con el mismo resultado siguen en su orden:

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

## Une

`+` hace una lista nueva con dos del mismo tipo, y `+=` añade todos los elementos de una a una variable:

<!-- high -->

```isimud
~ "coffee" => "café"
~ "bread" => "pan"
~ "soup" => "sopa"
~ "tea" => "té"
~ "cake" => "tarta"
```

```output
["café", "pan", "sopa", "té", "tarta"]
["café", "pan"]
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

## Busca y compara

`contains` dice si un valor está en una lista. `find` da su posición, o `-1`. `==` y `!=` comparan listas enteras:

<!-- high -->

```isimud
~ "red" => "rojo"
~ "green" => "verde"
~ "blue" => "azul"
~ "pink" => "rosa"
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

## Toma una parte

<!-- high -->

`items[a:b]` es una lista nueva con los elementos de `a` hasta `b`, sin `b`. Se puede omitir cualquiera de los dos lados:

<!-- medium low -->

`items[a..b]` es una lista nueva con los elementos de `a` hasta `b`, sin `b`. `a..=b` lo incluye, y se puede omitir cualquiera de los dos lados:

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

Una posición fuera de la lista vale por el extremo más cercano. `items[1..3]`, como lo escriben los otros niveles, también funciona.

<!-- medium low -->

Una posición fuera de la lista, o negativa, detiene el programa.

<!-- all -->

## Listas vacías

<!-- high -->

Una lista vacía recibe su tipo de lo que la función hace con ella:

```isimud
```

```output
```

Cuando nada indica el tipo, escríbelo: `list[int]` es una lista de `int`.

<!-- medium -->

Una lista vacía necesita su tipo: `list[int]` es una lista de `int`.

<!-- low -->

Una lista vacía recibe el tipo de su variable, como cualquier otra:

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

## Las listas se copian

Como las [structs](structs.md), las listas son valores. Cambiar una copia no afecta a la original:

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

Lo mismo vale para las funciones. Una que cambia una lista tiene que devolverla:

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

Los elementos solo se copian cuando una lista cambia mientras otra parte todavía usa la misma, así que pasar una lista larga a una función que solo la lee no cuesta nada.

Por el mismo motivo, `for` recorre la lista como era al empezar, aunque el bucle cambie la variable.

## Listas dentro de otros tipos

Los elementos pueden ser de cualquier tipo, como structs u otras listas. Una struct o un enum puede contener listas de sí mismo, lo que forma un árbol:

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

## Listas a partir de otros valores

Una lista se puede hacer a partir de otra en una sola línea. El `if` del final es opcional:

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

Un [mapa](maps.md) se puede hacer de la misma forma: `{n: n * n for n in numbers}`.
