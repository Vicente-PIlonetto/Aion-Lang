<!-- english: 7ae76de5b1cf -->

# Tipos que reciben tipos

Una `list[int]` y una `list[string]` funcionan igual, solo que con otros elementos. Tus propios tipos también pueden hacerlo. Los nombres entre corchetes representan tipos que se eligen después:

<!-- high -->

```isimud
~ "age" => "edad"
```

```output
Pair(left: 30, right: "edad")
```

<!-- medium -->

```isimud
~ "age" => "edad"
```

```output
Pair(left: 30, right: "edad")
```

<!-- low -->

```isimud
```

```output
```

<!-- all -->

Los valores dicen al compilador qué tipos usar. Cuando no pueden, escríbelos, como en `Pair[int, string](...)`.

El compilador hace el código para cada combinación de tipos que usa un programa, así que va tan rápido como si hubieras escrito cada una a mano.

## Clases y enums

Reciben tipos de la misma forma:

<!-- high -->

```isimud
~ "first" => "primero"
~ "second" => "segundo"
```

```output
segundo 1
```

<!-- medium -->

```isimud
~ "first" => "primero"
~ "second" => "segundo"
```

```output
segundo 1
```

<!-- low -->

```isimud
```

```output
```

<!-- all -->

Una clase puede [extender](inheritance.md) una que recibe tipos, como en `class Stack[T](Container[T])` o `class Words(Stack[string])`.

Un método puede recibir tipos propios. Una llamada los da después de su nombre, o los omite si los argumentos los indican:

<!-- high -->

```isimud
~ "books" => "libros"
```

```output
(1.0, 2)
("libros", 2)
```

<!-- medium -->

```isimud
~ "books" => "libros"
```

```output
(1.0, 2)
("libros", 2)
```

<!-- low -->

```isimud
~ "books" => "libros"
```

```output
(1.0, 2)
("libros", 2)
```

<!-- all -->

## Pide algo al tipo

Una función puede necesitar más de lo que da cualquier tipo. Después de un `:` va la [interfaz](interfaces.md) que el tipo tiene que tener:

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

Un tipo sin la interfaz es entonces un error en el lugar donde se llama a la función, con un mensaje sobre lo que falta. `[T: Named + Priced]` pide dos.
