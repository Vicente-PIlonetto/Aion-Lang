<!-- english: 0a4d82443b0a -->

# Hilos

Un hilo ejecuta una parte del programa junto a las demás, en otro núcleo del procesador si lo hay. Usa hilos para cálculos largos, o para que un archivo lento no retenga al resto.

## Empieza y espera

`async` antes de una llamada la ejecuta en un hilo nuevo, y el programa sigue al instante. Da una tarea. `await` espera la tarea y da el resultado:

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

- Cualquier función o método de Isimud se puede ejecutar en un hilo. No necesita ninguna palabra especial donde se declara.
- Los argumentos se calculan antes de que empiece el hilo.
- El tipo de una tarea lleva el del resultado entre corchetes, como en `Task[string]`, o `Task[void]` sin resultado.
<!-- medium low -->

- Cualquier tarea puede fallar, así que `await` necesita un `try` alrededor o una función con `throws`.

<!-- all -->

- Esperar otra vez una tarea da otra vez su resultado.
- El programa espera a todos sus hilos antes de terminar.
- Cada tarea es un hilo del sistema operativo. Decenas o cientos funcionan bien; decenas de miles, no.

Para empezar varias, guarda las tareas en una lista:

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

## Cada hilo tiene sus propios valores

Lo que recibe un hilo es una copia, también los objetos. Un cambio en un hilo no se ve en otro, así que el resultado es la forma de devolver algo:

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

- Copiar una lista grande lleva tiempo, así que da a un hilo solo la parte que necesita.
- Un objeto con `drop` no puede ir a otro hilo, pues las dos copias lo ejecutarían. Créalo en el hilo que lo usa.

<!-- low -->

- Un puntero se copia, pero no aquello a lo que lleva. Dos hilos que usan la misma memoria a la vez son un error que el compilador no encuentra.

<!-- all -->

El compilador no deja que un hilo use una variable de fuera de las funciones que pueda cambiar:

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

## Comparte un valor

`Shared(value)` contiene un valor que pueden usar varios hilos. `lock` lo toma durante un bloque, y otros hilos que lo quieran esperan hasta que el bloque termine:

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

- `n` es el propio valor. Lo que cambia el bloque queda ahí para el siguiente, también si el bloque termina con `return` o un error.
- `total.get()` da una copia, y `total.set(5)` pone otro valor. Entre un `get` y un `set`, otro hilo puede cambiarlo, así que usa `lock` para un valor que depende del anterior.
- Haz el bloque corto, pues los demás esperan. Usar otra vez el mismo valor dentro de su propio `lock` termina el programa con un pánico.

## Envía valores

Un `Channel` lleva valores de un hilo a otro, en el orden en que se enviaron. `for` los recorre a medida que llegan, hasta que se cierra el canal:

<!-- high -->

```isimud
~ "{order} is ready" => "{order} está listo"
~ "soup" => "sopa"
~ "rice" => "arroz"
~ "cake" => "tarta"
```

```output
sopa está listo
arroz está listo
tarta está listo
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

- `receive()` espera un valor. Falla con un error si el canal está cerrado y no le quedan más.
- `Channel[int](10)` contiene hasta 10 valores, y `send` espera mientras está lleno. Sin un número no hay límite.
- Varios hilos pueden enviar y recibir en un canal. Cada valor va a uno solo de ellos.
- Enviar a un canal cerrado es un fallo en el programa, así que provoca un pánico.

## Errores en un hilo

Un error no se pierde. Aparece donde se espera la tarea:

<!-- high -->

```isimud
~ "a name is missing" => "falta un nombre"
~ "data of {name}" => "datos de {name}"
~ "Sorry: {error}" => "Lo siento: {error}"
```

```output
datos de ana
Lo siento: falta un nombre
```

<!-- medium -->

```isimud
~ "the number is odd" => "el número es impar"
~ "Sorry: {error}" => "Lo siento: {error}"
```

```output
Lo siento: el número es impar
```

<!-- low -->

```isimud
~ "the number is odd" => "el número es impar"
~ "Sorry: {error}" => "Lo siento: {error}"
```

```output
Lo siento: el número es impar
```

<!-- all -->

- Si nada espera una tarea que falló, el programa termina como con cualquier error que nada trata.
- Un pánico en un hilo termina el programa entero.
- Si todos los hilos esperan a otro, ninguno puede seguir. El programa termina entonces con un pánico que lo dice.
