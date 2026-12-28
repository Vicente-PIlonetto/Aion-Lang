<!-- english: 54d2c6294357 -->

# Arrays e views

Um array guarda uma quantidade fixa de valores dentro da própria variável. Uma view é um ponteiro com um tamanho e dá acesso a valores que estão em outro lugar. Só o nível baixo tem os dois.

```isimud
```

```output
```

- `[u8; 4]` é o tipo de um array de quatro `u8`.
- `[]u8` é o tipo de uma view de qualquer quantidade deles.

Os dois podem guardar números, `bool`, ponteiros, views, e arrays e structs que só tenham isso. Para textos, ou uma quantidade de valores que muda, use uma [lista](lists.md).

## Arrays

`[0; 64]` é um array com o mesmo valor 64 vezes. O tamanho é um número escrito no programa ou o nome de uma [constante](constants.md).

Um array é copiado inteiro, como um número: quando vai para outra variável, para uma função ou para uma struct. Ele não pega memória do sistema, o que o torna bom para buffers pequenos. Um array pode ocupar até 256 KiB, pois fica na pilha. Para mais, use [`memory.alloc`](std-memory-low.md#alloc).

```isimud
```

```output
```

Os índices são conferidos. Um fora do array para o programa e mostra a linha:

```isimud panic
```

```output
```

`len(data)` dá o tamanho, e `for value in data` percorre os valores.

## Views

`data[1..3]` é uma view do segundo e do terceiro valores de `data`. Cada lado pode ser omitido, então `data[..]` é o array todo. Uma view não copia nada: uma mudança por ela é uma mudança no original.

```isimud
```

```output
```

Criar uma view precisa de [`unsafe`](pointers.md#unsafe), porque nada detecta se ela é usada depois que o array deixa de existir. Devolver uma view de uma variável da função é um erro. Usar uma view não precisa, já que os índices dela são conferidos.

Um ponteiro também dá uma view, como em `p[0..count]`. Aqui o fim é necessário, pois um ponteiro não conhece tamanho. Uma parte de uma view é uma view e não precisa de `unsafe`.

`==` compara os valores de duas views, não onde elas estão.

## Texto como bytes

`b"text"` é uma view dos bytes UTF-8 de um texto. Não precisa de [`std.string`](std-string-low.md). Chaves não têm significado dentro dele.

```isimud
```

```output
```

Os bytes ficam no próprio programa, então a view sempre vale. Eles existem uma vez só: se o programa os mudar, o mesmo `b"text"` terá os bytes mudados na próxima vez em que rodar.

[`std.io`](std-io-low.md#read) lê e escreve arquivos por meio de views de bytes.
