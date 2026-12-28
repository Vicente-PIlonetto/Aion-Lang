<!-- english: a81c3ca46d53 -->

# std.random en el nivel alto

Números que cambian cada vez, y elecciones. Impórtala con `import std.random`. Tiene las mismas funciones en los niveles [medio](std-random-medium.md) y [bajo](std-random-low.md).

| Función | Da | |
| --- | --- | --- |
| `random.between(low, high)` | `int` | Un número entero de un límite al otro, con los dos incluidos |
| `random.fraction()` | `float` | Un número de 0 hasta 1, sin el 1 |
| `random.chance(probability)` | `bool` | Verdadero con la frecuencia que dice el número, de 0 a 1 |
| `random.choice(items)` | `El tipo de los elementos` | Un elemento de una lista |
| `random.shuffled(items)` | `El mismo tipo` | Una copia de una lista en otro orden |
| `random.sample(items, count)` | `El mismo tipo` | Esa cantidad de elementos, de distintos lugares de una lista |
| `random.seed(number)` |  | Hace que los números siguientes sean los mismos cada vez |
| `random.token(size)` | `string` | Un texto que nadie puede adivinar, con dos letras o dígitos por cada uno de sus 16 o `size` bytes |

`choice` y `sample` de una lista con muy pocos elementos, y `token` con un tamaño incorrecto, pueden fallar, lo que produce un [error](errors.md).

## Elecciones

`shuffled` y `sample` dejan la lista como estaba.

```isimud
~ "red" => "rojo"
~ "green" => "verde"
~ "blue" => "azul"
```

```output
true
true
2 ["rojo", "verde", "azul"]
```

## Los mismos números otra vez

Con una semilla, un programa obtiene los mismos números cada vez y en todos los sistemas, lo que ayuda a encontrar un error o a repetir una partida:

```isimud
```

```output
```

## Secretos

Quien ve suficientes números puede averiguar los siguientes. Para una contraseña o una clave, usa `token`, que toma sus bits del sistema y no hace caso de la semilla.

Cada [hilo](threads.md) tiene sus propios números, así que una semilla solo vale para el hilo que la define.
