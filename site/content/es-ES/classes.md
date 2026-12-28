<!-- english: 62d96a1209b0 -->

# Clases

Una clase crea objetos: valores con campos y con funciones propias, llamadas métodos. Un método recibe su objeto como `self`:

<!-- high -->

```isimud
~ "apples" => "manzanas"
```

```output
5 manzanas
```

<!-- medium -->

```isimud
~ "apples" => "manzanas"
```

```output
5 manzanas
```

<!-- low -->

```isimud
```

```output
```

<!-- all -->

Un campo con un valor después de `=` se puede omitir cuando se crea el objeto.

## Los objetos se comparten

Eso es lo que diferencia una clase de una [struct](structs.md). Otra variable, una lista o una función que recibe un objeto recibe el mismo, no una copia:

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

`==` dice si los dos son el mismo objeto. Usa una struct para un valor, como un punto o una fecha, y una clase para algo que cambia y que usan varias partes de un programa, como una cuenta.

## Crea un objeto con init

`init` se ejecuta cuando se crea un objeto. Recibe los valores entre paréntesis y tiene que dar un valor a cada campo:

<!-- high -->

```isimud
~ "a deposit cannot be negative" => "un ingreso no puede ser negativo"
~ "{account.owner} has {account.balance}" => "{account.owner} tiene {account.balance}"
```

```output
Ana tiene 50.0
un ingreso no puede ser negativo
```

<!-- medium -->

```isimud
~ "{account.owner} has {account.balance}" => "{account.owner} tiene {account.balance}"
```

```output
Ana tiene 50.0
```

<!-- low -->

```isimud
~ "{account.number} has {account.balance}" => "{account.number} tiene {account.balance}"
```

```output
7 tiene 50
```

<!-- all -->

Sin un `init`, los campos se pasan por su nombre, como en el primer ejemplo.

## Oculta lo que hay dentro

Un miembro `private` es solo para los métodos de la clase. Así, nada más puede dejar un objeto en un estado sin sentido:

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

| Palabra | Quién puede usar el miembro |
| --- | --- |
| `private` | La clase |
| `protected` | La clase y las que la [extienden](inheritance.md) |
| ninguna | El archivo entero |
| `public` | También otros archivos |

Los métodos e `init` también pueden llevar estas palabras.

## Funciones y constantes de la clase

Una función en una clase que no recibe `self` pertenece a la clase y no a un objeto. Es un buen lugar para otra forma de crear uno, a menudo llamada fábrica:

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

## Un objeto o nada

`Node?` es el tipo de una variable que contiene un `Node` o `null`. Así es como los objetos forman cadenas y árboles:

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

Un campo así empieza como `null` si no recibe un valor. Usar un `null` como objeto detiene el programa con un [pánico](errors.md) que indica la línea.

## Cuando un objeto termina

Un objeto se libera en cuanto nada lleva a él. `drop` se ejecuta justo antes, para cerrar o devolver lo que el objeto tiene:

<!-- high -->

```isimud
~ "{self.name} closes" => "{self.name} se cierra"
~ "The front door" => "La puerta principal"
~ "inside" => "dentro"
~ "outside" => "fuera"
```

```output
dentro
La puerta principal se cierra
fuera
```

<!-- medium -->

```isimud
~ "{self.name} closes" => "{self.name} se cierra"
~ "The front door" => "La puerta principal"
~ "inside" => "dentro"
~ "outside" => "fuera"
```

```output
dentro
La puerta principal se cierra
fuera
```

<!-- low -->

```isimud
~ "door {self.number} closes" => "la puerta {self.number} se cierra"
~ "inside" => "dentro"
~ "outside" => "fuera"
```

```output
dentro
la puerta 3 se cierra
fuera
```

<!-- all -->

Los objetos también pueden llevar de vuelta a sí mismos, como un padre que tiene hijos que tienen a su padre. Isimud también los encuentra y los libera, pero más tarde: cuando hay muchos objetos o cuando el programa termina. Si importa el momento de un `drop`, pon antes `null` en uno de los lados.
