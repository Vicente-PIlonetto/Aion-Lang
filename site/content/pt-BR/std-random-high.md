<!-- english: a81c3ca46d53 -->

# std.random no nível alto

Números que mudam a cada vez, e escolhas. Importe-a com `import std.random`. Ela tem as mesmas funções nos níveis [médio](std-random-medium.md) e [baixo](std-random-low.md).

| Função | Dá | |
| --- | --- | --- |
| `random.between(low, high)` | `int` | Um número inteiro de um limite ao outro, com os dois incluídos |
| `random.fraction()` | `float` | Um número de 0 até 1, sem o 1 |
| `random.chance(probability)` | `bool` | Verdadeiro com a frequência que o número diz, de 0 a 1 |
| `random.choice(items)` | `O tipo dos elementos` | Um elemento de uma lista |
| `random.shuffled(items)` | `O mesmo tipo` | Uma cópia de uma lista em outra ordem |
| `random.sample(items, count)` | `O mesmo tipo` | Essa quantidade de elementos, de lugares diferentes de uma lista |
| `random.seed(number)` |  | Faz os números seguintes serem iguais a cada vez |
| `random.token(size)` | `string` | Um texto que ninguém consegue adivinhar, com duas letras ou dígitos para cada um dos seus 16 ou `size` bytes |

`choice` e `sample` de uma lista com elementos de menos, e `token` com um tamanho errado, podem falhar, o que gera um [erro](errors.md).

## Escolhas

`shuffled` e `sample` deixam a lista como estava.

```isimud
~ "red" => "vermelho"
~ "green" => "verde"
~ "blue" => "azul"
```

```output
true
true
2 ["vermelho", "verde", "azul"]
```

## Os mesmos números de novo

Com uma semente, um programa recebe os mesmos números a cada vez e em todos os sistemas, o que ajuda a encontrar um erro ou a repetir um jogo:

```isimud
```

```output
```

## Segredos

Quem vê números suficientes consegue descobrir os próximos. Para uma senha ou uma chave, use `token`, que tira seus bits do sistema e ignora a semente.

Cada [thread](threads.md) tem os próprios números, então uma semente só vale para a thread que a define.
