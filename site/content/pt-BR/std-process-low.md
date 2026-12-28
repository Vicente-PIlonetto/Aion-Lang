<!-- english: 3ce26ff61b79 -->

# std.process no nível baixo

Inicia outros programas e encerra este. Importe-a com `import std.process`. Ela tem as mesmas funções nos níveis [alto](std-process-high.md) e [médio](std-process-medium.md).

| Função | Dá | |
| --- | --- | --- |
| `process.run(program, args)` | `Output` | Executa um programa até o fim e guarda o que ele escreve. `input` e `folder` podem vir depois |
| `process.shell(command)` | `Output` | Executa um comando no shell do sistema. `input` e `folder` podem vir depois |
| `process.start(program, args)` | `Process` | Inicia um programa que compartilha a tela e o teclado, e segue adiante. `folder` pode vir depois |
| `process.exit(code)` |  | Encerra este programa, com 0 ou um código até 255 |
| `process.id()` | `i64` | O número que o sistema deu a este programa |

| De um `Output` | Dá | |
| --- | --- | --- |
| `code` | `i64` | 0 se tudo deu certo |
| `output` | `string` | O que o programa escreveu |
| `errors` | `string` | O que ele escreveu como erros |
| `ok()` | `bool` | Se o código é 0 |

| De um `Process` | Dá | |
| --- | --- | --- |
| `wait()` | `i64` | Espera até ele terminar e dá o código dele |
| `is_running()` | `bool` | Se ainda está rodando |
| `stop()` |  | Encerra-o na hora |

`run`, `shell`, `start` e as funções de um `Process` podem falhar, o que lança um [erro](errors.md): a função que as chama tem `throws`, ou o trata com `try`. Um arquivo que cita o tipo `string` também precisa de [`std.string`](std-string-low.md).

## run

Os argumentos são uma lista e chegam ao programa como estão. Nenhum shell os lê, então um texto digitado por um usuário não consegue iniciar outra coisa. O programa lê `input` e começa em `folder`:

```isimud
~ "pear\napple\n" => "uva\npera\n"
~ "it did not start" => "não iniciou"
```

```output
pera
uva
true
não iniciou
```

## shell

`process.shell("ls *.txt | wc -l")` executa um comando como se você o digitasse, com `|`, `*`, `>` e as variáveis do sistema. Dá um `Output`, como `run`:

```isimud
~ echo apple && echo pear => echo uva && echo pera
```

```output
uva
pera
3
```

- **Nunca coloque um texto vindo de fora em um comando.** O shell lê tudo, então um nome como `x; rm -r .` apagaria arquivos. Use `run`, cujos argumentos nenhum shell lê.
- O shell é o `sh` no Linux e no macOS e o `cmd` no Windows, e a maioria dos comandos muda entre eles.
- Um comando que o shell não encontra não é um erro: o `code` dele não é 0, e `errors` diz o motivo.

## Códigos

Um programa que falha não é um erro deste: olhe o `code`. Se um sinal o encerrou, o código é 128 mais o número do sinal.

## exit

`process.exit(2)` encerra o programa na hora. O que foi escrito é mantido, mas nenhum `finally` e nenhum `drop` roda.

## Limites

- O que um programa escreve precisa ser texto UTF-8. No Windows, texto na página de código do console é convertido.
- No Windows, arquivos `.bat` e `.cmd` não iniciam diretamente, já que o `cmd` lê os argumentos por regras com as quais um texto poderia iniciar outros programas.
