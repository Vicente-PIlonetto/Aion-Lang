<!-- english: 9877b3605f2d -->

# Instalación

Son pocos pasos, y no hace falta saber programar. Instalas dos cosas: Isimud y [clang](https://clang.llvm.org), una herramienta gratuita que Isimud usa para convertir tus programas en ejecutables.

Ve a tu sistema: [Windows](#windows), [Linux](#linux) o [macOS](#macos). Después, [haz el primer programa](#check-that-it-works) y [configura un editor](#set-up-vs-code). Si un paso falla, mira [qué puede salir mal](#if-something-goes-wrong).

Si tienes AION, el nombre antiguo de Isimud, haz lo mismo. El instalador ocupa su lugar y conserva tus programas.

## Windows

1. Descarga [isimud-setup.exe](https://github.com/Vicente-PIlonetto/Isimud/releases/latest/download/isimud-setup.exe).
2. Abre el archivo. Windows puede decir que protegió tu PC, porque el instalador no está firmado. Haz clic en *Más información* y después en *Ejecutar de todas formas*.
3. Elige el idioma, inglés o portugués, acepta la licencia y deja la carpeta como está.
4. En la lista de tareas, deja todo marcado. *Install clang* e *Install the C++ tools of Visual Studio* solo aparecen si tu ordenador no tiene esos programas, e Isimud necesita los dos.
5. Haz clic en *Install*. Se abre una ventana para cada una de esas herramientas, y Windows pide permiso. Las herramientas de C++ ocupan varios GB, así que este paso puede tardar.
6. Cuando termine, abre el menú Inicio, escribe `terminal` o `powershell` y pulsa Enter. Usa una ventana nueva, porque las que ya estaban abiertas todavía no conocen Isimud.
7. [Comprueba que funciona](#check-that-it-works).

El instalador necesita Windows 10 u 11 de 64 bits.

### Sin la ventana del instalador

Estas líneas hacen lo mismo en PowerShell. Omite las dos primeras si ya tienes clang y las herramientas de C++:

```powershell
```

Después abre una ventana nueva de PowerShell y [comprueba que funciona](#check-that-it-works). Isimud busca clang en `PATH` y en la carpeta donde LLVM lo instala.

## Linux

**1. Abre una terminal.** En la mayoría de los sistemas, `Ctrl` + `Alt` + `T` lo hace, o busca *Terminal* entre los programas.

**2. Instala clang.** Copia la línea de tu sistema, pégala en la terminal con `Ctrl` + `Shift` + `V` y pulsa Enter. Pide tu contraseña, que no se ve mientras escribes:

| Sistema | Comando |
| --- | --- |
| Ubuntu, Debian, Mint | `sudo apt-get install clang curl` |
| Fedora | `sudo dnf install clang` |
| Arch, Manjaro | `sudo pacman -S clang` |

Isimud necesita clang 18 o más reciente. Ubuntu 24.04 y Debian 13 ya lo tienen, y [los más antiguos necesitan un paso más](#if-something-goes-wrong).

**3. Instala Isimud.** Esta línea lo descarga en una carpeta de tu usuario, sin contraseña:

```bash
```

**4. Cierra la terminal y abre una nueva,** para que encuentre Isimud. Después [comprueba que funciona](#check-that-it-works).

## macOS

**1. Abre una terminal.** Pulsa `Cmd` + `Espacio`, escribe `terminal` y pulsa Enter.

**2. Instala clang.** Viene con las herramientas de Apple. Pega esta línea, pulsa Enter y haz clic en *Instalar* en la ventana que se abre:

```bash
```

**3. Instala Isimud.** Esta línea lo descarga en una carpeta de tu usuario. Hace falta un Mac con Apple silicon, es decir, M1 o más reciente:

```bash
```

**4. Cierra la terminal y abre una nueva,** para que encuentre Isimud. Después [comprueba que funciona](#check-that-it-works).

## Comprueba que funciona

En la terminal nueva, escribe esto y pulsa Enter:

```bash
```

Aparece `isimud 0.10.0`, o una versión más reciente. Ahora crea el primer programa y ejecútalo:

```bash
```

La última línea muestra `Hello, Isimud!`. El programa está en el archivo `src/main.izu` de la carpeta `hello`, y es solo esto:

```isimud
```

```output
```

Cambia el texto entre las comillas, guarda el archivo y usa `isimud run` otra vez. Después, [elige un nivel](levels.md#choose-one-to-learn) y aprende el lenguaje desde ahí.

## Configura VS Code

La extensión colorea el código de Isimud, muestra errores y tipos, sugiere lo que cabe donde estás y añade un botón que ejecuta el archivo abierto. Estas líneas la descargan y la instalan, desde cualquier carpeta. En Windows, en PowerShell:

```powershell
```

En Linux y macOS:

```bash
```

Sin terminal, descarga [isimud-lang.vsix](https://github.com/Vicente-PIlonetto/Isimud/releases/latest/download/isimud-lang.vsix), abre la vista Extensiones de VS Code y elige *Instalar desde VSIX...* en su menú `...`.

Si la extensión no encuentra el compilador, pon su ruta completa en `isimud.path`, en la configuración.

[Otros editores](editors.md) también funcionan.

## Si algo sale mal

**No se encuentra `isimud`.** Comprueba que lo escribiste bien, con `d` al final. Después abre una terminal nueva, pues las que ya están abiertas conservan el `PATH` antiguo. Si usas un shell que no es zsh, bash ni fish, añade `~/.isimud/bin` a su `PATH`.

**``cannot run `clang` ``.** Falta clang o tiene otro nombre. Instálalo, o pon en `ISIMUD_CLANG` su nombre o su ruta completa:

```bash
```

**`clang` es demasiado antiguo.** Isimud necesita clang 18 o más reciente, y el paquete de Debian 12 y Ubuntu 22.04 es anterior. Instala uno de [apt.llvm.org](https://apt.llvm.org) y pon su nombre en `ISIMUD_CLANG`, como arriba.

**clang no encuentra el enlazador, o un archivo como `stdio.h`, en Windows.** Instala las herramientas de C++ de Visual Studio, como se explica [arriba](#windows).

## Actualiza

En Linux, macOS y Windows:

```bash
```

Descarga la versión más reciente y reemplaza el compilador, después de comprobar que el nuevo funciona. Si algo falla, se queda el que tienes. `isimud update --check` solo dice si hay una versión más reciente. El [historial de cambios](https://github.com/Vicente-PIlonetto/Isimud/blob/main/CHANGELOG.md) dice qué hay de nuevo. Hasta la primera versión estable, una nueva puede cambiar cómo funciona el lenguaje.

Si compilaste Isimud desde el código, esto compila el código más reciente. Para pasar a las versiones publicadas, instala una como se explica arriba.

## Desinstala

En Linux y macOS:

```bash
```

En Windows, si usaste `isimud-setup.exe`, quita Isimud en la configuración, en *Aplicaciones*. Si usaste PowerShell:

```powershell
```

Esto quita el compilador y la entrada en `PATH`.

## Qué cambia el instalador

- Pone el compilador en `~/.isimud/bin`. Para usar otra carpeta, define `ISIMUD_HOME` antes de ejecutarlo.
- Añade esa carpeta a tu `PATH`. En Linux y macOS es una línea en el archivo de inicio de tu shell: zsh, bash y fish tienen el suyo, y otros shells usan `~/.profile`. En Windows es una entrada en el `PATH` de tu usuario.

- `isimud-setup.exe` también da su icono a los archivos `.izu`. Puedes prescindir de esto y del cambio en `PATH`.

Desde una copia del repositorio, `./install.sh --no-path`, o `install.ps1 -NoPath` en Windows, no toca `PATH`.

## Sistemas probados

| Sistema | Estado |
| --- | --- |
| Linux en x86_64 | Probado en cada cambio, y tiene que pasar |
| macOS en Apple silicon | Probado en cada cambio |
| Windows | Probado en cada cambio |
| Cualquier otro | Sin probar |

Hay una versión lista para cada uno de estos sistemas. En cualquier otro, [compila Isimud desde el código](#build-from-the-source).

## Compila desde el código

Así tienes el estado más reciente del proyecto, antes de que se publique. Necesita Git, clang y [Rust](https://rustup.rs) 1.85 o más reciente. En Windows, Rust también necesita las herramientas de C++ de [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/).

```bash
```

En Windows, la última línea es `powershell -ExecutionPolicy Bypass -File install.ps1`.
