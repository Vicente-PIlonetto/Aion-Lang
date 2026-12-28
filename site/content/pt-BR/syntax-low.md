<!-- english: d056b77aede8 -->

# Sintaxe do nível baixo

Para código em que o tipo de cada valor importa, como código de sistemas. É próximo de Rust e C, e igual ao nível [médio](syntax-medium.md), exceto que toda variável tem o tipo escrito e que os números dizem seu tamanho e se convertem como em Rust. Ele também tem o que os outros níveis não têm: [ponteiros](pointers.md), [arrays e views](arrays.md), [funções de C](c-and-rust.md) e [programas sem um sistema operacional](kernels.md).

## Um programa inteiro

```isimud
~ "The final grade is {final_grade}" => "A nota final é {final_grade}"
```

```output
A nota final é 8.0
```

- Tudo fica dentro de funções, e o programa começa em `main`.
- `let` declara uma variável que não muda, e `var`, uma que pode mudar. As duas precisam de um tipo.
- Parâmetros precisam de um tipo e não levam `let`. Eles não podem mudar.
- O tipo de um resultado vem antes do nome da função, como em C. Sem ele, a função não devolve nada.
- Outros arquivos só podem usar o que é `public`. Escrever `private` é opcional.
- `println` escreve um valor e termina a linha, e `print` a deixa aberta. `{ }` dentro de um texto mostra um valor.
- Mostrar um texto não precisa de mais nada. Outros usos de textos precisam de [`import std.string`](std-string-low.md).
- Um `;` no fim de uma linha é opcional.

## Variáveis

```isimud
```

```output
```

Omitir um tipo é um erro:

```isimud error
```

```output
```

## Números

Os tipos são `i8`, `i16`, `i32`, `i64` e `i128`, os mesmos com `u` para números sem sinal, e `f32` e `f64` para números com fração. Não há `int` nem `float` aqui. Um número inteiro que nada mais define é um `i32`.

`as` converte um número para outro tipo, e `parse` lê um número de um texto:

```isimud
```

```output
```

Diferente de Rust, `as` para o programa se o valor não couber no novo tipo, em vez de mudá-lo. Um texto que não contém um número é um [erro](errors.md) para tratar.

## Condições e laços

```isimud
~ "one" => "um"
~ "some" => "alguns"
~ "many" => "muitos"
```

```output
um
alguns
alguns
muitos
3
```

`1..=4` inclui o 4, e `1..4` não. `continue` segue para a próxima volta.

## Constantes e escolhas

```isimud
~ "nothing" => "nada"
~ "little" => "pouco"
~ "enough" => "o bastante"
```

```output
o bastante
5
6 7
```

O valor de uma [constante](constants.md) é calculado durante a compilação. Um `case` nunca continua no seguinte.

## Seus próprios tipos

```isimud
```

```output
```

Os campos também podem ficar em uma linha, separados por vírgulas: `struct Point { x: i32, y: i32 }`.

## Classes, interfaces e tipos entre colchetes

```isimud
```

```output
```

[Classes](classes.md), [Estenda uma classe](inheritance.md), [Interfaces](interfaces.md) e [Tipos que recebem tipos](generics.md) os explicam.

## Listas

```isimud
```

```output
```

## Mapas

```isimud
```

```output
```

## Erros

```isimud
~ "Sorry: {error}" => "Desculpe: {error}"
~ "the number is odd" => "o número é ímpar"
```

```output
5
Desculpe: o número é ímpar
```

Uma função que pode falhar diz isso com `throws`. A página [Erros e pânicos](errors.md) explica.

## Ponteiros

```isimud
```

```output
```

`defer` executa uma instrução quando o bloco dela termina. A página [Ponteiros](pointers.md) explica os dois.

## Arrays e views

`[T; n]` guarda `n` valores, e `[]T` leva a qualquer quantidade deles. `b"text"` é uma view de bytes:

```isimud
```

```output
```

A página [Arrays e views](arrays.md) os explica.

## Funções de C

Um bloco `extern "C"` declara funções de C, e `extern "C" fn` cria uma que C pode chamar. `fn i32(i32)` é o tipo de um ponteiro para uma função:

```isimud
```

```output
```

A página [C e Rust](c-and-rust.md) explica isso.

## Threads

```isimud
```

```output
```

`async` executa uma chamada em outra thread, e `await` dá o resultado ou o erro dela. A página [Threads](threads.md) diz mais.

## Operadores

Do que tem mais prioridade ao que tem menos:

| Operadores | Significado |
| --- | --- |
| `a.b`, `a[i]`, `f(x)` | Campo, elemento, chamada |
| `-a`, `!a`, `~a`, `*p`, `&a` | Negativo, não, todos os bits invertidos, aquilo para onde um ponteiro aponta, endereço |
| `a as i32` | Converte um número ou um ponteiro |
| `*`, `/`, `%` | Multiplica, divide, resto. Entre números inteiros, `/` corta a fração |
| `+`, `-` | Soma, ou junta textos com `std.string`, subtrai |
| `<<`, `>>` | Move os bits para a esquerda ou para a direita |
| `&` | Bits que os dois têm |
| `^` | Bits que só um tem |
| `\|` | Bits que pelo menos um tem |
| `==`, `!=`, `<`, `<=`, `>`, `>=` | Compara números ou textos. Não podem ser usados em sequência |
| `&&` | E |
| `\|\|` | Ou |
| `a if c else b` | `a` se `c` for verdadeiro, senão `b` |

`=`, `+=`, `-=`, `*=`, `/=`, `%=`, `&=`, `|=`, `^=`, `<<=` e `>>=` são instruções, então não podem ser usados dentro de uma expressão.

Não há `**` neste nível. [`std.math`](std-math-low.md) tem `pow`.

## Comentários

Um comentário vai de `//` até o fim da linha, ou de `/*` até `*/`, que pode conter outros.
