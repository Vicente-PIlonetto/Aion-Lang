<!-- english: 24a349a7844f -->

# Pratique: o básico

Atividades curtas sobre variáveis, laços e funções. As primeiras perguntam o que um programa mostra. As outras pedem que você escreva um.

Escreva cada programa em um arquivo e inicie-o com `isimud run`. Compare o que ele mostra com o que está aqui, e só então veja a solução. Há outros bons jeitos de escrever a maioria deles.

O que você termina fica guardado neste navegador.

## Siga um laço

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

## Divida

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

## Saia de um laço

<!-- high -->

```isimud predict
~ "end {n}" => "fim {n}"
```

```output
3
9
fim 12
```

<!-- medium -->

```isimud predict
~ "end {n}" => "fim {n}"
```

```output
3
9
fim 12
```

<!-- low -->

```isimud predict
~ "end {n}" => "fim {n}"
```

```output
3
9
fim 12
```

<!-- all -->

## Cumprimente alguém

Guarde um nome e uma idade em variáveis e use os dois em uma frase. A idade no ano que vem precisa ser calculada.

```hint
Um cálculo pode ficar dentro das `{ }` de um texto.
```

<!-- high -->

```isimud solution
~ "Hello, {name}! Next year you will be {age + 1}." => "Olá, {name}! No ano que vem você terá {age + 1}."
```

```output
Olá, Ana! No ano que vem você terá 21.
```

<!-- medium -->

```isimud solution
~ "Hello, {name}! Next year you will be {age + 1}." => "Olá, {name}! No ano que vem você terá {age + 1}."
```

```output
Olá, Ana! No ano que vem você terá 21.
```

<!-- low -->

```isimud solution
~ "Hello, {name}! Next year you will be {age + 1}." => "Olá, {name}! No ano que vem você terá {age + 1}."
```

```output
Olá, Ana! No ano que vem você terá 21.
```

<!-- all -->

## Some os números pares

Some todos os números pares de 1 a 100, com o 100 incluído.

```hint
`1..=100` inclui o 100. Um número é par se o resto da divisão dele por 2 é 0.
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

## FizzBuzz

Conte de 1 a 15. Mostre `Fizz` no lugar dos múltiplos de 3, `Buzz` no lugar dos múltiplos de 5 e `FizzBuzz` para os múltiplos dos dois.

```hint
Teste primeiro se é múltiplo dos dois. Depois de um `if` verdadeiro, os seguintes não são testados.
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

## Converta temperaturas

Escreva uma função que transforma graus Celsius em Fahrenheit: multiplique por 1.8 e some 32. Chame-a com 0, 20 e 100.

```hint
Com um parâmetro de um tipo com fração, `20` funciona como argumento.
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

## Fibonacci

Cada número desta sequência é a soma dos dois anteriores, e ela começa com 0 e 1. Mostre os dez primeiros, um em cada linha.

```hint
Duas variáveis bastam: o número atual e o próximo. Guarde a soma deles em uma terceira antes de mudá-las.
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

Quando estas ficarem fáceis, siga para [dados](practice-data.md).
