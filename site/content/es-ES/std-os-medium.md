<!-- english: 8b70cc94c14c -->

# std.os en el nivel medio

Informa sobre el equipo y su sistema, y usa lo que tienen la mayoría de los sistemas. Impórtala con `import std.os`. Tiene las mismas funciones en los niveles [alto](std-os-high.md) y [bajo](std-os-low.md).

| Función | Da | |
| --- | --- | --- |
| `os.name()` | `string` | `linux`, `macos` o `windows` |
| `os.version()` * | `string` | La versión del sistema, como `10.0.22631`. En Linux, la de su kernel |
| `os.description()` * | `string` | El nombre y la versión para que los lean personas, como `Ubuntu 24.04.1 LTS` |
| `os.architecture()` | `string` | El procesador para el que se generó el programa: `x86_64` o `aarch64` |
| `os.processors()` | `int` | Cuántos procesadores puede usar el programa |
| `os.memory()` * | `int` | La memoria del equipo en bytes |
| `os.free_memory()` * | `int` | Cuánta de ella pueden tomar todavía los programas |
| `os.user()` * | `string` | El nombre del usuario |
| `os.computer()` * | `string` | El nombre del equipo |
| [`os.home_folder()`](std-os-medium.md#folders) * | `string` | La carpeta del usuario. Hay otras para la configuración, los datos y más |
| [`os.can_read(path)`](std-os-medium.md#permissions) | `bool` | Si el programa puede leer un archivo. También `can_write` y `can_run` |
| [`os.set_writable(path, allowed)`](std-os-medium.md#permissions) * |  | Cambia eso. También `set_runnable` |
| [`os.create_link(place, target)`](std-os-medium.md#links) * |  | Crea un enlace a un archivo o carpeta |
| [`os.link_target(place)`](std-os-medium.md#links) * | `string` | Adónde lleva un enlace |
| [`os.should_stop()`](std-os-medium.md#stop) | `bool` | Si alguien pidió al programa que pare, como con Ctrl+C |
| [`os.wait_for_stop()`](std-os-medium.md#stop) |  | Espera hasta entonces |

Las marcadas con * pueden fallar, lo que lanza un [error](errors.md): la función que las llama lleva `throws`, o lo trata con `try`. Un archivo que nombra el tipo `string` también necesita [`std.string`](std-string-medium.md).

```isimud
~ "This computer has enough memory" => "Este equipo tiene memoria suficiente"
~ "Ready to start" => "Todo listo para empezar"
```

```output
Este equipo tiene memoria suficiente
Todo listo para empezar
```

Las variables del sistema están en [`std.env`](std-env-medium.md), los archivos en [`std.io`](std-io-medium.md) y los otros programas en [`std.process`](std-process-medium.md). Lo que solo tiene un sistema está en [`std.os.linux`](std-os-linux-medium.md) y [`std.os.windows`](std-os-windows-medium.md).

## Carpetas

Cada sistema tiene sus propios lugares para los archivos de los programas. Estas funciones los encuentran, y todas pueden fallar:

| Función | Linux | macOS | Windows |
| --- | --- | --- | --- |
| `os.home_folder()` | `/home/ana` | `/Users/ana` | `C:/Users/ana` |
| `os.config_folder()` | `~/.config` | `~/Library/Application Support` | `~/AppData/Roaming` |
| `os.data_folder()` | `~/.local/share` | `~/Library/Application Support` | `~/AppData/Local` |
| `os.cache_folder()` | `~/.cache` | `~/Library/Caches` | `~/AppData/Local` |
| `os.temporary_folder()` | `/tmp` | una carpeta del usuario | `~/AppData/Local/Temp` |

Aquí `~` representa la carpeta del usuario. Alguien puede elegir otras carpetas con las variables de su sistema, como `XDG_CONFIG_HOME` en Linux, y las funciones las siguen.

Crea en ellas una carpeta con el nombre de tu programa. Puede que todavía no existan, e `io.create_folder` crea todo lo que falta:

```isimud
```

```output
```

## Permisos

`can_read`, `can_write` y `can_run` dicen lo que puede hacer el programa, y dan `false` si no hay nada ahí. Para una carpeta, `can_run` dice si se puede entrar en ella. Algo puede cambiar justo después de preguntar, así que trata igualmente el error de lo que hagas a continuación.

```isimud
~ "Be kind" => "Sé amable"
```

```output
```

- `set_writable(path, false)` protege un archivo de todos, y `true` deja que su dueño vuelva a escribir. En Linux, `root` siempre puede escribir.
- `set_runnable(path, true)` deja que quienes pueden leer un archivo lo inicien como un programa. En Windows falla, pues ahí decide el final del nombre.
- En Linux y macOS, las dos fallan con un archivo que el programa no puede leer ni escribir.
- En Windows, `set_writable` no afecta a lo que hay en una carpeta.

## Enlaces

Un enlace es un archivo que representa otro archivo o carpeta. `create_link(place, target)` crea uno en `place`. Un destino que no es absoluto parte de la carpeta del enlace:

```isimud
~ "The second one" => "La segunda"
```

```output
La segunda
version-2.txt
true
```

`io.delete_file` borra el enlace y deja el destino. En Windows, solo los administradores pueden crear enlaces, salvo que esté activado el modo de desarrollador.

## Parar

Ctrl+C termina un programa al instante, en medio de lo que hace. Un programa que llama a `should_stop` puede acabar antes:

```isimud
~ "part {part}" => "parte {part}"
~ "saved" => "guardado"
```

```output
parte 1
parte 2
parte 3
guardado
```

- Desde la primera llamada, Ctrl+C solo hace que `should_stop` dé `true`. Un segundo Ctrl+C termina el programa al instante, así que todavía se puede parar uno que se ha bloqueado.
- Lo mismo vale para cuando lo pide el sistema: `SIGTERM` y `SIGHUP` en Linux y macOS, y cerrar la consola en Windows, que espera unos segundos como mucho.
- Lo que está esperando sigue esperando, como `io.read_line` o un `time.sleep` largo.
- El propio `isimud run` termina con Ctrl+C, así que la terminal puede estar lista antes que el programa. Usa `isimud build` para un programa así.
