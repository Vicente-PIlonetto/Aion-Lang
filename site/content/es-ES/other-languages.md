<!-- english: 1f9f3333420b -->

# Bibliotecas de otros lenguajes

Un programa en AION puede usar lo que ya se escribió para Python, JavaScript, TypeScript, C y Rust. Esta página muestra cómo elegir, instalar y usar. Cada lenguaje tiene una página con todos los detalles.

| Lenguaje | En el programa | Qué necesita | Una llamada tarda unas |
| --- | --- | --- | --- |
| [Python](std-python-high.md) | `import python.numpy as np` | Python 3.8 o más nuevo, también donde se ejecuta el programa | 10 millonésimas de segundo |
| [JavaScript y TypeScript](std-javascript-high.md) | `import javascript.lodash` | Node 20 o más nuevo, también donde se ejecuta el programa. Para TypeScript, 22.18 | 10 millonésimas de segundo |
| [C](c-and-rust.md) | `extern "C"`, o el archivo que escribe `aion bind` | Nada donde se ejecuta el programa, si la biblioteca forma parte de él | Lo mismo que una función de AION |
| [Rust](packages.md#rust-of-a-project) | `extern "C"` | Cargo, para compilar | Lo mismo que una función de AION |

Python y JavaScript funcionan en todos los niveles. A C y Rust los llaman archivos de nivel bajo, que los otros importan.

## Cuál usar

1. Mira primero la [biblioteca estándar](libraries-high.md) y los [paquetes de AION](packages.md). No necesitan nada más.
2. Para datos, ciencia e inteligencia artificial, Python es el que más tiene. Para la web y textos, JavaScript tiene bastante.
3. Para lo que se llama millones de veces, o para programas que la gente ejecuta sin instalar nada más, usa C o Rust.

## Python

Instala los paquetes como siempre. Un entorno para cada proyecto los mantiene separados, y el programa lo encuentra si está activo:

```bash
python3 -m venv .venv
source .venv/bin/activate
pip install numpy
```

Después impórtalos. Este programa usa un módulo que viene con Python y un archivo propio, en la carpeta donde se ejecuta:

```aion file=main.aion
```

```python file=text_tools.py
```

```output
7.5 A.L
```

Lo que da Python se queda allí hasta que un tipo lo pide, como hace `mean: float`. Hay más en [std.python](std-python-high.md).

## JavaScript y TypeScript

Instala los paquetes en la carpeta donde se ejecuta el programa:

```bash
npm install lodash
```

Este programa usa lo que viene con JavaScript y un archivo en TypeScript. Un argumento con nombre se convierte en el objeto de opciones que reciben las funciones de allí:

```aion file=main.aion
```

```ts file=prices.ts
```

```output
$51.00
```

Para algo que tarda, como una petición en la red, `await` espera su resultado: `page = await fetch(address)`. Hay más en [std.javascript](std-javascript-high.md).

## C y Rust

`aion bind` lee la cabecera de una biblioteca en C y escribe sus funciones en AION. Para una que está instalada en el sistema:

```bash
aion bind /usr/include/sqlite3.h --from sqlite3 -o sqlite3.aion
```

Tus propios archivos en C y Rust van en [`aion.toml`](packages.md#c-of-a-project), y se compilan con el programa. [C y Rust](c-and-rust.md) muestra los dos.

## Varios en un programa

Un valor va de un lenguaje a otro pasando por un tipo de AION. El compilador no deja dar un valor de Python directamente a JavaScript:

```aion
```

```output
{"people":2,"median":27.5}
```

## Cómo instalar

| Qué | Comando | Dónde queda anotado |
| --- | --- | --- |
| Un paquete de AION | `aion add https://github.com/user/shapes` | `aion.toml` y `aion.lock` |
| Un paquete de Python | `pip install numpy` | `requirements.txt`, con `pip freeze > requirements.txt` |
| Un paquete de JavaScript | `npm install lodash` | `package.json` y `package-lock.json` |

Guarda estos archivos con el proyecto, para que los demás instalen las mismas versiones. Un paquete se ejecuta con todos los derechos de tu programa, sea cual sea su lenguaje, así que instala solo aquellos en los que confías.

## Hazlo rápido

Python y JavaScript se ejecutan en procesos propios. Cada uso de uno de sus valores es un mensaje, y lo que importa es cuántos hay, no cuánto lleva cada uno: un millón de números tarda unas centésimas de segundo en una sola llamada.

- Da una lista entera a una función, como `fsum` abajo, en lugar de llamar a una por cada elemento.
- Da un tipo a lo que vuelve antes de recorrerlo. Desde entonces es de AION.

```aion
```

```output
6.0
14.0
```

## Si algo sale mal

| Lo que aparece | Qué hacer |
| --- | --- |
| `no Python 3.8 or newer was found` | Instálalo, o pon su ruta en `AION_PYTHON` |
| `no Node 20 or newer was found` | Instálalo, o pon su ruta en `AION_NODE` |
| `ModuleNotFoundError`, o `no module ... was found` | Instala el paquete en el entorno en uso, o en la carpeta donde se ejecuta el programa |
| `no recibe un valor del tipo` | Pasa números, textos, listas o mapas, como los campos de un struct uno a uno |
| `Python puede fallar aquí`, o `JavaScript puede fallar aquí` | En los niveles medio y bajo, escribe `throws` en la función, o usa `try` |
