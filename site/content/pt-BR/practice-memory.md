<!-- english: 7352088d4c87 -->

# Pratique: memória

Atividades sobre ponteiros, arrays, views e `defer`. Só o nível baixo os tem.

Escreva cada programa em um arquivo e inicie-o com `isimud run`. Compare o que ele mostra com o que está aqui, e só então veja a solução. Há outros bons jeitos de escrever a maioria deles.

O que você termina fica guardado neste navegador.

## Siga um ponteiro

```isimud predict
```

```output
```

## Espere até o fim

```isimud predict
~ "first" => "primeiro"
~ "second" => "segundo"
~ "end of {n}" => "fim de {n}"
~ "start of {n}" => "início de {n}"
~ "last line" => "última linha"
```

```output
início de 0
fim de 0
início de 1
fim de 1
última linha
segundo
primeiro
```

## Mude por uma view

```isimud predict
```

```output
```

## Troque duas variáveis

Escreva uma função `swap` que troca os valores de duas variáveis de quem a chama. Comece com 3 e 8 e mostre os dois depois da chamada.

```hint
A função precisa dos endereços, então seus parâmetros são `*i32`. Guarde um valor em uma variável enquanto muda o primeiro.
```

```isimud solution
```

```output
```

## Inverta um array

Escreva uma função que recebe uma view e põe os elementos dela na ordem contrária, sem um segundo array. Use-a com `[1, 2, 3, 4, 5]`.

```hint
Troque o primeiro com o último, depois o segundo com o penúltimo, e pare no meio.
```

```isimud solution
```

```output
```

## Pegue memória e devolva

Pegue espaço para dez números com `std.memory`, preencha-o com os quadrados de 0 a 9 e mostre a soma deles. A memória precisa ser devolvida.

```hint
Escreva o `defer` com `memory.free` logo depois de `memory.alloc`, para que não seja esquecido.
```

```isimud solution
```

```output
```
