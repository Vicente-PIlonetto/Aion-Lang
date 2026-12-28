# ADR 0070: Reserved words in other languages

Status: accepted

## Decision

`import language.portuguese` or `import language.spanish` gives a file its reserved words in that language: `se`,
`enquanto`, `mientras`. It is for people who learn to program before they read English. The programs are real ones, and
files with and without it work together.

- **Only the lexer knows.** Each word becomes the token of the one in English, so nothing after it changes.
- **It comes before other code**, apart from `namespace` and other imports. The line itself is in English.
- **The words in English still work**, so examples can be mixed.
- **They have no accents**, as in `senao`: they are quicker to type on any keyboard. One with its usual accents works
  too, and `isimud fmt` takes them out. No others can be added: `sí` is a name in Spanish.
- **`fn` stays**, as it is short, has no accent, and stands for the word in the three languages.
- **`elif` is two words**, `senao se` and `sino si`, as people would say it.
- **After a dot, these words are names**, as other files may use them for what they declare. So are those for `and`,
  `or` and `not` before a `:`, so a point can have a field `y`. Only high-level files reserve these three.

## Alternatives

- **Translating the library too.** Every name would need two more, in each page and message.
- **An option of the project.** A file alone would not say how to read it.

## Consequences

- `e` cannot be a variable in high-level files in Portuguese, nor `y` and `o` in Spanish.
- Messages are in that language too, with its words ([ADR 0071](0071-messages-in-other-languages.md)).
- Words that are names elsewhere, such as `switch`, `case`, `do` and `self`, stay in English.
