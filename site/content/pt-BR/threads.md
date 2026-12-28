<!-- english: 28eb2c3ff1f2 -->

# Threads

Uma thread executa uma parte do programa ao lado das outras, em outro núcleo do processador se houver um. Use threads para cálculos longos, ou para que um arquivo lento não segure o resto.

## Comece e espere

`async` antes de uma chamada a executa em uma thread nova, e o programa segue na hora. Isso dá uma tarefa. `await` espera a tarefa e dá o resultado:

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

- Qualquer função ou método de Isimud pode rodar em uma thread. Não precisa de nenhuma palavra especial onde é declarado.
- Os argumentos são calculados antes de a thread começar.
- O tipo de uma tarefa tem o do resultado entre colchetes, como em `Task[string]`, ou `Task[void]` sem resultado.
<!-- medium low -->

- Qualquer tarefa pode falhar, então `await` precisa de um `try` em volta ou de uma função com `throws`.

<!-- all -->

- Esperar de novo uma tarefa dá de novo o resultado dela.
- O programa espera todas as suas threads antes de terminar.
- Cada tarefa é uma thread do sistema operacional. Dezenas ou centenas funcionam bem; dezenas de milhares, não.

Para começar várias, guarde as tarefas em uma lista:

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

## Cada thread tem os próprios valores

O que uma thread recebe é uma cópia, inclusive objetos. Uma mudança em uma thread não é vista em outra, então o resultado é o jeito de devolver algo:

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

- Copiar uma lista grande demora, então passe a uma thread só a parte de que ela precisa.
- Um objeto com `drop` não pode ir para outra thread, pois as duas cópias o executariam. Crie-o na thread que o usa.

<!-- low -->

- Um ponteiro é copiado, mas não aquilo a que ele leva. Duas threads que usam a mesma memória ao mesmo tempo são um erro que o compilador não encontra.

<!-- all -->

O compilador não deixa uma thread usar uma variável de fora das funções que possa mudar:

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

## Compartilhe um valor

`Shared(value)` guarda um valor que várias threads podem usar. `lock` o pega durante um bloco, e outras threads que o queiram esperam até o bloco terminar:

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

- `n` é o próprio valor. O que o bloco muda fica lá para o próximo, mesmo que o bloco termine com `return` ou um erro.
- `total.get()` dá uma cópia, e `total.set(5)` coloca outro valor. Entre um `get` e um `set`, outra thread pode mudá-lo, então use `lock` para um valor que depende do antigo.
- Deixe o bloco curto, pois as outras esperam. Usar o mesmo valor de novo dentro do próprio `lock` termina o programa com um pânico.

## Envie valores

Um `Channel` leva valores de uma thread a outra, na ordem em que foram enviados. `for` os percorre conforme chegam, até o canal ser fechado:

<!-- high -->

```isimud
~ "{order} is ready" => "{order} está pronto"
~ "soup" => "sopa"
~ "rice" => "arroz"
~ "cake" => "bolo"
```

```output
sopa está pronto
arroz está pronto
bolo está pronto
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

- `receive()` espera um valor. Falha com um erro se o canal estiver fechado e não tiver mais nenhum.
- `Channel[int](10)` guarda até 10 valores, e `send` espera enquanto ele estiver cheio. Sem um número, não há limite.
- Várias threads podem enviar e receber em um canal. Cada valor vai para só uma delas.
- Enviar para um canal fechado é um defeito no programa, então causa um pânico.

## Erros em uma thread

Um erro não se perde. Ele aparece onde a tarefa é esperada:

<!-- high -->

```isimud
~ "a name is missing" => "falta um nome"
~ "data of {name}" => "dados de {name}"
~ "Sorry: {error}" => "Desculpe: {error}"
```

```output
dados de ana
Desculpe: falta um nome
```

<!-- medium -->

```isimud
~ "the number is odd" => "o número é ímpar"
~ "Sorry: {error}" => "Desculpe: {error}"
```

```output
Desculpe: o número é ímpar
```

<!-- low -->

```isimud
~ "the number is odd" => "o número é ímpar"
~ "Sorry: {error}" => "Desculpe: {error}"
```

```output
Desculpe: o número é ímpar
```

<!-- all -->

- Se nada espera uma tarefa que falhou, o programa termina como com qualquer erro que nada trata.
- Um pânico em uma thread termina o programa inteiro.
- Se todas as threads esperam por outra, nenhuma consegue continuar. O programa então termina com um pânico que diz isso.
