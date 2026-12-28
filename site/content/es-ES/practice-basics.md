<!-- english: 24a349a7844f -->

# Practica: lo básico

Actividades cortas sobre variables, bucles y funciones. Las primeras preguntan qué muestra un programa. Las demás te piden que escribas uno.

Escribe cada programa en un archivo e inícialo con `isimud run`. Compara lo que muestra con lo que hay aquí, y solo entonces mira la solución. Hay otras buenas formas de escribir la mayoría.

Lo que terminas se guarda en este navegador.

## Sigue un bucle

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

## Divide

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

## Sal de un bucle

<!-- high -->

```isimud predict
~ "end {n}" => "fin {n}"
```

```output
3
9
fin 12
```

<!-- medium -->

```isimud predict
~ "end {n}" => "fin {n}"
```

```output
3
9
fin 12
```

<!-- low -->

```isimud predict
~ "end {n}" => "fin {n}"
```

```output
3
9
fin 12
```

<!-- all -->

## Saluda a alguien

Guarda un nombre y una edad en variables, y usa los dos en una frase. La edad del año que viene hay que calcularla.

```hint
Un cálculo puede ir dentro de las `{ }` de un texto.
```

<!-- high -->

```isimud solution
~ "Hello, {name}! Next year you will be {age + 1}." => "¡Hola, {name}! El año que viene cumples {age + 1}."
```

```output
¡Hola, Ana! El año que viene cumples 21.
```

<!-- medium -->

```isimud solution
~ "Hello, {name}! Next year you will be {age + 1}." => "¡Hola, {name}! El año que viene cumples {age + 1}."
```

```output
¡Hola, Ana! El año que viene cumples 21.
```

<!-- low -->

```isimud solution
~ "Hello, {name}! Next year you will be {age + 1}." => "¡Hola, {name}! El año que viene cumples {age + 1}."
```

```output
¡Hola, Ana! El año que viene cumples 21.
```

<!-- all -->

## Suma los números pares

Suma todos los números pares del 1 al 100, con el 100 incluido.

```hint
`1..=100` incluye el 100. Un número es par si el resto de dividirlo entre 2 es 0.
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

## FizzBuzz

Cuenta del 1 al 15. Muestra `Fizz` en lugar de los múltiplos de 3, `Buzz` en lugar de los múltiplos de 5, y `FizzBuzz` para los múltiplos de los dos.

```hint
Comprueba primero si es múltiplo de los dos. Después de un `if` verdadero, los siguientes no se prueban.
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

## Convierte temperaturas

Escribe una función que convierta grados Celsius en Fahrenheit: multiplica por 1.8 y suma 32. Llámala con 0, 20 y 100.

```hint
Con un parámetro de un tipo con fracción, `20` funciona como argumento.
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

## Fibonacci

Cada número de esta sucesión es la suma de los dos anteriores, y empieza con 0 y 1. Muestra los diez primeros, uno en cada línea.

```hint
Bastan dos variables: el número actual y el siguiente. Guarda su suma en una tercera antes de cambiarlas.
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

Cuando estas te resulten fáciles, sigue con los [datos](practice-data.md).
