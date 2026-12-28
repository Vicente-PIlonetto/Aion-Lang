<!-- english: b9bec53727a1 -->

# Variáveis

<!-- high -->

A primeira atribuição a um nome cria uma variável, e as seguintes a mudam:

<!-- medium -->

`var` declara uma variável que pode mudar, e `let`, uma que não pode:

<!-- low -->

`var` declara uma variável que pode mudar, e `let`, uma que não pode. As duas têm o tipo escrito:

<!-- high -->

```isimud
~ "{name} has {score} points" => "{name} tem {score} pontos"
```

```output
Ana tem 30 pontos
```

<!-- medium -->

```isimud
~ "Ana has {score} points" => "Ana tem {score} pontos"
```

```output
Ana tem 30 pontos
```

<!-- low -->

```isimud
~ "Ana has {score} points" => "Ana tem {score} pontos"
```

```output
Ana tem 30 pontos
```

<!-- medium low -->

Use `let`, a não ser que a variável precise mudar. Mudar uma é um erro:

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

## O tipo não muda

<!-- high -->

Uma variável mantém o tipo do primeiro valor. O Isimud é compilado, então um valor de outro tipo é um erro antes de o programa rodar:

<!-- medium -->

O tipo vem do primeiro valor e não muda. Um valor de outro tipo é um erro antes de o programa rodar:

<!-- low -->

Uma variável só aceita valores do seu tipo. Outro valor é um erro antes de o programa rodar:

<!-- high -->

```isimud error
~ "ten" => "dez"
```

```output
error: expected `int`, found `string`
 --> main.imud:2:9
  |
2 | score = "dez"
  |         ^^^^^
```

<!-- medium -->

```isimud error
~ "ten" => "dez"
```

```output
error: expected `int`, found `string`
 --> main.imud:5:13
  |
5 |     score = "dez"
  |             ^^^^^
```

<!-- low -->

```isimud error
~ "ten" => "dez"
```

```output
error: expected `i32`, found `string`
 --> main.imud:5:13
  |
5 |     score = "dez"
  |             ^^^^^
```

Omitir o tipo também é um erro:

<!-- low -->

```isimud error
```

```output
```

<!-- all -->

## Tipos

<!-- high -->

O compilador descobre o tipo pelo valor. Você também pode escrevê-lo:

<!-- medium -->

O compilador descobre o tipo pelo valor. Você também pode escrevê-lo, o que neste nível só é necessário para listas e mapas vazios:

<!-- low -->

Um número escrito no código assume o tipo da variável:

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

<!-- high medium -->

| Tipo | Guarda |
| --- | --- |
| `int`, `uint` | Números inteiros de 64 bits, com e sem sinal |
| `i8` a `i128`, `u8` a `u128` | Números inteiros de um tamanho definido |
| `f32` | Um número com fração, na metade da memória |
| `float` | Números com fração, de 64 bits |
| `bool` | `true` ou `false` |
| `char` | Um [caractere](strings.md), como em `'a'` |
| `string` | [Texto](strings.md) |

<!-- low -->

| Tipo | Guarda |
| --- | --- |
| `i8`, `i16`, `i32`, `i64`, `i128` | Números inteiros com essa quantidade de bits |
| `u8`, `u16`, `u32`, `u64`, `u128` | Números inteiros sem sinal |
| `f32`, `f64` | Números com fração |
| `bool` | `true` ou `false` |
| `char` | Um [caractere](strings.md), como em `'a'` |
| `string` | [Texto](strings.md), com `import std.string` |

<!-- all -->

Você pode criar os seus tipos com [structs](structs.md) e [enums](enums.md).

<!-- high -->

## Um valor em todos os caminhos

Uma variável pode ser usada quando todos os caminhos até aquela linha lhe deram um valor. Depois de um `if` com `else`, não importa qual bloco foi executado:

```isimud
~ "take a coat" => "leve um casaco"
~ "enjoy the sun" => "aproveite o sol"
```

```output
leve um casaco
```

Sem o `else`, há um caminho sem valor, e o compilador avisa:

```isimud error
~ "take a coat" => "leve um casaco"
```

```output
```

O mesmo vale para uma variável criada dentro de um laço, pois ele pode não rodar nenhuma vez.

<!-- medium low -->

## Onde uma variável vive

Uma variável vive até o fim do bloco que a declara. Para usar um valor depois de um `if`, declare a variável antes dele:

<!-- medium -->

```isimud
~ "Heat for {hours} hours" => "Aquecer por {hours} horas"
```

```output
Aquecer por 3 horas
```

<!-- low -->

```isimud
~ "Heat for {hours} hours" => "Aquecer por {hours} horas"
```

```output
Aquecer por 3 horas
```

<!-- all -->

## Fora das funções

<!-- high -->

Uma variável que recebe seu valor fora das funções está disponível para todas as funções do arquivo. Elas podem lê-la e mudar o que há dentro dela. Para lhe dar outro valor, uma função diz `global` antes; sem isso, o nome é uma variável própria da função, que acaba com ela:

```isimud
```

```output
```

<!-- medium -->

Um `let` ou `var` fora das funções está disponível para todas as funções do arquivo e dura tanto quanto o programa. Um que fica dentro de uma função acaba com ela, e pode ter o mesmo nome:

```isimud
```

```output
```

<!-- low -->

Um `let` ou `var` fora das funções está disponível para todas as funções do arquivo. Seu valor precisa ser conhecido durante a compilação, e usar um `var` exige `unsafe`, como explica a página [Ponteiros](pointers.md#variables-outside-functions):

```isimud
```

```output
```

<!-- high medium -->

Os valores são definidos de cima para baixo, antes de serem usados. Uma chamada que usaria um deles cedo demais é um erro. Outros arquivos não veem essas variáveis, mas podem chamar funções que as usam.

<!-- all -->

## Dentro das funções

<!-- high -->

Funções não veem as variáveis de outras funções. Passe o que elas precisam como [parâmetros](functions.md).

Para declarar variáveis que não podem mudar, use o [nível médio ou baixo](levels.md).

<!-- medium low -->

Funções não veem as variáveis de outras funções. Passe o que elas precisam como [parâmetros](functions.md).
