<!-- english: 4f275c4aa81c -->

# std.memory no nível baixo

Pega memória do sistema e a devolve. Importe-a com `import std.memory`. Só o nível baixo a tem, pois ela trabalha com [ponteiros](pointers.md).

| Função | Dá | Precisa de `unsafe` |
| --- | --- | --- |
| [`memory.alloc::<T>(count)`](std-memory-low.md#alloc) | `*T` | Não |
| [`memory.try_alloc::<T>(count)`](std-memory-low.md#try-alloc) | `*T` | Não |
| [`memory.free(pointer)`](std-memory-low.md#free) | | Sim |
| [`memory.resize(pointer, count)`](std-memory-low.md#resize) | `*T` | Sim |
| [`memory.own::<T>(count)`](std-memory-low.md#own) | `own []T` | Não |
| [`memory.new(value)`](std-memory-low.md#new) | `own *T` | Não |
| [`memory.take(place)`](std-memory-low.md#take) | o dono | Não |
| [`memory.release(owner)`](std-memory-low.md#release-and-adopt) | `*T` | Sim |
| [`memory.adopt(pointer, count)`](std-memory-low.md#release-and-adopt) | `own []T` | Sim |
| [`memory.copy(from, to, count)`](std-memory-low.md#copy) | | Sim |
| [`memory.size_of::<T>()`](std-memory-low.md#size-of) | `i64` | Não |
| [`memory.read_volatile(from)`](std-memory-low.md#volatile) | `T` | Sim |
| [`memory.write_volatile(to, value)`](std-memory-low.md#volatile) | | Sim |

`T` representa o tipo dos valores, que pode ser um número, `bool`, um ponteiro, uma [view](arrays.md#views), ou um array ou uma struct que só tenha isso. As quantidades são de valores, não de bytes.

[Listas](lists.md) e textos pegam e devolvem a memória sozinhos. Use este módulo quando precisar controlar isso.

## alloc

`*T memory.alloc::<T>(count: i64)` dá memória para `count` valores lado a lado, todos zero. Se não houver o bastante, o programa para.

```isimud
```

```output
```

Escreva o `free` logo depois do `alloc`, com [`defer`](pointers.md#defer). Assim, ele roda seja como for que a função termine.

## try_alloc

`*T memory.try_alloc::<T>(count: i64)` faz o mesmo, mas dá `null` quando não há memória suficiente, para que o programa possa continuar.

```isimud
```

```output
```

## free

`memory.free(pointer: *T)` devolve a memória. Recebe o ponteiro que `alloc`, `try_alloc` ou `resize` deu, e não faz nada com `null`.

Depois disso, a memória pertence a outro. Usar o ponteiro de novo, ou devolvê-lo duas vezes, quebra o programa.

## Erros que o compilador encontra

O compilador segue cada ponteiro dentro da função. Usar memória que todos os caminhos já liberaram, ou liberá-la duas vezes, é um erro:

```isimud error
```

```output
```

O que pode estar errado é um [aviso](command-line.md#warnings), e o programa roda. É assim quando só alguns caminhos liberaram a memória, ou quando nada a libera:

```isimud
```

```output
```

Ele não vê tudo. Não são seguidos o que uma função faz com um ponteiro que recebe, os ponteiros em structs e as variáveis que levam à mesma memória só em alguns caminhos.

## resize

`*T memory.resize(pointer: *T, count: i64)` abre espaço para mais ou menos valores e mantém os que couberem. Os novos são zero. Os valores podem mudar de lugar, então use só o ponteiro que ela dá. Com `null`, funciona como `alloc`.

```isimud
```

```output
```

## own

`own []T memory.own::<T>(count: i64)` dá `count` valores, todos zero, que são liberados quando ninguém mais os tem. [Donos](owners.md) explica como funcionam.

```isimud
```

```output
```

`memory.resize(owner, count)` abre espaço para mais ou menos valores e `memory.free(owner)` os libera antes. Com um dono, nenhum dos dois precisa de `unsafe`:

```isimud
```

```output
```

## new

`own *T memory.new(value: T)` move um valor para uma memória só dele, e dá o seu dono.

```isimud
```

```output
```

## take

`memory.take(place)` tira um dono de uma variável, de um campo ou de um elemento, e deixa `null` ou nenhum valor no lugar.

```isimud
```

```output
```

## release e adopt

`*T memory.release(owner)` dá o ponteiro de um dono, que nada mais libera. `own []T memory.adopt(pointer: *T, count: i64)` cria um dono com memória de `alloc`, `try_alloc` ou `resize`. Os dois precisam de `unsafe`. [Donos](owners.md#with-pointers) tem um exemplo.

## copy

`memory.copy(from: *T, to: *T, count: i64)` copia valores de um lugar para outro, e os dois podem se sobrepor.

```isimud
```

```output
```

## size_of

`i64 memory.size_of::<T>()` diz quantos bytes um valor ocupa na memória. Em uma struct, inclui o espaço que mantém cada campo alinhado.

```isimud
```

```output
```

## Acesso volátil

`T memory.read_volatile(from: *T)` e `memory.write_volatile(to: *T, value: T)` leem e escrevem um número, `bool` ou ponteiro exatamente uma vez e na ordem escrita. O compilador pode omitir outras leituras e escritas que parecem inúteis, o que é errado para os registradores de um dispositivo ou um valor que uma interrupção muda.

```isimud
```

```output
```

Elas também funcionam em programas [sem um sistema](kernels.md), assim como `copy` e `size_of`.
