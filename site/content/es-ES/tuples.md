<!-- english: c17089186b67 -->

# Tuplas

Una tupla contiene unos pocos valores juntos, cada uno con su propio tipo, sin darles un nombre:

<!-- high -->

```isimud
~ "{name} is {age}" => "{name} tiene {age}"
```

```output
("Ana", 30)
Ana
Ana tiene 30
```

<!-- medium -->

```isimud
~ "{name} is {age}" => "{name} tiene {age}"
```

```output
("Ana", 30)
Ana
Ana tiene 30
```

<!-- low -->

```isimud
~ "{x} and {y}" => "{x} y {y}"
```

```output
(3, 0.5)
3
3 y 0.5
```

<!-- all -->

El número entre corchetes tiene que estar escrito en el código, pues cada posición tiene su propio tipo. Para más de dos o tres valores, una [struct](structs.md) es más fácil de leer, ya que sus campos tienen nombre.

## Varios resultados

Una función puede dar más de un valor:

<!-- high -->

```isimud
~ "from {low} to {high}" => "de {low} a {high}"
```

```output
de 2 a 9
```

<!-- medium -->

```isimud
~ "{times} times, and {rest} left" => "{times} veces, y sobran {rest}"
```

```output
3 veces, y sobran 2
```

<!-- low -->

```isimud
~ "{times} times, and {rest} left" => "{times} veces, y sobran {rest}"
```

```output
3 veces, y sobran 2
```

<!-- all -->

El tipo de una tupla se escribe como la tupla: `(int, string)`.

<!-- high -->

## Varias variables a la vez

Lo mismo funciona sin una función. Todos los valores se calculan antes de que cambie ninguna variable, así que dos variables pueden intercambiarse:

```isimud
```

```output
```

<!-- all -->

## En listas

Las tuplas se comparan por su primer valor y, si son iguales, por el siguiente. Por eso, una lista de ellas se puede ordenar:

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

## Como claves

Las tuplas de números enteros, `bool` y `string` pueden ser las claves de un [mapa](maps.md), como las casillas de un tablero:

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

Los paréntesis son necesarios: `board[(1, 1)]`.
