<!-- english: f0cd045bc755 -->

# Listas

Uma lista guarda qualquer quantidade de valores de um tipo, em ordem:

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

<!-- high -->

`append` adiciona um valor no fim, e `len` diz quantos há.

<!-- medium low -->

`append` adiciona um valor no fim, e `len` diz quantos há. Uma lista que muda precisa estar em um `var`.

<!-- all -->

## Elementos

<!-- high -->

O primeiro elemento tem o índice 0. Um índice negativo conta a partir do fim:

<!-- medium low -->

O primeiro elemento tem o índice 0, e o último, `len(list) - 1`:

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

<!-- high -->

Um índice que não está na lista para o programa:

<!-- medium low -->

Um índice que não está na lista para o programa, e um negativo também:

<!-- high -->

```isimud panic
```

```output
```

<!-- medium -->

```isimud panic
```

```output
```

<!-- low -->

```isimud panic
```

```output
```

<!-- all -->

## Adicione e remova

| Chamada | O que faz |
| --- | --- |
| `items.append(value)` | Adiciona um valor no fim |
| `items.insert(position, value)` | Adiciona um valor antes do elemento de uma posição |
| `items.pop()` | Remove o último elemento e o devolve |
| `items.pop(position)` | Remove o elemento de uma posição e o devolve |
| `items.remove(value)` | Remove o primeiro elemento igual a um valor |
| `items.clear()` | Remove tudo |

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

O programa para se `pop` não encontrar um elemento ali, ou se `remove` não encontrar o valor. As chamadas mudam uma variável, então a lista precisa estar em uma.

## Ordene

`sort` coloca números e textos em ordem, e `reverse` inverte uma lista:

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

Textos seguem os códigos dos seus caracteres: letras maiúsculas vêm antes das minúsculas, e letras com acento, depois das duas.

Para ordenar por outra coisa, como um campo, passe uma [função](functions.md) que recebe um elemento e retorna um número, um texto ou uma tupla deles. Os elementos em que o resultado é igual continuam na ordem em que estavam:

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

## Junte

`+` faz uma lista nova com duas do mesmo tipo, e `+=` adiciona todos os elementos de uma a uma variável:

<!-- high -->

```isimud
~ "coffee" => "café"
~ "bread" => "pão"
~ "soup" => "sopa"
~ "tea" => "chá"
~ "cake" => "bolo"
```

```output
["café", "pão", "sopa", "chá", "bolo"]
["café", "pão"]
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

## Pesquise e compare

`contains` diz se um valor está em uma lista. `find` dá a posição dele, ou `-1`. `==` e `!=` comparam listas inteiras:

<!-- high -->

```isimud
~ "red" => "vermelho"
~ "green" => "verde"
~ "blue" => "azul"
~ "pink" => "rosa"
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

## Pegue uma parte

<!-- high -->

`items[a:b]` é uma lista nova com os elementos de `a` até `b`, sem o `b`. Qualquer um dos lados pode ser omitido:

<!-- medium low -->

`items[a..b]` é uma lista nova com os elementos de `a` até `b`, sem o `b`. `a..=b` o inclui, e qualquer um dos lados pode ser omitido:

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

<!-- high -->

Uma posição fora da lista vale pela ponta mais próxima. `items[1..3]`, como os outros níveis escrevem, também funciona.

<!-- medium low -->

Uma posição fora da lista, ou negativa, para o programa.

<!-- all -->

## Listas vazias

<!-- high -->

Uma lista vazia recebe o tipo pelo que a função faz com ela:

```isimud
```

```output
```

Quando nada indica o tipo, escreva-o: `list[int]` é uma lista de `int`.

<!-- medium -->

Uma lista vazia precisa do tipo: `list[int]` é uma lista de `int`.

<!-- low -->

Uma lista vazia recebe o tipo da variável, como qualquer outra:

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

## Listas são copiadas

Como as [structs](structs.md), listas são valores. Mudar uma cópia não afeta a original:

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

O mesmo vale para funções. Uma que muda uma lista precisa devolvê-la:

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

Os elementos só são copiados quando uma lista muda enquanto outra parte ainda usa a mesma, então passar uma lista longa a uma função que só a lê não custa nada.

Pelo mesmo motivo, `for` percorre a lista como ela era no início, mesmo que o laço mude a variável.

## Listas dentro de outros tipos

Os elementos podem ser de qualquer tipo, como structs ou outras listas. Uma struct ou um enum pode guardar listas de si mesmo, o que forma uma árvore:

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

## Listas a partir de outros valores

Uma lista pode ser feita a partir de outra em uma única linha. O `if` no fim é opcional:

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

Um [mapa](maps.md) pode ser feito do mesmo jeito: `{n: n * n for n in numbers}`.
