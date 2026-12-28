<!-- english: 7ae76de5b1cf -->

# Tipos que recebem tipos

Uma `list[int]` e uma `list[string]` funcionam do mesmo jeito, só com outros elementos. Os seus tipos também podem fazer isso. Os nomes entre colchetes representam tipos que são escolhidos depois:

<!-- high -->

```isimud
~ "age" => "idade"
```

```output
Pair(left: 30, right: "idade")
```

<!-- medium -->

```isimud
~ "age" => "idade"
```

```output
Pair(left: 30, right: "idade")
```

<!-- low -->

```isimud
```

```output
```

<!-- all -->

Os valores dizem ao compilador quais tipos usar. Quando não conseguem, escreva-os, como em `Pair[int, string](...)`.

O compilador faz o código para cada combinação de tipos que um programa usa, então ele roda tão rápido quanto se você tivesse escrito cada um à mão.

## Classes e enums

Eles recebem tipos do mesmo jeito:

<!-- high -->

```isimud
~ "first" => "primeiro"
~ "second" => "segundo"
```

```output
segundo 1
```

<!-- medium -->

```isimud
~ "first" => "primeiro"
~ "second" => "segundo"
```

```output
segundo 1
```

<!-- low -->

```isimud
```

```output
```

<!-- all -->

Uma classe pode [estender](inheritance.md) uma que recebe tipos, como em `class Stack[T](Container[T])` ou `class Words(Stack[string])`.

Um método pode receber tipos próprios. Uma chamada os passa depois do nome, ou os omite se os argumentos os indicarem:

<!-- high -->

```isimud
~ "books" => "livros"
```

```output
(1.0, 2)
("livros", 2)
```

<!-- medium -->

```isimud
~ "books" => "livros"
```

```output
(1.0, 2)
("livros", 2)
```

<!-- low -->

```isimud
~ "books" => "livros"
```

```output
(1.0, 2)
("livros", 2)
```

<!-- all -->

## Peça algo do tipo

Uma função pode precisar de mais do que qualquer tipo oferece. Depois de um `:` vem a [interface](interfaces.md) que o tipo precisa ter:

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

Um tipo sem a interface é então um erro no lugar em que a função é chamada, com uma mensagem sobre o que falta. `[T: Named + Priced]` pede duas.
