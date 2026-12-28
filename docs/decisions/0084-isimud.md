# ADR 0084: The language is called Isimud

Status: accepted

## Context

The language was called AION until version 0.9. Another programming language has that name, with a site of its own. A
name is easier to change before the first stable version, and before there are packages and an extension in a store.

## Decision

- **Isimud**, the messenger of the Sumerian god Enki, who has two faces. A language carries words between people and
  machines, and this one looks at applications and at kernels.
- **The command is `isimud`, and files end in `.izu`**, from Izzummi, as the Hurrians called him. It is as short as the
  endings of other languages, and `.ara` and `.usm`, from other names of his, are used by others.
- **No old name keeps working in a program.** Only one ending, one manifest and one prefix of variables exist, so nothing
  has to be explained twice. The compiler finds the old ones and says what to rename.
- **`aion update` of older versions leads here.** Releases also have archives with the name that it looks for. The program
  in them answers as `aion`, puts `isimud` next to itself and says so. The package `aion-cli` does the same for those who
  build the compiler. Both can go when nobody updates from 0.9 any more.
- **Installers take the place of what the one of AION left**, and leave everything else in its folder.
- **Older sections of the changelog, and what decisions say about the past, keep the old name** where it is what people
  saw then.

## Alternatives

- **Keep AION.** Searches would lead to the other language, and the name of the extension would be confused with it.
- **Hermes or Hermod**, who carry messages too. Hermes is already the name of an engine for JavaScript.
- **`.imud` or `.isimud`.** Longer, and not easier to recognize.
- **Accept both endings for some versions.** Each tool and editor would have to know both.
