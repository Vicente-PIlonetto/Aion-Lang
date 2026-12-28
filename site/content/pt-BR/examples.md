<!-- english: 3be24b14e3d6 -->

# Exemplos

Programas inteiros, da pasta [`examples`](https://github.com/Vicente-PIlonetto/Isimud/tree/main/examples) do repositório. Baixe-o, inicie um com `isimud run examples/high/primes.imud` e mude-o para ver o que acontece.

<!-- high -->

## Fibonacci

Uma sequência, juntada em uma linha de texto.

```isimud from=examples/high/fibonacci.imud
```

```output
```

## Valores de qualquer tipo

Uma struct, um enum e funções que recebem tipos entre colchetes.

```isimud from=examples/high/generics.imud
```

```output
```

## Formas

Classes que estendem umas às outras, por trás de uma interface.

```isimud from=examples/high/shapes.imud
```

```output
```

## Recipientes

Classes que recebem tipos e estendem outra, e um limite para o que esses tipos podem fazer.

```isimud from=examples/high/containers.imud
```

```output
```

## JSON de qualquer struct

Uma função escreve qualquer struct, pois percorre os [campos](reflection.md). A tabela de escapes dela é calculada [durante a compilação](constants.md).

```isimud from=examples/algorithms/json.imud
```

```output
```

## Adivinhe o número

Um jogo que lê do teclado e aguenta respostas que não são números.

```isimud from=examples/high/guess.imud
```

```input
```

```output
```

## Lista de tarefas

Uma lista de structs que comandos mudam.

```isimud from=examples/high/tasks.imud
```

```input
```

```output
```

## Conte palavras

Um mapa de cada palavra para quantas vezes ela aparece.

```isimud from=examples/high/word_count.imud
```

```output
```

## Conta de banco

Erros que dizem por que algo é recusado.

```isimud from=examples/high/bank.imud
```

```output
```

## Contas de banco com classes

Uma classe abstrata com um construtor, campos privados e uma fábrica, e dois tipos de conta que a estendem.

```isimud from=examples/high/bank_accounts.imud
```

```output
```

## Estoque em um banco de dados

Structs a partir das linhas de uma consulta, e mudanças que acontecem juntas ou não acontecem.

```isimud from=examples/high/inventory.imud
```

```output
```

## Relatório de um estoque

O que entrou em um estoque e saiu dele em um período, no terminal e como um arquivo CSV. A variável `STOCK_DB` escolhe o banco de dados: SQLite, [Firebird](std-db-high.md#firebird), [PostgreSQL](std-db-high.md#postgresql) ou [MySQL](std-db-high.md#mysql).

```isimud from=examples/high/stock_report.imud
```

```output
```

## Módulos do Python

JSON lido para structs, e a média e a mediana de notas, com módulos que vêm com o Python. Como eles funcionam está em [std.python](std-python-high.md).

```isimud from=examples/high/python.imud
```

```output
```

## Módulos do JavaScript

Dinheiro escrito como as pessoas de um país escrevem, as partes de um endereço, e dados que ficam menores, com o que vem com o Node. Como funciona está em [std.javascript](std-javascript-high.md).

```isimud from=examples/high/javascript.imud
```

```output
Coffee $1,234.50
Rice $32.00
isimud.dev 3
5000 true true
```

## Uma janela

Uma lista de coisas a fazer, em uma janela que acompanha os dados do programa. O teste dela a experimenta sem janela, e isto é o que `isimud test` escreve. Como funciona está em [std.vytra](std-vytra-high.md).

```isimud from=examples/high/window.imud test
```

```output
```

## Os tamanhos de uma pasta

Uma janela que mostra o que ocupa mais espaço em uma pasta. Uma [thread](threads.md) lê os tamanhos, e a janela mostra cada um quando ele chega, com uma barra e um botão para parar.

```isimud from=examples/high/folder_sizes.imud test
```

```output
```

## Jogo da vida

Listas dentro de uma lista, e funções que trabalham com elas.

```isimud from=examples/high/life.imud
```

```output
```

## Números primos

Uma função chamada em um laço.

```isimud from=examples/high/primes.imud
```

```output
```

## Threads

Várias threads pegam trabalho de um canal e compartilham o melhor resultado até o momento.

```isimud from=examples/high/threads.imud
```

```output
```

## Notas

Lê números até uma linha vazia e adiciona a média deles a um arquivo.

```isimud from=examples/high/input.imud
```

```input
```

```output
```

## Em resumo: olá

O menor programa.

```isimud from=examples/hello.imud
```

```output
```

## Em resumo: expressões

Cálculos e o que vem primeiro neles.

```isimud from=examples/high/expressions.imud
```

```output
```

## Em resumo: números

Tamanhos de números e como eles se convertem.

```isimud from=examples/high/numbers.imud
```

```output
```

## Em resumo: textos

Valores dentro de textos.

```isimud from=examples/high/strings.imud
```

```output
```

## Em resumo: funções

Parâmetros, resultados e funções que chamam a si mesmas.

```isimud from=examples/high/functions.imud
```

```output
```

## Em resumo: listas

Listas, e como percorrê-las.

```isimud from=examples/high/lists.imud
```

```output
```

## Em resumo: structs

Valores com partes que têm nome.

```isimud from=examples/high/structs.imud
```

```output
```

## Em resumo: enums

Valores que são uma entre várias coisas.

```isimud from=examples/high/enums.imud
```

```output
```

## Em resumo: erros

Erros que um programa trata.

```isimud from=examples/high/errors.imud
```

```output
```

A pasta também tem um programa em [vários arquivos](https://github.com/Vicente-PIlonetto/Isimud/tree/main/examples/modules).

<!-- medium -->

## Ordene números

A ordenação por inserção, escrita por inteiro.

```isimud from=examples/medium/sort.imud
```

```output
```

## Calculadora

Calcula expressões, faz `*` antes de `+` e diz o que há de errado com as ruins.

```isimud from=examples/medium/calculator.imud
```

```output
```

<!-- low -->

## Pilha

Memória que cresce com `memory.resize`, e `defer` para devolvê-la.

```isimud from=examples/low/stack.imud
```

```output
```

## Lista encadeada

Structs que levam umas às outras por ponteiros.

```isimud from=examples/low/linked_list.imud
```

```output
```

## Soma de verificação

Percorre bytes com uma view.

```isimud from=examples/low/checksum.imud
```

```output
```

A pasta também tem [kernels pequenos](https://github.com/Vicente-PIlonetto/Isimud/tree/main/examples/kernel) que rodam [sem um sistema](kernels.md).
