# Tasks

## 0.1 Foundation

- [x] Workspace, CLI, diagnostics
- [x] Grammar for the v0.1 subset
- [x] Lexer, parser and syntax tree
- [x] Type checking of expressions
- [x] Native code generation and linking
- [x] Hello World as a verified native executable
- [x] CI on Linux
- [ ] Coverage-guided fuzzing of the lexer and parser (`cargo-fuzz` needs nightly Rust)
- [ ] CI on Windows and macOS
- [x] License: MIT or Apache-2.0

## 0.2 Basic language (next)

- [ ] `let`, `var` and assignment
- [ ] Function parameters, results and `return`
- [ ] `if`, `while`, `loop`, `break`, `continue`
- [ ] `float` and sized integers
- [ ] MIR with explicit control flow (write an ADR first)
- [ ] Decide what owns a computed string, before adding interpolation or `+`
- [ ] A clear error for stack overflow
