<!-- english: 7b538be3ee43 -->

# Bibliotecas de outras linguagens

Um programa em AION pode usar o que já foi escrito para Python, JavaScript, TypeScript, C e Rust. Esta página mostra como escolher, instalar e usar. Cada linguagem tem uma página com todos os detalhes.

| Linguagem | No programa | Do que precisa | Uma chamada leva cerca de |
| --- | --- | --- | --- |
| [Python](std-python-high.md) | `import python.numpy as np` | Python 3.8 ou mais novo, também onde o programa roda | 10 milionésimos de segundo |
| [JavaScript e TypeScript](std-javascript-high.md) | `import javascript.lodash` | Node 20 ou mais novo, também onde o programa roda. Para TypeScript, 22.18 | 10 milionésimos de segundo |
| [C](c-and-rust.md) | `extern "C"`, ou o arquivo que `aion bind` escreve | Nada onde o programa roda, se a biblioteca fizer parte dele | O mesmo que uma função da AION |
| [Rust](packages.md#rust-of-a-project) | `extern "C"` | Cargo, para compilar | O mesmo que uma função da AION |

Python e JavaScript funcionam em todos os níveis. C e Rust são chamados por arquivos de nível baixo, que os outros importam.

## Qual usar

1. Veja primeiro a [biblioteca padrão](libraries-high.md) e os [pacotes da AION](packages.md). Eles não precisam de mais nada.
2. Para dados, ciência e inteligência artificial, o Python é o que mais tem. Para a web e textos, o JavaScript tem bastante.
3. Para o que é chamado milhões de vezes, ou para programas que as pessoas rodam sem instalar mais nada, use C ou Rust.

## Python

Em um [projeto](command-line.md#projects), `aion add` instala um pacote com o pip e o anota no `aion.toml`:

```bash
aion add python.numpy
```

Depois importe. Este programa usa um módulo que vem com o Python e um arquivo próprio, na pasta em que ele roda:

```aion file=main.aion
```

```python file=text_tools.py
```

```output
7.5 A.L
```

O que o Python dá fica lá até que um tipo o peça, como `mean: float` faz. Há mais em [std.python](std-python-high.md).

## JavaScript e TypeScript

`aion add` também instala pacotes do npm:

```bash
aion add javascript.lodash
```

Este programa usa o que vem com o JavaScript e um arquivo em TypeScript. Um argumento com nome vira o objeto de opções que as funções de lá recebem:

```aion file=main.aion
```

```ts file=prices.ts
```

```output
$51.00
```

Para algo que demora, como um pedido na rede, `await` espera pelo resultado: `page = await fetch(address)`. Há mais em [std.javascript](std-javascript-high.md).

## C e Rust

`aion bind` lê o cabeçalho de uma biblioteca em C e escreve as funções dela em AION. Para uma que está instalada no sistema:

```bash
aion bind /usr/include/sqlite3.h --from sqlite3 -o sqlite3.aion
```

Seus próprios arquivos em C e Rust vão no [`aion.toml`](packages.md#c-of-a-project), e são compilados com o programa. [C e Rust](c-and-rust.md) mostra os dois.

## Várias em um programa

Um valor vai de uma linguagem para outra passando por um tipo da AION. O compilador não deixa entregar um valor do Python direto ao JavaScript:

```aion
```

```output
{"people":2,"median":27.5}
```

## Como instalar

| O quê | Comando | Onde fica anotado |
| --- | --- | --- |
| Um pacote da AION | `aion add https://github.com/user/shapes` | `aion.toml` e `aion.lock` |
| Um pacote do Python | `aion add python.numpy` | `aion.toml` e `python.lock` |
| Um pacote do JavaScript | `aion add javascript.lodash` | `aion.toml` e `javascript.lock` |

Guarde esses arquivos com o projeto, para que os outros recebam as mesmas versões com `aion fetch`, ou ao rodá-lo. [Pacotes](packages.md#packages-of-python-and-javascript) tem os detalhes. Sem um projeto, instale como sempre, com `pip install` em um ambiente ativo, ou com `npm install`. Um pacote roda com todos os direitos do seu programa, seja qual for a linguagem, então só instale os que você confia.

## Deixe rápido

Python e JavaScript rodam em processos próprios. Cada uso de um valor deles é uma mensagem, e o que importa é quantas são, não quanto cada uma leva: um milhão de números leva alguns centésimos de segundo em uma só chamada.

- Entregue uma lista inteira a uma função, como `fsum` abaixo, em vez de chamar uma para cada elemento.
- Dê um tipo ao que volta antes de percorrê-lo. Daí em diante ele é da AION.

```aion
```

```output
6.0
14.0
```

## Se algo der errado

| O que aparece | O que fazer |
| --- | --- |
| `no Python 3.8 or newer was found` | Instale-o, ou ponha o caminho dele em `AION_PYTHON` |
| `no Node 20 or newer was found` | Instale-o, ou ponha o caminho dele em `AION_NODE` |
| `ModuleNotFoundError`, ou `no module ... was found` | Instale o pacote com `aion add`, e rode o programa na pasta do projeto |
| `não recebe um valor do tipo` | Passe números, textos, listas ou mapas, como os campos de um struct um a um |
| `o Python pode falhar aqui`, ou `o JavaScript pode falhar aqui` | Nos níveis médio e baixo, escreva `throws` na função, ou use `try` |
