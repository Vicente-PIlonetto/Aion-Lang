<!-- english: 2a59d539ee8a -->

# std.random en el nivel bajo

Números que cambian cada vez, y elecciones. Impórtala con `import std.random`. Tiene las mismas funciones en los niveles [alto](std-random-high.md) y [medio](std-random-medium.md).

| Función | Da | |
| --- | --- | --- |
| `random.between(low, high)` | `i64` | Un número entero de un límite al otro, con los dos incluidos |
| `random.fraction()` | `f64` | Un número de 0 hasta 1, sin el 1 |
| `random.chance(probability)` | `bool` | Verdadero con la frecuencia que dice el número, de 0 a 1 |
| `random.choice(items)` | `El tipo de los elementos` | Un elemento de una lista |
| `random.shuffled(items)` | `El mismo tipo` | Una copia de una lista en otro orden |
| `random.sample(items, count)` | `El mismo tipo` | Esa cantidad de elementos, de distintos lugares de una lista |
| `random.seed(number)` |  | Hace que los números siguientes sean los mismos cada vez |
| `random.token(size)` | `string` | Un texto que nadie puede adivinar, con dos letras o dígitos por cada uno de sus 16 o `size` bytes |

`choice` y `sample` de una lista con muy pocos elementos, y `token` con un tamaño incorrecto, pueden fallar, lo que lanza un [error](errors.md): la función que las llama lleva `throws`, o lo trata con `try`.

## Elecciones

`shuffled` y `sample` dejan la lista como estaba.

```isimud
```

```output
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
