# AION for VS Code

- Colors for AION code at the high, medium and low levels.
- The errors of the compiler, shown as you type.
- A button that runs the open file.
- An icon for `.aion` files, in icon themes that have none for them.

The extension needs the `aion` compiler, which has its own
[installer](https://vicente-pilonetto.github.io/Aion-Lang/install.html). It looks for it in
`PATH` and in `~/.aion/bin`. To use another one, set `aion.path` to its full path.

## Install

The extension is not in the Marketplace yet. From a copy of the repository, with Python 3:

    python3 editors/vscode/package.py
    code --install-extension build/aion-lang.vsix

## Develop

    cargo build
    cd editors/vscode
    node --test test/compiler.test.js

`node --test` needs no packages. `test/editor.js` tests the extension inside VS Code:

    code --extensionDevelopmentPath="$PWD" --extensionTestsPath="$PWD/test/editor.js" \
        --user-data-dir="$(mktemp -d)" --disable-extensions --disable-workspace-trust
