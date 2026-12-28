<!-- english: 232d2df1f9b7 -->

# Mapas

Um mapa guarda um valor para cada chave, para que você possa encontrá-lo depois:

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

Guardar um valor em uma chave nova a adiciona. Se a chave já existe, o valor novo substitui o antigo. Um mapa lembra a ordem em que as chaves foram adicionadas.

<!-- medium low -->

O import está ali porque as chaves são [textos](strings.md). Um mapa com outras chaves não precisa dele.

<!-- all -->

## Chaves que podem faltar

Ler uma chave que o mapa não tem para o programa:

<!-- high -->

```isimud panic
```

```output
```

<!-- medium -->

```isimud panic
```

```output
```

<!-- low -->

```isimud panic
```

```output
```

<!-- all -->

Use `get` para dar outro valor nesse caso, ou pergunte antes com `contains`:

<!-- high -->

```isimud
~ "Bia is not there" => "Bia não está"
```

```output
0
Bia não está
```

<!-- medium -->

```isimud
~ "There is no room 205" => "Não há sala 205"
```

```output
0
Não há sala 205
```

<!-- low -->

```isimud
~ "There is no room 205" => "Não há sala 205"
```

```output
0
Não há sala 205
```

<!-- all -->

`get` deixa a contagem curta:

<!-- high -->

```isimud
~ "tea" => "chá"
~ "cake" => "bolo"
```

```output
{"chá": 2, "bolo": 1}
```

<!-- medium -->

```isimud
~ "tea" => "chá"
~ "cake" => "bolo"
```

```output
{"chá": 2, "bolo": 1}
```

<!-- low -->

```isimud
~ "tea" => "chá"
~ "cake" => "bolo"
```

```output
{"chá": 2, "bolo": 1}
```

<!-- all -->

## Percorra um mapa

`for` dá cada chave:

<!-- high -->

```isimud
~ "tea" => "chá"
~ "cake" => "bolo"
~ "{item} costs {prices[item]}" => "{item} custa {prices[item]}"
```

```output
chá custa 3.5
bolo custa 8.0
```

<!-- medium -->

```isimud
~ "tea" => "chá"
~ "cake" => "bolo"
~ "{item} costs {prices[item]}" => "{item} custa {prices[item]}"
```

```output
chá custa 3.5
bolo custa 8.0
```

<!-- low -->

```isimud
~ "tea" => "chá"
~ "cake" => "bolo"
~ "{item} costs {prices[item]}" => "{item} custa {prices[item]}"
```

```output
chá custa 3.5
bolo custa 8.0
```

<!-- all -->

Ele percorre as chaves que o mapa tinha no início, mesmo que o mapa mude no caminho.

## O que os mapas fazem

| Chamada | O que faz |
| --- | --- |
| `map.contains(key)` | Diz se o mapa tem a chave |
| `map.get(key, other)` | Dá o valor da chave, ou `other` se o mapa não a tiver |
| `map.remove(key)` | Remove a chave e o valor dela. Se a chave não estiver lá, o programa para |
| `map.clear()` | Remove tudo |
| `map.keys()` | Dá uma [lista](lists.md) das chaves |
| `map.values()` | Dá uma lista dos valores |
| `len(map)` | Diz quantas chaves há |

`==` diz se dois mapas têm as mesmas chaves com os mesmos valores, em qualquer ordem.

## Tipos

O tipo de um mapa indica o tipo das chaves e o dos valores. As chaves podem ser inteiros, `bool`, `string` ou tuplas deles, como em `grid[(x, y)]`. Os valores podem ter qualquer tipo, inclusive listas e outros mapas:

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

<!-- high -->

Um mapa vazio precisa do tipo escrito, exceto quando uma linha posterior, como `count[word] = 1`, o indica.

<!-- medium -->

Um mapa vazio precisa do tipo escrito.

<!-- medium low -->

Escreva um mapa entre parênteses quando ele vier logo depois de `if`, `while`, `match` ou `in`, onde uma `{` começa o bloco.

<!-- all -->

## Cópias

Como uma lista, um mapa é copiado quando você o atribui ou o passa adiante, então mudar um não muda o outro:

<!-- high -->

```isimud
~ "one" => "um"
~ "two" => "dois"
```

```output
{1: "um"}
{1: "um", 2: "dois"}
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

A cópia só é feita quando um deles muda.
