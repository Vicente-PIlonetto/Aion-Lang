<!-- english: 0d88d0be4f30 -->

# Níveis

O Isimud pode ser escrito de três jeitos. A primeira linha de um arquivo escolhe um:

| Primeira linha | Blocos | Variáveis |
| --- | --- | --- |
| `levelDefine: high`, ou nada | Recuo, como em Python | Criadas ao receber um valor |
| `levelDefine: medium` | Chaves | Declaradas com `let` ou `var` |
| `levelDefine: low` | Chaves | Declaradas, sempre com o tipo |

`levelDefine: <low>`, `level_define: low`, `LevelDefine: low` e `defineLevel: low` significam o mesmo. Só comentários podem vir antes dessa linha.

O nível muda como um arquivo é escrito, como ele divide e como conta a partir do fim de uma lista. As verificações são as mesmas, então nenhuma escolha custa segurança.

## Escolha um para aprender

Cada nível tem as próprias lições, com todos os exemplos escritos para ele. Você só precisa de um para começar, e pode trocar no topo de qualquer lição:

| Nível | Escolha se você | Lições | Em resumo |
| --- | --- | --- | --- |
| Alto | Está começando a programar, ou gosta de Python | [Começar](first-program-high.md) | [Sintaxe](syntax-high.md) |
| Médio | Quer dizer o que pode mudar e ver onde cada bloco termina | [Começar](first-program-medium.md) | [Sintaxe](syntax-medium.md) |
| Baixo | Conhece Rust ou C, ou precisa do tamanho de cada valor | [Começar](first-program-low.md) | [Sintaxe](syntax-low.md) |

## O mesmo programa três vezes

Alto, para programas rápidos de escrever e de ler:

```isimud
```

```output
```

Médio, para quando você quer dizer o que pode mudar:

```isimud
```

```output
```

Baixo, para código em que o tamanho de cada valor importa:

```isimud
```

```output
```

O nível baixo também tem [ponteiros](pointers.md) e [arrays de tamanho fixo](arrays.md). Com [`std.memory`](std-memory-low.md), um programa pega memória e a devolve por conta própria, ou deixa isso com os [donos](owners.md). Ele também pode chamar [C e Rust](c-and-rust.md) e funcionar [sem um sistema operacional](kernels.md).

## Use os níveis juntos

Arquivos de níveis diferentes podem [importar](modules.md) uns aos outros. Escreva a maior parte de um programa no nível alto e passe para outro só as partes que precisam:

```isimud file=main.imud
```

```isimud file=colors.imud
```

```output
```

[`isimud convert`](command-line.md#change-the-level-of-a-file) escreve um arquivo em outro nível por você.

## O que muda

| | Alto | Médio e baixo |
| --- | --- | --- |
| Bloco | `if a:` e linhas com recuo | `if a { }` |
| Senão, se | `elif b:` | `else if b { }` |
| Bloco vazio | `pass` | `{ }` |
| Caso de um `match` | `Circle(r): return r` | `Circle(r) => return r` |
| Textos | Sempre disponíveis | Precisam de [`import std.string`](std-string-medium.md), menos para mostrar um texto |
| Informar um erro | `raise "text"` | `throw "text"`, em uma função com `throws` |
| Tratar um erro | `try:`, `except error:` e `finally:` | `try { } catch error { } finally { }` |
| E, ou, não | `and`, `or`, `not` | `&&`, `\|\|`, `!` |
| Comentário | `#` | `//` e `/* */` |
| `7 / 2` | `3.5` | `3` |
| `-7 / 2` | `-3.5` | `-3`, cortado |
| `-7 // 2` | `-4`, arredondado para baixo | `//` começa um comentário |
| `-7 % 2` | `1` | `-1` |
| `items[-1]` | O último elemento | Para o programa |
| Tipos comuns de números | `int`, `float` | Os mesmos no médio. O baixo só tem nomes com tamanho, como `i32` e `f64` |
| Converter um número | `u8(x)` | O mesmo no médio, `x as u8` no baixo |
| Número em um texto | `int(text)` | O mesmo no médio, `text.parse::<i32>()` no baixo |
| Variável nova | `x = 1`, `x: u8 = 1` | `var x = 1`, `let x = 1` |
| Início do programa | Instruções fora de funções, ou `main` | `main` |
| Parâmetros | Podem mudar, e podem omitir o tipo | Não podem mudar, e precisam de um tipo |
| Tipo do resultado | Descoberto pelo primeiro `return`, ou escrito no fim, como em `fn half(n: int) -> int:` | Escrito antes do nome, como em `fn int half(n: int)` |

`!` tem prioridade sobre uma comparação, e `not` não tem: `not a == b` significa `not (a == b)`.

Em arquivos de nível médio e baixo, uma variável vive até o fim do bloco que a declara. Em arquivos de nível alto, ela também pode ser usada [depois de um `if`](variables.md) em que todos os caminhos lhe dão um valor.

## Palavras reservadas em português e espanhol

`import language.portuguese` ou `import language.spanish` dá a um arquivo as palavras reservadas nesse idioma, em qualquer nível. A linha vem antes do resto do código:

```isimud
```

```output
```

As palavras em inglês continuam funcionando ali. Elas não têm acentos. Se você escrever um, como em `senão`, também funciona, e [`isimud fmt`](command-line.md) o tira. Os nomes dos tipos e da biblioteca continuam os mesmos. Os erros do compilador ficam na língua do arquivo.

| Inglês | Português | Espanhol |
| --- | --- | --- |
| `abstract` | `abstrata` | `abstracta` |
| `and` | `e` | `y` |
| `as` | `como` | `como` |
| `async` | `assincrona` | `asincrona` |
| `await` | `espere` | `espera` |
| `break` | `pare` | `rompe` |
| `catch` | `capture` | `captura` |
| `class` | `classe` | `clase` |
| `const` | `constante` | `constante` |
| `continue` | `continue` | `continua` |
| `defer` | `adie` | `aplaza` |
| `elif` | `senao se` | `sino si` |
| `else` | `senao` | `sino` |
| `enum` | `enumeracao` | `enumeracion` |
| `except` | `capture` | `captura` |
| `extern` | `externa` | `externa` |
| `false` | `falso` | `falso` |
| `finally` | `finalmente` | `finalmente` |
| `fn` | `fn` | `fn` |
| `for` | `para` | `para` |
| `if` | `se` | `si` |
| `import` | `importe` | `importa` |
| `in` | `em` | `en` |
| `interface` | `interface` | `interfaz` |
| `let` | `seja` | `sea` |
| `loop` | `repita` | `repite` |
| `match` | `escolha` | `segun` |
| `namespace` | `espaco` | `espacio` |
| `not` | `nao` | `no` |
| `null` | `nulo` | `nulo` |
| `or` | `ou` | `o` |
| `pass` | `passe` | `pasa` |
| `private` | `privado` | `privado` |
| `protected` | `protegido` | `protegido` |
| `public` | `publico` | `publico` |
| `raise` | `lance` | `lanza` |
| `return` | `retorne` | `devuelve` |
| `struct` | `estrutura` | `estructura` |
| `throw` | `lance` | `lanza` |
| `throws` | `lanca` | `arroja` |
| `true` | `verdadeiro` | `verdadero` |
| `try` | `tente` | `intenta` |
| `unsafe` | `inseguro` | `inseguro` |
| `var` | `variavel` | `variable` |
| `while` | `enquanto` | `mientras` |

As palavras para `and`, `or` e `not` valem só em arquivos de nível alto, onde uma variável não pode se chamar `e` em português, nem `y` ou `o` em espanhol. Campos podem: `point.y` funciona.
