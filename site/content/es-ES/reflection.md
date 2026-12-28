<!-- english: 382d19514f51 -->

# Examina los tipos

Algunos códigos deben funcionar con cualquier struct o clase: escribir un valor en un archivo, mostrarlo mientras se busca un error, comparar dos de ellos. Para eso, un programa puede recorrer los campos de un valor.

## Los campos de un valor

`for field in fields(item)` da una vuelta por cada campo. `field.name` es su nombre como texto, y `field.value`, su valor:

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

El compilador escribe las vueltas una detrás de otra, como si hubieras nombrado cada campo. No se busca nada mientras el programa se ejecuta, así que es tan rápido como escribirlo a mano.

`break`, `continue` y los nombres de bucles funcionan como en cualquier otro `for`. Los objetos de una clase que [extiende](inheritance.md) otra tienen los campos de las dos. Un enum no tiene campos; usa [`match`](enums.md) en ese caso.

## Cada vuelta tiene sus propios tipos

`field.value` tiene el tipo de su campo, así que el cuerpo tiene que tener sentido para todos. Este no lo tiene, pues un texto no tiene mitad:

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

Para tratar los tipos de forma distinta, pon el valor en un [`any`](any.md) y pregunta con `match`:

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
~ "something else" => "otra cosa"
```

```output
```

<!-- all -->

## Lo que sigue oculto

Un `for` sobre los campos solo tiene los que podrías nombrar en el mismo lugar. Fuera de una clase, quedan fuera sus campos `private` y `protected`. En otro archivo solo están los `public`:

<!-- high -->

```isimud
~ "inside: {field.name}" => "dentro: {field.name}"
~ "outside: {field.name}" => "fuera: {field.name}"
```

```output
fuera: owner
dentro: owner
dentro: balance
```

<!-- medium -->

```isimud
~ "inside: {field.name}" => "dentro: {field.name}"
~ "outside: {field.name}" => "fuera: {field.name}"
```

```output
fuera: owner
dentro: owner
dentro: balance
```

<!-- low -->

```isimud
~ "inside: {field.name}" => "dentro: {field.name}"
~ "outside: {field.name}" => "fuera: {field.name}"
```

```output
fuera: step
dentro: step
dentro: total
```

<!-- all -->

## Solo para leer

`field` representa un campo y no es un valor. No se puede guardar en una lista, y dar otro valor a `field.value` es un error. Para cambiar un campo, escribe su nombre.

## Una struct a partir de sus campos

`build` hace el camino inverso: crea una struct a partir de algo que sabe un valor para cada nombre. Para cada campo llama al método con el nombre de su tipo, que es `int`, `float`, `decimal`, `bool` o `string`, y le da el nombre del campo:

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

`int` también llena los campos de otros tamaños, y el programa se detiene si un número no cabe. Los campos de otros tipos no se pueden llenar así.

Un archivo solo puede crear así una struct cuyos campos puede usar. Una función que recibe un tipo, como `read[T]`, también puede crear una struct con campos privados si el archivo que la declara le dio ese tipo.
