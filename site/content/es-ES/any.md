<!-- english: a570a58fdd40 -->

# Valores de cualquier tipo

Una variable del tipo `any` puede contener un valor de cualquier tipo, y más tarde otro:

<!-- high -->

```isimud
~ "text" => "texto"
~ "two" => "dos"
```

```output
42
texto
[1, "dos", 3.5, [4]]
```

<!-- medium -->

```isimud
~ "text" => "texto"
~ "two" => "dos"
```

```output
42
texto
[1, "dos", 3.5]
```

<!-- low -->

```isimud
```

```output
```

<!-- all -->

## Averigua qué hay dentro

Poco se puede hacer con un `any` antes de conocer su tipo, pues el compilador no puede comprobarlo. Un `match` averigua el tipo y da un nombre al valor:

<!-- high -->

```isimud
~ "the number {n}, and {n + 1} comes next" => "el número {n}, y después viene {n + 1}"
~ "a text with {len(text)} letters" => "un texto con {len(text)} letras"
~ "something else" => "otra cosa"
~ "hello" => "hola"
```

```output
el número 7, y después viene 8
un texto con 4 letras
otra cosa
```

<!-- medium -->

```isimud
~ "the number {n}, and {n + 1} comes next" => "el número {n}, y después viene {n + 1}"
~ "a text with {len(text)} letters" => "un texto con {len(text)} letras"
~ "something else" => "otra cosa"
~ "hello" => "hola"
```

```output
el número 7, y después viene 8
un texto con 4 letras
otra cosa
```

<!-- low -->

```isimud
```

```output
```

<!-- all -->

Un `match` sobre un `any` necesita un `else`, ya que siempre hay otro tipo.

## Prefiere otra cosa cuando puedas

Con `any`, un error solo aparece cuando el programa se ejecuta. La mayoría de las veces hay un tipo que dice más:

- [`T` entre corchetes](generics.md), si puede ser cualquier tipo, pero siempre el mismo.
- Una [interfaz](interfaces.md), si todos tienen ciertos métodos.
- Un [enum](enums.md), si conoces todos los casos.
