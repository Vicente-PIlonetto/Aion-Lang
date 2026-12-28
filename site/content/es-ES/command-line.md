<!-- english: 4d3692b6113c -->

# Línea de comandos

| Comando | Qué hace |
| --- | --- |
| `isimud init` | Crea un [proyecto](#projects) en esta carpeta |
| `isimud new game` | Crea un proyecto en una carpeta nueva, `game` |
| `isimud run` | Compila y ejecuta el proyecto de esta carpeta |
| `isimud run main.imud` | Compila y ejecuta un programa |
| `isimud run main.imud one two` | Hace lo mismo y da al programa los [argumentos](std-env-high.md) `one` y `two` |
| `isimud build main.imud` | Escribe un ejecutable nativo en `build/main` |
| `isimud build main.imud -o app` | Escribe el ejecutable en `app` |
| `isimud build main.imud --release` | Tarda más en compilar, para un [programa más rápido](#release-builds) |
| `isimud build main.imud --small` | Escribe un [ejecutable pequeño](#small-programs) |
| `isimud profile main.imud` | Ejecuta un programa y anota [lo que más hace](#profiles) |
| `isimud run --release main.imud` | Hace lo mismo y lo ejecuta |
| `isimud build shapes.imud --shared` | Escribe una [biblioteca que C puede usar](c-and-rust.md#a-library-for-other-programs) en `build` |
| `isimud build kernel.imud --target x86_64-none` | Escribe un [programa sin un sistema](kernels.md) en `build/kernel.elf` |
| `isimud build main.imud --emit-llvm` | Muestra el LLVM IR en vez de generar el programa |
| `isimud build main.imud --emit-asm` | Escribe el ensamblador del procesador en `build/main.s`, o donde diga `-o`. `--release` muestra el código optimizado |
| `isimud debug main.imud` | Compila un programa y lo abre en un [depurador](debugging.md) |
| `isimud check main.imud` | Informa de los errores sin generar el programa |
| `isimud test` | Ejecuta las [pruebas](testing-high.md) del proyecto |
| `isimud test shapes.imud` | Ejecuta las de un archivo, o las de los archivos de una carpeta |
| `isimud bind sqlite3.h -o sqlite.imud` | Escribe en Isimud las [declaraciones de una cabecera de C](c-and-rust.md#declarations-from-a-header) |
| `isimud convert main.imud --to medium` | Escribe un archivo en [otro nivel](#change-the-level-of-a-file) |
| `isimud fmt` | Escribe los archivos del proyecto con los [espacios habituales](#format-code) |
| `isimud add ../shapes` | Usa un [paquete](packages.md), de una carpeta o de un repositorio Git. `isimud remove shapes` lo deshace |
| `isimud add python.numpy` | Usa un [paquete de Python](packages.md#packages-of-python-and-javascript), o de npm con `javascript.lodash` |
| `isimud fetch` | Descarga los paquetes del proyecto. `--update` busca otros más recientes |
| `isimud clean` | Borra lo que generó el proyecto |
| `isimud lsp` | Inicia el servidor de lenguaje, con el que hablan los [editores](editors.md) |
| `isimud complete main.imud --at 3:14` | Enumera lo que se podría escribir en la línea 3, columna 14, para editores |
| `isimud` | Muestra la versión, tu sistema y los comandos |
| `isimud update` | Descarga la [versión más reciente](install.md#update) y la instala |
| `isimud update --check` | Solo dice si hay una versión más reciente |
| `isimud about` | Muestra la versión, tu sistema, la licencia y enlaces |
| `isimud --version` | Muestra solo la versión, para scripts |
| `isimud --help` | Muestra los comandos |

Indica solo el archivo principal. El compilador encuentra los archivos que [importa](modules.md).

## Programas optimizados

`--release` optimiza un programa, que entonces suele ir varias veces más rápido. En `isimud run` va antes del archivo, pues lo que va después de él es para el programa.

Úsalo para lo que das a otros o mides. Las comprobaciones se mantienen: los enteros que se desbordan, los índices incorrectos y `null` siguen terminando el programa con un pánico. Una cosa puede cambiar: la memoria que [pides](std-memory-low.md) y nunca usas no se toma del sistema.

### Programas pequeños

`--small` es como `--release`, pero hace un ejecutable más pequeño. En Linux también deja fuera los nombres de las funciones, que solo usan las herramientas para quien programa. Algunos programas van un poco más lentos que con `--release`.

### Perfiles

El compilador solo puede suponer qué partes de un programa se ejecutan a menudo. Un perfil se lo dice, lo que hace más rápidos algunos programas:

```bash
```

`isimud profile` ejecuta el programa con sus argumentos y anota lo que hace. Deja que haga lo que suele hacer, con datos típicos. El programa va más lento en esa ejecución. Haz un perfil nuevo de vez en cuando: uno de una versión anterior del programa sigue funcionando, pero lo que cambió desde entonces no gana nada con él.

Necesita `llvm-profdata`, que viene con LLVM. Si tu sistema lo tiene en un paquete aparte, suele llamarse `llvm`.

### Programas grandes

Un programa grande se compila en varias partes a la vez. Las partes que no cambiaron se guardan, así que la próxima compilación es más rápida. Con `--release` o `--small`, esto necesita Linux y el enlazador `lld` del mismo LLVM que clang. Sin él, el programa se compila como una sola parte, lo que tarda más.

### Lo que se guarda

El compilador guarda su runtime compilado y las partes de los programas grandes en una carpeta de tu usuario. Las partes ocupan ahí hasta 1 GB, y las de los programas optimizados, otro; después se borran las más antiguas. Puedes borrar esa carpeta en cualquier momento o elegir otra con `ISIMUD_CACHE`:

| Sistema | Carpeta |
| --- | --- |
| Linux | `~/.cache/isimud` |
| macOS | `~/Library/Caches/isimud` |
| Windows | `%LOCALAPPDATA%\isimud\cache` |

## Proyectos

Un proyecto es una carpeta con un `isimud.toml`. En ella y en las carpetas que contiene, `isimud run`, `isimud build`, `isimud check`, `isimud test` y `isimud fmt` no necesitan un archivo:

```bash
```

`isimud new` crea estos archivos e inicia un repositorio Git si la carpeta no está en uno:

| Archivo | Qué es |
| --- | --- |
| `isimud.toml` | El nombre del proyecto y su archivo principal |
| `src/main.imud` | El programa, que empieza con un saludo |
| `.gitignore` | Mantiene la carpeta `build` fuera de Git |

`isimud init` hace lo mismo en la carpeta en la que estás. No sobrescribe nada: un `src/main.imud` o `main.imud` que ya esté ahí pasa a ser el programa del proyecto.

Este es el `isimud.toml` entero al principio:

```toml
```

El nombre es también el del ejecutable, que `isimud build` escribe en `build/game`. También puede tener una `version`, como `"1.0.0"`, y [paquetes, C y Rust](packages.md). Para dar argumentos al programa, escríbelos después de `--`, como en `isimud run -- one two`.

| Opción de `init` y `new` | Qué hace |
| --- | --- |
| `--level low` | Escribe el programa en otro [nivel](levels.md): `high`, `medium` o `low` |
| `--lib` | Crea una [biblioteca](packages.md#make-a-library), que pueden usar otros proyectos |
| `--name game` | Da al proyecto un nombre distinto del de la carpeta |
| `--no-git` | No inicia un repositorio |

## Da formato al código

`isimud fmt` escribe los archivos con los espacios, la sangría y las líneas vacías habituales. Acepta archivos y carpetas, y en un proyecto no necesita ninguno. Nada más cambia: las líneas se cortan donde tú las cortaste, y los comentarios se quedan. Los archivos con errores de sintaxis quedan como están.

| Opción | Qué hace |
| --- | --- |
| `--check` | No cambia nada. Nombra los archivos que cambiarían, y falla si hay alguno |
| `--stdin` | Da formato al texto de la entrada estándar y lo muestra, para editores |

En VS Code, *Dar formato al documento* hace lo mismo.

## Cambia el nivel de un archivo

`isimud convert` escribe un archivo en otro [nivel](levels.md), `high`, `medium` o `low`, y el programa hace lo mismo que antes:

```bash
```

Escribe los tipos que el archivo omite, conserva los comentarios y cambia lo que daría otro resultado, como `7 / 2` e `items[-1]`. Los demás archivos se quedan como están, ya que los archivos de distintos niveles [funcionan juntos](levels.md#use-them-together).

No todo tiene un equivalente. Los punteros solo existen en el nivel low, por ejemplo, y una función que nada llama puede no decir qué tipos recibe. En ese caso, el comando señala cada una de esas líneas y deja el archivo como estaba. También lo hace si el resultado no compilara.

| Opción | Qué hace |
| --- | --- |
| `--to low` | Dice en qué nivel escribir |
| `--stdin` | Lee el texto de la entrada estándar y muestra el resultado, para editores |

En VS Code, *Isimud: Cambiar el nivel de este archivo* hace lo mismo.

## Advertencias

Un error impide generar el programa. Una advertencia habla de algo que puede estar mal, como [memoria que nada libera](std-memory-low.md#mistakes-that-the-compiler-finds), y el programa se genera y se ejecuta.

Con `--strict`, `isimud check`, `build`, `run` y `test` fallan si hay alguna, lo que es útil antes de publicar un programa. En `isimud run`, la opción va antes del archivo. Las advertencias de los [paquetes](packages.md) que usas no se muestran.

## Códigos de salida

| Código | Significado |
| --- | --- |
| 0 | Todo fue bien |
| 1 | El programa tiene errores o no se pudo generar, falló una prueba, `isimud fmt --check` encontró algo, o hubo advertencias con `--strict` |
| 2 | No se entendió el comando |
| 101 | El programa terminó con un pánico |

`isimud run` termina con el código de salida del programa.

## Variables de entorno

`ISIMUD_CLANG` indica qué clang usar. Sin ella, el compilador busca `clang` en tu `PATH`.

`ISIMUD_LANGUAGE` elige el idioma de los errores en los programas: `portuguese` o `spanish`. Un archivo con
[palabras reservadas](levels.md#reserved-words-in-portuguese-and-spanish) en uno de ellos ya tiene los errores en ese idioma.

`NO_COLOR`, con cualquier valor que no esté vacío, quita los colores de `isimud` y `isimud about`. Tampoco aparecen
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

`isimud complete` muestra cada sugerencia como una línea de JSON, con `label`, `kind`, `detail` y
`takesValues`. El `kind` es uno de `variable`, `function`, `method`, `struct`, `enum`, `variant`,
`field`, `module`, `type` y `keyword`. El `detail` tiene el tipo o cómo se declara, y
`takesValues` dice si una llamada necesita valores, o es `null` para lo que no se llama.

El archivo puede estar incompleto o tener errores. `--stdin` funciona como en `check`.
