<!-- english: 134506cbb062 -->

# Ponteiros

Um ponteiro guarda o endereço de um valor em vez do valor. Com um, uma função pode mudar uma variável de quem a chamou, e valores podem se ligar uns aos outros. Só o nível baixo tem ponteiros.

```isimud
```

```output
```

- `*i32` é o tipo de um ponteiro para um `i32`.
- `&x` dá um ponteiro para `x`, que precisa ser um `var`, ou para uma parte de um, como em `&point.x`.
- `*a` é aquilo para onde `a` aponta. Pode ser lido e escrito.

Um ponteiro pode levar a números, `bool`, outros ponteiros, [views](arrays.md#views), e arrays e structs que só tenham isso. Listas e textos contam quem os usa, e um ponteiro estragaria a conta.

## unsafe

O compilador não tem como saber se aquilo para onde um ponteiro aponta ainda existe. Por isso, tudo o que depende disso precisa ficar em um bloco `unsafe`, que marca onde olhar quando há um erro de memória:

```isimud error
```

```output
```

Estes casos precisam dele:

- Usar aquilo para onde um ponteiro aponta: `*p`, `p.x` e `p[i]`.
- Mover um ponteiro: `p + 1` e `p - 1`.
- Criar uma view, como em `p[0..10]`.
- Mudar o tipo dele, como em `p as *u8`, e criar um a partir de um endereço, como em `4096 as *u8`.

Criar um ponteiro com `&x`, comparar dois com `==` e ler o endereço com `p as u64` não precisam.

Um ponteiro para uma variável só vale até o fim do bloco dela. Retornar o endereço dela é um erro, mas nada detecta outros usos depois disso. Para valores que vivem mais, pegue memória com [`std.memory`](std-memory-low.md). [Donos](owners.md) a liberam sozinhos, sem `unsafe`.

Uma função que não pode garantir ser segura é declarada como `unsafe fn`. As chamadas dela também precisam de `unsafe`, e o corpo dela já é um bloco assim.

## null

`null` é um ponteiro para nada. Teste com `==`. Usá-lo para o programa e mostra a linha, em vez de continuar com lixo:

```isimud panic
```

```output
```

## Structs

`p.x` é um atalho para `(*p).x`. Uma struct pode ter um ponteiro para o próprio tipo, o que forma uma corrente de valores:

```isimud
```

```output
```

## Valores lado a lado

`p[i]` é o valor `i` posições depois de `p`, e `p + i` é um ponteiro para ele. Um ponteiro não conhece tamanho, então o índice não é conferido. [Arrays e views](arrays.md) conferem os seus.

```isimud
```

```output
```

## Variáveis fora das funções

Arquivos de nível baixo podem ter variáveis fora das funções. Todas as funções do arquivo as compartilham, e elas duram tanto quanto o programa:

```isimud
```

```output
```

- O primeiro valor precisa ser feito de literais, pois nada roda antes de `main`.
- Um `var` precisa de `unsafe`, já que C, uma thread ou uma interrupção pode mudá-lo a qualquer momento. Um `let` nunca muda e não precisa, a não ser que tenha uma view, cujos elementos podem mudar.
- Elas guardam aquilo a que um ponteiro pode levar, então nada de textos ou listas.
- Outros arquivos não as veem. Dê a eles uma função pública.

## defer

`defer` executa uma instrução quando o bloco em que está termina: na última linha, por `return`, `break` ou `continue`, ou por um [erro](errors.md). Assim, o que precisa ser desfeito fica ao lado do que foi feito. Se houver vários, eles rodam do último para o primeiro.

```isimud
~ "open" => "abre"
~ "close" => "fecha"
~ "write" => "escreve"
```

```output
abre
escreve
fecha
abre
fecha
```

Um `return` ou `break` não pode sair da instrução de um `defer`. Um pânico não a executa, já que encerra o programa na hora.
