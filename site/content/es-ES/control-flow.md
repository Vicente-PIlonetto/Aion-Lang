<!-- english: 1f9fbc2123f8 -->

# Control de flujo

## Elige con if

<!-- high -->

Una condición es un `bool`. Como en Python, un número cuenta como verdadero si no es cero, y un texto, una lista o un mapa, si contiene algo.

<!-- medium low -->

Una condición siempre es un `bool`; los números no cuentan como verdadero o falso.

<!-- high -->

```isimud
~ "cold" => "frío"
~ "mild" => "templado"
~ "hot" => "calor"
```

```output
templado
```

<!-- medium -->

```isimud
~ "cold" => "frío"
~ "mild" => "templado"
~ "hot" => "calor"
```

```output
templado
```

<!-- low -->

```isimud
~ "cold" => "frío"
~ "mild" => "templado"
~ "hot" => "calor"
```

```output
templado
```

<!-- high -->

Combina condiciones con `and`, `or` y `not`. `and` y `or` se saltan el lado derecho cuando el izquierdo ya decide.

<!-- medium low -->

Combina condiciones con `&&`, `||` y `!`. `&&` y `||` se saltan el lado derecho cuando el izquierdo ya decide. Una condición no necesita paréntesis, y su bloque siempre lleva llaves.

<!-- all -->

## Elige un valor

Un `if` también puede dar un valor, en una línea:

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

## Cuenta con for

`for` ejecuta su bloque una vez por cada número entero de un rango:

<!-- high -->

```isimud
~ "included: {i}" => "incluido: {i}"
```

```output
0
1
2
incluido: 1
incluido: 2
```

<!-- medium -->

```isimud
~ "included: {i}" => "incluido: {i}"
```

```output
0
1
2
incluido: 1
incluido: 2
```

<!-- low -->

```isimud
~ "included: {i}" => "incluido: {i}"
```

```output
0
1
2
incluido: 1
incluido: 2
```

<!-- all -->

`0..3` deja fuera el final, y `1..=2` lo incluye. Si el inicio es mayor que el final, el bloque no se ejecuta.
<!-- high -->

`range` también existe, como en Python, y puede ir a saltos o hacia abajo:

```isimud
```

```output
```

El `for` de C también funciona. Tiene un inicio, una condición y lo que ocurre después de cada vuelta. `i++` suma 1, e `i--` resta 1:

```isimud
```

```output
```

Una variable que empieza en un `for` termina con él. Para usarla después, dale un valor antes del bucle.

<!-- medium low -->

Para contar a saltos o hacia abajo, usa el `for` de C. Tiene un inicio, una condición y lo que ocurre después de cada vuelta:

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

## Recorre valores

`for` también recorre los elementos de una [lista](lists.md), las letras de un [texto](strings.md) y las claves de un [mapa](maps.md). Dos nombres dan también la posición de un elemento, o el valor de una clave:

<!-- high -->

```isimud
~ "{name} is {age}" => "{name} tiene {age}"
```

```output
0: Ana
1: Leo
Ana tiene 30
Leo tiene 25
```

<!-- medium -->

```isimud
~ "{name} is {age}" => "{name} tiene {age}"
```

```output
0: Ana
1: Leo
Ana tiene 30
Leo tiene 25
```

<!-- low -->

```isimud
~ "{number} times itself is {square}" => "{number} por sí mismo es {square}"
```

```output
0: 20
1: 35
2 por sí mismo es 4
3 por sí mismo es 9
```

<!-- all -->

Un objeto puede dar sus valores de uno en uno, para que no tengan que estar juntos en la memoria. `for` llama a su `next`, que pasa al siguiente valor y dice si lo hay, y después a su `item`, que lo da. Las filas de una [base de datos](std-db.md) funcionan así:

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

## Repite con while

<!-- high -->

```isimud
~ "Reached 1 after {steps} steps" => "Llegó a 1 después de {steps} pasos"
```

```output
Llegó a 1 después de 111 pasos
```

<!-- medium -->

```isimud
~ "Reached 1 after {steps} steps" => "Llegó a 1 después de {steps} pasos"
```

```output
Llegó a 1 después de 111 pasos
```

<!-- low -->

```isimud
~ "Reached 1 after {steps} steps" => "Llegó a 1 después de {steps} pasos"
```

```output
Llegó a 1 después de 111 pasos
```

<!-- all -->

## Repite hasta un break

`loop` se ejecuta hasta un `break`, y `while true` también. `continue` salta a la siguiente vuelta. Los dos actúan sobre el bucle más interno.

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

## Ejecuta al menos una vez

`do` ejecuta su bloque antes de mirar la condición.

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

## Sal del bucle de fuera

Escribe un nombre antes de un bucle, y `break` y `continue` pueden usarlo desde dentro de otros bucles.

<!-- high -->

```isimud
~ "{a} times {b}" => "{a} por {b}"
```

```output
6 por 7
```

<!-- medium -->

```isimud
~ "{a} times {b}" => "{a} por {b}"
```

```output
6 por 7
```

<!-- low -->

```isimud
~ "{a} times {b}" => "{a} por {b}"
```

```output
6 por 7
```

<!-- all -->

<!-- high -->

## Cuando no hubo break

El `else` después de un `for` o `while` se ejecuta cuando el bucle termina sin un `break`, como en Python.

```isimud
~ "found" => "encontrado"
~ "not there" => "no está"
```

```output
no está
```

<!-- all -->

## Elige un caso con switch

`switch` ejecuta el caso que tiene el valor, o `default` si ninguno lo tiene. Un caso puede enumerar varios valores o un rango.

<!-- high -->

```isimud
~ "back to work" => "de vuelta al trabajo"
~ "day {day}" => "día {day}"
~ "weekend" => "fin de semana"
```

```output
de vuelta al trabajo
día 2
día 3
día 4
día 5
fin de semana
fin de semana
```

<!-- medium -->

```isimud
~ "back to work" => "de vuelta al trabajo"
~ "day {day}" => "día {day}"
~ "weekend" => "fin de semana"
```

```output
de vuelta al trabajo
día 2
día 3
día 4
día 5
fin de semana
fin de semana
```

<!-- low -->

```isimud
~ "back to work" => "de vuelta al trabajo"
~ "day {day}" => "día {day}"
~ "weekend" => "fin de semana"
```

```output
de vuelta al trabajo
día 2
día 3
día 4
día 5
fin de semana
fin de semana
```

<!-- all -->

Un caso nunca sigue con el siguiente, así que no necesita un `break` al final. Un `break` dentro de un caso sale del `switch`, y `continue` sigue con el bucle que lo rodea.

[`match`](enums.md) se parece, pero el compilador se asegura de que no se olvide ningún valor. Úsalo para los enums.
