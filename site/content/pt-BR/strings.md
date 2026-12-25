<!-- english: fa6c92d743ee -->

# Textos

<!-- high -->

Uma string é um texto em UTF-8, entre aspas duplas. Coloque qualquer expressão entre `{` e `}` para escrever o valor dela no texto.

<!-- medium low -->

Uma string é um texto em UTF-8, entre aspas duplas. Coloque qualquer expressão entre `{` e `}` para escrever o valor dela no texto. Para mostrar um texto, o arquivo não precisa de mais nada. Para qualquer outro uso, como uma variável que guarda um texto, ele precisa de `import std.string`.

<!-- high -->

```aion
~ "Hello, {name}! Next year is {year + 1}." => "Olá, {name}! O próximo ano é {year + 1}."
```

```output
Olá, Ana! O próximo ano é 2027.
```

<!-- medium -->

```aion
~ "Hello, {name}! Next year is {year + 1}." => "Olá, {name}! O próximo ano é {year + 1}."
```

```output
Olá, Ana! O próximo ano é 2027.
```

<!-- low -->

```aion
~ "Hello, {name}! Next year is {year + 1}." => "Olá, {name}! O próximo ano é {year + 1}."
```

```output
Olá, Ana! O próximo ano é 2027.
```

<!-- medium low -->

Sem o import, o compilador diz o que falta:

<!-- medium -->

```aion error
```

```output
```

<!-- low -->

```aion error
```

```output
```

<!-- all -->

## Junte e compare

`+` junta dois textos, `+=` acrescenta ao fim de um, e `==` e `!=` os comparam:

<!-- high -->

```aion
```

```output
```

<!-- medium -->

```aion
```

```output
```

<!-- low -->

```aion
```

```output
```

<!-- all -->

Só textos podem ser juntados a textos. Transforme outros valores em texto com `string(...)`, ou coloque-os entre chaves:

<!-- high -->

```aion
```

```output
```

<!-- medium -->

```aion
```

```output
```

<!-- low -->

```aion
```

```output
```

<!-- all -->

## Caracteres especiais

| Escrito | Significa |
| --- | --- |
| `\n`, `\r`, `\t` | Quebra de linha, retorno de carro, tabulação |
| `\"`, `\\` | Aspas, barra invertida |
| `\{`, `\}` | Uma chave que não começa nem termina um valor |
| `\0` | O caractere de código zero |
| `\u{1F980}` | Qualquer caractere Unicode, pelo código |

<!-- high -->

```aion
~ "A brace: \{ and a crab: \u{1F980}" => "Uma chave: \{ e um caranguejo: \u{1F980}"
```

```output
Uma chave: { e um caranguejo: 🦀
```

<!-- medium -->

```aion
~ "A brace: \{ and a crab: \u{1F980}" => "Uma chave: \{ e um caranguejo: \u{1F980}"
```

```output
Uma chave: { e um caranguejo: 🦀
```

<!-- low -->

```aion
~ "A brace: \{ and a crab: \u{1F980}" => "Uma chave: \{ e um caranguejo: \u{1F980}"
```

```output
Uma chave: { e um caranguejo: 🦀
```

<!-- all -->

## Memória

Você não precisa liberar textos. Variáveis com o mesmo texto o compartilham, e ele é liberado quando a última deixa de usá-lo. Não há coletor de lixo.

Do ponto de vista do seu programa, um texto nunca muda no lugar. Depois de `b = a`, acrescentar algo a `b` deixa `a` como estava.

## Pesquise, corte e mude

<!-- high -->

[`std.string`](std-string.md) tem funções para isso:

<!-- medium low -->

[`std.string`](std-string.md) também tem funções para isso:

<!-- high -->

```aion
```

```output
```

<!-- medium -->

```aion
```

```output
```

<!-- low -->

```aion
```

```output
```
