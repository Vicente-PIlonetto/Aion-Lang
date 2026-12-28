<!-- english: 3ccc7a15eaed -->

# Sintaxe do nível alto

O jeito de escrever a maioria dos programas, e o que um arquivo usa se não disser outra coisa. É próximo de Python. Compare com os níveis [médio](syntax-medium.md) e [baixo](syntax-low.md).

## Um programa inteiro

```isimud
~ "The final grade is {final_grade}" => "A nota final é {final_grade}"
```

```output
A nota final é 8.0
```

- Instruções fora das funções rodam de cima para baixo. Não é preciso um `main`.
- Funções leem as variáveis de fora delas e escrevem `global` antes de [lhes dar outro valor](variables.md#outside-functions).
- Variáveis são criadas ao receber um valor, e o tipo de um resultado é descoberto pelo `return`.
- Um parâmetro com tipo só aceita aquele tipo. [Sem um](functions.md), ele aceita qualquer um que funcione.
- `println` escreve um valor e termina a linha, e `print` a deixa aberta. `{ }` dentro de um texto mostra um valor.

## Variáveis

```isimud
```

```output
```

Uma variável mantém o primeiro tipo. Escreva o tipo depois de `:` para escolher outro.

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
~ "small" => "pequeno"
~ "large" => "grande"
```

```output
o bastante
grande
6 7
```

O valor de uma [constante](constants.md) é calculado durante a compilação. Um `case` nunca continua no seguinte.

## Seus próprios tipos

```isimud
```

```output
```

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
~ "{n} is odd" => "{n} é ímpar"
```

```output
5
Desculpe: 7 é ímpar
```

A página [Erros e pânicos](errors.md) os explica.

## Threads

```isimud
~ "one" => "um"
```

```output
42
um
```

`async` executa uma chamada em outra thread, e `await` dá o resultado. A página [Threads](threads.md) diz mais.

## Operadores

Do que tem mais prioridade ao que tem menos:

| Operadores | Significado |
| --- | --- |
| `a.b`, `a[i]`, `f(x)` | Campo, elemento, chamada |
| `a ** b` | Potência, da direita para a esquerda: `2 ** 3 ** 2` é `2 ** 9` |
| `-a`, `~a` | Negativo, todos os bits invertidos |
| `*`, `/`, `//`, `%` | Multiplica, divide, divide e arredonda para baixo, resto |
| `+`, `-` | Soma ou junta textos, subtrai |
| `<<`, `>>` | Move os bits para a esquerda ou para a direita |
| `&` | Bits que os dois têm |
| `^` | Bits que só um tem |
| `\|` | Bits que pelo menos um tem |
| `==`, `!=`, `<`, `<=`, `>`, `>=` | Compara números ou textos, também em sequência, como `0 <= x < 10` |
| `in`, `not in` | Se uma lista, um mapa ou um texto tem algo. Têm a mesma prioridade das comparações |
| `not` | Não |
| `and` | E |
| `or` | Ou |
| `a if c else b` | `a` se `c` for verdadeiro, senão `b` |

`=`, `+=`, `-=`, `*=`, `/=`, `//=`, `%=`, `&=`, `|=`, `^=`, `<<=` e `>>=` são instruções, então não podem ser usados dentro de uma expressão. A potência vem primeiro, então `-2 ** 2` é `-4`.

## Linhas e blocos

Um bloco vem depois de um `:`. As linhas dele têm mais recuo que a linha que o começa, em espaços ou tabulações, e todas o mesmo. Um bloco de instruções simples também pode ficar na mesma linha. `pass` não faz nada, para um bloco que ficaria vazio.

```isimud
```

```output
```

Uma quebra de linha termina uma instrução. Para continuar na linha seguinte, fique dentro de parênteses ou colchetes:

```isimud
~ "done" => "pronto"
```

```output
3
pronto
```

Como se vê, um `;` separa instruções em uma linha.

## Comentários

Um comentário vai de `#` até o fim da linha.

## Nomes

Nomes usam letras de qualquer alfabeto, dígitos e `_`, e não podem começar com um dígito. `snake_case`, `camelCase` e `PascalCase` funcionam para qualquer nome. Estas páginas usam `snake_case` para variáveis e funções, e `PascalCase` para tipos. Algumas palavras estão reservadas para recursos futuros, como `trait` e `macro`. Usar uma delas é um erro hoje.
