# ADR 0061: Releases

Status: accepted

## Context

Installing Isimud meant building it, which needs Rust and Git, and on Windows also a variable for the path of clang. That
is a lot to ask from someone who only wants to try the language.

## Decision

- A tag such as `v0.9.0` packs Isimud for each system that CI tests: Linux on x86_64, macOS on Apple silicon and Windows
  on x86_64. The packages are installed and tried first, as they are in every pull request.
- The result is a draft. Only the owner of the repository publishes it.
- Files have the same names in each release, so `releases/latest/download` always leads to the newest. `version.txt`
  says which one that is, and `SHA256SUMS` lets people check what they downloaded.
- `install.sh` and `install.ps1` build the copy of the repository that they are in, and get the release anywhere else.
- `isimud update` does what the installation did: it gets a release or builds the source. It only replaces the compiler
  after the new one ran and told the version it should have. The tools are `curl` and `tar`, which come with Windows
  and macOS, so the compiler needs no code for downloads.
- On Linux the executable is static, so it runs with any C library. In measurements it was as fast as the other one.
  On Windows it has the runtime of Visual C++ in it.
- The graphical installer for Windows is made with Inno Setup. It needs no administrator and uses the same folder as
  the script.

## Alternatives

- **LLVM in the package** would make clang unnecessary, but it is over 100 MB, and programs would still need the linker
  and the C library of the system. The installer for Windows offers to get them instead.
- **Packages for each distribution** can follow when someone maintains them.

## Limits

- Nothing is signed. Windows warns about `isimud-setup.exe`, and `SHA256SUMS` only finds broken downloads, as it comes
  from the same place.
- After `isimud update`, the settings of Windows show the version of the installer.
