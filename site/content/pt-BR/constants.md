<!-- english: fbe1fc5d1374 -->

# Constantes

Uma constante é um nome para um valor que nunca muda. O valor é calculado durante a compilação, então não custa nada quando o programa roda:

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

Constantes ficam fora das funções ou em um [tipo](classes.md#functions-and-constants-of-the-class). Letras maiúsculas são um costume, não uma regra. Todas as funções do arquivo podem usá-las e, com `public const`, outros arquivos também.

<!-- low -->

O tipo é sempre escrito. O tamanho de um array pode ser o nome de uma constante, como em `[i32; LIMIT]`.

<!-- all -->

Dar outro valor a uma constante é um erro:

<!-- high -->

```isimud error
```

```output
```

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

## Funções que rodam durante a compilação

Uma função com `const` antes de `fn` pode dar o valor de uma constante. O compilador a executa, e o programa contém só o resultado:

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

Ela continua sendo uma função como qualquer outra e pode ser chamada enquanto o programa roda.

Um erro nela é encontrado antes de o programa existir:

<!-- high -->

```isimud error
```

```output
```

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

## O que não pode rodar durante a compilação

O resultado precisa ser o mesmo em todo computador e em qualquer dia. Por isso, uma `const fn` não pode escrever nem ler nada, olhar o relógio ou usar variáveis de fora das funções, e só chama outras funções com `const`:

<!-- high -->

```isimud error
~ "Hello, {name}" => "Olá, {name}"
```

```output
error: `println` cannot run while compiling
 --> main.imud:2:5
  |
2 |     println("Olá, {name}")
  |     ^^^^^^^^^^^^^^^^^^^^^^
```

<!-- medium -->

```isimud error
~ "Hello, all {count}" => "Olá, todos os {count}"
```

```output
error: `println` cannot run while compiling
 --> main.imud:4:5
  |
4 |     println("Olá, todos os {count}")
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

<!-- low -->

```isimud error
```

```output
```

<!-- all -->

Objetos de classes, `try` e a conversão de texto em número também não funcionam ali ainda. O compilador diz qual parte impede.

<!-- high medium -->

`min`, `max`, `sum`, `abs`, `sorted`, `reversed` e algumas funções de `std.math`, como `gcd` e `factorial`, podem rodar durante a compilação.

<!-- all -->

Uma constante que precisa de mais de 20 milhões de passos é um erro, então um laço sem fim não consegue travar o compilador.

## Em `match` e `switch`

O nome de uma constante é um padrão:

<!-- high -->

```isimud
~ "small" => "pequeno"
~ "large" => "grande"
~ "other" => "outro"
```

```output
pequeno outro
```

<!-- medium -->

```isimud
~ "small" => "pequeno"
~ "large" => "grande"
~ "other" => "outro"
```

```output
pequeno
outro
```

<!-- low -->

```isimud
```

```output
```

