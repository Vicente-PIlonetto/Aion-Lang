<!-- english: d5be99aac5ad -->

# std.io no nível baixo

Lê o que é digitado, e lê e escreve arquivos. Importe-a com `import std.io`. Escrever na tela não precisa de import: use [`print` e `println`](libraries.md#always-there).

| Função | Dá |
| --- | --- |
| [`io.input(prompt)`](std-io-low.md#input) | `string` |
| [`io.read_line()`](std-io-low.md#read-line) | `string` |
| [`io.read_file(path)`](std-io-low.md#read-file) | `string` |
| [`io.read_lines(path)`](std-io-low.md#read-lines) | `list[string]` |
| [`io.write_file(path, text)`](std-io-low.md#write-file) | |
| [`io.append_file(path, text)`](std-io-low.md#append-file) | |
| [`io.delete_file(path)`](std-io-low.md#delete-file) | |
| [`io.list_folder(path)`](std-io-low.md#list-folder) | `list[string]` |
| [`io.exists`, `create_folder`, `copy_file` e mais](std-io-low.md#files-and-folders) | |
| [`io.open(path)`](std-io-low.md#open) | `io.File` |
| [`io.create(path)`](std-io-low.md#create) | `io.File` |
| [`io.append(path)`](std-io-low.md#append) | `io.File` |
| [`io.stdin()`](std-io-low.md#stdin) | `io.File` |
| [`io.stdout()`](std-io-low.md#stdout) | `io.File` |
| [`io.read(file, into)`](std-io-low.md#read) | `i64` |
| [`io.write(file, bytes)`](std-io-low.md#write) | |
| [`io.close(file)`](std-io-low.md#close) | |

Todas, menos `stdin` e `stdout`, podem falhar, o que lança um [erro](errors.md). Trate-o com `try` e `catch`, ou escreva `throws` na função que as chama, como alguns exemplos daqui fazem em `main`. As funções até `list_folder` são as mesmas nos níveis [alto](std-io-high.md) e [médio](std-io-medium.md). As outras trabalham com [views](arrays.md#views) de bytes, que só este nível tem. Elas precisam da biblioteca do C e de um sistema operacional, então não servem para um kernel. Um arquivo que guarda um texto em uma variável também precisa de [`std.string`](std-string-low.md).

## input

`string io.input(prompt: string = "")` escreve uma pergunta e devolve a linha digitada como resposta. É `print` e [`read_line`](std-io-low.md#read-line) em uma chamada:

```isimud
~ "Your name: " => "Seu nome: "
~ "Hello, {name}!" => "Olá, {name}!"
```

```input
```

```output
Seu nome: Olá, Ana!
```

A pergunta pode ser omitida, como em `io.input()`.

## read_line

`string io.read_line()` espera uma linha do teclado e a devolve, sem a quebra de linha. Para obter um número, converta o texto:

```isimud
~ "Your name: " => "Seu nome: "
~ "Your age: " => "Sua idade: "
~ "{name} turns {age + 1} next year" => "{name} faz {age + 1} no ano que vem"
```

```input
```

```output
Seu nome: Sua idade: Ana faz 30 no ano que vem
```

A saída não mostra o que foi digitado, `Ana` e `29`.

É um erro se não houver mais entrada, como no fim de um arquivo enviado ao programa com `<`.

## read_file

`string io.read_file(path: string)` devolve o texto inteiro de um arquivo:

```isimud
~ "Using the defaults: {error}" => "Usando os valores padrão: {error}"
```

```output
Usando os valores padrão: cannot read "settings.txt": No such file or directory
```

Um caminho parte da pasta em que o programa roda. `/` funciona em todos os sistemas. O texto precisa ser UTF-8.

## read_lines

`list[string] io.read_lines(path: string)` devolve as linhas de um arquivo, sem as quebras de linha:

```isimud
~ "bread\nmilk\n" => "pão\nleite\n"
```

```output
- pão
- leite
```

## write_file

`io.write_file(path: string, text: string)` cria um arquivo com um texto. Se o arquivo existe, o texto substitui tudo o que ele tinha.

```isimud
~ "Buy bread" => "Comprar pão"
~ "Saved" => "Salvo"
```

```output
```

## append_file

`io.append_file(path: string, text: string)` adiciona um texto ao fim de um arquivo, e cria o arquivo se ele não existir. Não adiciona uma quebra de linha por conta própria.

```isimud
~ "started\n" => "começou\n"
~ "done\n" => "terminou\n"
```

```output
começou
terminou
```

## delete_file

`io.delete_file(path: string)` apaga um arquivo. Ele não vai para a lixeira. Uma pasta não é apagada e dá um erro.

```isimud
```

```output
```

## list_folder

`list[string] io.list_folder(path: string)` devolve os nomes dos arquivos e pastas em uma pasta, em ordem, com letras maiúsculas antes das minúsculas. Use `"."` para a pasta em que o programa roda.

```isimud
```

```output
```

Os nomes vêm sem o caminho da pasta. Para abrir um deles, coloque-o de volta, como em `"photos/{name}"`.

## open

`io.File io.open(path: string)` abre um arquivo para lê-lo aos poucos, desde o início. Diferente de [`read_file`](std-io-low.md#read-file), isso funciona para arquivos que não cabem na memória ou que não são texto. Este programa copia um com um buffer de 4 KiB:

```isimud
~ "Buy bread\n" => "Comprar pão\n"
```

```output
Comprar pão
```

Uma cópia de um `io.File` é o mesmo arquivo aberto. Usá-lo depois de fechado é um erro, e nada pior.

## create

`io.File io.create(path: string)` cria um arquivo para escrevê-lo aos poucos. Se o arquivo existe, tudo o que ele tinha se perde.

## append

`io.File io.append(path: string)` abre um arquivo para escrever depois do fim, e o cria se não existir.

## stdin

`io.File io.stdin()` é o que é digitado, ou o que é enviado ao programa com `<` ou `|`.

## stdout

`io.File io.stdout()` é onde `print` escreve. O que os dois escrevem fica em ordem.

## read

`i64 io.read(from: io.File, into: []u8)` coloca os próximos bytes de um arquivo em uma view e devolve quantos foram. Podem ser menos do que cabem na view. Zero significa que o arquivo acabou. De `stdin`, dá no máximo uma linha por vez, com a quebra de linha.

```isimud
~ "You wrote: " => "Você escreveu: "
```

```input
```

```output
Você escreveu: hello
```

Os bytes podem ser qualquer coisa, inclusive meia letra no fim da view. Nada confere se são texto.

## write

`io.write(to: io.File, bytes: []u8)` escreve todos os bytes de uma view. Eles podem só chegar ao disco quando o arquivo é fechado.

## close

`io.close(opened: io.File)` fecha um arquivo. Pode falhar se o disco estiver cheio, pois é aí que os últimos bytes são escritos. Use `defer io.close(file)` logo depois de abri-lo, para que rode seja como for que a função termine.

## Arquivos e pastas

| Função | Dá | |
| --- | --- | --- |
| `io.exists(path)` | `bool` | Se há algo ali. Também `is_file`, `is_folder` e `is_link`, para um [link](std-os-low.md#links) |
| `io.file_size(path)` | `i64` | Quantos bytes um arquivo tem |
| `io.modified(path)` | `f64` | Quando mudou pela última vez, no formato de [`time.now()`](std-time.md) |
| `io.create_folder(path)` | | Cria uma pasta e as que ficam em volta dela. Nada acontece se ela já existir |
| `io.delete_folder(path)` | | Apaga uma pasta vazia. `io.delete_folder(path, true)` também apaga tudo o que há nela |
| `io.rename(from, to)` | | Dá a um arquivo ou pasta outro nome ou lugar no mesmo disco, e substitui um arquivo que esteja lá |
| `io.copy_file(from, to)` | | Copia um arquivo, e substitui um que esteja lá |
| `io.walk(path)` | `list[string]` | Os caminhos de todos os arquivos em uma pasta e nas que ficam dentro dela |
| `io.current_folder()` | `string` | De onde partem os caminhos que não são absolutos |

```isimud
~ "la la" => "lá lá"
```

```output
["music/copy.txt", "music/rock/song.txt"]
true 7
false
```

`exists`, `is_file` e `is_folder` nunca falham. Apagar uma pasta apaga os links nela, e não aquilo a que eles levam. [`std.path`](std-path.md) separa e junta caminhos.

## O que ainda falta

Ainda não há como ir para outro lugar em um arquivo aberto.
