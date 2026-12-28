# Contributing

Bug reports, ideas and code are welcome, in English.

- **A bug or an idea**: open an [issue](https://github.com/Vicente-PIlonetto/Isimud/issues). For a bug, add the
  smallest program that shows it, what you expected, and the output of `isimud --version`.
- **A security problem**: report it in private, as [SECURITY.md](SECURITY.md) says.
- **A new feature of the language**: open an issue before the code, so that its design can be agreed on.

## Set up

You need Rust 1.85, clang 18 or newer, Python 3 for the documentation and the tests, the program `openssl` for the tests, and Node.js for the VS Code extension.

    cargo build
    cargo run -- run examples/hello.imud

[docs/architecture.md](docs/architecture.md) explains the stages of the compiler and links to the decisions behind them.

## Before a pull request

    cargo fmt --all
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace
    python3 site/build.py

- Write a test that fails first. Most tests are whole programs in `crates/isimud-cli/tests/cli`, which are compiled,
  run, and compared with what they should print. The compiler tests of each stage are in its crate.
- Reject what is not implemented with a clear error. Do not add code that pretends to work.
- Change the pages in `site/content` and the grammar in `docs/grammar` with the language.
- Do not use `unsafe` in the compiler, and ask before adding a dependency.
- Add what users notice to [CHANGELOG.md](CHANGELOG.md).

`main` is protected: work on a branch and open a pull request.

## License

Unless you say otherwise, what you submit is licensed as the project is: [MIT](LICENSE-MIT) or
[Apache-2.0](LICENSE-APACHE), at the choice of who uses it.
