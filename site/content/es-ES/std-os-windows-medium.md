<!-- english: 9daa0a36c8a1 -->

# std.os.windows en el nivel medio

Para lo que solo tiene Windows: el registro, sus discos y sus administradores. Impórtala con `import std.os.windows`. Tiene las mismas funciones en los niveles [alto](std-os-windows-high.md) y [bajo](std-os-windows-low.md).

| Función | Da | |
| --- | --- | --- |
| `windows.read_text(key, name)` | `string` | Un valor con texto. Las variables que contiene, como `%TEMP%`, se sustituyen si el valor es del tipo que las tiene |
| `windows.read_number(key, name)` | `int` | Un valor con un número entero |
| `windows.has_value(key, name)` | `bool` | Si existe ese valor |
| `windows.write_text(key, name, value)` |  | Escribe un valor, y crea la clave si no existe |
| `windows.write_number(key, name, value)` |  | Lo mismo para un número |
| `windows.value_names(key)` | `list[string]` | Los nombres de los valores de una clave |
| `windows.key_names(key)` | `list[string]` | Los nombres de las claves que contiene |
| `windows.delete_value(key, name)` |  | Borra un valor. No pasa nada si no lo hay |
| `windows.delete_key(key)` |  | Borra una clave y sus valores, salvo que contenga otras claves |
| `windows.drives()` | `list[string]` | Los discos, como `C:/` |
| `windows.is_administrator()` | `bool` | Si el programa tiene los derechos de un administrador |

En otros sistemas todas estas funciones fallan, lo que lanza un [error](errors.md): la función que las llama tiene `throws`, o lo trata con `try`. Un archivo que nombra el tipo `string` también necesita [`std.string`](std-string-medium.md). El programa se compila igualmente allí, así que un mismo programa puede servir para todos los sistemas. Pregunta antes a [`os.name()`](std-os-medium.md). Este muestra lo que aparece en Linux y macOS:

```isimud
~ "This needs Windows" => "Esto necesita Windows"
```

```output
Esto necesita Windows
```

## Claves

Una clave se escribe como en el editor del registro, por ejemplo `HKEY_CURRENT_USER\Software\MyGame`. En un texto de un programa cada `\` se escribe dos veces. `HKCU` significa `HKEY_CURRENT_USER`, `HKLM` significa `HKEY_LOCAL_MACHINE`, y `HKCR`, `HKU` y `HKCC` las otras tres.

- Guarda los ajustes de tu programa en `HKEY_CURRENT_USER\Software`. Solo los administradores pueden escribir en `HKEY_LOCAL_MACHINE`.
- El nombre vacío es el valor predeterminado de una clave.
- Las mayúsculas y las minúsculas son iguales en los nombres de claves y valores.

## Límites

- `write_number` ocupa 32 bits para un número de 0 a 4294967295, como espera la mayoría de los programas, y 64 para los demás.
- Solo se pueden leer textos y números. `has_value` también encuentra valores de otros tipos.
- Antes de cambiar lo que pertenece a Windows o a otros programas, guarda una copia: un valor incorrecto puede impedir que se inicien.
