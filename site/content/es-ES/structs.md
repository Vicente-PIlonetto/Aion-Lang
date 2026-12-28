<!-- english: 46db6634b759 -->

# Structs

Una struct agrupa valores bajo un nombre. Crea una dando un valor a cada campo, en cualquier orden:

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

<!-- medium -->

Los campos también pueden ir en una línea, separados por comas: `struct Point { x: int, y: int }`.

<!-- low -->

Los campos también pueden ir en una línea, separados por comas: `struct Point { x: i32, y: i32 }`.

<!-- all -->

## Las structs se copian

Asignar una struct, pasarla a una función o devolverla hace una copia. Cambiar la copia no afecta a la original:

<!-- high -->

```isimud
~ "a.x is {a.x} and b.x is {b.x}" => "a.x es {a.x} y b.x es {b.x}"
```

```output
a.x es 1 y b.x es 10
```

<!-- medium -->

```isimud
~ "a.x is {a.x} and b.x is {b.x}" => "a.x es {a.x} y b.x es {b.x}"
```

```output
a.x es 1 y b.x es 10
```

<!-- low -->

```isimud
~ "a.x is {a.x} and b.x is {b.x}" => "a.x es {a.x} y b.x es {b.x}"
```

```output
a.x es 1 y b.x es 10
```

<!-- medium low -->

Solo pueden cambiar los campos de un `var`.

<!-- all -->

## Structs dentro de structs

Un campo puede ser otra struct. Llega a lo que contiene con más puntos:

<!-- high -->

```isimud
~ "sun" => "sol"
~ "{c.name} at ({c.center.x}, {c.center.y})" => "{c.name} en ({c.center.x}, {c.center.y})"
```

```output
sol! en (2.5, 0.0)
```

<!-- medium -->

```isimud
~ "({c.center.x}, {c.center.y}), radius {c.radius}" => "({c.center.x}, {c.center.y}), radio {c.radius}"
```

```output
(2.5, 0.0), radio 5.0
```

<!-- low -->

```isimud
~ "({c.center.x}, {c.center.y}), radius {c.radius}" => "({c.center.x}, {c.center.y}), radio {c.radius}"
```

```output
(2.5, 0.0), radio 5.0
```

<!-- all -->

Una struct no puede contenerse a sí misma, pues nunca terminaría. Puede contener una [lista](lists.md) o un [mapa](maps.md) de sí misma.

## Compara

`==` dice si todos los campos son iguales, y `!=`, si alguno no lo es:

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

Los dos lados tienen que ser de la misma struct. No hay un orden entre ellas, así que `<` no funciona.

## Uso en otros archivos

Pon `public` antes de una struct para usarla en otros archivos, y antes de cada campo que puedan leer o cambiar. Una struct con un campo privado solo se puede crear en su propio archivo, que así controla lo que entra en ella. [Módulos](modules.md) tiene un ejemplo.

## Muestra

<!-- high -->

`print`, `println` y `string` escriben una struct con los nombres de sus campos, lo que ayuda a encontrar errores:

<!-- medium low -->

`print` y `println` escriben una struct con los nombres de sus campos, lo que ayuda a encontrar errores. `string` también, con [`std.string`](std-string.md):

<!-- high -->

```isimud
~ "from {Point(x: 0, y: 0)}" => "desde {Point(x: 0, y: 0)}"
```

```output
Point(x: 1, y: 2)
desde Point(x: 0, y: 0)
```

<!-- medium -->

```isimud
~ "from {Point(x: 0, y: 0)}" => "desde {Point(x: 0, y: 0)}"
```

```output
Point(x: 1, y: 2)
desde Point(x: 0, y: 0)
```

<!-- low -->

```isimud
~ "from {Point(x: 0, y: 0)}" => "desde {Point(x: 0, y: 0)}"
```

```output
Point(x: 1, y: 2)
desde Point(x: 0, y: 0)
```

<!-- all -->

Un [enum](enums.md) se escribe como su variante, como en `Circle(radius: 2.0)`.

## Métodos

Una función dentro de una struct que recibe `self` es un método. Se llama sobre un valor, después de un punto:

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

Como las structs se copian, un método no puede cambiar el valor sobre el que se llama. Para cosas que cambian, usa una [clase](classes.md).

Los [enums](enums.md) también pueden tener métodos.
