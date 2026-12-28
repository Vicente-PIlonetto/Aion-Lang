<!-- english: 006bd7cef74c -->

# Errores y pánicos

Tres cosas pueden salir mal. El compilador encuentra errores antes de que exista el programa. Mientras se ejecuta, una función puede informar de un error que trata quien la llama, como una contraseña incorrecta. Un pánico detiene el programa por un fallo en él, como un índice que no existe.

## Errores del compilador

Un error muestra el lugar, el motivo y, cuando el compilador conoce una, la solución. El compilador informa de varios a la vez:

<!-- high -->

```isimud error
~ "three" => "tres"
```

```output
error: field `lives` of `Player` has no value
 --> main.imud:5:10
  |
5 | player = Player(name: "Ana")
  |          ^^^^^^^^^^^^^^^^^^^

error: expected `int`, found `string`
 --> main.imud:7:9
  |
7 | lives = "tres"
  |         ^^^^^^

error: unknown name `live`
 --> main.imud:8:9
  |
8 | println(live)
  |         ^^^^
```

<!-- medium -->

```isimud error
~ "three" => "tres"
```

```output
error: field `lives` of `Player` has no value
 --> main.imud:6:18
  |
6 |     let player = Player(level: 1)
  |                  ^^^^^^^^^^^^^^^^

error: expected `int`, found `string`
 --> main.imud:8:13
  |
8 |     lives = "tres"
  |             ^^^^^^

error: unknown name `live`
 --> main.imud:9:13
  |
9 |     println(live)
  |             ^^^^
```

<!-- low -->

```isimud error
~ "three" => "tres"
```

```output
error: field `lives` of `Player` has no value
 --> main.imud:6:26
  |
6 |     let player: Player = Player(level: 1)
  |                          ^^^^^^^^^^^^^^^^

error: expected `i32`, found `string`
 --> main.imud:8:13
  |
8 |     lives = "tres"
  |             ^^^^^^

error: unknown name `live`
 --> main.imud:9:13
  |
9 |     println(live)
  |             ^^^^
```

<!-- all -->

`isimud check` informa de los errores de un programa sin generarlo, lo que es más rápido.

## Trata un error

<!-- high -->

`raise` termina una función con un error, como un texto. `try` ejecuta un bloque, y `except` toma el relevo si algo en él falla:

<!-- medium low -->

`throw` termina una función con un error, como un texto, y una función que puede fallar lo dice con `throws`. `try` ejecuta un bloque, y `catch` toma el relevo si algo en él falla:

<!-- high -->

```isimud
~ "Sorry: {error}" => "Lo siento: {error}"
~ "the name is empty" => "el nombre está vacío"
~ "Hello, {name}!" => "¡Hola, {name}!"
```

```output
¡Hola, ana!
Lo siento: el nombre está vacío
```

<!-- medium -->

```isimud
~ "Sorry: {error}" => "Lo siento: {error}"
~ "the number is odd" => "el número es impar"
```

```output
5
Lo siento: el número es impar
```

<!-- low -->

```isimud
~ "Sorry: {error}" => "Lo siento: {error}"
~ "the number is odd" => "el número es impar"
```

```output
5
Lo siento: el número es impar
```

<!-- high -->

- El error pasa por todas las funciones del camino hasta que un `try` lo trata.
- `except:` sin un nombre funciona cuando el texto no importa.
- `raise error` dentro de `except` pasa el error hacia fuera.

<!-- medium low -->

- Una función con `throws` puede llamar a otras que fallan sin un `try`, y pasa sus errores hacia fuera.
- `catch { }` sin un nombre funciona cuando el texto no importa.
- `throw error` dentro de `catch` pasa el error hacia fuera.
- Aquí el texto es fijo. Para poner valores en él, un archivo necesita [`std.string`](std-string.md).

<!-- all -->

- Lo que el bloque hizo antes del error queda hecho.

<!-- high -->

Un error que nada trata detiene el programa, con el código de salida 101:

```isimud panic
~ "start" => "inicio"
~ "door {number} is locked" => "la puerta {number} está cerrada con llave"
```

```output
inicio
unhandled error: la puerta 3 está cerrada con llave at main.imud:5:5
```

<!-- medium low -->

El compilador señala cada error que se podría olvidar:

<!-- medium -->

```isimud error
~ "the number is odd" => "el número es impar"
```

```output
```

<!-- low -->

```isimud error
~ "the number is odd" => "el número es impar"
```

```output
```

<!-- medium low -->

`main` también puede llevar `throws`. Un error que llega a su final detiene el programa, con el código de salida 101:

<!-- medium -->

```isimud panic
~ "start" => "inicio"
~ "there is no such door" => "esa puerta no existe"
```

```output
inicio
unhandled error: esa puerta no existe at main.imud:9:21
```

<!-- low -->

```isimud panic
~ "start" => "inicio"
~ "there is no such door" => "esa puerta no existe"
```

```output
inicio
unhandled error: esa puerta no existe at main.imud:9:21
```

<!-- all -->

## Errores con un tipo

<!-- high -->

Un texto basta para decir al usuario qué ha pasado. Cuando el programa tiene que reaccionar a cada problema de una forma, usa `raise` con una [struct](structs.md) o un [enum](enums.md), y escribe su nombre después de `except`:

<!-- medium low -->

Un texto basta para decir al usuario qué ha pasado. Cuando el programa tiene que reaccionar a cada problema de una forma, usa `throw` con una [struct](structs.md) o un [enum](enums.md), y escribe su nombre después de `catch`:

<!-- high -->

```isimud
~ "There is no {error.path}" => "No hay {error.path}"
~ "Ask {error.owner} to close {error.path}" => "Pide a {error.owner} que cierre {error.path}"
~ "Something else: {error}" => "Otra cosa: {error}"
~ "the disk is full" => "el disco está lleno"
```

```output
No hay a.txt
Pide a Bia que cierre b.txt
Otra cosa: el disco está lleno
```

<!-- medium -->

```isimud
~ "The smallest is {error.least}" => "El menor es {error.least}"
~ "The largest is {error.most}" => "El mayor es {error.most}"
~ "Something else: {error}" => "Otra cosa: {error}"
~ "the store is closed" => "la tienda está cerrada"
```

```output
El menor es 38
El mayor es 46
Otra cosa: la tienda está cerrada
```

<!-- low -->

```isimud
~ "The smallest is {error.least}" => "El menor es {error.least}"
~ "The largest is {error.most}" => "El mayor es {error.most}"
~ "Something else: {error}" => "Otra cosa: {error}"
~ "the store is closed" => "la tienda está cerrada"
```

```output
El menor es 38
El mayor es 46
Otra cosa: la tienda está cerrada
```

<!-- high -->

- Se ejecuta el primer `except` para el tipo del error. Si no hay ninguno, el error sigue hasta el próximo `try`.
- `except error` trata todos los demás, así que va el último. Ahí el error es su texto, como `NotFound(path: "a.txt")`. `raise error` sigue pasando el original.
- `except NotFound:` funciona cuando no importa lo que contiene el error.

<!-- medium low -->

- Se ejecuta el primer `catch` para el tipo del error. Si no hay ninguno, el error sigue hasta el próximo `try`.
- `catch error` trata todos los demás, así que va el último. Ahí el error es su texto, como `TooSmall(least: 38)`. `throw error` sigue pasando el original.
- `throws` no dice qué tipos hay. Un `try` que trata solo algunos necesita ese último `catch`, o `throws` en su función.
- `catch TooSmall { }` funciona cuando no importa lo que contiene el error.

<!-- all -->

- Para tratar varios problemas juntos, haz de ellos las variantes de un enum y usa `match`.

## Termina en cualquier caso

El bloque de `finally` se ejecuta termine como termine el `try`: sin error, con uno, o por `return`, `break` o `continue`. Úsalo para deshacer o informar de algo en cualquier caso:

<!-- high -->

```isimud
~ "sharing {total}" => "repartiendo {total}"
~ "there is nobody" => "no hay nadie"
~ "{total / people} each" => "{total / people} para cada uno"
~ "not possible: {error}" => "no es posible: {error}"
~ "done" => "listo"
```

```output
repartiendo 10
listo
5.0 para cada uno
repartiendo 10
listo
no es posible: no hay nadie
```

<!-- medium -->

```isimud
~ "sharing {total}" => "repartiendo {total}"
~ "there is nobody" => "no hay nadie"
~ "not possible: {error}" => "no es posible: {error}"
~ "done" => "listo"
```

```output
repartiendo 10
listo
5
repartiendo 10
no es posible: no hay nadie
listo
0
```

<!-- low -->

```isimud
~ "sharing {total}" => "repartiendo {total}"
~ "there is nobody" => "no hay nadie"
~ "not possible: {error}" => "no es posible: {error}"
~ "done" => "listo"
```

```output
repartiendo 10
listo
5
repartiendo 10
no es posible: no hay nadie
listo
0
```

<!-- high -->

- `except` se puede omitir. El error sigue entonces después de `finally`.

<!-- medium low -->

- `catch` se puede omitir. El error sigue entonces después de `finally`.

<!-- all -->

- `return`, `break` y `continue` no pueden salir de un `finally`, pues se perdería el error o el resultado que espera.
- Un error en el `finally` reemplaza al que espera.
- Un pánico termina el programa al instante, sin ejecutarlo.

## Pánicos

Un pánico detiene el programa cuando seguir daría un resultado incorrecto:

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

Estos casos provocan un pánico:

- un número entero que ya no cabe en su tipo

<!-- high -->

- dividir por un número entero igual a cero, con `/`, `//` o `%`

<!-- medium low -->

- dividir por un número entero igual a cero, con `/` o `%`

<!-- all -->

- un índice que no está en la lista

<!-- high medium -->

- una conversión cuyo valor no cabe, como `u8(300 + n)`

<!-- low -->

- una conversión cuyo valor no cabe, como `(300 + n) as u8`

<!-- all -->

- llamadas demasiado anidadas para la pila

<!-- high -->

`try` no trata un pánico. Comprueba antes lo que podría provocarlo, como en `if count == 0: raise "nada que contar"`.

<!-- medium low -->

`try` no trata un pánico. Comprueba antes lo que podría provocarlo, como en `if count == 0 { throw "nada que contar" }`.

<!-- all -->

Todo lo que se mostró antes del pánico se escribe igualmente. El mensaje va a la salida de errores, y el programa termina con el código de salida 101.
