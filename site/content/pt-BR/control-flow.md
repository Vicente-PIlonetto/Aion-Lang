<!-- english: 1f9fbc2123f8 -->

# Controle de fluxo

## Escolha com if

<!-- high -->

Uma condição é um `bool`. Como em Python, um número conta como verdadeiro se não for zero, e um texto, uma lista ou um mapa, se tiver algo dentro.

<!-- medium low -->

Uma condição é sempre um `bool`; números não contam como verdadeiro ou falso.

<!-- high -->

```isimud
~ "cold" => "frio"
~ "mild" => "ameno"
~ "hot" => "quente"
```

```output
ameno
```

<!-- medium -->

```isimud
~ "cold" => "frio"
~ "mild" => "ameno"
~ "hot" => "quente"
```

```output
ameno
```

<!-- low -->

```isimud
~ "cold" => "frio"
~ "mild" => "ameno"
~ "hot" => "quente"
```

```output
ameno
```

<!-- high -->

Combine condições com `and`, `or` e `not`. `and` e `or` pulam o lado direito quando o esquerdo já decide.

<!-- medium low -->

Combine condições com `&&`, `||` e `!`. `&&` e `||` pulam o lado direito quando o esquerdo já decide. Uma condição não precisa de parênteses, e o bloco dela sempre tem chaves.

<!-- all -->

## Escolha um valor

Um `if` também pode dar um valor, em uma linha:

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

## Conte com for

`for` executa seu bloco uma vez para cada número inteiro de um intervalo:

<!-- high -->

```isimud
~ "included: {i}" => "incluído: {i}"
```

```output
0
1
2
incluído: 1
incluído: 2
```

<!-- medium -->

```isimud
~ "included: {i}" => "incluído: {i}"
```

```output
0
1
2
incluído: 1
incluído: 2
```

<!-- low -->

```isimud
~ "included: {i}" => "incluído: {i}"
```

```output
0
1
2
incluído: 1
incluído: 2
```

<!-- all -->

`0..3` deixa o fim de fora, e `1..=2` o inclui. Se o início passa do fim, o bloco não é executado.
<!-- high -->

`range` também existe, como em Python, e pode andar em passos ou para trás:

```isimud
```

```output
```

O `for` do C também funciona. Ele tem um início, uma condição e o que acontece depois de cada volta. `i++` soma 1 e `i--` tira 1:

```isimud
```

```output
```

Uma variável que começa em um `for` acaba com ele. Para usá-la depois, dê a ela um valor antes do laço.

<!-- medium low -->

Para contar em passos ou para trás, use o `for` do C. Ele tem um início, uma condição e o que acontece depois de cada volta:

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

## Percorra valores

`for` também percorre os elementos de uma [lista](lists.md), as letras de um [texto](strings.md) e as chaves de um [mapa](maps.md). Com dois nomes, ele também dá a posição de um elemento ou o valor de uma chave:

<!-- high -->

```isimud
~ "{name} is {age}" => "{name} tem {age} anos"
```

```output
0: Ana
1: Leo
Ana tem 30 anos
Leo tem 25 anos
```

<!-- medium -->

```isimud
~ "{name} is {age}" => "{name} tem {age} anos"
```

```output
0: Ana
1: Leo
Ana tem 30 anos
Leo tem 25 anos
```

<!-- low -->

```isimud
~ "{number} times itself is {square}" => "{number} vezes ele mesmo é {square}"
```

```output
0: 20
1: 35
2 vezes ele mesmo é 4
3 vezes ele mesmo é 9
```

<!-- all -->

Um objeto pode dar seus valores um de cada vez, para que não precisem estar juntos na memória. `for` chama o `next` dele, que vai para o próximo valor e diz se há um, e depois o `item`, que o entrega. As linhas de um [banco de dados](std-db.md) funcionam assim:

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

## Repita com while

<!-- high -->

```isimud
~ "Reached 1 after {steps} steps" => "Chegou a 1 depois de {steps} passos"
```

```output
Chegou a 1 depois de 111 passos
```

<!-- medium -->

```isimud
~ "Reached 1 after {steps} steps" => "Chegou a 1 depois de {steps} passos"
```

```output
Chegou a 1 depois de 111 passos
```

<!-- low -->

```isimud
~ "Reached 1 after {steps} steps" => "Chegou a 1 depois de {steps} passos"
```

```output
Chegou a 1 depois de 111 passos
```

<!-- all -->

## Repita até um break

`loop` roda até um `break`, e `while true` também. `continue` pula para a próxima volta. Os dois valem para o laço mais interno.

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

## Execute ao menos uma vez

`do` executa seu bloco antes de olhar a condição.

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

## Saia de um laço externo

Escreva um nome antes de um laço, e `break` e `continue` podem usá-lo de dentro de outros laços.

<!-- high -->

```isimud
~ "{a} times {b}" => "{a} vezes {b}"
```

```output
6 vezes 7
```

<!-- medium -->

```isimud
~ "{a} times {b}" => "{a} vezes {b}"
```

```output
6 vezes 7
```

<!-- low -->

```isimud
~ "{a} times {b}" => "{a} vezes {b}"
```

```output
6 vezes 7
```

<!-- all -->

<!-- high -->

## Quando não houve break

O `else` depois de um `for` ou `while` roda quando o laço termina sem um `break`, como em Python.

```isimud
~ "found" => "encontrado"
~ "not there" => "não está"
```

```output
não está
```

<!-- all -->

## Escolha um caso com switch

`switch` executa o caso que tem o valor, ou `default` se nenhum tiver. Um caso pode listar vários valores ou um intervalo.

<!-- high -->

```isimud
~ "back to work" => "de volta ao trabalho"
~ "day {day}" => "dia {day}"
~ "weekend" => "fim de semana"
```

```output
de volta ao trabalho
dia 2
dia 3
dia 4
dia 5
fim de semana
fim de semana
```

<!-- medium -->

```isimud
~ "back to work" => "de volta ao trabalho"
~ "day {day}" => "dia {day}"
~ "weekend" => "fim de semana"
```

```output
de volta ao trabalho
dia 2
dia 3
dia 4
dia 5
fim de semana
fim de semana
```

<!-- low -->

```isimud
~ "back to work" => "de volta ao trabalho"
~ "day {day}" => "dia {day}"
~ "weekend" => "fim de semana"
```

```output
de volta ao trabalho
dia 2
dia 3
dia 4
dia 5
fim de semana
fim de semana
```

<!-- all -->

Um caso nunca continua no seguinte, então não precisa de `break` no fim. Um `break` dentro de um caso sai do `switch`, e `continue` segue com o laço em volta dele.

[`match`](enums.md) parece igual, mas o compilador garante que nenhum valor foi esquecido. Use-o para enums.
