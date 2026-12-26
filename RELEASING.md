# Releasing

What a version promises, and how one is made.

A version is a Git tag. Nothing is published to crates.io: `publish = false` stays, and the names `tacet` and `fx-hash`
belong to others there.

## What a version promises

- A patch version (0.2.1) breaks no caller.
- A minor version (0.3.0) may, and its [changelog](CHANGELOG.md) entry says how to move.
- An answer never changes in silence: another clause order, cover or stored form is named in the changelog.
- The oldest Rust it builds with is `rust-version` in [Cargo.toml](Cargo.toml). Raising it takes a minor version.

`main` takes a pull request with every job of **Check Tacet** green, and is never rewritten.

## Make a version

1. Set `version` in [Cargo.toml](Cargo.toml), then refresh the three lockfiles: `cargo check --workspace`, and
   `cargo update -p tacet -p fx-hash` with `--manifest-path fuzz/Cargo.toml` and with `--manifest-path compare/Cargo.toml`.
2. Give the version a heading in the [changelog](CHANGELOG.md): `## ` and the number, nothing else.
3. Run [the checks](CONTRIBUTING.md#checks), then try the commit in each user.
4. Merge it to `main`, and wait until **Check Tacet** is green on that commit.
5. Under **Actions**, run **Release** on `main` with the number. It checks steps 1, 2 and 4 again, then makes the tag
   `v<number>` with the changelog's text.

A mistake is corrected by a new version. A tag never moves.
