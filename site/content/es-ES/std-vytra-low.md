<!-- english: 09bdbb0e9178 -->

# std.vytra en el nivel bajo

Programas con ventanas, dibujados con [Vytra UI](https://github.com/Vicente-PIlonetto/VytraUI). Impórtala con `import std.vytra`. Tiene las mismas funciones en los niveles [alto](std-vytra-high.md) y [medio](std-vytra-medium.md).

Por ahora abre ventanas en Linux. Windows y macOS vienen después.

![Una ventana con un campo, un botón y una lista de tareas, en colores oscuros](images/window.jpg "La ventana del [ejemplo](examples.md) con una lista de tareas.")

| Función | Da | |
| --- | --- | --- |
| `vytra.run(title, app, width, height, theme)` |  | Abre una ventana que muestra `app`, y vuelve cuando la persona la cierra. Tiene 800 por 600 puntos si no dices otro tamaño |
| `vytra.title(text)` | Un elemento | El título de la ventana o de una parte de ella |
| `vytra.text(text, muted)` | Un elemento | Un texto. Con `muted` es más discreto |
| `vytra.button(label, click, primary, ghost, enabled)` | Un elemento | Llama a `click` cuando se pulsa |
| `vytra.field(label, value, change, hint, error, placeholder, secret, enabled)` | Un elemento | Una línea para escribir. Llama a `change` con el nuevo texto cada vez que cambia |
| `field.on_enter(call)` | Un elemento | El mismo campo, que también llama a una función cuando la persona pulsa Intro |
| `vytra.row(children)` | Un elemento | Elementos uno al lado del otro. Los que no caben van a la línea siguiente |
| `vytra.column(children)` | Un elemento | Elementos uno debajo del otro |
| `vytra.card(title, children)` | Un elemento | Una superficie con un título, que puede estar vacío |
| `vytra.Screen(app)` | `vytra.Screen` | Lo que muestra `app`, sin una ventana, para pruebas |

Todo lo que sigue a los dos primeros de un botón, y a los tres primeros de un campo, se puede omitir.

## Una primera ventana

Una clase hecha a partir de `vytra.View` guarda los datos del programa, y su `view` dice qué muestra la ventana con esos datos ahora. Después de cada cosa que hace la persona, se llama de nuevo a `view`, y la ventana cambia solo lo que es diferente. Así no hay nada que actualizar a mano: cambia los datos, y la ventana los sigue.

La ventana se abre con `aion run`. `aion test` ejecuta la prueba, que no necesita ventana:

```aion test
```

```output
```

## Campos

Un campo muestra el `value` que le das. Guarda en `change` lo que escribió la persona, o el campo vuelve a lo que tenía. Ahí puedes cambiar el texto, por ejemplo para quitar espacios. Un `error` ocupa el lugar del `hint` y pone el campo en rojo.

```aion test
```

```output
```

## Temas

`theme` es `"auto"`, que sigue al sistema, `"dark"`, `"light"` u `"oled"`, con el fondo negro.

## Pruebas

`vytra.Screen` hace lo que haría una persona: `click(label)` pulsa un botón, `write_in(label, text)` escribe en un campo, `enter(label)` pulsa Intro en él, y `texts()` da todos los textos del primero al último. Un botón que no existe o está desactivado es un [error](errors.md).

## Qué saber

- Linux necesita WebKitGTK 6.0: `webkitgtk-6.0` en Arch, `libwebkitgtk-6.0-4` en Debian y Ubuntu, `webkitgtk6.0` en Fedora. Si falta, `run` falla con un error que lo dice.
- El navegador que es parte del sistema dibuja la ventana, así que un programa es pequeño, pero una ventana simple usa unos 200 MB de memoria.
- La ventana no responde mientras se ejecuta una función tuya. Hazlas cortas.
- La página de la ventana no recibe nada de la red, y muestra los textos como son, también los que tienen `<` y `>`.
- Solo el primer [hilo](threads.md) de un programa puede abrir una ventana, una a la vez.
- Un error que nada trata en `click`, `change` o `view` cierra la ventana y sale de `run`.
