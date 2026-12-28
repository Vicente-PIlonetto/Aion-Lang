<!-- english: 006bd7cef74c -->

# Erros e pânicos

Três coisas podem dar errado. O compilador encontra erros antes de o programa existir. Enquanto ele roda, uma função pode informar um erro que quem a chamou trata, como uma senha errada. Um pânico para o programa por causa de um defeito nele, como um índice que não existe.

## Erros do compilador

Um erro mostra o lugar, o motivo e, quando o compilador conhece uma, a correção. O compilador informa vários de uma vez:

<!-- high -->

```isimud error
~ "three" => "três"
```

```output
error: field `lives` of `Player` has no value
 --> main.imud:5:10
  |
5 | player = Player(name: "Ana")
  |          ^^^^^^^^^^^^^^^^^^^

error: expected `int`, found `string`
 --> main.imud:7:9
  |
7 | lives = "três"
  |         ^^^^^^

error: unknown name `live`
 --> main.imud:8:9
  |
8 | println(live)
  |         ^^^^
```

<!-- medium -->

```isimud error
~ "three" => "três"
```

```output
error: field `lives` of `Player` has no value
 --> main.imud:6:18
  |
6 |     let player = Player(level: 1)
  |                  ^^^^^^^^^^^^^^^^

error: expected `int`, found `string`
 --> main.imud:8:13
  |
8 |     lives = "três"
  |             ^^^^^^

error: unknown name `live`
 --> main.imud:9:13
  |
9 |     println(live)
  |             ^^^^
```

<!-- low -->

```isimud error
~ "three" => "três"
```

```output
error: field `lives` of `Player` has no value
 --> main.imud:6:26
  |
6 |     let player: Player = Player(level: 1)
  |                          ^^^^^^^^^^^^^^^^

error: expected `i32`, found `string`
 --> main.imud:8:13
  |
8 |     lives = "três"
  |             ^^^^^^

error: unknown name `live`
 --> main.imud:9:13
  |
9 |     println(live)
  |             ^^^^
```

<!-- all -->

`isimud check` informa os erros de um programa sem gerá-lo, o que é mais rápido.

## Trate um erro

<!-- high -->

`raise` termina uma função com um erro, como um texto. `try` executa um bloco, e `except` assume se algo nele falhar:

<!-- medium low -->

`throw` termina uma função com um erro, como um texto, e uma função que pode falhar diz isso com `throws`. `try` executa um bloco, e `catch` assume se algo nele falhar:

<!-- high -->

```isimud
~ "Sorry: {error}" => "Desculpe: {error}"
~ "the name is empty" => "o nome está vazio"
~ "Hello, {name}!" => "Olá, {name}!"
```

```output
Olá, ana!
Desculpe: o nome está vazio
```

<!-- medium -->

```isimud
~ "Sorry: {error}" => "Desculpe: {error}"
~ "the number is odd" => "o número é ímpar"
```

```output
5
Desculpe: o número é ímpar
```

<!-- low -->

```isimud
~ "Sorry: {error}" => "Desculpe: {error}"
~ "the number is odd" => "o número é ímpar"
```

```output
5
Desculpe: o número é ímpar
```

<!-- high -->

- O erro passa por todas as funções no caminho até que um `try` o trate.
- `except:` sem um nome funciona quando o texto não importa.
- `raise error` dentro de `except` passa o erro adiante.

<!-- medium low -->

- Uma função com `throws` pode chamar outras que falham sem um `try`, e passa os erros delas adiante.
- `catch { }` sem um nome funciona quando o texto não importa.
- `throw error` dentro de `catch` passa o erro adiante.
- O texto aqui é fixo. Para colocar valores nele, um arquivo precisa de [`std.string`](std-string.md).

<!-- all -->

- O que o bloco fez antes do erro continua feito.

<!-- high -->

Um erro que nada trata para o programa, com o código de saída 101:

```isimud panic
~ "start" => "início"
~ "door {number} is locked" => "a porta {number} está trancada"
```

```output
início
unhandled error: a porta 3 está trancada at main.imud:5:5
```

<!-- medium low -->

O compilador aponta cada erro que poderia ser esquecido:

<!-- medium -->

```isimud error
~ "the number is odd" => "o número é ímpar"
```

```output
```

<!-- low -->

```isimud error
~ "the number is odd" => "o número é ímpar"
```

```output
```

<!-- medium low -->

`main` também pode ter `throws`. Um erro que chega ao fim dela para o programa, com o código de saída 101:

<!-- medium -->

```isimud panic
~ "start" => "início"
~ "there is no such door" => "essa porta não existe"
```

```output
início
unhandled error: essa porta não existe at main.imud:9:21
```

<!-- low -->

```isimud panic
~ "start" => "início"
~ "there is no such door" => "essa porta não existe"
```

```output
início
unhandled error: essa porta não existe at main.imud:9:21
```

<!-- all -->

## Erros com um tipo

<!-- high -->

Um texto basta para dizer ao usuário o que aconteceu. Quando o programa precisa reagir a cada problema de um jeito, use `raise` com uma [struct](structs.md) ou um [enum](enums.md), e escreva o nome depois de `except`:

<!-- medium low -->

Um texto basta para dizer ao usuário o que aconteceu. Quando o programa precisa reagir a cada problema de um jeito, use `throw` com uma [struct](structs.md) ou um [enum](enums.md), e escreva o nome depois de `catch`:

<!-- high -->

```isimud
~ "There is no {error.path}" => "Não há {error.path}"
~ "Ask {error.owner} to close {error.path}" => "Peça a {error.owner} para fechar {error.path}"
~ "Something else: {error}" => "Outra coisa: {error}"
~ "the disk is full" => "o disco está cheio"
```

```output
Não há a.txt
Peça a Bia para fechar b.txt
Outra coisa: o disco está cheio
```

<!-- medium -->

```isimud
~ "The smallest is {error.least}" => "O menor é {error.least}"
~ "The largest is {error.most}" => "O maior é {error.most}"
~ "Something else: {error}" => "Outra coisa: {error}"
~ "the store is closed" => "a loja está fechada"
```

```output
O menor é 38
O maior é 46
Outra coisa: a loja está fechada
```

<!-- low -->

```isimud
~ "The smallest is {error.least}" => "O menor é {error.least}"
~ "The largest is {error.most}" => "O maior é {error.most}"
~ "Something else: {error}" => "Outra coisa: {error}"
~ "the store is closed" => "a loja está fechada"
```

```output
O menor é 38
O maior é 46
Outra coisa: a loja está fechada
```

<!-- high -->

- O primeiro `except` para o tipo do erro é executado. Se não houver um, o erro segue para o próximo `try`.
- `except error` trata todos os outros, então vem por último. Ali o erro é seu texto, como `NotFound(path: "a.txt")`. `raise error` ainda passa o original adiante.
- `except NotFound:` funciona quando o que o erro guarda não importa.

<!-- medium low -->

- O primeiro `catch` para o tipo do erro é executado. Se não houver um, o erro segue para o próximo `try`.
- `catch error` trata todos os outros, então vem por último. Ali o erro é seu texto, como `TooSmall(least: 38)`. `throw error` ainda passa o original adiante.
- `throws` não diz quais são os tipos. Um `try` que trata só alguns deles precisa desse último `catch`, ou de `throws` na sua função.
- `catch TooSmall { }` funciona quando o que o erro guarda não importa.

<!-- all -->

- Para tratar vários problemas juntos, faça deles as variantes de um enum e use `match`.

## Termine em qualquer caso

O bloco de `finally` roda seja como for que o `try` termine: sem erro, com um, ou por `return`, `break` ou `continue`. Use-o para desfazer ou informar algo em qualquer caso:

<!-- high -->

```isimud
~ "sharing {total}" => "dividindo {total}"
~ "there is nobody" => "não há ninguém"
~ "{total / people} each" => "{total / people} para cada"
~ "not possible: {error}" => "não é possível: {error}"
~ "done" => "pronto"
```

```output
dividindo 10
pronto
5.0 para cada
dividindo 10
pronto
não é possível: não há ninguém
```

<!-- medium -->

```isimud
~ "sharing {total}" => "dividindo {total}"
~ "there is nobody" => "não há ninguém"
~ "not possible: {error}" => "não é possível: {error}"
~ "done" => "pronto"
```

```output
dividindo 10
pronto
5
dividindo 10
não é possível: não há ninguém
pronto
0
```

<!-- low -->

```isimud
~ "sharing {total}" => "dividindo {total}"
~ "there is nobody" => "não há ninguém"
~ "not possible: {error}" => "não é possível: {error}"
~ "done" => "pronto"
```

```output
dividindo 10
pronto
5
dividindo 10
não é possível: não há ninguém
pronto
0
```

<!-- high -->

- `except` pode ser omitido. O erro então segue adiante depois do `finally`.

<!-- medium low -->

- `catch` pode ser omitido. O erro então segue adiante depois do `finally`.

<!-- all -->

- `return`, `break` e `continue` não podem sair de um `finally`, pois o erro ou resultado que espera se perderia.
- Um erro no `finally` substitui o que está esperando.
- Um pânico encerra o programa na hora, sem executá-lo.

## Pânicos

Um pânico para o programa quando continuar daria um resultado errado:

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

Estes casos causam um pânico:

- um número inteiro que não cabe mais no seu tipo

<!-- high -->

- dividir por um número inteiro igual a zero, com `/`, `//` ou `%`

<!-- medium low -->

- dividir por um número inteiro igual a zero, com `/` ou `%`

<!-- all -->

- um índice que não está na lista

<!-- high medium -->

- uma conversão cujo valor não cabe, como `u8(300 + n)`

<!-- low -->

- uma conversão cujo valor não cabe, como `(300 + n) as u8`

<!-- all -->

- chamadas aninhadas demais para a pilha

<!-- high -->

`try` não trata um pânico. Confira antes o que poderia causá-lo, como em `if count == 0: raise "nada para contar"`.

<!-- medium low -->

`try` não trata um pânico. Confira antes o que poderia causá-lo, como em `if count == 0 { throw "nada para contar" }`.

<!-- all -->

Tudo o que foi mostrado antes do pânico ainda é escrito. A mensagem vai para a saída de erros, e o programa termina com o código de saída 101.
