<!-- english: a3ab68558fed -->

# std.os.linux en el nivel medio

Para lo que solo tiene Linux: sus programas, sus discos y su kernel. Impórtala con `import std.os.linux`. Tiene las mismas funciones en los niveles [alto](std-os-linux-high.md) y [bajo](std-os-linux-low.md).

| Función | Da | |
| --- | --- | --- |
| `linux.release()` | `map[string, string]` | Lo que `/etc/os-release` dice de la distribución, como `ID` y `VERSION_ID` |
| `linux.programs()` | `list[Program]` | Los programas en ejecución, hasta donde este puede verlos |
| `linux.send_signal(id, signal)` |  | Envía una señal a un programa. Sin un número es 15, que le pide que termine |
| `linux.mounts()` | `list[Mount]` | Los discos en uso, y la carpeta de cada uno |
| `linux.load()` | `Load` | Cuántos programas querían un procesador a la vez, de media |
| `linux.uptime()` | `float` | Los segundos desde que arrancó el sistema |
| `linux.setting(name)` | `string` | Un ajuste del kernel, por su nombre en `sysctl` |
| `linux.is_root()` | `bool` | Si el programa tiene los derechos de `root` |

| De un `Program` | Da | |
| --- | --- | --- |
| `id` | `int` | Su número |
| `parent` | `int` | El número del que lo inició, o 0 |
| `name` | `string` | Su nombre. El kernel guarda 15 caracteres |
| `state` | `string` | `R` si se ejecuta, `S` o `D` si espera, `T` si está parado, `Z` si terminó |
| `memory` | `int` | Los bytes que tiene en memoria |

| De un `Mount` | Da | |
| --- | --- | --- |
| `device` | `string` | El disco, como `/dev/sda1` |
| `folder` | `string` | Dónde están sus archivos |
| `kind` | `string` | Cómo los guarda, como `ext4` |
| `is_read_only` | `bool` | Si nadie puede escribir en él |

| De un `Load` | Da | |
| --- | --- | --- |
| `one_minute` | `float` | En el último minuto |
| `five_minutes` | `float` | En los últimos cinco |
| `fifteen_minutes` | `float` | En los últimos quince |

En otros sistemas todas estas funciones fallan, lo que lanza un [error](errors.md): la función que las llama tiene `throws`, o lo trata con `try`. Un archivo que nombra el tipo `string` también necesita [`std.string`](std-string-medium.md). El programa se compila igualmente allí, así que un mismo programa puede servir para todos los sistemas. Pregunta antes a [`os.name()`](std-os-medium.md):

```isimud
~ "Found this program: => "Apareció este programa:
~ "This needs Linux" => "Esto necesita Linux"
```

```output
Apareció este programa: true
Linux
```

## Señales

`send_signal` solo llega a los programas del mismo usuario, salvo que este sea `root`. Los números que más usan los programas:

| Número | Pide |
| --- | --- |
| 1 | leer otra vez los ajustes, en muchos servicios |
| 2 | parar, como hace Ctrl+C |
| 9 | nada: el kernel termina el programa al instante |
| 15 | terminar, después de guardar lo que haga falta |

Para notar una señal así en tu propio programa, usa [`os.should_stop()`](std-os-medium.md#stop).

## Límites

- Un programa puede terminar entre el momento en que aparece en la lista y lo que hagas después, y otro puede recibir su número.
- Algunos sistemas ocultan los programas de otros usuarios.
- Los sistemas pequeños pueden no tener `/etc/os-release`, y entonces `release` falla.
