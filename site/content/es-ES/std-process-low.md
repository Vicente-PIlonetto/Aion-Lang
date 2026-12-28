<!-- english: fc9243b49ccd -->

# std.process en el nivel bajo

Inicia otros programas y termina este. Impórtala con `import std.process`. Tiene las mismas funciones en los niveles [alto](std-process-high.md) y [medio](std-process-medium.md).

| Función | Da | |
| --- | --- | --- |
| `process.run(program, args)` | `Output` | Ejecuta un programa hasta que termina y guarda lo que escribe. Pueden seguir `input` y `folder` |
| `process.shell(command)` | `Output` | Ejecuta un comando en el shell del sistema. Pueden seguir `input` y `folder` |
| `process.start(program, args)` | `Process` | Inicia un programa que comparte la pantalla y el teclado, y sigue. Puede seguir `folder` |
| `process.exit(code)` |  | Termina este programa, con 0 o un código hasta 255 |
| `process.id()` | `i64` | El número que el sistema dio a este programa |

| De un `Output` | Da | |
| --- | --- | --- |
| `code` | `i64` | 0 si todo fue bien |
| `output` | `string` | Lo que escribió el programa |
| `errors` | `string` | Lo que escribió como errores |
| `ok()` | `bool` | Si el código es 0 |

| De un `Process` | Da | |
| --- | --- | --- |
| `wait()` | `i64` | Espera hasta que termina y da su código |
| `is_running()` | `bool` | Si todavía se está ejecutando |
| `stop()` |  | Lo termina al instante |

`run`, `shell`, `start` y las funciones de un `Process` pueden fallar, lo que lanza un [error](errors.md): la función que las llama lleva `throws`, o lo trata con `try`. Un archivo que nombra el tipo `string` también necesita [`std.string`](std-string-low.md).

## run

Los argumentos son una lista y llegan al programa como están. Ningún shell los lee, así que un texto que escribió un usuario no puede iniciar otra cosa. El programa lee `input` y empieza en `folder`:

```isimud
~ "pear\napple\n" => "uva\npera\n"
~ "it did not start" => "no se inició"
```

```output
pera
uva
true
no se inició
```

## shell

`process.shell("ls *.txt | wc -l")` ejecuta un comando como si lo escribieras, con `|`, `*`, `>` y las variables del sistema. Da un `Output`, como `run`:

```isimud
~ echo apple && echo pear => echo uva && echo pera
```

```output
uva
pera
3
```

- **Nunca pongas un texto de fuera en un comando.** El shell lo lee todo, así que un nombre como `x; rm -r .` borraría archivos. Usa `run`, cuyos argumentos no lee ningún shell.
- El shell es `sh` en Linux y macOS y `cmd` en Windows, y la mayoría de los comandos cambia entre ellos.
- Un comando que el shell no encuentra no es un error: su `code` no es 0, y `errors` dice por qué.

## Códigos

Que un programa falle no es un error de este: mira `code`. Si lo terminó una señal, el código es 128 más el número de la señal.

## exit

`process.exit(2)` termina el programa al instante. Lo que se escribió se conserva, pero no se ejecuta ningún `finally` ni ningún `drop`.

## Límites

- Lo que escribe un programa tiene que ser texto UTF-8. En Windows, el texto en la página de códigos de la consola se convierte.
- En Windows, los archivos `.bat` y `.cmd` no se inician directamente, ya que `cmd` lee los argumentos con reglas con las que un texto podría iniciar otros programas.
