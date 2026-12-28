<!-- english: f8257dd01da3 -->

# Instalación

El instalador pone el comando `isimud` en una carpeta de tu usuario, sin permisos de administrador. Isimud también necesita [clang](https://clang.llvm.org) 18 o más reciente, que convierte tus programas en ejecutables.

| Sistema | Estado |
| --- | --- |
| Linux en x86_64 | Probado en cada cambio, y tiene que pasar |
| macOS en Apple silicon | Probado en cada cambio |
| Windows | Probado en cada cambio |
| Cualquier otro | Sin probar |

Hay una versión lista para cada uno de los sistemas probados. En cualquier otro, [compila Isimud desde el código](#build-from-the-source).

## Linux y macOS

**1. Instala clang** con el comando de tu sistema:

| Sistema | Comando |
| --- | --- |
| Debian, Ubuntu | `sudo apt-get install clang curl` |
| Fedora | `sudo dnf install clang` |
| Arch | `sudo pacman -S clang` |
| macOS | `xcode-select --install` |

**2. Instala Isimud.**

```bash
```

**3. Abre una terminal nueva** y [comprueba que funciona](#check-that-it-works).

## Windows

**1. Descarga** [isimud-setup.exe](https://github.com/Vicente-PIlonetto/Isimud/releases/latest/download/isimud-setup.exe) y ábrelo. No está firmado, así que Windows puede avisar de que el editor es desconocido. *Más información* muestra entonces el botón para ejecutarlo.

**2. Elige qué instalar.** Si faltan clang o las herramientas de C++ de Visual Studio, el instalador ofrece descargarlos con winget. Isimud necesita los dos para compilar programas.

**3. Abre una terminal nueva** y [comprueba que funciona](#check-that-it-works).

Para hacer lo mismo sin la ventana, en PowerShell:

```powershell
```

Isimud busca clang en `PATH` y en la carpeta donde LLVM lo instala.

## Comprueba que funciona

```bash
```

Esto muestra `isimud 0.9.0`. Ahora guarda esto como `hello.imud`:

```isimud
~ "Hello, Isimud!" => "¡Hola, Isimud!"
```

```output
¡Hola, Isimud!
```

Después ejecútalo con `isimud run hello.imud`. A continuación, [elige un nivel](levels.md#choose-one-to-learn) y escribe un primer programa.

## Qué cambia el instalador

- Pone el compilador en `~/.isimud/bin`. Para usar otra carpeta, define `ISIMUD_HOME` antes de ejecutarlo.
- Añade esa carpeta a tu `PATH`. En Linux y macOS es una línea en el archivo de inicio de tu shell: zsh, bash y fish tienen el suyo, y otros shells usan `~/.profile`. En Windows es una entrada en el `PATH` de tu usuario.

- `isimud-setup.exe` también da su icono a los archivos `.imud`. Puedes prescindir de esto y del cambio en `PATH`.

Desde una copia del repositorio, `./install.sh --no-path`, o `install.ps1 -NoPath` en Windows, no toca `PATH`.

## Compila desde el código

Así tienes el estado más reciente del proyecto, antes de que se publique. Necesita Git, clang y [Rust](https://rustup.rs) 1.85 o más reciente. En Windows, Rust también necesita las herramientas de C++ de [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/).

```bash
```

En Windows, la última línea es `powershell -ExecutionPolicy Bypass -File install.ps1`.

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

## Si algo sale mal

**No se encuentra `isimud`.** Abre una terminal nueva, pues las que ya están abiertas conservan el `PATH` antiguo. Si usas un shell que no es zsh, bash ni fish, añade `~/.isimud/bin` a su `PATH`.

**``cannot run `clang` ``.** Falta clang o tiene otro nombre. Instálalo, o pon en `ISIMUD_CLANG` su nombre o su ruta completa:

```bash
```

**`clang` es demasiado antiguo.** Isimud necesita clang 18 o más reciente, y el paquete de Debian 12 y Ubuntu 22.04 es anterior. Instala uno de [apt.llvm.org](https://apt.llvm.org) y pon su nombre en `ISIMUD_CLANG`, como arriba.

**clang no encuentra el enlazador, o un archivo como `stdio.h`, en Windows.** Instala las herramientas de C++ de Visual Studio, como se explica [arriba](#windows).
