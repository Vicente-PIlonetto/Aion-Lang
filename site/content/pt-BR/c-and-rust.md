<!-- english: a49433870936 -->

# C e Rust

Um programa pode chamar funções de C e de qualquer linguagem que faça funções para C, como Rust. C também pode chamar funções de Isimud. Só arquivos de nível baixo podem fazer isso. Os outros níveis chamam uma função de nível baixo que o faz.

## Chame C

Um bloco `extern "C"` declara funções escritas em C. Estas são da biblioteca do C, que todo programa já tem:

```isimud
```

```output
```

- As chamadas precisam de [`unsafe`](pointers.md#unsafe). O compilador acredita na declaração, e uma errada quebra o programa.
- Textos em C terminam com um byte `0`, então escreva `\0` no fim dos bytes.
- `...` como último parâmetro aceita qualquer quantidade de valores, como em `fn i32 printf(format: *u8, ...)`.

## Seus próprios arquivos C

`from` indica o que tem as funções. Um arquivo C é compilado junto com o programa:

```isimud file=main.imud
```

```c file=shapes.c
```

```output
```

`from` recebe um ou mais nomes, separados por vírgulas:

| Nome | O que é |
| --- | --- |
| `"shapes.c"` | Um arquivo C, compilado com o programa |
| `"libshapes.a"`, `"shapes.lib"`, `"shapes.o"` | Código que já está compilado |
| `"libshapes.so"`, `"libshapes.dylib"` | Uma biblioteca compartilhada |
| `"m"`, `"sqlite3"` | Uma biblioteca instalada no sistema |

Os caminhos partem da pasta do arquivo Isimud. Um projeto também pode listar seus arquivos C [no `isimud.toml`](packages.md#c-of-a-project), e então `from` não é necessário.

## Tipos

| Isimud | C |
| --- | --- |
| `i8`, `i16`, `i32`, `i64` | `int8_t`, `int16_t`, `int32_t`, `int64_t` |
| `u8`, `u16`, `u32`, `u64` | `uint8_t`, `uint16_t`, `uint32_t`, `uint64_t` |
| `f32`, `f64` | `float`, `double` |
| `bool` | `bool` |
| `*T` | `T *` |
| `fn i32(i32)` | `int32_t (*)(int32_t)` |

Nada além disso pode ser um parâmetro ou um resultado. Passe uma struct ou um array com um ponteiro para ele. Uma struct tem a mesma disposição na memória que uma de C com os mesmos campos na mesma ordem. Para uma view, passe `view as *u8` e o tamanho dela.

Quem pega a memória a devolve. A memória que C pegou com `malloc` volta com o `free` dele, e não com [`std.memory`](std-memory-low.md).

## Declarações a partir de um cabeçalho

`isimud bind` lê um cabeçalho de C e escreve em Isimud as funções, structs, enums e constantes dele:

```bash
isimud bind shapes.h --from shapes.c -o shapes.imud
```

`--from` é o que vai depois de [`from`](#your-own-c-files). Sem `-o`, o texto só é mostrado.

O programa `main.imud` importa o `shapes.imud` que ele faz a partir deste `shapes.h`:

```isimud file=main.imud
```

```isimud file=shapes.imud
```

```c file=shapes.h
```

```c file=shapes.c
```

```output
```

- O cabeçalho pode ser um arquivo, ou um que o clang encontra pelo nome. Opções para o clang vão no fim, como em `isimud bind shapes.h -- -Iinclude -DSHAPES_3D`.
- Um cabeçalho seu vem com os outros que ele inclui, mas sem os do sistema.
- Um `#define` com um número é uma constante. Um com um texto é uma função que retorna os bytes dele, com o `0` no fim: `NAME() as *u8`.
- Um nome que a Isimud usa ganha um `_`: um campo `type` vira `type_`.
- O que não pode ser usado fica em uma lista no fim do arquivo, com o motivo, como as funções que recebem um struct sem um ponteiro. Uniões, e structs com campos de alguns bits, só têm ponteiros.

Os tamanhos são os do seu sistema, e um cabeçalho pode ser diferente em outro. Rode de novo nele, ou quando o cabeçalho mudar. Um arquivo que não foi feito por `isimud bind` nunca é substituído.

## Funções que C chama

`extern "C"` antes de `fn` cria uma função que é chamada como em C. `&name` é um ponteiro para ela, que C pode guardar e chamar:

```isimud
```

```output
```

Um programa também pode chamar por um ponteiro assim, em um bloco `unsafe`. Ele pode ser `null`, e chamá-lo então para o programa.

Essas funções não podem ter `throws`, pois um erro não consegue atravessar C. Trate-o dentro delas e devolva um número que diga o que aconteceu. Um pânico encerra o programa como sempre.

## Uma biblioteca para outros programas

Com `public`, C também encontra a função pelo nome:

```isimud file=shapes.imud
```

```output
```

`isimud build shapes.imud --shared` cria uma biblioteca compartilhada com essas funções: `libshapes.so` no Linux, `libshapes.dylib` no macOS e `shapes.dll` no Windows. O arquivo não precisa de um `main` para isso. Declare-as em C com os tipos da tabela, como em `double area(double, double);`.

## Chame Rust

Rust pode gerar uma biblioteca com funções para C. No `Cargo.toml`, peça uma estática:

```toml
```

Marque cada função, para que ela mantenha o nome e seja chamada como em C:

```rust
```

Depois de `cargo build --release`, indique o arquivo gerado:

```rust
```

No Windows, o Rust chama o arquivo de `shapes.lib`, e o Isimud o encontra pelo mesmo nome. Um arquivo sozinho não executa o Cargo, então gere a biblioteca de novo depois de mudá-la. Em um projeto, o [Isimud executa o Cargo](packages.md#rust-of-a-project) para você.

## Use a partir de outros níveis

Coloque as declarações em um arquivo de nível baixo, com uma função que faça a parte insegura. Qualquer arquivo pode importá-lo:

```isimud file=main.imud
```

```isimud file=native.imud
```

```output
```
