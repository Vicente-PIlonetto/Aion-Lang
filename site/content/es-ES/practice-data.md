<!-- english: de2ba1caebad -->

# Practica: datos

Actividades sobre listas, mapas, structs, enums y errores.

Escribe cada programa en un archivo e inícialo con `aion run`. Compara lo que muestra con lo que hay aquí, y solo entonces mira la solución. Hay otras buenas formas de escribir la mayoría.

Lo que terminas se guarda en este navegador.

## Copia una lista

<!-- high -->

```aion predict
```

```output
```

<!-- medium -->

```aion predict
```

```output
```

<!-- low -->

```aion predict
```

```output
```

<!-- all -->

Si esto te sorprendió, [Listas](lists.md) explica el motivo.

## Encaja un valor

<!-- high -->

```aion predict
```

```output
```

<!-- medium -->

```aion predict
```

```output
```

<!-- low -->

```aion predict
```

```output
```

<!-- all -->

## Trata un error

<!-- high -->

```aion predict
~ "start" => "inicio"
~ "end" => "fin"
~ "caught: {error}" => "tratado: {error}"
~ "after" => "después"
~ "{n} is negative" => "{n} es negativo"
~ "{n} is fine" => "{n} vale"
```

```output
inicio
3 vale
tratado: -1 es negativo
después
```

<!-- medium -->

```aion predict
~ "start" => "inicio"
~ "end" => "fin"
~ "caught: {error}" => "tratado: {error}"
~ "after" => "después"
~ "{n} is negative" => "{n} es negativo"
~ "{n} is fine" => "{n} vale"
```

```output
inicio
3 vale
tratado: -1 es negativo
después
```

<!-- low -->

```aion predict
~ "start" => "inicio"
~ "end" => "fin"
~ "caught: {error}" => "tratado: {error}"
~ "after" => "después"
~ "{n} is negative" => "{n} es negativo"
~ "{n} is fine" => "{n} vale"
```

```output
inicio
3 vale
tratado: -1 es negativo
después
```

<!-- all -->

## Encuentra el mayor

Escribe una función que reciba una lista de números y devuelva el mayor. Úsala con `[4, 19, 7, 12]`.

```hint
Empieza con el primer elemento como el mayor, y cámbialo cuando aparezca uno mayor.
```

<!-- high -->

```aion solution
```

```output
```

<!-- medium -->

```aion solution
```

```output
```

<!-- low -->

```aion solution
```

```output
```

<!-- all -->

## Cuenta votos

Cuenta cuántas veces está cada nombre en `["ana", "bia", "ana", "caio", "ana", "bia"]`, y muestra cada nombre con sus votos.

```hint
`votes.get(name, 0)` da 0 para un nombre que todavía no está. Un `for` sobre un mapa recorre sus claves.
```

<!-- high -->

```aion solution
```

```output
```

<!-- medium -->

```aion solution
```

```output
```

<!-- low -->

```aion solution
```

```output
```

<!-- all -->

## Suma un carrito

Crea una struct `Item` con un nombre, un precio en céntimos y una cantidad. Llena una lista con 2 panes de 350 y 3 manzanas de 120, y muestra el total.

```hint
Multiplica el precio de cada artículo por su cantidad, y suma los resultados.
```

<!-- high -->

```aion solution
~ "bread" => "pan"
~ "apple" => "manzana"
```

```output
```

<!-- medium -->

```aion solution
~ "bread" => "pan"
~ "apple" => "manzana"
```

```output
```

<!-- low -->

```aion solution
~ "bread" => "pan"
~ "apple" => "manzana"
```

```output
```

<!-- all -->

## Rechaza un valor malo

Escribe una función que devuelva la media de una lista, y que falle con el texto `the list is empty` ("la lista está vacía") si no contiene nada. Pruébala con `[7, 8, 9]` y con una lista vacía.

```hint
Comprueba el tamaño antes de dividir. Quien llama trata el error.
```

<!-- high -->

```aion solution
~ "Sorry: {error}" => "Lo siento: {error}"
```

```output
8.0
Lo siento: the list is empty
```

<!-- medium -->

```aion solution
~ "Sorry: {error}" => "Lo siento: {error}"
```

```output
8.0
Lo siento: the list is empty
```

<!-- low -->

```aion solution
~ "Sorry: {error}" => "Lo siento: {error}"
```

```output
8.0
Lo siento: the list is empty
```

<!-- all -->

Sigue con los [objetos](practice-objects.md), o lee los [ejemplos](examples.md) y cámbialos.
