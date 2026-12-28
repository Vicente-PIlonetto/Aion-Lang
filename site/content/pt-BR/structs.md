<!-- english: 46db6634b759 -->

# Structs

Uma struct agrupa valores sob um nome. Crie uma dando um valor a cada campo, em qualquer ordem:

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

<!-- medium -->

Os campos também podem ficar em uma linha, separados por vírgulas: `struct Point { x: int, y: int }`.

<!-- low -->

Os campos também podem ficar em uma linha, separados por vírgulas: `struct Point { x: i32, y: i32 }`.

<!-- all -->

## Structs são copiadas

Atribuir uma struct, passá-la a uma função ou devolvê-la faz uma cópia. Mudar a cópia não afeta a original:

<!-- high -->

```isimud
~ "a.x is {a.x} and b.x is {b.x}" => "a.x é {a.x} e b.x é {b.x}"
```

```output
a.x é 1 e b.x é 10
```

<!-- medium -->

```isimud
~ "a.x is {a.x} and b.x is {b.x}" => "a.x é {a.x} e b.x é {b.x}"
```

```output
a.x é 1 e b.x é 10
```

<!-- low -->

```isimud
~ "a.x is {a.x} and b.x is {b.x}" => "a.x é {a.x} e b.x é {b.x}"
```

```output
a.x é 1 e b.x é 10
```

<!-- medium low -->

Só os campos de um `var` podem mudar.

<!-- all -->

## Structs dentro de structs

Um campo pode ser outra struct. Alcance o que há nela com mais pontos:

<!-- high -->

```isimud
~ "sun" => "sol"
~ "{c.name} at ({c.center.x}, {c.center.y})" => "{c.name} em ({c.center.x}, {c.center.y})"
```

```output
sol! em (2.5, 0.0)
```

<!-- medium -->

```isimud
~ "({c.center.x}, {c.center.y}), radius {c.radius}" => "({c.center.x}, {c.center.y}), raio {c.radius}"
```

```output
(2.5, 0.0), raio 5.0
```

<!-- low -->

```isimud
~ "({c.center.x}, {c.center.y}), radius {c.radius}" => "({c.center.x}, {c.center.y}), raio {c.radius}"
```

```output
(2.5, 0.0), raio 5.0
```

<!-- all -->

Uma struct não pode conter a si mesma, pois nunca teria fim. Ela pode guardar uma [lista](lists.md) ou um [mapa](maps.md) de si mesma.

## Compare

`==` diz se todos os campos são iguais, e `!=`, se algum não é:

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

Os dois lados precisam ser da mesma struct. Não há ordem entre elas, então `<` não funciona.

## Uso em outros arquivos

Coloque `public` antes de uma struct para usá-la em outros arquivos, e antes de cada campo que eles podem ler ou mudar. Uma struct com um campo privado só pode ser criada no próprio arquivo, que assim controla o que entra nela. A página [Módulos](modules.md) tem um exemplo.

## Mostre

<!-- high -->

`print`, `println` e `string` escrevem uma struct com os nomes dos campos, o que ajuda a encontrar erros:

<!-- medium low -->

`print` e `println` escrevem uma struct com os nomes dos campos, o que ajuda a encontrar erros. `string` também, com [`std.string`](std-string.md):

<!-- high -->

```isimud
~ "from {Point(x: 0, y: 0)}" => "a partir de {Point(x: 0, y: 0)}"
```

```output
Point(x: 1, y: 2)
a partir de Point(x: 0, y: 0)
```

<!-- medium -->

```isimud
~ "from {Point(x: 0, y: 0)}" => "a partir de {Point(x: 0, y: 0)}"
```

```output
Point(x: 1, y: 2)
a partir de Point(x: 0, y: 0)
```

<!-- low -->

```isimud
~ "from {Point(x: 0, y: 0)}" => "a partir de {Point(x: 0, y: 0)}"
```

```output
Point(x: 1, y: 2)
a partir de Point(x: 0, y: 0)
```

<!-- all -->

Um [enum](enums.md) é escrito como sua variante, como em `Circle(radius: 2.0)`.

## Métodos

Uma função dentro de uma struct que recebe `self` é um método. Ela é chamada em um valor, depois de um ponto:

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

Como structs são copiadas, um método não pode mudar o valor em que é chamado. Para coisas que mudam, use uma [classe](classes.md).

[Enums](enums.md) também podem ter métodos.
