<!-- english: c5264c8fc0e7 -->

# Enums y match

Un enum es un tipo cuyo valor es una de entre varias variantes. Cada variante puede contener sus propios valores:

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

Crea una variante con el nombre del enum, un punto y sus valores en orden. Una variante sin valores no lleva paréntesis.

`match` ejecuta el caso que encaja. `Circle(r)` da el nombre `r` al valor de dentro, solo para ese caso. Usa `_` para un valor que no necesitas, como en `Rect(w, _)`.

## Ningún caso se olvida

Un `match` tiene que tratar todas las variantes. Cuando añades una a un enum, el compilador muestra cada lugar que tiene que conocerla:

<!-- high -->

```aion error
~ "stop" => "para"
~ "go" => "sigue"
```

```output
```

<!-- medium -->

```aion error
~ "stop" => "para"
~ "go" => "sigue"
```

```output
```

<!-- low -->

```aion error
~ "stop" => "para"
~ "go" => "sigue"
```

```output
```

<!-- all -->

Usa `else` para tratar todas las demás a la vez.

## Usa match con otros valores

<!-- high -->

`match` también funciona con números enteros, textos y `bool`. Un caso puede enumerar varios valores, y un caso con más de una instrucción las lleva en líneas propias:

<!-- medium low -->

`match` también funciona con números enteros, textos y `bool`. Un caso puede enumerar varios valores, y un caso con más de una instrucción las lleva entre llaves:

<!-- high -->

```aion
~ "weekend" => "fin de semana"
~ "weekday" => "día laborable"
~ "no such day" => "ese día no existe"
```

```output
5: día laborable
6: día laborable
7: fin de semana
8: ese día no existe
```

<!-- medium -->

```aion
~ "There is no day {day}" => "No hay día {day}"
```

```output
5: 8
6: 8
7: 0
No hay día 8
8: 0
```

<!-- low -->

```aion
~ "There is no day {day}" => "No hay día {day}"
```

```output
5: 8
6: 8
7: 0
No hay día 8
8: 0
```

<!-- all -->

Los números y textos siempre necesitan un `else`, pues nadie puede enumerarlos todos.

## Se copian como las structs

Un enum se copia cuando lo asignas o lo pasas, y los nombres de un patrón también son copias. Un enum no puede contenerse a sí mismo, salvo en una [lista](lists.md) o un [mapa](maps.md).

Pon `public` antes de un enum para usarlo en otros archivos. Todas sus variantes van con él. En otro archivo, una variante se escribe `shapes.Shape.Empty`.

## Compara

`==` dice si dos valores son de la misma variante y contienen valores iguales:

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

## Lo que todavía falta

`match` no puede mirar una variante dentro de otra variante ni dar un valor.

<!-- all -->

## Rangos y condiciones

Un rango como `1..10` encaja con todos los números que contiene. Con `if`, un caso solo encaja cuando su condición también es verdadera, y puede dar un nombre al valor para eso.

<!-- high -->

```aion
~ "nothing" => "nada"
~ "a few" => "algunos"
~ "many, and even" => "muchos, y par"
~ "many" => "muchos"
```

```output
nada
algunos
muchos, y par
muchos
```

<!-- medium -->

```aion
~ "nothing" => "nada"
~ "a few" => "algunos"
~ "many, and even" => "muchos, y par"
~ "many" => "muchos"
```

```output
nada
algunos
muchos, y par
muchos
```

<!-- low -->

```aion
~ "nothing" => "nada"
~ "a few" => "algunos"
~ "many, and even" => "muchos, y par"
~ "many" => "muchos"
```

```output
nada
algunos
muchos, y par
muchos
```

<!-- all -->

Las variantes también pueden tener condiciones, como en `Circle(r) if r > 10`. Un caso así no cuenta cuando el compilador comprueba si se ha olvidado algo.

## Un match como valor

Donde cabe un valor, `match` da el del caso que encaja.

<!-- high -->

```aion
~ "weekend" => "fin de semana"
~ "work" => "trabajo"
```

```output
fin de semana
```

<!-- medium -->

```aion
~ "weekend" => "fin de semana"
~ "work" => "trabajo"
```

```output
fin de semana
```

<!-- low -->

```aion
~ "weekend" => "fin de semana"
~ "work" => "trabajo"
```

```output
fin de semana
```
