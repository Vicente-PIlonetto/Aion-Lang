<!-- english: 888e026824bf -->

# Tuplas

Uma tupla guarda alguns valores juntos, cada um com o próprio tipo, sem dar nome a eles:

<!-- high -->

```isimud
~ "{name} is {age}" => "{name} tem {age} anos"
```

```output
("Ana", 30)
Ana
Ana tem 30 anos
```

<!-- medium -->

```isimud
~ "{name} is {age}" => "{name} tem {age} anos"
```

```output
("Ana", 30)
Ana
Ana tem 30 anos
```

<!-- low -->

```isimud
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

```isimud
~ "from {low} to {high}" => "de {low} a {high}"
```

```output
de 2 a 9
```

<!-- medium -->

```isimud
~ "{times} times, and {rest} left" => "{times} vezes, e sobram {rest}"
```

```output
3 vezes, e sobram 2
```

<!-- low -->

```isimud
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

```isimud
```

```output
```

<!-- all -->

## Em listas

Tuplas são comparadas pelo primeiro valor e, se forem iguais, pelo seguinte. Por isso, uma lista delas pode ser ordenada:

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

## Como chaves

Tuplas de números inteiros, `bool` e `string` podem ser as chaves de um [mapa](maps.md), como as casas de um tabuleiro:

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

Os parênteses são necessários: `board[(1, 1)]`.
