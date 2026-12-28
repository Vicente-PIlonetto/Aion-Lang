<!-- english: 3ccc7a15eaed -->

# Sintaxis del nivel alto

La forma de escribir la mayoría de los programas, y la que usa un archivo si no dice otra cosa. Se parece a Python. Compárala con los niveles [medio](syntax-medium.md) y [bajo](syntax-low.md).

## Un programa completo

```isimud
~ "The final grade is {final_grade}" => "La nota final es {final_grade}"
```

```output
La nota final es 8.0
```

- Las instrucciones fuera de las funciones se ejecutan de arriba abajo. No hace falta un `main`.
- Las funciones leen las variables de fuera, y escriben `global` antes de [darles otro valor](variables.md#outside-functions).
- Las variables se crean al recibir un valor, y el tipo de un resultado lo da su `return`.
- Un parámetro con tipo solo acepta ese tipo. [Sin él](functions.md), acepta cualquiera que funcione.
- `println` escribe un valor y termina la línea, y `print` la deja abierta. `{ }` dentro de un texto muestra un valor.

## Variables

```isimud
```

```output
```

Una variable conserva su primer tipo. Escribe el tipo después de `:` para elegir otro.

## Condiciones y bucles

```isimud
~ "one" => "uno"
~ "some" => "algunos"
~ "many" => "muchos"
```

```output
uno
algunos
algunos
muchos
3
```

`1..=4` incluye el 4, y `1..4` no. `continue` sigue con la próxima vuelta.

## Constantes y elecciones

```isimud
~ "nothing" => "nada"
~ "little" => "poco"
~ "enough" => "suficiente"
~ "small" => "pequeño"
~ "large" => "grande"
```

```output
suficiente
grande
6 7
```

El valor de una [constante](constants.md) se calcula durante la compilación. Un `case` nunca sigue con el siguiente.

## Tus propios tipos

```isimud
```

```output
```

## Clases, interfaces y tipos entre corchetes

```isimud
```

```output
```

[Clases](classes.md), [Extiende una clase](inheritance.md), [Interfaces](interfaces.md) y [Tipos que reciben tipos](generics.md) los explican.

## Listas

```isimud
```

```output
```

## Mapas

```isimud
```

```output
```

## Errores

```isimud
~ "Sorry: {error}" => "Lo siento: {error}"
~ "{n} is odd" => "{n} es impar"
```

```output
5
Lo siento: 7 es impar
```

[Errores y pánicos](errors.md) los explica.

## Hilos

```isimud
~ "one" => "uno"
```

```output
42
uno
```

`async` ejecuta una llamada en otro hilo, y `await` da su resultado. [Hilos](threads.md) dice más.

## Operadores

Del que tiene más prioridad al que tiene menos:

| Operadores | Significado |
| --- | --- |
| `a.b`, `a[i]`, `f(x)` | Campo, elemento, llamada |
| `a ** b` | Potencia, de derecha a izquierda: `2 ** 3 ** 2` es `2 ** 9` |
| `-a`, `~a` | Negativo, todos los bits invertidos |
| `*`, `/`, `//`, `%` | Multiplica, divide, divide y redondea hacia abajo, resto |
| `+`, `-` | Suma o une textos, resta |
| `<<`, `>>` | Mueve los bits a la izquierda o a la derecha |
| `&` | Bits que tienen los dos |
| `^` | Bits que solo tiene uno |
| `\|` | Bits que tiene al menos uno |
| `==`, `!=`, `<`, `<=`, `>`, `>=` | Compara números o textos, también en cadena, como `0 <= x < 10` |
| `in`, `not in` | Si una lista, un mapa o un texto tiene algo. Tienen la misma prioridad que las comparaciones |
| `not` | No |
| `and` | Y |
| `or` | O |
| `a if c else b` | `a` si `c` es verdadero, si no `b` |

`=`, `+=`, `-=`, `*=`, `/=`, `//=`, `%=`, `&=`, `|=`, `^=`, `<<=` y `>>=` son instrucciones, así que no se pueden usar dentro de una expresión. La potencia va primero, así que `-2 ** 2` es `-4`.

## Líneas y bloques

Un bloque va después de un `:`. Sus líneas tienen más sangría que la línea que lo empieza, con espacios o tabulaciones, y todas la misma. Un bloque de instrucciones simples también puede quedarse en la misma línea. `pass` no hace nada, para un bloque que quedaría vacío.

```isimud
```

```output
```

Un salto de línea termina una instrucción. Para seguir en la línea siguiente, quédate dentro de paréntesis o corchetes:

```isimud
~ "done" => "listo"
```

```output
3
listo
```

Como se ve, un `;` separa instrucciones en una línea.

## Comentarios

Un comentario va de `#` al final de la línea.

## Nombres

Los nombres usan letras de cualquier alfabeto, dígitos y `_`, y no pueden empezar con un dígito. `snake_case`, `camelCase` y `PascalCase` funcionan con todos los nombres. Estas páginas usan `snake_case` para variables y funciones, y `PascalCase` para tipos. Algunas palabras están reservadas para el futuro, como `trait` y `macro`. Usar una es hoy un error.
