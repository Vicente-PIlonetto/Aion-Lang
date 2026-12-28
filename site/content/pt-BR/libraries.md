<!-- english: ef76b619651f -->

# Bibliotecas

Uma biblioteca é um conjunto de funções que um programa pode importar. A biblioteca padrão vem com o compilador, então não há nada para instalar. Os módulos dela começam com `std`:

| Módulo | Para |
| --- | --- |
| [`std.db`](std-db.md) | Bancos de dados |
| [`std.env`](std-env.md) | Com o que o programa foi iniciado, e variáveis do sistema |
| [`std.http`](std-http.md) | Fazer pedidos a servidores da web |
| [`std.io`](std-io.md) | O teclado, arquivos e pastas |
| [`std.javascript`](std-javascript.md) | Usar módulos do JavaScript e do TypeScript |
| [`std.math`](std-math.md) | Raízes, ângulos, logaritmos e números inteiros |
| [`std.net`](std-net.md) | Conexões com outros programas |
| [`std.os`](std-os.md) | O computador, seu sistema, permissões e links |
| [`std.os.linux`](std-os-linux.md) | O que só o Linux tem |
| [`std.os.windows`](std-os-windows.md) | O que só o Windows tem |
| [`std.path`](std-path.md) | Os caminhos de arquivos |
| [`std.process`](std-process.md) | Iniciar outros programas |
| [`std.python`](std-python.md) | Usar módulos do Python |
| [`std.random`](std-random.md) | Números e escolhas aleatórias |
| [`std.string`](std-string.md) | Texto |
| [`std.time`](std-time.md) | O relógio e datas |
| [`std.vytra`](std-vytra.md) | Programas com janelas |

<!-- low -->

Só este nível tem [`std.memory`](std-memory-low.md), para pegar memória e devolvê-la.

<!-- medium low -->

Neste nível, textos precisam de `import std.string`.

<!-- all -->

Mais módulos virão. Bibliotecas escritas por outras pessoas vêm como [pacotes](packages.md), e um programa pode ser dividido em [módulos](modules.md) próprios. As de [outras linguagens](other-languages.md) também funcionam.

## Use uma biblioteca

<!-- high -->

`import` deixa um módulo disponível pela última parte do nome dele:

```isimud
~ "Hello, Isimud!" => "Olá, Isimud!"
```

```output
Olá, Isimud!
```

Cite as funções para usá-las sem o módulo:

```isimud
~ "Hello!" => "Olá!"
```

```output
Olá!
```

<!-- medium -->

`import` deixa um módulo disponível pela última parte do nome dele:

```isimud
~ "Hello, Isimud!" => "Olá, Isimud!"
```

```output
Olá, Isimud!
```

Cite as funções para usá-las sem o módulo:

```isimud
~ "Hello!" => "Olá!"
```

```output
Olá!
```

<!-- low -->

`import` deixa um módulo disponível pela última parte do nome dele:

```isimud
~ "Hello, Isimud!" => "Olá, Isimud!"
```

```output
Olá, Isimud!
```

Cite as funções para usá-las sem o módulo:

```isimud
~ "Hello!" => "Olá!"
```

```output
Olá!
```

<!-- all -->

Um arquivo pode usar uma biblioteca em qualquer nível, seja qual for o nível da própria biblioteca.

## Sempre disponíveis

Estas não precisam de import:

| | |
| --- | --- |
| `println(value)` | Escreve um valor e termina a linha. `println()` só a termina |
| `print(value)` | Escreve um valor e deixa a linha aberta |
| `len(list)` | Quantos elementos uma [lista](lists.md) tem, ou chaves um [mapa](maps.md) |
| `list.append(value)` | Adiciona um elemento ao fim de uma lista |
| `list.insert`, `pop`, `remove`, `clear`, `sort`, `reverse`, `contains`, `find` | [Mudam e pesquisam uma lista](lists.md) |
| `map.contains`, `get`, `remove`, `clear`, `keys`, `values` | [Consultam e mudam um mapa](maps.md) |
| `string(value)` | O [texto](strings.md) de um valor |
| `int(value)`, `u8(value)`, `float(value)` e os outros [tipos de número](numbers.md) | Convertem um número, ou um texto que contém um |
