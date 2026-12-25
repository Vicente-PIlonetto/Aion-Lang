<!-- english: addf8e2152ab -->

# Funções

<!-- high -->

Uma função lista seus parâmetros, aqui com os tipos. `return` dá o resultado:

<!-- medium low -->

Uma função lista seus parâmetros com os tipos. O tipo do resultado vem antes do nome, como em C, e `return` dá o resultado:

<!-- high -->

```aion
~ "Hello, {name}!" => "Olá, {name}!"
```

```output
42
Olá, Ana!
```

<!-- medium -->

```aion
~ "Hello, {name}!" => "Olá, {name}!"
```

```output
42
Olá, Ana!
```

<!-- low -->

```aion
~ "Hello, {name}!" => "Olá, {name}!"
```

```output
42
Olá, Ana!
```

<!-- all -->

A ordem das funções em um arquivo não importa.

<!-- high -->

## O tipo do resultado

O primeiro `return` decide o tipo do resultado, e os outros precisam concordar. Você também pode escrevê-lo depois de `->`, o que ajuda quem lê a função e permite que ela devolva números inteiros como `float`:

```aion
```

```output
```

Uma função sem um `return` com valor não devolve nada. Se o tipo de todos os `return` depende da própria função, ele precisa ser escrito.

<!-- medium low -->

Uma função sem tipo não devolve nada, como `greet`.

<!-- all -->

## Todo caminho precisa devolver um valor

Uma função com resultado precisa devolver um, seja qual for o caminho que ela tome. O compilador confere isso:

<!-- high -->

```aion error
```

```output
```

<!-- medium -->

```aion error
```

```output
```

<!-- low -->

```aion error
```

```output
```

<!-- high -->

## Parâmetros são variáveis

Uma função pode mudar seus parâmetros. Isso nunca afeta quem a chamou, que mantém os próprios valores:

```aion
```

```output
```

<!-- medium low -->

## Parâmetros não mudam

Um parâmetro não pode mudar. Copie-o para um `var` para trabalhar com ele, o que nunca afeta quem chamou a função:

<!-- medium -->

```aion
```

```output
```

<!-- low -->

```aion
```

```output
```

<!-- all -->

## Parâmetros com um valor padrão

Dê a um parâmetro um valor padrão com `=`, e as chamadas podem omiti-lo:

<!-- high -->

```aion
~ "Hello" => "Olá"
~ "Hi" => "Oi"
```

```output
Olá, Ana!
Oi, Bia!
Oi, Bia!
```

<!-- medium -->

```aion
~ "Hi" => "Oi"
~ "Hello" => "Olá"
```

```output
Olá, Ana!
Oi, Bia!
Oi, Bia!
```

<!-- low -->

```aion
~ "Hi" => "Oi"
~ "Hello" => "Olá"
```

```output
Olá, Ana!
Oi, Bia!
Oi, Bia!
```

<!-- all -->

Um valor padrão é um número, `true`, `false`, um texto, ou uma lista ou mapa deles, como `[]`. Os parâmetros que têm um vêm por último.

## Argumentos com nome

Um argumento pode levar o nome do seu parâmetro. Isso diz para que serve um valor e alcança um parâmetro sem passar os anteriores:

<!-- high -->

```aion
~ "Hello" => "Olá"
~ "Hi" => "Oi"
```

```output
Olá, Ana!
Oi, Bia.
```

<!-- medium -->

```aion
~ "Hi" => "Oi"
~ "Hello" => "Olá"
```

```output
Olá, Ana!
Oi, Bia.
```

<!-- low -->

```aion
~ "Hi" => "Oi"
~ "Hello" => "Olá"
```

```output
Olá, Ana!
Oi, Bia.
```

<!-- all -->

Os nomes funcionam para funções, métodos e o `init` de uma classe. Eles vêm depois dos argumentos sem nome e na ordem dos parâmetros, já que os argumentos são calculados na ordem em que são escritos.

<!-- high -->

## Parâmetros sem tipo

Omita o tipo de um parâmetro, e a função aceita valores de qualquer tipo com que seu corpo consiga trabalhar:

```aion
```

```output
```

Os tipos ainda são conferidos antes de o programa rodar. Quando uma chamada não serve, o erro diz o que cada parâmetro era:

```aion error
```

```output
```

O compilador faz uma versão da função para cada combinação de tipos com que ela é chamada, então omitir os tipos não deixa o programa mais lento.

<!-- all -->

## Público e privado

Uma função é privada: só o próprio arquivo pode usá-la. Coloque `public` antes dela para usá-la em [outros arquivos](modules.md), como em `public fn`. Escrever `private fn` é o mesmo que omitir, e diz que foi de propósito. Structs, enums e os campos de structs funcionam da mesma forma.

## Recursão

Uma função pode chamar a si mesma. Se ela nunca parar, o programa termina com uma mensagem clara em vez de travar:

<!-- high -->

```aion panic
```

```output
```

<!-- medium -->

```aion panic
```

```output
```

<!-- low -->

```aion panic
```

```output
```
