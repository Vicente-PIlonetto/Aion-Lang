<!-- english: 8e8640c687e0 -->

# std.path en el nivel medio

Separa y une las rutas de archivos. Solo mira su texto: los archivos no tienen que existir. Impórtala con `import std.path`. Tiene las mismas funciones en los niveles [alto](std-path-high.md) y [bajo](std-path-low.md).

| Función | Da | |
| --- | --- | --- |
| `path.name(path)` | `string` | Lo que va al final, como `song.mp3` en `music/song.mp3` |
| `path.folder(path)` | `string` | Lo que va antes del nombre, como `music` |
| `path.stem(path)` | `string` | El nombre sin su extensión, como `song` |
| `path.extension(path)` | `string` | Lo que va después del último punto del nombre, como `mp3` |
| `path.join(first, second)` | `string` | Una ruta dentro de otra. Si la segunda es absoluta, es el resultado |
| `path.is_absolute(path)` | `bool` | Si empieza en la raíz de un disco |
| `path.absolute(path)` | `string` | La ruta desde la raíz |

Solo `absolute` puede fallar, lo que lanza un [error](errors.md). Un archivo que nombra el tipo `string` también necesita [`std.string`](std-string-medium.md).

## Ejemplo

`/` separa carpetas en todos los sistemas. En Windows, `\` también, y una ruta puede empezar con un disco, como en `C:/music`.

```isimud
```

```output
```

Para ver lo que hay en el disco, usa [`std.io`](std-io.md).
