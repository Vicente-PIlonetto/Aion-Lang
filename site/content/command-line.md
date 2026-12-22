# Command line

| Command | What it does |
| --- | --- |
| `aion run main.aion` | Compiles and runs a program |
| `aion build main.aion` | Writes a native executable to `build/main` |
| `aion build main.aion -o app` | Writes the executable to `app` |
| `aion build main.aion --emit-llvm` | Prints the LLVM IR instead of building |
| `aion check main.aion` | Reports errors without building |
| `aion --version` | Shows the version |
| `aion --help` | Shows the commands |

Give the main file only. The compiler finds the files it [imports](modules.md).

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | Success |
| 1 | The program has errors, or could not be built |
| 2 | The command was not understood |
| 101 | The program panicked |

`aion run` ends with the exit code of the program.

## Environment

`AION_CLANG` names the clang to use. Without it, the compiler looks for `clang` in your `PATH`.
