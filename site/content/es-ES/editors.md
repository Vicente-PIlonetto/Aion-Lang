<!-- english: 913ecba649c9 -->

# Editores

`isimud lsp` cuenta a un editor lo que el compilador sabe de tu código. Puede usarlo cualquier editor que hable el [Language Server Protocol](https://microsoft.github.io/language-server-protocol/).

## Lo que funciona

| Función | Qué hace |
| --- | --- |
| Errores | Muestra los errores y [advertencias](command-line.md#warnings) del compilador mientras escribes, también en archivos que importan lo que cambias |
| Sugerencias | Enumera los nombres, campos, métodos, tipos y palabras reservadas que caben donde estás |
| Imports que faltan | Añade el `import` de un módulo de la biblioteca cuando eliges una sugerencia después de su nombre, como en `io.`, o una corrección rápida en el error |
| Pasar el ratón | Muestra el tipo de una variable o cómo se declara una función, y el comentario que está justo encima |
| Ir a la definición | Va al lugar donde se declara un nombre, en cualquier archivo |
| Buscar referencias | Encuentra un nombre en todo el [proyecto](command-line.md#projects), o en los archivos abiertos fuera de uno |
| Esquema | Enumera los tipos, funciones, constantes y variables de un archivo |
| Formato | Escribe el archivo como lo hace [`isimud fmt`](command-line.md#format-code) |
| Nivel | Escribe el archivo en [otro nivel](command-line.md#change-the-level-of-a-file), en VS Code |
| Sangría | Lleva `else`, `elif`, `except` y `finally` a su sitio mientras los escribes, y también la línea después de un `return`, en archivos high-level |

Cuenta el texto que hay en el editor, aunque no esté guardado.

Hay límites:

- La biblioteca estándar está dentro del compilador, así que pasar el ratón explica sus nombres, pero no hay un archivo al que ir.
- Una función con parámetros sin tipo solo se entiende por sus llamadas. Si nada la llama, se sabe menos de lo que contiene.
- Todavía no se puede cambiar el nombre de algo.

## VS Code

La extensión también colorea el código, añade un botón que ejecuta el archivo abierto y puede [detenerse en una línea](debugging.md#vs-code). [Instálala](install.md#set-up-vs-code) desde el repositorio.

Busca el compilador en `PATH` y en `~/.isimud/bin`. Después de un `isimud update`, recarga la ventana para usar la versión nueva.

## Neovim

Con Neovim 0.11 o más reciente, añade esto a `init.lua`:

```lua
```

## Otros editores

Configura el editor para que inicie `isimud lsp` con los archivos que terminan en `.imud`. Habla por la entrada y la salida estándar, y no necesita opciones.

Se ha probado con VS Code y Neovim. Si no funciona en el tuyo, [abre una issue](https://github.com/Vicente-PIlonetto/Isimud/issues).
