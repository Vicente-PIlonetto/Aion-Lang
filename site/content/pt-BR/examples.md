<!-- english: 3be24b14e3d6 -->

# Exemplos

Programas inteiros, da pasta [`examples`](https://github.com/Vicente-PIlonetto/Aion-Lang/tree/main/examples) do repositório. Baixe-o, inicie um com `aion run examples/high/primes.aion` e mude-o para ver o que acontece.

<!-- high -->

## Fibonacci

Uma sequência, juntada em uma linha de texto.

```aion from=examples/high/fibonacci.aion
```

```output
```

## Valores de qualquer tipo

Uma struct, um enum e funções que recebem tipos entre colchetes.

```aion from=examples/high/generics.aion
```

```output
```

## Formas

Classes que estendem umas às outras, por trás de uma interface.

```aion from=examples/high/shapes.aion
```

```output
```

## Recipientes

Classes que recebem tipos e estendem outra, e um limite para o que esses tipos podem fazer.

```aion from=examples/high/containers.aion
```

```output
```

## JSON de qualquer struct

Uma função escreve qualquer struct, pois percorre os [campos](reflection.md). A tabela de escapes dela é calculada [durante a compilação](constants.md).

```aion from=examples/algorithms/json.aion
```

```output
```

## Adivinhe o número

Um jogo que lê do teclado e aguenta respostas que não são números.

```aion from=examples/high/guess.aion
```

```input
```

```output
```

## Lista de tarefas

Uma lista de structs que comandos mudam.

```aion from=examples/high/tasks.aion
```

```input
```

```output
```

## Conte palavras

Um mapa de cada palavra para quantas vezes ela aparece.

```aion from=examples/high/word_count.aion
```

```output
```

## Conta de banco

Erros que dizem por que algo é recusado.

```aion from=examples/high/bank.aion
```

```output
```

## Contas de banco com classes

Uma classe abstrata com um construtor, campos privados e uma fábrica, e dois tipos de conta que a estendem.

```aion from=examples/high/bank_accounts.aion
```

```output
```

## Estoque em um banco de dados

Structs a partir das linhas de uma consulta, e mudanças que acontecem juntas ou não acontecem.

```aion from=examples/high/inventory.aion
```

```output
```

## Relatório de um estoque

O que entrou em um estoque e saiu dele em um período, no terminal e como um arquivo CSV. A variável `STOCK_DB` escolhe o banco de dados: SQLite, [Firebird](std-db-high.md#firebird), [PostgreSQL](std-db-high.md#postgresql) ou [MySQL](std-db-high.md#mysql).

```aion from=examples/high/stock_report.aion
```

```output
```

## Módulos do Python

JSON lido para structs, e a média e a mediana de notas, com módulos que vêm com o Python. Como eles funcionam está em [std.python](std-python-high.md).

```aion from=examples/high/python.aion
```

```output
```

## Módulos do JavaScript

Dinheiro escrito como as pessoas de um país escrevem, as partes de um endereço, e dados que ficam menores, com o que vem com o Node. Como funciona está em [std.javascript](std-javascript-high.md).

```aion from=examples/high/javascript.aion
```

```output
Coffee $1,234.50
Rice $32.00
aion.dev 3
5000 true true
```

## Uma janela

Uma lista de coisas a fazer, em uma janela que acompanha os dados do programa. O teste dela a experimenta sem janela, e isto é o que `aion test` escreve. Como funciona está em [std.vytra](std-vytra-high.md).

```aion from=examples/high/window.aion test
```

```output
```

## Os tamanhos de uma pasta

Uma janela que mostra o que ocupa mais espaço em uma pasta. Uma [thread](threads.md) lê os tamanhos, e a janela mostra cada um quando ele chega, com uma barra e um botão para parar.

```aion from=examples/high/folder_sizes.aion test
```

```output
```

## Jogo da vida

Listas dentro de uma lista, e funções que trabalham com elas.

```aion from=examples/high/life.aion
```

```output
```

## Números primos

Uma função chamada em um laço.

```aion from=examples/high/primes.aion
```

```output
```

## Threads

Várias threads pegam trabalho de um canal e compartilham o melhor resultado até o momento.

```aion from=examples/high/threads.aion
```

```output
```

## Notas

Lê números até uma linha vazia e adiciona a média deles a um arquivo.

```aion from=examples/high/input.aion
```

```input
```

```output
```

## Em resumo: olá

O menor programa.

```aion from=examples/hello.aion
```

```output
```

## Em resumo: expressões

Cálculos e o que vem primeiro neles.

```aion from=examples/high/expressions.aion
```

```output
```

## Em resumo: números

Tamanhos de números e como eles se convertem.

```aion from=examples/high/numbers.aion
```

```output
```

## Em resumo: textos

Valores dentro de textos.

```aion from=examples/high/strings.aion
```

```output
```

## Em resumo: funções

Parâmetros, resultados e funções que chamam a si mesmas.

```aion from=examples/high/functions.aion
```

```output
```

## Em resumo: listas

Listas, e como percorrê-las.

```aion from=examples/high/lists.aion
```

```output
```

## Em resumo: structs

Valores com partes que têm nome.

```aion from=examples/high/structs.aion
```

```output
```

## Em resumo: enums

Valores que são uma entre várias coisas.

```aion from=examples/high/enums.aion
```

```output
```

## Em resumo: erros

Erros que um programa trata.

```aion from=examples/high/errors.aion
```

```output
```

A pasta também tem um programa em [vários arquivos](https://github.com/Vicente-PIlonetto/Aion-Lang/tree/main/examples/modules).

<!-- medium -->

## Ordene números

A ordenação por inserção, escrita por inteiro.

```aion from=examples/medium/sort.aion
```

```output
```

## Calculadora

Calcula expressões, faz `*` antes de `+` e diz o que há de errado com as ruins.

```aion from=examples/medium/calculator.aion
```

```output
```

<!-- low -->

## Pilha

Memória que cresce com `memory.resize`, e `defer` para devolvê-la.

```aion from=examples/low/stack.aion
```

```output
```

## Lista encadeada

Structs que levam umas às outras por ponteiros.

```aion from=examples/low/linked_list.aion
```

```output
```

## Soma de verificação

Percorre bytes com uma view.

```aion from=examples/low/checksum.aion
```

```output
```

A pasta também tem [kernels pequenos](https://github.com/Vicente-PIlonetto/Aion-Lang/tree/main/examples/kernel) que rodam [sem um sistema](kernels.md).
