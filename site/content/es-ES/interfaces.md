<!-- english: 35155fadd02e -->

# Interfaces

Una interfaz enumera métodos. Una struct, un enum o una clase que la nombra tiene que tenerlos todos, y entonces sirve donde se pida la interfaz:

<!-- high -->

```aion
```

```output
```

<!-- medium -->

```aion
```

```output
```

<!-- low -->

```aion
```

```output
```

<!-- all -->

## El compilador lo comprueba

Dejarse un método es un error:

<!-- high -->

```aion error
```

```output
```

<!-- medium -->

```aion error
```

```output
```

<!-- low -->

```aion error
```

```output
```

<!-- all -->

## Varias a la vez

Un tipo puede tener varias interfaces, separadas por comas. En una clase van después de la clase que extiende, si la hay: `class Dog(Animal, Named)`.

<!-- high -->

```aion
~ "Name: {item.name()}" => "Nombre: {item.name()}"
~ "Price: {item.price()}" => "Precio: {item.price()}"
```

```output
Nombre: Dune
Precio: 1290
```

<!-- medium -->

```aion
~ "Size: {item.size()}" => "Tamaño: {item.size()}"
~ "Price: {item.price()}" => "Precio: {item.price()}"
```

```output
Tamaño: 16
Precio: 20
```

<!-- low -->

```aion
```

```output
```

<!-- all -->

Una interfaz también puede [recibir tipos](generics.md#ask-for-something), como en `interface Comparable[T]`.
