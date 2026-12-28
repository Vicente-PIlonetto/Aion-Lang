# Install

This takes a few steps and no knowledge of programming. You install two things: Isimud, and [clang](https://clang.llvm.org), a free tool that Isimud uses to turn your programs into executables.

Go to your system: [Windows](#windows), [Linux](#linux) or [macOS](#macos). Then [write a first program](#check-that-it-works) and [set up an editor](#set-up-vs-code). If a step fails, look at [what can go wrong](#if-something-goes-wrong).

If you have AION, the old name of Isimud, do the same. The installer takes its place and keeps your programs.

## Windows

1. Download [isimud-setup.exe](https://github.com/Vicente-PIlonetto/Isimud/releases/latest/download/isimud-setup.exe).
2. Open the file. Windows may say that it protected your PC, because the installer is not signed. Click *More info*, then *Run anyway*.
3. Choose the language, accept the license, and leave the folder as it is.
4. In the list of tasks, leave everything checked. *Install clang* and *Install the C++ tools of Visual Studio* are there only if your computer does not have them, and Isimud needs both.
5. Click *Install*. A window opens for each of those tools, and Windows asks for permission. The C++ tools have several GB, so this step can take long.
6. When it is done, open the Start menu, type `terminal` or `powershell`, and press Enter. Use a new window, as those already open do not know Isimud yet.
7. [Check that it works](#check-that-it-works).

The installer needs Windows 10 or 11 of 64 bits.

### Without the installer window

These lines do the same in PowerShell. Leave out the first two if you already have clang and the C++ tools:

```powershell
winget install LLVM.LLVM
winget install Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
irm https://raw.githubusercontent.com/Vicente-PIlonetto/Isimud/main/install.ps1 | iex
```

Then open a new window of PowerShell and [check that it works](#check-that-it-works). Isimud finds clang in `PATH`, or in the folder where LLVM installs it.

## Linux

**1. Open a terminal.** In most systems, `Ctrl` + `Alt` + `T` does it, or look for *Terminal* among the programs.

**2. Install clang.** Copy the line for your system, paste it into the terminal with `Ctrl` + `Shift` + `V`, and press Enter. It asks for your password, which does not show while you type:

| System | Command |
| --- | --- |
| Ubuntu, Debian, Mint | `sudo apt-get install clang curl` |
| Fedora | `sudo dnf install clang` |
| Arch, Manjaro | `sudo pacman -S clang` |

Isimud needs clang 18 or newer. Ubuntu 24.04 and Debian 13 have it, and [older ones need another step](#if-something-goes-wrong).

**3. Install Isimud.** This line downloads it into a folder of your user, without a password:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://raw.githubusercontent.com/Vicente-PIlonetto/Isimud/main/install.sh | sh
```

**4. Close the terminal and open a new one,** so that it finds Isimud. Then [check that it works](#check-that-it-works).

## macOS

**1. Open a terminal.** Press `Cmd` + `Space`, type `terminal` and press Enter.

**2. Install clang.** It comes with the tools of Apple. Paste this line, press Enter, and click *Install* in the window that opens:

```bash
xcode-select --install
```

**3. Install Isimud.** This line downloads it into a folder of your user. It needs a Mac with Apple silicon, which is an M1 or newer:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://raw.githubusercontent.com/Vicente-PIlonetto/Isimud/main/install.sh | sh
```

**4. Close the terminal and open a new one,** so that it finds Isimud. Then [check that it works](#check-that-it-works).

## Check that it works

In the new terminal, type this and press Enter:

```bash
isimud --version
```

It shows `isimud 0.10.0`, or a newer version. Now make a first program and run it:

```bash
isimud new hello
cd hello
isimud run
```

The last line shows `Hello, Isimud!`. The program is in the file `src/main.izu` of the folder `hello`, and is only this:

```isimud
println("Hello, Isimud!")
```

```output
Hello, Isimud!
```

Change the text between the quotes, save the file, and use `isimud run` again. Next, [choose a level](levels.md#choose-one-to-learn) and learn the language from there.

## Set up VS Code

The extension colors Isimud code, shows errors and types, suggests what fits where you are, and adds a button that runs the open file. These lines download it and install it, from any folder. On Windows, in PowerShell:

```powershell
Invoke-WebRequest https://github.com/Vicente-PIlonetto/Isimud/releases/latest/download/isimud-lang.vsix -OutFile "$env:TEMP\isimud-lang.vsix"
code --install-extension "$env:TEMP\isimud-lang.vsix" --force
```

On Linux and macOS:

```bash
curl -fL https://github.com/Vicente-PIlonetto/Isimud/releases/latest/download/isimud-lang.vsix -o /tmp/isimud-lang.vsix
code --install-extension /tmp/isimud-lang.vsix --force
```

Without a terminal, download [isimud-lang.vsix](https://github.com/Vicente-PIlonetto/Isimud/releases/latest/download/isimud-lang.vsix), open the Extensions view of VS Code, and choose *Install from VSIX...* in its `...` menu.

If the extension does not find the compiler, set `isimud.path` to its full path in the settings.

[Other editors](editors.md) work too.

## If something goes wrong

**`isimud` is not found.** Check the spelling, with a `d` at the end. Then open a new terminal, as those already open keep the old `PATH`. If you use a shell other than zsh, bash or fish, add `~/.isimud/bin` to its `PATH`.

**``cannot run `clang` ``.** Clang is missing or has another name. Install it, or set `ISIMUD_CLANG` to its name or full path:

```bash
ISIMUD_CLANG=clang-23 isimud run hello.izu
```

**`clang` is too old.** Isimud needs clang 18 or newer, and the package of Debian 12 and Ubuntu 22.04 is older. Install one from [apt.llvm.org](https://apt.llvm.org) and set `ISIMUD_CLANG` to its name, as above.

**clang cannot find the linker, or a file such as `stdio.h`, on Windows.** Install the C++ tools of Visual Studio, as [above](#windows).

## Update

On Linux, macOS and Windows:

```bash
isimud update
```

It gets the newest release and replaces the compiler, after it checks that the new one runs. If something fails, the one you have stays. `isimud update --check` only says whether there is a newer version. The [changelog](https://github.com/Vicente-PIlonetto/Isimud/blob/main/CHANGELOG.md) says what is new. Until the first stable version, a new one can change how the language works.

If you built Isimud from its source, this builds the newest source instead. To change to releases, install one as above.

## Remove

On Linux and macOS:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://raw.githubusercontent.com/Vicente-PIlonetto/Isimud/main/install.sh | sh -s -- --uninstall
```

On Windows, if you used `isimud-setup.exe`, remove Isimud in the settings, under *Apps*. If you used PowerShell:

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/Vicente-PIlonetto/Isimud/main/install.ps1))) -Uninstall
```

This removes the compiler and the `PATH` entry.

## What the installer changes

- It puts the compiler in `~/.isimud/bin`. To use another folder, set `ISIMUD_HOME` before you run it.
- It adds that folder to your `PATH`. On Linux and macOS this is one line in the startup file of your shell: zsh, bash and fish have their own, and other shells use `~/.profile`. On Windows it is an entry in the `PATH` of your user.

- `isimud-setup.exe` also gives `.izu` files their icon. You can leave out this and the change of `PATH`.

From a copy of the repository, `./install.sh --no-path`, or `install.ps1 -NoPath` on Windows, leaves `PATH` alone.

## Tested systems

| System | State |
| --- | --- |
| Linux on x86_64 | Tested on every change, and required to pass |
| macOS on Apple silicon | Tested on every change |
| Windows | Tested on every change |
| Anything else | Untested |

There is a release for each of these systems. On any other, [build Isimud from its source](#build-from-the-source).

## Build from the source

This gives you the latest state of the project, before it is released. It needs Git, clang and [Rust](https://rustup.rs) 1.85 or newer. On Windows, Rust also needs the C++ tools of [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/).

```bash
git clone https://github.com/Vicente-PIlonetto/Isimud.git
cd Isimud
./install.sh
```

On Windows, the last line is `powershell -ExecutionPolicy Bypass -File install.ps1`.
