<!-- english: ff3dfba2b435 -->

# Encuentra errores con un depurador

Un depurador detiene un programa en una línea, muestra lo que contienen sus variables y sigue paso a paso. En Linux, `isimud debug` compila un programa y lo abre en [gdb](https://sourceware.org/gdb/), que se instala desde tu sistema. En Windows y macOS, usa [otro depurador](#other-debuggers).

```bash
```

En un proyecto, `isimud debug` no necesita un archivo. Lo que va después del archivo, o de `--`, es para el programa, como en `isimud debug main.imud one two`.

## Una primera sesión

Este programa tiene un error:

```isimud
```

```output
```

La media es 8. Para ver qué pasa, detente en la línea 5, donde la función devuelve el resultado:

```text
```

`total` es 12 y no 24, pues la línea 4 tiene `=` en lugar de `+=`.

| Comando | Qué hace |
| --- | --- |
| `break main.imud:5` | Se detiene cada vez que el programa llega a la línea 5 |
| `break average` | Se detiene cuando empieza la función |
| `run` | Inicia el programa |
| `next` | Ejecuta una línea |
| `step` | Hace lo mismo, pero entra en las funciones a las que llama |
| `finish` | Ejecuta hasta que la función termina |
| `continue` | Ejecuta hasta la próxima parada |
| `info locals`, `info args` | Muestran las variables y los parámetros |
| `print total` | Muestra una variable. `print *node` muestra los campos de un objeto |
| `backtrace` | Muestra qué función llamó a cuál |
| `quit` | Lo termina |

## Lo que ves

- Los textos, listas y mapas muestran lo que contienen. De un objeto aparece su dirección, pues varias variables pueden tener el mismo.
- De un enum, `variant` dice cuál es la variante. Solo los campos de esa significan algo.
- Una variable aparece cuando tiene su primer valor. Por debajo del nivel alto, solo hasta que termina su bloque.
- `step` pasa de largo las funciones de la biblioteca estándar.
- Un valor del tipo `any`, una interfaz, un error, un `Shared` o un `Channel` solo muestra una dirección.

## Otros depuradores

`isimud build` siempre escribe lo que necesitan los depuradores, salvo con `--release`. En Linux y macOS es DWARF, para gdb o lldb, y en Windows, un archivo `.pdb` junto al programa, para el depurador de Visual Studio o WinDbg. gdb no puede leer este último.

Solo se prueba gdb en Linux, y solo ahí los textos, listas y mapas muestran lo que contienen. En los demás ves cómo están guardados en la memoria: una cabecera con el `length` y después el primer elemento.

## VS Code

Con la [extensión](editors.md#vs-code) puedes hacer clic junto a una línea para detenerte ahí. Para iniciar programas desde el editor en Linux, instala también la extensión *C/C++* de Microsoft y gdb. Escribe una vez el script que muestra los valores de Isimud:

```bash
```

Después añade esto a `.vscode/launch.json`, con el nombre de tu programa:

```json
```

Ejecuta `isimud build` antes de iniciarlo con F5.
