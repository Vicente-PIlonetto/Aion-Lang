<!-- english: a3ab68558fed -->

# std.os.linux no nível médio

Para o que só o Linux tem: os programas, os discos e o kernel dele. Importe-a com `import std.os.linux`. Ela tem as mesmas funções nos níveis [alto](std-os-linux-high.md) e [baixo](std-os-linux-low.md).

| Função | Dá | |
| --- | --- | --- |
| `linux.release()` | `map[string, string]` | O que `/etc/os-release` diz sobre a distribuição, como `ID` e `VERSION_ID` |
| `linux.programs()` | `list[Program]` | Os programas em execução, até onde este pode vê-los |
| `linux.send_signal(id, signal)` |  | Envia um sinal a um programa. Sem um número é 15, que pede que ele termine |
| `linux.mounts()` | `list[Mount]` | Os discos em uso, e a pasta de cada um |
| `linux.load()` | `Load` | Quantos programas queriam um processador ao mesmo tempo, em média |
| `linux.uptime()` | `float` | Os segundos desde que o sistema iniciou |
| `linux.setting(name)` | `string` | Uma configuração do kernel, pelo nome dela no `sysctl` |
| `linux.is_root()` | `bool` | Se o programa tem os direitos de `root` |

| De um `Program` | Dá | |
| --- | --- | --- |
| `id` | `int` | O número dele |
| `parent` | `int` | O número de quem o iniciou, ou 0 |
| `name` | `string` | O nome dele. O kernel guarda 15 caracteres |
| `state` | `string` | `R` se está rodando, `S` ou `D` se espera, `T` se está parado, `Z` se terminou |
| `memory` | `int` | Os bytes que ele tem na memória |

| De um `Mount` | Dá | |
| --- | --- | --- |
| `device` | `string` | O disco, como `/dev/sda1` |
| `folder` | `string` | Onde estão os arquivos dele |
| `kind` | `string` | Como ele os guarda, como `ext4` |
| `is_read_only` | `bool` | Se ninguém pode escrever nele |

| De um `Load` | Dá | |
| --- | --- | --- |
| `one_minute` | `float` | No último minuto |
| `five_minutes` | `float` | Nos últimos cinco |
| `fifteen_minutes` | `float` | Nos últimos quinze |

Em outros sistemas todas estas funções falham, o que lança um [erro](errors.md): a função que as chama tem `throws`, ou trata o erro com `try`. Um arquivo que usa o tipo `string` também precisa de [`std.string`](std-string-medium.md). O programa ainda compila lá, então um mesmo programa pode servir para todos os sistemas. Pergunte antes a [`os.name()`](std-os-medium.md):

```isimud
~ "Found this program: => "Este programa apareceu:
~ "This needs Linux" => "Isto precisa do Linux"
```

```output
Este programa apareceu: true
Linux
```

## Sinais

`send_signal` só alcança os programas do mesmo usuário, a não ser que este seja `root`. Os números que os programas mais usam:

| Número | Pede para |
| --- | --- |
| 1 | ler as configurações de novo, em muitos serviços |
| 2 | parar, como faz o Ctrl+C |
| 9 | nada: o kernel encerra o programa na hora |
| 15 | terminar, depois de salvar o que precisa |

Para perceber um sinal desses no seu próprio programa, use [`os.should_stop()`](std-os-medium.md#stop).

## Limites

- Um programa pode terminar entre o momento em que é listado e o que você faz depois, e outro pode ficar com o número dele.
- Alguns sistemas escondem os programas de outros usuários.
- Sistemas pequenos podem não ter `/etc/os-release`, e então `release` falha.
