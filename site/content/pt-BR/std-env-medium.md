<!-- english: 38f6a7b52410 -->

# std.env no nível médio

Diz com o que um programa foi iniciado e o que o sistema lhe informa. Importe-a com `import std.env`.

| Função | Dá |
| --- | --- |
| [`env.args()`](std-env-medium.md#args) | `list[string]` |
| [`env.get(name, otherwise)`](std-env-medium.md#get) | `string` |
| [`env.has(name)`](std-env-medium.md#get) | `bool` |
| [`env.set(name, value)`](std-env-medium.md#set) |  |
| [`env.remove(name)`](std-env-medium.md#set) |  |

As funções são as mesmas nos níveis [alto](std-env-high.md) e [baixo](std-env-low.md).

## args

`list[string] env.args()` devolve o que foi escrito depois do nome do programa, sem o próprio nome. Os elementos são textos, então um arquivo que cita o tipo deles também importa [`std.string`](std-string-medium.md).

```isimud
~ "nobody" => "ninguém"
~ "Hello, {name}!" => "Olá, {name}!"
```

```arguments
```

```output
Olá, Ana!
Olá, João Silva!
```

Um programa feito com `isimud build` os recebe do mesmo jeito, como em `build/main Ana "João Silva"`.

- A lista fica vazia se não houver nenhum. Confira o tamanho antes de pegar um elemento.
- Para obter um número de um deles, converta-o: `int(env.args()[0])`. Isso pode falhar, como toda conversão de um texto.
- Um argumento que não é texto UTF-8, o que alguns sistemas permitem, é um pânico.

## get

`env.get(name)` devolve o que uma variável do sistema contém, como `PATH`. Se ela não existir, devolve o segundo argumento, ou um texto vazio sem ele. `env.has(name)` diz se ela existe.

```isimud
~ "blue" => "azul"
```

```output
azul
false
```

Uma variável com um texto vazio existe: `has` dá `true`, e `get`, o texto vazio.

## set

`env.set(name, value)` muda uma variável, e `env.remove(name)` a remove:

```isimud
~ "green" => "verde"
~ "blue" => "azul"
```

```output
verde
azul
```

- Isso vale para o próprio programa e para os que ele [inicia](std-process-medium.md) depois. O terminal mantém as dele.
- Um nome vazio ou com um `=` é um [erro](errors.md).
- Em um programa com [threads](threads.md), mude variáveis antes de a primeira thread começar. Bibliotecas de C podem lê-las a qualquer momento.
