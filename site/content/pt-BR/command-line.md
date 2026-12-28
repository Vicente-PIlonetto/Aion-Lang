<!-- english: 4d3692b6113c -->

# Linha de comando

| Comando | O que faz |
| --- | --- |
| `isimud init` | Cria um [projeto](#projects) nesta pasta |
| `isimud new game` | Cria um projeto em uma pasta nova, `game` |
| `isimud run` | Compila e executa o projeto desta pasta |
| `isimud run main.imud` | Compila e executa um programa |
| `isimud run main.imud one two` | Faz o mesmo e passa ao programa os [argumentos](std-env-high.md) `one` e `two` |
| `isimud build main.imud` | Escreve um executável nativo em `build/main` |
| `isimud build main.imud -o app` | Escreve o executável em `app` |
| `isimud build main.imud --release` | Demora mais para compilar e gera um [programa mais rápido](#release-builds) |
| `isimud build main.imud --small` | Escreve um [executável pequeno](#small-programs) |
| `isimud profile main.imud` | Executa um programa e anota [o que ele mais faz](#profiles) |
| `isimud run --release main.imud` | Faz o mesmo e o executa |
| `isimud build shapes.imud --shared` | Escreve uma [biblioteca que C pode usar](c-and-rust.md#a-library-for-other-programs) em `build` |
| `isimud build kernel.imud --target x86_64-none` | Escreve um [programa sem um sistema](kernels.md) em `build/kernel.elf` |
| `isimud build main.imud --emit-llvm` | Mostra o LLVM IR em vez de gerar o programa |
| `isimud build main.imud --emit-asm` | Escreve o assembly do processador em `build/main.s`, ou onde o `-o` disser. `--release` mostra o código otimizado |
| `isimud debug main.imud` | Compila um programa e o abre em um [depurador](debugging.md) |
| `isimud check main.imud` | Informa os erros sem gerar o programa |
| `isimud test` | Executa os [testes](testing-high.md) do projeto |
| `isimud test shapes.imud` | Executa os de um arquivo, ou os dos arquivos de uma pasta |
| `isimud bind sqlite3.h -o sqlite.imud` | Escreve em Isimud as [declarações de um cabeçalho de C](c-and-rust.md#declarations-from-a-header) |
| `isimud convert main.imud --to medium` | Escreve um arquivo em [outro nível](#change-the-level-of-a-file) |
| `isimud fmt` | Escreve os arquivos do projeto com os [espaços habituais](#format-code) |
| `isimud add ../shapes` | Usa um [pacote](packages.md), de uma pasta ou de um repositório Git. `isimud remove shapes` desfaz isso |
| `isimud add python.numpy` | Usa um [pacote do Python](packages.md#packages-of-python-and-javascript), ou do npm com `javascript.lodash` |
| `isimud fetch` | Baixa os pacotes do projeto. `--update` procura mais novos |
| `isimud clean` | Apaga o que o projeto gerou |
| `isimud lsp` | Inicia o servidor de linguagem, com que os [editores](editors.md) conversam |
| `isimud complete main.imud --at 3:14` | Lista o que poderia ser escrito na linha 3, coluna 14, para editores |
| `isimud` | Mostra a versão, o seu sistema e os comandos |
| `isimud update` | Baixa a [versão mais nova](install.md#update) e a instala |
| `isimud update --check` | Só diz se há uma versão mais nova |
| `isimud about` | Mostra a versão, o seu sistema, a licença e links |
| `isimud --version` | Mostra só a versão, para scripts |
| `isimud --help` | Mostra os comandos |

Indique só o arquivo principal. O compilador encontra os arquivos que ele [importa](modules.md).

## Programas otimizados

`--release` otimiza um programa, que então costuma rodar várias vezes mais rápido. Em `isimud run`, a opção vem antes do arquivo, pois o que vem depois dele é para o programa.

Use-a no que você entrega a outras pessoas ou mede. As verificações continuam: inteiros que estouram, índices errados e `null` ainda encerram o programa com um pânico. Uma coisa pode mudar: a memória que você [pede](std-memory-low.md) e nunca usa não é tirada do sistema.

### Programas pequenos

`--small` é como `--release`, mas faz um executável menor. No Linux, também deixa de fora os nomes das funções, que só ferramentas para quem programa usam. Alguns programas ficam um pouco mais lentos que com `--release`.

### Perfis

O compilador só consegue adivinhar quais partes de um programa rodam com frequência. Um perfil conta isso a ele, o que deixa alguns programas mais rápidos:

```bash
```

`isimud profile` executa o programa com os argumentos e anota o que ele faz. Deixe-o fazer o que costuma fazer, com dados típicos. O programa fica mais lento nessa execução. Faça um perfil novo de vez em quando: um de uma versão antiga do programa ainda funciona, mas o que mudou desde então não ganha nada com ele.

É preciso ter o `llvm-profdata`, que vem com o LLVM. Se o seu sistema o tem em um pacote separado, ele costuma se chamar `llvm`.

### Programas grandes

Um programa grande é compilado em várias partes ao mesmo tempo. As partes que não mudaram são mantidas, então a próxima compilação é mais rápida. Com `--release` ou `--small`, isso precisa de Linux e do linker `lld` do mesmo LLVM que o clang. Sem ele, o programa é compilado como uma parte só, o que demora mais.

### O que é mantido

O compilador guarda o runtime compilado e as partes de programas grandes em uma pasta do seu usuário. As partes ocupam até 1 GB ali, e as dos programas otimizados, mais 1 GB; depois disso, as mais antigas são apagadas. Você pode apagar essa pasta a qualquer momento ou escolher outra com `ISIMUD_CACHE`:

| Sistema | Pasta |
| --- | --- |
| Linux | `~/.cache/isimud` |
| macOS | `~/Library/Caches/isimud` |
| Windows | `%LOCALAPPDATA%\isimud\cache` |

## Projetos

Um projeto é uma pasta com um `isimud.toml`. Nela e nas pastas dentro dela, `isimud run`, `isimud build`, `isimud check`, `isimud test` e `isimud fmt` não precisam de um arquivo:

```bash
```

`isimud new` cria estes arquivos e inicia um repositório Git se a pasta não estiver em um:

| Arquivo | O que é |
| --- | --- |
| `isimud.toml` | O nome do projeto e seu arquivo principal |
| `src/main.imud` | O programa, que começa com uma saudação |
| `.gitignore` | Mantém a pasta `build` fora do Git |

`isimud init` faz o mesmo na pasta em que você está. Ele não substitui nada: um `src/main.imud` ou `main.imud` que já esteja lá vira o programa do projeto.

Este é o `isimud.toml` inteiro no início:

```toml
```

O nome também é o do executável, que `isimud build` escreve em `build/game`. Ele também pode ter uma `version`, como `"1.0.0"`, e [pacotes, C e Rust](packages.md). Para passar argumentos ao programa, escreva-os depois de `--`, como em `isimud run -- one two`.

| Opção de `init` e `new` | O que faz |
| --- | --- |
| `--level low` | Escreve o programa em outro [nível](levels.md): `high`, `medium` ou `low` |
| `--lib` | Cria uma [biblioteca](packages.md#make-a-library), que outros projetos podem usar |
| `--name game` | Dá ao projeto um nome diferente do da pasta |
| `--no-git` | Não inicia um repositório |

## Formate o código

`isimud fmt` escreve arquivos com os espaços, o recuo e as linhas vazias habituais. Ele recebe arquivos e pastas, e em um projeto não precisa de nenhum dos dois. Nada mais muda: as linhas quebram onde você as quebrou, e os comentários ficam. Arquivos com erros de sintaxe ficam como estão.

| Opção | O que faz |
| --- | --- |
| `--check` | Não muda nada. Cita os arquivos que mudariam, e falha se houver algum |
| `--stdin` | Formata o texto da entrada padrão e o mostra, para editores |

No VS Code, *Formatar Documento* faz o mesmo.

## Mude o nível de um arquivo

`isimud convert` escreve um arquivo em outro [nível](levels.md), `high`, `medium` ou `low`, e o programa faz o mesmo que antes:

```bash
```

Ele escreve os tipos que o arquivo omite, mantém os comentários e muda o que daria outro resultado, como `7 / 2` e `items[-1]`. Os outros arquivos ficam como estão, já que arquivos de níveis diferentes [funcionam juntos](levels.md#use-them-together).

Nem tudo tem um equivalente. Ponteiros só existem no nível low, por exemplo, e uma função que nada chama pode não dizer que tipos recebe. Nesse caso, o comando aponta cada uma dessas linhas e deixa o arquivo como estava. Ele também faz isso se o resultado não compilasse.

| Opção | O que faz |
| --- | --- |
| `--to low` | Diz em que nível escrever |
| `--stdin` | Lê o texto da entrada padrão e mostra o resultado, para editores |

No VS Code, *Isimud: Mudar o nível deste arquivo* faz o mesmo.

## Avisos

Um erro impede que o programa seja gerado. Um aviso fala de algo que pode estar errado, como [memória que nada libera](std-memory-low.md#mistakes-that-the-compiler-finds), e o programa é gerado e roda.

Com `--strict`, `isimud check`, `build`, `run` e `test` falham se houver algum, o que é útil antes de publicar um programa. Em `isimud run`, a opção vem antes do arquivo. Os avisos dos [pacotes](packages.md) que você usa não aparecem.

## Códigos de saída

| Código | Significado |
| --- | --- |
| 0 | Sucesso |
| 1 | O programa tem erros ou não pôde ser gerado, um teste falhou, `isimud fmt --check` encontrou algo, ou houve avisos com `--strict` |
| 2 | O comando não foi entendido |
| 101 | O programa terminou em pânico |

`isimud run` termina com o código de saída do programa.

## Variáveis de ambiente

`ISIMUD_CLANG` indica qual clang usar. Sem ela, o compilador procura `clang` no seu `PATH`.

`ISIMUD_LANGUAGE` escolhe a língua dos erros nos programas: `portuguese` ou `spanish`. Um arquivo com
[palavras reservadas](levels.md#reserved-words-in-portuguese-and-spanish) em uma delas já tem os erros nessa língua.

`NO_COLOR`, com qualquer valor que não seja vazio, desliga as cores de `isimud` e `isimud about`. Elas também ficam desligadas
quando a saída vai para um arquivo ou outro programa.

## Opções de `check`

Estas ajudam editores e outras ferramentas:

| Opção | O que faz |
| --- | --- |
| `--json` | Escreve cada erro e aviso na saída padrão como uma linha de JSON, com `severity`, que é `error` ou `warning`, `file`, `line`, `column`, `endLine`, `endColumn`, `message` e `help` |
| `--stdin` | Lê o texto do arquivo da entrada padrão, para mudanças que não estão salvas |
| `--module` | Aceita um arquivo sem `main`, como um que outros importam |

Linhas e colunas começam em 1. As colunas contam caracteres, e o fim fica logo depois do último.

## O que `complete` mostra

`isimud complete` mostra cada sugestão como uma linha de JSON, com `label`, `kind`, `detail` e
`takesValues`. O `kind` é um entre `variable`, `function`, `method`, `struct`, `enum`, `variant`,
`field`, `module`, `type` e `keyword`. O `detail` tem o tipo ou como o nome é declarado, e
`takesValues` diz se uma chamada precisa de valores, ou é `null` para o que não se chama.

O arquivo pode estar incompleto ou ter erros. `--stdin` funciona como em `check`.
