# Contributing to Tacet

**Status:** built, 2026-12-24. The checks a change passes and how its commit is written.

Read [the rules](CLAUDE.md) first: most of what one user needs belongs in that user.

## Checks

Before a commit, all of these. The second test run is without the features, as most users build it:

```
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo test --locked --workspace
cargo doc --locked --workspace --all-features --no-deps
```

A change of dependencies also runs `cargo deny --locked --all-features check licenses advisories sources bans`, and its
commit says what the new one saves. [The workflow](.github/workflows/check.yml) runs them all on Windows and Linux.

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

A contribution is under [GPL-3.0-or-later](LICENSE). Code moved from elsewhere keeps its notices, and its commit names
the project and revision.
