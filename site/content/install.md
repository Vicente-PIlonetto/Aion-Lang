# Install

The installer puts the `aion` command in a folder of your user, without administrator rights. AION also needs [clang](https://clang.llvm.org) 18 or newer, which turns your programs into executables.

| System | State |
| --- | --- |
| Linux on x86_64 | Tested on every change, and required to pass |
| macOS on Apple silicon | Tested on every change |
| Windows | Tested on every change |
| Anything else | Untested |

There is a release for each of the tested systems. On any other, [build AION from its source](#build-from-the-source).

## Linux and macOS

**1. Install clang** with the command for your system:

| System | Command |
| --- | --- |
| Debian, Ubuntu | `sudo apt-get install clang curl` |
| Fedora | `sudo dnf install clang` |
| Arch | `sudo pacman -S clang` |
| macOS | `xcode-select --install` |

**2. Install AION.**

```bash
curl --proto '=https' --tlsv1.2 -sSf https://raw.githubusercontent.com/Vicente-PIlonetto/Aion-Lang/main/install.sh | sh
```

**3. Open a new terminal** and [check that it works](#check-that-it-works).

## Windows

**1. Download** [aion-setup.exe](https://github.com/Vicente-PIlonetto/Aion-Lang/releases/latest/download/aion-setup.exe) and open it. It is not signed, so Windows may warn about an unknown publisher. *More info* then shows the button to run it.

**2. Choose what to install.** If clang or the C++ tools of Visual Studio are missing, the installer offers to get them with winget. AION needs both to compile programs.

**3. Open a new terminal** and [check that it works](#check-that-it-works).

To do the same without the window, in PowerShell:

```powershell
winget install LLVM.LLVM
winget install Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
irm https://raw.githubusercontent.com/Vicente-PIlonetto/Aion-Lang/main/install.ps1 | iex
```

AION finds clang in `PATH`, or in the folder where LLVM installs it.

## Check that it works

```bash
aion --version
```

This prints `aion 0.9.0`. Now save this as `hello.aion`:

```aion
println("Hello, AION!")
```

```output
Hello, AION!
```

Then run it with `aion run hello.aion`. Next, [choose a level](levels.md#choose-one-to-learn) and write a first program.

## What the installer changes

- It puts the compiler in `~/.aion/bin`. To use another folder, set `AION_HOME` before you run it.
- It adds that folder to your `PATH`. On Linux and macOS this is one line in the startup file of your shell: zsh, bash and fish have their own, and other shells use `~/.profile`. On Windows it is an entry in the `PATH` of your user.

- `aion-setup.exe` also gives `.aion` files their icon. You can leave out this and the change of `PATH`.

From a copy of the repository, `./install.sh --no-path`, or `install.ps1 -NoPath` on Windows, leaves `PATH` alone.

## Build from the source

This gives you the latest state of the project, before it is released. It needs Git, clang and [Rust](https://rustup.rs) 1.85 or newer. On Windows, Rust also needs the C++ tools of [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/).

```bash
git clone https://github.com/Vicente-PIlonetto/Aion-Lang.git
cd Aion-Lang
./install.sh
```

On Windows, the last line is `powershell -ExecutionPolicy Bypass -File install.ps1`.

## Set up VS Code

The extension colors AION code, shows errors and types, suggests what fits where you are, and adds a button that runs the open file. These lines download it and install it, from any folder. On Windows, in PowerShell:

```powershell
Invoke-WebRequest https://github.com/Vicente-PIlonetto/Aion-Lang/releases/latest/download/aion-lang.vsix -OutFile "$env:TEMP\aion-lang.vsix"
code --install-extension "$env:TEMP\aion-lang.vsix" --force
```

On Linux and macOS:

```bash
curl -fL https://github.com/Vicente-PIlonetto/Aion-Lang/releases/latest/download/aion-lang.vsix -o /tmp/aion-lang.vsix
code --install-extension /tmp/aion-lang.vsix --force
```

Without a terminal, download [aion-lang.vsix](https://github.com/Vicente-PIlonetto/Aion-Lang/releases/latest/download/aion-lang.vsix), open the Extensions view of VS Code, and choose *Install from VSIX...* in its `...` menu.

If the extension does not find the compiler, set `aion.path` to its full path in the settings.

[Other editors](editors.md) work too.

## Update

On Linux, macOS and Windows:

```bash
aion update
```

It gets the newest release and replaces the compiler, after it checks that the new one runs. If something fails, the one you have stays. `aion update --check` only says whether there is a newer version. The [changelog](https://github.com/Vicente-PIlonetto/Aion-Lang/blob/main/CHANGELOG.md) says what is new. Until the first stable version, a new one can change how the language works.

If you built AION from its source, this builds the newest source instead. To change to releases, install one as above.

## Remove

On Linux and macOS:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://raw.githubusercontent.com/Vicente-PIlonetto/Aion-Lang/main/install.sh | sh -s -- --uninstall
```

On Windows, if you used `aion-setup.exe`, remove AION in the settings, under *Apps*. If you used PowerShell:

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/Vicente-PIlonetto/Aion-Lang/main/install.ps1))) -Uninstall
```

This removes the compiler and the `PATH` entry.

## If something goes wrong

**`aion` is not found.** Open a new terminal, as those already open keep the old `PATH`. If you use a shell other than zsh, bash or fish, add `~/.aion/bin` to its `PATH`.

**``cannot run `clang` ``.** Clang is missing or has another name. Install it, or set `AION_CLANG` to its name or full path:

```bash
AION_CLANG=clang-23 aion run hello.aion
```

**`clang` is too old.** AION needs clang 18 or newer, and the package of Debian 12 and Ubuntu 22.04 is older. Install one from [apt.llvm.org](https://apt.llvm.org) and set `AION_CLANG` to its name, as above.

**clang cannot find the linker, or a file such as `stdio.h`, on Windows.** Install the C++ tools of Visual Studio, as [above](#windows).
