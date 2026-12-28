<!-- english: 54d2c6294357 -->

# Arrays y views

Un array contiene una cantidad fija de valores dentro de la propia variable. Una view es un puntero junto con un tamaño, y da acceso a valores que están en otro lugar. Solo el nivel bajo los tiene.

```isimud
```

```output
```

- `[u8; 4]` es el tipo de un array de cuatro `u8`.
- `[]u8` es el tipo de una view de cualquier cantidad de ellos.

Los dos pueden contener números, `bool`, punteros, views, y arrays y structs que solo contengan eso. Para textos, o una cantidad de valores que cambia, usa una [lista](lists.md).

## Arrays

`[0; 64]` es un array con el mismo valor 64 veces. El tamaño es un número escrito en el programa o el nombre de una [constante](constants.md).

Un array se copia entero, como un número: cuando va a otra variable, a una función o a una struct. No toma memoria del sistema, lo que lo hace bueno para buffers pequeños. Uno puede ocupar hasta 256 KiB, pues está en la pila. Para más, usa [`memory.alloc`](std-memory-low.md#alloc).

```isimud
```

```output
```

Los índices se comprueban. Uno fuera del array detiene el programa y muestra la línea:

```isimud panic
```

```output
```

`len(data)` da el tamaño, y `for value in data` recorre los valores.

## Views

`data[1..3]` es una view del segundo y el tercer valor de `data`. Se puede omitir cualquiera de los extremos, así que `data[..]` es todo el array. Una view no copia nada: un cambio a través de ella es un cambio en el original.

```isimud
```

```output
```

Crear una view necesita [`unsafe`](pointers.md#unsafe), porque nada detecta si la view se usa cuando el array ya no existe. Devolver una view de una variable de la función es un error. Usar una view no lo necesita, ya que sus índices se comprueban.

Un puntero también da una view, como en `p[0..count]`. Aquí el final es necesario, pues un puntero no conoce ningún tamaño. Una parte de una view es una view y no necesita `unsafe`.

`==` compara los valores de dos views, no dónde están.

## Texto como bytes

`b"text"` es una view de los bytes UTF-8 de un texto. No necesita [`std.string`](std-string-low.md). Las llaves no significan nada dentro de él.

```isimud
```

```output
```

Los bytes están en el propio programa, así que la view siempre vale. Están una sola vez: si el programa los cambia, el mismo `b"text"` tiene los bytes cambiados la próxima vez que se ejecuta.

[`std.io`](std-io-low.md#read) lee y escribe archivos mediante views de bytes.
