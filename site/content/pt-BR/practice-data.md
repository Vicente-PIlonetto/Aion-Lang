<!-- english: de2ba1caebad -->

# Pratique: dados

Atividades sobre listas, mapas, structs, enums e erros.

Escreva cada programa em um arquivo e inicie-o com `isimud run`. Compare o que ele mostra com o que está aqui, e só então veja a solução. Há outros bons jeitos de escrever a maioria deles.

O que você termina fica guardado neste navegador.

## Copie uma lista

<!-- high -->

```isimud predict
```

```output
```

<!-- medium -->

```isimud predict
```

```output
```

<!-- low -->

```isimud predict
```

```output
```

<!-- all -->

Se isso surpreendeu você, a página [Listas](lists.md) explica o motivo.

## Combine um valor

<!-- high -->

```isimud predict
```

```output
```

<!-- medium -->

```isimud predict
```

```output
```

<!-- low -->

```isimud predict
```

```output
```

<!-- all -->

## Trate um erro

<!-- high -->

```isimud predict
~ "start" => "início"
~ "end" => "fim"
~ "caught: {error}" => "tratado: {error}"
~ "after" => "depois"
~ "{n} is negative" => "{n} é negativo"
~ "{n} is fine" => "{n} serve"
```

```output
início
3 serve
tratado: -1 é negativo
depois
```

<!-- medium -->

```isimud predict
~ "start" => "início"
~ "end" => "fim"
~ "caught: {error}" => "tratado: {error}"
~ "after" => "depois"
~ "{n} is negative" => "{n} é negativo"
~ "{n} is fine" => "{n} serve"
```

```output
início
3 serve
tratado: -1 é negativo
depois
```

<!-- low -->

```isimud predict
~ "start" => "início"
~ "end" => "fim"
~ "caught: {error}" => "tratado: {error}"
~ "after" => "depois"
~ "{n} is negative" => "{n} é negativo"
~ "{n} is fine" => "{n} serve"
```

```output
início
3 serve
tratado: -1 é negativo
depois
```

<!-- all -->

## Encontre o maior

Escreva uma função que recebe uma lista de números e devolve o maior. Use-a com `[4, 19, 7, 12]`.

```hint
Comece com o primeiro elemento como o maior e troque-o quando aparecer um maior.
```

<!-- high -->

```isimud solution
```

```output
```

<!-- medium -->

```isimud solution
```

```output
```

<!-- low -->

```isimud solution
```

```output
```

<!-- all -->

## Conte votos

Conte quantas vezes cada nome está em `["ana", "bia", "ana", "caio", "ana", "bia"]` e mostre cada nome com seus votos.

```hint
`votes.get(name, 0)` dá 0 para um nome que ainda não está lá. Um `for` em um mapa percorre as chaves.
```

<!-- high -->

```isimud solution
```

```output
```

<!-- medium -->

```isimud solution
```

```output
```

<!-- low -->

```isimud solution
```

```output
```

<!-- all -->

## Some um carrinho

Crie uma struct `Item` com um nome, um preço em centavos e uma quantidade. Preencha uma lista com 2 pães de 350 e 3 maçãs de 120 e mostre o total.

```hint
Multiplique o preço de cada item pela quantidade e some os resultados.
```

<!-- high -->

```isimud solution
~ "bread" => "pão"
~ "apple" => "maçã"
```

```output
```

<!-- medium -->

```isimud solution
~ "bread" => "pão"
~ "apple" => "maçã"
```

```output
```

<!-- low -->

```isimud solution
~ "bread" => "pão"
~ "apple" => "maçã"
```

```output
```

<!-- all -->

## Recuse um valor ruim

Escreva uma função que devolve a média de uma lista e falha com o texto `the list is empty` ("a lista está vazia") se não houver nada nela. Teste com `[7, 8, 9]` e com uma lista vazia.

```hint
Teste o tamanho antes de dividir. Quem chama a função trata o erro.
```

<!-- high -->

```isimud solution
~ "Sorry: {error}" => "Desculpe: {error}"
```

```output
8.0
Desculpe: the list is empty
```

<!-- medium -->

```isimud solution
~ "Sorry: {error}" => "Desculpe: {error}"
```

```output
8.0
Desculpe: the list is empty
```

<!-- low -->

```isimud solution
~ "Sorry: {error}" => "Desculpe: {error}"
```

```output
8.0
Desculpe: the list is empty
```

<!-- all -->

Siga para [objetos](practice-objects.md), ou leia os [exemplos](examples.md) e mude-os.
