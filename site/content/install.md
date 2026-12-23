# Install

AION has no packaged release yet, so the installer builds the compiler from its source. It needs no administrator rights and makes the `aion` command work in any folder.

| System | State |
| --- | --- |
| Linux on x86_64 | Tested on every change, and required to pass |
| macOS on Apple silicon | Tested on every change |
| Windows | Tested on every change |
| Anything else | Untested |

## Linux and macOS

**1. Install the tools.** AION needs Git, [Rust](https://rustup.rs) 1.85 or newer, and [clang](https://clang.llvm.org) 18 or newer, which turns your programs into executables. Clang 23 is tested. Versions from 15 on should work, but are not tested.

Install Git and clang with the command for your system:

| System | Command |
| --- | --- |
| Debian, Ubuntu | `sudo apt-get install git clang` |
| Fedora | `sudo dnf install git clang` |
| Arch | `sudo pacman -S git clang` |
| macOS | `xcode-select --install` |

Then install Rust:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

**2. Install AION.**

```bash
git clone https://github.com/Vicente-PIlonetto/Aion-Lang.git
cd Aion-Lang
./install.sh
```

**3. Open a new terminal** and [check that it works](#check-that-it-works).

## Windows

**1. Install the tools.** In PowerShell:

```powershell
winget install Git.Git Rustlang.Rustup LLVM.LLVM
```

Rust also needs the C++ tools of [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/). Choose "Desktop development with C++" in its installer.

LLVM does not add itself to `PATH` when winget installs it. Tell AION where clang is:

```powershell
[Environment]::SetEnvironmentVariable("AION_CLANG", "C:\Program Files\LLVM\bin\clang.exe", "User")
```

**2. Install AION.** In a new PowerShell window:

```powershell
git clone https://github.com/Vicente-PIlonetto/Aion-Lang.git
cd Aion-Lang
powershell -ExecutionPolicy Bypass -File install.ps1
```

**3. Open a new terminal** and check that it works.

## Check that it works

```bash
aion --version
```

This prints `aion 0.1.0-dev`. Now save this as `hello.aion`:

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

To leave `PATH` alone, use `./install.sh --no-path`, or `install.ps1 -NoPath` on Windows.

## Set up VS Code

The extension colors AION code, shows errors and types, suggests what fits where you are, and adds a button that runs the open file. It needs Python 3 to be packed. In the `Aion-Lang` folder:

```bash
python3 editors/vscode/package.py
code --install-extension build/aion-lang.vsix
```

On Windows, write `python` instead of `python3`. If the extension does not find the compiler, set `aion.path` to its full path in the settings.

[Other editors](editors.md) work too.

## Update

On Linux, macOS and Windows:

```bash
aion update
```

It takes the newest source from GitHub, builds it and replaces the compiler. If the build fails, the one you have stays. `aion update --check` only says whether there is a newer version.

As there is no release yet, this is the latest state of the project, and it can change how the language works. The [changelog](https://github.com/Vicente-PIlonetto/Aion-Lang/blob/main/CHANGELOG.md) says what is new.

An `aion` from before this command needs `git pull` and the installer once more, in the `Aion-Lang` folder.

## Remove

```bash
./install.sh --uninstall
```

On Windows:

```powershell
powershell -ExecutionPolicy Bypass -File install.ps1 -Uninstall
```

This removes the compiler and the `PATH` entry. You can then delete the `Aion-Lang` folder.

## If something goes wrong

**`aion` is not found.** Open a new terminal, as those already open keep the old `PATH`. If you use a shell other than zsh, bash or fish, add `~/.aion/bin` to its `PATH`.

**``cannot run `clang` ``.** Clang is missing or has another name. Install it, or set `AION_CLANG` to its name or full path:

```bash
AION_CLANG=clang-23 aion run hello.aion
```

**`clang` is too old.** AION needs clang 18 or newer, and the package of Debian 12 and Ubuntu 22.04 is older. Install one from [apt.llvm.org](https://apt.llvm.org) and set `AION_CLANG` to its name, as above.

**`cargo` is not found.** Open a new terminal after installing Rust.

**`linker link.exe not found` on Windows.** Install the Visual Studio Build Tools described above.
