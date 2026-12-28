<!-- english: ff3dfba2b435 -->

# Encontre erros com um depurador

Um depurador para um programa em uma linha, mostra o que as variáveis têm e segue passo a passo. No Linux, `isimud debug` compila um programa e o abre no [gdb](https://sourceware.org/gdb/), que você instala pelo seu sistema. No Windows e no macOS, use [outro depurador](#other-debuggers).

```bash
```

Em um projeto, `isimud debug` não precisa de um arquivo. O que vem depois do arquivo, ou de `--`, é para o programa, como em `isimud debug main.imud one two`.

## Uma primeira sessão

Este programa tem um erro:

```isimud
```

```output
```

A média é 8. Para ver o que acontece, pare na linha 5, onde a função devolve o resultado:

```text
```

`total` é 12, e não 24, pois a linha 4 tem `=` no lugar de `+=`.

| Comando | O que faz |
| --- | --- |
| `break main.imud:5` | Para sempre que o programa chega à linha 5 |
| `break average` | Para quando a função começa |
| `run` | Inicia o programa |
| `next` | Executa uma linha |
| `step` | Faz o mesmo, mas entra nas funções que ela chama |
| `finish` | Executa até a função terminar |
| `continue` | Executa até a próxima parada |
| `info locals`, `info args` | Mostram as variáveis e os parâmetros |
| `print total` | Mostra uma variável. `print *node` mostra os campos de um objeto |
| `backtrace` | Mostra qual função chamou qual |
| `quit` | Encerra o depurador |

## O que você vê

- Textos, listas e mapas mostram o que têm dentro. Para um objeto aparece o endereço, pois várias variáveis podem ter o mesmo.
- Em um enum, `variant` diz qual é a variante. Só os campos dela significam algo.
- Uma variável aparece depois de receber o primeiro valor. Abaixo do nível alto, só até o fim do bloco dela.
- `step` passa por cima das funções da biblioteca padrão.
- Um valor do tipo `any`, uma interface, um erro, um `Shared` ou um `Channel` só mostra um endereço.

## Outros depuradores

`isimud build` sempre escreve o que os depuradores precisam, menos com `--release`. No Linux e no macOS é DWARF, para gdb ou lldb, e no Windows é um arquivo `.pdb` ao lado do programa, para o depurador do Visual Studio ou o WinDbg. O gdb não consegue ler esse último.

Só o gdb no Linux é testado, e só ali textos, listas e mapas mostram o que têm dentro. Nos outros, você vê como eles ficam na memória: um cabeçalho com o `length` e depois o primeiro item.

## VS Code

Com a [extensão](editors.md#vs-code), você clica ao lado de uma linha para parar nela. Para iniciar programas pelo editor no Linux, instale também a extensão *C/C++* da Microsoft e o gdb. Escreva uma vez o script que mostra os valores de Isimud:

```bash
```

Depois adicione isto a `.vscode/launch.json`, com o nome do seu programa:

```json
```

Execute `isimud build` antes de iniciar com F5.
