<!-- english: 4f275c4aa81c -->

# std.memory en el nivel bajo

Toma memoria del sistema y la devuelve. Impórtala con `import std.memory`. Solo el nivel bajo la tiene, pues trabaja con [punteros](pointers.md).

| Función | Da | Necesita `unsafe` |
| --- | --- | --- |
| [`memory.alloc::<T>(count)`](std-memory-low.md#alloc) | `*T` | No |
| [`memory.try_alloc::<T>(count)`](std-memory-low.md#try-alloc) | `*T` | No |
| [`memory.free(pointer)`](std-memory-low.md#free) | | Sí |
| [`memory.resize(pointer, count)`](std-memory-low.md#resize) | `*T` | Sí |
| [`memory.own::<T>(count)`](std-memory-low.md#own) | `own []T` | No |
| [`memory.new(value)`](std-memory-low.md#new) | `own *T` | No |
| [`memory.take(place)`](std-memory-low.md#take) | el dueño | No |
| [`memory.release(owner)`](std-memory-low.md#release-and-adopt) | `*T` | Sí |
| [`memory.adopt(pointer, count)`](std-memory-low.md#release-and-adopt) | `own []T` | Sí |
| [`memory.copy(from, to, count)`](std-memory-low.md#copy) | | Sí |
| [`memory.size_of::<T>()`](std-memory-low.md#size-of) | `i64` | No |
| [`memory.read_volatile(from)`](std-memory-low.md#volatile) | `T` | Sí |
| [`memory.write_volatile(to, value)`](std-memory-low.md#volatile) | | Sí |

`T` representa el tipo de los valores, que puede ser un número, `bool`, un puntero, una [view](arrays.md#views), o un array o una struct que solo contenga eso. Las cantidades son de valores, no de bytes.

Las [listas](lists.md) y los textos toman y devuelven su memoria solos. Usa este módulo cuando necesites controlarla.

## alloc

`*T memory.alloc::<T>(count: i64)` da memoria para `count` valores uno al lado del otro, todos cero. Si no hay suficiente, el programa se detiene.

```isimud
```

```output
```

Escribe el `free` justo después del `alloc`, con [`defer`](pointers.md#defer). Así se ejecuta termine como termine la función.

## try_alloc

`*T memory.try_alloc::<T>(count: i64)` hace lo mismo, pero da `null` cuando no hay suficiente memoria, para que el programa pueda seguir.

```isimud
```

```output
```

## free

`memory.free(pointer: *T)` devuelve la memoria. Recibe el puntero que dio `alloc`, `try_alloc` o `resize`, y no hace nada con `null`.

Después, la memoria pertenece a otro. Usar el puntero otra vez, o devolverla dos veces, rompe el programa.

## Errores que encuentra el compilador

El compilador sigue cada puntero dentro de su función. Usar memoria que todos los caminos ya liberaron, o liberarla dos veces, es un error:

```isimud error
```

```output
```

Lo que puede estar mal es una [advertencia](command-line.md#warnings), y el programa se ejecuta. Así es cuando solo algunos caminos liberaron la memoria, o cuando nada la libera:

```isimud
```

```output
```

No lo ve todo. No se sigue lo que hace una función con un puntero que recibe, ni los punteros en structs, ni las variables que llevan a la misma memoria solo en algunos caminos.

## resize

`*T memory.resize(pointer: *T, count: i64)` hace sitio para más o menos valores y conserva los que caben. Los nuevos son cero. Los valores pueden cambiar de lugar, así que usa solo el puntero que da. Con `null` funciona como `alloc`.

```isimud
```

```output
```

## own

`own []T memory.own::<T>(count: i64)` da `count` valores, todos cero, que se liberan cuando ya nadie los tiene. [Dueños](owners.md) explica cómo funcionan.

```isimud
```

```output
```

`memory.resize(owner, count)` hace lugar para más o menos valores y `memory.free(owner)` los libera antes. Con un dueño, ninguno de los dos necesita `unsafe`:

```isimud
```

```output
```

## new

`own *T memory.new(value: T)` mueve un valor a una memoria solo suya, y da su dueño.

```isimud
```

```output
```

## take

`memory.take(place)` saca un dueño de una variable, de un campo o de un elemento, y deja `null` o ningún valor en su lugar.

```isimud
```

```output
```

## release y adopt

`*T memory.release(owner)` da el puntero de un dueño, que ya nada libera. `own []T memory.adopt(pointer: *T, count: i64)` crea un dueño con memoria de `alloc`, `try_alloc` o `resize`. Los dos necesitan `unsafe`. [Dueños](owners.md#with-pointers) tiene un ejemplo.

## copy

`memory.copy(from: *T, to: *T, count: i64)` copia valores de un lugar a otro, y los dos se pueden solapar.

```isimud
```

```output
```

## size_of

`i64 memory.size_of::<T>()` dice cuántos bytes ocupa un valor en la memoria. En una struct incluye el espacio que mantiene alineado cada campo.

```isimud
```

```output
```

## Acceso volátil

`T memory.read_volatile(from: *T)` y `memory.write_volatile(to: *T, value: T)` leen y escriben un número, `bool` o puntero exactamente una vez y en el orden escrito. El compilador puede omitir otras lecturas y escrituras que parecen inútiles, lo que es incorrecto para los registros de un dispositivo o un valor que cambia una interrupción.

```isimud
```

```output
```

También funcionan en programas [sin un sistema](kernels.md), igual que `copy` y `size_of`.
