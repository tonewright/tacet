# Releasing

How a version is made, and what comes before the repository is opened.

A version is a Git tag. Nothing is published to crates.io: `publish = false` stays, and the names `tacet` and `fx-hash`
belong to others there.

## What a version promises

- A patch version (0.2.1) breaks no caller.
- A minor version (0.3.0) may, and its [changelog](CHANGELOG.md) entry says how to move.
- An answer never changes in silence: another clause order, cover or stored form is named in the changelog.
- The oldest Rust it builds with is `rust-version` in [Cargo.toml](Cargo.toml). Raising it takes a minor version.

`main` takes a pull request with every job of **Check Tacet** green, and is never rewritten.

## Make a version

1. Set `version` in [Cargo.toml](Cargo.toml), then refresh both lockfiles with `cargo check --workspace` and
   `cargo check --manifest-path fuzz/Cargo.toml`.
2. Give the version a heading in the [changelog](CHANGELOG.md): `## ` and the number, nothing else.
3. Run [the checks](CONTRIBUTING.md#checks), then try the commit in each user.
4. Merge it to `main`, and wait until **Check Tacet** is green on that commit.
5. Under **Actions**, run **Release** on `main` with the number. It checks steps 1, 2 and 4 again, then makes the tag
   `v<number>` with the changelog's text.

A mistake is corrected by a new version. A tag never moves.

## Before the repository is opened

Opening it is the owner's decision, and no workflow does it.

1. Read every branch, tag and commit message for what should stay private: names, addresses, paths, other projects. A
   change at the tip leaves the history as it is.
2. Read the issues, pull requests, releases, and the logs and artifacts of **Actions** the same way.
3. Turn on private vulnerability reporting, and try it from another account. See that
   [SECURITY](SECURITY.md) and the [code of conduct](CODE_OF_CONDUCT.md) name a contact that works.
4. Clone it fresh on a machine that has none of the owner's projects, and run [the checks](CONTRIBUTING.md#checks).
5. After opening it, follow every link in the [README](README.md) while signed out.
