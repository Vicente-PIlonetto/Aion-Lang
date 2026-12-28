<!-- english: 8b70cc94c14c -->

# std.os no nível médio

Informa sobre o computador e o sistema dele, e usa o que a maioria dos sistemas tem. Importe-a com `import std.os`. Ela tem as mesmas funções nos níveis [alto](std-os-high.md) e [baixo](std-os-low.md).

| Função | Dá | |
| --- | --- | --- |
| `os.name()` | `string` | `linux`, `macos` ou `windows` |
| `os.version()` * | `string` | A versão do sistema, como `10.0.22631`. No Linux, a do kernel |
| `os.description()` * | `string` | O nome e a versão para pessoas lerem, como `Ubuntu 24.04.1 LTS` |
| `os.architecture()` | `string` | O processador para o qual o programa foi gerado: `x86_64` ou `aarch64` |
| `os.processors()` | `int` | Quantos processadores o programa pode usar |
| `os.memory()` * | `int` | A memória do computador em bytes |
| `os.free_memory()` * | `int` | Quanto dela os programas ainda podem pegar |
| `os.user()` * | `string` | O nome do usuário |
| `os.computer()` * | `string` | O nome do computador |
| [`os.home_folder()`](std-os-medium.md#folders) * | `string` | A pasta do usuário. Há outras para configurações, dados e mais |
| [`os.can_read(path)`](std-os-medium.md#permissions) | `bool` | Se o programa pode ler um arquivo. Também `can_write` e `can_run` |
| [`os.set_writable(path, allowed)`](std-os-medium.md#permissions) * |  | Muda isso. Também `set_runnable` |
| [`os.create_link(place, target)`](std-os-medium.md#links) * |  | Cria um link para um arquivo ou pasta |
| [`os.link_target(place)`](std-os-medium.md#links) * | `string` | Aonde um link leva |
| [`os.should_stop()`](std-os-medium.md#stop) | `bool` | Se alguém pediu ao programa que pare, como com Ctrl+C |
| [`os.wait_for_stop()`](std-os-medium.md#stop) |  | Espera até isso acontecer |

As marcadas com * podem falhar, o que lança um [erro](errors.md): a função que as chama tem `throws`, ou o trata com `try`. Um arquivo que cita o tipo `string` também precisa de [`std.string`](std-string-medium.md).

```isimud
~ "This computer has enough memory" => "Este computador tem memória suficiente"
~ "Ready to start" => "Tudo pronto para começar"
```

```output
Este computador tem memória suficiente
Tudo pronto para começar
```

As variáveis do sistema ficam em [`std.env`](std-env-medium.md), os arquivos em [`std.io`](std-io-medium.md) e os outros programas em [`std.process`](std-process-medium.md). O que só um sistema tem está em [`std.os.linux`](std-os-linux-medium.md) e [`std.os.windows`](std-os-windows-medium.md).

## Pastas

Cada sistema tem os próprios lugares para os arquivos de programas. Estas funções os encontram, e todas podem falhar:

| Função | Linux | macOS | Windows |
| --- | --- | --- | --- |
| `os.home_folder()` | `/home/ana` | `/Users/ana` | `C:/Users/ana` |
| `os.config_folder()` | `~/.config` | `~/Library/Application Support` | `~/AppData/Roaming` |
| `os.data_folder()` | `~/.local/share` | `~/Library/Application Support` | `~/AppData/Local` |
| `os.cache_folder()` | `~/.cache` | `~/Library/Caches` | `~/AppData/Local` |
| `os.temporary_folder()` | `/tmp` | uma pasta do usuário | `~/AppData/Local/Temp` |

Aqui, `~` representa a pasta do usuário. Alguém pode escolher outras pastas com as variáveis do seu sistema, como `XDG_CONFIG_HOME` no Linux, e as funções as seguem.

Crie nelas uma pasta com o nome do seu programa. Elas podem ainda não existir, e `io.create_folder` cria tudo o que falta:

```isimud
```

```output
```

## Permissões

`can_read`, `can_write` e `can_run` dizem o que o programa pode fazer, e dão `false` se não houver nada ali. Para uma pasta, `can_run` diz se é possível entrar nela. Algo pode mudar logo depois da pergunta, então trate mesmo assim o erro do que você fizer em seguida.

```isimud
~ "Be kind" => "Seja gentil"
```

```output
```

- `set_writable(path, false)` protege um arquivo contra todos, e `true` deixa o dono dele escrever de novo. No Linux, o `root` sempre pode escrever.
- `set_runnable(path, true)` deixa quem pode ler um arquivo iniciá-lo como um programa. No Windows isso falha, pois ali quem decide é o final do nome.
- No Linux e no macOS, as duas falham para um arquivo que o programa não pode ler nem escrever.
- No Windows, `set_writable` não tem efeito sobre o que está em uma pasta.

## Links

Um link é um arquivo que representa outro arquivo ou pasta. `create_link(place, target)` cria um em `place`. Um destino que não é absoluto parte da pasta do link:

```isimud
~ "The second one" => "A segunda"
```

```output
A segunda
version-2.txt
true
```

`io.delete_file` apaga o link e deixa o destino. No Windows, só administradores podem criar links, a não ser que o modo de desenvolvedor esteja ligado.

## Parar

Ctrl+C encerra um programa na hora, no meio do que ele faz. Um programa que chama `should_stop` pode terminar antes:

```isimud
~ "part {part}" => "parte {part}"
~ "saved" => "salvo"
```

```output
parte 1
parte 2
parte 3
salvo
```

- A partir da primeira chamada, Ctrl+C só faz `should_stop` dar `true`. Um segundo Ctrl+C encerra o programa na hora, então um que travou ainda pode ser parado.
- O mesmo vale para quando o sistema pede: `SIGTERM` e `SIGHUP` no Linux e no macOS, e fechar o console no Windows, que espera poucos segundos no máximo.
- O que está esperando continua esperando, como `io.read_line` ou um `time.sleep` longo.
- O próprio `isimud run` termina com Ctrl+C, então o terminal pode ficar pronto antes do programa. Use `isimud build` para um programa assim.
