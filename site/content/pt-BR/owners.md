<!-- english: 0a2ae8500d5b -->

# Donos

Um dono é quem libera uma memória. Ele faz isso sozinho, e o compilador encontra todo uso depois disso. Código com donos não precisa de `free` nem de [`unsafe`](pointers.md#unsafe). Só o nível baixo os tem.

- `own []T` tem valores lado a lado e sabe quantos. [`memory.own`](std-memory-low.md#own) cria um.
- `own *T` tem um valor, ou é `null`. [`memory.new`](std-memory-low.md#new) cria um.

Eles são usados como [views](arrays.md#views) e [ponteiros](pointers.md): `nums[0]`, `len(nums)`, `node.value`. Os índices são conferidos, e `null` para o programa.

## Um dono de cada vez

Guardar um dono em outra variável, retorná-lo ou passá-lo a um parâmetro com tipo `own` o entrega. A variável que o tinha não pode ser usada até receber outro valor:

```isimud error
```

```output
```

Se só alguns caminhos o entregam, ele não pode ser usado depois que eles se juntam.

A memória é liberada quando o bloco da variável termina, também com `return` ou um erro, e quando a variável recebe outro valor. Uma struct com um dono em um campo também é entregue inteira, nunca copiada, e libera o que tem.

## Empréstimos

A maioria das funções só olha um valor. `ref` o empresta a elas, e o dono continua onde estava:

```isimud
```

```output
```

- `ref []T` e `ref *T` só leem. `ref var []T` e `ref var *T` também podem mudar os valores.
- Um dono é emprestado pelo nome ou por uma parte dele, como em `nums[0..2]`. Uma variável é emprestada com `&x`.
- Um empréstimo só pode ser um parâmetro ou uma variável de uma função. Ele não pode ser retornado, nem ficar em uma struct ou lista.

Enquanto um empréstimo ainda é usado mais adiante, o que ele empresta não pode mudar, ser entregue nem chegar ao fim do seu bloco. Enquanto um `ref var` é usado, nada mais pode usar o que ele empresta:

```isimud error
```

```output
```

## Donos em structs

Uma struct pode ser dona da próxima, o que forma uma lista que é liberada inteira. Um dono só sai de um campo com [`memory.take`](std-memory-low.md#take), que deixa `null` no lugar:

```isimud
```

```output
```

## Com ponteiros

Código que precisa de um ponteiro, como para C, o consegue em `unsafe`. `memory.release` dá o ponteiro de um dono, e daí em diante quem libera é você. `memory.adopt` cria um dono com o que `alloc` deu:

```isimud
```

```output
```

`unsafe` não desliga o que esta página diz sobre donos e empréstimos.

## O que eles não podem fazer

- Um dono leva ao que um [ponteiro](pointers.md) pode levar, ou a outros donos. Ele não tem listas nem textos.
- Listas, mapas, arrays, tuplas, enums, classes e variáveis fora de funções não podem ter donos.
- [Funções para qualquer tipo](generics.md), funções sem nome e outras [threads](threads.md) não podem recebê-los.
- Um [método](structs.md) recebe a struct como valor, então chamá-lo entrega uma struct que tem um dono. Escreva uma função que receba um `ref` no lugar.
- Duas partes da mesma memória não podem ser emprestadas com `ref var` ao mesmo tempo, mesmo que não se sobreponham.

Alguns programas corretos são recusados por causa dessas regras. Eles podem usar ponteiros.
