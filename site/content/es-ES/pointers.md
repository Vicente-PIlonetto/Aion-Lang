<!-- english: 134506cbb062 -->

# Punteros

Un puntero contiene la dirección de un valor en vez del valor. Con uno, una función puede cambiar una variable de quien la llama, y los valores se pueden enlazar unos con otros. Solo el nivel bajo tiene punteros.

```isimud
```

```output
```

- `*i32` es el tipo de un puntero a un `i32`.
- `&x` da un puntero a `x`, que tiene que ser un `var`, o a una parte de uno, como en `&point.x`.
- `*a` es aquello a lo que apunta `a`. Se puede leer y escribir.

Un puntero puede llevar a números, `bool`, otros punteros, [views](arrays.md#views), y arrays y structs que solo contengan eso. Las listas y los textos llevan la cuenta de quién los usa, y un puntero la rompería.

## unsafe

El compilador no puede saber si aquello a lo que apunta un puntero todavía existe. Por eso, todo lo que depende de ello tiene que ir en un bloque `unsafe`, que marca dónde mirar cuando hay un error de memoria:

```isimud error
```

```output
```

Estos casos lo necesitan:

- Usar aquello a lo que apunta un puntero: `*p`, `p.x` y `p[i]`.
- Mover un puntero: `p + 1` y `p - 1`.
- Crear una view, como en `p[0..10]`.
- Cambiar su tipo, como en `p as *u8`, y crear uno a partir de una dirección, como en `4096 as *u8`.

Crear un puntero con `&x`, comparar dos con `==` y leer la dirección con `p as u64` no lo necesitan.

Un puntero a una variable solo vale hasta que termina el bloque de esa variable. Retornar su dirección es un error, pero nada detecta otros usos después de eso. Para valores que viven más, toma memoria con [`std.memory`](std-memory-low.md). Los [dueños](owners.md) la liberan solos, sin `unsafe`.

Una función que no puede garantizar que es segura se declara como `unsafe fn`. Sus llamadas también necesitan `unsafe`, y su cuerpo ya es un bloque así.

## null

`null` es un puntero a nada. Compruébalo con `==`. Usarlo detiene el programa y muestra la línea, en vez de seguir con basura:

```isimud panic
```

```output
```

## Structs

`p.x` es una forma corta de `(*p).x`. Una struct puede tener un puntero a su propio tipo, lo que forma una cadena de valores:

```isimud
```

```output
```

## Valores uno al lado del otro

`p[i]` es el valor que está `i` posiciones después de `p`, y `p + i` es un puntero a él. Un puntero no conoce ningún tamaño, así que el índice no se comprueba. [Arrays y views](arrays.md) comprueban los suyos.

```isimud
```

```output
```

## Variables fuera de las funciones

Los archivos de nivel bajo pueden tener variables fuera de las funciones. Todas las funciones del archivo las comparten, y duran tanto como el programa:

```isimud
```

```output
```

- Su primer valor tiene que estar hecho de literales, pues nada se ejecuta antes de `main`.
- Un `var` necesita `unsafe`, ya que C, un hilo o una interrupción pueden cambiarlo en cualquier momento. Un `let` nunca cambia y no lo necesita, salvo que tenga una view, cuyos elementos pueden cambiar.
- Contienen aquello a lo que puede llevar un puntero, así que nada de textos ni listas.
- Los otros archivos no las ven. Dales una función pública.

## defer

`defer` ejecuta una instrucción cuando termina el bloque en el que está: en su última línea, por `return`, `break` o `continue`, o por un [error](errors.md). Así, lo que hay que deshacer queda junto a lo que se hizo. Si hay varios, se ejecutan del último al primero.

```isimud
~ "open" => "abre"
~ "close" => "cierra"
~ "write" => "escribe"
```

```output
abre
escribe
cierra
abre
cierra
```

Un `return` o `break` no puede salir de la instrucción de un `defer`. Un pánico no la ejecuta, ya que termina el programa al instante.
