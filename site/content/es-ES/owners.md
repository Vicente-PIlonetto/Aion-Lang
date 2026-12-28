<!-- english: 0a2ae8500d5b -->

# Dueños

Un dueño es quien libera una memoria. Lo hace solo, y el compilador encuentra todo uso posterior. El código con dueños no necesita `free` ni [`unsafe`](pointers.md#unsafe). Solo el nivel bajo los tiene.

- `own []T` tiene valores uno al lado del otro y sabe cuántos. [`memory.own`](std-memory-low.md#own) crea uno.
- `own *T` tiene un valor, o es `null`. [`memory.new`](std-memory-low.md#new) crea uno.

Se usan como las [vistas](arrays.md#views) y los [punteros](pointers.md): `nums[0]`, `len(nums)`, `node.value`. Los índices se comprueban, y `null` detiene el programa.

## Un dueño a la vez

Guardar un dueño en otra variable, retornarlo o pasarlo a un parámetro con un tipo `own` lo entrega. La variable que lo tenía no puede usarse hasta que reciba otro valor:

```isimud error
```

```output
```

Si solo algunos caminos lo entregan, no puede usarse después de que se juntan.

La memoria se libera cuando termina el bloque de la variable, también con `return` o un error, y cuando la variable recibe otro valor. Una struct con un dueño en un campo también se entrega entera, nunca se copia, y libera lo que tiene.

## Préstamos

La mayoría de las funciones solo miran un valor. `ref` se lo presta, y el dueño sigue donde estaba:

```isimud
```

```output
```

- `ref []T` y `ref *T` solo leen. `ref var []T` y `ref var *T` también pueden cambiar los valores.
- Un dueño se presta por su nombre o por una parte de él, como en `nums[0..2]`. Una variable se presta con `&x`.
- Un préstamo solo puede ser un parámetro o una variable de una función. No puede retornarse, ni estar en una struct o una lista.

Mientras un préstamo todavía se usa más adelante, lo que presta no puede cambiar, entregarse ni llegar al final de su bloque. Mientras se usa un `ref var`, nada más puede usar lo que presta:

```isimud error
```

```output
```

## Dueños en structs

Una struct puede ser dueña de la siguiente, lo que forma una lista que se libera entera. Un dueño solo sale de un campo con [`memory.take`](std-memory-low.md#take), que deja `null` en su lugar:

```isimud
```

```output
```

## Con punteros

El código que necesita un puntero, como para C, lo consigue en `unsafe`. `memory.release` da el puntero de un dueño, y desde entonces quien libera eres tú. `memory.adopt` crea un dueño con lo que dio `alloc`:

```isimud
```

```output
```

`unsafe` no desactiva lo que esta página dice sobre dueños y préstamos.

## Lo que no pueden hacer

- Un dueño lleva a lo que puede llevar un [puntero](pointers.md), o a otros dueños. No tiene listas ni textos.
- Listas, mapas, arrays, tuplas, enums, clases y variables fuera de funciones no pueden tener dueños.
- [Las funciones para cualquier tipo](generics.md), las funciones sin nombre y otros [hilos](threads.md) no pueden recibirlos.
- Un [método](structs.md) recibe la struct como valor, así que llamarlo entrega una struct que tiene un dueño. Escribe en su lugar una función que reciba un `ref`.
- Dos partes de la misma memoria no pueden prestarse con `ref var` a la vez, aunque no se superpongan.

Algunos programas correctos se rechazan por estas reglas. Pueden usar punteros.
