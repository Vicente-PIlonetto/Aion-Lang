<!-- english: 2187c0b86289 -->

# Examine os tipos

Alguns códigos devem funcionar com qualquer struct ou classe: escrever um valor em um arquivo, mostrá-lo enquanto se procura um erro, comparar dois deles. Para isso, um programa pode percorrer os campos de um valor.

## Os campos de um valor

`for field in fields(item)` dá uma volta para cada campo. `field.name` é o nome dele como texto, e `field.value`, o valor:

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

O compilador escreve as voltas uma depois da outra, como se você tivesse citado cada campo. Nada é procurado enquanto o programa roda, então é tão rápido quanto escrever à mão.

`break`, `continue` e nomes de laços funcionam como em qualquer outro `for`. Objetos de uma classe que [estende](inheritance.md) outra têm os campos das duas. Um enum não tem campos; use [`match`](enums.md) nesse caso.

## Cada volta tem os próprios tipos

`field.value` tem o tipo do seu campo, então o corpo precisa fazer sentido para todos. Este não faz, pois um texto não tem metade:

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

Para tratar os tipos de formas diferentes, coloque o valor em um [`any`](any.md) e pergunte com `match`:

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
~ "something else" => "outra coisa"
```

```output
```

<!-- all -->

## O que continua escondido

Um `for` sobre os campos só tem os que você poderia citar no mesmo lugar. Fora de uma classe, os campos `private` e `protected` dela ficam de fora. Em outro arquivo, só os `public` aparecem:

<!-- high -->

```isimud
~ "inside: {field.name}" => "dentro: {field.name}"
~ "outside: {field.name}" => "fora: {field.name}"
```

```output
fora: owner
dentro: owner
dentro: balance
```

<!-- medium -->

```isimud
~ "inside: {field.name}" => "dentro: {field.name}"
~ "outside: {field.name}" => "fora: {field.name}"
```

```output
fora: owner
dentro: owner
dentro: balance
```

<!-- low -->

```isimud
~ "inside: {field.name}" => "dentro: {field.name}"
~ "outside: {field.name}" => "fora: {field.name}"
```

```output
fora: step
dentro: step
dentro: total
```

<!-- all -->

## Só para leitura

`field` representa um campo e não é um valor. Ele não pode ser guardado em uma lista, e dar outro valor a `field.value` é um erro. Para mudar um campo, escreva o nome dele.

## Uma struct a partir dos campos

`build` faz o caminho inverso: cria uma struct a partir de algo que sabe um valor para cada nome. Para cada campo, chama o método com o nome do tipo dele, que é `int`, `float`, `decimal`, `bool` ou `string`, e lhe passa o nome do campo:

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

`int` também preenche os campos de outros tamanhos, e o programa para se um número não couber. Campos de outros tipos não podem ser preenchidos assim.

Um arquivo só pode criar com `build` uma struct cujos campos ele pode usar. Uma função que recebe um tipo, como `read[T]`, também pode criar uma struct com campos privados, se o arquivo que a declara tiver passado esse tipo.
