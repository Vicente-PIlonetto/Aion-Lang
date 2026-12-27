<!-- english: cb74f98df4cf -->

# Pacotes

Um [projeto](command-line.md#projects) pode usar código de outros projetos e compilar os arquivos C e Rust que tem. Tudo isso fica no `aion.toml`.

## Crie uma biblioteca

Um projeto que outros podem usar tem um `lib` em vez de um `main`, ou os dois:

```bash
```

`lib` indica o arquivo que os outros importam. Eles podem usar o que ele declara com `public`. Esta é uma biblioteca inteira, com dois arquivos e um programa que a usa:

```aion file=app/src/main.aion
```

```toml file=app/aion.toml
```

```toml file=shapes/aion.toml
```

```aion file=shapes/src/lib.aion
```

```aion file=shapes/src/circle.aion
```

```output
```

`import shapes` leva ao `lib` dela, e `import shapes.circle`, a outro arquivo ao lado daquele. Os nomes de dois arquivos nunca atrapalham um ao outro, mesmo que o programa também tenha um `circle.aion`.

`aion test` e `aion check` funcionam em uma biblioteca. Não há nada para executar nela.

## Use um pacote

| Comando | O que faz |
| --- | --- |
| `aion add ../shapes` | Usa um pacote de uma pasta |
| `aion add https://github.com/user/shapes` | Usa um pacote de um repositório Git |
| `aion remove shapes` | Deixa de usá-lo |
| `aion fetch` | Baixa o que falta. `run`, `build`, `test` e `check` também fazem isso |
| `aion fetch --update` | Procura commits mais novos |

`aion add` aceita estas opções:

| Opção | O que faz |
| --- | --- |
| `--tag v1.0` | Usa uma tag. Também há `--branch`, e `--rev` para um commit. Sem elas, vale o branch principal |
| `--name geo` | Importa o pacote com outro nome |
| `--allow-build` | Deixa o código Rust dele ser compilado. [Leia o motivo](#rust-of-a-project) antes |

Elas escrevem o que você também poderia escrever:

```toml
```

Um pacote só vê os pacotes do próprio `aion.toml`, e o seu projeto também. Ainda não existe um registro de pacotes da AION.

## As versões ficam as mesmas

O `aion.lock` tem o commit de cada pacote vindo do Git. Guarde-o com o projeto, para que todos compilem o mesmo código. Só `aion fetch --update`, ou uma mudança na própria dependência, escolhe outro commit.

Um programa só pode ter um pacote com cada nome. Se dois pacotes querem versões diferentes de um terceiro, isso é um erro, e eles precisam concordar.

Os downloads vão para uma pasta do seu usuário, ao lado do [runtime compilado](command-line.md#environment), e são compartilhados por todos os projetos. `AION_PACKAGES` escolhe outra pasta.

## Pacotes do Python e do JavaScript

`aion add` também instala pacotes do pip e do npm, para [usar no programa](other-languages.md):

| Comando | O que faz |
| --- | --- |
| `aion add python.numpy` | Instala um pacote do Python |
| `aion add javascript.lodash` | Instala um pacote do JavaScript |
| `aion add python.numpy --version 2.1.0` | O mesmo, em uma versão que você escolhe. `">=2.1"` e parecidos também funcionam |
| `aion remove python.numpy` | Retira o pacote |

Eles têm tabelas próprias no `aion.toml`, com as versões que o pip e o npm entendem:

```toml
```

- Os pacotes vão para `.venv` e `node_modules` no projeto, que os editores conhecem. Se uma dessas pastas já é sua, a AION a deixa como está e avisa.
- `python.lock` e `javascript.lock` têm as versões exatas de tudo. Guarde-os com o projeto. `aion run` e os outros comandos instalam por eles o que falta, e `aion fetch --update` procura versões mais novas.
- Rode o programa na pasta do projeto, ou em uma dentro dela, para que ele os encontre.
- O código de um pacote não roda enquanto ele é instalado. Se um pacote precisa disso, o pip ou o npm falha, ou o pacote não funciona: `--allow-build` permite isso só para ele.
- Se o projeto tem um `package.json`, o npm cuida dos pacotes dele, com `npm install`.

## C de um projeto

```toml
```

| Chave | O que tem |
| --- | --- |
| `sources` | Os arquivos C e assembly para compilar. `*` representa qualquer coisa no nome de um arquivo |
| `include` | Pastas onde `#include` procura |
| `libraries` | Bibliotecas instaladas no sistema. `m` também funciona no Windows, onde faz parte da biblioteca do C |

Um arquivo de nível baixo declara as funções em um bloco `extern "C"` sem `from` e [as chama](c-and-rust.md) como qualquer outra. Este programa tem todas as partes:

```aion file=src/main.aion
```

```toml file=aion.toml
```

```c file=native/twice.c
```

```output
```

O AION só compila um arquivo de novo se ele, um cabeçalho que ele usa ou o compilador mudou. C++ ainda não funciona.

## Rust de um projeto

```toml
```

Cada pasta tem um `Cargo.toml`. O AION a compila com o Cargo como uma biblioteca estática, seja qual for o `crate-type`, e com `--release` se o programa também for. As funções precisam de `#[unsafe(no_mangle)]` e `extern "C"`, como em [Chame Rust](c-and-rust.md#call-rust). Isso exige o Rust no seu computador e só funciona para programas com um sistema operacional.

> O Cargo pode executar qualquer código enquanto compila. Um pacote do Git que tenha Rust, ou que traga outro com Rust, só é compilado se o seu projeto disser que você confia nele:

```toml
```

Isso não é uma proteção isolada: um programa que usa um pacote executa todo o código dele com as suas permissões, seja qual for a linguagem.

## Apague o que foi gerado

Tudo o que um projeto gera vai para a pasta `build` dele. `aion clean` a apaga.
