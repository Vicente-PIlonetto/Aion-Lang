<!-- english: 7352088d4c87 -->

# Practica: memoria

Actividades sobre punteros, arrays, views y `defer`. Solo el nivel bajo los tiene.

Escribe cada programa en un archivo e inícialo con `isimud run`. Compara lo que muestra con lo que hay aquí, y solo entonces mira la solución. Hay otras buenas formas de escribir la mayoría.

Lo que terminas se guarda en este navegador.

## Sigue un puntero

```isimud predict
```

```output
```

## Espera hasta el final

```isimud predict
~ "first" => "primero"
~ "second" => "segundo"
~ "end of {n}" => "fin de {n}"
~ "start of {n}" => "inicio de {n}"
~ "last line" => "última línea"
```

```output
inicio de 0
fin de 0
inicio de 1
fin de 1
última línea
segundo
primero
```

## Cambia a través de una view

```isimud predict
```

```output
```

## Intercambia dos variables

Escribe una función `swap` que intercambie los valores de dos variables de quien la llama. Empieza con 3 y 8, y muestra las dos después de la llamada.

```hint
La función necesita las direcciones, así que sus parámetros son `*i32`. Guarda un valor en una variable mientras cambias el primero.
```

```isimud solution
```

```output
```

## Da la vuelta a un array

Escribe una función que reciba una view y ponga sus elementos en el orden contrario, sin un segundo array. Úsala con `[1, 2, 3, 4, 5]`.

```hint
Intercambia el primero con el último, luego el segundo con el penúltimo, y detente en el medio.
```

```isimud solution
```

```output
```

## Toma memoria y devuélvela

Toma espacio para diez números con `std.memory`, llénalo con los cuadrados del 0 al 9 y muestra su suma. Hay que devolver la memoria.

```hint
Escribe el `defer` con `memory.free` justo después de `memory.alloc`, para que no se pueda olvidar.
```

```isimud solution
```

```output
```
