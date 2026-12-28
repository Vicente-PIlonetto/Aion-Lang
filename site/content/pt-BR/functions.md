<!-- english: 993f9a4d4638 -->

# Funções

<!-- high -->

Uma função lista seus parâmetros, aqui com os tipos. `return` dá o resultado:

<!-- medium low -->

Uma função lista seus parâmetros com os tipos. O tipo do resultado vem antes do nome, como em C, e `return` dá o resultado:

<!-- high -->

```isimud
~ "Hello, {name}!" => "Olá, {name}!"
```

```output
42
Olá, Ana!
```

<!-- medium -->

```isimud
~ "Hello, {name}!" => "Olá, {name}!"
```

```output
42
Olá, Ana!
```

<!-- low -->

```isimud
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

```isimud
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

<!-- high -->

## Parâmetros são variáveis

Uma função pode mudar seus parâmetros. Isso nunca afeta quem a chamou, que mantém os próprios valores:

```isimud
```

```output
```

<!-- medium low -->

## Parâmetros não mudam

Um parâmetro não pode mudar. Copie-o para um `var` para trabalhar com ele, o que nunca afeta quem chamou a função:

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

## Parâmetros com um valor padrão

Dê a um parâmetro um valor padrão com `=`, e as chamadas podem omiti-lo:

<!-- high -->

```isimud
~ "Hello" => "Olá"
~ "Hi" => "Oi"
```

```output
Olá, Ana!
Oi, Bia!
Oi, Bia!
```

<!-- medium -->

```isimud
~ "Hi" => "Oi"
~ "Hello" => "Olá"
```

```output
Olá, Ana!
Oi, Bia!
Oi, Bia!
```

<!-- low -->

```isimud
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

```isimud
~ "Hello" => "Olá"
~ "Hi" => "Oi"
```

```output
Olá, Ana!
Oi, Bia.
```

<!-- medium -->

```isimud
~ "Hi" => "Oi"
~ "Hello" => "Olá"
```

```output
Olá, Ana!
Oi, Bia.
```

<!-- low -->

```isimud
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

```isimud
```

```output
```

Os tipos ainda são conferidos antes de o programa rodar. Quando uma chamada não serve, o erro diz o que cada parâmetro era:

```isimud error
```

```output
```

O compilador faz uma versão da função para cada combinação de tipos com que ela é chamada, então omitir os tipos não deixa o programa mais lento.

<!-- high medium -->

## Funções como valores

Uma função pode ser passada para outra, ou guardada em uma variável ou em um objeto. `fn int(int)` é o tipo de uma que recebe um `int` e retorna outro, e `fn(string)`, o de uma que não retorna nada.

<!-- high -->

Uma função sem nome tem os parâmetros e uma expressão, uma atribuição a um campo de um objeto, como em `fn(text): person.name = text`, ou um `append`, como em `fn(text): names.append(text)`. Se o lugar dela já diz os tipos dos parâmetros, não precisa escrever:

```isimud
```

```output
```

Para mais do que uma expressão, dê um nome à função e passe esse nome. É assim que um objeto guarda o que fazer depois:

```isimud
```

```output
```

<!-- medium -->

Uma função sem nome tem os parâmetros e um bloco. Se o lugar dela já diz os tipos dos parâmetros, não precisa escrever:

```isimud
```

```output
```

O tipo do resultado é o do primeiro `return`.

<!-- high medium -->

Ela tem uma cópia de cada variável que usa, feita no lugar em que foi escrita. Mudar a variável depois não muda a cópia, e a função também não pode mudá-la. Um objeto não é copiado, então o que a função muda nele aparece em todo lugar. Funções não podem ser comparadas nem impressas.

<!-- low -->

## Funções como valores

Uma função sem nome, como `fn(n: i32) { return n + 1 }`, pode ser passada para funções de arquivos dos outros níveis e para [`sort`](lists.md). Ela tem cópias das variáveis que usa. Em arquivos de nível baixo, `fn i32(i32)` é o tipo de um ponteiro para uma função de [C](c-and-rust.md), que não tem cópias.

<!-- all -->

## Público e privado

Uma função é privada: só o próprio arquivo pode usá-la. Coloque `public` antes dela para usá-la em [outros arquivos](modules.md), como em `public fn`. Escrever `private fn` é o mesmo que omitir, e diz que foi de propósito. Structs, enums e os campos de structs funcionam da mesma forma.

## Recursão

Uma função pode chamar a si mesma. Se ela nunca parar, o programa termina com uma mensagem clara em vez de travar:

<!-- high -->

```isimud panic
```

```output
```

<!-- medium -->

```isimud panic
```

```output
```

<!-- low -->

```isimud panic
```

```output
```
