<!-- english: ac5f83ca58fc -->

# std.io en el nivel medio

Lee lo que se escribe en el teclado, y lee y escribe archivos. Impórtala con `import std.io`. Escribir en la pantalla no necesita import: usa [`print` y `println`](libraries.md#always-there).

| Función | Da |
| --- | --- |
| [`io.input(prompt)`](std-io-medium.md#input) | `string` |
| [`io.read_line()`](std-io-medium.md#read-line) | `string` |
| [`io.read_file(path)`](std-io-medium.md#read-file) | `string` |
| [`io.read_lines(path)`](std-io-medium.md#read-lines) | `list[string]` |
| [`io.write_file(path, text)`](std-io-medium.md#write-file) | |
| [`io.append_file(path, text)`](std-io-medium.md#append-file) | |
| [`io.delete_file(path)`](std-io-medium.md#delete-file) | |
| [`io.list_folder(path)`](std-io-medium.md#list-folder) | `list[string]` |
| [`io.exists`, `create_folder`, `copy_file` y más](std-io-medium.md#files-and-folders) | |

Todas pueden fallar, lo que lanza un [error](errors.md). Trátalo con `try` y `catch`, o escribe `throws` en la función que las llama, como hacen en `main` algunos ejemplos de aquí. Las funciones son las mismas en los niveles [alto](std-io-high.md) y [bajo](std-io-low.md). Un archivo que guarda un texto en una variable también necesita [`std.string`](std-string-medium.md).

## input

`string io.input(prompt: string = "")` escribe una pregunta y devuelve la línea escrita como respuesta. Es `print` y [`read_line`](std-io-medium.md#read-line) en una llamada:

```isimud
~ "Your name: " => "Tu nombre: "
~ "Hello, {name}!" => "¡Hola, {name}!"
```

```input
```

```output
Tu nombre: ¡Hola, Ana!
```

La pregunta se puede omitir, como en `io.input()`.

## read_line

`string io.read_line()` espera una línea del teclado y la devuelve, sin el salto de línea. Para obtener un número, convierte el texto:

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

Es un error si no hay más entrada, como al final de un archivo enviado al programa con `<`.

## read_file

`string io.read_file(path: string)` devuelve el texto entero de un archivo:

```isimud
~ "Using the defaults: {error}" => "Se usan los valores por defecto: {error}"
```

```output
Se usan los valores por defecto: cannot read "settings.txt": No such file or directory
```

Una ruta parte de la carpeta en la que se ejecuta el programa. `/` funciona en todos los sistemas. El texto tiene que ser UTF-8.

## read_lines

`list[string] io.read_lines(path: string)` devuelve las líneas de un archivo, sin los saltos de línea:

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

`list[string] io.list_folder(path: string)` devuelve los nombres de los archivos y carpetas de una carpeta, en orden, con las mayúsculas antes que las minúsculas. Usa `"."` para la carpeta en la que se ejecuta el programa.

```isimud
```

```output
```

Los nombres vienen sin la ruta de la carpeta. Para abrir uno, vuelve a ponerla, como en `"photos/{name}"`.

## Archivos y carpetas

| Función | Da | |
| --- | --- | --- |
| `io.exists(path)` | `bool` | Si hay algo ahí. También `is_file`, `is_folder` e `is_link`, para un [enlace](std-os-medium.md#links) |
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
