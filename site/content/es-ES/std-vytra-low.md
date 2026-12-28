<!-- english: d7383a3af220 -->

# std.vytra en el nivel bajo

Programas con ventanas, dibujados con [Vytra UI](https://github.com/Vicente-PIlonetto/VytraUI). Impórtala con `import std.vytra`. Tiene las mismas funciones en los niveles [alto](std-vytra-high.md) y [medio](std-vytra-medium.md).

Abre ventanas en Linux, Windows y macOS.

![Una ventana con un campo, un botón y una lista de tareas, en colores oscuros](images/window.jpg "La ventana del [ejemplo](examples.md) con una lista de tareas.")

| Función | Da | |
| --- | --- | --- |
| `vytra.run(title, app, width, height, theme, icon, glass)` |  | Abre una ventana que muestra `app`, y vuelve cuando la persona la cierra. Tiene 800 por 600 puntos si no dices otro tamaño |
| `vytra.title(text)` | Un elemento | El título de la ventana o de una parte de ella |
| `vytra.text(text, muted)` | Un elemento | Un texto. Con `muted` es más discreto |
| `vytra.button(label, click, primary, ghost, enabled)` | Un elemento | Llama a `click` cuando se pulsa |
| `vytra.field(label, value, change, hint, error, placeholder, secret, enabled, lines)` | Un elemento | Una línea para escribir, o varias con `lines`. Llama a `change` con el nuevo texto cada vez que cambia |
| `field.on_enter(call)` | Un elemento | El mismo campo, que también llama a una función cuando la persona pulsa Intro |
| `vytra.row(children)` | Un elemento | Elementos uno al lado del otro. Los que no caben van a la línea siguiente |
| `vytra.column(children)` | Un elemento | Elementos uno debajo del otro |
| `vytra.card(title, children)` | Un elemento | Una superficie con un título, que puede estar vacío |
| `vytra.checkbox(label, checked, change, enabled)` | Un elemento | Algo activado o desactivado. Llama a `change` con un `bool` |
| `vytra.choice(label, names, selected, change, enabled)` | Un elemento | Uno entre varios nombres. Llama a `change` con la posición del elegido, desde 0 |
| `vytra.tabs(names, selected, change, children)` | Un elemento | Nombres que cambian lo que se muestra debajo. Los hijos son los del seleccionado |
| `vytra.sidebar(names, selected, change, children, title)` | Un elemento | Las partes de un programa, junto a lo que muestra la seleccionada |
| `vytra.items(children)` | Un elemento | Una lista de cosas, cada una hecha con `vytra.item` |
| `vytra.item(title, text, end, selected)` | Un elemento | Una de ellas: su título, una línea debajo y un texto corto al final |
| `vytra.badge(text, accent, danger)` | Un elemento | Un texto corto con borde, como un estado |
| `vytra.progress(label, done)` | Un elemento | Cuánto está hecho, de `0.0` a `1.0` |
| `vytra.loading(label)` | Un elemento | Algo que tarda un tiempo que nadie sabe |
| `vytra.modal(title, children, close)` | Un elemento | Una pregunta que va antes que el resto de la ventana. Llama a `close` cuando la persona pulsa Escape |
| `vytra.toast(title, close, text, danger)` | Un elemento | Una novedad en una esquina. Llama a `close` tras unos segundos, o cuando la persona la cierra. Con `danger`, se queda hasta entonces |
| `element.on_click(call)` | Un elemento | El mismo elemento, que llama a una función cuando se pulsa. Para un `item` |
| `element.tip(text)` | Un elemento | El mismo elemento, con un texto que se muestra mientras el puntero está encima |
| `vytra.choose_file(kinds)` | `string` | Pide un archivo y da su ruta, o un texto vacío si la persona desiste. `["png", "jpg"]` muestra solo esos |
| `vytra.choose_new_file(name)` | `string` | Pregunta dónde escribir un archivo, que puede existir ya |
| `vytra.choose_folder()` | `string` | Pide una carpeta |
| `vytra.refresh()` |  | Muestra la `view` otra vez, desde cualquier hilo |
| `vytra.Screen(app)` | `vytra.Screen` | Lo que muestra `app`, sin una ventana, para pruebas |

Lo que solo cambia el aspecto, como `hint`, `enabled` o `danger`, se puede omitir. Un `modal` y un `toast` se muestran mientras `view` los da, así que en `close` el programa anota que ya no están.

## Una primera ventana

Una clase hecha a partir de `vytra.View` guarda los datos del programa, y su `view` dice qué muestra la ventana con esos datos ahora. Después de cada cosa que hace la persona, se llama de nuevo a `view`, y la ventana cambia solo lo que es diferente. Así no hay nada que actualizar a mano: cambia los datos, y la ventana los sigue.

La ventana se abre con `isimud run`. `isimud test` ejecuta la prueba, que no necesita ventana:

```isimud test
```

```output
```

## Campos

Un campo muestra el `value` que le das. Guarda en `change` lo que escribió la persona, o el campo vuelve a lo que tenía. Ahí puedes cambiar el texto, por ejemplo para quitar espacios. Un `error` ocupa el lugar del `hint` y pone el campo en rojo.

```isimud test
```

```output
```

## Tareas largas

La ventana no responde mientras se ejecuta una función tuya. Da lo que tarda a un [hilo](threads.md), que anota hasta dónde llegó en un `Shared` y llama a `vytra.refresh`. Mientras tanto, la ventana sigue funcionando:

```isimud test
```

```output
```

## Temas

`theme` es `"auto"`, que sigue al sistema, `"dark"`, `"light"` u `"oled"`, con el fondo negro.

Las esquinas son rectas y las superficies son sólidas. Con `glass: true`, lo que está detrás de una superficie se ve a través de ella. El `icon` es la ruta de una imagen PNG.

## Pruebas

`vytra.Screen` hace lo que haría una persona: `click(label)` pulsa un botón, `write_in(label, text)` escribe en un campo, `enter(label)` pulsa Intro en él, `check(label, is_on)` cambia una casilla, `choose(name)` elige una pestaña, una parte o una opción, `close(title)` cierra un `modal` o un `toast`, `choose_next(path)` dice qué da la próxima petición de un archivo, y `texts()` da todos los textos del primero al último. Un botón que no existe o está desactivado es un [error](errors.md).

## Qué saber

- Linux necesita WebKitGTK 6.0: `webkitgtk-6.0` en Arch, `libwebkitgtk-6.0-4` en Debian y Ubuntu, `webkitgtk6.0` en Fedora. Windows necesita WebView2, que Windows 11 ya tiene. macOS no necesita nada más. Si falta algo, `run` falla con un error que lo dice.
- El navegador que es parte del sistema dibuja la ventana, así que un programa es pequeño, pero una ventana simple usa unos 200 MB de memoria.
- La página de la ventana no recibe nada de la red, y muestra los textos como son, también los que tienen `<` y `>`.
- Solo el primer [hilo](threads.md) de un programa puede abrir una ventana, una a la vez.
- Un error que nada trata en `click`, `change` o `view` cierra la ventana y sale de `run`.
