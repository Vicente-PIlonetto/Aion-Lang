# ADR 0071: Messages in other languages

Status: accepted

## Decision

The errors of the compiler can be in Portuguese and Spanish.

- **The file chooses first.** With `import language.portuguese`, its errors are in Portuguese, and the code in them has
  the words of the file: `pare` and not `break`.
- **Then `ISIMUD_LANGUAGE`**, for files with words in English. The VS Code extension sets it if someone chose a language there.
- **Otherwise they are in English**, whatever the system speaks. More answers are found on the web that way.
- **They are translated when they are shown.** The compiler makes them in English, and `messages.txt` in
  `isimud-diagnostics` has each text of the source with its translations. A message is matched with the text it came from,
  what went into it is translated the same way, and what is between backticks is code and stays.
- **A test reads the source** and fails for each text that is not in `messages.txt`. A message without a translation is
  shown in English.

## Alternatives

- **An identifier for each message** in the source, with all texts apart. The code would no longer say what is wrong
  where it finds it, and hundreds of places would change.
- **The language of the system.** The same program would give other messages on another computer, also in tests.

## Consequences

- `isimud check --json` translates `message` and `help` too. Tools that read them should not set `ISIMUD_LANGUAGE`.
- What is not about a program stays in English: files that cannot be written, clang, packages, and the panics and
  errors of a program that runs.
- A new message needs its two translations.
