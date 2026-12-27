<!-- english: cb74f98df4cf -->

# Paquetes

Un [proyecto](command-line.md#projects) puede usar código de otros proyectos y compilar los archivos C y Rust que tiene. Todo eso está en `aion.toml`.

## Crea una biblioteca

Un proyecto que otros pueden usar tiene un `lib` en vez de un `main`, o los dos:

```bash
```

`lib` indica el archivo que importan los demás. Pueden usar lo que declara con `public`. Esta es una biblioteca entera, con dos archivos y un programa que la usa:

```aion file=app/src/main.aion
```

```toml file=app/aion.toml
```

```toml file=shapes/aion.toml
```

```aion file=shapes/src/lib.aion
```

```aion file=shapes/src/circle.aion
```

```output
```

`import shapes` lleva a su `lib`, e `import shapes.circle`, a otro archivo junto a ese. Los nombres de dos archivos nunca se estorban, aunque el programa también tenga un `circle.aion`.

`aion test` y `aion check` funcionan en una biblioteca. En ella no hay nada que ejecutar.

## Usa un paquete

| Comando | Qué hace |
| --- | --- |
| `aion add ../shapes` | Usa un paquete de una carpeta |
| `aion add https://github.com/user/shapes` | Usa un paquete de un repositorio Git |
| `aion remove shapes` | Deja de usarlo |
| `aion fetch` | Descarga lo que falta. `run`, `build`, `test` y `check` también lo hacen |
| `aion fetch --update` | Busca commits más recientes |

`aion add` acepta estas opciones:

| Opción | Qué hace |
| --- | --- |
| `--tag v1.0` | Usa una etiqueta. También hay `--branch`, y `--rev` para un commit. Sin ellas es la rama principal |
| `--name geo` | Importa el paquete con otro nombre |
| `--allow-build` | Deja compilar su código Rust. [Lee antes el motivo](#rust-of-a-project) |

Escriben lo que también podrías escribir tú:

```toml
```

Un paquete solo ve los paquetes de su propio `aion.toml`, y tu proyecto también. Todavía no hay un registro de paquetes de AION.

## Las versiones no cambian

`aion.lock` tiene el commit de cada paquete de Git. Guárdalo con el proyecto, para que todos compilen el mismo código. Solo `aion fetch --update`, o un cambio en la propia dependencia, elige otro commit.

Un programa solo puede tener un paquete de cada nombre. Si dos paquetes quieren versiones distintas de un tercero, eso es un error, y tienen que ponerse de acuerdo.

Las descargas van a una carpeta de tu usuario, junto al [runtime compilado](command-line.md#environment), y las comparten todos los proyectos. `AION_PACKAGES` elige otra carpeta.

## Paquetes de Python y JavaScript

`aion add` también instala paquetes de pip y npm, para [usarlos en el programa](other-languages.md):

| Comando | Qué hace |
| --- | --- |
| `aion add python.numpy` | Instala un paquete de Python |
| `aion add javascript.lodash` | Instala un paquete de JavaScript |
| `aion add python.numpy --version 2.1.0` | Lo mismo, en una versión que eliges. `">=2.1"` y similares también funcionan |
| `aion remove python.numpy` | Quita el paquete |

Tienen tablas propias en `aion.toml`, con las versiones que entienden pip y npm:

```toml
```

- Los paquetes van a `.venv` y `node_modules` en el proyecto, que los editores conocen. Si una de esas carpetas ya es tuya, AION la deja como está y lo dice.
- `python.lock` y `javascript.lock` tienen las versiones exactas de todo. Guárdalos con el proyecto. `aion run` y los otros comandos instalan según ellos lo que falta, y `aion fetch --update` busca versiones más recientes.
- Ejecuta el programa en la carpeta del proyecto, o en una dentro de ella, para que los encuentre.
- El código de un paquete no se ejecuta mientras se instala. Si un paquete lo necesita, pip o npm falla, o el paquete no funciona: `--allow-build` lo permite solo para ese.
- Si el proyecto tiene un `package.json`, npm se encarga de sus paquetes, con `npm install`.

## C de un proyecto

```toml
```

| Clave | Qué tiene |
| --- | --- |
| `sources` | Los archivos C y de ensamblador que compilar. `*` representa cualquier cosa en el nombre de un archivo |
| `include` | Carpetas donde busca `#include` |
| `libraries` | Bibliotecas instaladas en el sistema. `m` también funciona en Windows, donde es parte de la biblioteca de C |

Un archivo de nivel bajo declara las funciones en un bloque `extern "C"` sin `from` y [las llama](c-and-rust.md) como cualquier otra. Este programa tiene todas las partes:

```aion file=src/main.aion
```

```toml file=aion.toml
```

```c file=native/twice.c
```

```output
```

AION solo compila un archivo de nuevo si cambió él, una cabecera que usa o el compilador. C++ todavía no funciona.

## Rust de un proyecto

```toml
```

Cada carpeta tiene un `Cargo.toml`. AION la compila con Cargo como una biblioteca estática, sea cual sea su `crate-type`, y con `--release` si el programa también lo es. Las funciones necesitan `#[unsafe(no_mangle)]` y `extern "C"`, como en [Llama a Rust](c-and-rust.md#call-rust). Esto necesita Rust en tu equipo y solo funciona para programas con un sistema operativo.

> Cargo puede ejecutar cualquier código mientras compila. Un paquete de Git que contiene Rust, o que trae otro que lo contiene, solo se compila si tu proyecto dice que confías en él:

```toml
```

Esto no es un entorno aislado: un programa que usa un paquete ejecuta todo su código con tus permisos, sea cual sea el lenguaje.

## Borra lo generado

Todo lo que genera un proyecto va a su carpeta `build`. `aion clean` la borra.
