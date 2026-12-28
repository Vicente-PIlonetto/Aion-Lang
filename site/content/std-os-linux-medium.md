# std.os.linux at the medium level

For what only Linux has: its programs, disks and kernel. Import it with `import std.os.linux`. It has the same functions at the [high](std-os-linux-high.md) and [low](std-os-linux-low.md) levels.

| Function | Gives | |
| --- | --- | --- |
| `linux.release()` | `map[string, string]` | What `/etc/os-release` tells about the distribution, such as `ID` and `VERSION_ID` |
| `linux.programs()` | `list[Program]` | The programs that run, as far as this one may see them |
| `linux.send_signal(id, signal)` |  | Sends a signal to a program. Without a number it is 15, which asks it to end |
| `linux.mounts()` | `list[Mount]` | The disks in use, and the folder of each |
| `linux.load()` | `Load` | How many programs wanted a processor at a time, on average |
| `linux.uptime()` | `float` | The seconds since the system started |
| `linux.setting(name)` | `string` | A setting of the kernel, by its name in `sysctl` |
| `linux.is_root()` | `bool` | Whether the program has the rights of `root` |

| Of a `Program` | Gives | |
| --- | --- | --- |
| `id` | `int` | Its number |
| `parent` | `int` | The number of the one that started it, or 0 |
| `name` | `string` | Its name. The kernel keeps 15 characters |
| `state` | `string` | `R` if it runs, `S` or `D` if it waits, `T` if it is stopped, `Z` if it ended |
| `memory` | `int` | The bytes that it has in memory |

| Of a `Mount` | Gives | |
| --- | --- | --- |
| `device` | `string` | The disk, such as `/dev/sda1` |
| `folder` | `string` | Where its files are |
| `kind` | `string` | How it keeps them, such as `ext4` |
| `is_read_only` | `bool` | Whether nobody can write to it |

| Of a `Load` | Gives | |
| --- | --- | --- |
| `one_minute` | `float` | Over the last minute |
| `five_minutes` | `float` | Over the last five |
| `fifteen_minutes` | `float` | Over the last fifteen |

On other systems all of these functions fail, which throws an [error](errors.md): the function that calls them has `throws`, or handles it with `try`. A file that names the type `string` also needs [`std.string`](std-string-medium.md). The program still compiles there, so one program can be for all systems. Ask [`os.name()`](std-os-medium.md) first:

```isimud
levelDefine: medium

import std.os
import std.os.linux
import std.process
import std.string

fn main() throws {
    if os.name() == "linux" {
        for program in linux.programs() {
            if program.id == process.id() { println("Found this program: {program.memory > 0}") }
        }
        println(linux.setting("kernel.ostype"))
    } else {
        println("This needs Linux")
    }
}
```

```output
Found this program: true
Linux
```

## Signals

`send_signal` can only reach the programs of the same user, unless this one is `root`. The numbers that programs use most:

| Number | Asks to |
| --- | --- |
| 1 | read the settings again, for many services |
| 2 | stop, as Ctrl+C does |
| 9 | nothing: the kernel ends the program at once |
| 15 | end, after saving what it has to |

To notice such a signal in your own program, use [`os.should_stop()`](std-os-medium.md#stop).

## Limits

- A program can end between the moment it is listed and what you do next, and another can get its number.
- Some systems hide the programs of other users.
- Small systems may not have `/etc/os-release`, and then `release` fails.
