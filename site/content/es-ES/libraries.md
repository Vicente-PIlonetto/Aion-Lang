<!-- english: 3c845d819e0c -->

# Bibliotecas

Una biblioteca es un conjunto de funciones que un programa puede importar. La biblioteca estándar viene con el compilador, así que no hay nada que instalar. Sus módulos empiezan con `std`:

| Módulo | Para |
| --- | --- |
| [`std.db`](std-db.md) | Bases de datos |
| [`std.env`](std-env.md) | Con qué se inició el programa, y variables del sistema |
| [`std.http`](std-http.md) | Hacer peticiones a servidores de la web |
| [`std.io`](std-io.md) | El teclado, archivos y carpetas |
| [`std.javascript`](std-javascript.md) | Usar módulos de JavaScript y TypeScript |
| [`std.math`](std-math.md) | Raíces, ángulos, logaritmos y números enteros |
| [`std.net`](std-net.md) | Conexiones con otros programas |
| [`std.os`](std-os.md) | El equipo, su sistema, permisos y enlaces |
| [`std.os.linux`](std-os-linux.md) | Lo que solo tiene Linux |
| [`std.os.windows`](std-os-windows.md) | Lo que solo tiene Windows |
| [`std.path`](std-path.md) | Las rutas de archivos |
| [`std.process`](std-process.md) | Iniciar otros programas |
| [`std.python`](std-python.md) | Usar módulos de Python |
| [`std.random`](std-random.md) | Números y elecciones al azar |
| [`std.string`](std-string.md) | Texto |
| [`std.time`](std-time.md) | El reloj y las fechas |
| [`std.vytra`](std-vytra.md) | Programas con ventanas |

<!-- low -->

Solo este nivel tiene [`std.memory`](std-memory-low.md), para tomar memoria y devolverla.

<!-- medium low -->

En este nivel, los textos necesitan `import std.string`.

<!-- all -->

Llegarán más módulos. Las bibliotecas escritas por otros vienen como [paquetes](packages.md), y un programa se puede dividir en [módulos](modules.md) propios. Las de [otros lenguajes](other-languages.md) también funcionan.

## Usa una biblioteca

<!-- high -->

`import` hace disponible un módulo con la última parte de su nombre:

```isimud
~ "Hello, Isimud!" => "¡Hola, Isimud!"
```

```output
¡Hola, Isimud!
```

Nombra las funciones para usarlas sin el módulo:

```isimud
~ "Hello!" => "¡Hola!"
```

```output
¡Hola!
```

<!-- medium -->

`import` hace disponible un módulo con la última parte de su nombre:

```isimud
~ "Hello, Isimud!" => "¡Hola, Isimud!"
```

```output
¡Hola, Isimud!
```

Nombra las funciones para usarlas sin el módulo:

```isimud
~ "Hello!" => "¡Hola!"
```

```output
¡Hola!
```

<!-- low -->

`import` hace disponible un módulo con la última parte de su nombre:

```isimud
~ "Hello, Isimud!" => "¡Hola, Isimud!"
```

```output
¡Hola, Isimud!
```

Nombra las funciones para usarlas sin el módulo:

```isimud
~ "Hello!" => "¡Hola!"
```

```output
¡Hola!
```

<!-- all -->

Un archivo puede usar una biblioteca en cualquier nivel, sea cual sea el nivel de la propia biblioteca.

## Siempre disponibles

Estas no necesitan import:

| | |
| --- | --- |
| `println(value)` | Escribe un valor y termina la línea. `println()` solo la termina |
| `print(value)` | Escribe un valor y deja la línea abierta |
| `len(list)` | Cuántos elementos tiene una [lista](lists.md), o claves un [mapa](maps.md) |
| `list.append(value)` | Añade un elemento al final de una lista |
| `list.insert`, `pop`, `remove`, `clear`, `sort`, `reverse`, `contains`, `find` | [Cambian una lista y buscan en ella](lists.md) |
| `map.contains`, `get`, `remove`, `clear`, `keys`, `values` | [Consultan y cambian un mapa](maps.md) |
| `string(value)` | El [texto](strings.md) de un valor |
| `int(value)`, `u8(value)`, `float(value)` y los otros [tipos de número](numbers.md) | Convierten un número, o un texto que contiene uno |
