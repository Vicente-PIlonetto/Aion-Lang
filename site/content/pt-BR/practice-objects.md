<!-- english: 621e3a82c515 -->

# Pratique: objetos

Atividades sobre tuplas, métodos, classes, interfaces e tipos entre colchetes.

Escreva cada programa em um arquivo e inicie-o com `aion run`. Compare o que ele mostra com o que está aqui, e só então veja a solução. Há outros bons jeitos de escrever a maioria deles.

O que você termina fica guardado neste navegador.

## Compartilhado ou copiado

<!-- high -->

```aion predict
```

```output
```

<!-- medium -->

```aion predict
```

```output
```

<!-- low -->

```aion predict
```

```output
```

<!-- all -->

## Qual método roda

<!-- high -->

```aion predict
~ "machine" => "máquina"
~ "the {self.name()} starts" => "{self.name()}: ligando"
~ "robot" => "robô"
```

```output
máquina: ligando
robô: ligando
```

<!-- medium -->

```aion predict
~ "machine" => "máquina"
~ "the {self.name()} starts" => "{self.name()}: ligando"
~ "robot" => "robô"
```

```output
máquina: ligando
robô: ligando
```

<!-- low -->

```aion predict
~ "{self.arms()} arms start" => "{self.arms()} braços ligando"
```

```output
0 braços ligando
2 braços ligando
```

<!-- all -->

## O menor e o maior

Escreva uma função que percorre uma lista de números uma vez e devolve o menor e o maior. Use-a com `[4, 19, 7, 12]`.

```hint
Devolva uma tupla. Comece com o primeiro elemento como os dois.
```

<!-- high -->

```aion solution
~ "from {low} to {high}" => "de {low} a {high}"
```

```output
de 4 a 19
```

<!-- medium -->

```aion solution
~ "from {low} to {high}" => "de {low} a {high}"
```

```output
de 4 a 19
```

<!-- low -->

```aion solution
~ "from {low} to {high}" => "de {low} a {high}"
```

```output
de 4 a 19
```

<!-- all -->

## Uma conta que nunca fica abaixo de zero

Escreva uma classe para uma conta com um saldo que nada mais pode mudar. Ela tem um método para depositar e um para sacar, que se recusa a tirar mais do que há. Deposite 100, saque 30 e depois tente sacar 500.

```hint
Deixe o saldo `private`. O método de sacar pode devolver um `bool` que diz se deu certo.
```

<!-- high -->

```aion solution
~ "The balance is {self.balance}" => "O saldo é {self.balance}"
```

```output
true
false
O saldo é 70
```

<!-- medium -->

```aion solution
~ "The balance is {self.balance}" => "O saldo é {self.balance}"
```

```output
true
false
O saldo é 70
```

<!-- low -->

```aion solution
~ "The balance is {self.balance}" => "O saldo é {self.balance}"
```

```output
true
false
O saldo é 70
```

<!-- all -->

## Uma fila para qualquer tipo

Em uma fila, quem chega primeiro sai primeiro. Escreva uma classe que recebe um tipo e tem métodos para entrar, para sair e para dizer quantos esperam. Faça 1, 2 e 3 entrarem e dois deles saírem.

```hint
Guarde os elementos em uma lista privada. `items.pop(0)` tira o primeiro e o devolve.
```

<!-- high -->

```aion solution
~ "{queue.size()} still waits" => "{queue.size()} ainda espera"
```

```output
1
2
1 ainda espera
```

<!-- medium -->

```aion solution
~ "{queue.size()} still waits" => "{queue.size()} ainda espera"
```

```output
1
2
1 ainda espera
```

<!-- low -->

```aion solution
~ "{queue.size()} still waits" => "{queue.size()} ainda espera"
```

```output
1
2
1 ainda espera
```

<!-- all -->

## Uma árvore que ordena

Em uma árvore de busca, os valores menores ficam à esquerda de um nó, e os outros, à direita. Escreva uma classe para os nós com um método que adiciona um valor e um que mostra todos em ordem. Adicione 5, 2, 8, 1 e 9.

```hint
Os campos são `left: Node?` e `right: Node?`. Para mostrar em ordem, mostre o que está à esquerda, depois o valor, depois o que está à direita.
```

<!-- high -->

```aion solution
```

```output
```

<!-- medium -->

```aion solution
```

```output
```

<!-- low -->

```aion solution
```

```output
```

<!-- all -->

Para programas maiores, leia os [exemplos](examples.md) e mude-os.
