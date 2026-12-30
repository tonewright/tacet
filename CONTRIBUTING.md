# Contributing to Tacet

How to try a change, the checks it passes and how its commit is written.

Thank you for helping. Follow the [code of conduct](https://github.com/tonewright/.github/blob/main/CODE_OF_CONDUCT.md), and report a security issue
[privately](SECURITY.md).

Read [what belongs here](docs/BOUNDARIES.md) first: most of what one user needs belongs in that user. For anything larger
than a fix, open an issue before you write it. [The rules](CLAUDE.md) hold for people and agents alike.

For a wrong answer or panic, include the smallest Rust example with invented names, the commit,
`rustc -V`, platform and features. For a slowdown, give `Diagram::size` and the timing method.
Compare both versions in a real program as well as in isolation.

## Checks

rustup installs the pinned Rust by itself. While working, run the narrow test: `cargo test -p tacet <words of its name>`.
Before a commit, all of these. The second test run is without the features, as most users build it:

```sh
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo test --locked --workspace
cargo doc --locked --workspace --all-features --no-deps
cargo run --locked --example workflows
cargo test --locked --manifest-path tools/checks/Cargo.toml
```

The tests also run every example in the docs. The last command holds the sizes, licence headers and links.

| A change of | Also runs |
| :--- | :--- |
| speed, or of how an answer is worked out | `python tools/history.py`, which first checks that the answers are the same ([how to measure](docs/PERFORMANCE.md#measure)) |
| the comparison with OxiDD, or what it uses | `cargo test --release --manifest-path compare/Cargo.toml` |
| dependencies | `cargo deny --locked --all-features check licenses advisories sources bans`, and its commit says what the new one saves |
| tests | `python tools/coverage.py`, after `rustup component add llvm-tools-preview`: at least 93% of lines, and 80% of those changed since `COVERAGE_BASE` |

[The workflow](.github/workflows/check.yml) runs them all on Windows, Linux and macOS, and fuzzes the algebra and the
stored form. To fuzz on Linux:

```sh
cargo install cargo-fuzz --locked --version 0.13.2
rustup toolchain install nightly-2026-10-05 --profile minimal
cargo +nightly-2026-10-05 fuzz run laws -- -max_total_time=180 -max_len=128
```

To try a change in a user before it is committed here, add this to that user's root manifest, and take it out after:

```toml
[patch."https://github.com/tonewright/tacet"]
tacet = { path = "../tacet/crates/tacet" }
fx-hash = { path = "../tacet/crates/fx-hash" }
```

## Commits

One commit holds one whole change. Its subject is a Conventional Commit of at most 72 characters, `type(scope): what is
now true`, never with `!`. The body says the cause, the numbers, what breaks for a user and what was left out. The last
line is `Reviewed:` with the reviews that took place. No attribution lines.

## Licence

A contribution is under the [MIT licence](LICENSE). Code moved from elsewhere keeps its notices, and its commit names
the project and revision.
