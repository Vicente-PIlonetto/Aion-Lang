<!-- english: eedd84a216d3 -->

# Textos

<!-- high -->

Uma string é um texto em UTF-8, entre aspas duplas. Coloque qualquer expressão entre `{` e `}` para escrever o valor dela no texto.

<!-- medium low -->

Uma string é um texto em UTF-8, entre aspas duplas. Coloque qualquer expressão entre `{` e `}` para escrever o valor dela no texto. Para mostrar um texto, o arquivo não precisa de mais nada. Para qualquer outro uso, como uma variável que guarda um texto, ele precisa de `import std.string`.

<!-- high -->

```isimud
~ "Hello, {name}! Next year is {year + 1}." => "Olá, {name}! O próximo ano é {year + 1}."
```

```output
Olá, Ana! O próximo ano é 2027.
```

<!-- medium -->

```isimud
~ "Hello, {name}! Next year is {year + 1}." => "Olá, {name}! O próximo ano é {year + 1}."
```

```output
Olá, Ana! O próximo ano é 2027.
```

<!-- low -->

```isimud
~ "Hello, {name}! Next year is {year + 1}." => "Olá, {name}! O próximo ano é {year + 1}."
```

```output
Olá, Ana! O próximo ano é 2027.
```

<!-- medium low -->

Sem o import, o compilador diz o que falta:

<!-- medium -->

```isimud error
```

```output
```

<!-- low -->

```isimud error
```

```output
```

<!-- all -->

## Junte e compare

`+` junta dois textos, `+=` acrescenta ao fim de um, e `==` e `!=` os comparam:

<!-- high -->

```isimud
```

```output
```

<!-- medium -->

```isimud
```

```output
```

<!-- low -->

```isimud
```

```output
```

<!-- all -->

Só textos podem ser juntados a textos. Transforme outros valores em texto com `string(...)`, ou coloque-os entre chaves:

<!-- high -->

```isimud
```

```output
```

<!-- medium -->

```isimud
```

```output
```

<!-- low -->

```isimud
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

```isimud
~ "A brace: \{ and a crab: \u{1F980}" => "Uma chave: \{ e um caranguejo: \u{1F980}"
```

```output
Uma chave: { e um caranguejo: 🦀
```

<!-- medium -->

```isimud
~ "A brace: \{ and a crab: \u{1F980}" => "Uma chave: \{ e um caranguejo: \u{1F980}"
```

```output
Uma chave: { e um caranguejo: 🦀
```

<!-- low -->

```isimud
~ "A brace: \{ and a crab: \u{1F980}" => "Uma chave: \{ e um caranguejo: \u{1F980}"
```

```output
Uma chave: { e um caranguejo: 🦀
```

<!-- all -->

<!-- medium low -->

## Um único caractere

Um `char` é um caractere Unicode, entre aspas simples. Ele ocupa 4 bytes e nenhuma memória própria, por isso é mais leve que um texto com um caractere. `text.chars()` dá os de um texto, enquanto `for c in text` dá uma string para cada um:

<!-- medium -->

```isimud
```

```output
```

`int(c)` é o número do caractere em Unicode, e `char(n)` é o caractere com esse número, que para o programa se não houver nenhum. Por isso `int('5')` é 53, enquanto `int("5")` é 5.

<!-- low -->

```isimud
```

```output
```

`c as u32` é o número do caractere em Unicode, e `n as char` é o caractere com esse número, que para o programa se não houver nenhum.

<!-- medium low -->

Valores `char` podem ser comparados, ser as chaves de um [mapa](maps.md) e os casos de um `match`. Os escapes acima também valem neles, como em `'\n'`, e uma chave `{` não precisa de nenhum.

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

```isimud
```

```output
```

<!-- medium -->

```isimud
```

```output
```

<!-- low -->

```isimud
```

```output
```
