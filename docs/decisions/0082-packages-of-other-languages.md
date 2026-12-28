# ADR 0082: Packages of pip and npm in a project

Status: accepted

## Context

Programs can use modules of Python and JavaScript ([ADR 0080](0080-python.md), [ADR 0081](0081-javascript.md)), but
their packages had to be installed by hand, and nothing in the project said which ones or in what versions.

## Decision

- **`isimud add python.numpy` and `isimud add javascript.lodash`** install a package and write it under `[python]` or
  `[javascript]` in `isimud.toml`. `isimud remove` takes it out. Without `--version` it is the newest, and later ones are
  taken only when asked for.
- **pip and npm do the work**, those of the computer. Isimud does not resolve versions of other languages.
- **The packages go where the tools of each language look for them**, `.venv` and `node_modules` next to `isimud.toml`, so
  that editors and the files of the project in Python and JavaScript find them too. One that Isimud did not make is never
  changed. A project with a `package.json` keeps its packages there.
- **`python.lock` and `javascript.lock` have the exact versions of everything**, with hashes in that of npm. `run`,
  `build`, `test` and `fetch` install what is missing, and `isimud fetch --update` looks for newer versions.
- **A program uses the `.venv` of the project that it is run in**, before that of `VIRTUAL_ENV`. It has to belong to the
  same user, as anyone can make a folder in places such as `/tmp`.
- **Installing runs no code of a package**: only wheels of Python, and no scripts of npm. `--allow-build` lets one
  package do it, and only the project itself can say so, as for Rust in [ADR 0059](0059-packages.md).
- What the packages of Isimud in a project ask for is installed for the project, all in one place.

## Alternatives

- **Only `requirements.txt` and `package.json`.** Two more files to write by hand, with a command for each.
- **Everything in `isimud.lock`.** The lock of npm has what a list of names and versions does not, such as two versions of
  the same package.
- **A folder in `build`.** Neither editors nor `import` in a file of JavaScript would look there.

## Consequences

- A project with these packages needs pip or npm to be built, and the network the first time.
- The lock of Python has no hashes, as each system gets another file for the same version. It trusts the index of pip.
- Packages that only some systems need enter the lock once someone installs them there.
- A built program needs its packages where it runs. They are not part of it.
- There is still no list of the packages of Isimud by name.
