<!-- english: 6123d707f6eb -->

# Enums e match

Um enum é um tipo cujo valor é uma entre algumas variantes. Cada variante pode guardar os próprios valores:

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

Crie uma variante com o nome do enum, um ponto e os valores dela em ordem. Uma variante sem valores não leva parênteses.

`match` executa o caso que combina. `Circle(r)` dá o nome `r` ao valor de dentro, só para aquele caso. Use `_` para um valor de que você não precisa, como em `Rect(w, _)`.

## Nenhum caso é esquecido

Um `match` precisa tratar todas as variantes. Quando você adiciona uma a um enum, o compilador mostra cada lugar que precisa conhecê-la:

<!-- high -->

```isimud error
~ "stop" => "pare"
~ "go" => "siga"
```

```output
```

<!-- medium -->

```isimud error
~ "stop" => "pare"
~ "go" => "siga"
```

```output
```

<!-- low -->

```isimud error
~ "stop" => "pare"
~ "go" => "siga"
```

```output
```

<!-- all -->

Use `else` para tratar todas as outras de uma vez.

## Use match com outros valores

<!-- high -->

`match` também funciona com números inteiros, textos e `bool`. Um caso pode listar vários valores, e um caso com mais de uma instrução as tem em linhas próprias:

<!-- medium low -->

`match` também funciona com números inteiros, textos e `bool`. Um caso pode listar vários valores, e um caso com mais de uma instrução as tem entre chaves:

<!-- high -->

```isimud
~ "weekend" => "fim de semana"
~ "weekday" => "dia útil"
~ "no such day" => "esse dia não existe"
```

```output
5: dia útil
6: dia útil
7: fim de semana
8: esse dia não existe
```

<!-- medium -->

```isimud
~ "There is no day {day}" => "Não há dia {day}"
```

```output
5: 8
6: 8
7: 0
Não há dia 8
8: 0
```

<!-- low -->

```isimud
~ "There is no day {day}" => "Não há dia {day}"
```

```output
5: 8
6: 8
7: 0
Não há dia 8
8: 0
```

<!-- all -->

Números e textos sempre precisam de um `else`, pois ninguém consegue listar todos.

## Copiados como structs

Um enum é copiado quando você o atribui ou o passa adiante, e os nomes em um padrão também são cópias. Um enum não pode conter a si mesmo, a não ser em uma [lista](lists.md) ou em um [mapa](maps.md).

Coloque `public` antes de um enum para usá-lo em outros arquivos. Todas as variantes vão junto. Em outro arquivo, uma variante se escreve `shapes.Shape.Empty`.

## Compare

`==` diz se dois valores são da mesma variante e guardam valores iguais:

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

## O que ainda falta

`match` não pode olhar uma variante dentro de outra variante.

<!-- all -->

## Intervalos e condições

Um intervalo como `1..10` combina com todos os números dentro dele. Com `if`, um caso só combina quando a condição também é verdadeira, e pode dar um nome ao valor para isso.

<!-- high -->

```isimud
~ "nothing" => "nada"
~ "a few" => "alguns"
~ "many, and even" => "muitos, e par"
~ "many" => "muitos"
```

```output
nada
alguns
muitos, e par
muitos
```

<!-- medium -->

```isimud
~ "nothing" => "nada"
~ "a few" => "alguns"
~ "many, and even" => "muitos, e par"
~ "many" => "muitos"
```

```output
nada
alguns
muitos, e par
muitos
```

<!-- low -->

```isimud
~ "nothing" => "nada"
~ "a few" => "alguns"
~ "many, and even" => "muitos, e par"
~ "many" => "muitos"
```

```output
nada
alguns
muitos, e par
muitos
```

<!-- all -->

Variantes também podem ter condições, como em `Circle(r) if r > 10`. Um caso assim não conta quando o compilador confere se nada foi esquecido.

## Um match como valor

Onde cabe um valor, `match` dá o do caso que combina.

<!-- high -->

```isimud
~ "weekend" => "fim de semana"
~ "work" => "trabalho"
```

```output
fim de semana
```

<!-- medium -->

```isimud
~ "weekend" => "fim de semana"
~ "work" => "trabalho"
```

```output
fim de semana
```

<!-- low -->

```isimud
~ "weekend" => "fim de semana"
~ "work" => "trabalho"
```

```output
fim de semana
```
