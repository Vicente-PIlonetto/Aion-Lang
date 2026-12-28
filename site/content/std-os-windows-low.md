# std.os.windows at the low level

For what only Windows has: the registry, its disks and its administrators. Import it with `import std.os.windows`. It has the same functions at the [high](std-os-windows-high.md) and [medium](std-os-windows-medium.md) levels.

| Function | Gives | |
| --- | --- | --- |
| `windows.read_text(key, name)` | `string` | A value with text. Variables in it such as `%TEMP%` are replaced if the value is of the kind that has them |
| `windows.read_number(key, name)` | `i64` | A value with a whole number |
| `windows.has_value(key, name)` | `bool` | Whether there is such a value |
| `windows.write_text(key, name, value)` |  | Writes a value, and makes the key if it is not there |
| `windows.write_number(key, name, value)` |  | The same for a number |
| `windows.value_names(key)` | `list[string]` | The names of the values of a key |
| `windows.key_names(key)` | `list[string]` | The names of the keys inside it |
| `windows.delete_value(key, name)` |  | Deletes a value. Nothing happens if there is none |
| `windows.delete_key(key)` |  | Deletes a key and its values, unless there are other keys inside |
| `windows.drives()` | `list[string]` | The disks, such as `C:/` |
| `windows.is_administrator()` | `bool` | Whether the program has the rights of an administrator |

On other systems all of these functions fail, which throws an [error](errors.md): the function that calls them has `throws`, or handles it with `try`. A file that names the type `string` also needs [`std.string`](std-string-low.md). The program still compiles there, so one program can be for all systems. Ask [`os.name()`](std-os-low.md) first. This one prints what Linux and macOS show:

```isimud
levelDefine: low

import std.os
import std.os.windows
import std.string

fn main() throws {
    let key: string = "HKEY_CURRENT_USER\\Software\\MyGame";
    if os.name() == "windows" {
        windows.write_text(key, "player", "Ana");
        println(windows.read_text(key, "player"));
        windows.delete_key(key);
    } else {
        println("This needs Windows");
    }
}
```

```output
This needs Windows
```

## Keys

A key is written as in the registry editor, such as `HKEY_CURRENT_USER\Software\MyGame`. In a text of a program each `\` is written twice. `HKCU` stands for `HKEY_CURRENT_USER`, `HKLM` for `HKEY_LOCAL_MACHINE`, and `HKCR`, `HKU` and `HKCC` for the other three.

- Keep the settings of your program under `HKEY_CURRENT_USER\Software`. Only administrators may write to `HKEY_LOCAL_MACHINE`.
- The empty name is the default value of a key.
- Upper and lower case are the same in the names of keys and values.

## Limits

- `write_number` takes 32 bits for a number from 0 to 4294967295, as most programs expect, and 64 for others.
- Only text and numbers can be read. `has_value` also finds values of other kinds.
- Before changing what belongs to Windows or to other programs, keep a copy: a wrong value can stop them from starting.
