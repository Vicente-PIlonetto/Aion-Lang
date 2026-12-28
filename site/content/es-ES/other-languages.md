<!-- english: 7b538be3ee43 -->

# Bibliotecas de otros lenguajes

Un programa en Isimud puede usar lo que ya se escribió para Python, JavaScript, TypeScript, C y Rust. Esta página muestra cómo elegir, instalar y usar. Cada lenguaje tiene una página con todos los detalles.

| Lenguaje | En el programa | Qué necesita | Una llamada tarda unas |
| --- | --- | --- | --- |
| [Python](std-python-high.md) | `import python.numpy as np` | Python 3.8 o más nuevo, también donde se ejecuta el programa | 10 millonésimas de segundo |
| [JavaScript y TypeScript](std-javascript-high.md) | `import javascript.lodash` | Node 20 o más nuevo, también donde se ejecuta el programa. Para TypeScript, 22.18 | 10 millonésimas de segundo |
| [C](c-and-rust.md) | `extern "C"`, o el archivo que escribe `isimud bind` | Nada donde se ejecuta el programa, si la biblioteca forma parte de él | Lo mismo que una función de Isimud |
| [Rust](packages.md#rust-of-a-project) | `extern "C"` | Cargo, para compilar | Lo mismo que una función de Isimud |

Python y JavaScript funcionan en todos los niveles. A C y Rust los llaman archivos de nivel bajo, que los otros importan.

## Cuál usar

1. Mira primero la [biblioteca estándar](libraries-high.md) y los [paquetes de Isimud](packages.md). No necesitan nada más.
2. Para datos, ciencia e inteligencia artificial, Python es el que más tiene. Para la web y textos, JavaScript tiene bastante.
3. Para lo que se llama millones de veces, o para programas que la gente ejecuta sin instalar nada más, usa C o Rust.

## Python

En un [proyecto](command-line.md#projects), `isimud add` instala un paquete con pip y lo anota en `isimud.toml`:

```bash
isimud add python.numpy
```

Después impórtalos. Este programa usa un módulo que viene con Python y un archivo propio, en la carpeta donde se ejecuta:

```isimud file=main.imud
```

```python file=text_tools.py
```

```output
7.5 A.L
```

Lo que da Python se queda allí hasta que un tipo lo pide, como hace `mean: float`. Hay más en [std.python](std-python-high.md).

## JavaScript y TypeScript

`isimud add` también instala paquetes de npm:

```bash
isimud add javascript.lodash
```

Este programa usa lo que viene con JavaScript y un archivo en TypeScript. Un argumento con nombre se convierte en el objeto de opciones que reciben las funciones de allí:

```isimud file=main.imud
```

```ts file=prices.ts
```

```output
$51.00
```

Para algo que tarda, como una petición en la red, `await` espera su resultado: `page = await fetch(address)`. Hay más en [std.javascript](std-javascript-high.md).

## C y Rust

`isimud bind` lee la cabecera de una biblioteca en C y escribe sus funciones en Isimud. Para una que está instalada en el sistema:

```bash
isimud bind /usr/include/sqlite3.h --from sqlite3 -o sqlite3.imud
```

Tus propios archivos en C y Rust van en [`isimud.toml`](packages.md#c-of-a-project), y se compilan con el programa. [C y Rust](c-and-rust.md) muestra los dos.

## Varios en un programa

Un valor va de un lenguaje a otro pasando por un tipo de Isimud. El compilador no deja dar un valor de Python directamente a JavaScript:

```isimud
```

```output
{"people":2,"median":27.5}
```

## Cómo instalar

| Qué | Comando | Dónde queda anotado |
| --- | --- | --- |
| Un paquete de Isimud | `isimud add https://github.com/user/shapes` | `isimud.toml` y `isimud.lock` |
| Un paquete de Python | `isimud add python.numpy` | `isimud.toml` y `python.lock` |
| Un paquete de JavaScript | `isimud add javascript.lodash` | `isimud.toml` y `javascript.lock` |

Guarda estos archivos con el proyecto, para que los demás reciban las mismas versiones con `isimud fetch`, o al ejecutarlo. [Paquetes](packages.md#packages-of-python-and-javascript) tiene los detalles. Sin un proyecto, instálalos como siempre, con `pip install` en un entorno activo, o con `npm install`. Un paquete se ejecuta con todos los derechos de tu programa, sea cual sea su lenguaje, así que instala solo aquellos en los que confías.

## Hazlo rápido

Python y JavaScript se ejecutan en procesos propios. Cada uso de uno de sus valores es un mensaje, y lo que importa es cuántos hay, no cuánto lleva cada uno: un millón de números tarda unas centésimas de segundo en una sola llamada.

- Da una lista entera a una función, como `fsum` abajo, en lugar de llamar a una por cada elemento.
- Da un tipo a lo que vuelve antes de recorrerlo. Desde entonces es de Isimud.

```isimud
```

```output
6.0
14.0
```

## Si algo sale mal

| Lo que aparece | Qué hacer |
| --- | --- |
| `no Python 3.8 or newer was found` | Instálalo, o pon su ruta en `ISIMUD_PYTHON` |
| `no Node 20 or newer was found` | Instálalo, o pon su ruta en `ISIMUD_NODE` |
| `ModuleNotFoundError`, o `no module ... was found` | Instala el paquete con `isimud add`, y ejecuta el programa en la carpeta del proyecto |
| `no recibe un valor del tipo` | Pasa números, textos, listas o mapas, como los campos de un struct uno a uno |
| `Python puede fallar aquí`, o `JavaScript puede fallar aquí` | En los niveles medio y bajo, escribe `throws` en la función, o usa `try` |
