<!-- english: 3d2c316bdd56 -->

# Mapas

Un mapa guarda un valor para cada clave, para que puedas encontrarlo después:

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

Guardar un valor en una clave nueva la añade. Si la clave ya existe, el valor nuevo reemplaza al anterior. Un mapa recuerda el orden en que se añadieron sus claves.

<!-- medium low -->

El import está ahí porque las claves son [textos](strings.md). Un mapa con otras claves no lo necesita.

<!-- all -->

## Claves que pueden faltar

Leer una clave que el mapa no tiene detiene el programa:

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

Usa `get` para dar otro valor en ese caso, o pregunta antes con `contains`:

<!-- high -->

```isimud
~ "Bia is not there" => "Bia no está"
```

```output
0
Bia no está
```

<!-- medium -->

```isimud
~ "There is no room 205" => "No hay sala 205"
```

```output
0
No hay sala 205
```

<!-- low -->

```isimud
~ "There is no room 205" => "No hay sala 205"
```

```output
0
No hay sala 205
```

<!-- all -->

`get` hace que contar sea breve:

<!-- high -->

```isimud
~ "tea" => "té"
~ "cake" => "tarta"
```

```output
{"té": 2, "tarta": 1}
```

<!-- medium -->

```isimud
~ "tea" => "té"
~ "cake" => "tarta"
```

```output
{"té": 2, "tarta": 1}
```

<!-- low -->

```isimud
~ "tea" => "té"
~ "cake" => "tarta"
```

```output
{"té": 2, "tarta": 1}
```

<!-- all -->

## Recorre un mapa

`for` da cada clave:

<!-- high -->

```isimud
~ "tea" => "té"
~ "cake" => "tarta"
~ "{item} costs {prices[item]}" => "{item} cuesta {prices[item]}"
```

```output
té cuesta 3.5
tarta cuesta 8.0
```

<!-- medium -->

```isimud
~ "tea" => "té"
~ "cake" => "tarta"
~ "{item} costs {prices[item]}" => "{item} cuesta {prices[item]}"
```

```output
té cuesta 3.5
tarta cuesta 8.0
```

<!-- low -->

```isimud
~ "tea" => "té"
~ "cake" => "tarta"
~ "{item} costs {prices[item]}" => "{item} cuesta {prices[item]}"
```

```output
té cuesta 3.5
tarta cuesta 8.0
```

<!-- all -->

Recorre las claves que el mapa tenía al empezar, aunque el mapa cambie por el camino.

## Lo que hacen los mapas

| Llamada | Qué hace |
| --- | --- |
| `map.contains(key)` | Dice si el mapa tiene la clave |
| `map.get(key, other)` | Da el valor de la clave, u `other` si el mapa no la tiene |
| `map.remove(key)` | Quita la clave y su valor. Si la clave no está, el programa se detiene |
| `map.clear()` | Lo quita todo |
| `map.keys()` | Da una [lista](lists.md) de las claves |
| `map.values()` | Da una lista de los valores |
| `len(map)` | Dice cuántas claves hay |

`==` dice si dos mapas tienen las mismas claves con los mismos valores, en cualquier orden.

## Tipos

El tipo de un mapa indica el de sus claves y el de sus valores. Las claves pueden ser enteros, `bool`, `string` o tuplas de ellos, como en `grid[(x, y)]`. Los valores pueden ser de cualquier tipo, incluidas listas y otros mapas:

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

Un mapa vacío necesita su tipo escrito, salvo cuando una línea posterior, como `count[word] = 1`, lo indica.

<!-- medium -->

Un mapa vacío necesita su tipo escrito.

<!-- medium low -->

Escribe un mapa entre paréntesis cuando vaya justo después de `if`, `while`, `match` o `in`, donde una `{` empieza el bloque.

<!-- all -->

## Copias

Como una lista, un mapa se copia cuando lo asignas o lo pasas, así que cambiar uno no cambia el otro:

<!-- high -->

```isimud
~ "one" => "uno"
~ "two" => "dos"
```

```output
{1: "uno"}
{1: "uno", 2: "dos"}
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

La copia solo se hace cuando uno de ellos cambia.
