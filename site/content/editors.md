# Editors

`isimud lsp` tells an editor what the compiler knows about your code. Any editor that speaks the [Language Server Protocol](https://microsoft.github.io/language-server-protocol/) can use it.

## What works

| Feature | What it does |
| --- | --- |
| Errors | Shows the errors and [warnings](command-line.md#warnings) of the compiler as you type, also in files that import what you change |
| Suggestions | Lists the names, fields, methods, types and keywords that fit where you are |
| Missing imports | Adds the `import` of a module of the library when you choose a suggestion after its name, as in `io.`, or a quick fix on the error |
| Hover | Shows the type of a variable or how a function is declared, and the comment right above it |
| Go to definition | Goes to where a name is declared, in any file |
| Find references | Finds a name in the whole [project](command-line.md#projects), or in the open files outside one |
| Outline | Lists the types, functions, constants and variables of a file |
| Format | Writes the file as [`isimud fmt`](command-line.md#format-code) does |
| Level | Writes the file at [another level](command-line.md#change-the-level-of-a-file), in VS Code |
| Indentation | Moves `else`, `elif`, `except` and `finally` to their place as you type them, and the line after a `return`, in high-level files |

The text in the editor counts, even if it is not saved.

There are limits:

- The standard library is inside the compiler, so hovering explains its names but there is no file to go to.
- A function without types of parameters is only understood through its calls. If nothing calls it, less is known about what is in it.
- Renaming is not there yet.

## VS Code

The extension also colors the code, adds a button that runs the open file, and can [stop at a line](debugging.md#vs-code). [Install it](install.md#set-up-vs-code) from the repository.

It looks for the compiler in `PATH` and in `~/.isimud/bin`. After an `isimud update`, reload the window to use the new version.

## Neovim

With Neovim 0.11 or newer, add this to `init.lua`:

```lua
vim.filetype.add({ extension = { isimud = "isimud" } })
vim.lsp.config("isimud", {
  cmd = { "isimud", "lsp" },
  filetypes = { "isimud" },
  root_markers = { "isimud.toml", ".git" },
})
vim.lsp.enable("isimud")
```

## Other editors

Tell the editor to start `isimud lsp` for files that end in `.imud`. It talks through standard input and output, and needs no options.

It has been tried with VS Code and Neovim. If it does not work in yours, [open an issue](https://github.com/Vicente-PIlonetto/Isimud/issues).
