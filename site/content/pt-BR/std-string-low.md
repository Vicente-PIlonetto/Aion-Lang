<!-- english: 7c9ee29e13ea -->

# std.string no nível baixo

Trabalha com texto: pesquisa, corta, junta e muda.

Neste nível, os textos vêm desta biblioteca. Importe-a com `import std.string` para usar o tipo `string` e as funções abaixo. Elas são as mesmas nos níveis [alto](std-string-high.md) e [médio](std-string-medium.md).

| Função | Dá | |
| --- | --- | --- |
| `string.length(text)` | `i64` | Quantos caracteres o texto tem |
| `string.find(text, part)` | `i64` | A posição do primeiro `part`, ou `-1` |
| `string.contains(text, part)` | `bool` | Se `part` está no texto |
| `string.starts_with(text, part)` | `bool` | Se o texto começa com `part` |
| `string.ends_with(text, part)` | `bool` | Se o texto termina com `part` |
| `string.slice(text, start, end)` | `string` | Os caracteres de `start` até `end`, sem o `end` |
| `string.split(text, separator)` | `list[string]` | As partes entre os separadores |
| `string.chars(text)` | `list[char]` | Cada caractere como um [`char`](strings.md). Também `text.chars()` |
| `string.join(parts, separator)` | `string` | As partes de uma lista como um só texto |
| `string.replace(text, old, new)` | `string` | O texto com cada `old` trocado por `new` |
| `string.trim(text)` | `string` | O texto sem os espaços e quebras de linha em volta |
| `string.upper(text)` | `string` | O texto em letras maiúsculas |
| `string.lower(text)` | `string` | O texto em letras minúsculas |
| `string.repeat(text, times)` | `string` | O texto repetido essa quantidade de vezes |
| `string.code(text)` | `i64` | O número do primeiro caractere em Unicode, ou `-1` |
| `string.from_code(code)` | `string` | O caractere com esse número, ou um texto vazio |
| `string.from_bytes(bytes)` | `string` | O texto que esses bytes são em UTF-8. Só este nível a tem |

Só `from_bytes` pode falhar, se os bytes não forem um texto.

## O que precisa do import

Neste nível, um arquivo só pode usar textos se tiver `import std.string`. Isso inclui o tipo `string`, guardar um texto em uma variável, juntar com `+`, comparar, e `{ }` dentro de um texto que não é mostrado na hora:

```isimud error
~ "Hello, " => "Olá, "
```

```output
```

Sem ele, um texto ainda pode ser escrito, lançado como um [erro](errors.md) e passado a uma função. `println` escreve as partes de um texto uma a uma, sem montar um texto na memória:

```isimud
~ "{n} times 2 is {n * 2}" => "{n} vezes 2 é {n * 2}"
```

```output
1 vezes 2 é 2
2 vezes 2 é 4
3 vezes 2 é 6
```

## Pesquise

```isimud
~ "bread, milk, eggs" => "pão, leite, ovos"
~ "milk" => "leite"
~ "tea" => "chá"
~ "eggs" => "ovos"
```

```output
16
5
-1
true
```

As posições contam caracteres a partir de zero, então `é` é um como qualquer outro.

## Corte e junte

```isimud
~ "bread, milk, eggs" => "pão, leite, ovos"
~ " and " => " e "
```

```output
pão, 
["pão", "leite", "ovos"]
pão e leite e ovos
```

`slice` deixa de fora o que está além do texto em vez de falhar. `split` com um separador vazio dá cada caractere.

## Mude

```isimud
```

```output
```

Um texto nunca muda: cada função devolve um novo. `replace` muda todos os lugares, e nada se `old` estiver vazio. `upper` e `lower` conhecem as letras de todos os alfabetos, inclusive com acentos. Algumas ficam como estão, como o `ß` alemão, cuja maiúscula são duas letras.

## A partir de bytes

```isimud
```

```output
```

`é` ocupa dois bytes, então os quatro primeiros não são um texto inteiro.
