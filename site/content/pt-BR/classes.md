<!-- english: 62d96a1209b0 -->

# Classes

Uma classe cria objetos: valores com campos e com funções próprias, chamadas métodos. Um método recebe o objeto como `self`:

<!-- high -->

```isimud
~ "apples" => "maçãs"
```

```output
5 maçãs
```

<!-- medium -->

```isimud
~ "apples" => "maçãs"
```

```output
5 maçãs
```

<!-- low -->

```isimud
```

```output
```

<!-- all -->

Um campo com um valor depois de `=` pode ser omitido quando o objeto é criado.

## Objetos são compartilhados

É isso que diferencia uma classe de uma [struct](structs.md). Outra variável, uma lista ou uma função que recebe um objeto recebe o mesmo, não uma cópia:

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

`==` diz se os dois são o mesmo objeto. Use uma struct para um valor, como um ponto ou uma data, e uma classe para algo que muda e que várias partes de um programa usam, como uma conta.

## Crie um objeto com init

`init` roda quando um objeto é criado. Ele recebe os valores entre parênteses e precisa dar um valor a cada campo:

<!-- high -->

```isimud
~ "a deposit cannot be negative" => "um depósito não pode ser negativo"
~ "{account.owner} has {account.balance}" => "{account.owner} tem {account.balance}"
```

```output
Ana tem 50.0
um depósito não pode ser negativo
```

<!-- medium -->

```isimud
~ "{account.owner} has {account.balance}" => "{account.owner} tem {account.balance}"
```

```output
Ana tem 50.0
```

<!-- low -->

```isimud
~ "{account.number} has {account.balance}" => "{account.number} tem {account.balance}"
```

```output
7 tem 50
```

<!-- all -->

Sem um `init`, os campos são passados pelo nome, como no primeiro exemplo.

## Esconda o que há dentro

Um membro `private` é só para os métodos da classe. Assim, nada mais pode deixar um objeto em um estado sem sentido:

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

| Palavra | Quem pode usar o membro |
| --- | --- |
| `private` | A classe |
| `protected` | A classe e as que a [estendem](inheritance.md) |
| nenhuma | O arquivo inteiro |
| `public` | Outros arquivos também |

Métodos e `init` também podem ter essas palavras.

## Funções e constantes da classe

Uma função em uma classe que não recebe `self` pertence à classe, e não a um objeto. É um bom lugar para outro jeito de criar um, muitas vezes chamado de fábrica:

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

## Um objeto ou nada

`Node?` é o tipo de uma variável que guarda um `Node` ou `null`. É assim que objetos formam correntes e árvores:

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

Um campo assim começa como `null` se não receber um valor. Usar um `null` como objeto para o programa com um [pânico](errors.md) que indica a linha.

## Quando um objeto acaba

Um objeto é liberado assim que nada mais leva a ele. `drop` roda logo antes, para fechar ou devolver o que o objeto tem:

<!-- high -->

```isimud
~ "{self.name} closes" => "{self.name} fecha"
~ "The front door" => "A porta da frente"
~ "inside" => "dentro"
~ "outside" => "fora"
```

```output
dentro
A porta da frente fecha
fora
```

<!-- medium -->

```isimud
~ "{self.name} closes" => "{self.name} fecha"
~ "The front door" => "A porta da frente"
~ "inside" => "dentro"
~ "outside" => "fora"
```

```output
dentro
A porta da frente fecha
fora
```

<!-- low -->

```isimud
~ "door {self.number} closes" => "a porta {self.number} fecha"
~ "inside" => "dentro"
~ "outside" => "fora"
```

```output
dentro
a porta 3 fecha
fora
```

<!-- all -->

Objetos também podem levar de volta a si mesmos, como um pai que tem filhos, que têm o pai. O Isimud também os encontra e libera, mas depois: quando há muitos objetos ou quando o programa termina. Se o momento de um `drop` importa, coloque `null` em um dos lados antes.
