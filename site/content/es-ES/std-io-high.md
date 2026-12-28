<!-- english: f964104dbd98 -->

# std.io en el nivel alto

Lee lo que se escribe en el teclado, y lee y escribe archivos. Impórtala con `import std.io`. Escribir en la pantalla no necesita import: usa [`print` y `println`](libraries.md#always-there).

| Función | Da |
| --- | --- |
| [`io.input(prompt)`](std-io-high.md#input) | `string` |
| [`io.read_line()`](std-io-high.md#read-line) | `string` |
| [`io.read_file(path)`](std-io-high.md#read-file) | `string` |
| [`io.read_lines(path)`](std-io-high.md#read-lines) | `list[string]` |
| [`io.write_file(path, text)`](std-io-high.md#write-file) | |
| [`io.append_file(path, text)`](std-io-high.md#append-file) | |
| [`io.delete_file(path)`](std-io-high.md#delete-file) | |
| [`io.list_folder(path)`](std-io-high.md#list-folder) | `list[string]` |
| [`io.exists`, `create_folder`, `copy_file` y más](std-io-high.md#files-and-folders) | |

Todas pueden fallar, lo que produce un [error](errors.md). Trátalo con `try`, o el programa se detiene y dice qué pasó. Las funciones son las mismas en los niveles [medio](std-io-medium.md) y [bajo](std-io-low.md).

## input

`io.input(prompt: string = "") -> string` escribe una pregunta y devuelve la línea escrita como respuesta, sin el salto de línea. Como en Python, la respuesta siempre es texto. Conviértela para obtener un número:

```isimud
~ "Your name: " => "Tu nombre: "
~ "Your age: " => "Tu edad: "
~ "{name} turns {age + 1} next year" => "{name} cumple {age + 1} el año que viene"
```

```input
```

```output
Tu nombre: Tu edad: Ana cumple 30 el año que viene
```

La salida no muestra lo que se escribió, `Ana` y `29`.

Sin una pregunta, `io.input()` solo espera la línea. Es un error si no hay más entrada, como al final de un archivo enviado al programa con `<`.

## read_line

`io.read_line() -> string` hace lo mismo que `io.input()`, sin pregunta:

```isimud
```

```input
```

```output
```

## read_file

`io.read_file(path: string) -> string` devuelve el texto entero de un archivo:

```isimud
~ "Using the defaults: {error}" => "Se usan los valores por defecto: {error}"
```

```output
Se usan los valores por defecto: cannot read "settings.txt": No such file or directory
```

Una ruta parte de la carpeta en la que se ejecuta el programa. `/` funciona en todos los sistemas. El texto tiene que ser UTF-8.

## read_lines

`io.read_lines(path: string) -> list[string]` devuelve las líneas de un archivo, sin los saltos de línea:

```isimud
~ "bread\nmilk\n" => "pan\nleche\n"
```

```output
- pan
- leche
```

## write_file

`io.write_file(path: string, text: string)` crea un archivo con un texto. Si el archivo existe, el texto reemplaza todo lo que contenía.

```isimud
~ "Buy bread" => "Comprar pan"
~ "Saved" => "Guardado"
```

```output
```

## append_file

`io.append_file(path: string, text: string)` añade un texto al final de un archivo, y crea el archivo si no existe. No añade un salto de línea por su cuenta.

```isimud
~ "started\n" => "empezado\n"
~ "done\n" => "terminado\n"
```

```output
empezado
terminado
```

## delete_file

`io.delete_file(path: string)` borra un archivo. No va a la papelera. Una carpeta no se borra, y da un error.

```isimud
```

```output
```

## list_folder

`io.list_folder(path: string) -> list[string]` devuelve los nombres de los archivos y carpetas de una carpeta, en orden, con las mayúsculas antes que las minúsculas. Usa `"."` para la carpeta en la que se ejecuta el programa.

```isimud
```

```output
```

Los nombres vienen sin la ruta de la carpeta. Para abrir uno, vuelve a ponerla, como en `"photos/{name}"`.

## Archivos y carpetas

| Función | Da | |
| --- | --- | --- |
| `io.exists(path)` | `bool` | Si hay algo ahí. También `is_file`, `is_folder` e `is_link`, para un [enlace](std-os-high.md#links) |
| `io.file_size(path)` | `int` | Cuántos bytes tiene un archivo |
| `io.modified(path)` | `float` | Cuándo cambió por última vez, como lo da [`time.now()`](std-time.md) |
| `io.create_folder(path)` | | Crea una carpeta y las que la contienen. No pasa nada si ya existe |
| `io.delete_folder(path)` | | Borra una carpeta vacía. `io.delete_folder(path, true)` también borra todo lo que contiene |
| `io.rename(from, to)` | | Da a un archivo o carpeta otro nombre o lugar en el mismo disco, y reemplaza un archivo que esté ahí |
| `io.copy_file(from, to)` | | Copia un archivo, y reemplaza uno que esté ahí |
| `io.walk(path)` | `list[string]` | Las rutas de todos los archivos de una carpeta y de las que contiene |
| `io.current_folder()` | `string` | De dónde parten las rutas que no son absolutas |

```isimud
```

```output
```

`exists`, `is_file` e `is_folder` nunca fallan. Borrar una carpeta borra los enlaces que contiene, y no aquello a lo que llevan. [`std.path`](std-path.md) separa y une rutas.

## Lo que todavía falta

Los archivos se leen y se escriben enteros y como texto. Leerlos poco a poco, como bytes, solo es posible en el nivel [bajo](std-io-low.md).
