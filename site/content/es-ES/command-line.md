<!-- english: 4d3692b6113c -->

# Línea de comandos

| Comando | Qué hace |
| --- | --- |
| `aion init` | Crea un [proyecto](#projects) en esta carpeta |
| `aion new game` | Crea un proyecto en una carpeta nueva, `game` |
| `aion run` | Compila y ejecuta el proyecto de esta carpeta |
| `aion run main.aion` | Compila y ejecuta un programa |
| `aion run main.aion one two` | Hace lo mismo y da al programa los [argumentos](std-env-high.md) `one` y `two` |
| `aion build main.aion` | Escribe un ejecutable nativo en `build/main` |
| `aion build main.aion -o app` | Escribe el ejecutable en `app` |
| `aion build main.aion --release` | Tarda más en compilar, para un [programa más rápido](#release-builds) |
| `aion build main.aion --small` | Escribe un [ejecutable pequeño](#small-programs) |
| `aion profile main.aion` | Ejecuta un programa y anota [lo que más hace](#profiles) |
| `aion run --release main.aion` | Hace lo mismo y lo ejecuta |
| `aion build shapes.aion --shared` | Escribe una [biblioteca que C puede usar](c-and-rust.md#a-library-for-other-programs) en `build` |
| `aion build kernel.aion --target x86_64-none` | Escribe un [programa sin un sistema](kernels.md) en `build/kernel.elf` |
| `aion build main.aion --emit-llvm` | Muestra el LLVM IR en vez de generar el programa |
| `aion build main.aion --emit-asm` | Escribe el ensamblador del procesador en `build/main.s`, o donde diga `-o`. `--release` muestra el código optimizado |
| `aion debug main.aion` | Compila un programa y lo abre en un [depurador](debugging.md) |
| `aion check main.aion` | Informa de los errores sin generar el programa |
| `aion test` | Ejecuta las [pruebas](testing-high.md) del proyecto |
| `aion test shapes.aion` | Ejecuta las de un archivo, o las de los archivos de una carpeta |
| `aion bind sqlite3.h -o sqlite.aion` | Escribe en AION las [declaraciones de una cabecera de C](c-and-rust.md#declarations-from-a-header) |
| `aion convert main.aion --to medium` | Escribe un archivo en [otro nivel](#change-the-level-of-a-file) |
| `aion fmt` | Escribe los archivos del proyecto con los [espacios habituales](#format-code) |
| `aion add ../shapes` | Usa un [paquete](packages.md), de una carpeta o de un repositorio Git. `aion remove shapes` lo deshace |
| `aion add python.numpy` | Usa un [paquete de Python](packages.md#packages-of-python-and-javascript), o de npm con `javascript.lodash` |
| `aion fetch` | Descarga los paquetes del proyecto. `--update` busca otros más recientes |
| `aion clean` | Borra lo que generó el proyecto |
| `aion lsp` | Inicia el servidor de lenguaje, con el que hablan los [editores](editors.md) |
| `aion complete main.aion --at 3:14` | Enumera lo que se podría escribir en la línea 3, columna 14, para editores |
| `aion` | Muestra la versión, tu sistema y los comandos |
| `aion update` | Descarga la [versión más reciente](install.md#update) y la instala |
| `aion update --check` | Solo dice si hay una versión más reciente |
| `aion about` | Muestra la versión, tu sistema, la licencia y enlaces |
| `aion --version` | Muestra solo la versión, para scripts |
| `aion --help` | Muestra los comandos |

Indica solo el archivo principal. El compilador encuentra los archivos que [importa](modules.md).

## Programas optimizados

`--release` optimiza un programa, que entonces suele ir varias veces más rápido. En `aion run` va antes del archivo, pues lo que va después de él es para el programa.

Úsalo para lo que das a otros o mides. Las comprobaciones se mantienen: los enteros que se desbordan, los índices incorrectos y `null` siguen terminando el programa con un pánico. Una cosa puede cambiar: la memoria que [pides](std-memory-low.md) y nunca usas no se toma del sistema.

### Programas pequeños

`--small` es como `--release`, pero hace un ejecutable más pequeño. En Linux también deja fuera los nombres de las funciones, que solo usan las herramientas para quien programa. Algunos programas van un poco más lentos que con `--release`.

### Perfiles

El compilador solo puede suponer qué partes de un programa se ejecutan a menudo. Un perfil se lo dice, lo que hace más rápidos algunos programas:

```bash
```

`aion profile` ejecuta el programa con sus argumentos y anota lo que hace. Deja que haga lo que suele hacer, con datos típicos. El programa va más lento en esa ejecución. Haz un perfil nuevo de vez en cuando: uno de una versión anterior del programa sigue funcionando, pero lo que cambió desde entonces no gana nada con él.

Necesita `llvm-profdata`, que viene con LLVM. Si tu sistema lo tiene en un paquete aparte, suele llamarse `llvm`.

### Programas grandes

Un programa grande se compila en varias partes a la vez. Las partes que no cambiaron se guardan, así que la próxima compilación es más rápida. Con `--release` o `--small`, esto necesita Linux y el enlazador `lld` del mismo LLVM que clang. Sin él, el programa se compila como una sola parte, lo que tarda más.

### Lo que se guarda

El compilador guarda su runtime compilado y las partes de los programas grandes en una carpeta de tu usuario. Las partes ocupan ahí hasta 1 GB, y las de los programas optimizados, otro; después se borran las más antiguas. Puedes borrar esa carpeta en cualquier momento o elegir otra con `AION_CACHE`:

| Sistema | Carpeta |
| --- | --- |
| Linux | `~/.cache/aion` |
| macOS | `~/Library/Caches/aion` |
| Windows | `%LOCALAPPDATA%\aion\cache` |

## Proyectos

Un proyecto es una carpeta con un `aion.toml`. En ella y en las carpetas que contiene, `aion run`, `aion build`, `aion check`, `aion test` y `aion fmt` no necesitan un archivo:

```bash
```

`aion new` crea estos archivos e inicia un repositorio Git si la carpeta no está en uno:

| Archivo | Qué es |
| --- | --- |
| `aion.toml` | El nombre del proyecto y su archivo principal |
| `src/main.aion` | El programa, que empieza con un saludo |
| `.gitignore` | Mantiene la carpeta `build` fuera de Git |

`aion init` hace lo mismo en la carpeta en la que estás. No sobrescribe nada: un `src/main.aion` o `main.aion` que ya esté ahí pasa a ser el programa del proyecto.

Este es el `aion.toml` entero al principio:

```toml
```

El nombre es también el del ejecutable, que `aion build` escribe en `build/game`. También puede tener una `version`, como `"1.0.0"`, y [paquetes, C y Rust](packages.md). Para dar argumentos al programa, escríbelos después de `--`, como en `aion run -- one two`.

| Opción de `init` y `new` | Qué hace |
| --- | --- |
| `--level low` | Escribe el programa en otro [nivel](levels.md): `high`, `medium` o `low` |
| `--lib` | Crea una [biblioteca](packages.md#make-a-library), que pueden usar otros proyectos |
| `--name game` | Da al proyecto un nombre distinto del de la carpeta |
| `--no-git` | No inicia un repositorio |

## Da formato al código

`aion fmt` escribe los archivos con los espacios, la sangría y las líneas vacías habituales. Acepta archivos y carpetas, y en un proyecto no necesita ninguno. Nada más cambia: las líneas se cortan donde tú las cortaste, y los comentarios se quedan. Los archivos con errores de sintaxis quedan como están.

| Opción | Qué hace |
| --- | --- |
| `--check` | No cambia nada. Nombra los archivos que cambiarían, y falla si hay alguno |
| `--stdin` | Da formato al texto de la entrada estándar y lo muestra, para editores |

En VS Code, *Dar formato al documento* hace lo mismo.

## Cambia el nivel de un archivo

`aion convert` escribe un archivo en otro [nivel](levels.md), `high`, `medium` o `low`, y el programa hace lo mismo que antes:

```bash
```

Escribe los tipos que el archivo omite, conserva los comentarios y cambia lo que daría otro resultado, como `7 / 2` e `items[-1]`. Los demás archivos se quedan como están, ya que los archivos de distintos niveles [funcionan juntos](levels.md#use-them-together).

No todo tiene un equivalente. Los punteros solo existen en el nivel low, por ejemplo, y una función que nada llama puede no decir qué tipos recibe. En ese caso, el comando señala cada una de esas líneas y deja el archivo como estaba. También lo hace si el resultado no compilara.

| Opción | Qué hace |
| --- | --- |
| `--to low` | Dice en qué nivel escribir |
| `--stdin` | Lee el texto de la entrada estándar y muestra el resultado, para editores |

En VS Code, *AION: Cambiar el nivel de este archivo* hace lo mismo.

## Advertencias

Un error impide generar el programa. Una advertencia habla de algo que puede estar mal, como [memoria que nada libera](std-memory-low.md#mistakes-that-the-compiler-finds), y el programa se genera y se ejecuta.

Con `--strict`, `aion check`, `build`, `run` y `test` fallan si hay alguna, lo que es útil antes de publicar un programa. En `aion run`, la opción va antes del archivo. Las advertencias de los [paquetes](packages.md) que usas no se muestran.

## Códigos de salida

| Código | Significado |
| --- | --- |
| 0 | Todo fue bien |
| 1 | El programa tiene errores o no se pudo generar, falló una prueba, `aion fmt --check` encontró algo, o hubo advertencias con `--strict` |
| 2 | No se entendió el comando |
| 101 | El programa terminó con un pánico |

`aion run` termina con el código de salida del programa.

## Variables de entorno

`AION_CLANG` indica qué clang usar. Sin ella, el compilador busca `clang` en tu `PATH`.

`AION_LANGUAGE` elige el idioma de los errores en los programas: `portuguese` o `spanish`. Un archivo con
[palabras reservadas](levels.md#reserved-words-in-portuguese-and-spanish) en uno de ellos ya tiene los errores en ese idioma.

`NO_COLOR`, con cualquier valor que no esté vacío, quita los colores de `aion` y `aion about`. Tampoco aparecen
cuando la salida va a un archivo u otro programa.

## Opciones de `check`

Estas ayudan a los editores y a otras herramientas:

| Opción | Qué hace |
| --- | --- |
| `--json` | Escribe cada error y advertencia en la salida estándar como una línea de JSON, con `severity`, que es `error` o `warning`, `file`, `line`, `column`, `endLine`, `endColumn`, `message` y `help` |
| `--stdin` | Lee el texto del archivo de la entrada estándar, para cambios que no están guardados |
| `--module` | Acepta un archivo sin `main`, como uno que importan otros |

Las líneas y columnas empiezan en 1. Las columnas cuentan caracteres, y el final está justo después del último.

## Lo que muestra `complete`

`aion complete` muestra cada sugerencia como una línea de JSON, con `label`, `kind`, `detail` y
`takesValues`. El `kind` es uno de `variable`, `function`, `method`, `struct`, `enum`, `variant`,
`field`, `module`, `type` y `keyword`. El `detail` tiene el tipo o cómo se declara, y
`takesValues` dice si una llamada necesita valores, o es `null` para lo que no se llama.

El archivo puede estar incompleto o tener errores. `--stdin` funciona como en `check`.
