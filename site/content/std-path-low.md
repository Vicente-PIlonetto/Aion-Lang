# std.path at the low level

Takes the paths of files apart and puts them together. It only looks at their text: the files do not have to exist. Import it with `import std.path`. It has the same functions at the [high](std-path-high.md) and [medium](std-path-medium.md) levels.

| Function | Gives | |
| --- | --- | --- |
| `path.name(path)` | `string` | What comes last, as `song.mp3` in `music/song.mp3` |
| `path.folder(path)` | `string` | What comes before the name, as `music` |
| `path.stem(path)` | `string` | The name without its extension, as `song` |
| `path.extension(path)` | `string` | What comes after the last point of the name, as `mp3` |
| `path.join(first, second)` | `string` | A path inside another. If the second is absolute, it is the result |
| `path.is_absolute(path)` | `bool` | Whether it starts at the root of a disk |
| `path.absolute(path)` | `string` | The path from the root |

Only `absolute` can fail, which throws an [error](errors.md). A file that names the type `string` also needs [`std.string`](std-string-low.md).

## Example

`/` separates folders on every system. On Windows, `\` does too, and a path can start with a disk, as in `C:/music`.

```isimud
levelDefine: low

import std.path
import std.string

fn main() {
    let song: string = path.join("music", "song.tar.gz");
    println(song);
    println([path.folder(song), path.name(song), path.stem(song), path.extension(song)]);
    println([path.stem(".hidden"), path.extension(".hidden")]);
}
```

```output
music/song.tar.gz
["music", "song.tar.gz", "song.tar", "gz"]
[".hidden", ""]
```

To see what is on the disk, use [`std.io`](std-io.md).
