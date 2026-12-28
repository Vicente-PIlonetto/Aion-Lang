<!-- english: 13299ec08063 -->

# Testes

Um teste é um código que usa uma parte do seu programa e diz o que deveria sair. Você executa todos depois de cada mudança e sabe na hora se algo que funcionava quebrou.

## Diga o que precisa ser verdade

`assert` não faz nada se a condição for verdadeira e, se não for, termina o programa com um pânico. Em uma comparação, a mensagem tem os dois valores:

<!-- high -->

```isimud panic
~ "two numbers" => "dois números"
```

```output
panic: assertion failed: average([1, 2]) == 2 (1.5 == 2.0): dois números at main.imud:5:1
```

<!-- medium -->

```isimud panic
~ "an odd number" => "um número ímpar"
```

```output
panic: assertion failed: half(9) == 5 (4 == 5): um número ímpar at main.imud:9:5
```

<!-- low -->

```isimud panic
~ "an odd number" => "um número ímpar"
```

```output
panic: assertion failed: half(9) == 5 (4 == 5): um número ímpar at main.imud:9:5
```

<!-- all -->

O texto depois da condição é opcional e só é calculado se a condição for falsa. `assert` também funciona com `--release`, então pode proteger um programa contra os próprios defeitos. Para o que pode dar errado sem um defeito, como um arquivo que falta, use um [erro](errors.md).

## Escreva um teste

Um teste é uma função cujo nome começa com `test_`. Ela não recebe nem devolve nada:

<!-- high -->

```isimud test
```

```output
```

<!-- medium -->

```isimud test
```

```output
```

<!-- low -->

```isimud test
```

```output
```

<!-- all -->

`isimud test` seguido do arquivo os executa e mostra isto. `isimud run` ignora os testes, então eles podem ficar ao lado do código. O `main` do arquivo não é executado.

Cada teste roda em um processo próprio. Se um falhar, os outros ainda rodam, e as variáveis de fora das funções começam de novo em cada um. O que um teste mostra só aparece se ele falhar:

<!-- high -->

```isimud failing
~ "price of {count}" => "preço de {count}"
~ "ten cost less" => "dez custam menos"
~ "what is the price of nothing?" => "qual é o preço de nada?"
```

```output
main.imud
  ok      test_one
  failed  test_many
  failed  test_none

test_many, in main.imud:
  preço de 10
  panic: assertion failed: price(10) == 25 (30 == 25): dez custam menos at main.imud:7:17

test_none, in main.imud:
  unhandled error: qual é o preço de nada? at main.imud:9:17

1 passed, 2 failed
```

<!-- medium -->

```isimud failing
~ "price of {count}" => "preço de {count}"
~ "ten cost less" => "dez custam menos"
~ "what is the price of nothing?" => "qual é o preço de nada?"
```

```output
main.imud
  ok      test_one
  failed  test_many
  failed  test_none

test_many, in main.imud:
  preço de 10
  panic: assertion failed: price(10) == 25 (30 == 25): dez custam menos at main.imud:10:18

test_none, in main.imud:
  unhandled error: qual é o preço de nada? at main.imud:12:25

1 passed, 2 failed
```

<!-- low -->

```isimud failing
~ "price of {count}" => "preço de {count}"
~ "ten cost less" => "dez custam menos"
~ "what is the price of nothing?" => "qual é o preço de nada?"
```

```output
main.imud
  ok      test_one
  failed  test_many
  failed  test_none

test_many, in main.imud:
  preço de 10
  panic: assertion failed: price(10) == 25 (30 == 25): dez custam menos at main.imud:10:18

test_none, in main.imud:
  unhandled error: qual é o preço de nada? at main.imud:12:25

1 passed, 2 failed
```

<!-- all -->

Um teste falha se causar um pânico, se terminar com um erro que nada tratou ou se encerrar o programa.

## Testes de um projeto

Em um [projeto](command-line.md#projects), `isimud test` não precisa de um arquivo. Ele executa os testes de dois lugares:

| Lugar | Para que serve |
| --- | --- |
| Os arquivos do código, em `src` | Partes pequenas, inclusive funções que só o arquivo delas pode usar |
| A pasta `tests` | O que outros arquivos veem. Esses arquivos não fazem parte do programa |

Os arquivos em `tests` importam os módulos do programa como `src/main.imud` faz. Com um módulo `src/prices.imud`, este poderia ser `tests/prices.imud`:

<!-- high -->

```text
```

<!-- medium -->

```text
```

<!-- low -->

```text
```

<!-- all -->

| Comando | O que faz |
| --- | --- |
| `isimud test` | Executa todos os testes do projeto |
| `isimud test tests/prices.imud` | Executa os de um arquivo ou pasta |
| `isimud test --only total` | Executa os que têm `total` no nome |
| `isimud test --release` | Testa o programa como [`--release`](command-line.md#release-builds) o gera |

O comando falha se um teste falhar, então pode proteger cada mudança em um repositório.
