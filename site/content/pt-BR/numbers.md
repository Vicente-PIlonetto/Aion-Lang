<!-- english: 94de45c9a3e9 -->

# Números

<!-- high medium -->

`int` é o tipo comum para números inteiros, e `float`, para números com fração. Um `int` tem 64 bits em todos os sistemas.

<!-- low -->

Todo tipo de número diz o seu tamanho: `i8`, `i16`, `i32`, `i64` e `i128` para números inteiros, os mesmos com `u` para os sem sinal, e `f32` e `f64` para números com fração. Um número inteiro que nada mais define é um `i32`.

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

`/` divide e sempre dá um `float`. `//` divide e arredonda para baixo, para um número inteiro, e `%` dá o resto. Eles funcionam como em Python, então `-7 // 2` é `-4` e `-7 % 2` é `1`.

<!-- medium low -->

`/` entre números inteiros corta a fração, e `%` dá o resto, com o sinal do lado esquerdo. Eles funcionam como em Rust e C, então `-7 % 2` é `-1`. Use números com fração para mantê-la.

<!-- all -->

## Um estouro para o programa

Um resultado que não cabe no seu tipo nunca dá a volta. O programa para e indica a linha:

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

<!-- high -->

Dividir por um número inteiro igual a zero também para o programa. Já dividir por um `float` segue o padrão IEEE 754: nunca para, e `1.0 / 0.0` é infinito.

<!-- medium low -->

Dividir por um número inteiro igual a zero também para o programa. Já dividir por um número com fração segue o padrão IEEE 754: nunca para, e `1.0 / 0.0` é infinito.

<!-- all -->

## Tipos não se misturam sozinhos

<!-- high -->

Números inteiros e com fração se misturam. O resultado tem fração:

<!-- medium low -->

Os dois lados de um operador precisam ter o mesmo tipo.

<!-- high -->

```isimud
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

<!-- high -->

Converta um valor usando o tipo como uma função:

<!-- medium -->

Converta um dos lados usando o tipo como uma função:

<!-- low -->

Converta um dos lados com `as`:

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

Converter para um número inteiro corta a fração. Se o valor não couber no novo tipo, o programa para, como em um estouro.

<!-- low -->

Converter para um número inteiro corta a fração. Se o valor não couber no novo tipo, o programa para, como em um estouro. Em Rust e C, o valor mudaria.

<!-- high medium -->

Um texto que contém um número também pode ser convertido, como o que [alguém digita](std-io.md#read-line). Se não contiver, é um [erro](errors.md) que `try` pode tratar:

<!-- low -->

`parse` lê um número de um texto, como o que [alguém digita](std-io.md#read-line). Se o texto não contiver um, é um [erro](errors.md) que `try` pode tratar:

<!-- high -->

```isimud
~ "forty-two" => "quarenta e dois"
```

```output
43
cannot convert "quarenta e dois" to `int`
```

<!-- medium -->

```isimud
~ "forty-two" => "quarenta e dois"
```

```output
43
cannot convert "quarenta e dois" to `int`
```

<!-- low -->

```isimud
~ "forty-two" => "quarenta e dois"
```

```output
43
cannot convert "quarenta e dois" to `i32`
```

<!-- high -->

Números escritos no código se adaptam ao que está em volta, então `half: float = 1 / 2` é `0.5`, e `items + 1` funciona para qualquer tipo de número inteiro.

<!-- medium -->

Números escritos no código se adaptam ao que está em volta, então `let half: float = 1` funciona, e `items + 1` também, para qualquer tipo de número inteiro.

<!-- low -->

Números escritos no código se adaptam ao que está em volta, então `let half: f64 = 1` funciona, e `items + 1` também, para qualquer tipo de número inteiro.

<!-- all -->

## Decimais exatos

Um `float` não consegue guardar a maioria das frações com exatidão, então pequenos erros se acumulam. Um `decimal` mantém os dígitos como você os escreve, que é o que preços precisam:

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

- Ele guarda até 38 dígitos, com até 38 deles depois do ponto. `1.50` e `1.5` são iguais, mas cada um é mostrado como foi escrito.
- `+`, `-` e `*` são exatos enquanto o resultado couber. Os dígitos depois do ponto que não cabem são arredondados, como os infinitos de `1 / 3`. Um resultado grande demais antes do ponto para o programa.
- Metades são arredondadas para o vizinho par, então `2.665` com duas casas é `2.66`.
- Ele ocupa 24 bytes, e os cálculos são mais lentos que com um `float`.

<!-- high -->

Números inteiros se misturam com ele. Um `float` não, pois não é exato: escreva `decimal(x)` para usar os dígitos com que ele é mostrado, ou `float(price)` para o caminho inverso. `decimal("19.90")` lê um texto.

<!-- medium -->

Um `float` não se mistura com ele, pois não é exato: escreva `decimal(x)` para usar os dígitos com que ele é mostrado, ou `float(price)` para o caminho inverso. `decimal("19.90")` lê um texto, e `decimal(n)` recebe um número inteiro.

<!-- low -->

Um `f64` não se mistura com ele, pois não é exato: escreva `x as decimal` para usar os dígitos com que ele é mostrado, ou `price as f64` para o caminho inverso. `text.parse::<decimal>()` lê um texto.

<!-- all -->

Um `decimal` não pode ser a chave de um mapa, e `**` não o aceita. Uma `const` pode guardar um, mas não fazer contas com ele.

## Outros tamanhos

<!-- high medium -->

`i8`, `i16`, `i32`, `i64` e `i128` guardam números inteiros com essa quantidade de bits, e `u8` a `u128`, os sem sinal. `int` é outro nome para `i64`, e `uint`, para `u64`.

`f32` ocupa metade da memória de um `float` e mantém cerca de 7 dígitos em vez de 15. Dividir dois deles dá um `f32`:

<!-- low -->

| Tipo | Menor | Maior |
| --- | --- | --- |
| `i8` | -128 | 127 |
| `i16` | -32,768 | 32,767 |
| `i32` | -2,147,483,648 | 2,147,483,647 |
| `i64` | Cerca de -9,2 × 10¹⁸ | Cerca de 9,2 × 10¹⁸ |
| `i128` | Cerca de -1,7 × 10³⁸ | Cerca de 1,7 × 10³⁸ |
| `u8` | 0 | 255 |
| `u16` | 0 | 65,535 |
| `u32` | 0 | 4,294,967,295 |
| `u64` | 0 | Cerca de 1,8 × 10¹⁹ |
| `u128` | 0 | Cerca de 3,4 × 10³⁸ |

`f32` ocupa metade da memória de um `f64` e mantém cerca de 7 dígitos em vez de 15:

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

Multiplicar e dividir números de 128 bits demora várias vezes mais que com 64 bits.

<!-- low -->

Arquivos de nível alto e médio chamam `i64` e `f64` de `int` e `float`. São os mesmos tipos, então os valores passam entre arquivos sem conversão.

<!-- all -->

## Jeitos de escrevê-los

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

`_` separa dígitos e não muda o valor.

<!-- all -->

## Bits

Estes operadores trabalham com os bits de números inteiros: `&` mantém os que os dois têm, `|`, os que pelo menos um tem, e `^`, os que só um tem. `~` inverte todos, e `<<` e `>>` os deslocam:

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
