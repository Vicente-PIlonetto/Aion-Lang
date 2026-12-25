<!-- english: 13299ec08063 -->

# Pruebas

Una prueba es código que usa una parte de tu programa y dice qué debería salir. Las ejecutas todas después de cada cambio, y sabes al momento si algo que funcionaba se ha roto.

## Di lo que tiene que ser verdad

`assert` no hace nada si su condición es verdadera y, si no lo es, termina el programa con un pánico. En una comparación, el mensaje tiene los dos valores:

<!-- high -->

```aion panic
~ "two numbers" => "dos números"
```

```output
panic: assertion failed: average([1, 2]) == 2 (1.5 == 2.0): dos números at main.aion:5:1
```

<!-- medium -->

```aion panic
~ "an odd number" => "un número impar"
```

```output
panic: assertion failed: half(9) == 5 (4 == 5): un número impar at main.aion:9:5
```

<!-- low -->

```aion panic
~ "an odd number" => "un número impar"
```

```output
panic: assertion failed: half(9) == 5 (4 == 5): un número impar at main.aion:9:5
```

<!-- all -->

El texto después de la condición es opcional y solo se calcula si la condición es falsa. `assert` también funciona con `--release`, así que puede proteger un programa de sus propios fallos. Para lo que puede salir mal sin un fallo, como un archivo que falta, usa un [error](errors.md).

## Escribe una prueba

Una prueba es una función cuyo nombre empieza con `test_`. No recibe ni devuelve nada:

<!-- high -->

```aion test
```

```output
```

<!-- medium -->

```aion test
```

```output
```

<!-- low -->

```aion test
```

```output
```

<!-- all -->

`aion test` seguido del archivo las ejecuta y muestra esto. `aion run` no hace caso de las pruebas, así que pueden quedarse junto al código. El `main` del archivo no se ejecuta.

Cada prueba se ejecuta en un proceso propio. Si una falla, las demás se ejecutan igualmente, y las variables de fuera de las funciones empiezan de nuevo en cada una. Lo que muestra una prueba solo aparece si falla:

<!-- high -->

```aion failing
~ "price of {count}" => "precio de {count}"
~ "ten cost less" => "diez cuestan menos"
~ "what is the price of nothing?" => "¿cuál es el precio de nada?"
```

```output
main.aion
  ok      test_one
  failed  test_many
  failed  test_none

test_many, in main.aion:
  precio de 10
  panic: assertion failed: price(10) == 25 (30 == 25): diez cuestan menos at main.aion:7:17

test_none, in main.aion:
  unhandled error: ¿cuál es el precio de nada? at main.aion:9:17

1 passed, 2 failed
```

<!-- medium -->

```aion failing
~ "price of {count}" => "precio de {count}"
~ "ten cost less" => "diez cuestan menos"
~ "what is the price of nothing?" => "¿cuál es el precio de nada?"
```

```output
main.aion
  ok      test_one
  failed  test_many
  failed  test_none

test_many, in main.aion:
  precio de 10
  panic: assertion failed: price(10) == 25 (30 == 25): diez cuestan menos at main.aion:10:18

test_none, in main.aion:
  unhandled error: ¿cuál es el precio de nada? at main.aion:12:25

1 passed, 2 failed
```

<!-- low -->

```aion failing
~ "price of {count}" => "precio de {count}"
~ "ten cost less" => "diez cuestan menos"
~ "what is the price of nothing?" => "¿cuál es el precio de nada?"
```

```output
main.aion
  ok      test_one
  failed  test_many
  failed  test_none

test_many, in main.aion:
  precio de 10
  panic: assertion failed: price(10) == 25 (30 == 25): diez cuestan menos at main.aion:10:18

test_none, in main.aion:
  unhandled error: ¿cuál es el precio de nada? at main.aion:12:25

1 passed, 2 failed
```

<!-- all -->

Una prueba falla si provoca un pánico, si termina con un error que nada trató o si termina el programa.

## Pruebas de un proyecto

En un [proyecto](command-line.md#projects), `aion test` no necesita un archivo. Ejecuta las pruebas de dos lugares:

| Lugar | Para qué sirve |
| --- | --- |
| Los archivos del código, en `src` | Partes pequeñas, también funciones que solo puede usar su archivo |
| La carpeta `tests` | Lo que ven los otros archivos. Estos archivos no son parte del programa |

Los archivos de `tests` importan los módulos del programa como lo hace `src/main.aion`. Con un módulo `src/prices.aion`, este podría ser `tests/prices.aion`:

<!-- high -->

```text
```

<!-- medium -->

```text
```

<!-- low -->

```text
```

<!-- all -->

| Comando | Qué hace |
| --- | --- |
| `aion test` | Ejecuta todas las pruebas del proyecto |
| `aion test tests/prices.aion` | Ejecuta las de un archivo o carpeta |
| `aion test --only total` | Ejecuta las que tienen `total` en su nombre |
| `aion test --release` | Prueba el programa como lo genera [`--release`](command-line.md#release-builds) |

El comando falla si falla una prueba, así que puede proteger cada cambio en un repositorio.
