<!-- english: 939e2d90769f -->

# std.path no nível baixo

Separa e junta os caminhos de arquivos. Só olha o texto deles: os arquivos não precisam existir. Importe-a com `import std.path`. Ela tem as mesmas funções nos níveis [alto](std-path-high.md) e [médio](std-path-medium.md).

| Função | Dá | |
| --- | --- | --- |
| `path.name(path)` | `string` | O que vem por último, como `song.mp3` em `music/song.mp3` |
| `path.folder(path)` | `string` | O que vem antes do nome, como `music` |
| `path.stem(path)` | `string` | O nome sem a extensão, como `song` |
| `path.extension(path)` | `string` | O que vem depois do último ponto do nome, como `mp3` |
| `path.join(first, second)` | `string` | Um caminho dentro de outro. Se o segundo for absoluto, ele é o resultado |
| `path.is_absolute(path)` | `bool` | Se começa na raiz de um disco |
| `path.absolute(path)` | `string` | O caminho a partir da raiz |

Só `absolute` pode falhar, o que lança um [erro](errors.md). Um arquivo que cita o tipo `string` também precisa de [`std.string`](std-string-low.md).

## Exemplo

`/` separa pastas em todos os sistemas. No Windows, `\` também, e um caminho pode começar com um disco, como em `C:/music`.

```isimud
```

```output
```

Para ver o que há no disco, use [`std.io`](std-io.md).
