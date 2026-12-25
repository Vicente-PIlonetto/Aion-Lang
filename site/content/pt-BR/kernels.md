<!-- english: 910d0f5f6e81 -->

# Sem um sistema

Um kernel, ou um programa para uma máquina pequena, roda sem um sistema operacional por baixo. Arquivos de nível baixo podem ser compilados para isso, em processadores x86 e ARM de 64 bits.

## Compile

```sh
```

Isso escreve `build/kernel.elf`. É preciso ter o `ld.lld`, que vem com o LLVM. No macOS, instale o LLVM ou o `lld`, pois as ferramentas da Apple não o têm.

`aion check kernel.aion --target x86_64-none` informa o que um programa usa que não existe ali:

| Existe | Não existe |
| --- | --- |
| Inteiros de até 64 bits, `bool`, ponteiros | `f32`, `f64`, `i128`, `u128` |
| Structs, enums, arrays, views, `b"text"` | Textos, listas, mapas |
| Funções, `match`, laços, `defer` | Erros, com `throw` e `try` |
| `copy`, `size_of` e acesso volátil de [`std.memory`](std-memory-low.md) | Memória para pegar, `std.io`, `print` |

Estouros, índices, `null` e divisão de inteiros por zero são conferidos como sempre.

## Como ele começa

Não há `main`. Cada máquina inicia um programa de um jeito, então um projeto traz um arquivo em assembly para isso e um script de linker que diz onde cada parte fica na memória. Cite os dois em [`from`](c-and-rust.md#your-own-c-files):

```rust
```

A pasta [`examples/kernel`](https://github.com/Vicente-PIlonetto/Aion-Lang/tree/main/examples/kernel) tem um kernel pequeno para cada processador, com esses arquivos. Eles escrevem na porta serial e desligam a máquina. Para iniciar um no QEMU:

```sh
```

Para colocar uma função em uma seção citada pelo script de linker, escreva-a antes de `fn`, como em `extern "C" section ".text.boot" fn first()`.

## Pânicos

Um pânico chama esta função, se o programa a tiver, e depois para o processador:

```rust
```

## Dispositivos

Muitos dispositivos têm registradores em endereços fixos. [`memory.read_volatile` e `memory.write_volatile`](std-memory-low.md#volatile) os usam exatamente como está escrito. `asm` executa instruções do processador:

```rust
```

- Cada valor com nome vai para o registrador desse nome.
- `out` indica o registrador do resultado, cujo tipo vai em `::<...>`.
- `changes: "rcx r11"` indica outros registradores que as instruções mudam. Cite ali também um registrador que recebe um valor e que as instruções mudam.
- `\n` separa instruções. Em x86, `asm` usa a sintaxe da Intel, e arquivos em assembly usam a da AT&T.

`asm` também funciona em programas com um sistema. O compilador não confere as instruções, então uma errada é informada sem a linha dela.

## Estado compartilhado

Interrupções e o resto de um kernel compartilham [variáveis fora das funções](pointers.md#variables-outside-functions). Leia uma que uma interrupção muda com `memory.read_volatile(&ticks)`, ou o compilador pode lê-la uma vez só.

A recursão sem fim não é detectada sem um sistema. Deixe uma página sem permissão de escrita abaixo da pilha para encontrá-la.
