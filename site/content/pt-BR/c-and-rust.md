<!-- english: d4e76c002145 -->

# C e Rust

Um programa pode chamar funções de C e de qualquer linguagem que faça funções para C, como Rust. C também pode chamar funções de AION. Só arquivos de nível baixo podem fazer isso. Os outros níveis chamam uma função de nível baixo que o faz.

## Chame C

Um bloco `extern "C"` declara funções escritas em C. Estas são da biblioteca do C, que todo programa já tem:

```aion
```

```output
```

- As chamadas precisam de [`unsafe`](pointers.md#unsafe). O compilador acredita na declaração, e uma errada quebra o programa.
- Textos em C terminam com um byte `0`, então escreva `\0` no fim dos bytes.
- `...` como último parâmetro aceita qualquer quantidade de valores, como em `fn i32 printf(format: *u8, ...)`.

## Seus próprios arquivos C

`from` indica o que tem as funções. Um arquivo C é compilado junto com o programa:

```aion file=main.aion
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

Os caminhos partem da pasta do arquivo AION. Um projeto também pode listar seus arquivos C [no `aion.toml`](packages.md#c-of-a-project), e então `from` não é necessário.

## Tipos

| AION | C |
| --- | --- |
| `i8`, `i16`, `i32`, `i64` | `int8_t`, `int16_t`, `int32_t`, `int64_t` |
| `u8`, `u16`, `u32`, `u64` | `uint8_t`, `uint16_t`, `uint32_t`, `uint64_t` |
| `f32`, `f64` | `float`, `double` |
| `bool` | `bool` |
| `*T` | `T *` |
| `fn i32(i32)` | `int32_t (*)(int32_t)` |

Nada além disso pode ser um parâmetro ou um resultado. Passe uma struct ou um array com um ponteiro para ele. Uma struct tem a mesma disposição na memória que uma de C com os mesmos campos na mesma ordem. Para uma view, passe `view as *u8` e o tamanho dela.

Quem pega a memória a devolve. A memória que C pegou com `malloc` volta com o `free` dele, e não com [`std.memory`](std-memory-low.md).

## Funções que C chama

`extern "C"` antes de `fn` cria uma função que é chamada como em C. `&name` é um ponteiro para ela, que C pode guardar e chamar:

```aion
```

```output
```

Um programa também pode chamar por um ponteiro assim, em um bloco `unsafe`. Ele pode ser `null`, e chamá-lo então para o programa.

Essas funções não podem ter `throws`, pois um erro não consegue atravessar C. Trate-o dentro delas e devolva um número que diga o que aconteceu. Um pânico encerra o programa como sempre.

## Uma biblioteca para outros programas

Com `public`, C também encontra a função pelo nome:

```aion file=shapes.aion
```

```output
```

`aion build shapes.aion --shared` cria uma biblioteca compartilhada com essas funções: `libshapes.so` no Linux, `libshapes.dylib` no macOS e `shapes.dll` no Windows. O arquivo não precisa de um `main` para isso. Declare-as em C com os tipos da tabela, como em `double area(double, double);`.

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

No Windows, o Rust chama o arquivo de `shapes.lib`, e o AION o encontra pelo mesmo nome. Um arquivo sozinho não executa o Cargo, então gere a biblioteca de novo depois de mudá-la. Em um projeto, o [AION executa o Cargo](packages.md#rust-of-a-project) para você.

## Use a partir de outros níveis

Coloque as declarações em um arquivo de nível baixo, com uma função que faça a parte insegura. Qualquer arquivo pode importá-lo:

```aion file=main.aion
```

```aion file=native.aion
```

```output
```
