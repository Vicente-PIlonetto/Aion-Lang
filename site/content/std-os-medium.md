# std.os at the medium level

Tells about the computer and its system, and uses what most systems have. Import it with `import std.os`. It has the same functions at the [high](std-os-high.md) and [low](std-os-low.md) levels.

| Function | Gives | |
| --- | --- | --- |
| `os.name()` | `string` | `linux`, `macos` or `windows` |
| `os.version()` * | `string` | The version of the system, such as `10.0.22631`. On Linux, that of its kernel |
| `os.description()` * | `string` | The name and version for people to read, such as `Ubuntu 24.04.1 LTS` |
| `os.architecture()` | `string` | The processor that the program was built for: `x86_64` or `aarch64` |
| `os.processors()` | `int` | How many processors the program can use |
| `os.memory()` * | `int` | The memory of the computer in bytes |
| `os.free_memory()` * | `int` | How much of it programs can still get |
| `os.user()` * | `string` | The name of the user |
| `os.computer()` * | `string` | The name of the computer |
| [`os.home_folder()`](std-os-medium.md#folders) * | `string` | The folder of the user. There are others for settings, data and more |
| [`os.can_read(path)`](std-os-medium.md#permissions) | `bool` | Whether the program may read a file. Also `can_write` and `can_run` |
| [`os.set_writable(path, allowed)`](std-os-medium.md#permissions) * |  | Changes that. Also `set_runnable` |
| [`os.create_link(place, target)`](std-os-medium.md#links) * |  | Makes a link to a file or folder |
| [`os.link_target(place)`](std-os-medium.md#links) * | `string` | Where a link leads |
| [`os.should_stop()`](std-os-medium.md#stop) | `bool` | Whether someone asked the program to stop, as with Ctrl+C |
| [`os.wait_for_stop()`](std-os-medium.md#stop) |  | Waits until then |

Those marked with * can fail, which throws an [error](errors.md): the function that calls them has `throws`, or handles it with `try`. A file that names the type `string` also needs [`std.string`](std-string-medium.md).

```isimud
levelDefine: medium

import std.os

fn main() throws {
    if os.memory() > 500000000 {
        println("This computer has enough memory")
    }
    if os.processors() > 0 {
        println("Ready to start")
    }
}
```

```output
This computer has enough memory
Ready to start
```

Variables of the system are in [`std.env`](std-env-medium.md), files in [`std.io`](std-io-medium.md) and other programs in [`std.process`](std-process-medium.md). What only one system has is in [`std.os.linux`](std-os-linux-medium.md) and [`std.os.windows`](std-os-windows-medium.md).

## Folders

Each system has its own places for the files of programs. These functions find them, and all can fail:

| Function | Linux | macOS | Windows |
| --- | --- | --- | --- |
| `os.home_folder()` | `/home/ana` | `/Users/ana` | `C:/Users/ana` |
| `os.config_folder()` | `~/.config` | `~/Library/Application Support` | `~/AppData/Roaming` |
| `os.data_folder()` | `~/.local/share` | `~/Library/Application Support` | `~/AppData/Local` |
| `os.cache_folder()` | `~/.cache` | `~/Library/Caches` | `~/AppData/Local` |
| `os.temporary_folder()` | `/tmp` | a folder of the user | `~/AppData/Local/Temp` |

Here `~` stands for the folder of the user. Someone can choose other folders with the variables of their system, such as `XDG_CONFIG_HOME` on Linux, and the functions follow them.

Make a folder with the name of your program in them. They may not exist yet, and `io.create_folder` makes all that is missing:

```isimud
levelDefine: medium

import std.io
import std.os
import std.path
import std.string

fn main() throws {
    let folder = path.join(os.temporary_folder(), "my-game")
    io.create_folder(folder)
    io.write_file(path.join(folder, "scores.txt"), "Ana 10")
    println(io.read_file(path.join(folder, "scores.txt")))
    io.delete_folder(folder, true)
}
```

```output
Ana 10
```

## Permissions

`can_read`, `can_write` and `can_run` tell what the program may do, and give `false` if nothing is there. For a folder, `can_run` tells whether it can be entered. Something can change right after you ask, so still handle the error of what you do next.

```isimud
levelDefine: medium

import std.io
import std.os

fn main() throws {
    io.write_file("rules.txt", "Be kind")
    os.set_writable("rules.txt", false)
    println(os.can_read("rules.txt"))
    os.set_writable("rules.txt", true)
    println(os.can_write("rules.txt"))
    println(os.can_run("rules.txt"))
}
```

```output
true
true
false
```

- `set_writable(path, false)` protects a file from everyone, and `true` lets its owner write again. On Linux, `root` can always write.
- `set_runnable(path, true)` lets those who can read a file start it as a program. On Windows this fails, as the ending of the name decides there.
- On Linux and macOS, both fail for a file that the program can neither read nor write.
- On Windows, `set_writable` has no effect on what is in a folder.

## Links

A link is a file that stands for another file or folder. `create_link(place, target)` makes one at `place`. A target that is not absolute starts in the folder of the link:

```isimud
levelDefine: medium

import std.io
import std.os

fn main() throws {
    io.write_file("version-2.txt", "The second one")
    os.create_link("newest.txt", "version-2.txt")
    println(io.read_file("newest.txt"))
    println(os.link_target("newest.txt"))
    println(io.is_link("newest.txt"))
}
```

```output
The second one
version-2.txt
true
```

`io.delete_file` deletes the link and leaves the target. On Windows, only administrators may make links, unless the developer mode is on.

## Stop

Ctrl+C ends a program at once, in the middle of what it does. A program that calls `should_stop` can finish first:

```isimud
levelDefine: medium

import std.os

fn main() throws {
    for part in 1..4 {
        if os.should_stop() {
            break
        }
        println("part {part}")
    }
    println("saved")
}
```

```output
part 1
part 2
part 3
saved
```

- From the first call on, Ctrl+C only makes `should_stop` give `true`. A second Ctrl+C ends the program at once, so one that hangs can still be stopped.
- The same goes for when the system asks: `SIGTERM` and `SIGHUP` on Linux and macOS, and closing the console on Windows, which waits a few seconds at most.
- What waits goes on waiting, such as `io.read_line` or a long `time.sleep`.
- `isimud run` itself ends with Ctrl+C, so the terminal can be ready before the program is. Use `isimud build` for such a program.
