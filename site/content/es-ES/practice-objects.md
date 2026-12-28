<!-- english: 621e3a82c515 -->

# Practica: objetos

Actividades sobre tuplas, métodos, clases, interfaces y tipos entre corchetes.

Escribe cada programa en un archivo e inícialo con `isimud run`. Compara lo que muestra con lo que hay aquí, y solo entonces mira la solución. Hay otras buenas formas de escribir la mayoría.

Lo que terminas se guarda en este navegador.

## Compartido o copiado

<!-- high -->

```isimud predict
```

```output
```

<!-- medium -->

```isimud predict
```

```output
```

<!-- low -->

```isimud predict
```

```output
```

<!-- all -->

## Qué método se ejecuta

<!-- high -->

```isimud predict
~ "machine" => "máquina"
~ "the {self.name()} starts" => "{self.name()}: en marcha"
```

```output
máquina: en marcha
robot: en marcha
```

<!-- medium -->

```isimud predict
~ "machine" => "máquina"
~ "the {self.name()} starts" => "{self.name()}: en marcha"
```

```output
máquina: en marcha
robot: en marcha
```

<!-- low -->

```isimud predict
~ "{self.arms()} arms start" => "{self.arms()} brazos en marcha"
```

```output
0 brazos en marcha
2 brazos en marcha
```

<!-- all -->

## El menor y el mayor

Escribe una función que recorra una lista de números una vez y devuelva el menor y el mayor. Úsala con `[4, 19, 7, 12]`.

```hint
Devuelve una tupla. Empieza con el primer elemento como los dos.
```

<!-- high -->

```isimud solution
~ "from {low} to {high}" => "de {low} a {high}"
```

```output
de 4 a 19
```

<!-- medium -->

```isimud solution
~ "from {low} to {high}" => "de {low} a {high}"
```

```output
de 4 a 19
```

<!-- low -->

```isimud solution
~ "from {low} to {high}" => "de {low} a {high}"
```

```output
de 4 a 19
```

<!-- all -->

## Una cuenta que nunca baja de cero

Escribe una clase para una cuenta con un saldo que nada más pueda cambiar. Tiene un método para ingresar y otro para retirar, que se niega a sacar más de lo que hay. Ingresa 100, retira 30 y después intenta retirar 500.

```hint
Haz el saldo `private`. El método para retirar puede devolver un `bool` que diga si funcionó.
```

<!-- high -->

```isimud solution
~ "The balance is {self.balance}" => "El saldo es {self.balance}"
```

```output
true
false
El saldo es 70
```

<!-- medium -->

```isimud solution
~ "The balance is {self.balance}" => "El saldo es {self.balance}"
```

```output
true
false
El saldo es 70
```

<!-- low -->

```isimud solution
~ "The balance is {self.balance}" => "El saldo es {self.balance}"
```

```output
true
false
El saldo es 70
```

<!-- all -->

## Una cola para cualquier tipo

En una cola, quien llega primero sale primero. Escribe una clase que reciba un tipo y tenga métodos para entrar, para salir y para decir cuántos esperan. Haz que entren 1, 2 y 3, y que salgan dos de ellos.

```hint
Guarda los elementos en una lista privada. `items.pop(0)` saca el primero y lo da.
```

<!-- high -->

```isimud solution
~ "{queue.size()} still waits" => "{queue.size()} todavía espera"
```

```output
1
2
1 todavía espera
```

<!-- medium -->

```isimud solution
~ "{queue.size()} still waits" => "{queue.size()} todavía espera"
```

```output
1
2
1 todavía espera
```

<!-- low -->

```isimud solution
~ "{queue.size()} still waits" => "{queue.size()} todavía espera"
```

```output
1
2
1 todavía espera
```

<!-- all -->

## Un árbol que ordena

En un árbol de búsqueda, los valores menores están a la izquierda de un nodo, y los demás, a su derecha. Escribe una clase para los nodos con un método que añada un valor y otro que los muestre todos en orden. Añade 5, 2, 8, 1 y 9.

```hint
Los campos son `left: Node?` y `right: Node?`. Para mostrar en orden, muestra lo que está a la izquierda, luego el valor y luego lo que está a la derecha.
```

<!-- high -->

```isimud solution
```

```output
```

<!-- medium -->

```isimud solution
```

```output
```

<!-- low -->

```isimud solution
```

```output
```

<!-- all -->

Para programas más grandes, lee los [ejemplos](examples.md) y cámbialos.
