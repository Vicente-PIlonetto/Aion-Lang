<!-- english: 4e24fb538922 -->

# std.random no nível baixo

Números que mudam a cada vez, e escolhas. Importe-a com `import std.random`. Ela tem as mesmas funções nos níveis [alto](std-random-high.md) e [médio](std-random-medium.md).

| Função | Dá | |
| --- | --- | --- |
| `random.between(low, high)` | `i64` | Um número inteiro de um limite ao outro, com os dois incluídos |
| `random.fraction()` | `f64` | Um número de 0 até 1, sem o 1 |
| `random.chance(probability)` | `bool` | Verdadeiro com a frequência que o número diz, de 0 a 1 |
| `random.choice(items)` | `O tipo dos elementos` | Um elemento de uma lista |
| `random.shuffled(items)` | `O mesmo tipo` | Uma cópia de uma lista em outra ordem |
| `random.sample(items, count)` | `O mesmo tipo` | Essa quantidade de elementos, de lugares diferentes de uma lista |
| `random.seed(number)` |  | Faz os números seguintes serem iguais a cada vez |
| `random.token(size)` | `string` | Um texto que ninguém consegue adivinhar, com duas letras ou dígitos para cada um dos seus 16 ou `size` bytes |

`choice` e `sample` de uma lista com elementos de menos, e `token` com um tamanho errado, podem falhar, o que lança um [erro](errors.md): a função que as chama tem `throws`, ou o trata com `try`.

## Escolhas

`shuffled` e `sample` deixam a lista como estava.

```isimud
```

```output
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
