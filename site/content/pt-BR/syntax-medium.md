<!-- english: 04e631fff6b3 -->

# Sintaxe do nível médio

Para programas que devem dizer o que pode mudar e onde cada bloco termina. Os tipos ainda podem ser omitidos nas variáveis. Compare com os níveis [alto](syntax-high.md) e [baixo](syntax-low.md).

## Um programa inteiro

```isimud
~ "The final grade is {final_grade}" => "A nota final é {final_grade}"
```

```output
A nota final é 8.0
```

- Tudo fica dentro de funções, e o programa começa em `main`.
- `let` declara uma variável que não muda, e `var`, uma que pode mudar. O tipo é descoberto pelo valor.
- Parâmetros precisam de um tipo e não levam `let`. Eles não podem mudar.
- O tipo de um resultado vem antes do nome da função, como em C. Sem ele, a função não devolve nada.
- Outros arquivos só podem usar o que é `public`. Escrever `private` é opcional.
- `println` escreve um valor e termina a linha, e `print` a deixa aberta. `{ }` dentro de um texto mostra um valor.
- Mostrar um texto não precisa de mais nada. Outros usos de textos precisam de [`import std.string`](std-string-medium.md).
- Um `;` no fim de uma linha é opcional.

## Variáveis

```isimud
```

```output
```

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

Os campos também podem ficar em uma linha, separados por vírgulas: `struct Point { x: int, y: int }`.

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
| `a ** b` | Potência, da direita para a esquerda: `2 ** 3 ** 2` é `2 ** 9` |
| `-a`, `!a`, `~a` | Negativo, não, todos os bits invertidos |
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

`=`, `+=`, `-=`, `*=`, `/=`, `%=`, `&=`, `|=`, `^=`, `<<=` e `>>=` são instruções, então não podem ser usados dentro de uma expressão. A potência vem primeiro, então `-2 ** 2` é `-4`.

## Comentários

Um comentário vai de `//` até o fim da linha, ou de `/*` até `*/`, que pode conter outros.
