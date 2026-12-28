<!-- english: 993f9a4d4638 -->

# Funciones

<!-- high -->

Una función enumera sus parámetros, aquí con sus tipos. `return` da su resultado:

<!-- medium low -->

Una función enumera sus parámetros con sus tipos. El tipo del resultado va antes del nombre, como en C, y `return` lo da:

<!-- high -->

```isimud
~ "Hello, {name}!" => "¡Hola, {name}!"
```

```output
42
¡Hola, Ana!
```

<!-- medium -->

```isimud
~ "Hello, {name}!" => "¡Hola, {name}!"
```

```output
42
¡Hola, Ana!
```

<!-- low -->

```isimud
~ "Hello, {name}!" => "¡Hola, {name}!"
```

```output
42
¡Hola, Ana!
```

<!-- all -->

El orden de las funciones en un archivo no importa.

<!-- high -->

## El tipo del resultado

El primer `return` decide el tipo del resultado, y los demás tienen que coincidir. También puedes escribirlo después de `->`, lo que ayuda a quien lee la función y le permite devolver números enteros como `float`:

```isimud
```

```output
```

Una función sin un `return` que dé un valor no devuelve nada. Si el tipo de todos los `return` depende de la propia función, hay que escribirlo.

<!-- medium low -->

Una función sin tipo no devuelve nada, como `greet`.

<!-- all -->

## Todos los caminos tienen que devolver

Una función con resultado tiene que devolver uno por cualquier camino. El compilador lo comprueba:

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

<!-- high -->

## Los parámetros son variables

Una función puede cambiar sus parámetros. Eso nunca afecta a quien la llama, que conserva sus propios valores:

```isimud
```

```output
```

<!-- medium low -->

## Los parámetros no cambian

Un parámetro no puede cambiar. Cópialo en un `var` para trabajar con él, lo que nunca afecta a quien llama:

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

## Parámetros con un valor por defecto

Da a un parámetro un valor por defecto con `=`, y las llamadas pueden omitirlo:

<!-- high -->

```isimud
~ "Hello" => "Hola"
~ "Hi" => "Buenas"
```

```output
Hola, Ana!
Buenas, Bia!
Buenas, Bia!
```

<!-- medium -->

```isimud
~ "Hi" => "Buenas"
~ "Hello" => "Hola"
```

```output
Hola, Ana!
Buenas, Bia!
Buenas, Bia!
```

<!-- low -->

```isimud
~ "Hi" => "Buenas"
~ "Hello" => "Hola"
```

```output
Hola, Ana!
Buenas, Bia!
Buenas, Bia!
```

<!-- all -->

Un valor por defecto es un número, `true`, `false`, un texto, o una lista o un mapa de ellos, como `[]`. Los parámetros que lo tienen van al final.

## Argumentos con nombre

Un argumento puede llevar el nombre de su parámetro. Eso dice para qué sirve un valor, y llega a un parámetro sin los anteriores:

<!-- high -->

```isimud
~ "Hello" => "Hola"
~ "Hi" => "Buenas"
```

```output
Hola, Ana!
Buenas, Bia.
```

<!-- medium -->

```isimud
~ "Hi" => "Buenas"
~ "Hello" => "Hola"
```

```output
Hola, Ana!
Buenas, Bia.
```

<!-- low -->

```isimud
~ "Hi" => "Buenas"
~ "Hello" => "Hola"
```

```output
Hola, Ana!
Buenas, Bia.
```

<!-- all -->

Los nombres funcionan en funciones, métodos y el `init` de una clase. Van después de los argumentos sin nombre y en el orden de los parámetros, ya que los argumentos se calculan en el orden en que están escritos.

<!-- high -->

## Parámetros sin tipo

Omite el tipo de un parámetro, y la función acepta valores de cualquier tipo con el que su cuerpo pueda trabajar:

```isimud
~ "ship" => "tele"
~ "yard" => "visión"
```

```output
3
0.75
televisión
```

Los tipos se comprueban igualmente antes de que el programa se ejecute. Cuando una llamada no encaja, el error dice qué era cada parámetro:

```isimud error
~ "yard" => "visión"
```

```output
```

El compilador hace una versión de la función para cada combinación de tipos con la que se llama, así que omitir los tipos no hace más lento un programa.

<!-- high medium -->

## Funciones como valores

Una función se puede dar a otra, o guardar en una variable o en un objeto. `fn int(int)` es el tipo de una que recibe un `int` y devuelve otro, y `fn(string)`, el de una que no devuelve nada.

<!-- high -->

Una función sin nombre tiene sus parámetros y una expresión, una asignación a un campo de un objeto, como en `fn(text): person.name = text`, o un `append`, como en `fn(text): names.append(text)`. Si el lugar donde está ya dice los tipos de los parámetros, no hace falta escribirlos:

```isimud
```

```output
```

Para más que una expresión, ponle un nombre a la función y da ese nombre. Así guarda un objeto lo que hay que hacer después:

```isimud
```

```output
```

<!-- medium -->

Una función sin nombre tiene sus parámetros y un bloque. Si el lugar donde está ya dice los tipos de los parámetros, no hace falta escribirlos:

```isimud
```

```output
```

El tipo del resultado es el de su primer `return`.

<!-- high medium -->

Tiene una copia de cada variable que usa, hecha donde está escrita. Cambiar la variable después no cambia la copia, y la función tampoco puede cambiarla. Un objeto no se copia, así que lo que la función cambia en él se ve en todas partes. Las funciones no se pueden comparar ni imprimir.

<!-- low -->

## Funciones como valores

Una función sin nombre, como `fn(n: i32) { return n + 1 }`, se puede dar a funciones de archivos de los otros niveles y a [`sort`](lists.md). Tiene copias de las variables que usa. En los archivos de nivel bajo, `fn i32(i32)` es el tipo de un puntero a una función de [C](c-and-rust.md), que no tiene copias.

<!-- all -->

## Público y privado

Una función es privada: solo su propio archivo puede usarla. Pon `public` antes para usarla en [otros archivos](modules.md), como en `public fn`. Escribir `private fn` es lo mismo que omitirlo, y dice que es a propósito. Las structs, los enums y los campos de las structs funcionan igual.

## Recursión

Una función puede llamarse a sí misma. Si nunca se detiene, el programa termina con un mensaje claro en vez de fallar sin explicación:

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
