<!-- english: a570a58fdd40 -->

# Valores de qualquer tipo

Uma variável do tipo `any` pode guardar um valor de qualquer tipo, e outro mais tarde:

<!-- high -->

```isimud
~ "text" => "texto"
~ "two" => "dois"
```

```output
42
texto
[1, "dois", 3.5, [4]]
```

<!-- medium -->

```isimud
~ "text" => "texto"
~ "two" => "dois"
```

```output
42
texto
[1, "dois", 3.5]
```

<!-- low -->

```isimud
```

```output
```

<!-- all -->

## Descubra o que há dentro

Pouco se pode fazer com um `any` antes de saber o tipo, pois o compilador não consegue conferi-lo. Um `match` descobre o tipo e dá um nome ao valor:

<!-- high -->

```isimud
~ "the number {n}, and {n + 1} comes next" => "o número {n}, e depois vem {n + 1}"
~ "a text with {len(text)} letters" => "um texto com {len(text)} letras"
~ "something else" => "outra coisa"
~ "hello" => "olá"
```

```output
o número 7, e depois vem 8
um texto com 3 letras
outra coisa
```

<!-- medium -->

```isimud
~ "the number {n}, and {n + 1} comes next" => "o número {n}, e depois vem {n + 1}"
~ "a text with {len(text)} letters" => "um texto com {len(text)} letras"
~ "something else" => "outra coisa"
~ "hello" => "olá"
```

```output
o número 7, e depois vem 8
um texto com 3 letras
outra coisa
```

<!-- low -->

```isimud
```

```output
```

<!-- all -->

Um `match` em um `any` precisa de um `else`, já que sempre há outro tipo.

## Prefira outra coisa quando puder

Com `any`, um erro só aparece quando o programa roda. Na maioria das vezes, há um tipo que diz mais:

- [`T` entre colchetes](generics.md), se puder ser qualquer tipo, mas sempre o mesmo.
- Uma [interface](interfaces.md), se todos tiverem certos métodos.
- Um [enum](enums.md), se você conhece todos os casos.
