<!-- english: c17089186b67 -->

# Tuplas

Uma tupla guarda alguns valores juntos, cada um com o próprio tipo, sem dar nome a eles:

<!-- high -->

```aion
~ "{name} is {age}" => "{name} tem {age} anos"
```

```output
("Ana", 30)
Ana
Ana tem 30 anos
```

<!-- medium -->

```aion
~ "{name} is {age}" => "{name} tem {age} anos"
```

```output
("Ana", 30)
Ana
Ana tem 30 anos
```

<!-- low -->

```aion
~ "{x} and {y}" => "{x} e {y}"
```

```output
(3, 0.5)
3
3 e 0.5
```

<!-- all -->

O número entre colchetes precisa estar escrito no código, pois cada posição tem o próprio tipo. Para mais de dois ou três valores, uma [struct](structs.md) é mais fácil de ler, já que seus campos têm nomes.

## Vários resultados

Uma função pode dar mais de um valor:

<!-- high -->

```aion
~ "from {low} to {high}" => "de {low} a {high}"
```

```output
de 2 a 9
```

<!-- medium -->

```aion
~ "{times} times, and {rest} left" => "{times} vezes, e sobram {rest}"
```

```output
3 vezes, e sobram 2
```

<!-- low -->

```aion
~ "{times} times, and {rest} left" => "{times} vezes, e sobram {rest}"
```

```output
3 vezes, e sobram 2
```

<!-- all -->

O tipo de uma tupla se escreve como a tupla: `(int, string)`.

<!-- high -->

## Várias variáveis de uma vez

O mesmo funciona sem uma função. Todos os valores são calculados antes de qualquer variável mudar, então duas variáveis podem trocar de lugar:

```aion
```

```output
```

<!-- all -->

## Em listas

Tuplas são comparadas pelo primeiro valor e, se forem iguais, pelo seguinte. Por isso, uma lista delas pode ser ordenada:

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

## Como chaves

Tuplas de números inteiros, `bool` e `string` podem ser as chaves de um [mapa](maps.md), como as casas de um tabuleiro:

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

Os parênteses são necessários: `board[(1, 1)]`.
