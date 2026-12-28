<!-- english: 7b538be3ee43 -->

# Bibliotecas de outras linguagens

Um programa em Isimud pode usar o que já foi escrito para Python, JavaScript, TypeScript, C e Rust. Esta página mostra como escolher, instalar e usar. Cada linguagem tem uma página com todos os detalhes.

| Linguagem | No programa | Do que precisa | Uma chamada leva cerca de |
| --- | --- | --- | --- |
| [Python](std-python-high.md) | `import python.numpy as np` | Python 3.8 ou mais novo, também onde o programa roda | 10 milionésimos de segundo |
| [JavaScript e TypeScript](std-javascript-high.md) | `import javascript.lodash` | Node 20 ou mais novo, também onde o programa roda. Para TypeScript, 22.18 | 10 milionésimos de segundo |
| [C](c-and-rust.md) | `extern "C"`, ou o arquivo que `isimud bind` escreve | Nada onde o programa roda, se a biblioteca fizer parte dele | O mesmo que uma função da Isimud |
| [Rust](packages.md#rust-of-a-project) | `extern "C"` | Cargo, para compilar | O mesmo que uma função da Isimud |

Python e JavaScript funcionam em todos os níveis. C e Rust são chamados por arquivos de nível baixo, que os outros importam.

## Qual usar

1. Veja primeiro a [biblioteca padrão](libraries-high.md) e os [pacotes da Isimud](packages.md). Eles não precisam de mais nada.
2. Para dados, ciência e inteligência artificial, o Python é o que mais tem. Para a web e textos, o JavaScript tem bastante.
3. Para o que é chamado milhões de vezes, ou para programas que as pessoas rodam sem instalar mais nada, use C ou Rust.

## Python

Em um [projeto](command-line.md#projects), `isimud add` instala um pacote com o pip e o anota no `isimud.toml`:

```bash
isimud add python.numpy
```

Depois importe. Este programa usa um módulo que vem com o Python e um arquivo próprio, na pasta em que ele roda:

```isimud file=main.imud
```

```python file=text_tools.py
```

```output
7.5 A.L
```

O que o Python dá fica lá até que um tipo o peça, como `mean: float` faz. Há mais em [std.python](std-python-high.md).

## JavaScript e TypeScript

`isimud add` também instala pacotes do npm:

```bash
isimud add javascript.lodash
```

Este programa usa o que vem com o JavaScript e um arquivo em TypeScript. Um argumento com nome vira o objeto de opções que as funções de lá recebem:

```isimud file=main.imud
```

```ts file=prices.ts
```

```output
$51.00
```

Para algo que demora, como um pedido na rede, `await` espera pelo resultado: `page = await fetch(address)`. Há mais em [std.javascript](std-javascript-high.md).

## C e Rust

`isimud bind` lê o cabeçalho de uma biblioteca em C e escreve as funções dela em Isimud. Para uma que está instalada no sistema:

```bash
isimud bind /usr/include/sqlite3.h --from sqlite3 -o sqlite3.imud
```

Seus próprios arquivos em C e Rust vão no [`isimud.toml`](packages.md#c-of-a-project), e são compilados com o programa. [C e Rust](c-and-rust.md) mostra os dois.

## Várias em um programa

Um valor vai de uma linguagem para outra passando por um tipo da Isimud. O compilador não deixa entregar um valor do Python direto ao JavaScript:

```isimud
```

```output
{"people":2,"median":27.5}
```

## Como instalar

| O quê | Comando | Onde fica anotado |
| --- | --- | --- |
| Um pacote da Isimud | `isimud add https://github.com/user/shapes` | `isimud.toml` e `isimud.lock` |
| Um pacote do Python | `isimud add python.numpy` | `isimud.toml` e `python.lock` |
| Um pacote do JavaScript | `isimud add javascript.lodash` | `isimud.toml` e `javascript.lock` |

Guarde esses arquivos com o projeto, para que os outros recebam as mesmas versões com `isimud fetch`, ou ao rodá-lo. [Pacotes](packages.md#packages-of-python-and-javascript) tem os detalhes. Sem um projeto, instale como sempre, com `pip install` em um ambiente ativo, ou com `npm install`. Um pacote roda com todos os direitos do seu programa, seja qual for a linguagem, então só instale os que você confia.

## Deixe rápido

Python e JavaScript rodam em processos próprios. Cada uso de um valor deles é uma mensagem, e o que importa é quantas são, não quanto cada uma leva: um milhão de números leva alguns centésimos de segundo em uma só chamada.

- Entregue uma lista inteira a uma função, como `fsum` abaixo, em vez de chamar uma para cada elemento.
- Dê um tipo ao que volta antes de percorrê-lo. Daí em diante ele é da Isimud.

```isimud
```

```output
6.0
14.0
```

## Se algo der errado

| O que aparece | O que fazer |
| --- | --- |
| `no Python 3.8 or newer was found` | Instale-o, ou ponha o caminho dele em `ISIMUD_PYTHON` |
| `no Node 20 or newer was found` | Instale-o, ou ponha o caminho dele em `ISIMUD_NODE` |
| `ModuleNotFoundError`, ou `no module ... was found` | Instale o pacote com `isimud add`, e rode o programa na pasta do projeto |
| `não recebe um valor do tipo` | Passe números, textos, listas ou mapas, como os campos de um struct um a um |
| `o Python pode falhar aqui`, ou `o JavaScript pode falhar aqui` | Nos níveis médio e baixo, escreva `throws` na função, ou use `try` |
