# Isimud for VS Code

- Colors for Isimud code at the high, medium and low levels.
- The errors and warnings of the compiler, shown as you type.
- Suggestions as you type: the variables, functions, fields, methods, variants, modules,
  types and keywords that fit where you are. The compiler finds them, so they are the ones
  that exist, with their types.
- The type of a name and its comment when you hover over it, *Go to Definition*, *Find All
  References*, and the outline of a file.
- The `import` of a module of the library, added when you choose a suggestion after its name or
  *Quick Fix* on the error.
- Lines that find their place as you type, such as an `else`. Turn it off with
  `editor.formatOnType`.
- *Isimud: Change the Level of This File*, which writes it at the high, medium or low level.
- *Format Document*, which writes the file with the usual spaces and indentation.
- A button that runs the open file.
- An icon for `.imud` files, in icon themes that have none for them.

All but the colors, the button and the change of level comes from `isimud lsp`, the language server of the compiler.

The extension needs the `isimud` compiler, which has its own
[installer](https://vicente-pilonetto.github.io/Isimud/install.html). It looks for it in
`PATH` and in `~/.isimud/bin`. To use another one, set `isimud.path` to its full path.

The extension speaks English, Portuguese and Spanish. It follows VS Code, unless you choose a
language in `isimud.language`. The compiler then speaks that one too. Otherwise its messages are in the
language of the reserved words of the file, or in English.

## Install a copy

The extension that goes with each version of Isimud is also a file of its
[release](https://github.com/Vicente-PIlonetto/Isimud/releases/latest).
[These commands](https://vicente-pilonetto.github.io/Isimud/install.html#set-up-vs-code) download and install it.

A copy of the repository does not have that file until you make it. With Python 3, in the folder of the repository:

    python3 editors/vscode/package.py
    code --install-extension build/isimud-lang.vsix --force

## Develop

    cargo build
    cd editors/vscode
    node --test test/compiler.test.js

`node --test` needs no packages. `test/editor.js` tests the extension inside VS Code:

    code --verbose --extensionDevelopmentPath="$PWD" --extensionTestsPath="$PWD/test/editor.js" \
        --user-data-dir="$(mktemp -d)" --disable-extensions --disable-workspace-trust

It worked if the output has `The extension works.` The exit code is 0 even if a test fails.
